use crate::config::Config;
use crate::scheduler::{self, DaySchedule, NextEvent};
use crate::theme::{self, Theme};
use crate::tray::Tray;
use anyhow::Result;
use chrono::{Local, NaiveDate};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OverrideState {
    Auto,
    ManualLight,
    ManualDark,
}

pub struct App {
    pub config: Config,
    pub schedule: DaySchedule,
    pub current_theme: Theme,
    pub override_state: OverrideState,
    pub tray: Tray,
    pub last_date: NaiveDate,
    pub next_switch_ms: u32,
}

impl App {
    pub fn new() -> Result<Self> {
        let (config, first_run) = crate::config::load_or_create()?;
        let schedule = scheduler::calculate_today(&config)?;
        let desired = scheduler::current_theme(&schedule);

        // Read actual theme and correct if needed
        let actual = theme::get_current_theme().unwrap_or(Theme::Light);
        if actual != desired {
            theme::set_theme(desired)?;
        }

        let next = scheduler::next_event(&schedule);
        let next_info = format_next_info(&next);
        let tray = Tray::new(desired, true, &next_info)?;

        if first_run {
            // Could show a notification here, but tray-icon doesn't support balloons.
            // The tooltip will indicate it's running.
        }

        Ok(App {
            config,
            schedule,
            current_theme: desired,
            override_state: OverrideState::Auto,
            tray,
            last_date: Local::now().date_naive(),
            next_switch_ms: next.ms_until,
        })
    }

    /// Called when the switch timer fires (sunrise or sunset reached).
    pub fn on_switch_timer(&mut self) -> Result<()> {
        if self.override_state != OverrideState::Auto {
            // Manual override active; recalculate but don't switch
            self.recalculate()?;
            return Ok(());
        }

        let next = scheduler::next_event(&self.schedule);
        // The event that just fired means we should now be in the *current* theme
        let desired = scheduler::current_theme(&self.schedule);
        self.apply_theme(desired)?;
        self.next_switch_ms = next.ms_until;
        self.refresh_tray()?;
        Ok(())
    }

    /// Called every 60s for housekeeping.
    pub fn on_housekeeping(&mut self) -> Result<()> {
        let today = Local::now().date_naive();

        // Date rollover: recalculate schedule, clear midnight overrides
        if today != self.last_date {
            self.last_date = today;
            self.override_state = OverrideState::Auto;
            self.recalculate()?;
        }

        // Refresh next-event timing
        let next = scheduler::next_event(&self.schedule);
        self.next_switch_ms = next.ms_until;

        // In auto mode, ensure theme is correct (handles edge cases)
        if self.override_state == OverrideState::Auto {
            let desired = scheduler::current_theme(&self.schedule);
            if desired != self.current_theme {
                self.apply_theme(desired)?;
            }
        }

        self.refresh_tray()?;
        Ok(())
    }

    /// User clicked "Switch to Light/Dark" in the menu.
    pub fn on_toggle(&mut self) -> Result<()> {
        let new_theme = self.current_theme.opposite();
        self.override_state = match new_theme {
            Theme::Light => OverrideState::ManualLight,
            Theme::Dark => OverrideState::ManualDark,
        };
        self.apply_theme(new_theme)?;
        self.refresh_tray()?;
        Ok(())
    }

    /// User clicked "Start with Windows" in the menu.
    pub fn on_autostart_toggle(&mut self) -> Result<()> {
        if crate::autostart::is_enabled() {
            crate::autostart::disable()?;
        } else {
            crate::autostart::enable()?;
        }
        self.refresh_tray()?;
        Ok(())
    }

    /// User clicked "Automatic" in the menu.
    pub fn on_auto_toggle(&mut self) -> Result<()> {
        if self.override_state == OverrideState::Auto {
            // Already auto, nothing to do
            return Ok(());
        }

        self.override_state = OverrideState::Auto;
        let desired = scheduler::current_theme(&self.schedule);
        self.apply_theme(desired)?;
        self.refresh_tray()?;
        Ok(())
    }

    fn apply_theme(&mut self, theme: Theme) -> Result<()> {
        if theme != self.current_theme {
            theme::set_theme(theme)?;
            self.current_theme = theme;
        }
        Ok(())
    }

    fn recalculate(&mut self) -> Result<()> {
        self.schedule = scheduler::calculate_today(&self.config)?;
        let next = scheduler::next_event(&self.schedule);
        self.next_switch_ms = next.ms_until;
        Ok(())
    }

    fn refresh_tray(&mut self) -> Result<()> {
        let next = scheduler::next_event(&self.schedule);
        let next_info = format_next_info(&next);
        let is_auto = self.override_state == OverrideState::Auto;
        self.tray.update(self.current_theme, is_auto, &next_info)?;
        Ok(())
    }
}

fn format_next_info(next: &NextEvent) -> String {
    format!(
        "Next: {} at {} (in {})",
        next.theme.label(),
        next.at.format("%H:%M"),
        scheduler::format_duration(next.ms_until)
    )
}
