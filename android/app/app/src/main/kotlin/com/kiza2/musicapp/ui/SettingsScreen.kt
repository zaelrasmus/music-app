package com.kiza2.musicapp.ui

import android.content.ActivityNotFoundException
import android.content.Context
import android.content.Intent
import android.net.Uri
import android.provider.Settings as AndroidSettings
import android.text.format.DateFormat
import android.util.Log
import android.widget.Toast
import androidx.activity.compose.rememberLauncherForActivityResult
import androidx.activity.result.contract.ActivityResultContracts
import androidx.annotation.StringRes
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.rememberLazyListState
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.material3.AlertDialog
import androidx.compose.material3.Button
import androidx.compose.material3.CircularProgressIndicator
import androidx.compose.material3.FilterChip
import androidx.compose.material3.HorizontalDivider
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedButton
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.Switch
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
import androidx.compose.ui.res.pluralStringResource
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.text.input.KeyboardType
import androidx.compose.ui.unit.dp
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import androidx.lifecycle.viewmodel.compose.viewModel
import com.kiza2.musicapp.AppUpdates
import com.kiza2.musicapp.BuildConfig
import com.kiza2.musicapp.CoreHost
import com.kiza2.musicapp.R
import com.kiza2.musicapp.SharedMusic
import com.kiza2.musicapp.StorageFolder
import com.kiza2.musicapp.UpdateCheck
import com.kiza2.musicapp.UpdateFailure
import com.kiza2.musicapp.UpdateOutcome
import com.kiza2.musicapp.YTDLP_JS_RUNTIME_ON
import com.kiza2.musicapp.YtDlpUpdate
import com.yausername.youtubedl_android.YoutubeDL
import java.util.Date
import uniffi.music_ffi.CacheStats
import uniffi.music_ffi.FolderReport
import uniffi.music_ffi.RadioStatus
import uniffi.music_ffi.Settings
import uniffi.music_ffi.coreVersion

private val MIB = 1024UL * 1024UL

/** The desktop's cache sizes (src/lib/cache.svelte.ts); Other… sends any number. */
private val CACHE_LIMITS = listOf(256UL * MIB, 1024UL * MIB, 4096UL * MIB, 16384UL * MIB)

/** The desktop's suggested name for a library export. */
private const val LIBRARY_EXPORT_NAME = "music-library.musicapp"

/** The desktop's volume ceiling steps (loudness-settings.svelte). */
private val CEILINGS = listOf(
    0f to R.string.ceiling_full,
    -3f to R.string.ceiling_3,
    -6f to R.string.ceiling_6,
    -12f to R.string.ceiling_12,
)

/** The desktop's loudness targets (loudness-settings.svelte); the core clamps to its range. */
private val TARGETS = listOf(
    -18f to R.string.target_quiet,
    -14f to R.string.target_standard,
    -11f to R.string.target_loud,
    -9f to R.string.target_loudest,
)

/**
 * Settings (T19): the core's preferences and storage, music access, yt-dlp
 * and the decoder, and About with the credits. What each control shows is
 * the core's latest answer ([SettingsViewModel]); left out are the settings
 * the bridge has no command for (the library sort, the desktop's generic
 * UI settings) and the equaliser (D1). Library transfer exports to and
 * imports from documents picked with Android's file picker. [showAbout] (the update banner's
 * Details, T21) scrolls to About, then [onAboutShown] clears it.
 */
@Composable
internal fun SettingsScreen(
    host: CoreHost,
    onRequestMusicAccess: () -> Unit,
    onCredits: () -> Unit,
    showAbout: Boolean,
    onAboutShown: () -> Unit,
) {
    CoreGate(host) { SettingsContent(host, onRequestMusicAccess, onCredits, showAbout, onAboutShown) }
}

@Composable
private fun SettingsContent(
    host: CoreHost,
    onRequestMusicAccess: () -> Unit,
    onCredits: () -> Unit,
    showAbout: Boolean,
    onAboutShown: () -> Unit,
) {
    val model: SettingsViewModel = viewModel()
    val listState = rememberLazyListState()
    // Each time the tab is shown: folders and the grant change while away.
    LaunchedEffect(model) { model.refresh() }
    val settings = model.settings ?: return Loading()
    LaunchedEffect(showAbout) {
        if (showAbout) {
            listState.animateScrollToItem(listState.layoutInfo.totalItemsCount - 1)
            onAboutShown()
        }
    }
    LazyColumn(Modifier.fillMaxSize(), state = listState) {
        item { Text(stringResource(R.string.settings_title), style = MaterialTheme.typography.titleLarge, modifier = Modifier.padding(16.dp)) }
        item { PlaybackSection(model, settings) }
        item { RadioSection(model, settings, model.radio) }
        item { DownloadsSection(model) }
        item { CacheSection(model) }
        item { MusicAccessSection(host, onRequestMusicAccess) }
        item { TransferSection(model) }
        item { YtDlpSection(model) }
        item { AboutSection(onCredits) }
    }
}

