use serde::{Deserialize, Serialize};
use std::path::PathBuf;

use crate::paths;

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase", default)]
pub struct Place {
    pub id: String,
    pub name: String,
    pub label: String,
    pub lat: f64,
    pub lon: f64,
    pub category: String,
    #[serde(default)]
    pub distance_m: Option<f64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct GpsSettings {
    /// auto | off | demo
    pub mode: String,
    pub port: Option<String>,
    pub baud: u32,
}

impl Default for GpsSettings {
    fn default() -> Self {
        Self {
            mode: "auto".to_string(),
            port: None,
            baud: 9600,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct MapSettings {
    /// dark | light
    pub style: String,
    pub prefer_offline: bool,
}

impl Default for MapSettings {
    fn default() -> Self {
        Self {
            style: "dark".to_string(),
            prefer_offline: true,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct RoutingSettings {
    pub server: String,
    pub profile: String,
}

impl Default for RoutingSettings {
    fn default() -> Self {
        Self {
            server: "https://router.project-osrm.org".to_string(),
            profile: "driving".to_string(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct WeatherSettings {
    /// fixed | gps
    pub mode: String,
    pub lat: f64,
    pub lon: f64,
    pub name: String,
}

impl Default for WeatherSettings {
    fn default() -> Self {
        Self {
            mode: "fixed".to_string(),
            lat: 13.7563,
            lon: 100.5018,
            name: "Bangkok".to_string(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct MusicSettings {
    pub dirs: Vec<String>,
    pub volume: f32,
}

impl Default for MusicSettings {
    fn default() -> Self {
        Self {
            dirs: default_music_dirs(),
            volume: 0.7,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct AssistantSettings {
    pub enabled: bool,
    pub listen_seconds: u32,
    pub cloud_enabled: bool,
    pub cloud_base_url: String,
    pub cloud_model: String,
    pub cloud_api_key: String,
}

impl Default for AssistantSettings {
    fn default() -> Self {
        Self {
            enabled: true,
            listen_seconds: 6,
            cloud_enabled: false,
            cloud_base_url: "https://api.openai.com/v1".to_string(),
            cloud_model: "gpt-4o-mini".to_string(),
            cloud_api_key: String::new(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase", default)]
pub struct SavedPlaces {
    pub home: Option<Place>,
    pub work: Option<Place>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Settings {
    pub version: u32,
    pub onboarded: bool,
    /// auto | dark | light
    pub theme: String,
    pub ui_scale: f64,
    pub fullscreen: bool,
    pub keep_awake: bool,
    pub voice_guidance: bool,
    pub clock_24h: bool,
    /// metric | imperial
    pub units: String,
    pub gps: GpsSettings,
    pub map: MapSettings,
    pub routing: RoutingSettings,
    pub weather: WeatherSettings,
    pub music: MusicSettings,
    pub assistant: AssistantSettings,
    pub places: SavedPlaces,
    pub recent: Vec<Place>,
    pub favorites: Vec<Place>,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            version: 1,
            onboarded: false,
            theme: "auto".to_string(),
            ui_scale: 1.0,
            fullscreen: true,
            keep_awake: true,
            voice_guidance: true,
            clock_24h: true,
            units: "metric".to_string(),
            gps: GpsSettings::default(),
            map: MapSettings::default(),
            routing: RoutingSettings::default(),
            weather: WeatherSettings::default(),
            music: MusicSettings::default(),
            assistant: AssistantSettings::default(),
            places: SavedPlaces::default(),
            recent: Vec::new(),
            favorites: Vec::new(),
        }
    }
}

impl Settings {
    pub fn load() -> Self {
        let path = settings_path();
        if let Ok(text) = std::fs::read_to_string(&path) {
            match serde_json::from_str::<Settings>(&text) {
                Ok(mut settings) => {
                    settings.sanitize();
                    return settings;
                }
                Err(error) => {
                    crate::log::error(&format!(
                        "Configuración inválida en {}: {}",
                        path.display(),
                        error
                    ));
                    let _ = std::fs::rename(&path, path.with_extension("json.bak"));
                }
            }
        }
        let mut settings = Settings::default();
        settings.sanitize();
        settings
    }

    pub fn save(&self) -> Result<(), String> {
        let path = settings_path();
        if let Some(parent) = path.parent() {
            paths::ensure_dir(parent)?;
        }
        let json = serde_json::to_string_pretty(self)
            .map_err(|e| format!("No se pudo serializar la configuración: {e}"))?;
        let tmp = path.with_extension("json.tmp");
        std::fs::write(&tmp, json)
            .map_err(|e| format!("No se pudo escribir la configuración: {e}"))?;
        std::fs::rename(&tmp, &path)
            .map_err(|e| format!("No se pudo guardar la configuración: {e}"))?;
        Ok(())
    }

    pub fn sanitize(&mut self) {
        if !matches!(self.theme.as_str(), "auto" | "dark" | "light") {
            self.theme = "auto".to_string();
        }
        if !matches!(self.gps.mode.as_str(), "auto" | "off" | "demo") {
            self.gps.mode = "auto".to_string();
        }
        if !matches!(self.map.style.as_str(), "dark" | "light") {
            self.map.style = "dark".to_string();
        }
        if !matches!(self.weather.mode.as_str(), "fixed" | "gps") {
            self.weather.mode = "fixed".to_string();
        }
        if !matches!(self.units.as_str(), "metric" | "imperial") {
            self.units = "metric".to_string();
        }
        self.ui_scale = self.ui_scale.clamp(0.8, 1.6);
        self.music.volume = self.music.volume.clamp(0.0, 1.0);
        self.gps.baud = match self.gps.baud {
            4800 | 9600 | 19200 | 38400 | 57600 | 115200 => self.gps.baud,
            _ => 9600,
        };
        if self.routing.server.trim().is_empty() {
            self.routing.server = "https://router.project-osrm.org".to_string();
        }
        if !matches!(self.routing.profile.as_str(), "driving" | "cycling" | "foot") {
            self.routing.profile = "driving".to_string();
        }
        self.recent.truncate(12);
        self.favorites.truncate(24);
        self.assistant.listen_seconds = self.assistant.listen_seconds.clamp(3, 15);
        if self.assistant.cloud_base_url.trim().is_empty() {
            self.assistant.cloud_base_url = "https://api.openai.com/v1".to_string();
        }
        if self.assistant.cloud_model.trim().is_empty() {
            self.assistant.cloud_model = "gpt-4o-mini".to_string();
        }
    }

}

pub fn settings_path() -> PathBuf {
    paths::config_dir().join("settings.json")
}

fn default_music_dirs() -> Vec<String> {
    let home = paths::home_dir();
    ["Music", "Música", "Musica"]
        .iter()
        .map(|name| home.join(name))
        .filter(|path| path.is_dir())
        .map(|path| path.to_string_lossy().to_string())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn settings_are_sanitized() {
        let mut settings = Settings::default();
        settings.ui_scale = 99.0;
        settings.music.volume = -3.0;
        settings.gps.mode = "wat".into();
        settings.sanitize();
        assert_eq!(settings.ui_scale, 1.6);
        assert_eq!(settings.music.volume, 0.0);
        assert_eq!(settings.gps.mode, "auto");
    }

}
