use serde::{Deserialize, Serialize};
use std::sync::Mutex;
use tauri::State;

#[derive(Default)]
pub struct NewsState {
    pub openrouter_key: Mutex<String>,
    pub rss_url: Mutex<String>, // Neu: Speicher für die RSS-URL
}

#[derive(Serialize, Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct NewsArticle {
    pub content: String,
    pub author: String,
    pub created_at: u64,
}

// Bestehender Command für den API Key
#[tauri::command]
pub async fn save_openrouter_key(key: String, state: State<'_, NewsState>) -> Result<(), String> {
    let mut lock = state.openrouter_key.lock().map_err(|_| "Lock failed")?;
    *lock = key.trim().to_string();
    Ok(())
}

// NEU: Command zum Speichern der RSS URL
#[tauri::command]
pub async fn save_rss_url(url: String, state: State<'_, NewsState>) -> Result<(), String> {
    let mut lock = state.rss_url.lock().map_err(|_| "Lock failed")?;
    *lock = url.trim().to_string();
    Ok(())
}

#[tauri::command]
pub async fn fetch_ai_news(state: State<'_, NewsState>) -> Result<Vec<NewsArticle>, String> {
    let key = state
        .openrouter_key
        .lock()
        .map_err(|_| "Lock failed")?
        .clone();
    if key.is_empty() {
        return Err("API Key fehlt.".to_string());
    }

    let client = reqwest::Client::new();
    let body = serde_json::json!({
        "model": "minimax/minimax-m2.1",
        "messages": [
            {"role": "system", "content": "Kurze News, 1-2 Sätze, Deutsch."},
            {"role": "user", "content": "Tech-News."}
        ]
    });

    let response = client
        .post("https://openrouter.ai/api/v1/chat/completions")
        .header("Authorization", format!("Bearer {}", key))
        .json(&body)
        .send()
        .await
        .map_err(|e| e.to_string())?;

    let json_res: serde_json::Value = response.json().await.map_err(|e| e.to_string())?;
    let content = json_res["choices"][0]["message"]["content"]
        .as_str()
        .unwrap_or("Fehler")
        .to_string();

    Ok(vec![NewsArticle {
        content,
        author: "OpenRouter AI".to_string(),
        created_at: 0,
    }])
}

// VERBESSERT: Lädt nun den echten Feed von der gespeicherten URL
#[tauri::command]
pub async fn fetch_rss_news(state: State<'_, NewsState>) -> Result<Vec<NewsArticle>, String> {
    let url = state.rss_url.lock().map_err(|_| "Lock failed")?.clone();

    if url.is_empty() {
        return Err("RSS URL fehlt. Bitte in den Einstellungen eintragen.".to_string());
    }

    let response = reqwest::get(&url)
        .await
        .map_err(|e| e.to_string())?
        .bytes()
        .await
        .map_err(|e| e.to_string())?;

    let feed = feed_rs::parser::parse(&response[..]).map_err(|e| e.to_string())?;

    let articles = feed
        .entries
        .into_iter()
        .take(5)
        .map(|entry| NewsArticle {
            content: format!(
                "### {}\n\n{}",
                entry.title.map(|t| t.content).unwrap_or_default(),
                entry
                    .summary
                    .map(|s| s.content)
                    .unwrap_or_else(|| "Kein Inhalt".to_string())
            ),
            author: feed
                .title
                .as_ref()
                .map(|t| t.content.clone())
                .unwrap_or_else(|| "RSS".into()),
            created_at: entry.updated.map(|d| d.timestamp() as u64).unwrap_or(0),
        })
        .collect();

    Ok(articles)
}
