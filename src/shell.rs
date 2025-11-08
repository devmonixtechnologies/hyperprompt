use std::collections::HashMap;
use std::fmt;
use std::io::{Read, Write};
use std::sync::{Arc, Mutex};

use anyhow::{anyhow, Context, Result};
use portable_pty::{Child, CommandBuilder, NativePtySystem, PtyPair, PtySize};
use tokio::task::JoinHandle;

use crate::session::SessionKind;

#[derive(Clone, Debug)]
pub enum ShellLaunch {
    Local {
        program: String,
        login: bool,
        env: HashMap<String, String>,
    },
    Remote {
        program: String,
        args: Vec<String>,
        env: HashMap<String, String>,
    },
}

pub struct ShellSession {
    pub id: u32,
    pub name: String,
    pub kind: SessionKind,
    writer: Arc<Mutex<Box<dyn Write + Send>>>,
    _child: Box<dyn Child + Send>,
}

impl ShellSession {
    pub fn spawn(
        id: u32,
        name: String,
        kind: SessionKind,
        launch: ShellLaunch,
        system: &NativePtySystem,
    ) -> Result<(Self, JoinHandle<Result<()>>)> {
        let pair = system
            .openpty(PtySize {
                rows: 40,
                cols: 120,
                pixel_width: 0,
                pixel_height: 0,
            })
            .context("failed to open pty pair")?;

        let (child, writer) = spawn_child(&pair, launch)?;
        let reader = pair
            .master
            .try_clone_reader()
            .context("failed to clone pty reader")?;
        let writer = pair
            .master
            .take_writer()
            .context("failed to take pty writer")?;

        let writer = Arc::new(Mutex::new(writer));
        let output_handle = spawn_output_task(reader, id, name.clone(), &kind);

        let session = ShellSession {
            id,
            name,
            kind,
            writer,
            _child: child,
        };

        Ok((session, output_handle))
    }

    pub async fn send_line(&self, line: &str) -> Result<()> {
        let writer = self.writer.clone();
        let owned = format!("{}\n", line);
        tokio::task::spawn_blocking(move || {
            let mut guard = writer
                .lock()
                .map_err(|_| anyhow!("failed to lock session writer"))?;
            guard
                .write_all(owned.as_bytes())
                .context("failed to write to shell")?;
            guard.flush().context("failed to flush shell writer")
        })
        .await
        .context("blocking send interrupted")??;
        Ok(())
    }
}

fn spawn_child(
    pair: &PtyPair,
    launch: ShellLaunch,
) -> Result<(Box<dyn Child + Send>, Box<dyn Write + Send>)> {
    let mut command = match &launch {
        ShellLaunch::Local { program, .. } | ShellLaunch::Remote { program, .. } => {
            CommandBuilder::new(program)
        }
    };

    match launch {
        ShellLaunch::Local { login, env, .. } => {
            apply_login_flags(&mut command, login);
            for (key, value) in env {
                command.env(key, value);
            }
        }
        ShellLaunch::Remote { args, env, .. } => {
            command.args(&args);
            for (key, value) in env {
                command.env(key, value);
            }
        }
    }

    let child = pair
        .slave
        .spawn_command(command)
        .context("failed to spawn shell child")?;

    Ok((child, pair.master.try_clone_writer()?))
}

fn apply_login_flags(command: &mut CommandBuilder, login: bool) {
    if !login {
        return;
    }

    if let Some(program) = command.get_program() {
        let program = program.to_string_lossy().to_string();
        if program.contains("bash") || program.contains("sh") {
            command.arg("--login");
        } else if program.contains("zsh") {
            command.arg("-l");
        }
    }
}

fn spawn_output_task(
    mut reader: Box<dyn Read + Send>,
    id: u32,
    name: String,
    kind: &SessionKind,
) -> JoinHandle<Result<()>> {
    let kind_label = kind.label();
    let prefix = format!("[{}:{}] ", kind_label, name);

    tokio::spawn(async move {
        tokio::task::spawn_blocking(move || -> Result<()> {
            let mut stdout = std::io::stdout().lock();
            let mut buf = [0u8; 8192];
            loop {
                match reader.read(&mut buf) {
                    Ok(0) => break,
                    Ok(n) => {
                        stdout.write_all(prefix.as_bytes())?;
                        stdout.write_all(&buf[..n])?;
                        stdout.flush()?;
                    }
                    Err(err) if err.kind() == std::io::ErrorKind::Interrupted => continue,
                    Err(err) => return Err(err.into()),
                }
            }
            Ok(())
        })
        .await
        .context("output task join error")??;
        Ok(())
    })
}

impl SessionKind {
    fn label(&self) -> &str {
        match self {
            SessionKind::Local => "local",
            SessionKind::Remote { .. } => "remote",
        }
    }
}

impl fmt::Debug for ShellSession {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ShellSession")
            .field("id", &self.id)
            .field("name", &self.name)
            .field("kind", &self.kind)
            .finish()
    }
}
