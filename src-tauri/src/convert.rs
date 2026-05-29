pub async fn run_conversion(input: &str, output: &str) -> Result<String, String> {
    let result = tokio::process::Command::new("ebook-convert")
        .arg(input)
        .arg(output)
        .arg("--output-profile")
        .arg("kindle_pw3")
        .output()
        .await
        .map_err(|e| format!("Failed to run ebook-convert: {}", e))?;

    if result.status.success() {
        Ok(String::from_utf8_lossy(&result.stdout).to_string())
    } else {
        Err(String::from_utf8_lossy(&result.stderr).to_string())
    }
}

#[tauri::command]
pub async fn convert_ebook(input: String, output: String) -> Result<String, String> {
    run_conversion(&input, &output).await
}
