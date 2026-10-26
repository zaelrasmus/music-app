package com.kiza2.musicapp.ui

import android.content.Intent
import android.net.Uri
import android.util.Log
import androidx.annotation.StringRes
import androidx.compose.foundation.horizontalScroll
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.text.selection.SelectionContainer
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.Card
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.res.painterResource
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.text.font.FontFamily
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import com.kiza2.musicapp.BuildConfig
import com.kiza2.musicapp.R
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.withContext

/** Where the bundled texts are: `assets/licenses/<file>`, each headed by its source URL. */
private const val LICENCE_DIR = "licenses"

/**
 * One shipped component (D5): its licence as its own metadata states it,
 * where its source is, and the bundled texts that apply. Where each claim
 * was read is recorded with the T19 handoff (POMs, crate metadata, LICENSE
 * files, `ffmpeg -L`).
 */
private class Credit(
    val name: String,
    @StringRes val about: Int,
    val licence: String,
    val source: String,
    val texts: List<String>,
)

private val CREDITS = listOf(
    Credit("Music and music-core", R.string.credit_app, "MIT", "https://github.com/zaelrasmus/music-app", listOf("MIT.txt")),
    Credit(
        "youtubedl-android ${BuildConfig.YOUTUBEDL_ANDROID_VERSION} (library, common, ffmpeg)",
        R.string.credit_youtubedl_android,
        "GPL-3.0",
        "https://github.com/yausername/youtubedl-android",
        listOf("GPL-3.0.txt"),
    ),
    Credit("yt-dlp", R.string.credit_ytdlp, "Unlicense", "https://github.com/yt-dlp/yt-dlp", listOf("Unlicense.txt")),
    Credit("Python 3.12", R.string.credit_python, "PSF License", "https://github.com/python/cpython/tree/3.12", listOf("Python-3.12.txt")),
    Credit("FFmpeg 7.1", R.string.credit_ffmpeg, "GPL-3.0-or-later", "https://ffmpeg.org/download.html", listOf("GPL-3.0.txt")),
    Credit("QuickJS", R.string.credit_quickjs, "MIT", "https://bellard.org/quickjs/", listOf("QuickJS.txt")),
    Credit("AndroidX Media3", R.string.credit_media3, "Apache-2.0", "https://github.com/androidx/media", listOf("Apache-2.0.txt")),
    Credit(
        "Jetpack Compose and AndroidX",
        R.string.credit_androidx,
        "Apache-2.0",
        "https://android.googlesource.com/platform/frameworks/support",
        listOf("Apache-2.0.txt"),
    ),
    Credit(
        "Kotlin and kotlinx.coroutines",
        R.string.credit_kotlin,
        "Apache-2.0",
        "https://github.com/JetBrains/kotlin",
        listOf("Apache-2.0.txt"),
    ),
    Credit("Guava", R.string.credit_guava, "Apache-2.0", "https://github.com/google/guava", listOf("Apache-2.0.txt")),
    Credit(
        "JNA",
        R.string.credit_jna,
        "Apache-2.0 OR LGPL-2.1-or-later",
        "https://github.com/java-native-access/jna",
        listOf("Apache-2.0.txt", "LGPL-2.1.txt"),
    ),
    Credit("UniFFI", R.string.credit_uniffi, "MPL-2.0", "https://github.com/mozilla/uniffi-rs", listOf("MPL-2.0.txt")),
    Credit(
        "rustls-platform-verifier",
        R.string.credit_rustls_verifier,
        "MIT OR Apache-2.0",
        "https://github.com/rustls/rustls-platform-verifier",
        listOf("MIT.txt", "Apache-2.0.txt"),
    ),
    Credit(
        "Rust crates",
        R.string.credit_rust_crates,
        "Per crate; most are MIT OR Apache-2.0",
        "https://github.com/zaelrasmus/music-app/blob/main/android/rust/Cargo.lock",
        listOf("rust-crates.txt", "MIT.txt", "Apache-2.0.txt", "MPL-2.0.txt", "Unicode-3.0.txt", "ISC.txt", "BSD-3-Clause.txt", "Zlib.txt", "Unlicense.txt"),
    ),
)

/**
 * Credits and licences (T19, D5): every component the APK ships, its
 * licence, a link to its source and the full texts. The GPL components
 * (youtubedl-android and its ffmpeg) run as separate programs (D5).
 */
@Composable
internal fun CreditsScreen(onBack: () -> Unit, onOpenText: (String) -> Unit) {
    val context = LocalContext.current
    Column(Modifier.fillMaxSize()) {
        TitleBar(stringResource(R.string.credits_title), onBack)
        LazyColumn(Modifier.fillMaxSize()) {
            item {
                Text(
                    stringResource(R.string.credits_intro),
                    style = MaterialTheme.typography.bodyMedium,
                    modifier = Modifier.padding(horizontal = 16.dp, vertical = 8.dp),
                )
            }
            items(CREDITS, key = { it.name }) { credit ->
                Card(Modifier.fillMaxWidth().padding(horizontal = 16.dp, vertical = 6.dp)) {
                    Column(Modifier.padding(16.dp), verticalArrangement = Arrangement.spacedBy(4.dp)) {
                        Text(credit.name, style = MaterialTheme.typography.titleMedium)
                        Text(credit.licence, style = MaterialTheme.typography.labelLarge, color = MaterialTheme.colorScheme.primary)
                        Text(stringResource(credit.about), style = MaterialTheme.typography.bodySmall)
                        FlowRow {
                            TextButton(onClick = { context.startActivity(Intent(Intent.ACTION_VIEW, Uri.parse(credit.source))) }) {
                                Text(stringResource(R.string.credits_source))
                            }
                            credit.texts.forEach { file ->
                                TextButton(onClick = { onOpenText(file) }) { Text(file.removeSuffix(".txt")) }
                            }
                        }
                    }
                }
            }
        }
    }
}

/** One bundled text, as shipped (its header names where it came from). */
@Composable
internal fun LicenceTextScreen(file: String, onBack: () -> Unit) {
    val context = LocalContext.current
    var text by remember(file) { mutableStateOf<String?>(null) }
    LaunchedEffect(file) {
        text = withContext(Dispatchers.IO) {
            context.assets.open("$LICENCE_DIR/$file").bufferedReader().use { it.readText() }
        }
        Log.i(TAG, "credits: opened $LICENCE_DIR/$file (${text?.length} chars)")
    }
    Column(Modifier.fillMaxSize()) {
        TitleBar(file.removeSuffix(".txt"), onBack)
        val loaded = text ?: return@Column Loading()
        SelectionContainer {
            Text(
                loaded,
                fontFamily = FontFamily.Monospace,
                fontSize = 11.sp,
                lineHeight = 14.sp,
                // Licence texts are laid out for 80 columns: scroll sideways rather than rewrap.
                modifier = Modifier.fillMaxSize().verticalScroll(rememberScrollState()).horizontalScroll(rememberScrollState()).padding(16.dp),
                softWrap = false,
            )
        }
    }
}

@Composable
private fun TitleBar(title: String, onBack: () -> Unit) {
    Row(Modifier.fillMaxWidth().padding(end = 16.dp), verticalAlignment = Alignment.CenterVertically) {
        IconButton(onClick = onBack) {
            Icon(painterResource(R.drawable.ic_arrow_back), contentDescription = stringResource(R.string.cd_back))
        }
        Text(title, style = MaterialTheme.typography.titleLarge)
    }
}

private const val TAG = "MusicApp"
