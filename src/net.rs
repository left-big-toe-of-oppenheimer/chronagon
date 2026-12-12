use crate::sim::{PhoneCommand, PhonePlayerView};
use axum::extract::ws::{Message, WebSocket, WebSocketUpgrade};
use axum::extract::{Path, State};
use axum::response::Html;
use axum::routing::get;
use axum::Router;
use futures_util::{SinkExt, StreamExt};
use qrcode::{Color, QrCode};
use std::sync::{Arc, Mutex};
use tokio::time::{interval, Duration};

pub const PHONE_PORT: u16 = 8787;
const PHONE_HTML: &str = include_str!("../web/index.html");

#[derive(Clone)]
pub struct QrMatrix {
    pub width: usize,
    pub modules: Vec<bool>,
    pub url: String,
}

impl QrMatrix {
    pub fn from_url(url: String) -> Self {
        let code = QrCode::new(url.as_bytes()).expect("generate qr");
        let width = code.width();
        let modules = code
            .into_colors()
            .into_iter()
            .map(|c| c == Color::Dark)
            .collect();
        Self {
            width,
            modules,
            url,
        }
    }
}

pub struct NetBridge {
    pub local_ip: String,
    pub qr_codes: Vec<QrMatrix>,
    pub incoming_cmds: Arc<Mutex<Vec<PhoneCommand>>>,
    pub latest_views: Arc<Mutex<[Option<PhonePlayerView>; 4]>>,
    pub connected_flags: Arc<Mutex<[bool; 4]>>,
}

#[derive(Clone)]
struct ServerState {
    incoming_cmds: Arc<Mutex<Vec<PhoneCommand>>>,
    latest_views: Arc<Mutex<[Option<PhonePlayerView>; 4]>>,
    connected_flags: Arc<Mutex<[bool; 4]>>,
}

impl NetBridge {
    pub fn start() -> Self {
        let local_ip = local_ip_address::local_ip()
            .map(|ip| ip.to_string())
            .unwrap_or_else(|_| "127.0.0.1".to_string());

        let qr_codes: Vec<QrMatrix> = (0..4)
            .map(|p| QrMatrix::from_url(format!("http://{}:{}/?p={}", local_ip, PHONE_PORT, p)))
            .collect();

        let incoming_cmds = Arc::new(Mutex::new(Vec::new()));
        let latest_views: Arc<Mutex<[Option<PhonePlayerView>; 4]>> =
            Arc::new(Mutex::new([None, None, None, None]));
        let connected_flags = Arc::new(Mutex::new([false; 4]));

        let state = ServerState {
            incoming_cmds: Arc::clone(&incoming_cmds),
            latest_views: Arc::clone(&latest_views),
            connected_flags: Arc::clone(&connected_flags),
        };

        std::thread::spawn(move || {
            let rt = tokio::runtime::Builder::new_multi_thread()
                .worker_threads(2)
                .enable_all()
                .build()
                .expect("tokio runtime");

            rt.block_on(async move {
                let app = Router::new()
                    .route("/", get(|| async { Html(PHONE_HTML) }))
                    .route("/kb", get(|| async { Html(PHONE_HTML) }))
                    .route("/ws/{pid}", get(ws_handler))
                    .with_state(state);

                let addr = format!("0.0.0.0:{}", PHONE_PORT);
                if let Ok(listener) = tokio::net::TcpListener::bind(&addr).await {
                    let _ = axum::serve(listener, app).await;
                }
            });
        });

        Self {
            local_ip,
            qr_codes,
            incoming_cmds,
            latest_views,
            connected_flags,
        }
    }

    pub fn drain_commands(&self) -> Vec<PhoneCommand> {
        if let Ok(mut q) = self.incoming_cmds.lock() {
            q.drain(..).collect()
        } else {
            Vec::new()
        }
    }

    pub fn publish_views(&self, views: [PhonePlayerView; 4]) {
        if let Ok(mut slot) = self.latest_views.lock() {
            for i in 0..4 {
                slot[i] = Some(views[i].clone());
            }
        }
    }

    pub fn connected_phones(&self) -> [bool; 4] {
        self.connected_flags
            .lock()
            .map(|f| *f)
            .unwrap_or([false; 4])
    }
}

async fn ws_handler(
    ws: WebSocketUpgrade,
    Path(pid): Path<usize>,
    State(state): State<ServerState>,
) -> axum::response::Response {
    let pid = pid.min(3);
    ws.on_upgrade(move |socket| handle_socket(socket, pid, state))
}

async fn handle_socket(socket: WebSocket, pid: usize, state: ServerState) {
    if let Ok(mut f) = state.connected_flags.lock() {
        f[pid] = true;
    }

    let (mut sender, mut receiver) = socket.split();
    let state_tx = state.clone();
    let send_task = tokio::spawn(async move {
        let mut tick = interval(Duration::from_millis(160));
        loop {
            tick.tick().await;
            let payload = {
                state_tx
                    .latest_views
                    .lock()
                    .ok()
                    .and_then(|v| v[pid].clone())
                    .and_then(|v| serde_json::to_string(&v).ok())
            };
            if let Some(json) = payload {
                if sender.send(Message::Text(json.into())).await.is_err() {
                    break;
                }
            }
        }
    });

    while let Some(Ok(msg)) = receiver.next().await {
        if let Message::Text(txt) = msg {
            if let Ok(cmd) = serde_json::from_str::<PhoneCommand>(&txt) {
                if let Ok(mut q) = state.incoming_cmds.lock() {
                    q.push(cmd);
                }
            }
        }
    }

    send_task.abort();
    if let Ok(mut q) = state.incoming_cmds.lock() {
        q.push(PhoneCommand::KeyState {
            player_id: pid,
            up: false,
            down: false,
            left: false,
            right: false,
        });
    }
    if let Ok(mut f) = state.connected_flags.lock() {
        f[pid] = false;
    }
}
