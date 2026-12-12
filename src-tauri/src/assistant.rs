use libloading::Library;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::ffi::{CStr, CString};
use std::os::raw::{c_char, c_int, c_void};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::Duration;

use crate::paths;
use crate::settings::Place;
use crate::state::AppState;

const VOSK_LIB_URL: &str =
    "https://github.com/alphacep/vosk-api/releases/download/v0.3.45/vosk-linux-x86_64-0.3.45.zip";
const VOSK_MODEL_URL: &str =
    "https://alphacephei.com/vosk/models/vosk-model-small-es-0.42.zip";
const VOSK_MODEL_DIR: &str = "vosk-model-small-es-0.42";

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AssistantStatus {
    pub enabled: bool,
    pub ready: bool,
    pub library_ready: bool,
    pub model_ready: bool,
    pub model_size_mb: f64,
    pub listen_seconds: u32,
    pub cloud_enabled: bool,
    pub engine: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AssistantReply {
    pub transcript: String,
    pub intent: String,
    pub action: String,
    pub query: Option<String>,
    pub category: Option<String>,
    pub auto_route: bool,
    pub speech: String,
    pub source: String,
    #[serde(default)]
    pub places: Vec<Place>,
}

fn vosk_dir() -> PathBuf {
    paths::data_dir().join("vosk")
}

fn library_path() -> PathBuf {
    vosk_dir().join("libvosk.so")
}

fn model_path() -> PathBuf {
    vosk_dir().join(VOSK_MODEL_DIR)
}

fn status_for(state: &AppState) -> AssistantStatus {
    let settings = state.settings_snapshot();
    let library_ready = library_path().is_file();
    let model_ready = model_path().is_dir();
    let model_size_mb = directory_size(&model_path()) as f64 / 1024.0 / 1024.0;
    AssistantStatus {
        enabled: settings.assistant.enabled,
        ready: library_ready && model_ready,
        library_ready,
        model_ready,
        model_size_mb: (model_size_mb * 10.0).round() / 10.0,
        listen_seconds: settings.assistant.listen_seconds,
        cloud_enabled: settings.assistant.cloud_enabled
            && !settings.assistant.cloud_api_key.trim().is_empty(),
        engine: "Vosk español (local)".to_string(),
    }
}

fn directory_size(path: &Path) -> u64 {
    let mut total = 0;
    if let Ok(entries) = std::fs::read_dir(path) {
        for entry in entries.flatten() {
            let entry_path = entry.path();
            if entry_path.is_dir() {
                total += directory_size(&entry_path);
            } else if let Ok(meta) = entry.metadata() {
                total += meta.len();
            }
        }
    }
    total
}

#[tauri::command]
pub fn assistant_status(state: tauri::State<'_, AppState>) -> AssistantStatus {
    status_for(state.inner())
}

#[tauri::command]
pub async fn assistant_prepare(
    state: tauri::State<'_, AppState>,
) -> Result<AssistantStatus, String> {
    if !state.settings_snapshot().assistant.enabled {
        return Err("El asistente está desactivado en Ajustes.".to_string());
    }
    let guard = state
        .assistant_lock
        .try_lock()
        .map_err(|_| "Ya se está preparando el asistente.".to_string())?;
    let dir = vosk_dir();
    paths::ensure_dir(&dir)?;

    if !library_path().is_file() {
        let zip_path = dir.join("vosk-lib.zip");
        download_file(&state, VOSK_LIB_URL, &zip_path).await?;
        let target = library_path();
        let result = tauri::async_runtime::spawn_blocking(move || {
            extract_vosk_library(&zip_path, &target)
        })
        .await
        .map_err(|error| format!("No se pudo extraer Vosk: {error}"))?;
        let _ = std::fs::remove_file(&dir.join("vosk-lib.zip"));
        result?;
    }

    if !model_path().is_dir() {
        let zip_path = dir.join("vosk-model.zip");
        download_file(&state, VOSK_MODEL_URL, &zip_path).await?;
        let target = dir.clone();
        let result = tauri::async_runtime::spawn_blocking(move || {
            extract_zip_into(&zip_path, &target)
        })
        .await
        .map_err(|error| format!("No se pudo extraer el modelo: {error}"))?;
        let _ = std::fs::remove_file(&dir.join("vosk-model.zip"));
        result?;
    }

    drop(guard);
    Ok(status_for(state.inner()))
}

async fn download_file(
    state: &AppState,
    url: &str,
    target: &Path,
) -> Result<(), String> {
    let response = state
        .http
        .get(url)
        .timeout(Duration::from_secs(180))
        .send()
        .await
        .map_err(|error| format!("No se pudo descargar el modelo de voz: {error}"))?;
    if !response.status().is_success() {
        return Err(format!(
            "La descarga del modelo de voz respondió {}.",
            response.status()
        ));
    }
    let bytes = response
        .bytes()
        .await
        .map_err(|error| format!("Descarga interrumpida: {error}"))?;
    std::fs::write(target, bytes)
        .map_err(|error| format!("No se pudo guardar el modelo: {error}"))?;
    Ok(())
}

fn extract_vosk_library(zip_path: &Path, target: &Path) -> Result<(), String> {
    let file = std::fs::File::open(zip_path)
        .map_err(|error| format!("No se pudo abrir el archivo de Vosk: {error}"))?;
    let mut archive = zip::ZipArchive::new(file)
        .map_err(|error| format!("Archivo de Vosk inválido: {error}"))?;
    for index in 0..archive.len() {
        let mut entry = archive
            .by_index(index)
            .map_err(|error| format!("Entrada inválida en Vosk: {error}"))?;
        let Some(name) = entry.enclosed_name() else {
            continue;
        };
        if name
            .file_name()
            .and_then(|name| name.to_str())
            .map(|name| name == "libvosk.so")
            .unwrap_or(false)
        {
            let mut output = std::fs::File::create(target)
                .map_err(|error| format!("No se pudo crear libvosk.so: {error}"))?;
            std::io::copy(&mut entry, &mut output)
                .map_err(|error| format!("No se pudo extraer libvosk.so: {error}"))?;
            return Ok(());
        }
    }
    Err("El paquete de Vosk no contiene libvosk.so".to_string())
}

fn extract_zip_into(zip_path: &Path, target: &Path) -> Result<(), String> {
    let file = std::fs::File::open(zip_path)
        .map_err(|error| format!("No se pudo abrir el modelo: {error}"))?;
    let mut archive = zip::ZipArchive::new(file)
        .map_err(|error| format!("Modelo de voz inválido: {error}"))?;
    for index in 0..archive.len() {
        let mut entry = archive
            .by_index(index)
            .map_err(|error| format!("Entrada inválida en el modelo: {error}"))?;
        let Some(relative) = entry.enclosed_name() else {
            continue;
        };
        if !relative
            .components()
            .next()
            .and_then(|component| component.as_os_str().to_str())
            .map(|name| name == VOSK_MODEL_DIR)
            .unwrap_or(false)
        {
            continue;
        }
        let output = target.join(relative);
        if entry.is_dir() {
            paths::ensure_dir(&output)?;
        } else {
            if let Some(parent) = output.parent() {
                paths::ensure_dir(parent)?;
            }
            let mut file = std::fs::File::create(&output)
                .map_err(|error| format!("No se pudo crear {}: {error}", output.display()))?;
            std::io::copy(&mut entry, &mut file)
                .map_err(|error| format!("No se pudo extraer {}: {error}", output.display()))?;
        }
    }
    if model_path().is_dir() {
        Ok(())
    } else {
        Err("El modelo descargado no contiene la carpeta esperada".to_string())
    }
}

#[tauri::command]
pub async fn assistant_listen(
    state: tauri::State<'_, AppState>,
    seconds: Option<u32>,
) -> Result<String, String> {
    let settings = state.settings_snapshot();
    if !settings.assistant.enabled {
        return Err("El asistente está desactivado en Ajustes.".to_string());
    }
    if !library_path().is_file() || !model_path().is_dir() {
        return Err("El modelo local aún no está descargado.".to_string());
    }
    let duration = seconds
        .unwrap_or(settings.assistant.listen_seconds)
        .clamp(3, 15);
    let library = library_path();
    let model = model_path();
    tauri::async_runtime::spawn_blocking(move || {
        let pcm = record_pcm(duration)?;
        transcribe_vosk(&library, &model, &pcm)
    })
    .await
    .map_err(|error| format!("No se pudo ejecutar el reconocimiento: {error}"))?
}

fn record_pcm(duration_seconds: u32) -> Result<Vec<i16>, String> {
    let duration = duration_seconds.to_string();
    let output = Command::new("arecord")
        .args([
            "-q",
            "-f",
            "S16_LE",
            "-r",
            "16000",
            "-c",
            "1",
            "-t",
            "raw",
            "-d",
            &duration,
        ])
        .stdin(Stdio::null())
        .stderr(Stdio::piped())
        .output();

    let bytes = match output {
        Ok(output) if output.status.success() && !output.stdout.is_empty() => output.stdout,
        Ok(output) => {
            let arecord_error = String::from_utf8_lossy(&output.stderr).trim().to_string();
            match record_with_pipewire(duration_seconds) {
                Ok(bytes) => bytes,
                Err(pipewire_error) => {
                    return Err(if arecord_error.is_empty() {
                        pipewire_error
                    } else {
                        format!("{arecord_error} · {pipewire_error}")
                    });
                }
            }
        }
        Err(_) => record_with_pipewire(duration_seconds)?,
    };

    if bytes.len() < 16_000 {
        return Err("No se ha capturado audio suficiente. Revisa el micrófono.".to_string());
    }
    Ok(bytes
        .chunks_exact(2)
        .map(|chunk| i16::from_le_bytes([chunk[0], chunk[1]]))
        .collect())
}

fn record_with_pipewire(duration_seconds: u32) -> Result<Vec<u8>, String> {
    let timeout = format!("{}s", duration_seconds + 1);
    let output = Command::new("timeout")
        .args([
            "-k",
            "1s",
            &timeout,
            "parecord",
            "--rate=16000",
            "--format=s16le",
            "--channels=1",
            "--raw",
        ])
        .stdin(Stdio::null())
        .stderr(Stdio::piped())
        .output()
        .map_err(|error| format!("No se encontró arecord/parecord: {error}"))?;
    if output.stdout.is_empty() {
        let error = String::from_utf8_lossy(&output.stderr).trim().to_string();
        return Err(if error.is_empty() {
            "No se pudo capturar audio del micrófono.".to_string()
        } else {
            format!("No se pudo capturar audio: {error}")
        });
    }
    Ok(output.stdout)
}

type ModelNew = unsafe extern "C" fn(*const c_char) -> *mut c_void;
type ModelFree = unsafe extern "C" fn(*mut c_void);
type RecognizerNew = unsafe extern "C" fn(*mut c_void, f32) -> *mut c_void;
type RecognizerFree = unsafe extern "C" fn(*mut c_void);
type AcceptWaveform = unsafe extern "C" fn(*mut c_void, *const c_char, c_int) -> c_int;
type FinalResult = unsafe extern "C" fn(*mut c_void) -> *const c_char;
type SetLogLevel = unsafe extern "C" fn(c_int);

fn transcribe_vosk(
    library_path: &Path,
    model_path: &Path,
    pcm: &[i16],
) -> Result<String, String> {
    unsafe {
        let library = Library::new(library_path)
            .map_err(|error| format!("No se pudo cargar libvosk.so: {error}"))?;
        let model_new: ModelNew = *library
            .get(b"vosk_model_new\0")
            .map_err(|error| format!("Vosk sin vosk_model_new: {error}"))?;
        let model_free: ModelFree = *library
            .get(b"vosk_model_free\0")
            .map_err(|error| format!("Vosk sin vosk_model_free: {error}"))?;
        let recognizer_new: RecognizerNew = *library
            .get(b"vosk_recognizer_new\0")
            .map_err(|error| format!("Vosk sin vosk_recognizer_new: {error}"))?;
        let recognizer_free: RecognizerFree = *library
            .get(b"vosk_recognizer_free\0")
            .map_err(|error| format!("Vosk sin vosk_recognizer_free: {error}"))?;
        let accept_waveform: AcceptWaveform = *library
            .get(b"vosk_recognizer_accept_waveform\0")
            .map_err(|error| format!("Vosk sin accept_waveform: {error}"))?;
        let final_result: FinalResult = *library
            .get(b"vosk_recognizer_final_result\0")
            .map_err(|error| format!("Vosk sin final_result: {error}"))?;
        if let Ok(set_log_level) = library.get::<SetLogLevel>(b"vosk_set_log_level\0") {
            set_log_level(-1);
        }

        let model_c = CString::new(model_path.to_string_lossy().as_bytes())
            .map_err(|_| "Ruta del modelo inválida".to_string())?;
        let model = model_new(model_c.as_ptr());
        if model.is_null() {
            return Err("Vosk no pudo cargar el modelo de español.".to_string());
        }
        let recognizer = recognizer_new(model, 16_000.0);
        if recognizer.is_null() {
            model_free(model);
            return Err("Vosk no pudo crear el reconocedor.".to_string());
        }

        let _ = accept_waveform(
            recognizer,
            pcm.as_ptr() as *const c_char,
            (pcm.len() * 2) as c_int,
        );
        let result_ptr = final_result(recognizer);
        let result = if result_ptr.is_null() {
            String::new()
        } else {
            CStr::from_ptr(result_ptr).to_string_lossy().to_string()
        };
        recognizer_free(recognizer);
        model_free(model);

        let parsed: Value = serde_json::from_str(&result).unwrap_or(Value::Null);
        let text = parsed["text"].as_str().unwrap_or("").trim().to_string();
        if text.is_empty() {
            Err("No se ha entendido ninguna palabra.".to_string())
        } else {
            Ok(text)
        }
    }
}

#[tauri::command]
pub async fn assistant_process(
    state: tauri::State<'_, AppState>,
    transcript: String,
    context: Option<String>,
) -> Result<AssistantReply, String> {
    if !state.settings_snapshot().assistant.enabled {
        return Err("El asistente está desactivado en Ajustes.".to_string());
    }
    let text = normalize(&transcript);
    if text.is_empty() {
        return Ok(fallback_reply(&transcript, "No te he entendido."));
    }

    if let Some(reply) = local_reply(&transcript, &text) {
        return Ok(reply);
    }

    if state.settings_snapshot().assistant.cloud_enabled {
        if let Ok(reply) = cloud_reply(state.inner(), &transcript, context.as_deref()).await {
            if let Some(reply) = reply {
                return Ok(reply);
            }
        }
    }

    Ok(fallback_reply(
        &transcript,
        "No he entendido la orden. Prueba con «navega a casa», «gasolinera más cercana» o «pon música».",
    ))
}

fn fallback_reply(transcript: &str, speech: &str) -> AssistantReply {
    AssistantReply {
        transcript: transcript.to_string(),
        intent: "unknown".to_string(),
        action: "answer".to_string(),
        query: None,
        category: None,
        auto_route: false,
        speech: speech.to_string(),
        source: "local".to_string(),
        places: Vec::new(),
    }
}

fn normalize(value: &str) -> String {
    value
        .to_lowercase()
        .replace(['á', 'à', 'ä', 'â'], "a")
        .replace(['é', 'è', 'ë', 'ê'], "e")
        .replace(['í', 'ì', 'ï', 'î'], "i")
        .replace(['ó', 'ò', 'ö', 'ô'], "o")
        .replace(['ú', 'ù', 'ü', 'û'], "u")
        .replace('ñ', "n")
        .replace(['¿', '?', '¡', '!', '…', '.', ',', ';', ':'], " ")
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

fn local_reply(transcript: &str, text: &str) -> Option<AssistantReply> {
    let category = category_of(text);
    let wants_route = contains_any(text, &["navega", "llevame", "lleva me", "ir a", "ruta a", "como llego", "como llegar"]);
    let wants_show = contains_any(text, &["muestra", "muestrame", "ensename", "busca", "donde hay", "ver "]);

    if category.is_some() && (wants_route || wants_show || contains_any(text, &["cerca", "cercana", "cercano"])) {
        let category = category.unwrap();
        let auto_route = wants_route;
        return Some(reply(
            transcript,
            if auto_route { "navigate_nearby" } else { "show_places" },
            if auto_route { "show_places" } else { "show_places" },
            None,
            Some(category.to_string()),
            auto_route,
            if auto_route {
                format!("Te llevo a {} más cercano.", category_label(category))
            } else {
                "Estas son las opciones más cercanas.".to_string()
            },
            "local",
        ));
    }

    if contains_any(text, &["cancela la ruta", "cancelar ruta", "para la navegacion", "deten la ruta", "quita la ruta"]) {
        return Some(simple_reply(transcript, "stop_nav", "Navegación cancelada.", "local"));
    }
    if contains_any(text, &["cuanto falta", "cuanto queda", "a que hora llego", "tiempo restante"]) {
        return Some(simple_reply(transcript, "route_info", "", "local"));
    }
    if contains_any(text, &["a casa", "navega a casa", "ir a casa", "vuelve a casa"]) {
        return Some(simple_reply(transcript, "home", "Te llevo a casa.", "local"));
    }
    if contains_any(text, &["al trabajo", "navega al trabajo", "ir al trabajo", "vuelve al trabajo"]) {
        return Some(simple_reply(transcript, "work", "Te llevo al trabajo.", "local"));
    }
    if contains_any(text, &["pon musica", "reproduce musica", "play musica", "pon la musica", "reanuda la musica"]) {
        return Some(simple_reply(transcript, "media_play", "Reproduciendo música.", "local"));
    }
    if contains_any(text, &["pausa la musica", "pausa musica", "para la musica", "deten la musica"]) {
        return Some(simple_reply(transcript, "media_pause", "Música en pausa.", "local"));
    }
    if contains_any(text, &["siguiente cancion", "siguiente", "otra cancion", "salta la cancion"]) {
        return Some(simple_reply(transcript, "media_next", "Siguiente canción.", "local"));
    }
    if contains_any(text, &["cancion anterior", "anterior", "vuelve a la cancion"]) {
        return Some(simple_reply(transcript, "media_previous", "Canción anterior.", "local"));
    }
    if contains_any(text, &["sube el volumen", "sube volumen", "mas volumen", "volumen arriba"]) {
        return Some(simple_reply(transcript, "volume_up", "Subiendo el volumen.", "local"));
    }
    if contains_any(text, &["baja el volumen", "baja volumen", "menos volumen", "volumen abajo"]) {
        return Some(simple_reply(transcript, "volume_down", "Bajando el volumen.", "local"));
    }
    if contains_any(text, &["silencia", "silencio", "mute"]) {
        return Some(simple_reply(transcript, "mute", "Silenciado.", "local"));
    }
    if contains_any(text, &["que tiempo", "el tiempo", "clima", "va a llover"]) {
        return Some(simple_reply(transcript, "weather", "Abriendo el clima.", "local"));
    }
    if contains_any(text, &["modo noche", "tema oscuro"]) {
        return Some(simple_reply(transcript, "theme_dark", "Modo noche activado.", "local"));
    }
    if contains_any(text, &["modo dia", "tema claro"]) {
        return Some(simple_reply(transcript, "theme_light", "Modo día activado.", "local"));
    }
    if contains_any(text, &["abre ajustes", "abrir ajustes", "configuracion", "preferencias"]) {
        return Some(simple_reply(transcript, "view_settings", "Abriendo ajustes.", "local"));
    }
    if contains_any(text, &["abre el mapa", "abrir mapa", "ve al mapa"]) {
        return Some(simple_reply(transcript, "view_map", "Abriendo el mapa.", "local"));
    }
    if contains_any(text, &["abre el inicio", "ve al inicio", "pantalla principal"]) {
        return Some(simple_reply(transcript, "view_home", "Volviendo al inicio.", "local"));
    }
    if contains_any(text, &["que puedes hacer", "quien eres", "ayuda", "comandos"]) {
        return Some(simple_reply(
            transcript,
            "answer",
            "Puedo navegar a un lugar, buscar gasolineras o atracciones cercanas, controlar la música, el volumen, el clima y el tema. También puedes preguntarme y, si activas la nube, responderé con un modelo de lenguaje.",
            "local",
        ));
    }
    if contains_any(text, &["hola", "buenos dias", "buenas tardes", "buenas noches"]) {
        return Some(simple_reply(transcript, "answer", "Hola. ¿A dónde quieres ir?", "local"));
    }
    if contains_any(text, &["gracias"]) {
        return Some(simple_reply(transcript, "answer", "De nada.", "local"));
    }

    if let Some(query) = after_prefix(
        text,
        &[
            "navega a ",
            "navega hasta ",
            "llevame a ",
            "llévame a ",
            "ir a ",
            "ruta a ",
            "ruta hacia ",
            "como llego a ",
            "como llegar a ",
            "como llego ",
        ],
    ) {
        return Some(reply(
            transcript,
            "navigate",
            "navigate",
            Some(query.clone()),
            None,
            true,
            format!("Calculando la ruta a {query}."),
            "local",
        ));
    }
    if let Some(query) = after_prefix(
        text,
        &["muestrame ", "ensename ", "busca ", "buscar ", "donde hay ", "quiero ver "],
    ) {
        return Some(reply(
            transcript,
            "search",
            "search",
            Some(query.clone()),
            None,
            false,
            format!("Buscando {query}."),
            "local",
        ));
    }
    None
}

fn reply(
    transcript: &str,
    intent: &str,
    action: &str,
    query: Option<String>,
    category: Option<String>,
    auto_route: bool,
    speech: String,
    source: &str,
) -> AssistantReply {
    AssistantReply {
        transcript: transcript.to_string(),
        intent: intent.to_string(),
        action: action.to_string(),
        query,
        category,
        auto_route,
        speech,
        source: source.to_string(),
        places: Vec::new(),
    }
}

fn simple_reply(transcript: &str, action: &str, speech: &str, source: &str) -> AssistantReply {
    reply(transcript, action, action, None, None, false, speech.to_string(), source)
}

fn contains_any(text: &str, needles: &[&str]) -> bool {
    needles.iter().any(|needle| text.contains(needle))
}

fn after_prefix(text: &str, prefixes: &[&str]) -> Option<String> {
    for prefix in prefixes {
        if let Some(rest) = text.strip_prefix(prefix) {
            let value = rest.trim().to_string();
            if !value.is_empty() {
                return Some(value);
            }
        }
    }
    None
}

fn category_of(text: &str) -> Option<&'static str> {
    if contains_any(text, &["gasolinera", "gasolineras", "gasolina", "fuel", "surtidor"]) {
        Some("fuel")
    } else if contains_any(text, &["atraccion", "atracciones", "museo", "museos", "turismo", "monumento", "que ver"]) {
        Some("attraction")
    } else if contains_any(text, &["restaurante", "restaurantes", "comer", "comida"]) {
        Some("restaurant")
    } else if contains_any(text, &["cafeteria", "cafeterias", "cafe", "cafes"]) {
        Some("cafe")
    } else if contains_any(text, &["aparcamiento", "aparcamientos", "parking", "estacionamiento"]) {
        Some("parking")
    } else if contains_any(text, &["farmacia", "farmacias"]) {
        Some("pharmacy")
    } else if contains_any(text, &["hospital", "hospitales", "urgencias"]) {
        Some("hospital")
    } else if contains_any(text, &["supermercado", "supermercados"]) {
        Some("supermarket")
    } else if contains_any(text, &["hotel", "hoteles"]) {
        Some("hotel")
    } else if contains_any(text, &["cargador", "cargadores", "recarga", "punto de carga"]) {
        Some("charging")
    } else if contains_any(text, &["cajero", "cajeros", "banco", "bancos"]) {
        Some("atm")
    } else if contains_any(text, &["policia", "policias"]) {
        Some("police")
    } else if contains_any(text, &["playa", "playas"]) {
        Some("beach")
    } else {
        None
    }
}

fn category_label(category: &str) -> &'static str {
    match category {
        "fuel" => "gasolinera",
        "attraction" => "atracción",
        "restaurant" => "restaurante",
        "cafe" => "cafetería",
        "parking" => "aparcamiento",
        "pharmacy" => "farmacia",
        "hospital" => "hospital",
        "supermarket" => "supermercado",
        "hotel" => "hotel",
        "charging" => "punto de recarga",
        "atm" => "cajero",
        "police" => "policía",
        "beach" => "playa",
        _ => "lugar",
    }
}

