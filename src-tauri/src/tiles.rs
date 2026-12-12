use axum::{
    extract::{Path, State as AxumState},
    http::{header, StatusCode},
    response::{IntoResponse, Response},
    routing::get,
    Json, Router,
};
use lru::LruCache;
use rusqlite::{Connection, OpenFlags};
use serde::Serialize;
use std::collections::HashMap;
use std::num::NonZeroUsize;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use tower_http::cors::CorsLayer;

use crate::paths;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TileStatus {
    pub running: bool,
    pub url: Option<String>,
    pub mbtiles_found: bool,
    pub file: Option<String>,
    pub tile_count: u64,
    pub format: String,
    pub name: String,
    pub minzoom: Option<u32>,
    pub maxzoom: Option<u32>,
    pub error: Option<String>,
}

impl Default for TileStatus {
    fn default() -> Self {
        Self {
            running: false,
            url: None,
            mbtiles_found: false,
            file: None,
            tile_count: 0,
            format: String::new(),
            name: String::new(),
            minzoom: None,
            maxzoom: None,
            error: None,
        }
    }
}

#[derive(Clone)]
struct TileContext {
    connection: Arc<Mutex<Connection>>,
    cache: Arc<Mutex<LruCache<String, Vec<u8>>>>,
    deduplicated: bool,
    metadata: Arc<HashMap<String, String>>,
}

pub fn find_mbtiles() -> Option<PathBuf> {
    if let Some(custom) = std::env::var_os("CAROS_MBTILES") {
        let path = PathBuf::from(custom);
        if path.is_file() {
            return Some(path);
        }
    }
    let maps = paths::maps_dir();
    let _ = paths::ensure_dir(&maps);
    let mut files: Vec<PathBuf> = std::fs::read_dir(&maps)
        .map(|entries| {
            entries
                .flatten()
                .map(|entry| entry.path())
                .filter(|path| {
                    path.is_file()
                        && path
                            .extension()
                            .and_then(|ext| ext.to_str())
                            .map(|ext| ext.eq_ignore_ascii_case("mbtiles"))
                            .unwrap_or(false)
                })
                .collect()
        })
        .unwrap_or_default();
    files.sort();

    if files.is_empty() {
        let legacy = paths::data_dir().join("tiles");
        if let Ok(entries) = std::fs::read_dir(legacy) {
            let mut legacy_files: Vec<PathBuf> = entries
                .flatten()
                .map(|entry| entry.path())
                .filter(|path| {
                    path.extension()
                        .and_then(|ext| ext.to_str())
                        .map(|ext| ext.eq_ignore_ascii_case("mbtiles"))
                        .unwrap_or(false)
                })
                .collect();
            legacy_files.sort();
            return legacy_files.into_iter().next();
        }
    }
    files.into_iter().next()
}

pub fn spawn(status: Arc<Mutex<TileStatus>>) {
    let Some(file) = find_mbtiles() else {
        if let Ok(mut status) = status.lock() {
            status.mbtiles_found = false;
            status.error = None;
        }
        crate::log::info("Mapas offline: no hay archivos .mbtiles en la carpeta de mapas");
        return;
    };

    if let Ok(mut status) = status.lock() {
        status.mbtiles_found = true;
        status.file = Some(file.to_string_lossy().to_string());
    }

    tauri::async_runtime::spawn(async move {
        if let Err(error) = start_server(file, status.clone()).await {
            crate::log::error(&format!("Servidor de mapas offline: {error}"));
            if let Ok(mut status) = status.lock() {
                status.running = false;
                status.error = Some(error);
            }
        }
    });
}

