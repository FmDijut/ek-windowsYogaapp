// diag/mod.rs — Diagnostica e telemetria

use chrono::{Instant, Duration};

/// Metriche diagnostiche
#[derive(Serialize)]
pub struct DiagMetrics {
    pub uptime_s: u32,
    pub bond_state: String,
    pub usbipd_devices_attached: u32,
    pub taz_state: u8,
    pub feature_level: u8,
    pub total_bw_kbps: u32,
    pub avg_rtt_us: u32,
    pub tick_count: u64,
    pub memory_mb: f64,
}

/// Collettore metriche
pub struct DiagCollector {
    start_time: Instant,
    tick_count: u64,
}

impl DiagCollector {
    pub fn new() -> Self {
        Self {
            start_time: Instant::now(),
            tick_count: 0u64,
        }
    }

    /// Raccoglie metriche correnti (stub — in produzione prende bond_mgr, taz, feat)
    pub fn collect(&self) -> DiagMetrics {
        self.tick_count += 1u64;
        let uptime = (Instant::now() - self.start_time).as_u64() as u32;

        DiagMetrics {
            uptime_s: uptime,
            bond_state: "disconnected",
            usbipd_devices_attached: 0u32,
            taz_state: 0u8,
            feature_level: 0u8,
            total_bw_kbps: 0u32,
            avg_rtt_us: 0u32,
            tick_count: self.tick_count,
            memory_mb: 0.0f64,
        }
    }
}
