mod shell;

use tauri::Manager;

// DONE: library folders -- add / list / remove, persisted in SQLite.
// DONE: scan pipeline -- walkdir + lofty populate `tracks`, mtime-skip on
//       rescan, vanished files marked 'missing' rather than deleted.
// DONE: minimal player -- rodio on a dedicated audio thread, driven by a
//       command channel. Source resolution goes through `playable.rs`.
// DONE: queue, repeat, shuffle, volume/mute. The engine stays dumb; every
//       policy decision lives in the coordinator, which is the sole owner of
//       the queue.
// DONE: seek + progress ticks + the real player bar.
// DONE: playlists, tags, group-by-artist, FTS search, in-playlist filtering.
// DONE: two-tier queue -- a consumed manual queue that outranks the context
//       queue. Shuffle and repeat act on the context alone.
//
// DONE: cover art -- a content-addressed store fed by embedded tag pictures,
//       provider thumbnails and user-picked playlist images, served to the
//       webview over the asset protocol scoped to that one directory.
//
// TODO: removing tracks from the context preview (the permutation makes this
//       more work than it looks; the preview is read-only for now).

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    // Must run before anything touches Tauri's runtime, or Tauri builds a
    // second one of its own. One runtime means one set of worker threads and
    // tasks spawned by the core and by Tauri can share tokio resources.
    tauri::async_runtime::set(music_core::runtime::handle().clone());

    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_store::Builder::new().build())
        .plugin(tauri_plugin_opener::init())
        // A reload drops the page's visualizer channel without closing the
        // window, so sends into it keep succeeding; stop the feed here instead.
        // One window today -- with a second one this would need to know whose
        // feed it is.
        .on_page_load(|webview, payload| {
            if payload.event() == tauri::webview::PageLoadEvent::Started {
                if let Some(session) = webview.try_state::<shell::visualizer::VisualizerSession>() {
                    session.stop();
                }
            }
        })
        .setup(|app| {
            let overridden =
                shell::data_override::from_env(std::env::var_os(shell::data_override::VAR));
            let data_dir = match &overridden {
                // Taken as given, in any build, and never seeded: whoever set
                // it decides what the folder holds. See the module.
                Some(dir) => {
                    eprintln!("data folder from {}: {}", shell::data_override::VAR, dir.display());
                    app.asset_protocol_scope().allow_directory(dir.join("covers"), true)?;
                    dir.clone()
                }
                None => app.path().app_data_dir()?,
            };

            // A development build gets a data folder of its own, filled once
            // from the real one. Sharing it let a dev run apply migrations the
            // installed app does not know, and it then refused to start.
            #[cfg(debug_assertions)]
            let data_dir = if overridden.is_some() {
                data_dir
            } else {
                let dev = shell::dev_data::dev_dir(&data_dir);
                match tauri::async_runtime::block_on(shell::dev_data::seed(&data_dir, &dev)) {
                    Ok(seeded) => eprintln!("dev data in {}: {seeded:?}", dev.display()),
                    Err(e) => eprintln!("could not copy the real library into dev: {e}"),
                }
                // The configured asset scope names the real covers folder.
                app.asset_protocol_scope().allow_directory(dev.join("covers"), true)?;
                dev
            };

            // Asked once, here, and handed to the core from now on. Startup
            // already stops when the platform has no answer, so nothing later
            // has to cope with not knowing -- and no domain module has to ask
            // Tauri where its own files are.
            let paths = music_core::paths::AppPaths::new(data_dir.clone());
            app.manage(paths.clone());

            // Blocking here, rather than spawning, makes "the database is
            // ready" an invariant the frontend can rely on -- otherwise the
            // window can load and call a command before the pool is managed.
            let db = tauri::async_runtime::block_on(music_core::db::init(&data_dir))?;
            let pool = db.pool.clone();
            // Before anything reads a setting, so the first read already sees
            // what the old store held. Never stops startup.
            shell::legacy_settings::import(app.handle(), &db);
            // Read once, after the import, and shared from here on: the player
            // saves into it, and the shell reads current values out of it.
            let preferences =
                tauri::async_runtime::block_on(music_core::preferences::Preferences::load(pool.clone()));
            app.manage(preferences.clone());
            app.manage(db);
            app.manage(music_core::scanner::ScanLock::new());
            // Empty until the saved choice is restored below. Until then
            // `resolve` answers with the default, which is what a fresh
            // install wants anyway.
            //
            // Kept as a handle: the settings commands change it and the
            // download worker below reads it, and both must see one choice.
            let download_dir = music_core::download_dir::DownloadDir::default();
            app.manage(download_dir.clone());
            let cache_dir = music_core::download_dir::CacheDir::default();
            app.manage(cache_dir.clone());

            // Where the core announces what happened. Built once and shared:
            // the stateful pieces below hold it, and commands that announce
            // things take it from managed state. Managed before anything that
            // could emit, so no announcement is made into the void.
            let events: music_core::events::Events =
                std::sync::Arc::new(shell::events::TauriEvents::new(app.handle().clone()));
            app.manage(events.clone());

            // The download queue and the one worker that drains it. One
            // queue: the commands reach it through managed state, the worker
            // through a clone of the same handle.
            let (queue, doorbell) = music_core::downloads::Downloads::new(events.clone());
            app.manage(queue.clone());

            // yt-dlp updates itself by rewriting its own executable, which the
            // install directory does not permit. Staging a copy in app data is
            // what makes updating possible at all, and doing it *before* the
            // resolves below is what makes the path stable: from here on every
            // caller gets the app-data copy, so a binary replaced underneath is
            // used by the next spawn rather than after a restart.
            //
            // Failure is deliberately ignored: `resolve` still finds the
            // bundled copy, and a stale yt-dlp beats an app that will not open.
            //
            // ffmpeg is not staged. It does not break when YouTube changes, and
            // it is 110 MB of copying to no purpose.
            let staged = matches!(
                music_core::sidecar::seed(&paths, music_core::sidecar::Tool::YtDlp),
                Ok(music_core::sidecar::Seed::Refreshed)
            );

            // Coordinator (queue, repeat, shuffle, volume) plus the dumb audio
            // engine it drives. The engine thread owns the output device for
            // the whole process.
            // Still an `Option`, but no longer optional in practice: ffmpeg is
            // the only decoder, so without it nothing plays at all -- local
            // files included. It used to cover only Opus and streams, with
            // rodio handling the rest natively.
            //
            // Kept as an `Option` rather than made fatal so a missing sidecar
            // reports "ffmpeg not found" per track, with the rest of the app --
            // library, playlists, settings -- still usable. Failing to launch
            // would tell the user less and cost them more.
            let ffmpeg = music_core::sidecar::resolve(&paths, music_core::sidecar::Tool::Ffmpeg)
                .ok()
                .map(|found| found.path);

            // Resolved once: the coordinator needs it to turn a saved YouTube
            // track into a playable stream.
            let yt_dlp = music_core::sidecar::YtDlp::resolve(&paths).ok();

            // Disposable copies of streamed audio, so replaying or seeking
            // backwards does not fetch the same bytes twice.
            // One instance, shared: the settings commands and the player must
            // agree about the limit, or changing it would only take effect on
            // the next launch.
            let audio_cache = music_core::audio_cache::AudioCache::new(data_dir.join("cache").join("audio"));
            app.manage(audio_cache.clone());

            // Cover art. Not under `cache/`: entries here are cheap to
            // rebuild but are referenced by id from the database, so clearing
            // them behind the app is a visible loss rather than a free one.
            let cover_store = music_core::covers::CoverStore::new(data_dir.join("covers"));
            app.manage(cover_store.clone());

            // Drains the download queue, one track at a time, for as long as
            // the app runs. Started here because it needs the pool and the
            // cover store, and both are about to be moved elsewhere.
            //
            // The lock is the worker's alone: downloads are the only writes
            // it guards, and they all run through here.
            music_core::downloads::spawn_worker(
                queue,
                music_core::download::Downloader {
                    paths: paths.clone(),
                    lock: music_core::download::DownloadLock::new(),
                    chosen: download_dir.clone(),
                    events: events.clone(),
                    pool: pool.clone(),
                    covers: cover_store.clone(),
                },
                doorbell,
            );

            // Reclaim covers nothing points at any more, once, in the
            // background.
            //
            // The sweep already runs after every scan, but a library of
            // streamed tracks may go months without one -- and the migration
            // that stopped auditions from keeping artwork has just released a
            // batch of files that no row references. Waiting for a rescan to
            // collect them would mean the fix does nothing for the people who
            // already have the problem.
            //
            // Safe to run here specifically because nothing fetches a cover at
            // startup: the only writers are keeping a track and finishing a
            // download, both of which need a user.
            {
                let pool = pool.clone();
                music_core::runtime::spawn(async move {
                    let _ = music_core::scanner::sweep_covers(&pool, &cover_store).await;
                });
            }

            // Measures per-track loudness in the background, so playback can
            // level one track against another.
            //
            // A slow poll rather than a hook on the scanner, because work
            // arrives from two unrelated places -- a library scan, and a stream
            // finishing and leaving a copy in the audio cache -- and neither is
            // urgent: by the time a stream is measurable it has already played
            // once.
            {
                let pool = pool.clone();
                let ffmpeg = ffmpeg.clone();
                let cache = audio_cache.clone();
                music_core::runtime::spawn(async move {
                    music_core::loudness::run(pool, ffmpeg, Some(cache)).await;
                });
            }

            // The system media panel, and with it the media keys.
            //
            // Registering needs the main window's handle, so this happens after
            // the window exists and before the player is managed -- the player
            // is handed the sink that feeds it.
            //
            // Every failure is survivable and none of them stop playback: no
            // window, no handle, no controls, or a platform that has none. The
            // player then gets the plain `AppHandle` it always had.
            let media = app
                .get_webview_window("main")
                .and_then(|window| window_handle(&window))
                .and_then(|hwnd| {
                    let handle = app.handle().clone();
                    music_core::media_controls::spawn(hwnd, move |button| {
                        // Buttons arrive on a system thread with no async
                        // context, so this hops onto the runtime rather than
                        // sending from where it was called.
                        let handle = handle.clone();
                        music_core::runtime::spawn(async move {
                            use music_core::media_controls::Button;
                            use music_core::player::PlayerCommand;

                            let Some(player) = handle.try_state::<music_core::player::PlayerHandle>() else {
                                // A key pressed during startup, before the
                                // player exists. Dropping it is right.
                                return;
                            };
                            let _ = player.send(match button {
                                Button::Play => PlayerCommand::Resume,
                                Button::Pause => PlayerCommand::Pause,
                                Button::Toggle => PlayerCommand::TogglePlayPause,
                                Button::Next => PlayerCommand::Next,
                                Button::Previous => PlayerCommand::Previous,
                                Button::Stop => PlayerCommand::Stop,
                            });
                        });
                    })
                });

            let now_playing = media.map(|bridge| {
                music_core::now_playing::NowPlaying::new(
                    shell::events::TauriPlayerEvents::new(app.handle().clone()),
                    bridge,
                    pool.clone(),
                    data_dir.join("covers"),
                )
            });

            // Two spawns rather than one over a boxed trait object: the sink
            // is a generic parameter, and the whole point of that is that the
            // coordinator calls it without a vtable on every progress tick.
            // Written by the audio thread with whatever it actually opened,
            // and read by the settings picker. Managed as well as handed over
            // so the picker can ask without going through the coordinator --
            // it is a fact to look up, not a playback decision to make.
            let active_output = music_core::device_watch::ActiveOutput::default();
            app.manage(active_output.clone());

            // Autoplay sits in front of whatever the player reports to: it sees
            // every queue change and every natural end on the way past, and the
            // coordinator knows nothing about it. Stations come from the
            // providers; the settings panel hears about it through `events`.
            let radio = music_core::autoplay::Radio::new(
                std::sync::Arc::new(music_core::autoplay::Providers {
                    paths: paths.clone(),
                    pool: pool.clone(),
                }),
                preferences.clone(),
                Some(events.clone()),
            );
            app.manage(radio.clone());

            let player = match now_playing {
                Some(now_playing) => music_core::player::spawn_with_preferences(
                    radio.wrap(now_playing),
                    pool.clone(),
                    ffmpeg,
                    yt_dlp,
                    Some(audio_cache.clone()),
                    active_output,
                    preferences.clone(),
                ),
                None => music_core::player::spawn_with_preferences(
                    radio.wrap(shell::events::TauriPlayerEvents::new(app.handle().clone())),
                    pool.clone(),
                    ffmpeg,
                    yt_dlp,
                    Some(audio_cache.clone()),
                    active_output,
                    preferences.clone(),
                ),
            };
            radio.attach(player.clone());
            app.manage(shell::visualizer::VisualizerSession::new(player.visualizer().clone()));
            app.manage(player);

            // The saved settings go back in here, not from the frontend: every
            // shell starts from the same place, whether or not it knows the
            // order they must arrive in. Queued before the webview can send
            // anything, so a late push from it can only repeat a value.
            if let Err(e) = music_core::restore::player(
                &app.state::<music_core::player::PlayerHandle>(),
                &preferences.get(),
            ) {
                eprintln!("could not restore the player settings: {e}");
            }
            // Spawned: a saved folder on a network share can take seconds to
            // answer, and the window should not wait for it. Downloads are
            // started by the listener, long after this has finished.
            let restored = music_core::restore::StorageRestored::default();
            app.manage(restored.clone());
            {
                let (paths, pool, preferences) = (paths.clone(), pool.clone(), preferences.clone());
                let (download_dir, cache_dir, audio_cache) =
                    (download_dir.clone(), cache_dir.clone(), audio_cache.clone());
                music_core::runtime::spawn(async move {
                    music_core::restore::storage(
                        &paths,
                        &pool,
                        &preferences,
                        &download_dir,
                        &cache_dir,
                        &audio_cache,
                        &restored,
                    )
                    .await;
                });
            }

            // Keeps yt-dlp current. Managed before it is started so the first
            // status event has somewhere to land, and started last so that
            // nothing above it waits on a network call.
            //
            // `staged` carries one fact the updater cannot work out for
            // itself: that the binary underneath it was written moments ago
            // by an install or an upgrade, which is worth a check of its own
            // rather than a place in the daily rota.
            let updater = music_core::updater::Updater::new(events, paths);
            app.manage(updater.clone());
            music_core::updater::spawn(&updater, staged);

            // The window is created hidden so that the first frame the user
            // sees is already themed and laid out -- an undecorated window
            // otherwise flashes as a bare white rectangle while the frontend
            // boots, and it has no title bar to explain what it is.
            //
            // The frontend reveals it as soon as the layout mounts. This is the
            // safety net for when it never does: a bundle that fails to load
            // would otherwise leave no window at all, which is indistinguishable
            // from the app not starting. Showing late is a bad first frame;
            // never showing is a bug report with nothing to look at.
            if let Some(window) = app.get_webview_window("main") {
                music_core::runtime::spawn(async move {
                    tokio::time::sleep(std::time::Duration::from_secs(5)).await;
                    // A no-op if the frontend got there first.
                    let _ = window.show();
                });
            }

            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            shell::commands::library::add_library_folder,
            shell::commands::download_dir::download_folder,
            shell::commands::download_dir::set_download_folder,
            shell::commands::download_dir::move_downloads,
            shell::commands::download_dir::cache_folder,
            shell::commands::download_dir::set_cache_folder,
            shell::commands::radio::station_for,
            shell::commands::library::list_library_folders,
            shell::commands::library::remove_library_folder,
            shell::commands::tracks::list_tracks,
            shell::commands::tracks::recently_played,
            shell::commands::tracks::play_history,
            shell::commands::tracks::clear_play_history,
            shell::commands::tracks::track_details,
            shell::commands::tracks::rescan_library,
            shell::commands::tracks::update_track_metadata,
            shell::commands::tracks::artist_link,
            shell::commands::tracks::track_file_tags,
            shell::commands::infer::untagged_folders,
            shell::commands::infer::folder_proposals,
            shell::commands::infer::apply_track_details,
            shell::commands::tracks::set_in_library,
            shell::commands::tracks::set_many_in_library,
            shell::commands::tracks::filed_remote_ids,
            shell::commands::tracks::set_many_artists,
            shell::commands::playlists::create_playlist,
            shell::commands::playlists::rename_playlist,
            shell::commands::playlists::set_playlist_description,
            shell::commands::playlists::delete_playlist,
            shell::commands::playlists::pin_playlist,
            shell::commands::playlists::unpin_playlist,
            shell::commands::playlists::list_playlists,
            shell::commands::playlists::get_playlist,
            shell::commands::playlists::add_tracks_to_playlist,
            shell::commands::playlists::remove_track_from_playlist,
            shell::commands::playlists::reorder_playlist_track,
            shell::commands::playlists::list_library_artists,
            shell::commands::playlists::add_playlist_artist_rule,
            shell::commands::playlists::remove_playlist_artist_rule,
            shell::commands::playlists::add_playlist_to_library,
            shell::commands::playlists::mark_playlist_played,
            shell::commands::tags::assign_tag,
            shell::commands::tags::create_tag,
            shell::commands::tags::remove_tag_from_track,
            shell::commands::tags::list_tags,
            shell::commands::tags::list_track_tags,
            shell::commands::tags::rename_tag,
            shell::commands::tags::set_tag_color,
            shell::commands::tags::list_tag_colors,
            shell::commands::covers::cover_dir,
            shell::commands::covers::set_playlist_cover,
            shell::commands::covers::clear_playlist_cover,
            shell::commands::covers::upgrade_track_cover,
            shell::commands::transfer::export_library,
            shell::commands::transfer::export_playlist,
            shell::commands::transfer::import_library_file,
            shell::commands::tags::delete_tag,
            shell::commands::search::query_library,
            shell::commands::search::group_tracks_by_artist,
            shell::commands::downloads::download_track,
            shell::commands::downloads::download_playlist,
            shell::commands::downloads::download_activity,
            shell::commands::downloads::cancel_download,
            shell::commands::downloads::clear_finished_downloads,
            shell::commands::download::delete_download,
            shell::commands::lyrics::track_lyrics,
            shell::commands::lyrics::fetch_track_lyrics,
            shell::commands::lyrics::search_lyrics,
            shell::commands::lyrics::pick_lyrics,
            shell::commands::lyrics::set_lyrics_offset,
            shell::commands::player::play_queue,
            shell::commands::player::play_next,
            shell::commands::player::add_to_queue,
            shell::commands::player::remove_from_queue,
            shell::commands::player::play_queued_entry,
            shell::commands::player::play_upcoming,
            shell::commands::player::reorder_queue,
            shell::commands::player::clear_queue,
            shell::commands::player::request_queue_state,
            shell::commands::player::request_player_state,
            shell::commands::settings::settings,
            shell::commands::settings::set_autoplay_radio,
            shell::commands::settings::radio_status,
            shell::commands::player::restore_playback,
            shell::commands::player::set_keep_abandoned,
            shell::commands::player::toggle_play_pause,
            shell::commands::player::next_track,
            shell::commands::player::previous_track,
            shell::commands::player::stop,
            shell::commands::player::set_volume,
            shell::commands::player::set_muted,
            shell::commands::player::set_repeat,
            shell::commands::player::set_shuffle,
            shell::commands::player::set_loop_queue,
            shell::commands::player::set_volume_ceiling,
            shell::commands::player::set_normalize,
            shell::commands::player::output_status,
            shell::commands::player::set_output_device,
            shell::commands::player::set_gapless,
            shell::commands::player::set_trim_silence,
            shell::commands::player::set_sleep_timer,
            shell::commands::player::extend_sleep_timer,
            shell::commands::player::set_loop_points,
            shell::commands::waveform::track_waveform,
            shell::commands::player::set_target_lufs,
            shell::commands::player::set_equalizer_enabled,
            shell::commands::player::set_equalizer_bands,
            shell::commands::player::equalizer_bands,
            shell::commands::eq_presets::list_eq_presets,
            shell::commands::eq_presets::save_eq_preset,
            shell::commands::eq_presets::rename_eq_preset,
            shell::commands::eq_presets::delete_eq_preset,
            shell::commands::eq_presets::apply_eq_preset,
            shell::commands::loudness::measure_track,
            shell::commands::loudness::measured_track_ids,
            shell::commands::player::seek,
            shell::commands::audio_cache::audio_cache_stats,
            shell::commands::audio_cache::set_audio_cache_limit,
            shell::commands::audio_cache::clear_audio_cache,
            shell::commands::audio_cache::cached_track_ids,
            shell::commands::providers::list_providers,
            shell::commands::youtube::search_provider,
            shell::commands::youtube::search_yt_music,
            shell::commands::youtube::save_remote_track,
            shell::commands::youtube::save_remote_tracks,
            shell::commands::youtube::track_artists,
            shell::commands::collections::search_collections,
            shell::commands::collections::expand_collection,
            shell::commands::collections::max_expanded_tracks,
            shell::commands::artist_page::artist_source,
            shell::commands::artist_page::artist_overview,
            shell::commands::artist_page::artist_songs,
            shell::commands::artist_page::artist_releases,
            shell::commands::artist_page::artist_videos,
            shell::commands::artist_page::artist_playlists,
            shell::commands::artist_page::open_release,
            shell::commands::playlists::import_playlist,
            shell::commands::updater::yt_dlp_status,
            shell::commands::sidecar::decoder_status,
            shell::commands::updater::update_yt_dlp,
            shell::commands::visualizer::visualizer_start,
            shell::commands::visualizer::visualizer_stop,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}

/// The main window's native handle, for whatever the platform registers with.
///
/// An `isize` rather than a pointer type because it has to cross a thread
/// boundary to reach the media-controls thread, and a raw pointer is not
/// `Send`. Reconstituted on the other side, where it is used and nothing else.
#[cfg(windows)]
fn window_handle<R: tauri::Runtime>(window: &tauri::WebviewWindow<R>) -> Option<isize> {
    window.hwnd().ok().map(|hwnd| hwnd.0 as isize)
}

/// No such thing here, so nothing registers.
#[cfg(not(windows))]
fn window_handle<R: tauri::Runtime>(_window: &tauri::WebviewWindow<R>) -> Option<isize> {
    None
}
