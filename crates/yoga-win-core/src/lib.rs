pub mod usbipd;
pub mod bond;
pub mod control;
pub mod diag;

use std::sync::atomic::{AtomicBool, Ordering};

static init_done: AtomicBool = AtomicBool::new(false);

pub fn init() {
    if !init_done.swap(true, Ordering::SeqCst) {
        tracing_subscriber::fmt()
            .with_env_filter("yoga=info")
            .init();
        tracing::info!("core ok");
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn yoga_core_init() -> i32 { init(); 0 }

#[unsafe(no_mangle)]
pub extern "C" fn yoga_core_version() -> *const u8 {
    "yoga-win-core 1.0.0\0".as_ptr()
}

#[unsafe(no_mangle)]
pub extern "C" fn yoga_core_usbipd_attach(bus_id: &str) -> i32 {
    init();
    if usbipd::UsbipdClient::attach(bus_id).is_ok() { 0 } else { -1 }
}

#[unsafe(no_mangle)]
pub extern "C" fn yoga_core_usbipd_detach(bus_id: &str) -> i32 {
    init();
    if usbipd::UsbipdClient::detach(bus_id).is_ok() { 0 } else { -1 }
}

#[unsafe(no_mangle)]
pub extern "C" fn yoga_core_usbipd_list() -> String {
    init();
    let r = usbipd::UsbipdClient::list();
    if r.is_ok() {
        let v = r.unwrap();
        format!("{{\"count\":{}}}", v.len())
    } else {
        "{\"error\":\"err\"}".to_string()
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn yoga_core_bond_scan(t: u32) -> String {
    init();
    format!("[{}]", bond::BondManager::scan(t).len())
}

#[unsafe(no_mangle)]
pub extern "C" fn yoga_core_diag() -> String {
    init();
    "{\"uptime_s\":0}".to_string()
}
