# Shell Embedding Architecture

## Goals
- First-class support for embedded login shells (bash, zsh, fish, powershell).
- Consistent PTY lifecycle management across Unix and Windows.
- Layered abstractions to reuse transport for local shells, remote shells (SSH), future container shells.
- Environment persistence (rc sourcing, workspace overrides) with minimal surprises.
- Asynchronous IO bridge that integrates with existing REPL and telemetry subsystems.

## Core Components
1. **ShellConfig (existing)** – default shell command, login flag, env file paths.
2. **ShellLaunch** (new) – normalized launch request (program, args, env, login).
3. **ShellSession** (new) – wraps PTY pair, child process, writer, async reader task.
4. **ShellManager** (new) – coordinates lifecycle: spawn, resize, focus, terminate.
5. **IO Bridge** – Tokio tasks to shuttle PTY bytes into session buffers and UI.
6. **History/Telemetry Hooks** – capture executed commands, durations, exit codes.

## Flow
1. Engine receives `:shell` command (or startup default).
2. ShellManager resolves ShellLaunch using `ShellConfig` + user overrides.
3. Portable PTY system opens master/slave pair.
4. `CommandBuilder` configured with login flags, env, working directory.
5. Child spawned; ShellSession stores writer, child handle, metadata.
6. Output task reads from PTY, pushes into session buffer/state store.
7. Engine dispatches input to active ShellSession.
8. On session close: gracefully terminate child, flush buffers, persist scrollback.

## Environment Handling
- Detect shell program: `$SHELL` env, config defaults, fallback to `/bin/sh` or `cmd.exe`.
- Login flag toggles: `--login` for bash/sh, `-l` for zsh, `pwsh -l`, `cmd /k` equivalent.
- `env_files`: load `.env`, workspace overrides, and apply key=value pairs to CommandBuilder.
- Optional per-session env edits via future UI.

## Cross-Platform Notes
- Unix: portable-pty uses forkpty; ensure `winsize` updates on resize.
- Windows: prefer ConPTY (Win10 1809+); fallback to winpty for older hosts.
- Abstract OS-specific differences behind ShellManager.

## Error Handling
- Propagate spawn errors with actionable messages (missing shell, permissions).
- Reconnect options (auto-restart per SessionConfig.auto_reconnect).
- Clean termination when user closes session (send SIGHUP/CTRL_BREAK).

## Next Steps
- Implement `ShellManager` in `engine` and wire into command loop.
- Replace command execution path with active shell session by default.
- Add tests for ShellLaunch resolution, environment application, spawn failure.
