use crate::tour_detection::TourInfo;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
struct PersistedState {
    last_tour: Option<TourInfo>,
}

pub fn save_last_tour(tour: &TourInfo) -> Result<(), String> {
    let state = PersistedState {
        last_tour: Some(tour.clone()),
    };
    let path = state_path()?;

    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|err| format!("Could not save app state: {err}"))?;
    }

    let json = serde_json::to_string_pretty(&state)
        .map_err(|err| format!("Could not save app state: {err}"))?;
    fs::write(path, json).map_err(|err| format!("Could not save app state: {err}"))
}

pub fn load_last_tour() -> Result<Option<TourInfo>, String> {
    let path = state_path()?;
    if !path.exists() {
        return Ok(None);
    }

    let content =
        fs::read_to_string(path).map_err(|err| format!("Could not load app state: {err}"))?;
    let state: PersistedState =
        serde_json::from_str(&content).map_err(|err| format!("Could not load app state: {err}"))?;

    Ok(state.last_tour)
}

pub fn clear_last_tour() -> Result<(), String> {
    let path = state_path()?;
    if path.exists() {
        fs::remove_file(path).map_err(|err| format!("Could not clear app state: {err}"))?;
    }
    Ok(())
}

pub fn app_data_dir() -> Result<PathBuf, String> {
    let base = dirs::data_dir().ok_or_else(|| "Could not locate app data directory.".to_string())?;
    Ok(base.join("TourDrop"))
}

fn state_path() -> Result<PathBuf, String> {
    Ok(app_data_dir()?.join("state.json"))
}
