use serde::{Deserialize, Serialize};
use std::fs;
use std::io;
use std::path::Path;

use crate::domain::config::{AppConfig, ConfigLoadReport, GameSettings, ProviderConfig};

use super::file_write::{atomic_write, lock, write_target};

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
struct StoredProviderConfig {
    model: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct StoredGameSettings {
    #[serde(default = "default_timeout")]
    timeout: String,
    #[serde(default = "default_text_scale")]
    text_scale: String,
    #[serde(default = "default_rhythm_speed")]
    rhythm_speed: String,
    #[serde(default = "default_freq")]
    freq: String,
    #[serde(default = "default_sound_enabled")]
    sound_enabled: String,
}

fn default_timeout() -> String {
    "60".to_string()
}
fn default_text_scale() -> String {
    "60".to_string()
}
fn default_rhythm_speed() -> String {
    "2".to_string()
}
fn default_freq() -> String {
    "80.0".to_string()
}
fn default_sound_enabled() -> String {
    "false".to_string()
}

impl Default for StoredGameSettings {
    fn default() -> Self {
        Self {
            timeout: default_timeout(),
            text_scale: default_text_scale(),
            rhythm_speed: default_rhythm_speed(),
            freq: default_freq(),
            sound_enabled: default_sound_enabled(),
        }
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
struct StoredAppConfig {
    groq: StoredProviderConfig,
    #[serde(default)]
    game: StoredGameSettings,
}

pub(super) fn load_config_from_path(config_path: &Path) -> io::Result<ConfigLoadReport> {
    let contents = match fs::read_to_string(config_path) {
        Ok(contents) => contents,
        Err(err) if err.kind() == io::ErrorKind::NotFound => {
            return Ok(ConfigLoadReport {
                config: AppConfig::default(),
                warnings: Vec::new(),
            });
        }
        Err(err) => return Err(err),
    };
    let stored: StoredAppConfig = serde_json::from_str(&contents)
        .map_err(|err| io::Error::other(format!("failed to parse config.json: {err}")))?;
    let groq = ProviderConfig {
        model: stored.groq.model,
        ..ProviderConfig::default()
    };
    let mut game = GameSettings {
        timeout: stored.game.timeout,
        text_scale: stored.game.text_scale,
        rhythm_speed: stored.game.rhythm_speed,
        freq: stored.game.freq,
        sound_enabled: stored.game.sound_enabled,
    };
    let warnings = game.repair();
    Ok(ConfigLoadReport {
        config: AppConfig { groq, game },
        warnings,
    })
}

pub(super) fn save_config_to_path(config: &AppConfig, config_path: &Path) -> io::Result<()> {
    config
        .game
        .validate()
        .map_err(|err| io::Error::new(io::ErrorKind::InvalidInput, err))?;
    let target = write_target(config_path)?;
    let config_path = target.as_path();
    if let Some(parent) = config_path.parent() {
        fs::create_dir_all(parent)?;
    }

    let _lock = lock(config_path)?;
    let stored = StoredAppConfig {
        groq: StoredProviderConfig {
            model: config.groq.model.clone(),
        },
        game: StoredGameSettings {
            timeout: config.game.timeout.clone(),
            text_scale: config.game.text_scale.clone(),
            rhythm_speed: config.game.rhythm_speed.clone(),
            freq: config.game.freq.clone(),
            sound_enabled: config.game.sound_enabled.clone(),
        },
    };
    let body = serde_json::to_string_pretty(&stored)
        .map_err(|err| io::Error::other(format!("failed to serialize config: {err}")))?;

    atomic_write(config_path, body.as_bytes())
}
