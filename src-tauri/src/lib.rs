mod convert;
mod kindle;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .setup(|app| {
            kindle::start_kindle_watcher(app.handle().clone());
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            convert::convert_ebook,
            kindle::check_kindle,
            kindle::write_to_kindle,
            kindle::eject_kindle,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
