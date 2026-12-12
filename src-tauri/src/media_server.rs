use axum::{
    body::Body,
    extract::Query,
    http::{Request, StatusCode},
    response::{IntoResponse, Response},
    routing::get,
    Router,
};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use tower::ServiceExt;
use tower_http::{cors::CorsLayer, services::ServeFile};

pub type SharedMediaBase = Arc<Mutex<Option<String>>>;

pub fn spawn(shared: SharedMediaBase) {
    tauri::async_runtime::spawn(async move {
        match start_server().await {
            Ok(url) => {
                if let Ok(mut guard) = shared.lock() {
                    *guard = Some(url.clone());
                }
                crate::log::info(&format!("Servidor de música listo en {url}"));
            }
            Err(error) => {
                crate::log::error(&format!("Servidor de música: {error}"));
            }
        }
    });
}

async fn start_server() -> Result<String, String> {
    let listener = tokio::net::TcpListener::bind(("127.0.0.1", 0))
        .await
        .map_err(|e| format!("No se pudo abrir el servidor de audio: {e}"))?;
    let port = listener
        .local_addr()
        .map_err(|e| format!("No se pudo leer el puerto de audio: {e}"))?
        .port();

    let app = Router::new()
        .route("/media", get(serve_media))
        .route("/health", get(|| async { "ok" }))
        .layer(CorsLayer::permissive());

    tauri::async_runtime::spawn(async move {
        if let Err(error) = axum::serve(listener, app).await {
            crate::log::error(&format!("Servidor de audio detenido: {error}"));
        }
    });

    Ok(format!("http://127.0.0.1:{port}"))
}

async fn serve_media(
    Query(params): Query<HashMap<String, String>>,
    request: Request<Body>,
) -> Response {
    let Some(raw) = params.get("path") else {
        return StatusCode::BAD_REQUEST.into_response();
    };
    let path = PathBuf::from(raw);
    let Ok(canonical) = path.canonicalize() else {
        return StatusCode::NOT_FOUND.into_response();
    };
    if !canonical.is_file() || !allowed_extension(&canonical) {
        return StatusCode::FORBIDDEN.into_response();
    }

    let service = ServeFile::new(canonical);
    match service.oneshot(request).await {
        Ok(response) => response.map(Body::new).into_response(),
        Err(_) => StatusCode::INTERNAL_SERVER_ERROR.into_response(),
    }
}

fn allowed_extension(path: &Path) -> bool {
    path.extension()
        .and_then(|extension| extension.to_str())
        .map(|extension| {
            matches!(
                extension.to_ascii_lowercase().as_str(),
                "mp3"
                    | "m4a"
                    | "m4b"
                    | "mp4"
                    | "aac"
                    | "ogg"
                    | "oga"
                    | "opus"
                    | "flac"
                    | "wav"
                    | "jpg"
                    | "jpeg"
                    | "png"
                    | "webp"
                    | "gif"
            )
        })
        .unwrap_or(false)
}

#[tauri::command]
pub fn get_media_base_url(state: tauri::State<'_, crate::state::AppState>) -> Option<String> {
    state.media_base.lock().ok().and_then(|guard| guard.clone())
}
