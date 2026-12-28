# NekoAFK

[![CI](https://github.com/MadB0i/NekoAFK/actions/workflows/ci.yml/badge.svg)](https://github.com/MadB0i/NekoAFK/actions/workflows/ci.yml)
[![Release](https://img.shields.io/github/v/release/MadB0i/NekoAFK?include_prereleases&label=release)](https://github.com/MadB0i/NekoAFK/releases)
[![Platform](https://img.shields.io/badge/platform-Windows%2010%2F11-0078D4)](https://github.com/MadB0i/NekoAFK)
[![License: MIT](https://img.shields.io/badge/license-MIT-amber.svg)](LICENSE)

A lightweight, privacy-first Windows desktop companion and AFK HUD for local AI coding agents. Built with Tauri 2, Rust, and TypeScript.

---

## Live Demonstration & Companions

Choose between three desktop companions that react to your AI coding agent's real observed workflow:

| **Neko** &mdash; Midnight Cat | **Nova** &mdash; Floating Robot | **Kuro** &mdash; Anime Catgirl | **Telemetry & Live HUD** |
|:---:|:---:|:---:|:---:|
| <img src="assets/neko-showcase.gif" width="220" alt="Neko (Midnight Cat) Showcase Animation" /> | <img src="assets/nova-showcase.gif" width="220" alt="Nova (Floating Robot) Showcase Animation" /> | <img src="assets/kuro-showcase.gif" width="220" alt="Kuro (Anime Catgirl) Showcase Animation" /> | <img src="assets/live-hud.gif" width="280" alt="Live Progress HUD Animation" /> |
| *Articulated SVG rig &amp; seeded clips* | *Floating robot rig &amp; keyboard props* | *Optimized WebP 2D puppet rig (30 Hz paced)* | *Plan progress &amp; local verification* |

---

## Key Features (v0.2.0)

- **Three Companions with State Parity**: **Neko**, **Nova**, and **Kuro** react to editing, planning, testing, building, permissions, failures, offline states, and verified completions — with interactive petting, reduced motion support, and single-surface procedural Web Audio chimes.
- **AFK Alerts & Focus**: Optional Windows toast notifications, a compact companion speech bubble, and a one-click **Focus workspace IDE** action on the companion, HUD, dock, and tray.
- **Multi-Agent Parallel Strip**: Switch between simultaneous sessions across OpenCode, Antigravity, and Claude Code directly inside the telemetry dock.
- **One-Click Setup & Presets**:
  - First-run quick-start card inside Settings.
  - Built-in installers / managed watcher for **OpenCode**, **Google Antigravity**, and **Claude Code**.
  - Auto-detected verification presets (`npm`/`pnpm`/`yarn`/`bun test`, `cargo test`, `pytest`, `go test ./...`, `dotnet test`) saved per workspace profile.
- **Theme & Color Mode Parity**: Explicit **System / Light / Dark** selector plus four accent themes (`Amber`, `Cyan`, `Emerald`, `Sakura`) with matching glows and opaque companion backgrounds.
- **Zero-Network Local IPC & Hardened Sandbox**:
  - Atomic filesystem spool queue (`%LOCALAPPDATA%\com.nekoafk.desktop\bridge\queue`) with strict filename filtering, symlink/reparse rejection, bounded reads, and clock-skew clamping.
  - Verification executes inside a Windows Job Object spawned with `CREATE_SUSPENDED` before assignment (zero escape window), rate-limited `auto_verify`, double source fingerprinting, and bounded log reading.
  - Redacted local lifecycle diagnostics — never records prompts, source code, tool output, file paths, or panic messages.

---

## Supported Agent Integrations

| Agent / IDE | Status | Setup |
|:---|:---|:---|
| **OpenCode** | Built-in Plugin | 1-click install from **Settings → Agent connections** (writes `.opencode/plugins/nekoafk.js`) |
| **Google Antigravity** | Managed Transcript Watcher | 1-click **Start watcher** from **Settings → Agent connections** (or run `integrations/antigravity/nekoafk-antigravity.mjs`) |
| **Claude Code** | Built-in Native Hooks | 1-click **Install hooks** from **Settings → Agent connections** (merges `~/.claude/settings.json` with backup) |
| **Cursor** | SDK / Manual Adapter | Programmatic bridge (`integrations/cursor/nekoafk-cursor.mjs`, `CursorBridge`) |
| **Windsurf** | SDK / Manual Adapter | Programmatic bridge (`integrations/windsurf/nekoafk-windsurf.mjs`, `WindsurfBridge`) |
| **OpenAI Codex** | SDK / Manual Adapter | Programmatic bridge (`integrations/codex/nekoafk-codex.mjs`, `CodexBridge`) |
| **Zai** | SDK / Manual Adapter | Programmatic bridge (`integrations/zai/nekoafk-zai.mjs`, `ZaiBridge`) |

---

## Quickstart

### Prerequisites

- Windows 10 or 11 (64-bit)
- Node.js (v18+)
- Rust toolchain (stable MSVC) + Visual Studio Build Tools (for building from source)
- Microsoft Edge WebView2 runtime (standard on Windows 10/11)

### Development

```powershell
npm ci
npm run desktop
```

### Production Build & Installer

```powershell
npm run build
npx tauri build --no-bundle   # Standalone binary: src-tauri/target/release/nekoafk.exe
npm run package               # NSIS installer
```

---

## Test Suite

```powershell
npm test                                               # JavaScript & bridge unit tests (24 tests)
cargo fmt --manifest-path src-tauri/Cargo.toml -- --check
cargo clippy --manifest-path src-tauri/Cargo.toml -- -D warnings
cargo test --manifest-path src-tauri/Cargo.toml        # Rust unit & red-team tests
```

---

## Privacy & Safety Model

1. **No Sensitive Content**: Prompts, file contents, tool output, and LLM responses are never sent to NekoAFK. Only sanitized event classifications, bounded tool labels, and counts travel locally.
2. **Independent Local Verification**: Agent completion claims remain `claimed` (unverified) until a configured local check exits `0` with an unchanged source fingerprint and zero lingering child processes.
3. **No Open Ports**: Zero TCP/UDP listeners, zero API keys, and strict WebView CSP (`connect-src ipc: http://ipc.localhost`).

---

## Contributing, Security & License

- See [CONTRIBUTING.md](CONTRIBUTING.md) for local setup and PR checks.
- See [SECURITY.md](SECURITY.md) for vulnerability reporting and the full threat model.
- See [CHANGELOG.md](CHANGELOG.md) for version history.
- Licensed under the [MIT License](LICENSE).
