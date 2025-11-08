use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use tokio::fs;

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct Config {
    pub prompt: PromptConfig,
    pub telemetry: TelemetryConfig,
    pub history: HistoryConfig,
    pub gui: GuiConfig,
    pub shell: ShellConfig,
    pub session: SessionConfig,
    pub remote: RemoteConfig,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct PromptConfig {
    pub prompt_symbol: String,
    pub show_telemetry_badges: bool,
    pub git_segment: GitSegmentConfig,
}

impl Default for PromptConfig {
    fn default() -> Self {
        Self {
            prompt_symbol: "❯".to_string(),
            show_telemetry_badges: true,
            git_segment: GitSegmentConfig::default(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct GitSegmentConfig {
    pub show_branch: bool,
    pub show_status: bool,
}

impl Default for GitSegmentConfig {
    fn default() -> Self {
        Self {
            show_branch: true,
            show_status: false,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct TelemetryConfig {
    pub refresh_interval_ms: u64,
}

impl Default for TelemetryConfig {
    fn default() -> Self {
        Self {
            refresh_interval_ms: 1_000,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct HistoryConfig {
    pub path: Option<String>,
    pub max_entries: usize,
    pub autosync: bool,
}

impl Default for HistoryConfig {
    fn default() -> Self {
        Self {
            path: None,
            max_entries: 5_000,
            autosync: true,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct GuiConfig {
    pub show_on_launch: bool,
    pub accent: Option<String>,
}

impl Default for GuiConfig {
    fn default() -> Self {
        Self {
            show_on_launch: true,
            accent: None,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct ShellConfig {
    pub default_shell: Option<String>,
    pub login: bool,
    pub env_files: Vec<String>,
}

impl Default for ShellConfig {
    fn default() -> Self {
        Self {
            default_shell: None,
            login: true,
            env_files: Vec::new(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct SessionConfig {
    pub max_sessions: usize,
    pub auto_reconnect: bool,
}

impl Default for SessionConfig {
    fn default() -> Self {
        Self {
            max_sessions: 8,
            auto_reconnect: true,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct RemoteConfig {
    pub known_hosts: Vec<String>,
    pub default_user: Option<String>,
}

#[derive(Debug, Clone)]
pub struct ConfigLoader {
    path: PathBuf,
}

impl Default for ConfigLoader {
    fn default() -> Self {
        Self {
            path: default_config_path(),
        }
    }
}

impl ConfigLoader {
    #[cfg(test)]
    pub fn with_path(path: PathBuf) -> Self {
        Self { path }
    }

    pub async fn load(&self) -> Result<Config> {
        match fs::read_to_string(&self.path).await {
            Ok(raw) => self.parse(&raw),
            Err(err) if err.kind() == ErrorKind::NotFound => Ok(Config::default()),
            Err(err) => Err(err)
                .with_context(|| format!("failed to read config at {}", self.path.display())),
        }
    }

    pub fn config_path(&self) -> &Path {
        &self.path
    }

    fn parse(&self, raw: &str) -> Result<Config> {
        if raw.trim().is_empty() {
            return Ok(Config::default());
        }

        let format = detect_format(&self.path);
        let parsed = match format {
            ConfigFormat::Yaml => serde_yaml::from_str::<Config>(raw)
                .map_err(anyhow::Error::from)
                .or_else(|_| serde_json::from_str::<Config>(raw).map_err(anyhow::Error::from)),
            ConfigFormat::Json => serde_json::from_str::<Config>(raw)
                .map_err(anyhow::Error::from)
                .or_else(|_| serde_yaml::from_str::<Config>(raw).map_err(anyhow::Error::from)),
        };

        parsed
            .map(|mut cfg| {
                normalise(&mut cfg);
                cfg
            })
            .map_err(|err| err.context("invalid hyperprompt configuration"))
    }
}

fn normalise(config: &mut Config) {
    if config.telemetry.refresh_interval_ms == 0 {
        config.telemetry.refresh_interval_ms = TelemetryConfig::default().refresh_interval_ms;
    }
    if config.history.max_entries == 0 {
        config.history.max_entries = HistoryConfig::default().max_entries;
    }
    if config
        .gui
        .accent
        .as_deref()
        .is_some_and(|a| a.trim().is_empty())
    {
        config.gui.accent = None;
    }
    if config.session.max_sessions == 0 {
        config.session.max_sessions = SessionConfig::default().max_sessions;
    }
    if config
        .shell
        .default_shell
        .as_deref()
        .is_some_and(|s| s.trim().is_empty())
    {
        config.shell.default_shell = None;
    }
}

enum ConfigFormat {
    Yaml,
    Json,
}

fn detect_format(path: &Path) -> ConfigFormat {
    match path.extension().and_then(|ext| ext.to_str()) {
        Some("json") => ConfigFormat::Json,
        _ => ConfigFormat::Yaml,
    }
}

fn default_config_path() -> PathBuf {
    let base = dirs::config_dir().unwrap_or_else(|| PathBuf::from("."));
    base.join("hyperprompt").join("config.yaml")
}

pub fn default_history_path() -> PathBuf {
    let base = dirs::data_dir().unwrap_or_else(|| PathBuf::from("."));
    base.join("hyperprompt").join("history.txt")
}

impl HistoryConfig {
    pub fn resolved_path(&self) -> PathBuf {
        self.path
            .as_ref()
            .map(PathBuf::from)
            .unwrap_or_else(default_history_path)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn load_returns_defaults_when_file_missing() {
        let temp_dir = tempfile::tempdir().unwrap();
        let path = temp_dir.path().join("config.yaml");
        let loader = ConfigLoader::with_path(path);

        let config = loader.load().await.unwrap();

        assert_eq!(config.prompt.prompt_symbol, "❯");
        assert!(config.prompt.git_segment.show_branch);
        assert_eq!(config.history.max_entries, 5_000);
    }

    #[tokio::test]
    async fn parse_json_config() {
        let temp_dir = tempfile::tempdir().unwrap();
        let path = temp_dir.path().join("config.json");
        let config_json = r#"{
            "prompt": {
                "prompt_symbol": ">",
                "show_telemetry_badges": false
            },
            "telemetry": {
                "refresh_interval_ms": 0
            },
            "history": {
                "max_entries": 0,
                "autosync": false
            },
            "gui": {
                "show_on_launch": false,
                "accent": "magenta"
            }
        }"#;
        tokio::fs::write(&path, config_json).await.unwrap();

        let loader = ConfigLoader::with_path(path);
        let config = loader.load().await.unwrap();

        assert_eq!(config.prompt.prompt_symbol, ">");
        assert!(!config.prompt.show_telemetry_badges);
        assert_eq!(config.telemetry.refresh_interval_ms, 1_000);
        assert_eq!(config.history.max_entries, 5_000);
        assert!(!config.history.autosync);
        assert!(!config.gui.show_on_launch);
        assert_eq!(config.gui.accent.as_deref(), Some("magenta"));
    }
}
