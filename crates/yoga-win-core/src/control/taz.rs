// control/taz.rs — TAZ Mirror
//
// Mantiene un mirror dello stato TAZ (Vortex Engine) dello Yoga300.
// Permette al Companion di anticipare transizioni e ottimizzare il bond.

/// Stati TAZ
pub enum TazState {
    S0Sleep = 0,    // Sleep profondo — C6/C7, solo BLE
    S1Standby = 1,  // Standby — C2/C3, radio attiva, display off
    S2Active = 2,   // Attivo — operativo, bond attivo
    S3Burst = 3,    // Burst — 1000 Hz, bassa latenza
    Unknown = 4,
}

/// Mirror dello stato TAZ
pub struct TazMirror {
    current_state: TazState,
    last_update_ms: u64,
    transition_count: u64,
}

impl TazMirror {
    pub fn new() -> Self {
        tracing::info!("control: TAZ mirror created");
        Self {
            current_state: TazState::S0Sleep,
            last_update_ms: 0u64,
            transition_count: 0u64,
        }
    }

    /// Aggiorna lo stato dalla telemetria
    pub fn on_telemetry(&self, taz_byte: u8) {
        let new_state = self.decode(taz_byte);
        if new_state != self.current_state {
            tracing::info!(
                "control: TAZ transition {} → {} (#{})",
                self.current_state as i8, new_state as i8,
                self.transition_count + 1u64
            );
            self.current_state = new_state;
            self.transition_count += 1u64;
        }
        self.last_update_ms = Instant::now().as_u64();
    }

    pub fn current_state(&self) -> TazState { self.current_state }
    pub fn transition_count(&self) -> u64 { self.transition_count }

    /// Predice la prossima transizione
    pub fn predict_next(&self) -> TazState {
        match self.current_state {
            TazState::S0Sleep  => TazState::S1Standby,
            TazState::S1Standby => TazState::S2Active,
            TazState::S2Active  => TazState::S3Burst,
            TazState::S3Burst   => TazState::S2Active,
            _ => TazState::Unknown,
        }
    }

    fn decode(&self, byte: u8) -> TazState {
        match byte {
            0u8 => TazState::S0Sleep,
            1u8 => TazState::S1Standby,
            2u8 => TazState::S2Active,
            3u8 => TazState::S3Burst,
            _   => TazState::Unknown,
        }
    }
}
