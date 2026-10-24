package com.kiza2.musicapp

import android.Manifest
import android.content.Context
import android.content.pm.PackageManager
import android.os.Build
import android.os.Environment
import java.io.File

/**
 * The shared music folder and the permission that lets the core read it by
 * path (D6): the scanner, the tag reader and ffmpeg all open file paths, and
 * with this permission Android serves audio files under shared storage to
 * plain file access. Anything outside media storage would need a
 * `LibrarySource` port instead; not needed so far.
 */
internal object SharedMusic {
    /** `READ_MEDIA_AUDIO` from Android 13; before it, the broad storage read. */
    val permission: String =
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.TIRAMISU) {
            Manifest.permission.READ_MEDIA_AUDIO
        } else {
            Manifest.permission.READ_EXTERNAL_STORAGE
        }

    fun isGranted(context: Context): Boolean =
        context.checkSelfPermission(permission) == PackageManager.PERMISSION_GRANTED

    /**
     * `/storage/emulated/0/Music` on a typical device. The deprecated getter is
     * the one that returns a path, which is what the core takes.
     */
    @Suppress("DEPRECATION")
    fun folder(): File = Environment.getExternalStoragePublicDirectory(Environment.DIRECTORY_MUSIC)
}
