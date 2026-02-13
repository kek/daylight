#![windows_subsystem = "windows"]

mod app;
mod autostart;
mod config;
mod scheduler;
mod theme;
mod tray;

use app::App;
use std::ptr::null_mut;
use windows_sys::Win32::UI::WindowsAndMessaging::*;

const SWITCH_TIMER_ID: usize = 1;
const HOUSEKEEPING_TIMER_ID: usize = 2;
const HOUSEKEEPING_INTERVAL_MS: u32 = 60_000;

fn main() {
    if let Err(e) = run() {
        show_error(&format!("daylight error: {:#}", e));
    }
}

fn run() -> anyhow::Result<()> {
    let mut app = App::new()?;

    // Set the switch timer for the next sunrise/sunset event
    set_switch_timer(app.next_switch_ms);

    // Set the housekeeping timer (every 60s)
    unsafe {
        SetTimer(null_mut(), HOUSEKEEPING_TIMER_ID, HOUSEKEEPING_INTERVAL_MS, None);
    }

    // Win32 message loop
    unsafe {
        let mut msg: MSG = std::mem::zeroed();
        loop {
            let ret = GetMessageW(&mut msg, null_mut(), 0, 0);
            if ret <= 0 {
                break;
            }

            // Handle timer messages
            if msg.message == WM_TIMER {
                let timer_id = msg.wParam;
                if timer_id == SWITCH_TIMER_ID {
                    if let Err(e) = app.on_switch_timer() {
                        eprintln!("Switch timer error: {:#}", e);
                    }
                    set_switch_timer(app.next_switch_ms);
                } else if timer_id == HOUSEKEEPING_TIMER_ID {
                    if let Err(e) = app.on_housekeeping() {
                        eprintln!("Housekeeping error: {:#}", e);
                    }
                }
            }

            // Handle tray menu events
            if let Some(event) = app.tray.try_recv_menu_event() {
                if event.id() == app.tray.quit_item.id() {
                    PostQuitMessage(0);
                } else if event.id() == app.tray.toggle_item.id() {
                    if let Err(e) = app.on_toggle() {
                        eprintln!("Toggle error: {:#}", e);
                    }
                } else if event.id() == app.tray.auto_item.id() {
                    if let Err(e) = app.on_auto_toggle() {
                        eprintln!("Auto toggle error: {:#}", e);
                    }
                } else if event.id() == app.tray.autostart_item.id() {
                    if let Err(e) = app.on_autostart_toggle() {
                        eprintln!("Autostart toggle error: {:#}", e);
                    }
                }
            }

            TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }

        KillTimer(null_mut(), SWITCH_TIMER_ID);
        KillTimer(null_mut(), HOUSEKEEPING_TIMER_ID);
    }

    Ok(())
}

fn set_switch_timer(ms: u32) {
    unsafe {
        KillTimer(null_mut(), SWITCH_TIMER_ID);
        SetTimer(null_mut(), SWITCH_TIMER_ID, ms, None);
    }
}

fn show_error(msg: &str) {
    let wide_msg: Vec<u16> = msg.encode_utf16().chain(std::iter::once(0)).collect();
    let wide_title: Vec<u16> = "daylight".encode_utf16().chain(std::iter::once(0)).collect();

    unsafe {
        MessageBoxW(
            null_mut(),
            wide_msg.as_ptr(),
            wide_title.as_ptr(),
            MB_OK | MB_ICONERROR,
        );
    }
}
