mod assistant;
mod fs;
mod gps;
mod log;
mod media;
mod media_server;
mod net;
mod paths;
mod settings;
mod state;
mod system;
mod tiles;

use tauri::Manager;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    log::init(paths::log_path());
    let state = state::AppState::new();
    let gps_state = state.gps.clone();
    let gps_config = state.gps_config.clone();
    let tile_status = state.tile_status.clone();
    let media_base = state.media_base.clone();
    let keep_awake = state.settings_snapshot().keep_awake;

    tauri::Builder::default()
        .manage(state)
        .invoke_handler(tauri::generate_handler![
            state::get_settings,
            state::save_settings,
            state::set_keep_awake,
            gps::get_gps_state,
            gps::list_serial_ports,
            gps::set_gps_config,
            media::scan_music,
            media::open_music_folder,
            media_server::get_media_base_url,
            net::search_places,
            net::search_nearby,
            net::reverse_geocode,
            net::get_route,
            net::get_weather,
            assistant::assistant_status,
            assistant::assistant_prepare,
            assistant::assistant_listen,
            assistant::assistant_process,
            system::get_system_status,
            system::get_bluetooth_devices,
            system::set_system_volume,
            system::open_system_settings,
            system::open_external,
            system::get_app_info,
            system::get_logs,
            system::set_ui_scale,
            system::set_fullscreen,
            system::quit_app,
            system::restart_app,
            tiles::get_tile_status,
            tiles::open_maps_folder,
            fs::list_dir,
            fs::home_directory,
            fs::path_is_dir,
        ])
        .setup(move |app| {
            let state = app.state::<state::AppState>();

            let _ = paths::ensure_dir(&paths::data_dir());
            let _ = paths::ensure_dir(&paths::cache_dir());
            let _ = paths::ensure_dir(&paths::maps_dir());

            gps::spawn_monitor(gps_state, gps_config);
            tiles::spawn(tile_status);
            media_server::spawn(media_base);
            state.apply_keep_awake(keep_awake);

            if let Some(window) = app.get_webview_window("main") {
                let settings = state.settings_snapshot();
                if settings.fullscreen && std::env::var("CAROS_WINDOWED").is_err() {
                    if let Err(error) = window.set_fullscreen(true) {
                        log::error(&format!("No se pudo entrar en pantalla completa: {error}"));
                    }
                }
                if (settings.ui_scale - 1.0).abs() > 0.01 {
                    if let Err(error) = window.set_zoom(settings.ui_scale) {
                        log::error(&format!("No se pudo aplicar la escala de interfaz: {error}"));
                    }
                }
                let _ = window.show();
            }

            log::info("CarOS listo");
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error al ejecutar CarOS");
}