async fn start_server(file: PathBuf, status: Arc<Mutex<TileStatus>>) -> Result<(), String> {
    let connection = Connection::open_with_flags(
        &file,
        OpenFlags::SQLITE_OPEN_READ_ONLY | OpenFlags::SQLITE_OPEN_NO_MUTEX,
    )
    .map_err(|e| format!("No se pudo abrir {}: {e}", file.display()))?;

    let tables: Vec<String> = {
        let mut stmt = connection
            .prepare("SELECT name FROM sqlite_master WHERE type='table'")
            .map_err(|e| format!("MBTiles inválido: {e}"))?;
        let rows = stmt
            .query_map([], |row| row.get::<_, String>(0))
            .map_err(|e| format!("MBTiles inválido: {e}"))?;
        rows.filter_map(|row| row.ok()).collect()
    };

    let deduplicated = !tables.iter().any(|table| table == "tiles");
    if deduplicated && !(tables.iter().any(|t| t == "map") && tables.iter().any(|t| t == "images")) {
        return Err("El MBTiles no tiene una tabla de teselas compatible".to_string());
    }

    let metadata: HashMap<String, String> = if tables.iter().any(|table| table == "metadata") {
        let mut stmt = connection
            .prepare("SELECT name, value FROM metadata")
            .map_err(|e| format!("Metadatos inválidos: {e}"))?;
        let rows = stmt
            .query_map([], |row| {
                Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?))
            })
            .map_err(|e| format!("Metadatos inválidos: {e}"))?;
        rows.filter_map(|row| row.ok()).collect()
    } else {
        HashMap::new()
    };

    let tile_count: u64 = if deduplicated {
        connection
            .query_row("SELECT COUNT(*) FROM images", [], |row| row.get::<_, i64>(0))
            .unwrap_or(0) as u64
    } else {
        connection
            .query_row("SELECT COUNT(*) FROM tiles", [], |row| row.get::<_, i64>(0))
            .unwrap_or(0) as u64
    };

    let format = metadata
        .get("format")
        .cloned()
        .unwrap_or_else(|| "png".to_string());
    let name = metadata
        .get("name")
        .cloned()
        .unwrap_or_else(|| "Mapa offline".to_string());
    let minzoom = metadata.get("minzoom").and_then(|v| v.parse().ok());
    let maxzoom = metadata.get("maxzoom").and_then(|v| v.parse().ok());

    let listener = tokio::net::TcpListener::bind(("127.0.0.1", 0))
        .await
        .map_err(|e| format!("No se pudo abrir el servidor de mapas: {e}"))?;
    let port = listener
        .local_addr()
        .map_err(|e| format!("No se pudo leer el puerto del servidor: {e}"))?
        .port();
    let url = format!("http://127.0.0.1:{port}");

    let context = TileContext {
        connection: Arc::new(Mutex::new(connection)),
        cache: Arc::new(Mutex::new(LruCache::new(
            NonZeroUsize::new(256).expect("tamaño de caché"),
        ))),
        deduplicated,
        metadata: Arc::new(metadata),
    };

    {
        let mut status = status
            .lock()
            .map_err(|_| "Estado del servidor bloqueado".to_string())?;
        status.running = true;
        status.url = Some(url.clone());
        status.mbtiles_found = true;
        status.file = Some(file.to_string_lossy().to_string());
        status.tile_count = tile_count;
        status.format = format.clone();
        status.name = name.clone();
        status.minzoom = minzoom;
        status.maxzoom = maxzoom;
        status.error = None;
    }

    crate::log::info(&format!(
        "Mapas offline listos: {name} ({format}, {tile_count} teselas) en {url}"
    ));

    let app = Router::new()
        .route("/tiles/:z/:x/:y", get(get_tile))
        .route("/glyphs/:fontstack/:range", get(get_glyph))
        .route("/health", get(health))
        .route("/metadata", get(get_metadata))
        .layer(CorsLayer::permissive())
        .with_state(context);

    axum::serve(listener, app)
        .await
        .map_err(|e| format!("Servidor de mapas detenido: {e}"))
}

async fn get_tile(
    Path((z, x, y)): Path<(u32, u32, String)>,
    AxumState(context): AxumState<TileContext>,
) -> Response {
    let y = y.split('.').next().unwrap_or(&y);
    let Ok(y) = y.parse::<u32>() else {
        return StatusCode::BAD_REQUEST.into_response();
    };
    if z > 24 {
        return StatusCode::BAD_REQUEST.into_response();
    }
    let limit = 1u32 << z;
    if x >= limit || y >= limit {
        return StatusCode::BAD_REQUEST.into_response();
    }
    let row = (limit - 1).saturating_sub(y);
    let key = format!("{z}/{x}/{row}");

    if let Ok(mut cache) = context.cache.lock() {
        if let Some(data) = cache.get(&key) {
            return tile_response(data.clone(), &context);
        }
    }

    let query_context = context.clone();
    let result = tokio::task::spawn_blocking(move || {
        query_tile(&query_context, z, x, row)
    })
    .await;

    let data = match result {
        Ok(Ok(Some(data))) => data,
        Ok(Ok(None)) => return StatusCode::NO_CONTENT.into_response(),
        Ok(Err(error)) => {
            crate::log::error(&format!("Error leyendo tesela {key}: {error}"));
            return StatusCode::INTERNAL_SERVER_ERROR.into_response();
        }
        Err(error) => {
            crate::log::error(&format!("Error de tarea leyendo tesela {key}: {error}"));
            return StatusCode::INTERNAL_SERVER_ERROR.into_response();
        }
    };

    if let Ok(mut cache) = context.cache.lock() {
        cache.put(key, data.clone());
    }
    tile_response(data, &context)
}

