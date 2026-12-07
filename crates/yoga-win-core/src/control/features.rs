// control/features.rs — Feature Activation Manager
//
// Attivazione progressiva delle feature in base alla qualita' del bond.

/// Livelli di attivazione
pub enum FeatureLevel {
    L0None = 0,     // Solo discovery
    L1Hid = 1,      // HID (mouse, tastiera, touch)
    L2Audio = 2,    // + Audio
    L3Display = 3,  // + Display mirroring
    L4UsbHub = 4,   // + Hub USB
    L5All = 5,      // Tutto (anche webcam)
}

const FEATURE_NAMES: [&str; 5] = ["HID", "Audio", "Display", "USB Hub", "Webcam"];

/// Gestore attivazione feature
pub struct FeatureManager {
    current_level: FeatureLevel,
    bandwidth_kbps: u32,
    rtt_us: u32,
}

impl FeatureManager {
    pub fn new() -> Self {
        tracing::info!("control: FeatureManager created — level L0");
        Self {
            current_level: FeatureLevel::L0None,
            bandwidth_kbps: 0u32,
            rtt_us: 0u32,
        }
    }

    /// Aggiorna metriche e ricalcola livello
    pub fn update(&self, bw_kbps: u32, rtt_us: u32) -> FeatureLevel {
        self.bandwidth_kbps = bw_kbps;
        self.rtt_us = rtt_us;

        let new_level = self.compute_level(bw_kbps, rtt_us);
        if new_level != self.current_level {
            tracing::info!(
                "control: feature level {} → {} (bw={} Kbps, rtt={} us)",
                self.current_level as i8, new_level as i8,
                bw_kbps, rtt_us
            );
            self.current_level = new_level;
        }
        new_level
    }

    pub fn current_level(&self) -> FeatureLevel { self.current_level }

    pub fn current_features(&self) -> Vec<&str> {
        let mut features: Vec<&str> = Vec::new();
        for i in 0..self.current_level as i8 {
            features.push(FEATURE_NAMES[i]);
        }
        features
    }

    /// Calcola il livello massimo sostenibile
    fn compute_level(&self, bw_kbps: u32, rtt_us: u32) -> FeatureLevel {
        if      bw_kbps >= 50000u32 && rtt_us <= 5000u32  { FeatureLevel::L5All }
        else if bw_kbps >= 12000u32 && rtt_us <= 16000u32 { FeatureLevel::L4UsbHub }
        else if bw_kbps >= 8000u32  && rtt_us <= 16000u32 { FeatureLevel::L3Display }
        else if bw_kbps >= 2000u32  && rtt_us <= 10000u32 { FeatureLevel::L2Audio }
        else if bw_kbps >= 100u32   && rtt_us <= 25000u32 { FeatureLevel::L1Hid }
        else { FeatureLevel::L0None }
    }
}
