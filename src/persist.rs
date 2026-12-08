use std::fs;
use std::io::Write;
use std::path::PathBuf;

use directories::ProjectDirs;

use crate::model::AppState;

const APP_QUALIFIER: &str = "app";
const APP_ORG: &str = "kanaban";
const APP_NAME: &str = "kanaban-notes";
const DATA_FILE: &str = "state.json";

pub fn data_path() -> Option<PathBuf> {
    ProjectDirs::from(APP_QUALIFIER, APP_ORG, APP_NAME).map(|dirs| {
        let dir = dirs.data_dir().to_path_buf();
        dir.join(DATA_FILE)
    })
}

pub fn load() -> AppState {
    let Some(path) = data_path() else {
        return AppState::default();
    };
    match fs::read_to_string(&path) {
        Ok(raw) => serde_json::from_str(&raw).unwrap_or_default(),
        Err(_) => AppState::default(),
    }
}

pub fn save(state: &AppState) -> Result<(), String> {
    let path = data_path().ok_or_else(|| "could not resolve data directory".to_string())?;
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    let json = serde_json::to_string_pretty(state).map_err(|e| e.to_string())?;
    let tmp = path.with_extension("json.tmp");
    {
        let mut file = fs::File::create(&tmp).map_err(|e| e.to_string())?;
        file.write_all(json.as_bytes()).map_err(|e| e.to_string())?;
        file.sync_all().map_err(|e| e.to_string())?;
    }
    fs::rename(&tmp, &path).map_err(|e| e.to_string())?;
    Ok(())
}
