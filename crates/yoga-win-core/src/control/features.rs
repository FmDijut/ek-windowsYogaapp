#[derive(Clone, Copy)]
pub enum FeatureLevel { L0None, L1Hid, L2Audio, L3Display, L4UsbHub, L5All }

pub struct FeatureManager {
    level: FeatureLevel,
}

impl FeatureManager {
    pub fn new() -> Self { Self { level: FeatureLevel::L0None } }

    pub fn update(&mut self, bw: u32) {
        let prev = self.level as i8;
        self.level = if bw >= 50000 { FeatureLevel::L5All }
        else if bw >= 12000 { FeatureLevel::L4UsbHub }
        else if bw >= 8000  { FeatureLevel::L3Display }
        else if bw >= 2000  { FeatureLevel::L2Audio }
        else if bw >= 100   { FeatureLevel::L1Hid }
        else { FeatureLevel::L0None };
        let cur = self.level as i8;
        if prev != cur { tracing::info!("feat: {} -> {}", prev, cur); }
    }

    pub fn level(&self) -> FeatureLevel { self.level }
}
