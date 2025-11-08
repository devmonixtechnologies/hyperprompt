# Remote Connection Architecture

## Objectives
- Provide seamless SSH (initially) and pave the way for mosh/other transports.
- Manage credentials securely, respecting OS keychains where possible.
- Integrate remote sessions with SessionManager and ShellManager (treated as `SessionKind::Remote`).
- Support persistent connection profiles, command palette actions, and scripted automation.

## Core Concepts
1. **RemoteConfig** (existing) – seeds known hosts, default user.
2. **ConnectionProfile** – user-defined entries (alias, host, port, user, identity file, jump host).
3. **RemoteManager** – handles profile storage, credential lookup, connection lifecycle.
4. **Transport Abstraction** – trait to encapsulate SSH, future mosh/WebSocket transports.
5. **Credential Store** – interface for storing/retrieving secrets; default to local file with optional OS keychain integration.
6. **RemoteShellLaunch** – constructs ShellLaunch::Remote with `ssh` command or direct libssh2 integration.

## Workflow
1. User runs `:ssh prod` or selects profile via command palette.
2. RemoteManager resolves profile: host, user, port, identity.
3. Credential prompt (if needed) executed via secure input mask.
4. Transport establishes channel:
   - Phase 1: CLI: shell out to `ssh` binary using `CommandBuilder`.
   - Phase 2: Libssh2 integration for fine-grained control (port forwarding, keepalives).
5. ShellManager spawns session with returned ShellLaunch.
6. SessionManager tracks it as `SessionKind::Remote { host, user }`.
7. Telemetry collects latency (via ping), connection status, reconnect attempts.

## Profiles & Storage
```yaml
profiles:
  prod:
    host: prod.example.com
    user: deploy
    port: 22
    identity: ~/.ssh/deploy_ed25519
  staging:
    host: 10.20.30.40
    forward_agent: true
```
- Stored under `~/.config/hyperprompt/remotes.yaml`.
- Support inline prompts (e.g., ask for OTP) via callback interface.

## Credential Handling
- Default: rely on SSH agent / native client (no secret storage).
- Optional pluggable stores: passphrase encrypted file, macOS keychain, Windows Credential Manager.
- Provide audit logging for connection attempts (timestamp, profile used, success/failure).

## Advanced Features (Future)
- Port forwarding: specify local/remote forwards in profile.
- Mosh transport: fallback when latency high (requires UDP negotiation).
- Session sharing: invite other HyperPrompt users via secure tunnel.

## Error Handling
- Connection failures surface notifications with actionable hints.
- Auto-reconnect policy controlled by SessionConfig.auto_reconnect (with backoff).
- Detect host key mismatches; prompt user to accept/deny and update known_hosts.

## Roadmap
1. Implement profile loader + CLI command `:ssh` to list/connect.
2. Phase 1 transport: shell out to system `ssh` (simple, portable).
3. Integrate remote sessions into SessionManager/ShellManager.
4. Add credential prompts, known_hosts validation.
5. Investigate libssh2 or `thrussh` for built-in transport.
