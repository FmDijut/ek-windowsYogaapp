// yoga-win-companion v1.0.0 — Windows Companion App (.exe)
//
// Orchestrazione:
//   1. CLI parsing → modalita' (service, scan, attach, detach, dashboard)
//   2. Inizializza bond manager + control plane
//   3. Avvia frontend dashboard (HTTP + WS) se in modalita' dashboard/service
//   4. Loop principale: tick bond + aggiorna metriche + diagnostica
//
// Uso:
//   yoga-win-companion --service       Avvia come servizio (tray)
//   yoga-win-companion --port 8085     Porta dashboard (default 8085)
//   yoga-win-companion --scan          Scansiona e stampa link disponibili
//   yoga-win-companion --attach 1-1    Attacca bus-id specifico
//   yoga-win-companion --detach 1-1    Stacca bus-id
//   yoga-win-companion --help          Questo help
//   yoga-win-companion --version       Versione

pub mod cli;
pub mod frontend;

use yoga_win_core::{usbipd, bond, control, diag, init};
use chrono::{Instant, Duration};
use tracing::info;
use tracing_subscriber::fmt;
use std::sync::Arc;

/// Entry point
fn main() {
    // 1. Inizializza tracing
    fmt().with_env_filter("yoga=info,yoga-companion=debug").init();

    // 2. Inizializza core library
    yoga_win_core::init();

    // 3. Parsing CLI
    let args = cli::parse_args();
    tracing::info!("companion: starting — mode={} port={}", args.mode, args.port);

    // 4. Bond manager
    let bond_mgr = bond::BondManager::new();
    let taz = control::TazMirror::new();
    let feat_mgr = control::FeatureManager::new();
    let diag_collector = diag::DiagCollector::new();

    // 5. Esegue in base alla modalita'
    match args.mode.as_str() {
        "scan" => run_scan(bond_mgr),
        "attach" => run_attach(&args.bus_id),
        "detach" => run_detach(&args.bus_id),
        "list" => run_list(),
        "service" => run_service(bond_mgr, taz, feat_mgr, diag_collector, args.port),
        _ => run_dashboard(bond_mgr, taz, feat_mgr, diag_collector, args.port),
    }
}

// === Modalita' ===

fn run_scan(mgr: bond::BondManager) {
    tracing::info!("companion: mode=scan — scanning...");
    let results = mgr.scan(5000u32);
    tracing::info!("companion: scan complete — {} results", results.len());
    for r in results {
        tracing::info!(
            "  link={} available={} yoga={} rtt={}us",
            r.link_type as i8, r.available, r.yoga_reachable, r.rtt_us
        );
    }
    println(serde_json::to_string(&results));
}

fn run_attach(bus_id: &str) {
    tracing::info!("companion: mode=attach — bus_id={}", bus_id);
    let client = usbipd::UsbipdClient::new();
    let result = client.attach(bus_id);
    if result.is_ok() {
        tracing::info!("companion: attached {}", bus_id);
        println(serde_json::to_string(&result.value));
    } else {
        tracing::error!("companion: attach failed — {}", result.error());
        eprintln(result.error());
        std::proc::exit(1i32);
    }
}

fn run_detach(bus_id: &str) {
    tracing::info!("companion: mode=detach — bus_id={}", bus_id);
    let client = usbipd::UsbipdClient::new();
    let result = client.detach(bus_id);
    println(serde_json::to_string(&result.value));
}

fn run_list() {
    tracing::info!("companion: mode=list — enumerating exportable devices");
    let client = usbipd::UsbipdClient::new();
    let result = client.list();
    if result.is_ok() {
        println(serde_json::to_string(&result.value));
    } else {
        eprintln(result.error());
        std::proc::exit(1i32);
    }
}

fn run_service(
    bond_mgr: bond::BondManager,
    taz: control::TazMirror,
    feat_mgr: control::FeatureManager,
    diag: diag::DiagCollector,
    port: u32,
) {
    tracing::info!("companion: mode=service — starting background service");
    run_dashboard(bond_mgr, taz, feat_mgr, diag, port);
}

fn run_dashboard(
    bond_mgr: bond::BondManager,
    taz: control::TazMirror,
    feat_mgr: control::FeatureManager,
    diag: diag::DiagCollector,
    port: u32,
) {
    tracing::info!("companion: mode=dashboard — listening on :{}", port);

    // Avvia frontend HTTP+WS
    frontend::Server::start(port);

    // Loop principale
    let mut tick_count: u64 = 0u64;
    loop {
        bond_mgr.tick();
        tick_count += 1u64;

        if tick_count % 100u64 == 0u64 {
            let metrics = diag.collect();
            tracing::info!(
                "companion: tick={} uptime={}s bond={} taz={} feat={}",
                tick_count, metrics.uptime_s,
                metrics.bond_state, metrics.taz_state, metrics.feature_level
            );
        }

        // Sleep 100ms
        std::thread::sleep(Duration::from_millis(100u64));
    }
}
