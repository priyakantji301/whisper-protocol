use crossterm::{
    event::{self, DisableMouseCapture, EnableMouseCapture, Event, KeyCode},
    execute,
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
};
use ratatui::{
    backend::{Backend, CrosstermBackend},
    layout::{Constraint, Direction, Layout},
    style::{Color, Style},
    widgets::{Block, Borders, List, ListItem, Paragraph},
    Frame, Terminal,
};
use std::{error::Error, io, time::Duration};
use tokio::sync::mpsc;
use whisper_core::{UserIdentity, encrypt, decrypt};

struct App {
    identity: UserIdentity,
    input: String,
    messages: Vec<String>,
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error>> {
    // 1. Get username from command line: cargo run -p whisper-tui -- name
    let args: Vec<String> = std::env::args().collect();
    let name = if args.len() > 1 { args[args.len()-1].clone() } else { "priyanshi".to_string() };

    // 2. Terminal Setup
    enable_raw_mode()?;
    let mut stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen, EnableMouseCapture)?;
    let mut terminal = Terminal::new(CrosstermBackend::new(stdout))?;

    let app = App {
        identity: UserIdentity::generate(&name),
        input: String::new(),
        messages: vec![format!("[SYSTEM] Welcome @{}. Type /register to start.", name)],
    };

    let res = run_app(&mut terminal, app).await;

    // 3. Cleanup
    disable_raw_mode()?;
    execute!(terminal.backend_mut(), LeaveAlternateScreen, DisableMouseCapture)?;
    if let Err(err) = res { println!("{:?}", err) }
    Ok(())
}

async fn run_app<B: Backend>(terminal: &mut Terminal<B>, mut app: App) -> io::Result<()> {
    let (tx, mut rx) = mpsc::channel::<String>(32);
    let client = reqwest::Client::new();

    // Background Polling for Messages
    let poll_tx = tx.clone();
    let poll_client = client.clone();
    let my_name = app.identity.username.clone();
    let my_pub = app.identity.public_key.as_bytes().to_vec();

    tokio::spawn(async move {
        loop {
            tokio::time::sleep(Duration::from_secs(2)).await;
            let url = format!("http://127.0.0.1:8080/inbox/{}", my_name);
            if let Ok(resp) = poll_client.get(url).send().await {
                if let Ok(msgs) = resp.json::<Vec<serde_json::Value>>().await {
                    for m in msgs {
                        let sender = m["sender"].as_str().unwrap_or("Unknown");
                        let ct = m["ciphertext"].as_str().unwrap_or("");
                        let pt = decrypt(&my_pub, ct);
                        let _ = poll_tx.send(format!("[@{}]: {}", sender, pt)).await;
                    }
                }
            }
        }
    });

    loop {
        terminal.draw(|f| ui(f, &app))?;
        while let Ok(msg) = rx.try_recv() { app.messages.push(msg); }

        if event::poll(Duration::from_millis(50))? {
            if let Event::Key(key) = event::read()? {
                if key.kind == event::KeyEventKind::Press {
                    match key.code {
                        KeyCode::Char(c) => app.input.push(c),
                        KeyCode::Backspace => { app.input.pop(); }
                        KeyCode::Enter => {
                            let msg = app.input.drain(..).collect::<String>();
                            if msg == "/quit" { return Ok(()); }
                            
                            if msg == "/register" {
                                let c = client.clone(); let t = tx.clone();
                                let body = serde_json::json!({
                                    "username": app.identity.username,
                                    "public_key": hex::encode(app.identity.public_key.as_bytes())
                                });
                                tokio::spawn(async move {
                                    let _ = c.post("http://127.0.0.1:8080/register").json(&body).send().await;
                                    let _ = t.send("[SYSTEM] Registered on Relay!".to_string()).await;
                                });
                            } else if msg.starts_with("/msg ") {
                                let parts: Vec<&str> = msg.splitn(3, ' ').collect();
                                if parts.len() == 3 {
                                    let target = parts[1].replace("@", "");
                                    let content = parts[2].to_string();
                                    let target_c = target.clone();
                                    let content_c = content.clone();
                                    let c = client.clone(); let my_n = app.identity.username.clone(); let t_ui = tx.clone();

                                    tokio::spawn(async move {
                                        let url = format!("http://127.0.0.1:8080/lookup/{}", target_c);
                                        if let Ok(r) = c.get(url).send().await {
                                            if let Ok(u) = r.json::<serde_json::Value>().await {
                                                if let Some(pk_hex) = u["public_key"].as_str() {
                                                    let pk = hex::decode(pk_hex).unwrap();
                                                    let ct = encrypt(&pk, &content_c);
                                                    let body = serde_json::json!({"sender": my_n, "recipient": target_c, "ciphertext": ct});
                                                    let _ = c.post("http://127.0.0.1:8080/send").json(&body).send().await;
                                                }
                                            }
                                        }
                                    });
                                    app.messages.push(format!("[YOU -> @{}]: {}", target, content));
                                }
                            }
                        }
                        _ => {}
                    }
                }
            }
        }
    }
}

fn ui(f: &mut Frame, app: &App) {
    let chunks = Layout::default().direction(Direction::Vertical).margin(1)
        .constraints([Constraint::Length(3), Constraint::Min(0), Constraint::Length(3)]).split(f.size());
    f.render_widget(Paragraph::new(format!(" 🛰️ @{} | ID: {}", app.identity.username, app.identity.fingerprint())).block(Block::default().borders(Borders::ALL).title(" Identity ")), chunks[0]);
    let msgs: Vec<ListItem> = app.messages.iter().rev().take(chunks[1].height as usize).map(|m| ListItem::new(m.as_str())).collect();
    f.render_widget(List::new(msgs.into_iter().rev().collect::<Vec<_>>()).block(Block::default().borders(Borders::ALL).title(" Secure Channel ")), chunks[1]);
    f.render_widget(Paragraph::new(app.input.as_str()).style(Style::default().fg(Color::Yellow)).block(Block::default().borders(Borders::ALL).title(" Input ")), chunks[2]);
}