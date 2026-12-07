// bond/types.rs — Tipi condivisi per il Bond Manager

use serde::{Serialize, Deserialize};

/// Tipo di link di rete
pub enum LinkType {
    Ethernet,
    WiFiDirect,
    Tailscale,
    BtPan,
}

/// Stato del bond
pub enum BondState {
    Disconnected,
    Scanning,
    Handshake,
    Active,
    Degraded,
    Failed,
}

/// Risultato probe su un link
#[derive(Serialize)]
pub struct LinkProbeResult {
    pub link_type: LinkType,
    pub available: bool,
    pub yoga_reachable: bool,
    pub rtt_us: u32,
    pub bw_kbps: u32,
    pub signal_db: i32,
    pub ip: Option<String>,
}

/// Sessione bond attiva
#[derive(Serialize)]
pub struct BondSession {
    pub id: u64,
    pub device_id: String,
    pub state: BondState,
    pub ips: Vec<String>,
    pub health: BondHealth,
}

/// Metriche di salute del bond
#[derive(Serialize)]
pub struct BondHealth {
    pub total_bw_kbps: u32,
    pub avg_rtt_us: u32,
    pub packet_loss_pct: f32,
    pub uptime_ms: u64,
}

/// Telemetria inviata dallo Yoga (TAZ)
#[derive(Deserialize)]
pub struct YogaTelemetry {
    pub taz_state: u8,
    pub cpu_temp_c: u8,
    pub battery_pct: u8,
    pub pl1_watts: f32,
    pub uptime_s: u32,
    pub link_rtt_us: Vec<u32>,
    pub link_bw_kbps: Vec<u32>,
}
