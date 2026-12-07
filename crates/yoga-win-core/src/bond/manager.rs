use std::time::Instant;
use crate::bond::types::{BondSession, BondState, LinkProbeResult};
use crate::bond::scanner::YogaScanner;

pub struct BondManager {
    pub session: Option<BondSession>,
}

impl BondManager {
    pub fn new() -> Self { Self { session: None } }

    pub fn scan(timeout_ms: u32) -> Vec<LinkProbeResult> {
        YogaScanner::scan_all(timeout_ms)
    }

    pub fn create(&mut self, results: Vec<&LinkProbeResult>) {
        tracing::info!("bond: create from {} links", results.len());
        let mut ips: Vec<String> = Vec::new();
        for r in results {
            if r.ip.is_some() {
                // Clone the string through the reference
                ips.push(r.ip.as_ref().unwrap().clone());
            }
        }
        self.session = Some(BondSession {
            id: Instant::now().elapsed().as_millis() as u64,
            device_id: "yoga300".to_string(),
            state: BondState::Active,
            ips,
        });
    }

    pub fn tick(&self) {
        if self.session.is_some() { tracing::debug!("bond: tick"); }
    }

    pub fn is_connected(&self) -> bool { self.session.is_some() }
}
