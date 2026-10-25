package com.kiza2.musicapp

import android.media.MediaMetadata
import android.media.session.MediaController
import android.os.Handler
import android.os.Looper
import android.util.Log
import androidx.media3.common.util.UnstableApi
import androidx.media3.session.MediaSession
import androidx.media3.session.MediaSessionService

/**
 * 0.5: owns the [MediaSession] and its [CorePlayer], so playback survives the
 * activity being destroyed and system controls (notification, lock screen,
 * Bluetooth) reach the core. The core itself is the process's one
 * [CoreHost] (T16), which the screens use too: this service attaches its
 * player to the host's event stream and drives the same [PlayerRepository].
 */
@UnstableApi
class PlaybackService : MediaSessionService() {
    private lateinit var corePlayer: CorePlayer
    private lateinit var mediaSession: MediaSession
    private lateinit var host: CoreHost
    private var metadataLog: Pair<MediaController, MediaController.Callback>? = null
    @Volatile private var destroyed = false

    override fun onCreate() {
        super.onCreate()
        host = (application as MusicApp).coreHost

        // The session needs a player now; the core may arrive later, from
        // the host's init thread.
        corePlayer = CorePlayer(this, Looper.getMainLooper())
        mediaSession = MediaSession.Builder(this, corePlayer).build()
        addSession(mediaSession)
        logPlatformMetadata()

        host.events.attach(corePlayer)
        host.start()
        host.whenReady { services ->
            if (destroyed) return@whenReady
            corePlayer.setPlayer(services.player)
            // T13: queue rows name their artwork by cover key.
            corePlayer.setCoverDir(services.coverDir)
        }
    }

    override fun onGetSession(controllerInfo: MediaSession.ControllerInfo): MediaSession = mediaSession

    override fun onDestroy() {
        destroyed = true
        host.events.detach(corePlayer)
        metadataLog?.let { (controller, callback) -> controller.unregisterCallback(callback) }
        corePlayer.release()
        mediaSession.release()
        super.onDestroy()
    }

    /**
     * T13: logs the metadata the platform session publishes -- what the
     * notification, lock screen and Bluetooth/car controllers read -- as a
     * controller outside the app would see it. Shell tools show only the title.
     */
    private fun logPlatformMetadata() {
        val controller = MediaController(this, mediaSession.platformToken)
        val callback =
            object : MediaController.Callback() {
                override fun onMetadataChanged(metadata: MediaMetadata?) {
                    if (metadata == null) {
                        Log.i(TAG, "platform metadata: none")
                        return
                    }
                    // Media3 puts the loaded bitmap here, not under METADATA_KEY_ART.
                    val art = metadata.getBitmap(MediaMetadata.METADATA_KEY_ALBUM_ART)
                    Log.i(
                        TAG,
                        "platform metadata: title=${metadata.getString(MediaMetadata.METADATA_KEY_TITLE)} " +
                            "artist=${metadata.getString(MediaMetadata.METADATA_KEY_ARTIST)} " +
                            "durationMs=${metadata.getLong(MediaMetadata.METADATA_KEY_DURATION)} " +
                            "art=${art?.let { "${it.width}x${it.height}" }} " +
                            "artUri=${metadata.getString(MediaMetadata.METADATA_KEY_ART_URI)}",
                    )
                }
            }
        controller.registerCallback(callback, Handler(mainLooper))
        metadataLog = controller to callback
    }

    private companion object {
        const val TAG = "MusicApp"
    }
}

