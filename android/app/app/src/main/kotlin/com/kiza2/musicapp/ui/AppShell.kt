package com.kiza2.musicapp.ui

import androidx.annotation.DrawableRes
import androidx.annotation.StringRes
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.consumeWindowInsets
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
import androidx.compose.runtime.remember
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.painterResource
import androidx.compose.ui.res.stringResource
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import androidx.navigation.NavDestination.Companion.hierarchy
import androidx.navigation.NavGraph.Companion.findStartDestination
import androidx.navigation.NavHostController
import androidx.navigation.compose.NavHost
import androidx.navigation.compose.composable
import androidx.navigation.compose.currentBackStackEntryAsState
import androidx.navigation.compose.rememberNavController
import com.kiza2.musicapp.CoreHost
import com.kiza2.musicapp.R

/**
 * The bottom navigation's tabs, each a destination with its own back stack
 * (T17). T18 and T19 replace a placeholder ([comingIn]) with their screen
 * in [AppShell]'s graph.
 */
internal enum class Destination(
    val route: String,
    @StringRes val label: Int,
    @DrawableRes val icon: Int,
    @StringRes val comingIn: Int?,
) {
    HOME("home", R.string.nav_home, R.drawable.ic_home, null),
    LIBRARY("library", R.string.nav_library, R.drawable.ic_library, null),
    SEARCH("search", R.string.nav_search, R.drawable.ic_search, null),
    PLAYLISTS("playlists", R.string.nav_playlists, R.drawable.ic_playlists, R.string.coming_playlists),
    SETTINGS("settings", R.string.nav_settings, R.drawable.ic_settings, R.string.coming_settings),
}

/** The full player: above whichever tab opened it, which back returns to as it was. */
private const val PLAYER_ROUTE = "player"

/**
 * The app shell (T16, navigation T17): the tabs above the now-playing bar
 * and the bottom navigation. Switching tabs saves the one left (its scroll,
 * its loaded list) and restores the one chosen; the bar opens the full
 * player as a destination on top, and back closes it. The core's error
 * messages show as a snackbar on every screen.
 */
@Composable
fun AppShell(host: CoreHost, onRequestMusicAccess: () -> Unit) {
    val navController = rememberNavController()
    val backStackEntry by navController.currentBackStackEntryAsState()
    val onPlayer = backStackEntry?.destination?.route == PLAYER_ROUTE
    val nowPlaying = rememberNowPlaying(host.events)
    val services by host.services.collectAsStateWithLifecycle()
    val coverDir = services?.coverDir
    val snackbar = remember { SnackbarHostState() }

    LaunchedEffect(host) {
        host.events.errors.collect { snackbar.showSnackbar(it) }
    }

    Scaffold(
        // The full player draws its own host for the same state.
        snackbarHost = { if (!onPlayer) SnackbarHost(snackbar) },
        bottomBar = {
            if (!onPlayer) {
                Column {
                    nowPlaying?.let {
                        NowPlayingBar(
                            it,
                            coverDir,
                            onOpen = { navController.navigate(PLAYER_ROUTE) { launchSingleTop = true } },
                            onPlayPause = { host.call { core -> core.player.togglePlayPause() } },
                            onNext = { host.call { core -> core.player.nextTrack() } },
                        )
                    }
                    NavigationBar {
                        Destination.entries.forEach { item ->
                            NavigationBarItem(
                                selected = backStackEntry?.destination?.hierarchy?.any { it.route == item.route } == true,
                                onClick = { navController.showTab(item) },
                                icon = { Icon(painterResource(item.icon), contentDescription = null) },
                                label = { Text(stringResource(item.label)) },
                            )
                        }
                    }
                }
            }
        },
    ) { padding ->
        NavHost(
            navController,
            startDestination = Destination.HOME.route,
            // Consumed, so the full player's own Scaffold does not pad again.
            modifier = Modifier.padding(padding).consumeWindowInsets(padding),
        ) {
            composable(Destination.HOME.route) { HomeScreen(host) }
            composable(Destination.LIBRARY.route) { LibraryScreen(host, onRequestMusicAccess) }
            composable(Destination.SEARCH.route) { SearchScreen(host) }
            listOf(Destination.PLAYLISTS, Destination.SETTINGS).forEach { tab ->
                composable(tab.route) { tab.comingIn?.let { Message(stringResource(it)) } }
            }
            composable(PLAYER_ROUTE) { PlayerDestination(host, snackbar, onClose = { navController.popBackStack() }) }
        }
    }
}

/** Reads what is playing itself, so the graph above never captures a value that changes. */
@Composable
private fun PlayerDestination(host: CoreHost, snackbar: SnackbarHostState, onClose: () -> Unit) {
    val nowPlaying = rememberNowPlaying(host.events)
    val services by host.services.collectAsStateWithLifecycle()
    if (nowPlaying == null) {
        // Nothing current any more (the queue was cleared): back to the tab.
        LaunchedEffect(Unit) { onClose() }
        return
    }
    FullPlayer(host, nowPlaying, services?.coverDir, snackbar, onClose = onClose)
}

/**
 * The usual bottom-navigation move: one entry per tab above the start
 * destination, the one left saved and the one chosen restored.
 */
private fun NavHostController.showTab(tab: Destination) {
    navigate(tab.route) {
        popUpTo(graph.findStartDestination().id) { saveState = true }
        launchSingleTop = true
        restoreState = true
    }
}
