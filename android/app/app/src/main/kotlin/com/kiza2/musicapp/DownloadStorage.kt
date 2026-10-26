package com.kiza2.musicapp

import android.content.Context
import android.os.Environment
import android.os.storage.StorageManager
import java.io.File

/**
 * Where downloads go on Android (T10): the app's own music folder on shared
 * storage, `Android/data/<package>/files/Music`. It needs no permission,
 * yt-dlp and ffmpeg write to it by path, and a file manager or USB can see
 * it; it goes with the app on uninstall.
 *
 * Not the shared Music folder: that is a library folder (D6), and the core
 * refuses a download folder that is, holds or sits in one (downloads would
 * otherwise be scanned in again as local files). Not the core's own default
 * either (`downloads` under the app's internal files dir), which nothing
 * outside the app can reach.
 *
 * Settings (T19) offers only folders the core can write by plain path: the
 * app's own folders, one per storage volume (an SD card has its own). A
 * system folder picker answers with a `content://` tree, which the core's
 * path-based downloads, cache and ffmpeg cannot write to without a SAF
 * writer, so there is no free choice of folder.
 */
internal object DownloadStorage {
    /** Null while shared storage is unavailable. */
    fun folder(context: Context): File? = context.getExternalFilesDir(Environment.DIRECTORY_MUSIC)

    /** The app's music folder on every mounted volume, the primary one first. */
    fun volumeFolders(context: Context): List<StorageFolder> =
        context.getExternalFilesDirs(Environment.DIRECTORY_MUSIC).filterNotNull().map { StorageFolder(context, it) }

    /**
     * A folder for the streaming cache on every mounted volume: `audio` in the
     * app's external cache dir, so the cache's eviction only ever sees its own
     * files.
     */
    fun cacheVolumeFolders(context: Context): List<StorageFolder> =
        context.externalCacheDirs.filterNotNull().map { StorageFolder(context, File(it, "audio"), volumeOf = it) }
}

/** An app-owned folder and the name of the volume it is on ("SD card"). */
internal class StorageFolder(context: Context, folder: File, volumeOf: File = folder) {
    val path: String = folder.absolutePath

    // Looked up by a folder that exists ([folder] may not yet).
    val volume: String? =
        context.getSystemService(StorageManager::class.java)?.getStorageVolume(volumeOf)?.getDescription(context)
}
