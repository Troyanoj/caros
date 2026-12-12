use std::collections::HashMap;
use std::process::{Child, Command, Stdio};
use std::sync::{Arc, Mutex};
use std::time::{Instant, SystemTime, UNIX_EPOCH};

use crate::gps::{GpsConfig, GpsState, SharedGps};
use crate::settings::{Settings, settings_path};
use crate::tiles::TileStatus;

pub struct AppState {
    pub settings: Mutex<Settings>,
    pub http: reqwest::Client,
    pub gps: SharedGps,
    pub gps_config: Arc<Mutex<GpsConfig>>,
    pub tile_status: Arc<Mutex<TileStatus>>,
    pub http_cache: Mutex<HashMap<String, (Instant, serde_json::Value)>>,
    pub assistant_lock: tokio::sync::Mutex<()>,
    pub media_base: Arc<Mutex<Option<String>>>,
    pub keep_awake: Mutex<Option<Child>>,
}

impl AppState {
    pub fn new() -> Self {
        let settings = Settings::load();
        if !settings_path().exists() {
            let _ = settings.save();
        }

        let http = reqwest::Client::builder()
            .user_agent(format!(
                "CarOS/{} (aplicación de navegación para Ubuntu)",
                env!("CARGO_PKG_VERSION")
            ))
            .timeout(std::time::Duration::from_secs(14))
            .connect_timeout(std::time::Duration::from_secs(8))
            .build()
            .unwrap_or_else(|_| reqwest::Client::new());

        let gps_state = GpsState {
            status: if settings.gps.mode == "demo" {
                "demo".to_string()
            } else if settings.gps.mode == "off" {
                "disabled".to_string()
            } else {
                "searching".to_string()
            },
            ..GpsState::default()
        };
        let gps = Arc::new(Mutex::new(gps_state));
        let gps_config = Arc::new(Mutex::new(GpsConfig {
            mode: settings.gps.mode.clone(),
            port: settings.gps.port.clone(),
            baud: settings.gps.baud,
        }));

        Self {
            settings: Mutex::new(settings),
            http,
            gps,
            gps_config,
            tile_status: Arc::new(Mutex::new(TileStatus::default())),
            http_cache: Mutex::new(HashMap::new()),
            assistant_lock: tokio::sync::Mutex::new(()),
            media_base: Arc::new(Mutex::new(None)),
            keep_awake: Mutex::new(None),
        }
    }

    pub fn settings_snapshot(&self) -> Settings {
        self.settings
            .lock()
            .map(|settings| settings.clone())
            .unwrap_or_default()
    }

    pub fn save_settings(&self, settings: &Settings) -> Result<(), String> {
        let mut current = self.settings.lock().map_err(|_| "Ajustes bloqueados")?;
        *current = settings.clone();
        current.sanitize();
        current.save()
    }

    pub fn update_gps_settings(&self, settings: &Settings) {
        if let Ok(mut config) = self.gps_config.lock() {
            config.mode = settings.gps.mode.clone();
            config.port = settings.gps.port.clone();
            config.baud = settings.gps.baud;
        }
    }

    pub fn apply_keep_awake(&self, enabled: bool) {
        let Ok(mut guard) = self.keep_awake.lock() else {
            return;
        };
        if enabled {
            if guard.is_none() {
                match Command::new("systemd-inhibit")
                    .args([
                        "--what=idle",
                        "--who=CarOS",
                        "--why=Centro de navegación en uso",
                        "sleep",
                        "infinity",
                    ])
                    .stdout(Stdio::null())
                    .stderr(Stdio::null())
                    .spawn()
                {
                    Ok(child) => {
                        crate::log::info("Pantalla: inhibición de reposo activada");
                        *guard = Some(child);
                    }
                    Err(error) => {
                        crate::log::error(&format!(
                            "No se pudo inhibir el reposo de pantalla: {error}"
                        ));
                    }
                }
            }
        } else if let Some(mut child) = guard.take() {
            let _ = child.kill();
            crate::log::info("Pantalla: inhibición de reposo desactivada");
        }
    }
}

impl Drop for AppState {
    fn drop(&mut self) {
        if let Ok(mut guard) = self.keep_awake.lock() {
            if let Some(mut child) = guard.take() {
                let _ = child.kill();
            }
        }
    }
}

pub fn now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}

#[tauri::command]
pub fn get_settings(state: tauri::State<'_, AppState>) -> Settings {
    state.settings_snapshot()
}

#[tauri::command]
pub fn save_settings(state: tauri::State<'_, AppState>, settings: Settings) -> Result<Settings, String> {
    state.save_settings(&settings)?;
    state.update_gps_settings(&settings);
    state.apply_keep_awake(settings.keep_awake);
    Ok(state.settings_snapshot())
}

#[tauri::command]
pub fn set_keep_awake(state: tauri::State<'_, AppState>, enabled: bool) -> Result<(), String> {
    {
        let mut settings = state.settings.lock().map_err(|_| "Ajustes bloqueados")?;
        settings.keep_awake = enabled;
        settings.save()?;
    }
    state.apply_keep_awake(enabled);
    Ok(())
}
