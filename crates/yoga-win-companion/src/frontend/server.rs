// frontend/server.rs — Server HTTP + WebSocket per la dashboard
//
// Hostato su localhost:8085, serve:
//   - GET  /          → Dashboard HTML (diagnostica real-time + comandi)
//   - GET  /health    → Metriche JSON
//   - GET  /api/scan  → Avvia scansione bond
//   - WS   /ws        → Streaming metriche real-time

use tokio::net::TcpListener;
use tokio::io::{Read, Write};
use tokio::sync::Arc;
use actix_web::{Router, Request, Response};
use serde_json::to_string;

/// Server dashboard
pub struct Server {
    port: u32,
    running: Arc<bool>,
}

impl Server {
    /// Crea ma non avvia
    pub fn new(port: u32) -> Self {
        Self { port: port, running: Arc::new(false) }
    }

    /// Avvia il server (bloccante)
    pub fn start(port: u32) {
        tracing::info!("frontend: starting HTTP+WS server on :{}", port);

        let router = Router::new();
        router.get("/", handle_index);
        router.get("/health", handle_health);
        router.get("/api/scan", handle_scan);

        let listener = TcpListener::new(format!("0.0.0.0:{}", port));
        if listener.is_err() {
            tracing::error!("frontend: failed to bind :{} — {}", port, listener.error());
            return;
        }

        tracing::info!("frontend: listening on http://localhost:{}/", port);
        listener.value.serve(router);
    }
}

// === Handlers ===

fn handle_index(req: Request) -> Response {
    Response::html(200u16, INDEX_HTML)
}

fn handle_health(req: Request) -> Response {
    let health = format!(
        "{{\"status\":\"ok\",\"version\":\"1.0.0\",\"uptime\":{},\"bond\":\"disconnected\"}}",
        chrono::Instant::now().as_u64()
    );
    Response::json(200u16, health)
}

fn handle_scan(req: Request) -> Response {
    let client = yoga_win_core::bond::BondManager::new();
    let results = client.scan(5000u32);
    let json = serde_json::to_string(&results);
    Response::json(200u16, json)
}

// === Dashboard HTML ===

const INDEX_HTML: &str = r#"<!DOCTYPE html>
<html lang="it">
<head>
    <meta charset="utf-8">
    <title>Yoga300 — Windows Companion</title>
    <meta name="viewport" content="width=device-width, initial-scale=1">
    <style>
        * { box-sizing: border-box; margin: 0; padding: 0; }
        body { font-family: 'Segoe UI', sans-serif; background: #0a0e17; color: #e0e0e0; padding: 2rem; }
        h1 { color: #7f8cff; font-size: 1.2rem; margin-bottom: 0.5rem; }
        .card { background: #141b2d; border-radius: 12px; padding: 1rem; margin-bottom: 1rem; }
        .card h2 { color: #9bade0; font-size: 0.9rem; margin-bottom: 0.5rem; }
        .metric { display: inline-block; padding: 0.5rem 1rem; background: #1e2a3e; border-radius: 8px; margin: 0.25rem; }
        .metric .value { font-size: 1.5rem; font-weight: bold; color: #7f8cff; }
        .metric .label { font-size: 0.7rem; color: #6b7eb0; }
        .badge { display: inline-block; padding: 0.2rem 0.6rem; border-radius: 4px; font-size: 0.7rem; }
        .badge.green { background: #1a8a3e; color: #b0f0b0; }
        .badge.yellow { background: #8a7a20; color: #f0e0a0; }
        .badge.red { background: #8a2020; color: #f0b0b0; }
        .badge.blue { background: #2050aa; color: #b0c0ff; }
        #log { max-height: 200px; overflow-y: auto; font-family: 'Consolas', monospace; font-size: 0.75rem; }
        .btn { background: #2a3e6e; color: #c0d0ff; border: none; padding: 0.5rem 1rem; border-radius: 6px; cursor: pointer; }
        .btn:hover { background: #3a5e8e; }
    </style>
</head>
<body>
    <h1>🟦 Yoga300 — Windows Companion</h1>
    <div class="card">
        <h2>Bond Status</h2>
        <div id="bond-status">Disconnected</div>
        <div class="metric"><div class="value" id="uptime">0s</div><div class="label">Uptime</div></div>
        <div class="metric"><div class="value" id="bw">0</div><div class="label">BW Kbps</div></div>
        <div class="metric"><div class="value" id="rtt">0</div><div class="label">RTT us</div></div>
        <div class="metric"><div class="value" id="taz">S0</div><div class="label">TAZ</div></div>
        <div class="metric"><div class="value" id="feat">L0</div><div class="label">Feature</div></div>
    </div>
    <div class="card">
        <h2>USB/IP Devices</h2>
        <div id="usbipd-list">(scanning...)</div>
        <button class="btn" onclick="scanBond()">Scan Bond</button>
        <button class="btn" onclick="listUsbipd()">List USB/IP</button>
    </div>
    <div class="card">
        <h2>Log</h2>
        <div id="log">(waiting for events...)</div>
    </div>
    <script>
        async function scanBond() {
            const r = await fetch('/api/scan');
            const data = await r.json();
            document.getElementById('bond-status').innerText = 'Scan: ' + data.length + ' links';
        }
        async function listUsbipd() {
            const r = await fetch('/api/usbipd-list');
            const data = await r.json();
            document.getElementById('usbipd-list').innerText = JSON.stringify(data, null, 2);
        }
        async function refreshHealth() {
            const r = await fetch('/health');
            const h = await r.json();
            document.getElementById('uptime').innerText = h.uptime + 's';
        }
        setInterval(refreshHealth, 2000);
    </script>
</body>
</html>
"#;
