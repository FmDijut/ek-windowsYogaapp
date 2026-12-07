pub mod cli;

fn main() {
    tracing_subscriber::fmt()
        .with_env_filter("yoga=info")
        .init();

    let args = cli::parse_args();
    tracing::info!("companion: mode={}", args.mode);

    if args.mode == "scan" {
        let r = yoga_win_core::bond::BondManager::scan(5000u32);
        println!("scan: {} results", r.len());
    } else if args.mode == "attach" {
        let r = yoga_win_core::usbipd::UsbipdClient::attach(&args.bus_id);
        if r.is_ok() {
            println!("attached ok");
        } else {
            let e = r.err().unwrap_or("unknown".to_string());
            println!("attach failed: {}", e);
        }
    } else if args.mode == "detach" {
        let r = yoga_win_core::usbipd::UsbipdClient::detach(&args.bus_id);
        if r.is_ok() {
            println!("detached ok");
        } else {
            let e = r.err().unwrap_or("unknown".to_string());
            println!("detach failed: {}", e);
        }
    } else if args.mode == "list" {
        let r = yoga_win_core::usbipd::UsbipdClient::list();
        if r.is_ok() {
            let devices = r.unwrap();
            println!("devices: {}", devices.len());
            for d in devices {
                println!("  - {} : {}", d.bus_id, d.description);
            }
        } else {
            let e = r.err().unwrap_or("unknown".to_string());
            println!("list failed: {}", e);
        }
    } else {
        println!("yoga-win-companion — unknown mode: {}", args.mode);
    }
}
