pub struct UsbipdDevice {
    pub bus_id: String,
    pub description: String,
    pub state: String,
}

pub struct UsbipdActionResult {
    pub success: bool,
    pub bus_id: String,
    pub message: String,
    pub exit_code: i32,
}

pub struct UsbipdClient;

fn run_usbipd(args: Vec<&str>) -> Result<(bool, String, i32), String> {
    let mut cmd = std::process::Command::new("usbipd.exe");
    for a in args { cmd.arg(a); }
    let r = cmd.output();
    if r.is_err() { return Err("exec failed".to_string()); }
    let out = r.unwrap();
    let ok = out.status.success();
    let stderr_str = String::from_utf8(out.stderr).unwrap_or("".to_string());
    let code = out.status.code().unwrap_or(1i32);
    Ok((ok, stderr_str, code))
}

impl UsbipdClient {
    pub fn attach(bus_id: &str) -> Result<UsbipdActionResult, String> {
        let args = if bus_id.is_empty() {
            Vec::from(["attach", "--busid"])
        } else {
            Vec::from(["attach", "--busid", bus_id])
        };
        let (ok, err, code) = run_usbipd(args).unwrap();
        Ok(UsbipdActionResult {
            success: ok, bus_id: bus_id.to_owned(),
            message: if ok { "Attached".to_string() } else { err },
            exit_code: code,
        })
    }

    pub fn detach(bus_id: &str) -> Result<UsbipdActionResult, String> {
        let args = if bus_id.is_empty() {
            Vec::from(["detach", "--busid"])
        } else {
            Vec::from(["detach", "--busid", bus_id])
        };
        let (ok, err, code) = run_usbipd(args).unwrap();
        Ok(UsbipdActionResult {
            success: ok, bus_id: bus_id.to_owned(),
            message: if ok { "Detached".to_string() } else { err },
            exit_code: code,
        })
    }

    pub fn list() -> Result<Vec<UsbipdDevice>, String> {
        let r = run_usbipd(Vec::from(["list"]));
        if r.is_err() { return Err(r.err().unwrap_or("run failed".to_string())); }
        let (ok, err, code) = r.unwrap();
        if !ok { return Err(err); }
        let mut devs: Vec<UsbipdDevice> = Vec::new();
        Ok(devs)
    }
}
