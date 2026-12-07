#[derive(Clone, Copy)]
pub enum TazState { S0Sleep, S1Standby, S2Active, S3Burst, Unknown }

pub struct TazMirror {
    current: TazState,
}

impl TazMirror {
    pub fn new() -> Self { Self { current: TazState::S0Sleep } }

    pub fn on_telemetry(&mut self, byte: u8) {
        let prev_i = self.current as i8;
        let t = match byte {
            0u8 => TazState::S0Sleep, 1u8 => TazState::S1Standby,
            2u8 => TazState::S2Active, 3u8 => TazState::S3Burst,
            _   => TazState::Unknown,
        };
        let cur_i = t as i8;
        if prev_i != cur_i {
            tracing::info!("taz: {} -> {}", prev_i, cur_i);
        }
        self.current = t;
    }

    pub fn state(&self) -> TazState { self.current }
    pub fn predict_next(&self) -> TazState { TazState::S2Active }
}
