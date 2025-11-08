use std::borrow::Cow;
use std::path::PathBuf;
use std::process::Stdio;

use anyhow::{anyhow, Context, Result};
use reedline::{
    DefaultCompleter, DefaultHinter, DefaultPrompt, FileBackedHistory, Prompt, PromptEditMode,
    PromptHistorySearch, Reedline, Signal,
};
use shell_words::split;
use tokio::process::Command;

use crate::config::Config;
use crate::gui::WelcomeGui;
use crate::registry::CommandRegistry;
use crate::telemetry::TelemetryCollector;
use crate::ui::PromptRenderer;

pub struct HyperPrompt {
    config: Config,
    prompt_renderer: PromptRenderer,
    telemetry: TelemetryCollector,
    config_path: PathBuf,
}

impl HyperPrompt {
    pub fn new(config: Config, config_path: PathBuf) -> Self {
        Self {
            prompt_renderer: PromptRenderer::new(),
            telemetry: TelemetryCollector::default(),
            config,
            config_path,
        }
    }

    pub async fn run(mut self) -> Result<()> {
        let history_path = ensure_history_dir(self.config.history.resolved_path());
        let history =
            FileBackedHistory::with_file(self.config.history.max_entries, history_path.clone())
                .with_context(|| {
                    format!(
                        "failed to initialise history file at {}",
                        history_path.display()
                    )
                })?;
        let completions = CommandRegistry::load().completions();

        let mut reedline = Reedline::create()
            .with_history(Box::new(history))
            .with_completer(Box::new(DefaultCompleter::new_with_wordlen(completions, 2)))
            .with_hinter(Box::new(DefaultHinter::default()));
        let default_prompt = DefaultPrompt::default();

        loop {
            let snapshot = self.telemetry.snapshot().await;
            let prompt = self
                .prompt_renderer
                .render(&self.config, &snapshot)
                .unwrap_or_else(|_| default_prompt.render_prompt_left().into_owned());

            let prompt_adapter = RenderedPrompt::new(prompt, default_prompt.clone());
            let event = tokio::task::block_in_place(|| reedline.read_line(&prompt_adapter));

            match event {
                Ok(Signal::Success(buffer)) => {
                    let trimmed = buffer.trim();
                    if trimmed.is_empty() {
                        continue;
                    }

                    if matches!(trimmed, "exit" | "quit") {
                        break;
                    }

                    if matches!(trimmed, ":welcome" | "welcome") {
                        if let Err(err) = self.show_welcome().await {
                            tracing::warn!(error = %err, "welcome gui failed");
                        }
                        continue;
                    }

                    if matches!(trimmed, ":config" | "config") {
                        println!("Config file: {}", self.config_path.display());
                        continue;
                    }

                    if matches!(trimmed, ":tutorials" | "tutorials") {
                        println!(
                            "Tutorials coming soon – visit https://hyperprompt.dev/docs/tutorials"
                        );
                        continue;
                    }

                    if let Err(err) = self.execute_command(trimmed).await {
                        tracing::error!(error = %err, "command failed");
                    } else if self.config.history.autosync {
                        if let Err(err) = reedline.history_mut().sync() {
                            tracing::warn!(error = %err, "failed to persist history");
                        }
                    }
                }
                Ok(Signal::CtrlC) => {
                    tracing::info!("session interrupted");
                }
                Ok(Signal::CtrlD) => break,
                Err(err) => {
                    tracing::error!(error = %err, "reedline error");
                }
            }
        }

        if !self.config.history.autosync {
            if let Err(err) = reedline.history_mut().sync() {
                tracing::warn!(error = %err, "failed to persist history");
            }
        }

        Ok(())
    }

    async fn execute_command(&mut self, line: &str) -> Result<()> {
        let tokens = split(line).with_context(|| format!("failed to parse command: {line}"))?;
        if tokens.is_empty() {
            return Ok(());
        }

        let mut command = Command::new(&tokens[0]);
        if tokens.len() > 1 {
            command.args(&tokens[1..]);
        }
        command.stdin(Stdio::inherit());
        command.stdout(Stdio::inherit());
        command.stderr(Stdio::inherit());

        let status = command.status().await?;
        if !status.success() {
            return Err(anyhow!("command exited with status {}", status));
        }

        Ok(())
    }

    async fn show_welcome(&mut self) -> Result<()> {
        let snapshot = self.telemetry.snapshot().await;
        let mut gui = WelcomeGui::new(CommandRegistry::load(), &self.config.gui);
        gui.run(&snapshot)
    }
}

fn ensure_history_dir(path: PathBuf) -> PathBuf {
    if let Some(parent) = path.parent() {
        if let Err(err) = std::fs::create_dir_all(parent) {
            tracing::warn!(error = %err, "failed to create history directory");
        }
    }
    path
}

struct RenderedPrompt {
    left: String,
    fallback: DefaultPrompt,
}

impl RenderedPrompt {
    fn new(left: String, fallback: DefaultPrompt) -> Self {
        Self { left, fallback }
    }
}

impl Prompt for RenderedPrompt {
    fn render_prompt_left(&self) -> Cow<'_, str> {
        Cow::Owned(self.left.clone())
    }

    fn render_prompt_right(&self) -> Cow<'_, str> {
        self.fallback.render_prompt_right()
    }

    fn render_prompt_indicator(&self, prompt_mode: PromptEditMode) -> Cow<'_, str> {
        self.fallback.render_prompt_indicator(prompt_mode)
    }

    fn render_prompt_multiline_indicator(&self) -> Cow<'_, str> {
        self.fallback.render_prompt_multiline_indicator()
    }

    fn render_prompt_history_search_indicator(
        &self,
        history_search: PromptHistorySearch,
    ) -> Cow<'_, str> {
        self.fallback
            .render_prompt_history_search_indicator(history_search)
    }
}
