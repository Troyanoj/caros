use lofty::file::{AudioFile, TaggedFileExt};
use lofty::tag::Accessor;
use serde::{Deserialize, Serialize};
use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};
use std::path::{Path, PathBuf};
use std::time::UNIX_EPOCH;
use walkdir::{DirEntry, WalkDir};

use crate::paths;
use crate::state::AppState;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Track {
    pub id: String,
    pub path: String,
    pub title: String,
    pub artist: String,
    pub album: String,
    pub genre: Option<String>,
    pub year: Option<u32>,
    pub track_number: Option<u32>,
    pub duration: f64,
    pub cover_path: Option<String>,
    pub file_name: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MusicLibrary {
    pub tracks: Vec<Track>,
    pub dirs: Vec<String>,
    pub errors: Vec<String>,
    pub scanned_at: u64,
}

fn is_hidden(entry: &DirEntry) -> bool {
    entry
        .file_name()
        .to_str()
        .map(|name| name.starts_with('.') || name == "node_modules" || name == "Trash")
        .unwrap_or(false)
}

fn is_audio(path: &Path) -> bool {
    path.extension()
        .and_then(|ext| ext.to_str())
        .map(|ext| {
            matches!(
                ext.to_ascii_lowercase().as_str(),
                "mp3" | "m4a" | "m4b" | "mp4" | "aac" | "ogg" | "oga" | "opus" | "flac" | "wav"
            )
        })
        .unwrap_or(false)
}

fn clean(value: &str) -> Option<String> {
    let value = value.trim();
    if value.is_empty() {
        None
    } else {
        Some(value.to_string())
    }
}

fn title_from_file(path: &Path) -> String {
    let stem = path
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("Pista sin título");
    let mut title = stem.replace('_', " ");
    let trimmed = title.trim_start_matches(|c: char| c.is_ascii_digit() || c == ' ' || c == '-' || c == '.');
    if !trimmed.trim().is_empty() {
        title = trimmed.trim().to_string();
    }
    title
}

fn hash_path(path: &Path) -> String {
    let mut hasher = DefaultHasher::new();
    path.hash(&mut hasher);
    if let Ok(meta) = std::fs::metadata(path) {
        meta.len().hash(&mut hasher);
        if let Ok(modified) = meta.modified() {
            if let Ok(duration) = modified.duration_since(UNIX_EPOCH) {
                duration.as_millis().hash(&mut hasher);
            }
        }
    }
    format!("{:016x}", hasher.finish())
}

fn folder_cover(path: &Path) -> Option<String> {
    let parent = path.parent()?;
    for name in ["cover.jpg", "cover.jpeg", "folder.jpg", "front.jpg", "album.jpg", "cover.png"] {
        let candidate = parent.join(name);
        if candidate.is_file() {
            return Some(candidate.to_string_lossy().to_string());
        }
    }
    None
}

fn save_cover(
    path: &Path,
    tag: &lofty::tag::Tag,
    cache_dir: &Path,
) -> Option<String> {
    let picture = tag.pictures().first()?;
    if picture.data().len() > 6_000_000 {
        return None;
    }
    let extension = picture
        .mime_type()
        .and_then(|mime| mime.ext())
        .unwrap_or("jpg");
    let hash = hash_path(path);
    let _ = paths::ensure_dir(cache_dir);
    let target = cache_dir.join(format!("{hash}.{extension}"));
    if !target.is_file() {
        if std::fs::write(&target, picture.data()).is_err() {
            return None;
        }
    }
    Some(target.to_string_lossy().to_string())
}

fn read_track(path: &Path, cache_dir: &Path) -> Track {
    let file_name = path
        .file_name()
        .and_then(|name| name.to_str())
        .unwrap_or("audio")
        .to_string();
    let mut track = Track {
        id: hash_path(path),
        path: path.to_string_lossy().to_string(),
        title: title_from_file(path),
        artist: "Artista desconocido".to_string(),
        album: "Álbum desconocido".to_string(),
        genre: None,
        year: None,
        track_number: None,
        duration: 0.0,
        cover_path: folder_cover(path),
        file_name,
    };

    if let Ok(tagged) = lofty::read_from_path(path) {
        let properties = tagged.properties();
        track.duration = properties.duration().as_secs_f64();
        let tag = tagged.primary_tag().or_else(|| tagged.first_tag());
        if let Some(tag) = tag {
            if let Some(title) = tag.title().as_deref().and_then(clean) {
                track.title = title;
            }
            if let Some(artist) = tag.artist().as_deref().and_then(clean) {
                track.artist = artist;
            }
            if let Some(album) = tag.album().as_deref().and_then(clean) {
                track.album = album;
            }
            track.genre = tag.genre().as_deref().and_then(clean);
            track.year = tag.year();
            track.track_number = tag.track();
            if let Some(cover) = save_cover(path, tag, cache_dir) {
                track.cover_path = Some(cover);
            }
        }
    }

    track
}

fn scan(dirs: Vec<String>, cache_dir: PathBuf) -> Result<MusicLibrary, String> {
    let mut tracks = Vec::new();
    let mut errors = Vec::new();
    let mut seen = std::collections::HashSet::new();

    for dir in &dirs {
        let path = Path::new(dir);
        if !path.is_dir() {
            errors.push(format!("La carpeta no existe: {dir}"));
            continue;
        }
        for entry in WalkDir::new(path)
            .max_depth(10)
            .follow_links(false)
            .into_iter()
            .filter_entry(|entry| !is_hidden(entry))
            .flatten()
        {
            if !entry.file_type().is_file() || !is_audio(entry.path()) {
                continue;
            }
            let track = read_track(entry.path(), &cache_dir);
            if seen.insert(track.path.clone()) {
                tracks.push(track);
            }
        }
    }

    tracks.sort_by(|a, b| {
        a.artist
            .to_lowercase()
            .cmp(&b.artist.to_lowercase())
            .then(a.album.to_lowercase().cmp(&b.album.to_lowercase()))
            .then(a.track_number.cmp(&b.track_number))
            .then(a.title.to_lowercase().cmp(&b.title.to_lowercase()))
    });

    Ok(MusicLibrary {
        tracks,
        dirs,
        errors,
        scanned_at: crate::state::now_ms(),
    })
}

#[tauri::command]
pub async fn scan_music(
    state: tauri::State<'_, AppState>,
    dirs: Option<Vec<String>>,
) -> Result<MusicLibrary, String> {
    let dirs = dirs.unwrap_or_else(|| state.settings_snapshot().music.dirs);
    if dirs.is_empty() {
        return Err("Añade al menos una carpeta de música en Ajustes.".to_string());
    }
    let cache_dir = paths::cache_dir().join("covers");
    tauri::async_runtime::spawn_blocking(move || scan(dirs, cache_dir))
        .await
        .map_err(|e| format!("No se pudo escanear la música: {e}"))?
}

#[tauri::command]
pub fn open_music_folder(path: String) -> Result<(), String> {
    let path = PathBuf::from(path);
    if !path.exists() {
        return Err("La carpeta no existe".to_string());
    }
    crate::system::open_path(&path)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detects_audio_extensions() {
        assert!(is_audio(Path::new("/tmp/song.mp3")));
        assert!(is_audio(Path::new("/tmp/song.FLAC")));
        assert!(!is_audio(Path::new("/tmp/cover.jpg")));
    }

    #[test]
    fn cleans_file_titles() {
        assert_eq!(title_from_file(Path::new("/tmp/01 - Mi canción.mp3")), "Mi canción");
    }
}
