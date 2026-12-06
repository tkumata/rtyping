use super::paths::{ConfigPaths, alternate_config_paths, config_paths};
use super::storage::{self, save_config_to_paths, test_support};
use super::{load_config_with_paths, save_config};
use crate::domain::config::{AppConfig, ConfigLoadReport, GameSettings, ProviderConfig};
use rand::RngExt;
use std::env;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::process::{self, Command};
use std::time::{SystemTime, UNIX_EPOCH};

struct TestConfigSandbox {
    dir: PathBuf,
    config_path: PathBuf,
    key_path: PathBuf,
}

impl TestConfigSandbox {
    fn new() -> Self {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("time should be valid")
            .as_nanos();
        let random = rand::rng().random::<u64>();
        let dir = std::env::temp_dir().join(format!(
            "rtyping-config-test-{}-{nanos}-{random}",
            process::id()
        ));

        Self {
            config_path: dir.join("config.json"),
            key_path: dir.join("config.key"),
            dir,
        }
    }
}

impl Drop for TestConfigSandbox {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.dir);
    }
}

fn child_config_dir(test_name: &str) -> Option<PathBuf> {
    const SANDBOX_ROOT: &str = "RTYPING_TEST_CONFIG_ROOT";

    if let Some(root) = env::var_os(SANDBOX_ROOT).map(PathBuf::from) {
        let xdg_dir = root.join("xdg");
        if root.is_absolute()
            && env::var_os("XDG_CONFIG_HOME").as_deref() == Some(xdg_dir.as_os_str())
        {
            return Some(xdg_dir.join("rtyping"));
        }
    }

    let sandbox = TestConfigSandbox::new();
    let home_dir = sandbox.dir.join("home");
    let xdg_dir = sandbox.dir.join("xdg");
    fs::create_dir_all(&home_dir).expect("home dir should be created");
    fs::create_dir_all(&xdg_dir).expect("xdg dir should be created");

    // Only the child sees the test environment, so unrelated tests can run in parallel.
    let output = Command::new(env::current_exe().expect("test executable should be available"))
        .args([
            "--exact",
            &format!("config::tests::{test_name}"),
            "--nocapture",
        ])
        .env(SANDBOX_ROOT, &sandbox.dir)
        .env("HOME", &home_dir)
        .env("XDG_CONFIG_HOME", &xdg_dir)
        .output()
        .expect("config test subprocess should run");
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(
        output.status.success() && stdout.contains("1 passed"),
        "config test subprocess failed ({})\n{}\n{}",
        output.status,
        stdout,
        String::from_utf8_lossy(&output.stderr),
    );
    None
}

fn load_config_from_paths(config_path: &Path, key_path: &Path) -> io::Result<ConfigLoadReport> {
    storage::load_config_from_paths(config_path, key_path, || Ok(None))
}

fn sample_config() -> AppConfig {
    AppConfig {
        groq: ProviderConfig {
            api_url: "https://example.com/groq".into(),
            api_key: "groq-secret".into(),
            model: "llama".into(),
        },
        game: GameSettings::default(),
    }
}

#[test]
fn save_and_load_config_round_trip() {
    let sandbox = TestConfigSandbox::new();
    let config = sample_config();

    save_config_to_paths(&config, &sandbox.config_path, &sandbox.key_path)
        .expect("save should succeed");
    let raw = fs::read_to_string(&sandbox.config_path).expect("config should exist");

    assert!(!raw.contains("groq-secret"));

    let report = load_config_from_paths(&sandbox.config_path, &sandbox.key_path)
        .expect("load should succeed");
    assert!(report.warnings.is_empty(), "{:?}", report.warnings);
    assert_eq!(report.config, config);
}

#[test]
fn invalid_game_values_are_rejected_on_save_and_reported_on_load() {
    let sandbox = TestConfigSandbox::new();
    let config = sample_config();
    save_config_to_paths(&config, &sandbox.config_path, &sandbox.key_path).expect("save config");
    let original = fs::read(&sandbox.config_path).expect("read config");
    let mut invalid = config.clone();
    invalid.game.text_scale = usize::MAX.to_string();
    invalid.game.freq = "NaN".into();
    let err = save_config_to_paths(&invalid, &sandbox.config_path, &sandbox.key_path)
        .expect_err("invalid config must not be saved");
    assert_eq!(err.kind(), std::io::ErrorKind::InvalidInput);
    assert!(err.to_string().contains("TextScale"));
    assert!(err.to_string().contains("Freq"));
    assert_eq!(
        fs::read(&sandbox.config_path).expect("read config"),
        original
    );

    let mut legacy: serde_json::Value = serde_json::from_slice(&original).expect("parse config");
    let game = legacy
        .get_mut("game")
        .and_then(serde_json::Value::as_object_mut)
        .expect("game section");
    game.insert("text_scale".into(), invalid.game.text_scale.into());
    game.insert("freq".into(), invalid.game.freq.into());
    game.remove("rhythm_speed");
    fs::write(&sandbox.config_path, legacy.to_string()).expect("write legacy config");
    let report = load_config_from_paths(&sandbox.config_path, &sandbox.key_path)
        .expect("load legacy config");
    assert_eq!(report.config, config);
    assert_eq!(report.warnings.len(), 2);
    assert!(
        report
            .warnings
            .iter()
            .any(|warning| warning.contains("TextScale"))
    );
    assert!(
        report
            .warnings
            .iter()
            .any(|warning| warning.contains("Freq"))
    );
}

