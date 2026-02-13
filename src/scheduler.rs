use crate::config::Config;
use crate::theme::Theme;
use anyhow::{Context, Result};
use chrono::{DateTime, Local, NaiveTime, TimeDelta, Utc};
use sunrise::{Coordinates, SolarDay, SolarEvent};

#[derive(Debug)]
pub struct DaySchedule {
    pub sunrise: NaiveTime,
    pub sunset: NaiveTime,
}

#[derive(Debug)]
pub struct NextEvent {
    pub theme: Theme,
    pub at: NaiveTime,
    pub ms_until: u32,
}

/// Calculate sunrise/sunset for today at the configured location.
pub fn calculate_today(config: &Config) -> Result<DaySchedule> {
    let today = Local::now().date_naive();
    let coord = Coordinates::new(config.latitude, config.longitude)
        .context("Invalid coordinates (latitude must be -90..90, longitude -180..180)")?;

    let solar_day = SolarDay::new(coord, today);

    let sunrise_utc: DateTime<Utc> = solar_day.event_time(SolarEvent::Sunrise);
    let sunset_utc: DateTime<Utc> = solar_day.event_time(SolarEvent::Sunset);

    let sunrise_local = sunrise_utc.with_timezone(&Local);
    let sunset_local = sunset_utc.with_timezone(&Local);

    let sunrise = apply_offset(sunrise_local.time(), config.sunrise_offset);
    let sunset = apply_offset(sunset_local.time(), config.sunset_offset);

    Ok(DaySchedule { sunrise, sunset })
}

/// Determine what theme should be active now, and when the next switch is.
pub fn next_event(schedule: &DaySchedule) -> NextEvent {
    let now = Local::now().time();

    if now < schedule.sunrise {
        // Before sunrise: currently dark, next event is sunrise -> Light
        NextEvent {
            theme: Theme::Light,
            at: schedule.sunrise,
            ms_until: ms_between(now, schedule.sunrise),
        }
    } else if now < schedule.sunset {
        // Between sunrise and sunset: currently light, next event is sunset -> Dark
        NextEvent {
            theme: Theme::Dark,
            at: schedule.sunset,
            ms_until: ms_between(now, schedule.sunset),
        }
    } else {
        // After sunset: currently dark, next event is tomorrow's sunrise
        // The housekeeping timer will recalculate at midnight anyway.
        let midnight = NaiveTime::from_hms_opt(23, 59, 59).unwrap();
        NextEvent {
            theme: Theme::Light,
            at: schedule.sunrise,
            ms_until: ms_between(now, midnight).saturating_add(1000),
        }
    }
}

/// What theme should be active right now given the schedule?
pub fn current_theme(schedule: &DaySchedule) -> Theme {
    let now = Local::now().time();
    if now >= schedule.sunrise && now < schedule.sunset {
        Theme::Light
    } else {
        Theme::Dark
    }
}

fn apply_offset(time: NaiveTime, offset_minutes: i32) -> NaiveTime {
    let delta = TimeDelta::minutes(offset_minutes as i64);
    time + delta
}

fn ms_between(from: NaiveTime, to: NaiveTime) -> u32 {
    let delta: TimeDelta = to - from;
    let ms = delta.num_milliseconds();
    if ms <= 0 { 1000 } else { ms as u32 }
}

/// Format a duration in milliseconds as a human-readable string.
pub fn format_duration(ms: u32) -> String {
    let total_secs = ms / 1000;
    let hours = total_secs / 3600;
    let mins = (total_secs % 3600) / 60;
    if hours > 0 {
        format!("{}h {}m", hours, mins)
    } else {
        format!("{}m", mins)
    }
}
