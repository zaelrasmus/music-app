package com.kiza2.musicapp

import android.content.Context
import android.os.SystemClock
import android.util.Log
import java.io.IOException
import java.net.HttpURLConnection
import java.net.SocketTimeoutException
import java.net.URL
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow
import org.json.JSONArray
import org.json.JSONException
import org.json.JSONObject

/** An Android build published as a GitHub release (T21, D4). */
data class AndroidRelease(
    val versionName: String,
    val versionCode: Int,
    val tag: String,
    /** The release's text (`body`), shown as plain text; empty when it has none. */
    val notes: String,
    val apkName: String,
    val downloadUrl: String,
)

/** What one releases page held: how many releases, and the Android ones among them. */
data class ReleaseScan(val releases: Int, val eligible: List<AndroidRelease>) {
    val newest: AndroidRelease? get() = eligible.maxByOrNull { it.versionCode }
}

/**
 * The pure half of the update check (T21): which GitHub releases are Android
 * releases and whether one is newer than this build. No I/O, so the JVM unit
 * tests cover it.
 *
 * The convention, the one place it is set: an Android release is a published
 * (not draft, not pre-release) GitHub release of this repo with an asset named
 * `music-app-android-<versionName>-<versionCode>.apk`, the values of
 * android/app/gradle.properties (`appVersionName`, `appVersionCode`), e.g.
 * `music-app-android-0.2.0-2.apk`. The desktop's releases share the repo;
 * they have no such asset and are skipped. Versions compare by versionCode
 * alone, as Android's installer does.
 */
object UpdateFeed {
    private const val APK_PREFIX = "music-app-android-"
    private val APK_NAME = Regex("""music-app-android-([^\s/]+)-(\d+)\.apk""")

    fun apkName(versionName: String, versionCode: Int): String = "$APK_PREFIX$versionName-$versionCode.apk"

    /** The version name and code an asset name carries, or null if it does not follow the convention. */
    fun parseApkName(name: String): Pair<String, Int>? {
        val match = APK_NAME.matchEntire(name) ?: return null
        val code = match.groupValues[2].toIntOrNull()?.takeIf { it > 0 } ?: return null
        return match.groupValues[1] to code
    }

    /**
     * Reads a page of GitHub's `GET /repos/{owner}/{repo}/releases`. Throws
     * [JSONException] when the answer is not a release list.
     */
    fun scan(json: String): ReleaseScan {
        val releases = JSONArray(json)
        val eligible = (0 until releases.length()).mapNotNull { androidRelease(releases.getJSONObject(it)) }
        return ReleaseScan(releases.length(), eligible)
    }

    /** The newest Android release if its versionCode is above [currentCode]. */
    fun offer(scan: ReleaseScan, currentCode: Int): AndroidRelease? = scan.newest?.takeIf { it.versionCode > currentCode }

    private fun androidRelease(release: JSONObject): AndroidRelease? {
        if (release.optBoolean("draft") || release.optBoolean("prerelease")) return null
        val assets = release.optJSONArray("assets") ?: return null
        val apk = (0 until assets.length())
            .map { assets.getJSONObject(it) }
            .mapNotNull { asset ->
                val name = asset.text("name") ?: return@mapNotNull null
                val url = asset.text("browser_download_url")?.takeIf { it.startsWith("https://") } ?: return@mapNotNull null
                parseApkName(name)?.let { (versionName, versionCode) -> Triple(name, url, versionName to versionCode) }
            }
            .maxByOrNull { it.third.second }
            ?: return null
        val (name, url, version) = apk
        return AndroidRelease(
            versionName = version.first,
            versionCode = version.second,
            tag = release.text("tag_name") ?: "",
            notes = release.text("body") ?: "",
            apkName = name,
            downloadUrl = url,
        )
    }

    /** A string field, null when missing or JSON null (android's optString would say "null"). */
    private fun JSONObject.text(key: String): String? = if (isNull(key)) null else optString(key)
}

