package com.kiza2.musicapp

import android.app.Activity
import android.content.Intent
import android.content.pm.PackageManager
import android.os.Bundle
import android.util.Log
import android.widget.TextView
import uniffi.music_ffi.coreVersion

/**
 * Only starts [PlaybackService], which owns the core and the media
 * session, so playback does not depend on this activity being alive. Also
 * asks for the shared music folder (D6); a grant is passed on to the service.
 */
class MainActivity : Activity() {
    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        NativeInit.init(applicationContext)
        val text = "music-core ${coreVersion()}: playback runs in PlaybackService"
        Log.i(TAG, text)
        setContentView(TextView(this).apply { this.text = text; textSize = 20f })
        startService(Intent(this, PlaybackService::class.java))

        if (SharedMusic.isGranted(this)) {
            Log.i(TAG, "music access: ${SharedMusic.permission} already granted")
        } else {
            Log.i(TAG, "music access: requesting ${SharedMusic.permission}")
            requestPermissions(arrayOf(SharedMusic.permission), REQUEST_MUSIC)
        }
    }

    override fun onRequestPermissionsResult(requestCode: Int, permissions: Array<out String>, grantResults: IntArray) {
        super.onRequestPermissionsResult(requestCode, permissions, grantResults)
        if (requestCode != REQUEST_MUSIC) return
        val granted = grantResults.firstOrNull() == PackageManager.PERMISSION_GRANTED
        Log.i(TAG, "music access: ${SharedMusic.permission} granted=$granted")
        if (granted) {
            startService(
                Intent(this, PlaybackService::class.java).setAction(PlaybackService.ACTION_MUSIC_ACCESS_GRANTED),
            )
        }
    }

    private companion object {
        const val TAG = "MusicApp"
        const val REQUEST_MUSIC = 1
    }
}
