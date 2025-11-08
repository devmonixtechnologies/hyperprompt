use std::collections::HashMap;
use std::sync::atomic::{AtomicU32, Ordering};

use anyhow::{anyhow, Context, Result};
use portable_pty::NativePtySystem;

use crate::config::{Config, RemoteConfig, SessionConfig, ShellConfig};
use crate::remote::RemoteManager;
use crate::shell::{ShellLaunch, ShellSession};

#[derive(Debug, Clone)]
pub enum SessionKind {
    Local,
    Remote { host: String, user: Option<String> },
}

#[derive(Debug, Clone)]
pub struct SessionMetadata {
    pub id: u32,
    pub title: String,
    pub kind: SessionKind,
}

pub struct SessionHandle {
    pub metadata: SessionMetadata,
    pub session: ShellSession,
}

pub struct SessionManager {
    config: SessionConfig,
    shell_config: ShellConfig,
    remote_manager: RemoteManager,
    sessions: Vec<SessionHandle>,
    active: usize,
    id_gen: AtomicU32,
    pty_system: NativePtySystem,
}

impl SessionManager {
    pub fn new(config: &Config) -> Result<Self> {
        let mut manager = Self {
            config: config.session.clone(),
            shell_config: config.shell.clone(),
            remote_manager: RemoteManager::new(config.remote.clone()),
            sessions: Vec::new(),
            active: 0,
            id_gen: AtomicU32::new(1),
            pty_system: NativePtySystem::default(),
        };
        manager.spawn_default_local()?;
        Ok(manager)
    }

    pub fn active_metadata(&self) -> &SessionMetadata {
        &self.sessions[self.active].metadata
    }

    pub fn active_session(&self) -> &ShellSession {
        &self.sessions[self.active].session
    }

    pub fn active_session_mut(&mut self) -> &mut ShellSession {
        &mut self.sessions[self.active].session
    }

    pub fn cycle_next(&mut self) {
        if !self.sessions.is_empty() {
            self.active = (self.active + 1) % self.sessions.len();
        }
    }

    pub fn cycle_prev(&mut self) {
        if !self.sessions.is_empty() {
            if self.active == 0 {
                self.active = self.sessions.len() - 1;
            } else {
                self.active -= 1;
            }
        }
    }

    pub fn spawn_local(&mut self, title: Option<String>) -> Result<()> {
        self.ensure_capacity()?;
        let launch = self.remote_manager.resolve_local(&self.shell_config);
        self.spawn_session(SessionKind::Local, title.unwrap_or_else(|| "local".into()), launch)
    }

    pub fn spawn_remote(&mut self, target: &str) -> Result<()> {
        self.ensure_capacity()?;
        let (launch, host, user) = self.remote_manager.resolve_remote(target)?;
        let title = format!("{}", host);
        self.spawn_session(
            SessionKind::Remote {
                host,
                user,
            },
            title,
            launch,
        )
    }

    pub fn close_active(&mut self) -> Result<()> {
        if self.sessions.len() <= 1 {
            return Err(anyhow!("cannot close the last session"));
        }
        self.sessions.remove(self.active);
        if self.active >= self.sessions.len() {
            self.active = self.sessions.len() - 1;
        }
        Ok(())
    }

    pub fn list_sessions(&self) -> Vec<SessionMetadata> {
        self.sessions.iter().map(|h| h.metadata.clone()).collect()
    }

    fn ensure_capacity(&self) -> Result<()> {
        if self.sessions.len() >= self.config.max_sessions {
            Err(anyhow!("max sessions reached"))
        } else {
            Ok(())
        }
    }

    fn spawn_default_local(&mut self) -> Result<()> {
        self.spawn_local(Some("main".into()))
    }

    fn spawn_session(&mut self, kind: SessionKind, title: String, launch: ShellLaunch) -> Result<()> {
        let id = self.id_gen.fetch_add(1, Ordering::SeqCst);
        let (session, handle) = ShellSession::spawn(
            id,
            title.clone(),
            kind.clone(),
            launch,
            &self.pty_system,
        )?;
        tokio::spawn(handle);
        let metadata = SessionMetadata { id, title, kind };
        self.sessions.push(SessionHandle { metadata, session });
        self.active = self.sessions.len() - 1;
        Ok(())
    }
}

impl SessionKind {
    pub fn label(&self) -> String {
        match self {
            SessionKind::Local => "local".to_string(),
            SessionKind::Remote { host, .. } => format!("remote:{}", host),
        }
    }
}