/** Why a check found nothing to say about the releases. */
enum class UpdateFailure { NETWORK, TIMEOUT, HTTP, BAD_ANSWER }

sealed interface UpdateOutcome {
    data class Available(val release: AndroidRelease) : UpdateOutcome

    /** [newest] is the newest Android release published; null when there is none yet. */
    data class UpToDate(val newest: AndroidRelease?) : UpdateOutcome

    /** [httpStatus] is set for [UpdateFailure.HTTP]. */
    data class Failed(val reason: UpdateFailure, val httpStatus: Int? = null) : UpdateOutcome
}

/** One finished check: what started it ("startup" or "manual"), when, and its answer. */
data class UpdateCheck(val trigger: String, val finishedAtMs: Long, val outcome: UpdateOutcome)

/**
 * The update channel of D4 (T21): GitHub releases plus this check. App
 * distribution, not music logic (S5): the desktop has its own updater, and
 * nothing here touches the core.
 *
 * A check reads the repo's release list ([RELEASES_URL]) on its own thread
 * and keeps the answer in [last]; Settings > About shows it, and the shell
 * shows a dismissible banner when a newer build is out. Nothing is downloaded
 * or installed here: Download opens the APK's URL in the browser, and
 * Android's installer takes it from there.
 *
 * Start-up checks are throttled to one per [STARTUP_INTERVAL_MS], which also
 * keeps far below GitHub's unauthenticated limit (60 requests an hour per
 * address). The time of the last check GitHub answered (any HTTP status) is
 * the app's own bookkeeping, in the private preferences file [PREFS], not a
 * core setting; a check that never reached GitHub does not count, so the next
 * start tries again. Settings' Check for updates always runs. One check at a
 * time; a second request while one runs is refused, not queued. A failure is
 * only shown in Settings, never at start-up.
 */
object AppUpdates {
    private const val TAG = "MusicApp"

    /** This repo's releases (`git remote -v`), newest first; 100 is GitHub's largest page. */
    const val RELEASES_URL = "https://api.github.com/repos/zaelrasmus/music-app/releases?per_page=100"

    const val STARTUP_INTERVAL_MS = 24 * 60 * 60 * 1000L
    private const val TIMEOUT_MS = 15_000
    private const val PREFS = "app_updates"
    private const val LAST_CHECK_KEY = "last_check_ms"

    private val checkingFlow = MutableStateFlow(false)
    private val lastFlow = MutableStateFlow<UpdateCheck?>(null)
    private val dismissedFlow = MutableStateFlow<Int?>(null)

    /** True while a check runs, whichever started it. */
    val checking: StateFlow<Boolean> = checkingFlow.asStateFlow()

    /** The last finished check of this process. */
    val last: StateFlow<UpdateCheck?> = lastFlow.asStateFlow()

    /** The versionCode whose banner was closed; About still offers it. */
    val dismissed: StateFlow<Int?> = dismissedFlow.asStateFlow()

    /** Debug builds only: replaces [RELEASES_URL] (MainActivity's `update_feed` extra). */
    @Volatile
    private var debugFeed: String? = null

    /**
     * Debug builds only: check [url] instead of GitHub, e.g. a fixture
     * `file:` URL, to see the update UI without publishing anything. Its
     * checks skip the throttle and do not count for it. Ignored in release.
     */
    fun useDebugFeed(url: String) {
        if (!BuildConfig.DEBUG) return
        debugFeed = url
        Log.i(TAG, "update check: debug feed $url")
    }

    /** The start-up check, unless one was answered less than [STARTUP_INTERVAL_MS] ago. */
    fun checkOnStart(context: Context) {
        if (debugFeed == null) {
            val lastMs = prefs(context).getLong(LAST_CHECK_KEY, 0L)
            val ageMs = System.currentTimeMillis() - lastMs
            // A clock set back makes the age negative: then check.
            if (lastMs > 0 && ageMs in 0 until STARTUP_INTERVAL_MS) {
                Log.i(TAG, "update check (startup): skipped, last answered ${ageMs / 60_000} min ago")
                return
            }
        }
        start(context, "startup")
    }