#[test]
fn parallel_first_saves_share_a_key() {
    let sandbox = TestConfigSandbox::new();
    std::thread::scope(|scope| {
        for model in ["first", "second"] {
            let sandbox = &sandbox;
            scope.spawn(move || {
                let mut config = sample_config();
                config.groq.model = model.into();
                save_config_to_paths(&config, &sandbox.config_path, &sandbox.key_path)
                    .expect("save config");
            });
        }
    });
    let report =
        load_config_from_paths(&sandbox.config_path, &sandbox.key_path).expect("load config");
    assert_eq!(report.warnings, [] as [String; 0]);
    assert_eq!(report.config.groq.api_key, "groq-secret");
    assert!(matches!(
        report.config.groq.model.as_str(),
        "first" | "second"
    ));
}

#[test]
fn load_missing_config_returns_default_without_warnings() {
    let sandbox = TestConfigSandbox::new();
    let report = load_config_from_paths(&sandbox.config_path, &sandbox.key_path)
        .expect("load should succeed");
    assert_eq!(report.config, AppConfig::default());
    assert_eq!(report.warnings, [] as [String; 0]);
}

#[test]
fn load_invalid_json_returns_parse_error() {
    let sandbox = TestConfigSandbox::new();
    fs::create_dir_all(&sandbox.dir).expect("dir should be created");
    fs::write(&sandbox.config_path, "{not-json").expect("broken config should be written");

    let err = load_config_from_paths(&sandbox.config_path, &sandbox.key_path)
        .expect_err("load should fail");
    assert!(err.to_string().contains("failed to parse config.json"));
}

#[test]
fn save_config_uses_xdg_config_home() {
    let Some(preferred_dir) = child_config_dir("save_config_uses_xdg_config_home") else {
        return;
    };

    let config_path = preferred_dir.join("config.json");
    let key_path = preferred_dir.join("config.key");
    let resolved = config_paths().expect("config paths should resolve");
    assert_eq!(resolved.config_path, config_path);
    assert_eq!(resolved.key_path, key_path);

    let config = sample_config();
    save_config(&config).expect("save should succeed");

    assert!(config_path.exists());
    assert!(key_path.exists());

    let raw = fs::read_to_string(config_path).expect("config should be readable");
    assert!(!raw.contains("groq-secret"));
}

#[test]
fn load_and_resave_config_with_retired_provider() {
    let sandbox = TestConfigSandbox::new();
    let mut config = sample_config();
    config.game.timeout = "45".into();
    save_config_to_paths(&config, &sandbox.config_path, &sandbox.key_path).expect("save config");
    let saved = fs::read(&sandbox.config_path).expect("read config");
    let mut old_config: serde_json::Value = serde_json::from_slice(&saved).expect("parse config");
    old_config.as_object_mut().expect("config object").insert(
        "google".into(),
        serde_json::json!({
            "api_url": "https://google.example",
            "api_key_ciphertext": "unused-ciphertext",
            "api_key_nonce": "unused-nonce",
            "model": "old-model"
        }),
    );
    let old_config = serde_json::to_vec(&old_config).expect("serialize old config");
    fs::write(&sandbox.config_path, &old_config).expect("write old config");

    let report =
        load_config_from_paths(&sandbox.config_path, &sandbox.key_path).expect("load old config");
    assert!(report.warnings.is_empty(), "{:?}", report.warnings);
    assert_eq!(report.config, config);
    assert_eq!(
        fs::read(&sandbox.config_path).expect("read old config"),
        old_config
    );

    save_config_to_paths(&report.config, &sandbox.config_path, &sandbox.key_path)
        .expect("resave config");
    let saved = fs::read(&sandbox.config_path).expect("read resaved config");
    let saved: serde_json::Value = serde_json::from_slice(&saved).expect("parse resaved config");
    assert!(saved.get("google").is_none());
    let reloaded =
        load_config_from_paths(&sandbox.config_path, &sandbox.key_path).expect("reload config");
    assert_eq!(reloaded, report);
}

#[test]
fn load_config_prefers_primary_path_over_legacy_path() {
    let sandbox = TestConfigSandbox::new();
    let preferred_paths = ConfigPaths::in_dir(&sandbox.dir.join("preferred"));
    let legacy_paths = ConfigPaths::in_dir(&sandbox.dir.join("legacy"));
    let preferred = sample_config();
    let mut legacy = sample_config();
    legacy.groq.model = "legacy-model".into();

    save_config_to_paths(
        &preferred,
        &preferred_paths.config_path,
        &preferred_paths.key_path,
    )
    .expect("preferred config should be saved");
    save_config_to_paths(&legacy, &legacy_paths.config_path, &legacy_paths.key_path)
        .expect("legacy config should be saved");

    let report = load_config_with_paths(&preferred_paths, || Ok(Some(legacy_paths)))
        .expect("load should succeed");
    assert_eq!(report.config, preferred);
}

