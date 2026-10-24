package com.kiza2.musicapp

import android.content.Context
import android.os.Environment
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
 */
internal object DownloadStorage {
    /** Null while shared storage is unavailable. */
    fun folder(context: Context): File? = context.getExternalFilesDir(Environment.DIRECTORY_MUSIC)
}
