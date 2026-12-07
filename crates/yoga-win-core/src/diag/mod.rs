use std::time::Instant;

pub struct DiagMetrics {
    pub uptime_s: u32,
}

pub struct DiagCollector {
    start: Instant,
}

impl DiagCollector {
    pub fn new() -> Self { Self { start: Instant::now() } }
    pub fn collect(&self) -> DiagMetrics {
        DiagMetrics {
            uptime_s: self.start.elapsed().as_secs() as u32,
        }
    }
}
