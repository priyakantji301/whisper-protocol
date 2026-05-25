use axum::{extract::{Path, State}, routing::{get, post}, Json, Router};
use serde::{Deserialize, Serialize};
use std::{collections::HashMap, sync::Arc};
use tokio::sync::RwLock;
use tower_http::cors::CorsLayer;

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct UserRecord { pub username: String, pub public_key: String }

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct EncryptedMessage { pub sender: String, pub recipient: String, pub ciphertext: String }

struct AppState {
    users: RwLock<HashMap<String, UserRecord>>,
    messages: RwLock<Vec<EncryptedMessage>>,
}

#[tokio::main]
async fn main() {
    let shared_state = Arc::new(AppState {
        users: RwLock::new(HashMap::new()),
        messages: RwLock::new(Vec::new()),
    });

    let app = Router::new()
        .route("/register", post(register))
        .route("/lookup/:name", get(lookup))
        .route("/send", post(send_msg))
        .route("/inbox/:name", get(get_inbox))
        .layer(CorsLayer::permissive())
        .with_state(shared_state);

    let listener = tokio::net::TcpListener::bind("127.0.0.1:8080").await.unwrap();
    println!("🚀 Relay LIVE | Port 8080");
    axum::serve(listener, app).await.unwrap();
}

async fn register(State(s): State<Arc<AppState>>, Json(u): Json<UserRecord>) -> Json<String> {
    s.users.write().await.insert(u.username.clone(), u.clone());
    println!("👤 [RELAY] New Identity Registered: @{}", u.username);
    Json("Registered".into())
}

async fn lookup(State(s): State<Arc<AppState>>, Path(name): Path<String>) -> Json<Option<UserRecord>> {
    println!("🔍 [RELAY] Lookup request for @{}", name);
    Json(s.users.read().await.get(&name).cloned())
}

async fn send_msg(State(s): State<Arc<AppState>>, Json(m): Json<EncryptedMessage>) -> Json<String> {
    println!("📧 [RELAY] Storing message from @{} for @{}", m.sender, m.recipient);
    s.messages.write().await.push(m);
    Json("Sent".into())
}

async fn get_inbox(State(s): State<Arc<AppState>>, Path(name): Path<String>) -> Json<Vec<EncryptedMessage>> {
    let mut msgs = s.messages.write().await;
    let mine: Vec<EncryptedMessage> = msgs.iter().filter(|m| m.recipient == name).cloned().collect();
    msgs.retain(|m| m.recipient != name); // Delete after pickup for privacy
    Json(mine)
}