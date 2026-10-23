package com.kiza2.musicspike

import android.content.Context

/**
 * Loads the Rust library and hands it the application [Context] before any
 * UniFFI call. JNA (used by the generated UniFFI bindings) dlopen()s
 * `libmusic_ffi.so` on its own but initialises nothing; cpal's AAudio
 * backend needs `ndk_context::android_context()` set first.
 */
object NativeInit {
    init {
        System.loadLibrary("music_ffi")
    }

    external fun init(context: Context)
}
