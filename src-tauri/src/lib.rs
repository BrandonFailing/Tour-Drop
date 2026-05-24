mod app_state;
mod commands;
mod static_server;
mod tour_detection;
mod zip_import;

use tauri::Manager;

pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_fs::init())
        .plugin(tauri_plugin_opener::init())
        .manage(static_server::ServerState::default())
        .invoke_handler(tauri::generate_handler![
            commands::import_folder,
            commands::import_zip,
            commands::open_tour,
            commands::stop_server,
            commands::load_last_tour,
            commands::clear_last_tour
        ])
        .on_window_event(|window, event| {
            if matches!(event, tauri::WindowEvent::CloseRequested { .. }) {
                let state = window.state::<static_server::ServerState>();
                state.stop();
            }
        })
        .run(tauri::generate_context!())
        .expect("error while running TourDrop");
}