// --- sections ---

@Composable
private fun PlaybackSection(model: SettingsViewModel, settings: Settings) {
    Section(R.string.settings_playback) {
        SwitchRow(R.string.setting_gapless, R.string.setting_gapless_detail, settings.gapless, model::setGapless)
        SwitchRow(R.string.setting_trim_silence, R.string.setting_trim_silence_detail, settings.trimSilence, model::setTrimSilence)
        SwitchRow(R.string.setting_normalize, R.string.setting_normalize_detail, settings.normalizeLoudness, model::setNormalize)
        if (settings.normalizeLoudness) {
            Choices(
                TARGETS.map { (lufs, label) -> stringResource(label) to (settings.targetLufs == lufs.toDouble()) },
                onChoose = { model.setTargetLufs(TARGETS[it].first) },
            )
        }
        Label(R.string.setting_ceiling, R.string.setting_ceiling_detail)
        Choices(
            CEILINGS.map { (db, label) -> stringResource(label) to (settings.volumeCeilingDb == db.toDouble()) },
            onChoose = { model.setVolumeCeiling(CEILINGS[it].first) },
        )
        SwitchRow(R.string.setting_keep_abandoned, R.string.setting_keep_abandoned_detail, settings.keepAbandoned, model::setKeepAbandoned)
    }
}

@Composable
private fun RadioSection(model: SettingsViewModel, settings: Settings, radio: RadioStatus?) {
    Section(R.string.settings_radio) {
        SwitchRow(R.string.setting_autoplay, R.string.setting_autoplay_detail, settings.autoplayRadio, model::setAutoplayRadio)
        radio?.let { status ->
            val line = when {
                status.busy -> stringResource(R.string.radio_busy)
                status.seededBy != null -> stringResource(R.string.radio_seeded_by, status.seededBy ?: "")
                else -> null
            }
            line?.let { Detail(it) }
            status.notice?.let { Detail(it) }
        }
    }
}

@Composable
private fun DownloadsSection(model: SettingsViewModel) {
    val folder = model.downloadFolder
    Section(R.string.settings_downloads) {
        folder?.let { FolderLines(it) }
        Choices(
            listOf(stringResource(R.string.folder_default) to (folder?.isDefault == true)) +
                model.downloadChoices.map { volumeLabel(it) to (folder?.isDefault == false && folder.path == it.path) },
            onChoose = { model.setDownloadFolder(if (it == 0) null else model.downloadChoices[it - 1].path) },
            enabled = !model.moving,
        )
        Detail(stringResource(R.string.folder_only_app_folders))
        Row(verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(8.dp)) {
            OutlinedButton(onClick = model::moveDownloads, enabled = !model.moving) { Text(stringResource(R.string.folder_move_downloads)) }
            if (model.moving) CircularProgressIndicator(Modifier.size(20.dp), strokeWidth = 2.dp)
        }
        model.moveReport?.let { report ->
            Detail(stringResource(R.string.folder_move_report, report.moved.toInt(), report.skipped.toInt(), report.failed.toInt()))
            report.problems.forEach { Detail(it, error = true) }
        }
    }
}

@Composable
private fun CacheSection(model: SettingsViewModel) {
    val stats = model.cacheStats
    val folder = model.cacheFolder
    var askingLimit by remember { mutableStateOf(false) }
    Section(R.string.settings_cache) {
        stats?.let { Detail(stringResource(R.string.cache_usage, formatBytes(it.usedBytes), formatBytes(it.limitBytes))) }
        Label(R.string.cache_limit, null)
        Choices(
            CACHE_LIMITS.map { formatBytes(it) to (stats?.limitBytes == it) } +
                (stringResource(R.string.cache_limit_other) to (stats != null && stats.limitBytes !in CACHE_LIMITS)),
            onChoose = { if (it < CACHE_LIMITS.size) model.setCacheLimit(CACHE_LIMITS[it]) else askingLimit = true },
        )
        model.limitAnswer?.let { answer ->
            if (answer.acceptedBytes != answer.requestedBytes) {
                Detail(stringResource(R.string.cache_limit_answer, formatBytes(answer.requestedBytes), formatBytes(answer.acceptedBytes)))
            }
        }
        OutlinedButton(onClick = model::clearCache, enabled = (stats?.usedBytes ?: 0UL) > 0UL) { Text(stringResource(R.string.cache_clear)) }
        Label(R.string.cache_folder, null)
        folder?.let { FolderLines(it) }
        Choices(
            listOf(stringResource(R.string.cache_folder_default) to (folder?.isDefault == true)) +
                model.cacheChoices.map { volumeLabel(it) to (folder?.isDefault == false && folder.path == it.path) },
            onChoose = { model.setCacheFolder(if (it == 0) null else model.cacheChoices[it - 1].path) },
            enabled = !model.moving,
        )
        model.cacheMove?.let { Detail(stringResource(R.string.cache_move_report, it.moved.toInt(), it.dropped.toInt())) }
    }
    if (askingLimit) {
        CacheLimitDialog(stats, onDismiss = { askingLimit = false }, onSet = { model.setCacheLimit(it); askingLimit = false })
    }
}