    /** Settings' Check for updates. */
    fun checkNow(context: Context) = start(context, "manual")

    fun dismiss(versionCode: Int) {
        dismissedFlow.value = versionCode
    }

    private fun start(context: Context, trigger: String) {
        if (!checkingFlow.compareAndSet(expect = false, update = true)) {
            Log.i(TAG, "update check ($trigger): one is already running")
            return
        }
        val app = context.applicationContext
        Thread({ run(app, trigger) }, "app-update-check").start()
    }

    private fun run(context: Context, trigger: String) {
        val url = debugFeed ?: RELEASES_URL
        val startMs = SystemClock.elapsedRealtime()
        val outcome = try {
            val (status, body) = fetch(url)
            if (debugFeed == null) prefs(context).edit().putLong(LAST_CHECK_KEY, System.currentTimeMillis()).apply()
            val tookMs = SystemClock.elapsedRealtime() - startMs
            if (status != HttpURLConnection.HTTP_OK) {
                Log.w(TAG, "update check ($trigger): GET $url -> HTTP $status in $tookMs ms: ${body.take(200)}")
                UpdateOutcome.Failed(UpdateFailure.HTTP, status)
            } else {
                val scan = UpdateFeed.scan(body)
                val offer = UpdateFeed.offer(scan, BuildConfig.VERSION_CODE)
                Log.i(
                    TAG,
                    "update check ($trigger): GET $url -> HTTP $status in $tookMs ms; releases=${scan.releases} " +
                        "android=${scan.eligible.size} newest=${scan.newest?.apkName ?: "none"} " +
                        "current=${BuildConfig.VERSION_CODE} -> ${offer?.let { "offer ${it.versionName} (${it.versionCode})" } ?: "up to date"}",
                )
                offer?.let { UpdateOutcome.Available(it) } ?: UpdateOutcome.UpToDate(scan.newest)
            }
        } catch (e: SocketTimeoutException) {
            Log.w(TAG, "update check ($trigger): GET $url timed out: $e")
            UpdateOutcome.Failed(UpdateFailure.TIMEOUT)
        } catch (e: IOException) {
            Log.w(TAG, "update check ($trigger): GET $url failed: $e")
            UpdateOutcome.Failed(UpdateFailure.NETWORK)
        } catch (e: JSONException) {
            Log.w(TAG, "update check ($trigger): GET $url: not a release list: $e")
            UpdateOutcome.Failed(UpdateFailure.BAD_ANSWER)
        }
        lastFlow.value = UpdateCheck(trigger, System.currentTimeMillis(), outcome)
        checkingFlow.value = false
    }

    /** The status and body; a debug `file:` feed has no status and reads as 200. */
    private fun fetch(url: String): Pair<Int, String> {
        val connection = URL(url).openConnection()
        connection.connectTimeout = TIMEOUT_MS
        connection.readTimeout = TIMEOUT_MS
        connection.setRequestProperty("User-Agent", "music-app-android/${BuildConfig.VERSION_NAME}")
        connection.setRequestProperty("Accept", "application/vnd.github+json")
        connection.setRequestProperty("X-GitHub-Api-Version", "2022-11-28")
        val http = connection as? HttpURLConnection
        try {
            val status = http?.responseCode ?: HttpURLConnection.HTTP_OK
            val stream = if (http == null || status in 200..299) connection.getInputStream() else http.errorStream
            return status to (stream?.bufferedReader()?.use { it.readText() } ?: "")
        } finally {
            http?.disconnect()
        }
    }

    private fun prefs(context: Context) = context.getSharedPreferences(PREFS, Context.MODE_PRIVATE)
}
