package com.kiza2.musicapp

import android.content.Intent
import android.os.Bundle
import android.util.Log
import androidx.activity.ComponentActivity
import androidx.activity.compose.setContent
import androidx.activity.enableEdgeToEdge
import androidx.activity.result.contract.ActivityResultContracts
import com.kiza2.musicapp.ui.AppShell
import com.kiza2.musicapp.ui.MusicTheme

/**
 * The screens (T16). Starts the process's core ([CoreHost]) and
 * [PlaybackService], which owns the media session, so playback does not
 * depend on this activity being alive. Also asks for the shared music
 * folder (D6); a grant is passed on to the host.
 *
 * Debug builds only: `--ez demo true` runs the scripted startup demo
 * (StartupDemo), which plays by itself; a normal launch never does:
 * `adb shell am start -n com.kiza2.musicapp/.MainActivity --ez demo true`.
 *
 * T21: a first launch runs the throttled update check ([AppUpdates]) on its
 * own thread. Debug builds only: `--es update_feed <url>` checks that feed
 * instead of GitHub (e.g. a fixture `file:` URL), to see the update UI
 * without publishing a release.
 */
class MainActivity : ComponentActivity() {
    private val host: CoreHost get() = (application as MusicApp).coreHost

    private val requestMusicAccess =
        registerForActivityResult(ActivityResultContracts.RequestPermission()) { granted ->
            Log.i(TAG, "music access: ${SharedMusic.permission} granted=$granted")
            // Registers the folder on a new grant, once, whichever of this and
            // onResume sees it first.
            host.checkMusicAccess()
        }

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        enableEdgeToEdge()
        host.start()
        startService(Intent(this, PlaybackService::class.java))
        startDemoIfAsked(intent)
        if (BuildConfig.DEBUG) intent?.getStringExtra(EXTRA_UPDATE_FEED)?.let(AppUpdates::useDebugFeed)
        // Not again on a configuration change; never waits, never shows a dialog.
        if (savedInstanceState == null) AppUpdates.checkOnStart(this)

        setContent {
            MusicTheme {
                AppShell(
                    host,
                    // T17: the library's empty state asks through the same launcher.
                    onRequestMusicAccess = { requestMusicAccess.launch(SharedMusic.permission) },
                )
            }
        }

        if (SharedMusic.isGranted(this)) {
            Log.i(TAG, "music access: ${SharedMusic.permission} already granted")
        } else if (savedInstanceState == null) {
            Log.i(TAG, "music access: requesting ${SharedMusic.permission}")
            requestMusicAccess.launch(SharedMusic.permission)
        }
    }

    override fun onResume() {
        super.onResume()
        // The grant can change in the system settings while the app is away.
        host.checkMusicAccess()
    }

    override fun onNewIntent(intent: Intent) {
        super.onNewIntent(intent)
        startDemoIfAsked(intent)
    }

    private fun startDemoIfAsked(intent: Intent?) {
        if (BuildConfig.DEBUG && intent?.getBooleanExtra(EXTRA_DEMO, false) == true) {
            Log.i(TAG, "demo: requested by the $EXTRA_DEMO extra")
            host.runDemo()
        }
    }

    private companion object {
        const val TAG = "MusicApp"
        const val EXTRA_DEMO = "demo"
        const val EXTRA_UPDATE_FEED = "update_feed"
    }
}
