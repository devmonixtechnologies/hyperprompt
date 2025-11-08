# HyperPrompt QA Test Plan

## 1. Scope & Objectives
- Validate stability and usability of the HyperPrompt CLI, GUI welcome screen, and emerging shell/session frameworks.
- Ensure cross-platform parity (Linux, macOS, Windows).
- Detect regressions quickly with automated tests; supplement with structured manual QA.
- Provide confidence gates for future milestones (shell embedding, session manager, remote connections).

## 2. Test Environments
| Environment | Config Notes |
| --- | --- |
| Linux (Ubuntu 22.04) | Default shell `/bin/bash`, GNOME Terminal, stable Rust toolchain |
| macOS (14+) | Shell `/bin/zsh`, Terminal.app & iTerm2 |
| Windows 11 | PowerShell & CMD, Windows Terminal, latest Visual C++ Redistributable |
| CI (GitHub Actions) | Matrix Linux/macOS/Windows runners, headless mode |

## 3. Test Categories

### 3.1 Functional Tests
1. **CLI Parsing**
   - `hyperprompt --help` displays commands and flags.
   - `hyperprompt --gui` launches welcome UI (when available).
   - Invalid flags return appropriate errors.
2. **Configuration Loader**
   - Default config fallback when file missing.
   - JSON/YAML parsing with GUI/shell/session/remote sections.
   - Normalization: zero values replaced with defaults, accent trimming.
3. **GUI Welcome Screen**
   - Rendering of hero header, action cards, status bar.
   - Keyboard interactions: Enter, P, Q/Esc.
   - Command palette toggles correctly and lists completions.
   - Telemetry metrics displayed.
4. **Command Engine**
   - Built-in commands: `welcome`, `config`, `tutorials`, `exit`.
   - External command execution (until shell integration replaces). Christ.
5. **Telemetry Collector**
   - CPU/memory metrics retrieved without panic.
6. **Session/Shell Skeleton (current)**
   - ShellSession spawn error handling.
   - SessionManager default local session creation.

### 3.2 Integration Tests (future-ready)
- PTY-based shell session end-to-end (once integrated).
- Session creation/closing with persistence.
- Remote connection profile resolution and spawn.

### 3.3 Regression Tests
- Historical bugs documented in `CHANGELOG` (once available).
- Ensure CLI flags and key configs remain backwards compatible.

### 3.4 Performance/Stress Tests
- Launch/exit cycles (100 iterations) to detect resource leaks.
- Command execution latency baseline (<50ms echo for simple commands).
- Memory leak detection via `valgrind` (Unix) or Windows Diagnostic Tools.

### 3.5 Cross-Platform Compatibility
- Terminal color/output validation on each OS.
- Path handling for config/history directories (`dirs` crate).
- ConPTY/winpty detection when shell integration arrives.

### 3.6 Accessibility & UX
- High-contrast themes (when implemented).
- Keyboard-only navigation throughout UI.
- Screen-reader compatibility stub plan.

## 4. Test Cases (Representative)

| ID | Area | Steps | Expected |
| --- | --- | --- | --- |
| F-CLI-01 | CLI | Run `hyperprompt --help` | Usage text includes `--gui` flag |
| F-CONF-02 | Config | Provide JSON config with missing accent | accent set to None |
| F-GUI-05 | GUI | Launch, press `p`, navigate list | Palette toggles, retains focus |
| F-ENG-09 | Engine | Run `hyperprompt`, type `:config` | Outputs config filepath |
| F-ENG-10 | Engine | Run `hyperprompt`, type `welcome` | GUI reopens and returns gracefully |
| F-TELE-03 | Telemetry | Simulate snapshot with low memory | Prompt shows correct numbers |
| FUTURE-SHELL-01 | Shell | Spawn shell via SessionManager | PTY running, output mirrored |
| FUTURE-SESSION-03 | Session | Create new tab | Layout updated, session persisted |
| FUTURE-REMOTE-02 | Remote | Connect to test SSH profile | Session launched, host metadata displayed |

## 5. Automation Strategy
- **Unit Tests**: Existing plus added coverage for config/GUI; target >80% for core modules.
- **Integration Tests**: `cargo test --features shell-mock` for PTY simulation (future).
- **CI Pipeline**: GitHub Actions matrix running `cargo fmt`, `cargo clippy`, `cargo test`.
- **Snapshots**: Consider `insta` for verifying prompt/GUI text output.

## 6. Manual QA Checklist (per release)
1. Smoke test CLI and GUI on all OS targets.
2. Validate configuration changes (toggle GUI show_on_launch, accent values).
3. Run extended command flow (`:welcome`, `:tutorials`, external command).
4. Verify telemetry output matches system monitors.
5. Review logs for warnings/errors.
6. Install/uninstall instructions verified.

## 7. Tooling & Dependencies
- `cargo` for Rust unit/integration tests.
- `just` or `make` for consolidated QA commands (future).
- `tmux`, `wezterm` for manual session tests.
- SSH test servers (staging) for remote verification.

## 8. Reporting
- Track test results in GitHub Issues or dedicated QA board.
- Critical bugs: P0/P1, block release.
- Regression log maintained in `docs/qa_report.md` per release.

## 9. Future Enhancements
- Add automated GUI tests (e.g. `ratatui` recordings or terminal snapshot frameworks).
- Performance benchmarking suite via Criterion (command latency, memory usage).
- Fuzz testing for config parser & command parsing.
- Synthetic workload tests once ShellManager and SessionManager are live.
