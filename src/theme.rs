use anyhow::{Context, Result};
use winreg::enums::*;
use winreg::RegKey;

const PERSONALIZE_PATH: &str = r"Software\Microsoft\Windows\CurrentVersion\Themes\Personalize";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Theme {
    Light,
    Dark,
}

impl Theme {
    pub fn label(self) -> &'static str {
        match self {
            Theme::Light => "Light",
            Theme::Dark => "Dark",
        }
    }

    pub fn opposite(self) -> Theme {
        match self {
            Theme::Light => Theme::Dark,
            Theme::Dark => Theme::Light,
        }
    }
}

impl std::fmt::Display for Theme {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.label())
    }
}

pub fn get_current_theme() -> Result<Theme> {
    let hkcu = RegKey::predef(HKEY_CURRENT_USER);
    let key = hkcu
        .open_subkey(PERSONALIZE_PATH)
        .context("Failed to open Personalize registry key")?;
    let val: u32 = key
        .get_value("AppsUseLightTheme")
        .context("Failed to read AppsUseLightTheme")?;
    Ok(if val == 0 { Theme::Dark } else { Theme::Light })
}

pub fn set_theme(theme: Theme) -> Result<()> {
    let value: u32 = match theme {
        Theme::Light => 1,
        Theme::Dark => 0,
    };

    let hkcu = RegKey::predef(HKEY_CURRENT_USER);
    let key = hkcu
        .open_subkey_with_flags(PERSONALIZE_PATH, KEY_SET_VALUE)
        .context("Failed to open Personalize registry key for writing")?;

    key.set_value("AppsUseLightTheme", &value)
        .context("Failed to write AppsUseLightTheme")?;
    key.set_value("SystemUsesLightTheme", &value)
        .context("Failed to write SystemUsesLightTheme")?;

    broadcast_theme_change();
    Ok(())
}

fn broadcast_theme_change() {
    use windows_sys::Win32::UI::WindowsAndMessaging::*;

    let param: Vec<u16> = "ImmersiveColorSet"
        .encode_utf16()
        .chain(std::iter::once(0))
        .collect();

    unsafe {
        let mut _result: usize = 0;
        SendMessageTimeoutW(
            0xFFFF as *mut std::ffi::c_void, // HWND_BROADCAST
            WM_SETTINGCHANGE,
            0,
            param.as_ptr() as isize,
            SMTO_ABORTIFHUNG,
            2000,
            &mut _result,
        );
    }
}
