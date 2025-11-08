# HyperPrompt

HyperPrompt is a cross-platform, high-performance terminal prompt designed for power users, operators, and SRE workflows. Built in Rust with an async architecture, it delivers sub-10 ms responsiveness, rich telemetry, Git-aware prompts, and an extensible plugin model.

## Key Features
- **Async REPL Engine** – TokIO-powered command loop with Reedline for history, completions, and hints.
- **Telemetry-Aware Prompt** – Live CPU and memory badges, Git status segments, and contextual prompt symbols.
- **Welcome GUI** – Ratatui-based full-screen welcome experience with quick actions, command palette, and telemetry footer.
- **Configurable** – YAML/JSON configuration with prompt, history, GUI, shell, session, and remote sections.
- **Command Registry** – Scans `$PATH` for executables to enrich completions and upcoming command palette features.
- **Extensible Roadmap** – Design docs in `docs/design/` outline shell embedding, session management, and remote connections.

## Project Layout
```
codegreen/
├── hyperprompt/        # Rust crate containing the CLI, engine, GUI, and modules
│   ├── src/
│   │   ├── config.rs   # Configuration structures and loader
│   │   ├── engine.rs   # HyperPrompt engine orchestrating REPL and built-in commands
│   │   ├── gui.rs      # Welcome screen implementation (ratatui + crossterm)
│   │   ├── registry.rs # Command registry scanning PATH executables
│   │   ├── shell.rs    # PTY-backed shell session scaffolding (in progress)
│   │   ├── session.rs  # Session manager skeleton for tabs/splits (in progress)
│   │   ├── telemetry.rs# Telemetry collector for CPU/memory snapshots
│   │   └── ui.rs       # Prompt renderer with telemetry and Git segments
│   ├── Cargo.toml      # Dependencies (crossterm, ratatui, reedline, sysinfo, git2, clap)
│   └── Cargo.lock
└── docs/
    ├── hyperprompt_design.md   # Vision, architecture, and roadmap
    ├── gui.md                  # Welcome GUI usage and customization guide
    ├── qa_plan.md              # Comprehensive QA and test strategy
    └── design/
        ├── shell_sessions.md       # Shell embedding architecture
        ├── session_management.md   # Session manager architecture
        └── remote_connections.md   # Remote connection design
```

## Getting Started
### Prerequisites
- Rust toolchain (stable) – install via `rustup`.
- For Linux/macOS: ensure `$HOME/.cargo/bin` is on PATH.
- For Windows: use Windows Terminal or PowerShell with ANSI support.

### Build & Run
```bash
cd hyperprompt
cargo fmt
cargo clippy --all-targets --all-features -- -D warnings
cargo test
cargo run -- --gui   # Launch welcome experience
cargo run            # Start HyperPrompt REPL
```

### Configuration
Default config resides in the OS-specific config directory (`dirs` crate). Example `hyperprompt.yaml`:
```yaml
prompt:
  prompt_symbol: "❯"
  show_telemetry_badges: true
  git_segment:
    show_branch: true
    show_status: true
history:
  max_entries: 5000
  autosync: true
gui:
  show_on_launch: true
  accent: "cyan"
shell:
  default_shell: "/bin/zsh"
  login: true
  env_files:
    - ".env"
session:
  max_sessions: 8
  auto_reconnect: true
remote:
  known_hosts:
    - "prod.example.com"
  default_user: "deploy"
```

## QA & Testing
Refer to `docs/qa_plan.md` for the detailed test matrix covering functional, integration, performance, and cross-platform checks. CI scripts should run `cargo fmt`, `cargo clippy`, and `cargo test` at minimum.

## Roadmap Highlights
- **Shell Embedding** – Replace per-command execution with persistent PTY shells.
- **Session Multiplexing** – Tabs/splits, layout persistence, and background session management.
- **Remote Connections** – SSH/mosh integration with credential handling and profiles.
- **Plugin Ecosystem** – WASM/native plugin host with capability controls.

Contributions and design discussions are welcome via issues and docs. HyperPrompt aims to become a full-featured terminal environment with observability and automation at its core.
