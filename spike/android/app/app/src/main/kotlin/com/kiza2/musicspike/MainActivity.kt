package com.kiza2.musicspike

import android.app.Activity
import android.os.Bundle
import android.util.Log
import android.widget.TextView
import uniffi.music_ffi.coreVersion

/** Spike 0.3: one Rust call returns into Kotlin. */
class MainActivity : Activity() {
    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        val text = try {
            "music-core ${coreVersion()}"
        } catch (e: Throwable) {
            "load failed: $e"
        }
        Log.i(TAG, text)
        setContentView(TextView(this).apply { this.text = text; textSize = 24f })
    }

    private companion object {
        const val TAG = "MusicSpike"
    }
}
