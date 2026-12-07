// yoga-win-core v1.0.0
// Libreria nativa Windows (.dll) — usbipd, Bond Manager, Control Plane, Diagnostica
//
// Esporta simboli C-compatibili. Consumata da yoga-win-companion (.exe).

// === Moduli ===
pub mod usbipd;
pub mod bond;
pub mod control;
pub mod diag;
pub mod ffi;

// === Inizializzazione ===

use std::sync::OnceCell;
use tracing::Subscriber;

static init_lock: OnceCell<bool> = OnceCell::new();

/// Inizializza la libreria (idempotente). Chiamata automaticamente
/// dalla prima FFI call, ma puo' essere invocata esplicitamente.
pub fn init() {
    if !init_lock.is_set() {
        tracing_subscriber::fmt()
            .with_env_filter("yoga=info,yoga-core=debug")
            .init();
        init_lock.set(true);
        tracing::info!("yoga-win-core v1.0.0 — initialized");
    }
}

// === FFI symbols (esportati nel .dll) ===

/// Inizializza la libreria. Chiamare prima di qualsiasi altra funzione.
#[no_mangle]
#[export]
pub fn yoga_core_init() -> i32 {
    init();
    0
}

/// Restituisce la stringa di versione
#[no_mangle]
#[export]
pub fn yoga_core_version() -> &str {
    "yoga-win-core v1.0.0 — Windows Companion Library"
}

/// Attacca un dispositivo USB remoto via usbipd (bus-id es. "1-1")
#[no_mangle]
#[export]
pub fn yoga_core_usbipd_attach(bus_id: &str) -> i32 {
    init();
    tracing::info!("ffi: usbipd_attach({})", bus_id);
    let client = usbipd::UsbipdClient::new();
    let r = client.attach(bus_id);
    if r.is_ok() { 0 } else { -1 }
}

/// Stacca un dispositivo USB remoto
#[no_mangle]
#[export]
pub fn yoga_core_usbipd_detach(bus_id: &str) -> i32 {
    init();
    tracing::info!("ffi: usbipd_detach({})", bus_id);
    let client = usbipd::UsbipdClient::new();
    let r = client.detach(bus_id);
    if r.is_ok() { 0 } else { -1 }
}

/// Elenca i dispositivi esportati (JSON)
#[no_mangle]
#[export]
pub fn yoga_core_usbipd_list() -> String {
    init();
    let client = usbipd::UsbipdClient::new();
    let r = client.list();
    if r.is_ok() {
        serde_json::to_string(&r.value)
    } else {
        format!("{{\"error\":\"{}\"}}", r.error())
    }
}

/// Scansiona i link e restituisce risultati (JSON)
#[no_mangle]
#[export]
pub fn yoga_core_bond_scan(timeout_ms: u32) -> String {
    init();
    let mgr = bond::BondManager::new();
    let results = mgr.scan(timeout_ms);
    serde_json::to_string(&results)
}

/// Stato attuale del bond (JSON)
#[no_mangle]
#[export]
pub fn yoga_core_bond_status() -> String {
    init();
    // Placeholder — in produzione legge il bond attivo da un registro globale
    "{\"state\":\"disconnected\",\"session_id\":null}"
}

/// Restituisce metriche diagnostiche (JSON)
#[no_mangle]
#[export]
pub fn yoga_core_diag_metrics() -> String {
    init();
    let collector = diag::DiagCollector::new();
    // Version stub — il collector pieno richiede bond_mgr + taz + feat references
    let metrics = diag::DiagMetrics {
        uptime_s: 0u32,
        bond_state: "disconnected",
        usbipd_devices_attached: 0u32,
        taz_state: 0u8,
        feature_level: 0u8,
        total_bw_kbps: 0u32,
        avg_rtt_us: 0u32,
        tick_count: 0u64,
        memory_mb: 0.0f64,
    };
    serde_json::to_string(&metrics)
}
