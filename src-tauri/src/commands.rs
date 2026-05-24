use crate::app_state;
use crate::static_server::{OpenTourData, ServerState};
use crate::tour_detection::{self, SourceType, TourInfo};
use crate::zip_import;
use serde::Serialize;
use std::path::PathBuf;
use tauri::{AppHandle, State};

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CommandResult<T: Serialize> {
    success: bool,
    data: Option<T>,
    error: Option<String>,
}

impl<T: Serialize> CommandResult<T> {
    fn ok(data: T) -> Self {
        Self {
            success: true,
            data: Some(data),
            error: None,
        }
    }

    fn err(error: String) -> Self {
        Self {
            success: false,
            data: None,
            error: Some(error),
        }
    }
}

#[tauri::command]
pub fn import_folder(path: String) -> CommandResult<TourInfo> {
    match tour_detection::detect_tour_root(&PathBuf::from(path), SourceType::Folder)
        .and_then(|tour| {
            app_state::save_last_tour(&tour)?;
            Ok(tour)
        }) {
        Ok(tour) => CommandResult::ok(tour),
        Err(error) => CommandResult::err(error),
    }
}

#[tauri::command]
pub fn import_zip(path: String) -> CommandResult<TourInfo> {
    match zip_import::import_zip(&PathBuf::from(path)).and_then(|tour| {
        app_state::save_last_tour(&tour)?;
        Ok(tour)
    }) {
        Ok(tour) => CommandResult::ok(tour),
        Err(error) => CommandResult::err(error),
    }
}

#[tauri::command]
pub fn open_tour(
    app: AppHandle,
    state: State<'_, ServerState>,
    tour_root: String,
) -> CommandResult<OpenTourData> {
    match state.open_or_start(PathBuf::from(tour_root)).and_then(|data| {
        tauri_plugin_opener::OpenerExt::opener(&app)
            .open_url(data.url.clone(), None::<String>)
            .map_err(|err| format!("Could not open browser: {err}"))?;
        Ok(data)
    }) {
        Ok(data) => CommandResult::ok(data),
        Err(error) => CommandResult::err(error),
    }
}

#[tauri::command]
pub fn stop_server(state: State<'_, ServerState>) -> CommandResult<()> {
    state.stop();
    CommandResult::ok(())
}

#[tauri::command]
pub fn load_last_tour() -> CommandResult<Option<TourInfo>> {
    match app_state::load_last_tour() {
        Ok(tour) => CommandResult::ok(tour),
        Err(error) => CommandResult::err(error),
    }
}

#[tauri::command]
pub fn clear_last_tour(state: State<'_, ServerState>) -> CommandResult<()> {
    state.stop();
    match app_state::clear_last_tour() {
        Ok(()) => CommandResult::ok(()),
        Err(error) => CommandResult::err(error),
    }
}
