use std::path::Path;

use anyhow::Result;
use git2::{Repository, Status, Statuses};

use crate::config::Config;
use crate::telemetry::TelemetrySnapshot;

#[derive(Default)]
pub struct PromptRenderer;

impl PromptRenderer {
    pub fn new() -> Self {
        Self
    }

    pub fn render(&self, config: &Config, telemetry: &TelemetrySnapshot) -> Result<String> {
        let mut segments = Vec::new();

        if config.prompt.show_telemetry_badges {
            segments.push(format!(
                "\x1b[38;5;39mCPU:{:.0}%\x1b[0m \x1b[38;5;178mMEM:{:.0}/{:.0}MiB\x1b[0m",
                telemetry.cpu_usage,
                kib_to_mib(telemetry.memory_used_kib),
                kib_to_mib(telemetry.memory_total_kib)
            ));
        }

        if config.prompt.git_segment.show_branch {
            if let Some(segment) = git_segment(config) {
                segments.push(segment);
            }
        }

        segments.push(format!(
            "\x1b[38;5;208m{}\x1b[0m",
            config.prompt.prompt_symbol
        ));

        Ok(format!("{} ", segments.join("  ")))
    }
}

fn kib_to_mib(value: u64) -> f32 {
    (value as f32) / 1024.0
}

fn git_segment(config: &Config) -> Option<String> {
    let repo = find_repo(std::env::current_dir().ok()?.as_path()).ok()?;
    let head = repo.head().ok()?;
    let shorthand = head.shorthand()?;
    let mut parts = vec![format!("\x1b[38;5;70m{}\x1b[0m", shorthand)];

    if config.prompt.git_segment.show_status {
        if let Ok(status) = repo.statuses(None) {
            let stats = summarize_status(&status);
            if !stats.is_empty() {
                parts.push(format!("\x1b[38;5;203m{}\x1b[0m", stats));
            }
        }
    }

    Some(parts.join(" "))
}

fn summarize_status(statuses: &Statuses) -> String {
    let mut added = 0;
    let mut modified = 0;
    let mut deleted = 0;

    for entry in statuses.iter() {
        let status = entry.status();
        if has_new(status) {
            added += 1;
        }
        if has_modified(status) {
            modified += 1;
        }
        if has_deleted(status) {
            deleted += 1;
        }
    }

    let mut parts = Vec::new();
    if added > 0 {
        parts.push(format!("+{}", added));
    }
    if modified > 0 {
        parts.push(format!("~{}", modified));
    }
    if deleted > 0 {
        parts.push(format!("-{}", deleted));
    }

    parts.join(" ")
}

fn find_repo(path: &Path) -> Result<Repository, git2::Error> {
    Repository::discover(path)
}

fn has_new(status: Status) -> bool {
    status.contains(Status::INDEX_NEW) || status.contains(Status::WT_NEW)
}

fn has_modified(status: Status) -> bool {
    status.intersects(
        Status::INDEX_MODIFIED
            | Status::WT_MODIFIED
            | Status::INDEX_RENAMED
            | Status::WT_RENAMED
            | Status::INDEX_TYPECHANGE
            | Status::WT_TYPECHANGE,
    )
}

fn has_deleted(status: Status) -> bool {
    status.contains(Status::INDEX_DELETED) || status.contains(Status::WT_DELETED)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::{Config, GitSegmentConfig};
    use crate::telemetry::TelemetrySnapshot;

    #[test]
    fn telemetry_badges_rendered() {
        let renderer = PromptRenderer::new();
        let mut config = Config::default();
        config.prompt.show_telemetry_badges = true;
        config.prompt.git_segment = GitSegmentConfig {
            show_branch: false,
            show_status: false,
        };
        let telemetry = TelemetrySnapshot {
            cpu_usage: 42.0,
            memory_used_kib: 1024,
            memory_total_kib: 8192,
        };

        let prompt = renderer.render(&config, &telemetry).unwrap();

        assert!(prompt.contains("CPU:42"));
        assert!(prompt.contains("MEM:1/8MiB"));
    }

    #[test]
    fn git_segment_skipped_when_disabled() {
        let renderer = PromptRenderer::new();
        let mut config = Config::default();
        config.prompt.git_segment = GitSegmentConfig {
            show_branch: false,
            show_status: false,
        };
        let telemetry = TelemetrySnapshot::default();

        let prompt = renderer.render(&config, &telemetry).unwrap();

        assert!(!prompt.contains("\x1b[38;5;70m"));
    }
}
