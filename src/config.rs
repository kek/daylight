use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Debug, Serialize, Deserialize)]
pub struct Config {
    pub latitude: f64,
    pub longitude: f64,
    #[serde(default)]
    pub sunrise_offset: i32,
    #[serde(default)]
    pub sunset_offset: i32,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            latitude: 40.7128,
            longitude: -74.0060,
            sunrise_offset: 0,
            sunset_offset: 0,
        }
    }
}

pub fn config_path() -> Result<PathBuf> {
    let base = dirs::config_dir().context("Failed to locate %APPDATA%")?;
    Ok(base.join("daylight").join("config.toml"))
}

/// Load config from disk, or create a default one if it doesn't exist.
/// Returns `(config, created)` where `created` is true if a new file was written.
pub fn load_or_create() -> Result<(Config, bool)> {
    let path = config_path()?;

    if path.exists() {
        let text = std::fs::read_to_string(&path)
            .with_context(|| format!("Failed to read {}", path.display()))?;
        let config: Config =
            toml::from_str(&text).with_context(|| format!("Failed to parse {}", path.display()))?;
        Ok((config, false))
    } else {
        let config = Config::default();
        save_default(&path, &config)?;
        Ok((config, true))
    }
}

fn save_default(path: &PathBuf, config: &Config) -> Result<()> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)
            .with_context(|| format!("Failed to create {}", parent.display()))?;
    }

    let content = format!(
        "# daylight configuration\n\
         # Edit latitude/longitude for your location.\n\
         # Offsets are in minutes (positive = later, negative = earlier).\n\
         \n\
         latitude = {}\n\
         longitude = {}\n\
         # sunrise_offset = 0\n\
         # sunset_offset = 0\n",
        config.latitude, config.longitude
    );

    std::fs::write(path, content)
        .with_context(|| format!("Failed to write {}", path.display()))?;
    Ok(())
}
