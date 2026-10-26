package com.kiza2.musicapp.ui

import android.net.Uri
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
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.res.painterResource
import androidx.compose.ui.res.stringResource
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import androidx.navigation.NavDestination.Companion.hierarchy
import androidx.navigation.NavGraph.Companion.findStartDestination
import androidx.navigation.NavHostController
import androidx.navigation.NavType
import androidx.navigation.compose.NavHost
import androidx.navigation.compose.composable
import androidx.navigation.compose.currentBackStackEntryAsState
import androidx.navigation.compose.navigation
import androidx.navigation.compose.rememberNavController
import androidx.navigation.navArgument
import com.kiza2.musicapp.AppUpdates
import com.kiza2.musicapp.CoreHost
import com.kiza2.musicapp.R
import com.kiza2.musicapp.UpdateOutcome

/**
 * The bottom navigation's tabs, each a destination with its own back stack
 * (T17). Playlists (T18) and Settings (T19) are nested graphs, so the tab
 * stays selected on the screens they open.
 */
internal enum class Destination(
    val route: String,
    @StringRes val label: Int,
    @DrawableRes val icon: Int,
) {
    HOME("home", R.string.nav_home, R.drawable.ic_home),
    LIBRARY("library", R.string.nav_library, R.drawable.ic_library),
    SEARCH("search", R.string.nav_search, R.drawable.ic_search),
    PLAYLISTS("playlists", R.string.nav_playlists, R.drawable.ic_playlists),
    SETTINGS("settings", R.string.nav_settings, R.drawable.ic_settings),
}

/** The full player: above whichever tab opened it, which back returns to as it was. */
private const val PLAYER_ROUTE = "player"

/** The queue (T18): from the full player or the now-playing bar, above either. */
private const val QUEUE_ROUTE = "queue"

// The playlists tab's screens (T18), inside its nested graph.
private const val PLAYLISTS_ALL = "playlists/all"
private const val PLAYLIST_ROUTE = "playlist/{${PlaylistViewModel.PLAYLIST_ID_ARG}}"
private const val IMPORT_ROUTE = "playlists/import"
private const val DOWNLOADS_ROUTE = "playlists/downloads"

private fun playlistRoute(id: Long) = "playlist/$id"

// The settings tab's screens (T19), inside its nested graph.
private const val SETTINGS_MAIN = "settings/main"
private const val CREDITS_ROUTE = "settings/credits"
private const val LICENCE_FILE_ARG = "file"
private const val LICENCE_ROUTE = "settings/licence/{$LICENCE_FILE_ARG}"

private fun licenceRoute(file: String) = "settings/licence/${Uri.encode(file)}"

/**
 * The app shell (T16, navigation T17): the tabs above the now-playing bar
 * and the bottom navigation. Switching tabs saves the one left (its scroll,
 * its loaded list) and restores the one chosen; the bar opens the full
 * player as a destination on top, and back closes it. The core's error
 * messages show as a snackbar on every screen. A newer build (T21) shows as
 * a banner above the now-playing bar until closed.
 */