@Composable
private fun MusicAccessSection(host: CoreHost, onRequestMusicAccess: () -> Unit) {
    val granted by host.musicAccess.collectAsStateWithLifecycle()
    val context = LocalContext.current
    Section(R.string.settings_music_access) {
        Text(stringResource(if (granted) R.string.music_access_on else R.string.music_access_off), style = MaterialTheme.typography.bodyLarge)
        Detail(stringResource(R.string.music_access_detail, SharedMusic.folder().absolutePath, SharedMusic.permission.substringAfterLast('.')))
        Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
            if (!granted) Button(onClick = onRequestMusicAccess) { Text(stringResource(R.string.library_access_allow)) }
            // Revoking, or granting after two refusals, is only possible there.
            OutlinedButton(onClick = { context.openAppSettings() }) { Text(stringResource(R.string.library_access_settings)) }
        }
    }
}

/**
 * Export and import of the library file (library-transfer T5). A cancelled
 * picker answers null, which does nothing. `.musicapp` has no registered
 * type, so the import picker offers every file.
 */
@Composable
private fun TransferSection(model: SettingsViewModel) {
    val pickExport =
        rememberLauncherForActivityResult(ActivityResultContracts.CreateDocument(MUSICAPP_MIME)) { uri -> uri?.let(model::exportLibrary) }
    val pickImport =
        rememberLauncherForActivityResult(ActivityResultContracts.OpenDocument()) { uri -> uri?.let(model::importLibraryFile) }
    Section(R.string.settings_transfer) {
        Detail(stringResource(R.string.transfer_detail))
        FlowRow(verticalArrangement = Arrangement.spacedBy(8.dp), horizontalArrangement = Arrangement.spacedBy(8.dp)) {
            OutlinedButton(onClick = { pickExport.launch(LIBRARY_EXPORT_NAME) }, enabled = !model.transferring) {
                Text(stringResource(R.string.transfer_export_library))
            }
            OutlinedButton(onClick = { pickImport.launch(arrayOf("*/*")) }, enabled = !model.transferring) {
                Text(stringResource(R.string.transfer_import))
            }
            if (model.transferring) CircularProgressIndicator(Modifier.size(20.dp).align(Alignment.CenterVertically), strokeWidth = 2.dp)
        }
    }
}

@Composable
private fun YtDlpSection(model: SettingsViewModel) {
    val updating by model.ytDlpUpdating.collectAsStateWithLifecycle()
    val last by model.lastYtDlpUpdate.collectAsStateWithLifecycle()
    val decoder = model.decoder
    Section(R.string.settings_ytdlp) {
        Text(
            model.ytDlpVersion?.let { stringResource(R.string.ytdlp_version, it) } ?: stringResource(R.string.ytdlp_version_bundled),
            style = MaterialTheme.typography.bodyLarge,
        )
        // Its versionName is "yt-dlp <version>": only shown if it says more.
        model.ytDlpVersionName?.takeIf { name -> model.ytDlpVersion?.let { it !in name } ?: true }?.let { Detail(it) }
        last?.let { Detail(updateLine(LocalContext.current, it), error = it.status == null) }
        Row(verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(8.dp)) {
            OutlinedButton(onClick = model::updateYtDlp, enabled = !updating) { Text(stringResource(R.string.ytdlp_update_now)) }
            if (updating) {
                CircularProgressIndicator(Modifier.size(20.dp), strokeWidth = 2.dp)
                Text(stringResource(R.string.ytdlp_updating), style = MaterialTheme.typography.bodySmall)
            }
        }
        Detail(stringResource(if (YTDLP_JS_RUNTIME_ON) R.string.ytdlp_js_runtime_on else R.string.ytdlp_js_runtime_off))
        Label(R.string.decoder_title, null)
        decoder?.let {
            if (it.present) {
                Detail(stringResource(R.string.decoder_present, it.path ?: ""))
            } else {
                Detail(it.message ?: stringResource(R.string.decoder_missing), error = true)
            }
        }
    }
}

