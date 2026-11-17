use crate::process::run;
use serde_json::{json, Value};

const BYTES_PER_GB: u64 = 1024 * 1024 * 1024;

#[derive(Debug, Default, PartialEq, Eq)]
pub struct Hardware {
    pub os_version: Option<String>,
    pub chip: Option<String>,
    pub ram_gb: Option<i32>,
}

impl Hardware {
    pub fn info(&self) -> Value {
        json!({ "arch": std::env::consts::ARCH })
    }
}

pub fn parse_os_version(output: &str) -> Option<String> {
    let version = output.trim();
    (!version.is_empty()).then(|| format!("macOS {version}"))
}

pub fn parse_chip(output: &str) -> Option<String> {
    let chip = output.trim();
    (!chip.is_empty()).then(|| chip.to_string())
}

pub fn parse_ram_gb(output: &str) -> Option<i32> {
    let bytes: u64 = output.trim().parse().ok()?;
    i32::try_from(bytes / BYTES_PER_GB).ok()
}

pub fn detect() -> Hardware {
    Hardware {
        os_version: run("sw_vers", &["-productVersion"]).and_then(|o| parse_os_version(&o)),
        chip: run("sysctl", &["-n", "machdep.cpu.brand_string"]).and_then(|o| parse_chip(&o)),
        ram_gb: run("sysctl", &["-n", "hw.memsize"]).and_then(|o| parse_ram_gb(&o)),
    }
}
