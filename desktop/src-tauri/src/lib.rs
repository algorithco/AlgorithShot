//! Doty: a screenshot app that captures exactly what you need,
//! finds it again, and helps you share it safely.

#[cfg_attr(not(target_os = "windows"), path = "platform/app_icons.rs")]
mod app_icons;
mod assets;
mod capture;
mod card;
#[cfg_attr(not(target_os = "windows"), path = "platform/clipboard.rs")]
mod clipboard;
mod commands;
mod editor;
#[cfg_attr(not(target_os = "windows"), path = "platform/hotkeys.rs")]
mod hotkeys;
mod i18n;
mod imaging;
mod jobs;
mod library;
mod pins;
#[cfg(not(target_os = "windows"))]
mod platform;
#[cfg(not(target_os = "windows"))]
#[path = "platform/checks.rs"]
mod platform_checks;
mod protocol;
mod recording;
mod settings;
mod shots;
mod smart;
mod state;
mod storage;
mod tray;
mod watcher;
#[cfg_attr(not(target_os = "windows"), path = "platform/win.rs")]
mod win;
mod wm;

use tauri::{AppHandle, Manager, RunEvent};

use crate::jobs::Jobs;
use crate::library::Library;
use crate::settings::Settings;
use crate::state::{AppState, Paths};

/// Command-line actions, also forwarded when the app is already running:
/// `--capture [mode]`, `--text`, `--qr`, `--library`, `--settings`, `--hidden`.
fn handle_args(app: &AppHandle, args: &[String], first_launch: bool) {
    let has = |flag: &str| args.iter().any(|a| a == flag);
    if has("--capture") {
        let mode = args
            .iter()
            .skip_while(|a| *a != "--capture")
            .nth(1)
            .filter(|m| !m.starts_with("--"))
            .cloned()
            .unwrap_or_else(|| "region".into());
        capture::start(app, &mode);
    } else if has("--text") {
        capture::start(app, "text");
    } else if has("--qr") {
        capture::start(app, "qr");
    } else if has("--settings") {
        show_main_later(app, "settings");
    } else if has("--library") || !first_launch {
        // Starting the app again by hand means "show me the window".
        show_main_later(app, "library");
    } else if !has("--hidden") {
        show_main_later(app, "library");
    }
}

