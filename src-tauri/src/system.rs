use serde::Serialize;
use tauri::Manager;
use std::path::Path;
use std::process::{Command, Stdio};

use crate::settings::Settings;
use crate::state::AppState;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SystemStatus {
    pub battery_percent: Option<u8>,
    pub battery_state: String,
    pub on_ac: bool,
    pub network_online: bool,
    pub network_iface: Option<String>,
    pub wifi_ssid: Option<String>,
    pub bluetooth_available: bool,
    pub bluetooth_powered: bool,
    pub volume_percent: Option<u8>,
    pub volume_muted: bool,
    pub memory_total_mb: u64,
    pub memory_used_mb: u64,
    pub storage_free_gb: f64,
    pub cpu_model: String,
    pub cpu_temp_c: Option<f64>,
    pub uptime_s: u64,
    pub hostname: String,
    pub kernel: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BluetoothDevice {
    pub mac: String,
    pub name: String,
    pub connected: bool,
    pub paired: bool,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AppInfo {
    pub version: String,
    pub platform: String,
    pub arch: String,
    pub hostname: String,
    pub cpu_model: String,
    pub total_ram_mb: u64,
    pub kernel: String,
    pub debug: bool,
}

fn run_cmd(program: &str, args: &[&str], timeout_secs: u64) -> Option<String> {
    let output = Command::new("timeout")
        .arg("-k")
        .arg("1s")
        .arg(format!("{timeout_secs}s"))
        .arg(program)
        .args(args)
        .stdin(Stdio::null())
        .stderr(Stdio::null())
        .output()
        .ok()?;
    let stdout = String::from_utf8_lossy(&output.stdout).to_string();
    let stderr = String::from_utf8_lossy(&output.stderr).to_string();
    if output.status.success() {
        Some(stdout)
    } else if !stdout.trim().is_empty() {
        Some(stdout)
    } else {
        let _ = stderr;
        None
    }
}

fn read_trimmed(path: &str) -> Option<String> {
    std::fs::read_to_string(path)
        .ok()
        .map(|value| value.trim().to_string())
}

fn cpu_model() -> String {
    if let Ok(content) = std::fs::read_to_string("/proc/cpuinfo") {
        for line in content.lines() {
            if let Some(value) = line.strip_prefix("model name") {
                if let Some((_, value)) = value.split_once(':') {
                    return value.trim().to_string();
                }
            }
        }
    }
    "CPU desconocida".to_string()
}

fn memory() -> (u64, u64) {
    let mut total_kb = 0u64;
    let mut available_kb = 0u64;
    if let Ok(content) = std::fs::read_to_string("/proc/meminfo") {
        for line in content.lines() {
            if let Some(value) = line.strip_prefix("MemTotal:") {
                total_kb = value
                    .split_whitespace()
                    .next()
                    .and_then(|v| v.parse().ok())
                    .unwrap_or(0);
            }
            if let Some(value) = line.strip_prefix("MemAvailable:") {
                available_kb = value
                    .split_whitespace()
                    .next()
                    .and_then(|v| v.parse().ok())
                    .unwrap_or(0);
            }
        }
    }
    let total_mb = total_kb / 1024;
    let used_mb = (total_kb.saturating_sub(available_kb)) / 1024;
    (total_mb, used_mb)
}

fn battery() -> (Option<u8>, String, bool) {
    let mut percent = None;
    let mut state = "Desconocida".to_string();
    let mut on_ac = false;
    if let Ok(entries) = std::fs::read_dir("/sys/class/power_supply") {
        for entry in entries.flatten() {
            let path = entry.path();
            let supply_type = read_trimmed(&path.join("type").to_string_lossy()).unwrap_or_default();
            if supply_type == "Battery" && percent.is_none() {
                percent = read_trimmed(&path.join("capacity").to_string_lossy())
                    .and_then(|v| v.parse::<u8>().ok());
                state = read_trimmed(&path.join("status").to_string_lossy())
                    .unwrap_or_else(|| "Desconocida".to_string());
            }
            if supply_type == "Mains" || supply_type == "USB" {
                if read_trimmed(&path.join("online").to_string_lossy()).as_deref() == Some("1") {
                    on_ac = true;
                }
            }
        }
    }
    (percent, state, on_ac)
}

fn network() -> (bool, Option<String>, Option<String>) {
    let mut iface = None;
    let mut online = false;
    if let Ok(entries) = std::fs::read_dir("/sys/class/net") {
        for entry in entries.flatten() {
            let name = entry.file_name().to_string_lossy().to_string();
            if name == "lo" {
                continue;
            }
            let state = read_trimmed(&entry.path().join("operstate").to_string_lossy())
                .unwrap_or_default();
            if state == "up" || state == "unknown" {
                online = true;
                if iface.is_none() {
                    iface = Some(name);
                }
            }
        }
    }
    let mut ssid = None;
    if let Some(output) = run_cmd(
        "nmcli",
        &["-t", "-f", "ACTIVE,SSID", "dev", "wifi"],
        2,
    ) {
        for line in output.lines() {
            if let Some(value) = line.strip_prefix("yes:") {
                if !value.trim().is_empty() {
                    ssid = Some(value.trim().to_string());
                    break;
                }
            }
        }
    }
    if ssid.is_none() {
        if let Some(output) = run_cmd("iwgetid", &["-r"], 1) {
            let value = output.trim();
            if !value.is_empty() {
                ssid = Some(value.to_string());
            }
        }
    }
    (online, iface, ssid)
}

fn bluetooth() -> (bool, bool) {
    let available = std::fs::read_dir("/sys/class/bluetooth")
        .map(|entries| entries.flatten().next().is_some())
        .unwrap_or(false);
    if !available {
        return (false, false);
    }
    let mut powered = true;
    if let Ok(entries) = std::fs::read_dir("/sys/class/rfkill") {
        for entry in entries.flatten() {
            let path = entry.path();
            let kind = read_trimmed(&path.join("type").to_string_lossy()).unwrap_or_default();
            if kind == "bluetooth" {
                let soft = read_trimmed(&path.join("soft").to_string_lossy()).unwrap_or_default();
                let hard = read_trimmed(&path.join("hard").to_string_lossy()).unwrap_or_default();
                if soft == "1" || hard == "1" {
                    powered = false;
                }
            }
        }
    }
    (available, powered)
}

fn volume() -> (Option<u8>, bool) {
    if let Some(output) = run_cmd("wpctl", &["get-volume", "@DEFAULT_AUDIO_SINK@"], 1) {
        let muted = output.contains("[MUTED]");
        let value = output
            .split_whitespace()
            .nth(1)
            .and_then(|v| v.parse::<f64>().ok())
            .map(|v| (v * 100.0).round().clamp(0.0, 100.0) as u8);
        if value.is_some() {
            return (value, muted);
        }
    }
    if let Some(output) = run_cmd("pactl", &["get-sink-volume", "@DEFAULT_SINK@"], 1) {
        let muted = output.contains("muted");
        for token in output.split_whitespace() {
            if let Some(value) = token.strip_suffix('%') {
                if let Ok(percent) = value.parse::<u8>() {
                    return (Some(percent.min(100)), muted);
                }
            }
        }
    }
    (None, false)
}

fn storage_free_gb() -> f64 {
    if let Some(output) = run_cmd("df", &["-k", "/"], 2) {
        if let Some(line) = output.lines().last() {
            let parts: Vec<&str> = line.split_whitespace().collect();
            if parts.len() >= 4 {
                if let Ok(kb) = parts[3].parse::<f64>() {
                    return (kb / 1024.0 / 1024.0 * 10.0).round() / 10.0;
                }
            }
        }
    }
    0.0
}

fn cpu_temp() -> Option<f64> {
    let mut max: Option<f64> = None;
    if let Ok(entries) = std::fs::read_dir("/sys/class/thermal") {
        for entry in entries.flatten() {
            let name = entry.file_name().to_string_lossy().to_string();
            if !name.starts_with("thermal_zone") {
                continue;
            }
            let value = read_trimmed(&entry.path().join("temp").to_string_lossy())
                .and_then(|v| v.parse::<f64>().ok());
            if let Some(value) = value {
                let celsius = if value > 1000.0 { value / 1000.0 } else { value };
                if celsius > 0.0 && celsius < 150.0 {
                    max = Some(max.map_or(celsius, |current| current.max(celsius)));
                }
            }
        }
    }
    max.map(|value| (value * 10.0).round() / 10.0)
}

fn uptime() -> u64 {
    read_trimmed("/proc/uptime")
        .and_then(|value| value.split_whitespace().next().map(|v| v.to_string()))
        .and_then(|v| v.parse::<f64>().ok())
        .map(|v| v as u64)
        .unwrap_or(0)
}

fn hostname() -> String {
    read_trimmed("/etc/hostname").unwrap_or_else(|| "caros".to_string())
}

fn kernel() -> String {
    run_cmd("uname", &["-r"], 1)
        .map(|value| value.trim().to_string())
        .unwrap_or_else(|| "Linux".to_string())
}

fn collect_status() -> SystemStatus {
    let (battery_percent, battery_state, on_ac) = battery();
    let (network_online, network_iface, wifi_ssid) = network();
    let (bluetooth_available, bluetooth_powered) = bluetooth();
    let (volume_percent, volume_muted) = volume();
    let (memory_total_mb, memory_used_mb) = memory();
    SystemStatus {
        battery_percent,
        battery_state,
        on_ac,
        network_online,
        network_iface,
        wifi_ssid,
        bluetooth_available,
        bluetooth_powered,
        volume_percent,
        volume_muted,
        memory_total_mb,
        memory_used_mb,
        storage_free_gb: storage_free_gb(),
        cpu_model: cpu_model(),
        cpu_temp_c: cpu_temp(),
        uptime_s: uptime(),
        hostname: hostname(),
        kernel: kernel(),
    }
}

#[tauri::command]
pub async fn get_system_status() -> Result<SystemStatus, String> {
    tauri::async_runtime::spawn_blocking(collect_status)
        .await
        .map_err(|e| format!("No se pudo leer el estado del sistema: {e}"))
}

#[tauri::command]
pub async fn get_bluetooth_devices() -> Result<Vec<BluetoothDevice>, String> {
    tauri::async_runtime::spawn_blocking(|| {
        let mut devices: Vec<BluetoothDevice> = Vec::new();
        if let Some(output) = run_cmd("bluetoothctl", &["devices", "Connected"], 3) {
            for line in output.lines() {
                if let Some(rest) = line.strip_prefix("Device ") {
                    let mut parts = rest.splitn(2, ' ');
                    let mac = parts.next().unwrap_or("").to_string();
                    let name = parts.next().unwrap_or("Dispositivo").to_string();
                    if mac.is_empty() {
                        continue;
                    }
                    devices.push(BluetoothDevice {
                        mac,
                        name,
                        connected: true,
                        paired: true,
                    });
                }
            }
        }
        if let Some(output) = run_cmd("bluetoothctl", &["devices", "Paired"], 3) {
            for line in output.lines() {
                if let Some(rest) = line.strip_prefix("Device ") {
                    let mut parts = rest.splitn(2, ' ');
                    let mac = parts.next().unwrap_or("").to_string();
                    let name = parts.next().unwrap_or("Dispositivo").to_string();
                    if mac.is_empty() {
                        continue;
                    }
                    if let Some(existing) = devices.iter_mut().find(|device| device.mac == mac) {
                        existing.paired = true;
                    } else {
                        devices.push(BluetoothDevice {
                            mac,
                            name,
                            connected: false,
                            paired: true,
                        });
                    }
                }
            }
        }
        devices.sort_by(|a, b| b.connected.cmp(&a.connected).then(a.name.cmp(&b.name)));
        devices
    })
    .await
    .map_err(|e| format!("No se pudo consultar Bluetooth: {e}"))
}

#[tauri::command]
pub fn set_system_volume(percent: u8) -> Result<(), String> {
    let percent = percent.min(100);
    let value = percent.to_string();
    if Command::new("wpctl")
        .args(["set-volume", "@DEFAULT_AUDIO_SINK@", &format!("{value}%")])
        .status()
        .map(|status| status.success())
        .unwrap_or(false)
    {
        return Ok(());
    }
    if Command::new("pactl")
        .args(["set-sink-volume", "@DEFAULT_SINK@", &format!("{value}%")])
        .status()
        .map(|status| status.success())
        .unwrap_or(false)
    {
        return Ok(());
    }
    Err("No se pudo cambiar el volumen del sistema (wpctl/pactl no disponible)".to_string())
}

#[tauri::command]
pub fn open_system_settings(panel: Option<String>) -> Result<(), String> {
    let panel = panel.unwrap_or_default();
    let (program, args): (&str, Vec<&str>) = match panel.as_str() {
        "bluetooth" => ("gnome-control-center", vec!["bluetooth"]),
        "wifi" => ("gnome-control-center", vec!["wifi"]),
        "display" => ("gnome-control-center", vec!["display"]),
        "sound" => ("gnome-control-center", vec!["sound"]),
        "power" => ("gnome-control-center", vec!["power"]),
        _ => ("gnome-control-center", vec![]),
    };
    if Command::new(program)
        .args(&args)
        .stdin(Stdio::null())
        .spawn()
        .is_ok()
    {
        return Ok(());
    }
    if panel == "bluetooth" {
        for candidate in ["blueman-manager", "bluetooth-settings"] {
            if Command::new(candidate).spawn().is_ok() {
                return Ok(());
            }
        }
    }
    for candidate in ["xfce4-settings-manager", "systemsettings", "gnome-control-center"] {
        if Command::new(candidate).spawn().is_ok() {
            return Ok(());
        }
    }
    Err("No se encontró la configuración del sistema".to_string())
}

pub fn open_path(path: &Path) -> Result<(), String> {
    if Command::new("xdg-open")
        .arg(path)
        .stdin(Stdio::null())
        .spawn()
        .is_ok()
    {
        return Ok(());
    }
    if Command::new("gio")
        .args(["open", &path.to_string_lossy()])
        .stdin(Stdio::null())
        .spawn()
        .is_ok()
    {
        return Ok(());
    }
    Err("No se pudo abrir la carpeta".to_string())
}

#[tauri::command]
pub fn open_external(url: String) -> Result<(), String> {
    let allowed = ["https://", "http://", "tel:", "mailto:", "geo:"];
    if !allowed.iter().any(|prefix| url.starts_with(prefix)) {
        return Err("Enlace no permitido".to_string());
    }
    if Command::new("xdg-open")
        .arg(&url)
        .stdin(Stdio::null())
        .spawn()
        .is_ok()
    {
        Ok(())
    } else {
        Err("No se pudo abrir el enlace".to_string())
    }
}

#[tauri::command]
pub async fn get_app_info() -> Result<AppInfo, String> {
    tauri::async_runtime::spawn_blocking(|| {
        let (total_ram_mb, _) = memory();
        AppInfo {
            version: env!("CARGO_PKG_VERSION").to_string(),
            platform: std::env::consts::OS.to_string(),
            arch: std::env::consts::ARCH.to_string(),
            hostname: hostname(),
            cpu_model: cpu_model(),
            total_ram_mb,
            kernel: kernel(),
            debug: cfg!(debug_assertions),
        }
    })
    .await
    .map_err(|e| format!("No se pudo leer la información del equipo: {e}"))
}

#[tauri::command]
pub fn get_logs(lines: Option<usize>) -> String {
    crate::log::read_tail(lines.unwrap_or(250).min(2000))
}

#[tauri::command]
pub fn set_ui_scale(
    app: tauri::AppHandle,
    state: tauri::State<'_, AppState>,
    scale: f64,
) -> Result<Settings, String> {
    let scale = scale.clamp(0.8, 1.6);
    {
        let mut settings = state.settings.lock().map_err(|_| "Ajustes bloqueados")?;
        settings.ui_scale = scale;
        settings.save()?;
    }
    if let Some(window) = app.get_webview_window("main") {
        window
            .set_zoom(scale)
            .map_err(|e| format!("No se pudo cambiar la escala: {e}"))?;
    }
    Ok(state.settings_snapshot())
}

#[tauri::command]
pub fn set_fullscreen(
    app: tauri::AppHandle,
    state: tauri::State<'_, AppState>,
    enabled: bool,
) -> Result<Settings, String> {
    {
        let mut settings = state.settings.lock().map_err(|_| "Ajustes bloqueados")?;
        settings.fullscreen = enabled;
        settings.save()?;
    }
    if let Some(window) = app.get_webview_window("main") {
        window
            .set_fullscreen(enabled)
            .map_err(|e| format!("No se pudo cambiar la pantalla completa: {e}"))?;
    }
    Ok(state.settings_snapshot())
}

#[tauri::command]
pub fn quit_app(app: tauri::AppHandle) {
    app.exit(0);
}

#[tauri::command]
pub fn restart_app(app: tauri::AppHandle) {
    app.restart();
}
