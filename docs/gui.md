# HyperPrompt GUI Overview

## Launching
- Run `hyperprompt --gui` or issue the `:welcome` command from the prompt to open the welcome screen.
- The GUI is controlled with the keyboard:
  - `Enter`: continue into the interactive prompt
  - `p`: toggle the command palette overlay
  - `q` / `Esc`: exit the GUI

## Layout
1. **Hero Header** – gradient title and tagline rendered with the configured accent color.
2. **Quick Tips** – actionable guidance for launching the prompt, toggling the palette, and exiting.
3. **Action Cards** – buttons for starting a session, opening configuration, and launching tutorials.
4. **Status Footer** – live CPU / memory telemetry and contextual hints.
5. **Command Palette (optional)** – searchable command list derived from the registry.

## Customisation
- Configure GUI behaviour in the `gui` block of `config.yaml`:
  ```yaml
  gui:
    show_on_launch: true
    accent: "magenta"
  ```
- Supported accent values: `red`, `green`, `blue`, `yellow`, `magenta`, `cyan`, `white`.

## Commands
- `welcome` or `:welcome`: reopen the welcome screen without leaving the prompt.
- `config` or `:config`: print the active configuration file path.
- `tutorials` or `:tutorials`: display the tutorials information banner.

## Troubleshooting
- If the GUI fails to render, the terminal is automatically restored; the warning is logged via tracing.
- Ensure your terminal supports ANSI escape codes and the `crossterm` backend (Windows 10+, macOS, Linux).