fn query_tile(
    context: &TileContext,
    z: u32,
    x: u32,
    row: u32,
) -> Result<Option<Vec<u8>>, String> {
    let connection = context
        .connection
        .lock()
        .map_err(|_| "Base de datos bloqueada".to_string())?;
    let mut statement = if context.deduplicated {
        connection
            .prepare(
                "SELECT images.tile_data FROM map \
                 JOIN images ON images.tile_id = map.tile_id \
                 WHERE map.zoom_level = ?1 AND map.tile_column = ?2 AND map.tile_row = ?3",
            )
            .map_err(|e| e.to_string())?
    } else {
        connection
            .prepare(
                "SELECT tile_data FROM tiles \
                 WHERE zoom_level = ?1 AND tile_column = ?2 AND tile_row = ?3",
            )
            .map_err(|e| e.to_string())?
    };
    match statement.query_row([z as i64, x as i64, row as i64], |row| {
        row.get::<_, Vec<u8>>(0)
    }) {
        Ok(data) => Ok(Some(data)),
        Err(rusqlite::Error::QueryReturnedNoRows) => Ok(None),
        Err(error) => Err(error.to_string()),
    }
}

fn tile_response(data: Vec<u8>, context: &TileContext) -> Response {
    let content_type = detect_content_type(&data, &context.metadata);
    let gzipped = data.starts_with(&[0x1f, 0x8b]);
    let mut response = Response::builder()
        .status(StatusCode::OK)
        .header(header::CONTENT_TYPE, content_type)
        .header(header::CACHE_CONTROL, "public, max-age=604800");
    if gzipped {
        response = response.header(header::CONTENT_ENCODING, "gzip");
    }
    response
        .body(axum::body::Body::from(data))
        .unwrap_or_else(|_| StatusCode::INTERNAL_SERVER_ERROR.into_response())
}

#[allow(dead_code)]
const GLYPH_RANGES: &[(&str, &[u8])] = &[
    ("0-255", include_bytes!("../assets/glyphs/0-255.pbf")),
    ("256-511", include_bytes!("../assets/glyphs/256-511.pbf")),
    ("3584-3839", include_bytes!("../assets/glyphs/3584-3839.pbf")),
    ("3840-4095", include_bytes!("../assets/glyphs/3840-4095.pbf")),
];

async fn get_glyph(Path((_fontstack, range)): Path<(String, String)>) -> Response {
    let range = range.trim_end_matches(".pbf");
    let data = GLYPH_RANGES
        .iter()
        .find(|(name, _)| *name == range)
        .map(|(_, data)| *data);
    match data {
        Some(data) => (
            StatusCode::OK,
            [
                (header::CONTENT_TYPE, "application/x-protobuf"),
                (header::CACHE_CONTROL, "public, max-age=604800"),
            ],
            data,
        )
            .into_response(),
        None => StatusCode::NOT_FOUND.into_response(),
    }
}

fn detect_content_type(data: &[u8], metadata: &HashMap<String, String>) -> &'static str {
    if data.starts_with(&[0x89, b'P', b'N', b'G']) {
        "image/png"
    } else if data.starts_with(&[0xFF, 0xD8]) {
        "image/jpeg"
    } else if data.len() > 12 && &data[0..4] == b"RIFF" && &data[8..12] == b"WEBP" {
        "image/webp"
    } else {
        match metadata.get("format").map(|s| s.as_str()) {
            Some("jpg") | Some("jpeg") => "image/jpeg",
            Some("webp") => "image/webp",
            Some("pbf") | Some("mvt") => "application/vnd.mapbox-vector-tile",
            _ => "image/png",
        }
    }
}

async fn health(AxumState(context): AxumState<TileContext>) -> Json<serde_json::Value> {
    Json(serde_json::json!({
        "status": "ok",
        "name": context.metadata.get("name"),
        "format": context.metadata.get("format"),
    }))
}

async fn get_metadata(AxumState(context): AxumState<TileContext>) -> Json<serde_json::Value> {
    Json(serde_json::json!(&*context.metadata))
}

#[tauri::command]
pub fn get_tile_status(state: tauri::State<'_, crate::state::AppState>) -> TileStatus {
    state
        .tile_status
        .lock()
        .map(|status| status.clone())
        .unwrap_or_default()
}

#[tauri::command]
pub fn open_maps_folder() -> Result<(), String> {
    let dir = paths::maps_dir();
    paths::ensure_dir(&dir)?;
    crate::system::open_path(&dir)
}
