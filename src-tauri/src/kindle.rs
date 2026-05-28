use std::path::PathBuf;
use tauri::{AppHandle, Emitter};

#[tauri::command]
pub async fn write_to_kindle(source: String, kindle_path: String) -> Result<(), String> {
    let source = std::path::Path::new(&source);
    let filename = source
        .file_name()
        .ok_or("Invalid source path")?;
    let dest = std::path::Path::new(&kindle_path)
        .join("documents")
        .join("Downloads")
        .join(filename);

    tokio::fs::copy(source, &dest)
        .await
        .map_err(|e| format!("Failed to copy to Kindle: {}", e))?;

    Ok(())
}

#[tauri::command]
pub fn check_kindle() -> Option<String> {
    find_kindle().map(|p| p.to_string_lossy().to_string())
}

pub fn start_kindle_watcher(app: AppHandle) {
    std::thread::spawn(move || {
        let (tx, rx) = std::sync::mpsc::channel::<notify::Result<notify::Event>>();
        let mut watcher = match notify::recommended_watcher(tx) {
            Ok(w) => w,
            Err(_) => return,
        };

        for path in ["/media", "/run/media"] {
            let p = std::path::Path::new(path);
            if p.exists() {
                let _ = notify::Watcher::watch(&mut watcher, p, notify::RecursiveMode::Recursive);
            }
        }

        for _event in rx.into_iter().flatten() {
            let _ = app.emit("kindle-status", find_kindle().map(|p| p.to_string_lossy().to_string()));
        }
    });
}

fn find_kindle() -> Option<PathBuf> {
    for base in ["/media", "/run/media"] {
        if let Ok(users) = std::fs::read_dir(base) {
            for user in users.flatten() {
                let kindle = user.path().join("Kindle");
                if kindle.is_dir() {
                    return Some(kindle);
                }
            }
        }
    }
    None
}
