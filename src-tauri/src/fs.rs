use serde::Serialize;
use std::path::{Path, PathBuf};

use crate::paths;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DirEntryInfo {
    pub name: String,
    pub path: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DirListing {
    pub path: String,
    pub parent: Option<String>,
    pub entries: Vec<DirEntryInfo>,
}

#[tauri::command]
pub fn list_dir(path: Option<String>) -> Result<DirListing, String> {
    let requested = path
        .filter(|p| !p.trim().is_empty())
        .map(PathBuf::from)
        .unwrap_or_else(paths::home_dir);

    let canonical = requested
        .canonicalize()
        .map_err(|e| format!("No se pudo abrir {}: {e}", requested.display()))?;
    if !canonical.is_dir() {
        return Err("La ruta no es una carpeta".to_string());
    }

    let mut entries: Vec<DirEntryInfo> = std::fs::read_dir(&canonical)
        .map_err(|e| format!("No se pudo leer {}: {e}", canonical.display()))?
        .flatten()
        .filter_map(|entry| {
            let path = entry.path();
            if !path.is_dir() {
                return None;
            }
            let name = entry.file_name().to_string_lossy().to_string();
            if name.starts_with('.') {
                return None;
            }
            Some(DirEntryInfo {
                name,
                path: path.to_string_lossy().to_string(),
            })
        })
        .collect();

    entries.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));
    entries.truncate(400);

    Ok(DirListing {
        path: canonical.to_string_lossy().to_string(),
        parent: canonical.parent().map(|p| p.to_string_lossy().to_string()),
        entries,
    })
}

#[tauri::command]
pub fn home_directory() -> String {
    paths::home_dir().to_string_lossy().to_string()
}

#[tauri::command]
pub fn path_is_dir(path: String) -> bool {
    Path::new(&path).is_dir()
}
