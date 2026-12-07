#[derive(Clone, Copy)]
pub enum LinkType { Ethernet, WiFiDirect, Tailscale, BtPan }

#[derive(Clone, Copy)]
pub enum BondState { Idle, Scanning, Active, Failed }

pub struct LinkProbeResult {
    pub link_type: LinkType,
    pub available: bool,
    pub yoga_reachable: bool,
    pub rtt_us: u32,
    pub bw_kbps: u32,
    pub signal_db: i32,
    pub ip: Option<String>,
}

pub struct BondSession {
    pub id: u64,
    pub device_id: String,
    pub state: BondState,
    pub ips: Vec<String>,
}
