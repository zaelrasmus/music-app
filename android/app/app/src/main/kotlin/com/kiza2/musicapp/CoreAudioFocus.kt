package com.kiza2.musicapp

import android.content.Context
import android.media.AudioAttributes
import android.media.AudioFocusRequest
import android.media.AudioManager
import android.os.Handler
import android.util.Log
import uniffi.music_ffi.PlaybackState

/**
 * Audio focus for the core's player. Media3 only manages focus for its own
 * ExoPlayer; a custom player has to ask Android itself, or it plays on top of
 * every other app (found on the real-phone check).
 *
 * Driven by the core's state, so every way playback starts -- the app, the
 * notification, a headset button -- asks for focus the same way. Runs on the
 * player's Looper: [onCoreState] is called from there and focus changes are
 * delivered on [handler].
 */
class CoreAudioFocus(
    context: Context,
    handler: Handler,
    private val pause: () -> Unit,
    private val resume: () -> Unit,
) {
    private val audioManager = context.getSystemService(AudioManager::class.java)

    // Pauses where a duck is asked for. Android ducks an app by itself only
    // for players it can turn down, and the core plays through AAudio (cpal),
    // which it never ducks ("not ducking player ... due to type:AAudio").
    // Ducking through the core's volume would save the lowered volume as the
    // listener's setting.
    private val request =
        AudioFocusRequest.Builder(AudioManager.AUDIOFOCUS_GAIN)
            .setWillPauseWhenDucked(true)
            .setAudioAttributes(
                AudioAttributes.Builder()
                    .setUsage(AudioAttributes.USAGE_MEDIA)
                    .setContentType(AudioAttributes.CONTENT_TYPE_MUSIC)
                    .build(),
            )
            .setOnAudioFocusChangeListener(::onFocusChange, handler)
            .build()

    // Null until the core reports its first state.
    private var lastState: PlaybackState? = null
    private var held = false
    private var resumeOnGain = false

    fun onCoreState(state: PlaybackState) {
        val wasPlaying = lastState == PlaybackState.PLAYING
        lastState = state
        when {
            state == PlaybackState.PLAYING && !wasPlaying -> acquire()
            state == PlaybackState.STOPPED -> release()
        }
    }

    fun release() {
        if (held) audioManager.abandonAudioFocusRequest(request)
        held = false
        resumeOnGain = false
    }

    private fun acquire() {
        // Starting to play again cancels any pending "resume when focus
        // returns": the user has already decided.
        resumeOnGain = false
        val result = audioManager.requestAudioFocus(request)
        Log.i(TAG, "audio focus request -> ${describeResult(result)}")
        if (result == AudioManager.AUDIOFOCUS_REQUEST_GRANTED) {
            held = true
        } else {
            // Refused, e.g. during a call: do not play over it.
            pause()
        }
    }

    private fun onFocusChange(change: Int) {
        Log.i(TAG, "audio focus change -> ${describeChange(change)} (state=$lastState)")
        when (change) {
            AudioManager.AUDIOFOCUS_LOSS -> {
                // Another app took over for good. Give focus up; pressing play
                // asks for it again.
                held = false
                resumeOnGain = false
                if (lastState == PlaybackState.PLAYING) pause()
            }
            AudioManager.AUDIOFOCUS_LOSS_TRANSIENT,
            AudioManager.AUDIOFOCUS_LOSS_TRANSIENT_CAN_DUCK -> {
                if (lastState == PlaybackState.PLAYING) {
                    resumeOnGain = true
                    pause()
                }
            }
            AudioManager.AUDIOFOCUS_GAIN -> {
                held = true
                if (resumeOnGain) {
                    resumeOnGain = false
                    resume()
                }
            }
        }
    }

    private fun describeResult(result: Int) =
        when (result) {
            AudioManager.AUDIOFOCUS_REQUEST_GRANTED -> "granted"
            AudioManager.AUDIOFOCUS_REQUEST_FAILED -> "failed"
            AudioManager.AUDIOFOCUS_REQUEST_DELAYED -> "delayed"
            else -> "unknown($result)"
        }

    private fun describeChange(change: Int) =
        when (change) {
            AudioManager.AUDIOFOCUS_GAIN -> "gain"
            AudioManager.AUDIOFOCUS_LOSS -> "loss"
            AudioManager.AUDIOFOCUS_LOSS_TRANSIENT -> "loss transient"
            AudioManager.AUDIOFOCUS_LOSS_TRANSIENT_CAN_DUCK -> "loss transient, can duck"
            else -> "unknown($change)"
        }

    private companion object {
        const val TAG = "MusicApp"
    }
}
