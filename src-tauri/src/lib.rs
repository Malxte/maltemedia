mod chat;
mod home;
mod news;

use tokio::sync::Mutex;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        // Registriert den Nostr-State
        .manage(chat::NostrState(Mutex::new(None)))
        // HINZUGEFÜGT: Registriert den News-State für den API-Key
        .manage(news::NewsState::default())
        .invoke_handler(tauri::generate_handler![
            home::fetch_nostr_posts,
            chat::send_nostr_message,
            chat::get_nostr_messages,
            news::save_openrouter_key,
            news::fetch_ai_news,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
