use std::path::PathBuf;
use tauri::{AppHandle, Emitter};
use crate::convert::run_conversion;

#[tauri::command]
pub async fn write_to_kindle(source: String, kindle_path: String) -> Result<(), String> {
    let source = std::path::Path::new(&source);
    let stem = source
        .file_stem()
        .ok_or("Invalid source path")?
        .to_string_lossy();

    let tmp = std::env::temp_dir().join(format!("{}.azw3", stem));

    run_conversion(&source.to_string_lossy(), &tmp.to_string_lossy()).await?;

    let dest = std::path::Path::new(&kindle_path)
        .join("documents")
        .join("Downloads")
        .join(format!("{}.azw3", stem));

    tokio::fs::copy(&tmp, &dest)
        .await
        .map_err(|e| format!("Failed to copy to Kindle: {}", e))?;

    let _ = tokio::fs::remove_file(&tmp).await;

    Ok(())
}

#[tauri::command]
pub async fn eject_kindle(kindle_path: String) -> Result<(), String> {
    let output = tokio::process::Command::new("eject")
        .arg(&kindle_path)
        .output()
        .await
        .map_err(|e| format!("Failed to run eject: {}", e))?;

    if output.status.success() {
        Ok(())
    } else {
        Err(String::from_utf8_lossy(&output.stderr).to_string())
    }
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
