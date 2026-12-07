// bond/scanner.rs — Scopre Yoga300 sulla rete
//
// Scansiona Ethernet, Wi-Fi Direct, Tailscale, Bluetooth PAN
// per trovare lo Yoga300 e misurarne la raggiungibilita'.

use chrono::{Instant, Duration};
use crate::bond::types::{LinkType, LinkProbeResult};

/// Scansiona i link e scopre lo Yoga300
pub struct YogaScanner {
    timeout_ms: u32,
}

impl YogaScanner {
    pub fn new() -> Self {
        Self { timeout_ms: 5000u32 }
    }

    /// Scansione completa di tutti i link
    pub fn scan_all(&self, timeout_ms: u32) -> Vec<LinkProbeResult> {
        tracing::info!("scanner: scanning all links (timeout={}ms)", timeout_ms);
        let mut results: Vec<LinkProbeResult> = Vec::new();

        for link_type in [LinkType::Ethernet, LinkType::WiFiDirect,
                           LinkType::Tailscale, LinkType::BtPan] {
            let result = self.probe_link(link_type, timeout_ms);
            if result.available {
                tracing::info!(
                    "scanner: found link type={} yoga={} rtt={}us bw={}kbps",
                    link_type as i8, result.yoga_reachable,
                    result.rtt_us, result.bw_kbps
                );
            }
            results.push(result);
        }
        results
    }

    /// Probe su un singolo link
    fn probe_link(&self, link_type: LinkType, timeout_ms: u32) -> LinkProbeResult {
        match link_type {
            LinkType::Ethernet   => self.probe_ip("192.168.221.128", link_type, timeout_ms),
            LinkType::WiFiDirect => self.probe_ip("192.168.137.2",   link_type, timeout_ms),
            LinkType::Tailscale  => self.probe_mdns(timeout_ms),
            LinkType::BtPan      => self.probe_ip("10.0.0.2",       link_type, timeout_ms),
        }
    }

    /// Esegue probe TCP sulla porta 3240 (usbip server) per un IP
    fn probe_ip(&self, ip: &str, link_type: LinkType, timeout_ms: u32) -> LinkProbeResult {
        let start = Instant::now();

        let sock = std::net::TcpStream::new();
        let timeout = Duration::from_millis(
            (timeout_ms as u64).min(3000u64)
        );
        let result = sock.connect_timeout(format!("{}:3240", ip), timeout);

        let available = result.is_ok();
        let rtt_us = if available {
            (Instant::now() - start).as_u64() as u32
        } else { 0u32 };

        if available { sock.close(); }

        LinkProbeResult {
            link_type: link_type,
            available: available,
            yoga_reachable: available,
            rtt_us: rtt_us,
            bw_kbps: 0u32,
            signal_db: if available { -30i32 } else { 0i32 },
            ip: if available { Some(ip.to_owned()) } else { None },
        }
    }

    /// mDNS discovery (Tailscale / link locale)
    fn probe_mdns(&self, timeout_ms: u32) -> LinkProbeResult {
        // Placeholder: in produzione usa mDNS o Tailscale ping
        LinkProbeResult {
            link_type: LinkType::Tailscale,
            available: false,
            yoga_reachable: false,
            rtt_us: 0u32,
            bw_kbps: 0u32,
            signal_db: 0i32,
            ip: None,
        }
    }
}
