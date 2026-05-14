use serde::Serialize;
use specta::Type;
use std::path::Path;
use walkdir::WalkDir;

const AUDIO_EXTENSIONS: &[&str] = &[
    "mp3", "flac", "wav", "ogg", "m4a", "aac", "wma", "opus", "ape", "aiff",
];

#[derive(Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct AudioFile {
    pub path: String,
    pub name: String,
    pub extension: String,
    pub size: u64,
}

#[derive(Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct DirEntry {
    pub path: String,
    pub name: String,
    pub is_dir: bool,
    pub size: u64,
}

#[derive(Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct ScanResult {
    pub files: Vec<AudioFile>,
    pub total: usize,
    pub root: String,
}

fn is_audio_file(path: &Path) -> bool {
    path.extension()
        .and_then(|ext| ext.to_str())
        .map(|ext| AUDIO_EXTENSIONS.contains(&ext.to_lowercase().as_str()))
        .unwrap_or(false)
}

#[tauri::command]
#[specta::specta]
pub fn scan_music_dir(path: String) -> Result<ScanResult, String> {
    let root = Path::new(&path);
    if !root.is_dir() {
        return Err(format!("not a directory: {}", path));
    }

    let files: Vec<AudioFile> = WalkDir::new(root)
        .follow_links(true)
        .into_iter()
        .filter_map(|e| e.ok())
        .filter(|e| e.file_type().is_file() && is_audio_file(e.path()))
        .filter_map(|e| {
            let metadata = e.metadata().ok()?;
            Some(AudioFile {
                path: e.path().to_string_lossy().into_owned(),
                name: e.file_name().to_string_lossy().into_owned(),
                extension: e
                    .path()
                    .extension()
                    .unwrap_or_default()
                    .to_string_lossy()
                    .into_owned(),
                size: metadata.len(),
            })
        })
        .collect();

    let total = files.len();
    Ok(ScanResult {
        files,
        total,
        root: path,
    })
}

#[tauri::command]
#[specta::specta]
pub fn read_dir_entries(path: String) -> Result<Vec<DirEntry>, String> {
    let dir = Path::new(&path);
    if !dir.is_dir() {
        return Err(format!("not a directory: {}", path));
    }

    let mut entries: Vec<DirEntry> = std::fs::read_dir(dir)
        .map_err(|e| e.to_string())?
        .filter_map(|e| e.ok())
        .filter_map(|e| {
            let metadata = e.metadata().ok()?;
            Some(DirEntry {
                path: e.path().to_string_lossy().into_owned(),
                name: e.file_name().to_string_lossy().into_owned(),
                is_dir: metadata.is_dir(),
                size: metadata.len(),
            })
        })
        .collect();

    entries.sort_by(|a, b| b.is_dir.cmp(&a.is_dir).then(a.name.cmp(&b.name)));
    Ok(entries)
}
