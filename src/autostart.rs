use anyhow::{Context, Result};
use winreg::enums::*;
use winreg::RegKey;

const RUN_PATH: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";
const VALUE_NAME: &str = "daylight";

pub fn is_enabled() -> bool {
    let hkcu = RegKey::predef(HKEY_CURRENT_USER);
    let Ok(key) = hkcu.open_subkey(RUN_PATH) else {
        return false;
    };
    key.get_value::<String, _>(VALUE_NAME).is_ok()
}

pub fn enable() -> Result<()> {
    let exe = std::env::current_exe().context("Failed to get current exe path")?;
    let hkcu = RegKey::predef(HKEY_CURRENT_USER);
    let key = hkcu
        .open_subkey_with_flags(RUN_PATH, KEY_SET_VALUE)
        .context("Failed to open Run registry key for writing")?;
    key.set_value(VALUE_NAME, &exe.to_string_lossy().as_ref())
        .context("Failed to write autostart registry value")?;
    Ok(())
}

pub fn disable() -> Result<()> {
    let hkcu = RegKey::predef(HKEY_CURRENT_USER);
    let key = hkcu
        .open_subkey_with_flags(RUN_PATH, KEY_SET_VALUE)
        .context("Failed to open Run registry key for writing")?;
    let _ = key.delete_value(VALUE_NAME);
    Ok(())
}
