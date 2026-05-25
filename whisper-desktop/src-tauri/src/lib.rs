// whisper-desktop/src-tauri/src/lib.rs (or main.rs)
use whisper_core::UserIdentity; 
use serde::Serialize;

#[derive(Serialize)]
struct SessionInfo {
    username: String,
    fingerprint: String,
}

// Concept: Volatile Identity. This ID never touches the hard drive.
#[tauri::command]
fn start_whisper_session(name: String) -> SessionInfo {
    let id = UserIdentity::generate(&name);
    SessionInfo {
        username: id.username,
        fingerprint: id.fingerprint(),
    }
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_shell::init())
        .invoke_handler(tauri::generate_handler![start_whisper_session])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}