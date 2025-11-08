# HyperPrompt Design Overview

## 1. Vision & Goals
HyperPrompt is a cross-platform command prompt engineered for power users and SRE-focused workflows. The core goals are:

- **Extreme responsiveness** – sub-10 ms echo for prompt render and command submission using async IO and incremental rendering.
- **Deep observability** – live telemetry (CPU, memory, network) inline with the prompt and on-demand dashboards.
- **Ergonomic automation** – first-class scripting, macros, pipelines, and programmable reactive prompts using a modern configuration language.
- **Extensibility** – modular plugins (WASM & native) with capability sandboxing across Windows, Linux, and macOS.
- **Reliability** – resilient session recovery, durable history, workspace-aware state separation, and deterministic behavior across platforms.

## 2. Target Platforms & Runtime
- **Primary language:** Rust 2021 edition (safety + performance).
- **Runtime:** Async execution using `tokio`. Blocking calls are guarded with task spawning.
- **Terminal backend:** `crossterm` for consistent cross-platform control sequences; `ratatui` for advanced UI panels.
- **Line editing:** `reedline` (Rustyline alternative) offering high-performance completions, colorized hints, and multiline editing.

## 3. High-Level Architecture
```
┌───────────────────────────────────────────────────────────────┐
│                          HyperPrompt                           │
│                                                               │
│  ┌───────────┐   ┌───────────────┐   ┌─────────────────────┐  │
│  │  Config   │   │  Engine       │   │  UI Surface         │  │
│  │  Loader   │→→│  Orchestrator  │→→│  Prompt & Panels     │  │
│  └───────────┘   └───────────────┘   └─────────────────────┘  │
│          ↓             ↓                   ↓                  │
│  ┌──────────────┐ ┌─────────────┐ ┌────────────────────────┐  │
│  │ Capability   │ │ Command     │ │ Telemetry / Metrics     │  │
│  │ Broker       │ │ Router      │ │ Collectors             │  │
│  └──────────────┘ └─────────────┘ └────────────────────────┘  │
│          ↓             ↓                   ↓                  │
│  ┌─────────────┐ ┌───────────────┐ ┌────────────────────────┐ │
│  │ Plugin Host │ │ Executor      │ │ Persistence & History  │ │
│  └─────────────┘ └───────────────┘ └────────────────────────┘ │
└───────────────────────────────────────────────────────────────┘
```

### Key Modules
1. **Config Loader:** Merges user config (TOML/YAML), workspace overrides, and runtime flags. Hot reload via file watcher.
2. **Engine Orchestrator:** Central coordinator; maintains session state, dispatches commands, manages prompts, and telemetry streaming.
3. **Command Router:** Maps command tokens to built-ins, plugins, or external programs. Supports pipelines, background jobs, and retries.
4. **Executor:** Launches processes with sandboxing, per-command resource limits, and async IO bridging.
5. **Plugin Host:** Loads WASM (WASI) modules and native dynamic libraries with capability manifests.
6. **UI Surface:** Prompt renderer + auxiliary panes (e.g., status bar, workspace tree). Uses incremental diff rendering for speed.
7. **Persistence:** Durable history, bookmarks, session snapshots. Stored by workspace, encrypted at rest if configured.

## 4. Feature Matrix (Phase-Oriented)
| Feature | Phase | Notes |
| --- | --- | --- |
| Async REPL with syntax-highlighted prompt | Alpha | Core scaffolding + colored segments (user, git, telemetry) |
| Command auto-completion & suggestions | Alpha | Reedline completion provider backed by command registry |
| Inline telemetry badges (CPU, mem, net) | Alpha | Background collector refreshing status segment |
| Advanced search (fzf-style) | Beta | Native binding with optional fallback to `skim` |
| Task automation DSL | Beta | Starlark or Rhai-based embedded scripting |
| Plugin marketplace integration | Beta | Signed bundles with capability manifests |
| Remote session tunneling | GA | SSH + HTTP tunneling with compression |
| Multi-pane TUI dashboards | GA | Ratatui-based grid with logs, graphs, watchers |

## 5. Cross-Platform Strategy
- Use `dirs` crate for locating config, cache, and data directories per OS.
- Abstraction layer for process spawning, PTY management (`portable-pty` on Unix, `conpty`/`winpty` on Windows).
- Feature-flagged builds for Windows-specific capabilities (e.g., ANSI enablement, Ctrl+Break handling).
- Automated CI pipelines (GitHub Actions) with matrix builds across win/mac/linux.

## 6. Performance Considerations
- Non-blocking IO; command output streaming via async tasks with backpressure.
- Prompt rendering uses memoized segments; re-render only dirty segments (e.g., Git status, telemetry).
- Plugin sandboxing leverages wasm3 or wasmtime with pooled instances for low-latency invocation.
- Memory pools for large buffers, powered by `bytes::BytesMut`.

## 7. Security & Reliability
- Plugin capability manifests enumerating allowed syscalls, env vars, and FS access.
- Config validation with schema + digital signature support.
- Crash-safe history writes using atomic file swaps.
- Sensitive data redaction in logs; audit trail per command.

## 8. Roadmap
1. **Milestone A (Current):** Bootstrapped crate, async REPL, config loader, command registry, telemetry stub.
2. **Milestone B:** Add completions, Git-aware prompt segments, plugin loader skeleton.
3. **Milestone C:** Integrate task automation DSL, remote session management, tunable telemetry dashboards.
4. **Milestone D:** Harden security, release plugin SDK, ship GA.

## 9. Welcome GUI Experience
- **Surface:** Ratatui-driven full-screen mode launched via `hyperprompt --gui` flag or `:welcome` command; leverages Crossterm backend for portability.
- **Layout:** Three-panel grid (hero, quick actions, command palette preview) with animated gradient header and telemetry badges mirrored from prompt.
- **Welcome Messaging:** Rich ANSI gradient title, personalized greeting using OS username, feature highlights carousel, and contextual tips (e.g., detecting Git repo or remote shell).
- **Quick Commands:** Large buttons (keyboard-shortcut aware) for `Start Session`, `Open Config`, `View Logs`, `Launch Tutorials`.
- **Command Palette:** Searchable list derived from `CommandRegistry` plus built-in verbs (e.g., `:ssh`, `:task new`). Supports fuzzy match, badges, and keyboard navigation.
- **Status Footer:** Real-time telemetry (CPU, memory), git summary, and hint bar (keybindings, instructions).
- **Accessibility:** High-contrast theme toggle, screen-reader-friendly labels, configurable color intensity.
- **Extensibility:** Modular widgets enabling plugin-provided cards; each plugin exposes metadata (title, description, actions) rendered automatically.
- **Persistence:** User dismissal stored in config (`gui.show_on_launch` flag) with ability to reopen via command.
