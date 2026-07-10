mod application;
mod domain;
mod inbound;
mod infrastructure;
mod ports;

pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .invoke_handler(tauri::generate_handler![
            inbound::commands::build_macos_icon
        ])
        .run(tauri::generate_context!())
        .expect("failed to run OSX Icon Builder");
}
