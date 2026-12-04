pub mod export;

use serde::Serialize;
use tauri_plugin_http::reqwest;

const GRAPHQL_URL: &str = "https://surfaces-graphql.splice.com/graphql";

#[derive(Serialize)]
#[serde(tag = "kind", content = "message", rename_all = "lowercase")]
enum SpliceError {
    Blocked(String),
    Http(String),
    Network(String),
}

#[tauri::command]
async fn splice_graphql(
    client: tauri::State<'_, reqwest::Client>,
    body: String,
) -> Result<String, SpliceError> {
    let response = client
        .post(GRAPHQL_URL)
        .header(reqwest::header::CONTENT_TYPE, "application/json")
        .header(reqwest::header::ACCEPT, "application/json")
        .header(reqwest::header::ORIGIN, "https://splice.com")
        .header(reqwest::header::REFERER, "https://splice.com/")
        .body(body)
        .send()
        .await
        .map_err(|e| SpliceError::Network(e.to_string()))?;

    let status = response.status();
    let challenged = response
        .headers()
        .get("cf-mitigated")
        .is_some_and(|v| v == "challenge");
    let text = response
        .text()
        .await
        .map_err(|e| SpliceError::Network(e.to_string()))?;

    if challenged {
        return Err(SpliceError::Blocked(format!(
            "Cloudflare challenged the request (HTTP {status})"
        )));
    }
    if !status.is_success() {
        let snippet: String = text.chars().take(300).collect();
        return Err(SpliceError::Http(format!("HTTP {status}: {snippet}")));
    }
    Ok(text)
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .manage(reqwest::Client::new())
        .plugin(tauri_plugin_window_state::Builder::new().build())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_fs::init())
        .plugin(tauri_plugin_http::init())
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_drag::init())
        .invoke_handler(tauri::generate_handler![splice_graphql, export::mp3_to_wav])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