#[test]
fn load_config_falls_back_to_legacy_path_when_preferred_is_missing() {
    let sandbox = TestConfigSandbox::new();
    let preferred_paths = ConfigPaths::in_dir(&sandbox.dir.join("preferred"));
    let legacy_paths = ConfigPaths::in_dir(&sandbox.dir.join("legacy"));
    let legacy = sample_config();
    save_config_to_paths(&legacy, &legacy_paths.config_path, &legacy_paths.key_path)
        .expect("legacy config should be saved");

    let report = load_config_with_paths(&preferred_paths, || Ok(Some(legacy_paths)))
        .expect("load should succeed");
    assert_eq!(report.config, legacy);

    let report = load_config_with_paths(&preferred_paths, || Ok(None))
        .expect("load without a legacy path should succeed");
    assert_eq!(report.config, AppConfig::default());
}

#[test]
fn load_config_uses_legacy_key_for_preferred_config() {
    let sandbox = TestConfigSandbox::new();
    let preferred = ConfigPaths::in_dir(&sandbox.dir.join("preferred"));
    let legacy = ConfigPaths::in_dir(&sandbox.dir);
    let config = sample_config();
    save_config_to_paths(&config, &preferred.config_path, &preferred.key_path)
        .expect("preferred config should be saved");
    fs::rename(&preferred.key_path, &legacy.key_path).expect("key should move to the legacy path");

    let report = load_config_with_paths(&preferred, || Ok(Some(legacy)))
        .expect("preferred config should load with the legacy key");
    assert!(report.warnings.is_empty(), "{:?}", report.warnings);
    assert_eq!(report.config, config);
}

#[test]
fn load_keeps_non_secret_fields_when_key_is_missing() {
    let sandbox = TestConfigSandbox::new();
    let config = sample_config();

    save_config_to_paths(&config, &sandbox.config_path, &sandbox.key_path)
        .expect("save should succeed");
    fs::remove_file(&sandbox.key_path).expect("key should be removable");

    let report = load_config_from_paths(&sandbox.config_path, &sandbox.key_path)
        .expect("load should succeed");

    assert_eq!(report.config.groq.api_url, config.groq.api_url);
    assert_eq!(report.config.groq.model, config.groq.model);
    assert_eq!(report.config.groq.api_key, "");
    assert_ne!(report.warnings, [] as [String; 0]);
}

#[test]
fn load_keeps_non_secret_fields_when_key_is_invalid() {
    let sandbox = TestConfigSandbox::new();
    let config = sample_config();

    save_config_to_paths(&config, &sandbox.config_path, &sandbox.key_path)
        .expect("save should succeed");
    fs::write(&sandbox.key_path, "broken-key").expect("broken key should be written");

    let report = load_config_from_paths(&sandbox.config_path, &sandbox.key_path)
        .expect("load should succeed");

    assert_eq!(report.config.groq.api_url, config.groq.api_url);
    assert_eq!(report.config.groq.model, config.groq.model);
    assert_eq!(report.config.groq.api_key, "");
    assert_ne!(report.warnings, [] as [String; 0]);
}

#[test]
fn load_restores_api_key_from_legacy_aad_label() {
    let sandbox = TestConfigSandbox::new();
    test_support::write_legacy_aad_config(&sandbox.config_path, &sandbox.key_path);

    let report = load_config_from_paths(&sandbox.config_path, &sandbox.key_path)
        .expect("load should succeed");

    assert_eq!(report.warnings, [] as [String; 0]);
    assert_eq!(report.config.groq.api_key, "groq-secret");
}

#[test]
fn load_restores_api_key_from_legacy_xor_format() {
    let sandbox = TestConfigSandbox::new();
    test_support::write_legacy_xor_config(&sandbox.config_path, &sandbox.key_path);

    let report = load_config_from_paths(&sandbox.config_path, &sandbox.key_path)
        .expect("load should succeed");

    assert!(report.warnings.is_empty(), "{:?}", report.warnings);
    assert_eq!(report.config.groq.api_key, "groq-secret");
}

#[test]
fn alternate_path_is_optional_and_distinct_when_present() {
    let Some(preferred_dir) =
        child_config_dir("alternate_path_is_optional_and_distinct_when_present")
    else {
        return;
    };

    let alternate = alternate_config_paths().expect("path lookup should succeed");

    if let Some(alternate) = alternate {
        assert_ne!(alternate.config_path, preferred_dir.join("config.json"));
        assert_ne!(alternate.key_path, preferred_dir.join("config.key"));
    }
}
