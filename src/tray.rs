use crate::theme::Theme;
use anyhow::Result;
use tray_icon::menu::{CheckMenuItem, Menu, MenuEvent, MenuItem, PredefinedMenuItem};
use tray_icon::{Icon, TrayIcon, TrayIconBuilder};

pub struct Tray {
    _icon: TrayIcon,
    pub toggle_item: MenuItem,
    pub auto_item: CheckMenuItem,
    pub autostart_item: CheckMenuItem,
    pub quit_item: MenuItem,
    pub mode_item: MenuItem,
}

impl Tray {
    pub fn new(theme: Theme, auto: bool, next_info: &str) -> Result<Self> {
        let (toggle_item, auto_item, autostart_item, quit_item, mode_item, menu) =
            build_menu(theme, auto);

        let icon = icon_for_theme(theme);
        let tooltip = format!("daylight — {} mode | {}", theme.label(), next_info);

        let tray = TrayIconBuilder::new()
            .with_icon(icon)
            .with_tooltip(&tooltip)
            .with_menu(Box::new(menu))
            .build()
            .map_err(|e| anyhow::anyhow!("Failed to create tray icon: {}", e))?;

        Ok(Tray {
            _icon: tray,
            toggle_item,
            auto_item,
            autostart_item,
            quit_item,
            mode_item,
        })
    }

    pub fn update(&mut self, theme: Theme, auto: bool, next_info: &str) -> Result<()> {
        let (toggle_item, auto_item, autostart_item, quit_item, mode_item, menu) =
            build_menu(theme, auto);

        self.toggle_item = toggle_item;
        self.auto_item = auto_item;
        self.autostart_item = autostart_item;
        self.quit_item = quit_item;
        self.mode_item = mode_item;

        let icon = icon_for_theme(theme);
        let tooltip = format!("daylight — {} mode | {}", theme.label(), next_info);

        self._icon
            .set_icon(Some(icon))
            .map_err(|e| anyhow::anyhow!("Failed to set icon: {}", e))?;
        self._icon
            .set_tooltip(Some(&tooltip))
            .map_err(|e| anyhow::anyhow!("Failed to set tooltip: {}", e))?;
        self._icon.set_menu(Some(Box::new(menu)));

        Ok(())
    }

    pub fn try_recv_menu_event(&self) -> Option<tray_icon::menu::MenuEvent> {
        MenuEvent::receiver().try_recv().ok()
    }
}

fn build_menu(
    theme: Theme,
    auto: bool,
) -> (MenuItem, CheckMenuItem, CheckMenuItem, MenuItem, MenuItem, Menu) {
    let mode_label = format!("Mode: {}", theme.label());
    let mode_item = MenuItem::new(&mode_label, false, None);

    let toggle_label = format!("Switch to {}", theme.opposite().label());
    let toggle_item = MenuItem::new(&toggle_label, true, None);

    let auto_item = CheckMenuItem::new("Automatic", true, auto, None);

    let autostart_enabled = crate::autostart::is_enabled();
    let autostart_item = CheckMenuItem::new("Start with Windows", true, autostart_enabled, None);

    let quit_item = MenuItem::new("Quit", true, None);

    let menu = Menu::new();
    let _ = menu.append_items(&[
        &mode_item,
        &PredefinedMenuItem::separator(),
        &toggle_item,
        &auto_item,
        &autostart_item,
        &PredefinedMenuItem::separator(),
        &quit_item,
    ]);

    (toggle_item, auto_item, autostart_item, quit_item, mode_item, menu)
}

/// Generate a simple 16x16 RGBA icon.
fn icon_for_theme(theme: Theme) -> Icon {
    let size: u32 = 16;
    let mut rgba = Vec::with_capacity((size * size * 4) as usize);

    let (r, g, b) = match theme {
        Theme::Light => (255u8, 200u8, 50u8), // warm yellow (sun)
        Theme::Dark => (100u8, 100u8, 180u8), // cool blue-purple (moon)
    };

    // Draw a filled circle on transparent background
    let center = size as f32 / 2.0;
    let radius = center - 1.0;

    for y in 0..size {
        for x in 0..size {
            let dx = x as f32 - center + 0.5;
            let dy = y as f32 - center + 0.5;
            let dist = (dx * dx + dy * dy).sqrt();

            if dist <= radius {
                rgba.extend_from_slice(&[r, g, b, 255]);
            } else {
                rgba.extend_from_slice(&[0, 0, 0, 0]);
            }
        }
    }

    Icon::from_rgba(rgba, size, size).expect("Failed to create icon")
}