fn show_main_later(app: &AppHandle, page: &str) {
    let app = app.clone();
    let page = page.to_string();
    std::thread::spawn(move || {
        if let Err(e) = wm::show_main(&app, Some(&page)) {
            log::warn!("open window: {e:#}");
        }
    });
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    // This verifier runs independently of single-instance forwarding, user
    // storage, tray and shortcuts. It captures only a window it creates.
    #[cfg(target_os = "windows")]
    if let Some(index) = std::env::args().position(|arg| arg == "--verify-recording") {
        let result = std::env::args().nth(index + 1)
            .ok_or_else(|| anyhow::anyhow!("--verify-recording requires an output directory"))
            .and_then(|path| recording::verify::run(std::path::Path::new(&path)));
        if let Err(error) = result {
            eprintln!("Recording verification failed: {error:#}");
            std::process::exit(1);
        }
        return;
    }
    let context = tauri::generate_context!();
    // Run before single-instance forwarding, storage, hotkeys or any windows.
    // The release script checks the compiled executable before bundling it.
    if std::env::args().any(|arg| arg == "--verify-assets") {
        match assets::verify(context.assets()) {
            Ok(count) => println!("Verified {count} embedded assets."),
            Err(error) => {
                eprintln!("{error}");
                std::process::exit(1);
            }
        }
        return;
    }
    let builder = tauri::Builder::default();
    let isolated_check = std::env::args().any(|arg| matches!(arg.as_str(), "--verify-overlay" | "--verify-platform" | "--verify-ocr"));
    let builder = if isolated_check { builder } else {
        builder.plugin(tauri_plugin_single_instance::init(|app, args, _cwd| handle_args(app, &args, false)))
    };
    let builder = builder
        .plugin(
            tauri_plugin_log::Builder::new()
                .level(if cfg!(debug_assertions) { log::LevelFilter::Debug } else { log::LevelFilter::Info })
                .level_for("tao", log::LevelFilter::Warn)
                .level_for("notify", log::LevelFilter::Warn)
                .build(),
        )
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .plugin(
            tauri_plugin_updater::Builder::new()
                .pubkey(option_env!("TAURI_UPDATER_PUBLIC_KEY").unwrap_or_default().trim())
                .build(),
        )
        .plugin(tauri_plugin_process::init())
        .plugin(tauri_plugin_autostart::Builder::new().args(["--hidden"]).build());
    // The native Linux shortcut manager requires X11 even before registration.
    // A native Wayland session uses the desktop portal instead.
    #[cfg(target_os = "linux")]
    let native_shortcuts = !platform::portal::is_wayland();
    #[cfg(not(target_os = "linux"))]
    let native_shortcuts = true;
    let builder = if native_shortcuts {
        builder.plugin(tauri_plugin_global_shortcut::Builder::new().build())
    } else { builder };
    let app = builder
        .plugin(tauri_plugin_drag::init())
        .register_asynchronous_uri_scheme_protocol("shot", protocol::handle)
        .setup(|app| {
            let handle = app.handle().clone();
            #[cfg(not(target_os = "windows"))]
            win::init(&handle);
            if std::env::args().any(|arg| arg == "--verify-overlay") {
                capture::verify_overlay(&handle)?;
                return Ok(());
            }
            #[cfg(not(target_os = "windows"))]
            {
                smart::ocr::init(&handle)?;
                if std::env::args().any(|arg| arg == "--verify-ocr" || arg == "--verify-platform") {
                    let app = handle.clone();
                    std::thread::spawn(move || {
                        match platform_checks::verify() {
                            Ok(()) => { println!("Verified native offline OCR, clipboard text/images/files and the face model; Linux also verifies X11 capture."); app.exit(0); }
                            Err(error) => { eprintln!("Native OCR verification failed: {error:#}"); app.exit(1); }
                        }
                    });
                    return Ok(());
                }
            }
            let paths = Paths::resolve(&handle)?;
            let mut settings = Settings::load(&paths.settings);
            let library = Library::open(&paths.database)?;
            storage::prepare(&paths, &mut settings, &library)?;
            app.manage(AppState::new(paths, settings, library, Jobs::new()));
            app.manage(recording::RecordingState::default());

            let st = state::state(&handle);
            st.jobs.start(handle.clone());
            tray::build(&handle)?;
            hotkeys::register_all(&handle);
            // LEGACY(rename-to-doty): if launch-at-login was enabled under
            // the old product name, remove that entry (removal is by app
            // name on every OS) and re-register under Doty, so the persisted
            // setting keeps working without a Settings toggle. Best-effort:
            // failures are logged, never fatal.
            if st.settings().launch_at_login {
                use tauri_plugin_autostart::ManagerExt;
                let exe = std::env::current_exe().map(|p| p.display().to_string()).unwrap_or_default();
                let mut legacy = auto_launch::AutoLaunchBuilder::new();
                legacy.set_app_name("AlgorithShot");
                legacy.set_app_path(&exe);
                legacy.set_args(&["--hidden"]);
                match legacy.build() {
                    Ok(manager) => {
                        if let Err(e) = manager.disable() {
                            log::warn!("could not remove legacy autostart entry: {e}");
                        }
                    }
                    Err(e) => log::warn!("could not build legacy autostart entry: {e}"),
                }
                if let Err(e) = handle.autolaunch().enable() {
                    log::warn!("could not re-register autostart entry for Doty: {e}");
                }
            }
            wm::precreate(&handle);
            watcher::restart(&handle);

            let bg = handle.clone();
            std::thread::spawn(move || {
                if let Err(e) = shots::reconcile(&bg) {
                    log::warn!("library check: {e:#}");
                }
                smart::resume_indexing(&bg);
                // Automatic clean-up, if it's turned on: now and every 6 hours.
                loop {
                    match shots::auto_clean(&bg) {
                        Ok(0) => {}
                        Ok(n) => log::info!("auto clean-up moved {n} screenshot(s) to the Recycle Bin"),
                        Err(e) => log::warn!("auto clean-up: {e:#}"),
                    }
                    std::thread::sleep(std::time::Duration::from_secs(6 * 3600));
                }
            });

            let args: Vec<String> = std::env::args().collect();
            let first_run = st.settings().needs_setup();
            if first_run && !args.iter().any(|a| a == "--hidden") {
                show_main_later(&handle, "setup");
            } else {
                handle_args(&handle, &args, true);
            }
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            recording::recording_sources,
            recording::recording_status,
            recording::recording_start,
            recording::recording_stop,
            recording::recording_open,
            recording::recording_reveal,
            recording::recording_update_lock,
            commands::get_settings,
            commands::save_settings,
            commands::hotkey_status,
            commands::hotkeys_suspend,
            commands::app_info,
            commands::open_keyboard_settings,
            commands::pick_folder,
            commands::capture_start,
            commands::window_loaded,
            commands::overlay_failed,
            commands::overlay_ready,
            commands::overlay_hide,
            commands::capture_cancel,
            commands::capture_commit,
            commands::copy_color,
            commands::element_at,
            commands::capture_read_text,
            commands::copy_text,
            commands::card_ready,
            commands::card_hide,
            commands::temp_save,
            commands::temp_copy,
            commands::temp_pin,
            commands::library_list,
            commands::library_overview,
            commands::library_get,
            commands::library_delete,
            commands::library_undo_delete,
            commands::library_rename,
            commands::library_favorite,
            commands::library_reveal,
            commands::library_open_folder,
            commands::reveal_path,
            commands::drag_icon,
            commands::temp_file,
            commands::library_copy,
            commands::library_pin,
            commands::pin_closed,
            commands::open_editor,
            commands::show_library,
            commands::cleanup_scan,
            commands::share_telegram,
            commands::save_as_image,
            editor::editor_info,
            editor::editor_fill,
            editor::editor_resize,
            editor::editor_estimate,
            editor::editor_save,
            editor::editor_save_as,
            editor::editor_copy,
            editor::editor_revert,
            editor::privacy_scan,
            editor::read_text,
            editor::open_image_file,
            editor::open_image_bytes,
        ])
        .build(context)
        .expect("error while building the app");

    app.run(|app, event| {
        // Closing the last window keeps the app in the tray.
        if let RunEvent::ExitRequested { api, code, .. } = event {
            if code.is_none() {
                api.prevent_exit();
            } else if recording::is_active(app) {
                api.prevent_exit();
                recording::shutdown(app, code.unwrap_or_default());
            }
        }
    });
}
