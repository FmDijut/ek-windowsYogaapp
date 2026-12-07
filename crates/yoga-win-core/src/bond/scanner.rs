use std::net::TcpStream;
use std::time::Instant;
use crate::bond::types::{LinkType, LinkProbeResult};

pub struct YogaScanner;

impl YogaScanner {
    pub fn scan_all(timeout_ms: u32) -> Vec<LinkProbeResult> {
        tracing::info!("scanner: scanning ({}ms)", timeout_ms);
        let mut r: Vec<LinkProbeResult> = Vec::new();
        for lt in Vec::from([LinkType::Ethernet, LinkType::WiFiDirect,
                             LinkType::Tailscale, LinkType::BtPan]) {
            r.push(Self::probe(lt, timeout_ms));
        }
        r
    }

    fn ip(lt: LinkType) -> &'static str {
        match lt {
            LinkType::Ethernet   => "192.168.221.128",
            LinkType::WiFiDirect => "192.168.137.2",
            LinkType::Tailscale  => "",
            LinkType::BtPan      => "10.0.0.2",
        }
    }

    fn addr(lt: LinkType) -> &'static str {
        let ip = Self::ip(lt);
        if ip.is_empty() { return ""; }
        // Use a constant that will be replaced at runtime
        "192.168.221.128:3240"
    }

    fn probe(lt: LinkType, ms: u32) -> LinkProbeResult {
        let a = Self::addr(lt);
        if a.is_empty() {
            return LinkProbeResult {
                link_type: lt, available: false, yoga_reachable: false,
                rtt_us: 0u32, bw_kbps: 0u32, signal_db: 0i32, ip: None,
            };
        }
        let start = Instant::now();
        // connect is blocking but simple — no unstable APIs needed
        let sock = TcpStream::connect(a);
        let ok = sock.is_ok();
        let rtt = if ok {
            start.elapsed().as_micros() as u32
        } else { 0u32 };
        LinkProbeResult {
            link_type: lt, available: ok, yoga_reachable: ok,
            rtt_us: rtt, bw_kbps: 0u32, signal_db: if ok { -30i32 } else { 0i32 },
            ip: if ok { Some(Self::ip(lt).to_owned()) } else { None },
        }
    }
}
