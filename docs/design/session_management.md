# Session Management Architecture

## Objectives
- Support multiple simultaneous shell sessions within a single HyperPrompt instance.
- Provide tabs (top-level) and splits (nested layout) akin to terminal multiplexers.
- Persist session metadata (layout, active shell, working directory) for restoration.
- Allow background sessions to continue running when not focused.
- Expose keyboard-driven navigation and future GUI controls.

## Building Blocks
1. **SessionManager** (new) – owns collection of `SessionHandle`s, orchestrates focus.
2. **SessionHandle** – metadata struct with ID, title, `ShellSession`, buffers, state flags.
3. **LayoutTree** – hierarchical representation of panes (split nodes, leaf sessions).
4. **SessionStore** – persistence layer storing session snapshots in workspace directory.
5. **Events** – commands like `:tab new`, `:tab close`, `:split horizontal`, `:focus next`.
6. **UI Integration** – ratatui widgets rendering tabs/panes, showing activity indicators.

## Lifecycle
1. `SessionManager::new` bootstraps with default layout (single session).
2. Commands mutate layout tree: new leaf -> new shell session, closing removes leaf.
3. Focus changes emit events so UI can highlight active pane.
4. Layout changes persisted via SessionStore (JSON/TOML) whenever mutated.
5. On restart, SessionManager reconstructs layout by replaying stored state and respawning shell sessions (respecting `SessionConfig.auto_reconnect`).

## Layout Representation
```text
enum LayoutNode {
    Split { axis: Axis, ratio: f32, children: Vec<LayoutNode> },
    Leaf { session_id: SessionId },
}
```
- `Axis::Horizontal` / `Vertical`.
- Ratios determine space allocation; UI recalculates sizes each frame.

## Persistence Model
```json
{
  "sessions": [
    {"id": 1, "title": "api", "kind": "local", "cwd": "/srv/api", "shell": "/bin/zsh"}
  ],
  "layout": { "leaf": 1 },
  "active_session": 1
}
```
- Stored per workspace under `~/.config/hyperprompt/sessions/<workspace>.json`.
- On load, missing shells fallback to defaults; errors logged but do not crash.

## Focus & Navigation
- Tab list (linear) overlays top; splits shown inline.
- Keyboard shortcuts (configurable):
  - `Ctrl+Shift+T` new tab, `Ctrl+W` close tab
  - `Ctrl+Shift+[` / `Ctrl+Shift+]` cycle tabs
  - `Ctrl+Shift+S` split, `Ctrl+Shift+Arrow` move focus
- Future GUI integration: click-to-focus, drag to reorder.

## Background Execution
- Shell sessions stay active even when not focused.
- Output buffered per session; highlight tabs when new output arrives via session state flag.
- Optional auto-scroll or hold when re-entering session.

## Error Handling
- If shell spawn fails, display notification in current pane and keep layout intact.
- When a child exits, mark session as terminated; provide `:restart` to respawn using stored launch data.
- SessionStore write failures log warnings but do not crash (retry on next change).

## Roadmap
1. Implement SessionManager, LayoutTree, SessionStore scaffolding.
2. Replace engine loop to use active session input/output instead of single REPL.
3. Integrate ratatui components for tabs and splits.
4. Persist and restore layout across runs.
5. Extend to support plugin-defined session types (e.g., debug consoles).
