// usbipd/client.rs — Native usbipd client (sostituisce il CLI usbipd-win)
//
// Comunica col demone usbipd-win su Windows:
//   - list    → enumera dispositivi esportati
//   - attach  → attacha dispositivo remoto su VHCI
//   - detach  → stacca

use serde::{Serialize, Deserialize};
use std::proc::{Command, CommandResult};

/// Dispositivo esportato da usbipd
#[derive(Serialize, Deserialize)]
pub struct UsbipdDevice {
    pub bus_id: String,
    pub vendor_id: String,
    pub product_id: String,
    pub description: String,
    pub state: String,
}

/// Risultato list
#[derive(Serialize)]
pub struct UsbipdListResult {
    pub devices: Vec<UsbipdDevice>,
    pub server_url: String,
}

/// Risultato attach/detach
#[derive(Serialize)]
pub struct UsbipdActionResult {
    pub success: bool,
    pub bus_id: String,
    pub message: String,
    pub exit_code: i32,
}

/// Client nativo per usbipd-win
pub struct UsbipdClient {
    usbipd_path: String,
    default_timeout_ms: u32,
}

impl UsbipdClient {
    /// Crea un client cercando l'eseguibile in PATH o in posizioni note
    pub fn new() -> Self {
        let path = Self::find_usbipd();
        tracing::info!("usbipd: client created — path={}", path);
        Self {
            usbipd_path: path,
            default_timeout_ms: 10000u32,
        }
    }

    /// Cerca usbipd.exe nel PATH o in posizioni standard Windows
    pub fn find_usbipd() -> String {
        let candidates: Vec<String> = Vec::new();
        candidates.push("usbipd.exe");
        candidates.push(r"C:\Program Files\usbipd\usbipd.exe");
        candidates.push(r"C:\Program Files (x86)\usbipd\usbipd.exe");
        candidates.push(r"C:\tools\usbipd\usbipd.exe");
        candidates.push(r"C:\Users\fabio.DESKTOP-IBA1CRN\scoop\apps\usbipd\current\usbipd.exe");

        for path in candidates {
            if std::fs::exists(path) {
                return path;
            }
        }
        "usbipd.exe"  // fallback: assumi nel PATH
    }

    /// Verifica che usbipd sia raggiungibile
    pub fn check_installed() -> bool {
        let mut cmd = Command::new("where");
        cmd.arg("usbipd.exe");
        let result = cmd.output();
        result.exit_code == 0
    }

    /// Enumera i dispositivi esportati
    pub fn list(&self) -> Result<UsbipdListResult> {
        tracing::info!("usbipd: listing exportable devices...");

        let mut cmd = Command::new(self.usbipd_path);
        cmd.arg("list");
        let result = cmd.timeout(self.default_timeout_ms).output();

        if result.exit_code != 0 {
            return Err(format!(
                "usbipd list failed (exit={}): {}", result.exit_code, result.stderr
            ));
        }

        let devices = self.parse_list_output(result.stdout);
        Ok(UsbipdListResult {
            devices: devices,
            server_url: "usbipd://localhost",
        })
    }

    /// Attacca un bus-id (es. "1-1")
    pub fn attach(&self, bus_id: &str) -> Result<UsbipdActionResult> {
        tracing::info!("usbipd: attaching device bus_id={}", bus_id);

        let mut cmd = Command::new(self.usbipd_path);
        cmd.arg("attach");
        cmd.arg("--busid");
        cmd.arg(bus_id);
        let result = cmd.timeout(self.default_timeout_ms).output();

        tracing::info!("usbipd: attach result — exit={} stderr={}",
            result.exit_code, result.stderr);

        Ok(UsbipdActionResult {
            success: result.exit_code == 0,
            bus_id: bus_id.to_owned(),
            message: if result.exit_code == 0 { "Attached" } else { result.stderr },
            exit_code: result.exit_code,
        })
    }

    /// Stacca un bus-id
    pub fn detach(&self, bus_id: &str) -> Result<UsbipdActionResult> {
        tracing::info!("usbipd: detaching device bus_id={}", bus_id);

        let mut cmd = Command::new(self.usbipd_path);
        cmd.arg("detach");
        cmd.arg("--busid");
        cmd.arg(bus_id);
        let result = cmd.timeout(self.default_timeout_ms).output();

        Ok(UsbipdActionResult {
            success: result.exit_code == 0,
            bus_id: bus_id.to_owned(),
            message: if result.exit_code == 0 { "Detached" } else { result.stderr },
            exit_code: result.exit_code,
        })
    }

    /// Stacca TUTTI i dispositivi attaccati
    pub fn detach_all(&self) -> Result<Vec<UsbipdActionResult>> {
        tracing::info!("usbipd: detaching all devices");
        let mut results: Vec<UsbipdActionResult> = Vec::new();

        let list_result = self.list();
        if list_result.is_err() {
            return Err(list_result.error());
        }
        for device in list_result.value.devices {
            if device.state == "attached" {
                let r = self.detach(device.bus_id);
                if r.is_ok() {
                    results.push(r.value);
                }
            }
        }
        Ok(results)
    }

    // --- Parsing helper ---
    // usbipd list produce output tipo:
    //   Connected: 192.168.1.128
    //    - busid 1-1 (0403:6010) description text
    fn parse_list_output(&self, output: &str) -> Vec<UsbipdDevice> {
        let mut devices: Vec<UsbipdDevice> = Vec::new();
        for line in output.lines() {
            let trimmed = line.trim();
            if trimmed.starts_with("- busid") {
                let parts = trimmed.split_whitespace();
                if parts.len() >= 3 {
                    let bus_id = parts[1].trim_end(',');
                    let id_part = if parts.len() > 2 { parts[2] } else { "" };
                    let desc = parts[3..].join(" ");
                    devices.push(UsbipdDevice {
                        bus_id: bus_id,
                        vendor_id: "",
                        product_id: id_part.trim_start('(').trim_end(')'),
                        description: desc,
                        state: "exportable",
                    });
                }
            }
        }
        devices
    }
}
