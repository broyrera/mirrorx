use std::process::Command;

use crate::error::{MirrorError, Result};

pub fn reverse(port: u16) -> Result<()> {
    let arg = format!("tcp:{port}");
    let out = Command::new("adb")
        .args(["reverse", &arg, &arg])
        .output()
        .map_err(|e| MirrorError::Adb(format!("spawn adb: {e}")))?;
    if !out.status.success() {
        return Err(MirrorError::Adb(format!(
            "adb reverse {arg} {arg} failed: {}",
            String::from_utf8_lossy(&out.stderr).trim()
        )));
    }
    tracing::info!(port, "adb reverse established");
    Ok(())
}

pub fn remove_reverse(port: u16) {
    let arg = format!("tcp:{port}");
    let _ = Command::new("adb").args(["reverse", "--remove", &arg]).status();
}
