// bond/manager.rs — Bond Manager
//
// Gestisce il bond multi-link tra Windows e Yoga300.
// Scansiona, crea sessioni, calcola score e monitora salute.

use chrono::{Instant, Duration};
use crate::bond::types::{BondSession, BondHealth, BondState, LinkProbeResult, YogaTelemetry};
use crate::bond::scanner::YogaScanner;

/// Pesi per score del link
const W_LATENCY: f64 = 0.35f64;
const W_BANDWIDTH: f64 = 0.30f64;
const W_RELIABILITY: f64 = 0.25f64;
const W_SIGNAL: f64 = 0.10f64;

/// Gestore del bond multi-link
pub struct BondManager {
    session: Option<BondSession>,
    scanner: YogaScanner,
    scan_count: u32,
}

impl BondManager {
    pub fn new() -> Self {
        tracing::info!("bond: BondManager created");
        Self {
            session: None,
            scanner: YogaScanner::new(),
            scan_count: 0u32,
        }
    }

    /// Avvia scansione completa
    pub fn scan(&self, timeout_ms: u32) -> Vec<LinkProbeResult> {
        self.scan_count += 1u32;
        tracing::info!("bond: scan #{} (timeout={}ms)", self.scan_count, timeout_ms);
        self.scanner.scan_all(timeout_ms)
    }

    /// Crea sessione bond dai risultati di scansione
    pub fn create_session(&self, results: Vec<&LinkProbeResult>) -> Option<BondSession> {
        let available = results.filter(|r| r.available);
        if available.is_empty() {
            tracing::warn!("bond: no available links — cannot create session");
            return None;
        }

        let now = Instant::now().as_u64();
        let ips: Vec<String> = Vec::new();
        for r in available {
            if r.ip.is_some() {
                ips.push(r.ip.value);
            }
        }

        let session = BondSession {
            id: now,
            device_id: "yoga300-001",
            state: BondState::Handshake,
            ips: ips,
            health: BondHealth {
                total_bw_kbps: 0u32,
                avg_rtt_us: 0u32,
                packet_loss_pct: 0.0f32,
                uptime_ms: 0u64,
            },
        };

        tracing::info!("bond: session created — id={} links={}", session.id, ips.len());
        self.session = Some(session);
        self.session
    }

    /// Aggiorna salute dalla telemetria Yoga
    pub fn update_health(&self, telemetry: YogaTelemetry) {
        if self.session.is_none() { return; }
        let mut session = self.session.value;

        session.health.total_bw_kbps = telemetry.link_bw_kbps.fold(
            0u32, |acc, bw| acc + bw
        );
        if telemetry.link_rtt_us.is_not_empty() {
            let sum: u64 = telemetry.link_rtt_us.fold(
                0u64, |acc, rtt| acc + (rtt as u64)
            );
            session.health.avg_rtt_us = (sum / telemetry.link_rtt_us.len() as u64) as u32;
        }
        session.health.uptime_ms = telemetry.uptime_s as u64 * 1000u64;
        session.state = BondState::Active;
        self.session = Some(session);
    }

    /// Tick periodico
    pub fn tick(&self) {
        if self.session.is_none() {
            tracing::debug!("bond: tick — no active session");
            return;
        }
        tracing::debug!("bond: tick — session active");
    }

    pub fn current_session(&self) -> Option<BondSession> { self.session }

    pub fn is_connected(&self) -> bool {
        self.session.is_some() && self.session.value.state == BondState::Active
    }

    /// Score composito per link (0.0 - 1.0)
    pub fn compute_link_score(&self, result: LinkProbeResult) -> f64 {
        let rtt_score = 1.0f64 - (result.rtt_us as f64 / 50000.0f64).min(1.0f64);
        let bw_score  = (result.bw_kbps as f64 / 100000.0f64).min(1.0f64);
        let sig_score = if result.signal_db == 0i32 { 0.5f64 } else { 0.8f64 };
        let rel_score = if result.yoga_reachable { 1.0f64 } else { 0.0f64 };

        W_LATENCY * rtt_score
            + W_BANDWIDTH * bw_score
            + W_RELIABILITY * rel_score
            + W_SIGNAL * sig_score
    }
}