/** About, with the update check (T21): its button, its last answer, a newer build's notes and Download. */
@Composable
private fun AboutSection(onCredits: () -> Unit) {
    val context = LocalContext.current
    val checking by AppUpdates.checking.collectAsStateWithLifecycle()
    val check by AppUpdates.last.collectAsStateWithLifecycle()
    Section(R.string.settings_about) {
        Detail(stringResource(R.string.about_app_version, BuildConfig.VERSION_NAME, BuildConfig.VERSION_CODE))
        Row(verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(8.dp)) {
            OutlinedButton(onClick = { AppUpdates.checkNow(context) }, enabled = !checking) { Text(stringResource(R.string.updates_check_now)) }
            if (checking) {
                CircularProgressIndicator(Modifier.size(20.dp), strokeWidth = 2.dp)
                Text(stringResource(R.string.updates_checking), style = MaterialTheme.typography.bodySmall)
            }
        }
        check?.let { UpdateLines(it) }
        Detail(stringResource(R.string.about_core_version, coreVersion()))
        Detail(stringResource(R.string.about_youtubedl_android_version, BuildConfig.YOUTUBEDL_ANDROID_VERSION))
        OutlinedButton(onClick = onCredits) { Text(stringResource(R.string.credits_title)) }
    }
}

// --- pieces ---

@Composable
private fun Section(@StringRes title: Int, content: @Composable () -> Unit) {
    HorizontalDivider()
    Column(Modifier.fillMaxWidth().padding(horizontal = 16.dp, vertical = 12.dp), verticalArrangement = Arrangement.spacedBy(8.dp)) {
        Text(stringResource(title), style = MaterialTheme.typography.titleSmall, color = MaterialTheme.colorScheme.primary)
        content()
    }
}

@Composable
private fun SwitchRow(@StringRes title: Int, @StringRes detail: Int, checked: Boolean, onChange: (Boolean) -> Unit) {
    Row(
        Modifier.fillMaxWidth().clickable { onChange(!checked) },
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.spacedBy(16.dp),
    ) {
        Column(Modifier.weight(1f)) {
            Text(stringResource(title), style = MaterialTheme.typography.bodyLarge)
            Text(stringResource(detail), style = MaterialTheme.typography.bodySmall, color = MaterialTheme.colorScheme.onSurfaceVariant)
        }
        Switch(checked = checked, onCheckedChange = onChange)
    }
}

@Composable
private fun Label(@StringRes title: Int, @StringRes detail: Int?) {
    Column {
        Text(stringResource(title), style = MaterialTheme.typography.bodyLarge)
        detail?.let { Text(stringResource(it), style = MaterialTheme.typography.bodySmall, color = MaterialTheme.colorScheme.onSurfaceVariant) }
    }
}

@Composable
private fun Detail(text: String, error: Boolean = false) {
    Text(
        text,
        style = MaterialTheme.typography.bodySmall,
        color = if (error) MaterialTheme.colorScheme.error else MaterialTheme.colorScheme.onSurfaceVariant,
    )
}

/** One chip per choice: its label and whether the core's value is that choice. */
@Composable
private fun Choices(choices: List<Pair<String, Boolean>>, onChoose: (Int) -> Unit, enabled: Boolean = true) {
    FlowRow(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
        choices.forEachIndexed { index, (label, selected) ->
            FilterChip(selected = selected, onClick = { onChoose(index) }, label = { Text(label) }, enabled = enabled)
        }
    }
}

@Composable
private fun FolderLines(folder: FolderReport) {
    Text(folder.path, style = MaterialTheme.typography.bodyMedium)
    Detail(
        joinDetails(
            pluralStringResource(R.plurals.downloads_folder_files, folder.fileCount.toInt(), folder.fileCount.toInt()),
            folder.usedBytes?.let { formatBytes(it) },
            if (folder.isDefault) stringResource(R.string.downloads_folder_default) else null,
        ) ?: "",
    )
}

@Composable
private fun volumeLabel(folder: StorageFolder): String = folder.volume ?: folder.path

