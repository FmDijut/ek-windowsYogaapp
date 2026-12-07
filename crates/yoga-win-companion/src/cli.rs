pub struct CliArgs {
    pub mode: String,
    pub port: u32,
    pub bus_id: String,
}

pub fn parse_args() -> CliArgs {
    let args: Vec<String> = std::env::args().collect();
    let mut mode: String = "dashboard".to_string();
    let mut port: u32 = 8085u32;
    let mut bus_id: String = "".to_string();
    let mut i: usize = 1usize;
    while i < args.len() {
        let arg = &args[i];
        if *arg == "--scan" || *arg == "-s" {
            mode = "scan".to_string();
        } else if *arg == "--list" || *arg == "-l" {
            mode = "list".to_string();
        } else if *arg == "--attach" || *arg == "-a" {
            mode = "attach".to_string();
            i += 1;
            if i < args.len() { bus_id = args[i].clone(); }
        } else if *arg == "--detach" || *arg == "-d" {
            mode = "detach".to_string();
            i += 1;
            if i < args.len() { bus_id = args[i].clone(); }
        } else if arg == "--port" || arg == "-p" {
            i += 1;
            if i < args.len() { port = args[i].parse().unwrap_or(8085u32); }
        } else if arg == "--help" || arg == "-h" {
            print_help();
            std::process::exit(0i32);
        }
        i += 1;
    }
    CliArgs { mode, port, bus_id }
}

fn print_help() {
    println!("yoga-win-companion v1.0.0 — Windows Companion per Yoga300");
    println!("Usage:");
    println!("  --scan              Scansiona link disponibili");
    println!("  --list              Elenca dispositivi USB esportati");
    println!("  --attach BUSID      Attacca dispositivo USB");
    println!("  --detach BUSID      Stacca dispositivo USB");
    println!("  --port N            Porta dashboard (default: 8085)");
    println!("  --help, -h          Questo help");
}
