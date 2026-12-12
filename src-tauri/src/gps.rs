use serde::{Deserialize, Serialize};
use std::io::{BufRead, BufReader};
use std::sync::{Arc, Mutex};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use crate::state::AppState;

pub type SharedGps = Arc<Mutex<GpsState>>;

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct GpsFix {
    pub lat: f64,
    pub lon: f64,
    pub speed_kmh: f64,
    pub heading: f64,
    pub altitude_m: Option<f64>,
    pub accuracy_m: Option<f64>,
    pub satellites: Option<u32>,
    pub hdop: Option<f64>,
    pub valid: bool,
    pub updated_at: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GpsState {
    /// disabled | no_device | searching | ok | error
    pub status: String,
    pub fix: Option<GpsFix>,
    pub error: Option<String>,
    pub port: Option<String>,
    pub source: String,
    pub updated_at: u64,
}

impl Default for GpsState {
    fn default() -> Self {
        Self {
            status: "searching".to_string(),
            fix: None,
            error: None,
            port: None,
            source: "serial".to_string(),
            updated_at: 0,
        }
    }
}

#[derive(Debug, Clone)]
pub struct GpsConfig {
    pub mode: String,
    pub port: Option<String>,
    pub baud: u32,
}

impl Default for GpsConfig {
    fn default() -> Self {
        Self {
            mode: "auto".to_string(),
            port: None,
            baud: 9600,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SerialPortInfo {
    pub name: String,
    pub kind: String,
    pub manufacturer: Option<String>,
}

fn now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}

pub fn spawn_monitor(shared: SharedGps, config: Arc<Mutex<GpsConfig>>) {
    std::thread::Builder::new()
        .name("caros-gps".into())
        .spawn(move || monitor_loop(shared, config))
        .ok();
}

fn set_status(shared: &SharedGps, status: &str, error: Option<String>, port: Option<String>) {
    if let Ok(mut state) = shared.lock() {
        state.status = status.to_string();
        state.error = error;
        state.port = port;
        state.updated_at = now_ms();
    }
}

fn monitor_loop(shared: SharedGps, config: Arc<Mutex<GpsConfig>>) {
    let mut announced_no_device = false;
    loop {
        let cfg = config.lock().map(|c| c.clone()).unwrap_or_default();

        if cfg.mode == "off" {
            set_status(&shared, "disabled", None, None);
            std::thread::sleep(Duration::from_secs(2));
            continue;
        }

        let port = cfg.port.clone().or_else(detect_port);
        let Some(port) = port else {
            set_status(
                &shared,
                "no_device",
                Some("No se encontró ningún receptor GPS serie.".to_string()),
                None,
            );
            if !announced_no_device {
                crate::log::info("GPS: no hay puertos serie disponibles");
                announced_no_device = true;
            }
            std::thread::sleep(Duration::from_secs(5));
            continue;
        };
        announced_no_device = false;

        set_status(&shared, "searching", None, Some(port.clone()));
        crate::log::info(&format!("GPS: abriendo {port} a {} baudios", cfg.baud));

        match open_and_read(&shared, &config, &cfg, &port) {
            Ok(()) => {}
            Err(error) => {
                crate::log::error(&format!("GPS: {error}"));
                set_status(&shared, "error", Some(error), Some(port));
                std::thread::sleep(Duration::from_secs(5));
            }
        }
    }
}

fn open_and_read(
    shared: &SharedGps,
    config: &Arc<Mutex<GpsConfig>>,
    cfg: &GpsConfig,
    port_name: &str,
) -> Result<(), String> {
    let port = serialport::new(port_name, cfg.baud)
        .timeout(Duration::from_millis(1500))
        .open()
        .map_err(|e| format!("No se pudo abrir {port_name}: {e}"))?;

    let mut reader = BufReader::new(port);
    let mut line = String::new();
    let started = std::time::Instant::now();
    let mut last_fix = std::time::Instant::now();
    let mut lines_seen: u32 = 0;

    while started.elapsed() < Duration::from_secs(25) {
        line.clear();
        match reader.read_line(&mut line) {
            Ok(0) => return Err("El GPS cerró la conexión".to_string()),
            Ok(_) => {
                if apply_nmea_line(shared, &line) {
                    last_fix = std::time::Instant::now();
                }
                if last_fix.elapsed() > Duration::from_secs(8) {
                    if let Ok(mut state) = shared.lock() {
                        if state.status == "ok" {
                            state.status = "searching".to_string();
                            state.updated_at = now_ms();
                        }
                    }
                }
                lines_seen += 1;
                if lines_seen % 12 == 0 {
                    if let Ok(current) = config.lock() {
                        if current.mode != "auto" || current.port != cfg.port {
                            return Ok(());
                        }
                    }
                }
            }
            Err(error) if error.kind() == std::io::ErrorKind::TimedOut => continue,
            Err(error) => return Err(format!("Error leyendo {port_name}: {error}")),
        }
    }
    Ok(())
}

#[derive(Debug, Default)]
struct ParsedNmea {
    lat: Option<f64>,
    lon: Option<f64>,
    speed_kmh: Option<f64>,
    heading: Option<f64>,
    altitude: Option<f64>,
    satellites: Option<u32>,
    hdop: Option<f64>,
    valid: Option<bool>,
}

fn apply_nmea_line(shared: &SharedGps, line: &str) -> bool {
    let Some(data) = parse_nmea(line) else {
        return false;
    };

    let Ok(mut state) = shared.lock() else {
        return false;
    };
    let now = now_ms();
    let has_position = data.lat.is_some() && data.lon.is_some();
    let valid;
    {
        let fix = state.fix.get_or_insert_with(GpsFix::default);
        if let Some(lat) = data.lat {
            fix.lat = lat;
        }
        if let Some(lon) = data.lon {
            fix.lon = lon;
        }
        if let Some(speed) = data.speed_kmh {
            fix.speed_kmh = speed;
        }
        if let Some(heading) = data.heading {
            fix.heading = heading;
        }
        if let Some(altitude) = data.altitude {
            fix.altitude_m = Some(altitude);
        }
        if let Some(satellites) = data.satellites {
            fix.satellites = Some(satellites);
        }
        if let Some(hdop) = data.hdop {
            fix.hdop = Some(hdop);
            fix.accuracy_m = Some((hdop * 5.0).max(3.0));
        }
        if let Some(value) = data.valid {
            fix.valid = value;
        }
        fix.updated_at = now;
        valid = fix.valid;
    }
    state.updated_at = now;
    state.source = "serial".to_string();

    if valid && has_position {
        state.status = "ok".to_string();
        state.error = None;
        true
    } else {
        if state.status == "ok" {
            state.status = "searching".to_string();
        }
        false
    }
}

fn parse_nmea(sentence: &str) -> Option<ParsedNmea> {
    let sentence = sentence.trim();
    if !sentence.starts_with('$') {
        return None;
    }
    if let Some(star) = sentence.find('*') {
        let body = &sentence[1..star];
        let expected = sentence.get(star + 1..star + 3)?;
        let expected = u8::from_str_radix(expected, 16).ok()?;
        let actual = body.bytes().fold(0u8, |acc, byte| acc ^ byte);
        if expected != actual {
            return None;
        }
    }
    let body = sentence.split('*').next().unwrap_or(sentence);
    let parts: Vec<&str> = body.split(',').collect();
    match parts.first()? {
        &"$GPRMC" | &"$GNRMC" => parse_rmc(&parts),
        &"$GPGGA" | &"$GNGGA" => parse_gga(&parts),
        &"$GPVTG" | &"$GNVTG" => parse_vtg(&parts),
        &"$GPGSA" | &"$GNGSA" => parse_gsa(&parts),
        _ => None,
    }
}

fn parse_rmc(parts: &[&str]) -> Option<ParsedNmea> {
    if parts.len() < 10 {
        return None;
    }
    let status = parts[2];
    if status != "A" {
        return Some(ParsedNmea {
            valid: Some(false),
            ..Default::default()
        });
    }
    let lat = nmea_coord(parts[3], parts[4])?;
    let lon = nmea_coord(parts[5], parts[6])?;
    let speed_kmh = parts[7].parse::<f64>().ok().map(|knots| knots * 1.852);
    let heading = parts[8].parse::<f64>().ok();
    Some(ParsedNmea {
        lat: Some(lat),
        lon: Some(lon),
        speed_kmh,
        heading,
        valid: Some(true),
        ..Default::default()
    })
}

fn parse_gga(parts: &[&str]) -> Option<ParsedNmea> {
    if parts.len() < 10 {
        return None;
    }
    let quality: u8 = parts[6].parse().ok()?;
    let lat = nmea_coord(parts[2], parts[3])?;
    let lon = nmea_coord(parts[4], parts[5])?;
    let satellites = parts[7].parse::<u32>().ok();
    let hdop = parts[8].parse::<f64>().ok();
    let altitude = parts[9].parse::<f64>().ok();
    Some(ParsedNmea {
        lat: Some(lat),
        lon: Some(lon),
        altitude,
        satellites,
        hdop,
        valid: Some(quality > 0),
        ..Default::default()
    })
}

fn parse_vtg(parts: &[&str]) -> Option<ParsedNmea> {
    if parts.len() < 8 {
        return None;
    }
    let heading = parts[1].parse::<f64>().ok();
    let speed_kmh = parts[7].parse::<f64>().ok();
    Some(ParsedNmea {
        heading,
        speed_kmh,
        ..Default::default()
    })
}

fn parse_gsa(parts: &[&str]) -> Option<ParsedNmea> {
    if parts.len() < 18 {
        return None;
    }
    let used = parts[2..14]
        .iter()
        .filter(|id| !id.is_empty())
        .count() as u32;
    let hdop = parts[16].parse::<f64>().ok();
    Some(ParsedNmea {
        satellites: if used > 0 { Some(used) } else { None },
        hdop,
        ..Default::default()
    })
}

fn nmea_coord(value: &str, hemisphere: &str) -> Option<f64> {
    let dot = value.find('.')?;
    if dot < 3 {
        return None;
    }
    let degrees: f64 = value[..dot - 2].parse().ok()?;
    let minutes: f64 = value[dot - 2..].parse().ok()?;
    let decimal = degrees + minutes / 60.0;
    match hemisphere {
        "S" | "W" => Some(-decimal),
        "N" | "E" => Some(decimal),
        _ => None,
    }
}

fn detect_port() -> Option<String> {
    let ports = serialport::available_ports().unwrap_or_default();
    let mut candidates: Vec<String> = ports
        .into_iter()
        .map(|port| port.port_name)
        .filter(|name| {
            name.contains("ttyUSB")
                || name.contains("ttyACM")
                || name.contains("rfcomm")
        })
        .collect();
    candidates.sort_by_key(|name| {
        if name.contains("ttyUSB") || name.contains("ttyACM") {
            0
        } else if name.contains("rfcomm") {
            1
        } else {
            2
        }
    });
    candidates.into_iter().next()
}

#[tauri::command]
pub fn get_gps_state(state: tauri::State<'_, AppState>) -> GpsState {
    state.gps.lock().map(|s| s.clone()).unwrap_or_default()
}

#[tauri::command]
pub fn list_serial_ports() -> Vec<SerialPortInfo> {
    serialport::available_ports()
        .unwrap_or_default()
        .into_iter()
        .map(|port| {
            let (kind, manufacturer) = match &port.port_type {
                serialport::SerialPortType::UsbPort(info) => {
                    ("usb".to_string(), info.manufacturer.clone())
                }
                serialport::SerialPortType::BluetoothPort => ("bluetooth".to_string(), None),
                serialport::SerialPortType::PciPort => ("pci".to_string(), None),
                serialport::SerialPortType::Unknown => ("desconocido".to_string(), None),
            };
            SerialPortInfo {
                name: port.port_name,
                kind,
                manufacturer,
            }
        })
        .collect()
}

#[tauri::command]
pub fn set_gps_config(
    state: tauri::State<'_, AppState>,
    mode: String,
    port: Option<String>,
    baud: u32,
) -> Result<GpsState, String> {
    if !matches!(mode.as_str(), "auto" | "off") {
        return Err("Modo de GPS no válido".to_string());
    }
    let baud = match baud {
        4800 | 9600 | 19200 | 38400 | 57600 | 115200 => baud,
        _ => 9600,
    };
    {
        let mut settings = state.settings.lock().map_err(|_| "Estado bloqueado")?;
        settings.gps.mode = mode.clone();
        settings.gps.port = port.clone();
        settings.gps.baud = baud;
        settings.save()?;
    }
    if let Ok(mut config) = state.gps_config.lock() {
        config.mode = mode;
        config.port = port;
        config.baud = baud;
    }
    if let Ok(mut gps) = state.gps.lock() {
        gps.status = "searching".to_string();
        gps.error = None;
        gps.port = None;
    }
    Ok(state.gps.lock().map(|s| s.clone()).unwrap_or_default())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn with_checksum(body: &str) -> String {
        let checksum = body.bytes().fold(0u8, |acc, byte| acc ^ byte);
        format!("${body}*{checksum:02X}")
    }

    #[test]
    fn parses_rmc() {
        let sentence = with_checksum("GPRMC,123519,A,4807.038,N,01131.000,E,022.4,084.4,230394,003.1,W");
        let data = parse_nmea(&sentence).expect("nmea");
        assert!((data.lat.unwrap() - 48.1173).abs() < 0.001);
        assert!((data.lon.unwrap() - 11.516666).abs() < 0.001);
        assert!((data.speed_kmh.unwrap() - 41.4848).abs() < 0.01);
        assert_eq!(data.valid, Some(true));
    }

    #[test]
    fn parses_gga_altitude() {
        let sentence = with_checksum("GPGGA,123519,4807.038,N,01131.000,E,1,08,0.9,545.4,M,46.9,M,,");
        let data = parse_nmea(&sentence).expect("nmea");
        assert_eq!(data.satellites, Some(8));
        assert_eq!(data.altitude, Some(545.4));
        assert_eq!(data.hdop, Some(0.9));
    }

    #[test]
    fn rejects_bad_checksum() {
        assert!(parse_nmea("$GPRMC,123519,A,4807.038,N,01131.000,E,022.4,084.4,230394,003.1,W*00").is_none());
    }

    #[test]
    fn parses_southern_hemisphere() {
        assert!((nmea_coord("2232.123", "S").unwrap() + 22.535383).abs() < 0.0001);
    }
}
