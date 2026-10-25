package com.kiza2.musicapp.ui

import androidx.activity.compose.BackHandler
import androidx.annotation.DrawableRes
import androidx.annotation.StringRes
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.padding
import androidx.compose.material3.Icon
import androidx.compose.material3.NavigationBar
import androidx.compose.material3.NavigationBarItem
import androidx.compose.material3.Scaffold
import androidx.compose.material3.SnackbarHost
import androidx.compose.material3.SnackbarHostState
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.painterResource
import androidx.compose.ui.res.stringResource
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import com.kiza2.musicapp.CoreHost
import com.kiza2.musicapp.R

/**
 * The bottom navigation's destinations. T17-T19 replace a placeholder
 * ([comingIn]) with their screen in [AppShell]'s `when`.
 */
internal enum class Destination(
    @StringRes val label: Int,
    @DrawableRes val icon: Int,
    @StringRes val comingIn: Int?,
) {
    HOME(R.string.nav_home, R.drawable.ic_home, null),
    LIBRARY(R.string.nav_library, R.drawable.ic_library, R.string.coming_library),
    SEARCH(R.string.nav_search, R.drawable.ic_search, R.string.coming_search),
    PLAYLISTS(R.string.nav_playlists, R.drawable.ic_playlists, R.string.coming_playlists),
    SETTINGS(R.string.nav_settings, R.drawable.ic_settings, R.string.coming_settings),
}

/**
 * The app shell (T16): a destination above the now-playing bar and the
 * bottom navigation; the bar opens the full player, back closes it. The
 * core's error messages show as a snackbar on either.
 */
@Composable
fun AppShell(host: CoreHost) {
    var destination by rememberSaveable { mutableStateOf(Destination.HOME) }
    var playerOpen by rememberSaveable { mutableStateOf(false) }
    val nowPlaying = rememberNowPlaying(host.events)
    val services by host.services.collectAsStateWithLifecycle()
    val coverDir = services?.coverDir
    val snackbar = remember { SnackbarHostState() }

    LaunchedEffect(host) {
        host.events.errors.collect { snackbar.showSnackbar(it) }
    }

    val playPause = { host.call { it.player.togglePlayPause() } }
    val next = { host.call { it.player.nextTrack() } }

    if (playerOpen && nowPlaying != null) {
        BackHandler { playerOpen = false }
        FullPlayer(host, nowPlaying, coverDir, snackbar, onClose = { playerOpen = false })
        return
    }

    Scaffold(
        snackbarHost = { SnackbarHost(snackbar) },
        bottomBar = {
            Column {
                nowPlaying?.let {
                    NowPlayingBar(
                        it,
                        coverDir,
                        onOpen = { playerOpen = true },
                        onPlayPause = playPause,
                        onNext = next,
                    )
                }
                NavigationBar {
                    Destination.entries.forEach { item ->
                        NavigationBarItem(
                            selected = item == destination,
                            onClick = { destination = item },
                            icon = { Icon(painterResource(item.icon), contentDescription = null) },
                            label = { Text(stringResource(item.label)) },
                        )
                    }
                }
            }
        },
    ) { padding ->
        Box(Modifier.padding(padding).fillMaxSize()) {
            when (destination) {
                Destination.HOME -> HomeScreen(host)
                else -> destination.comingIn?.let { Message(stringResource(it)) }
            }
        }
    }
}