@Composable
private fun CacheLimitDialog(stats: CacheStats?, onDismiss: () -> Unit, onSet: (ULong) -> Unit) {
    var text by remember { mutableStateOf(stats?.let { (it.limitBytes / MIB).toString() } ?: "") }
    val megabytes = text.trim().toULongOrNull()
    AlertDialog(
        onDismissRequest = onDismiss,
        title = { Text(stringResource(R.string.cache_limit_dialog_title)) },
        text = {
            OutlinedTextField(
                value = text,
                onValueChange = { text = it },
                label = { Text(stringResource(R.string.cache_limit_dialog_field)) },
                singleLine = true,
                keyboardOptions = KeyboardOptions(keyboardType = KeyboardType.Number),
            )
        },
        // Any number: the core answers with the limit it accepted.
        confirmButton = { TextButton(onClick = { megabytes?.let { onSet(it * MIB) } }, enabled = megabytes != null) { Text(stringResource(R.string.cache_limit_dialog_set)) } },
        dismissButton = { TextButton(onClick = onDismiss) { Text(stringResource(R.string.edit_cancel)) } },
    )
}

@Composable
private fun UpdateLines(check: UpdateCheck) {
    val context = LocalContext.current
    val time = DateFormat.getTimeFormat(context).format(Date(check.finishedAtMs))
    when (val outcome = check.outcome) {
        is UpdateOutcome.Available -> {
            val release = outcome.release
            Text(stringResource(R.string.updates_available, release.versionName, release.versionCode), style = MaterialTheme.typography.bodyLarge)
            if (release.notes.isNotBlank()) {
                Label(R.string.updates_notes, null)
                // GitHub's text is Markdown; shown as it is.
                Detail(release.notes.trim())
            }
            Button(onClick = { context.openInBrowser(release.downloadUrl) }) { Text(stringResource(R.string.updates_download)) }
            Detail(stringResource(R.string.updates_download_detail, release.apkName))
        }
        is UpdateOutcome.UpToDate -> Detail(
            outcome.newest?.let { stringResource(R.string.updates_up_to_date, it.versionName, time) }
                ?: stringResource(R.string.updates_no_release, time),
        )
        is UpdateOutcome.Failed -> Detail(
            when (outcome.reason) {
                UpdateFailure.NETWORK -> stringResource(R.string.updates_failed_network, time)
                UpdateFailure.TIMEOUT -> stringResource(R.string.updates_failed_timeout, time)
                // GitHub's unauthenticated limit answers 403 or 429.
                UpdateFailure.HTTP -> if (outcome.httpStatus == 403 || outcome.httpStatus == 429) {
                    stringResource(R.string.updates_failed_rate_limit, time)
                } else {
                    stringResource(R.string.updates_failed_http, outcome.httpStatus ?: 0, time)
                }
                UpdateFailure.BAD_ANSWER -> stringResource(R.string.updates_failed_answer, time)
            },
            error = true,
        )
    }
}

/** The browser (or whatever handles the link) at [url]; the APK download and install are Android's. */
private fun Context.openInBrowser(url: String) {
    try {
        startActivity(Intent(Intent.ACTION_VIEW, Uri.parse(url)))
    } catch (e: ActivityNotFoundException) {
        Log.w("MusicApp", "update: no app opens $url: $e")
        Toast.makeText(this, getString(R.string.updates_no_browser), Toast.LENGTH_LONG).show()
    }
}

private fun updateLine(context: Context, update: YtDlpUpdate): String {
    val time = DateFormat.getTimeFormat(context).format(Date(update.finishedAtMs))
    val trigger = context.getString(if (update.trigger == "manual") R.string.ytdlp_trigger_manual else R.string.ytdlp_trigger_startup)
    return when (update.status) {
        YoutubeDL.UpdateStatus.DONE -> context.getString(R.string.ytdlp_update_done, update.versionAfter ?: "", trigger, time)
        YoutubeDL.UpdateStatus.ALREADY_UP_TO_DATE -> context.getString(R.string.ytdlp_update_current, trigger, time)
        null -> context.getString(R.string.ytdlp_update_failed, update.error ?: "", trigger, time)
    }
}

/** Binary units, as the desktop's cache panel and the core's sizes (MiB, GiB). */
internal fun formatBytes(bytes: ULong): String {
    val value = bytes.toDouble()
    return when {
        value < MIB.toDouble() -> "${(value / 1024).toLong()} KB"
        value < 1024 * MIB.toDouble() -> "${(value / MIB.toDouble()).toLong()} MB"
        else -> String.format(java.util.Locale.ROOT, "%.1f GB", value / (1024 * MIB.toDouble()))
    }
}

/** The app's page in the system settings, where a permission can be granted or revoked. */
internal fun Context.openAppSettings() {
    startActivity(Intent(AndroidSettings.ACTION_APPLICATION_DETAILS_SETTINGS, Uri.fromParts("package", packageName, null)))
}
