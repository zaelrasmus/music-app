package com.kiza2.musicapp

import android.app.Application

/**
 * Holds the process's one [CoreHost] (T16). The activity and the
 * [PlaybackService] each start it; whichever comes first builds the core,
 * the other gets the same one.
 */
class MusicApp : Application() {
    val coreHost: CoreHost by lazy { CoreHost(this) }
}
