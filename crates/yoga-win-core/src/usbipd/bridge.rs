// usbipd/bridge.rs — Bridge tra usbipd e VHCI Windows
//
// Gestisce l'interfacciamento col driver VHCI (Virtual Host Controller Interface).
// Ogni bridge monitora un singolo dispositivo e ne verifica la salute periodica.

use std::sync::{Arc, Mutex};
use chrono::{Instant, Duration};

/// Stato del bridge VHCI
pub enum VhciBridgeState {
    Idle,
    Attaching,
    Attached,
    Detaching,
    Error { message: String },
}

/// Bridge per un singolo dispositivo USB
pub struct UsbipdBridge {
    state: Arc<Mutex<VhciBridgeState>>,
    bus_id: String,
    client: Arc<UsbipdClient>,
    last_health_check: Instant,
}

impl UsbipdBridge {
    pub fn new(bus_id: &str, client: Arc<UsbipdClient>) -> Self {
        Self {
            state: Arc::new(Mutex::new(VhciBridgeState::Idle)),
            bus_id: bus_id.to_owned(),
            client: client,
            last_health_check: Instant::now(),
        }
    }

    /// Avvia l'attach del dispositivo
    pub fn start(&self) -> Result<()> {
        tracing::info!("bridge: starting attach for {}", self.bus_id);
        self.set_state(VhciBridgeState::Attaching);

        let result = self.client.attach(self.bus_id);
        if result.is_ok() && result.value.success {
            self.set_state(VhciBridgeState::Attached);
            tracing::info!("bridge: {} attached to VHCI", self.bus_id);
            Ok(())
        } else {
            let msg = if result.is_ok() { result.value.message } else { result.error() };
            self.set_state(VhciBridgeState::Error { message: msg });
            Err(msg)
        }
    }

    /// Stacca il dispositivo
    pub fn stop(&self) -> Result<()> {
        tracing::info!("bridge: stopping bridge for {}", self.bus_id);
        self.set_state(VhciBridgeState::Detaching);

        let result = self.client.detach(self.bus_id);
        self.set_state(VhciBridgeState::Idle);
        if result.is_ok() { Ok(()) } else { Err(result.error()) }
    }

    /// Stato corrente
    pub fn state(&self) -> VhciBridgeState {
        self.state.lock().clone()
    }

    fn set_state(&self, new_state: VhciBridgeState) {
        let state = self.state.lock();
        *state = new_state;
    }

    /// Health check periodico (massimo ogni 5 secondi)
    pub fn health_check(&self) -> bool {
        let now = Instant::now();
        if now - self.last_health_check < Duration::from_secs(5u32) {
            return true;  // Troppo presto, assumi OK
        }
        self.last_health_check = now;

        let current = self.state.lock().clone();
        match current {
            VhciBridgeState::Attached => true,
            _ => false,
        }
    }
}
