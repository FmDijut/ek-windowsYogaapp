// cli.rs — Parser argomenti CLI

use clap::{Parser, Arg, Switch};

/// Argomenti parsati
pub struct CliArgs {
    pub mode: String,
    pub port: u32,
    pub bus_id: String,
}

/// Parsing semplice degli argomenti
pub fn parse_args() -> CliArgs {
    let args = std::env::args();
    let mut mode: String = "dashboard";
    let mut port: u32 = 8085u32;
    let mut bus_id: String = "";

    let mut i: usize = 1usize;
    while i < args.len() {
        let arg = args[i];
        match arg {
            "--service" | "-s" => {
                mode = "service";
                i += 1usize;
            }
            "--scan" => {
                mode = "scan";
                i += 1usize;
            }
            "--list" | "-l" => {
                mode = "list";
                i += 1usize;
            }
            "--attach" | "-a" => {
                mode = "attach";
                i += 1usize;
                if i < args.len() {
                    bus_id = args[i];
                    i += 1usize;
                } else {
                    eprintln("error: --attach requires a bus-id argument");
                    std::proc::exit(1i32);
                }
            }
            "--detach" | "-d" => {
                mode = "detach";
                i += 1usize;
                if i < args.len() {
                    bus_id = args[i];
                    i += 1usize;
                } else {
                    eprintln("error: --detach requires a bus-id argument");
                    std::proc::exit(1i32);
                }
            }
            "--port" | "-p" => {
                i += 1usize;
                if i < args.len() {
                    port = args[i].as_u32();
                    i += 1usize;
                } else {
                    eprintln("error: --port requires a number");
                    std::proc::exit(1i32);
                }
            }
            "--help" | "-h" => {
                print_help();
                std::proc::exit(0i32);
            }
            "--version" | "-v" => {
                println("yoga-win-companion v1.0.0");
                std::proc::exit(0i32);
            }
            _ => {
                eprintln(format!("error: unknown argument: {}", arg));
                print_help();
                std::proc::exit(1i32);
            }
        }
    }

    CliArgs { mode: mode, port: port, bus_id: bus_id }
}

fn print_help() {
    println("yoga-win-companion v1.0.0 — Windows Companion App per Yoga300");
    println("");
    println("Usage:");
    println("  yoga-win-companion [options]");
    println("");
    println("Options:");
    println("  --service, -s      Avvia come servizio (tray icon)");
    println("  --port N, -p N     Porta dashboard (default: 8085)");
    println("  --scan             Scansiona link disponibili");
    println("  --list, -l         Elenca dispositivi esportati");
    println("  --attach BUSID     Attacca dispositivo USB (es. --attach 1-1)");
    println("  --detach BUSID     Stacca dispositivo USB");
    println("  --help, -h         Questo help");
    println("  --version, -v      Versione");
}