@Composable
fun AppShell(host: CoreHost, onRequestMusicAccess: () -> Unit) {
    val navController = rememberNavController()
    val backStackEntry by navController.currentBackStackEntryAsState()
    val route = backStackEntry?.destination?.route
    val onPlayer = route == PLAYER_ROUTE
    // The player and the queue cover the tabs: a tab tapped from the queue
    // would bring the queue back with that tab's saved stack.
    val overlay = onPlayer || route == QUEUE_ROUTE
    val nowPlaying = rememberNowPlaying(host.events)
    val services by host.services.collectAsStateWithLifecycle()
    val coverDir = services?.coverDir
    val snackbar = remember { SnackbarHostState() }
    // T18: the shared row menu (Add to playlist, Download) and its picker dialog.
    val context = LocalContext.current
    val scope = rememberCoroutineScope()
    val trackMenu = remember(host) { TrackMenu(host, context.applicationContext, scope) }
    val updateCheck by AppUpdates.last.collectAsStateWithLifecycle()
    val dismissedUpdate by AppUpdates.dismissed.collectAsStateWithLifecycle()
    val offeredUpdate = (updateCheck?.outcome as? UpdateOutcome.Available)?.release?.takeIf { it.versionCode != dismissedUpdate }
    // The banner's Details: Settings scrolls to About once it is shown.
    var showAbout by remember { mutableStateOf(false) }

    LaunchedEffect(host) {
        host.events.errors.collect { snackbar.showSnackbar(it) }
    }

    Scaffold(
        // The full player draws its own host for the same state.
        snackbarHost = { if (!onPlayer) SnackbarHost(snackbar) },
        bottomBar = {
            if (!overlay) {
                Column {
                    offeredUpdate?.let { release ->
                        UpdateBanner(
                            release,
                            onDetails = {
                                AppUpdates.dismiss(release.versionCode)
                                showAbout = true
                                navController.showTab(Destination.SETTINGS)
                            },
                            onDismiss = { AppUpdates.dismiss(release.versionCode) },
                        )
                    }
                    nowPlaying?.let {
                        NowPlayingBar(
                            it,
                            coverDir,
                            onOpen = { navController.navigate(PLAYER_ROUTE) { launchSingleTop = true } },
                            onQueue = { navController.navigate(QUEUE_ROUTE) { launchSingleTop = true } },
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
            composable(Destination.HOME.route) { HomeScreen(host, trackMenu) }
            composable(Destination.LIBRARY.route) { LibraryScreen(host, trackMenu, onRequestMusicAccess) }
            composable(Destination.SEARCH.route) { SearchScreen(host, trackMenu) }
            navigation(startDestination = PLAYLISTS_ALL, route = Destination.PLAYLISTS.route) {
                composable(PLAYLISTS_ALL) {
                    PlaylistsScreen(
                        host,
                        onOpen = { id -> navController.navigate(playlistRoute(id)) },
                        onImport = { navController.navigate(IMPORT_ROUTE) },
                        onDownloads = { navController.navigate(DOWNLOADS_ROUTE) },
                    )
                }
                composable(
                    PLAYLIST_ROUTE,
                    arguments = listOf(navArgument(PlaylistViewModel.PLAYLIST_ID_ARG) { type = NavType.LongType }),
                ) {
                    PlaylistScreen(host, trackMenu, onBack = { navController.popBackStack() })
                }
                composable(IMPORT_ROUTE) {
                    ImportScreen(
                        host,
                        onBack = { navController.popBackStack() },
                        // The new playlist replaces the import screen; back returns to the list.
                        onImported = { id ->
                            navController.navigate(playlistRoute(id)) { popUpTo(IMPORT_ROUTE) { inclusive = true } }
                        },
                    )
                }
                composable(DOWNLOADS_ROUTE) { DownloadsScreen(host, onBack = { navController.popBackStack() }) }
            }
            navigation(startDestination = SETTINGS_MAIN, route = Destination.SETTINGS.route) {
                composable(SETTINGS_MAIN) {
                    SettingsScreen(
                        host,
                        onRequestMusicAccess,
                        onCredits = { navController.navigate(CREDITS_ROUTE) },
                        showAbout = showAbout,
                        onAboutShown = { showAbout = false },
                    )
                }
                composable(CREDITS_ROUTE) {
                    CreditsScreen(
                        onBack = { navController.popBackStack() },
                        onOpenText = { file -> navController.navigate(licenceRoute(file)) },
                    )
                }
                composable(LICENCE_ROUTE, arguments = listOf(navArgument(LICENCE_FILE_ARG) { type = NavType.StringType })) { entry ->
                    LicenceTextScreen(entry.arguments?.getString(LICENCE_FILE_ARG) ?: "", onBack = { navController.popBackStack() })
                }
            }
            composable(PLAYER_ROUTE) {
                PlayerDestination(
                    host,
                    snackbar,
                    onClose = { navController.popBackStack() },
                    onQueue = { navController.navigate(QUEUE_ROUTE) { launchSingleTop = true } },
                )
            }
            composable(QUEUE_ROUTE) { QueueScreen(host, onBack = { navController.popBackStack() }) }
        }
    }
    AddToPlaylistDialog(trackMenu.picker)
}

/** Reads what is playing itself, so the graph above never captures a value that changes. */
@Composable
private fun PlayerDestination(host: CoreHost, snackbar: SnackbarHostState, onClose: () -> Unit, onQueue: () -> Unit) {
    val nowPlaying = rememberNowPlaying(host.events)
    val services by host.services.collectAsStateWithLifecycle()
    if (nowPlaying == null) {
        // Nothing current any more (the queue was cleared): back to the tab.
        LaunchedEffect(Unit) { onClose() }
        return
    }
    FullPlayer(host, nowPlaying, services?.coverDir, snackbar, onClose = onClose, onQueue = onQueue)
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
