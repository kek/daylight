# CLAUDE.md — Guidance for Claude Code

## VCS
This repo uses **Jujutsu (jj)** as its version control system (with Git as the backing store).
- Prefer `jj` commands over `git` for commits, branches, and history.
- The main branch is `main`.

## Build / Test / Lint
```
cargo build              # debug build
cargo build --release    # release build (optimized, stripped, ~600KB)
cargo run                # run (launches tray app, no console)
```

## Architecture

Single-threaded Win32 tray app that auto-switches Windows light/dark mode at sunrise/sunset.

### Module layout
- `src/main.rs` — Entry point, `#![windows_subsystem = "windows"]`, Win32 message loop, timer dispatch
- `src/app.rs` — App state machine: coordinates theme, scheduler, tray, manual overrides
- `src/config.rs` — TOML config at `%APPDATA%\daylight\config.toml` (lat/lon, offsets)
- `src/theme.rs` — Registry read/write (`AppsUseLightTheme`, `SystemUsesLightTheme`) + `WM_SETTINGCHANGE` broadcast
- `src/scheduler.rs` — Sunrise/sunset via `sunrise` crate (`SolarDay` API), next-event timing
- `src/tray.rs` — System tray icon (generated RGBA circles), context menu via `tray-icon`/`muda`

### Key design decisions
- Icons generated programmatically (no .ico files) — yellow circle for light, blue circle for dark
- Two timers: switch timer (fires at exact sunrise/sunset) + housekeeping (every 60s)
- Override state: Auto | ManualLight | ManualDark — manual clears at midnight
- Uses `windows-sys` 0.60 where HWND = `*mut c_void` (not isize)

## Conventions
- Rust 2024 edition
- `anyhow` for error handling throughout
- No async runtime — pure Win32 message loop
