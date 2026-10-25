package com.kiza2.musicapp

import android.content.BroadcastReceiver
import android.content.Context
import android.content.Intent
import android.content.IntentFilter
import android.media.AudioManager
import android.os.Build
import android.os.Handler
import android.util.Log
import uniffi.music_ffi.PlaybackState

/**
 * "Becoming noisy": Android's broadcast that the audio output is about to
 * move to the speaker (wired headphones unplugged, a Bluetooth headset
 * disconnected). Media3 handles it only for its own ExoPlayer, so the core's
 * player listens itself and pauses.
 *
 * Listens only while the core is playing, as Android expects of a media app.
 * Like [CoreAudioFocus], driven by the core's state and run on the player's
 * Looper: [onCoreState] is called from there and the broadcast is delivered
 * on [handler].
 */
class CoreBecomingNoisy(
    private val context: Context,
    private val handler: Handler,
    private val pause: () -> Unit,
) {
    private val filter = IntentFilter(AudioManager.ACTION_AUDIO_BECOMING_NOISY)

    private val receiver =
        object : BroadcastReceiver() {
            override fun onReceive(context: Context, intent: Intent) {
                if (intent.action != AudioManager.ACTION_AUDIO_BECOMING_NOISY) return
                Log.i(TAG, "audio becoming noisy -> pause")
                pause()
            }
        }

    private var registered = false

    fun onCoreState(state: PlaybackState) {
        if (state == PlaybackState.PLAYING) register() else release()
    }

    fun release() {
        if (!registered) return
        context.unregisterReceiver(receiver)
        registered = false
        Log.i(TAG, "becoming noisy: stopped listening")
    }

    private fun register() {
        if (registered) return
        // A system broadcast, so it still arrives with the receiver closed to
        // other apps.
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.TIRAMISU) {
            context.registerReceiver(receiver, filter, null, handler, Context.RECEIVER_NOT_EXPORTED)
        } else {
            context.registerReceiver(receiver, filter, null, handler)
        }
        registered = true
        Log.i(TAG, "becoming noisy: listening")
    }

    private companion object {
        const val TAG = "MusicApp"
    }
}