#[derive(Debug, Deserialize)]
struct CloudAction {
    action: String,
    #[serde(default)]
    query: Option<String>,
    #[serde(default)]
    category: Option<String>,
    #[serde(default)]
    auto_route: bool,
    #[serde(default)]
    speech: String,
}

async fn cloud_reply(
    state: &AppState,
    transcript: &str,
    context: Option<&str>,
) -> Result<Option<AssistantReply>, String> {
    let settings = state.settings_snapshot();
    let assistant = &settings.assistant;
    if !assistant.cloud_enabled || assistant.cloud_api_key.trim().is_empty() {
        return Ok(None);
    }
    let base = assistant.cloud_base_url.trim_end_matches('/');
    let url = if base.ends_with("/chat/completions") {
        base.to_string()
    } else {
        format!("{base}/chat/completions")
    };
    let system = "Eres el asistente de CarOS, una app de coche. Interpreta la orden del conductor y responde SOLO con un objeto JSON válido, sin markdown. Campos: action (navigate, show_places, search, media_play, media_pause, media_next, media_previous, volume_up, volume_down, mute, weather, route_info, home, work, stop_nav, view_map, view_home, view_settings, theme_dark, theme_light, answer), query (texto), category (fuel, attraction, restaurant, cafe, parking, pharmacy, hospital, supermarket, hotel, charging, atm, police, beach), auto_route (booleano), speech (respuesta breve en español para decir en voz alta). Para preguntas generales usa action=answer y responde en speech. No inventes lugares.";
    let user = if let Some(context) = context {
        format!("Contexto: {context}\nOrden: {transcript}")
    } else {
        format!("Orden: {transcript}")
    };
    let body = json!({
        "model": assistant.cloud_model,
        "temperature": 0.1,
        "messages": [
            {"role": "system", "content": system},
            {"role": "user", "content": user}
        ]
    });
    let response = state
        .http
        .post(&url)
        .bearer_auth(&assistant.cloud_api_key)
        .json(&body)
        .timeout(Duration::from_secs(25))
        .send()
        .await
        .map_err(|error| format!("LLM: {error}"))?;
    if !response.status().is_success() {
        return Err(format!("LLM respondió {}", response.status()));
    }
    let value: Value = response
        .json()
        .await
        .map_err(|error| format!("LLM respuesta inválida: {error}"))?;
    let content = value["choices"][0]["message"]["content"]
        .as_str()
        .unwrap_or("")
        .trim()
        .to_string();
    if content.is_empty() {
        return Ok(None);
    }
    let cleaned = content
        .trim_start_matches("```json")
        .trim_start_matches("```")
        .trim_end_matches("```")
        .trim();
    let action: CloudAction = serde_json::from_str(cleaned).unwrap_or_else(|_| CloudAction {
        action: "answer".to_string(),
        query: None,
        category: None,
        auto_route: false,
        speech: content.clone(),
    });
    let allowed = [
        "navigate",
        "show_places",
        "search",
        "media_play",
        "media_pause",
        "media_next",
        "media_previous",
        "volume_up",
        "volume_down",
        "mute",
        "weather",
        "route_info",
        "home",
        "work",
        "stop_nav",
        "view_map",
        "view_home",
        "view_settings",
        "theme_dark",
        "theme_light",
        "answer",
    ];
    if !allowed.contains(&action.action.as_str()) {
        return Ok(Some(reply(
            transcript,
            "answer",
            "answer",
            None,
            None,
            false,
            if action.speech.is_empty() {
                content
            } else {
                action.speech
            },
            "cloud",
        )));
    }
    Ok(Some(reply(
        transcript,
        "cloud",
        &action.action,
        action.query,
        action.category,
        action.auto_route,
        if action.speech.is_empty() {
            "Hecho.".to_string()
        } else {
            action.speech
        },
        "cloud",
    )))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_navigate_command() {
        let reply = local_reply("Navega a Siam Paragon", "navega a siam paragon").unwrap();
        assert_eq!(reply.action, "navigate");
        assert_eq!(reply.query.as_deref(), Some("siam paragon"));
    }

    #[test]
    fn parses_nearest_fuel() {
        let text = normalize("Muéstrame la gasolinera más cercana");
        let reply = local_reply("Muéstrame la gasolinera más cercana", &text).unwrap();
        assert_eq!(reply.category.as_deref(), Some("fuel"));
        assert_eq!(reply.auto_route, false);
    }

    #[test]
    fn parses_route_to_nearest_fuel() {
        let text = normalize("Navega a la gasolinera más cercana");
        let reply = local_reply("Navega a la gasolinera más cercana", &text).unwrap();
        assert_eq!(reply.category.as_deref(), Some("fuel"));
        assert!(reply.auto_route);
    }

    #[test]
    fn parses_media_and_volume() {
        let text = normalize("Pon música");
        assert_eq!(local_reply("Pon música", &text).unwrap().action, "media_play");
        let text = normalize("Sube el volumen");
        assert_eq!(local_reply("Sube el volumen", &text).unwrap().action, "volume_up");
    }

    #[test]
    fn normalizes_accents() {
        assert_eq!(normalize("¿Dónde hay una farmacia?"), "donde hay una farmacia");
    }
}
