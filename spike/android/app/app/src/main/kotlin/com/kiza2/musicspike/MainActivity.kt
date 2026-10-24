package com.kiza2.musicspike

import android.app.Activity
import android.content.Intent
import android.os.Bundle
import android.util.Log
import android.widget.TextView
import uniffi.music_ffi.coreVersion

/**
 * Spike 0.5: only starts [PlaybackService], which owns the core and the media
 * session, so playback does not depend on this activity being alive.
 */
class MainActivity : Activity() {
    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        NativeInit.init(applicationContext)
        val text = "music-core ${coreVersion()}: playback runs in PlaybackService"
        Log.i(TAG, text)
        setContentView(TextView(this).apply { this.text = text; textSize = 20f })
        startService(Intent(this, PlaybackService::class.java))
    }

    private companion object {
        const val TAG = "MusicSpike"
    }
}
