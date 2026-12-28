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

## v0.2.0 Preview

| Settings (Dark Mode) | Multi-Agent Telemetry Dock | Quick Verification Presets |
|:---:|:---:|:---:|
| <img src="assets/screenshots/settings-panel.png" width="320" alt="NekoAFK v0.2 Settings Dark Mode" /> | <img src="assets/screenshots/telemetry-dock.png" width="230" alt="Multi-Agent Telemetry Dock" /> | <img src="assets/screenshots/verification-presets.png" width="320" alt="Auto-Detected Verification Presets" /> |

| Kuro · Permission Alert | Kuro · Thinking / Planning | Kuro · Offline Sleeping |
|:---:|:---:|:---:|
| <img src="assets/screenshots/kuro-permission.png" width="200" alt="Kuro Permission Needed Overlay" /> | <img src="assets/screenshots/kuro-planning.png" width="200" alt="Kuro Planning Overlay" /> | <img src="assets/screenshots/kuro-offline.png" width="200" alt="Kuro Offline Sleeping Overlay" /> |

---

## Key Features (v0.2.0)

- **Three Companions with State Parity**: **Neko**, **Nova**, and **Kuro** react to editing, planning, testing, building, permissions, failures, offline states, and verified completions — with pet sparkle/heart bursts, smooth switch transitions, Kuro mood overlays (`Zzz`, `!`, thinking dots), reduced motion support, and single-surface procedural Web Audio chimes.
- **Real AFK Utility**:
  - Windows toast notifications, compact companion speech bubble, and a one-click **Focus workspace IDE** button across companion, HUD, dock, and tray.
  - **Optional opt-in HTTPS remote AFK ping** (`ntfy.sh` / Discord / Slack webhooks — **OFF by default**, SSRF-protected, rate-limited, zero prompts/code sent, with a Test Ping button).
  - **Windows sign-in autostart** toggle (`HKCU\...\Run`).
- **Multi-Agent Parallel Strip**: Switch between simultaneous sessions across OpenCode, Antigravity, Claude Code, Cursor, and Codex directly inside the telemetry dock.
- **One-Click Setup & Auto-Detected Presets**:
  - First-run quick-start card inside Settings.
  - Auto-detected verification presets (`npm`/`pnpm`/`yarn`/`bun test`, `cargo test`, `pytest`, `go test ./...`, `dotnet test`) saved per workspace profile.
- **Theme & Color Mode Parity**: Explicit **System / Light / Dark** selector (WCAG AAA contrast checked, zero `axe-core` violations) plus four accent themes (`Amber`, `Cyan`, `Emerald`, `Sakura`).
- **Zero-Network-Default IPC & Hardened Sandbox**:
  - Atomic filesystem spool queue (`%LOCALAPPDATA%\com.nekoafk.desktop\bridge\queue`) with strict filename filtering, symlink/reparse rejection, bounded reads, and clock-skew clamping.
  - Verification executes inside a Windows Job Object spawned with `CREATE_SUSPENDED` prior to assignment (zero escape window), rate-limited `auto_verify`, double source fingerprinting, and bounded log reading.
  - Redacted local lifecycle diagnostics — never records prompts, source code, tool output, file paths, or panic messages.

---

## Supported Agent Integrations

| Agent / IDE | Status | Setup |
|:---|:---|:---|
| **OpenCode** | Built-in Plugin | 1-click install from **Settings → Agent connections** (writes `.opencode/plugins/nekoafk.js`) |
| **Google Antigravity** | Managed Transcript Watcher | 1-click **Start watcher** from **Settings → Agent connections** (or run `integrations/antigravity/nekoafk-antigravity.mjs`) |
| **Claude Code** | Built-in Native Hooks | 1-click **Install hooks** from **Settings → Agent connections** (merges `~/.claude/settings.json` with backup) |
| **Cursor** | Built-in Native Hooks | 1-click **Install hooks** from **Settings → Agent connections** (merges `~/.cursor/hooks.json` with backup) |
| **OpenAI Codex CLI** | Built-in Native Hooks | 1-click **Install hooks** from **Settings → Agent connections** (merges `~/.codex/hooks.json`; run `/hooks` once to trust) |
| **Windsurf** | SDK / Manual Adapter | Programmatic bridge (`integrations/windsurf/nekoafk-windsurf.mjs`, `WindsurfBridge`) |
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
npm test                                               # JavaScript & bridge unit tests (25 tests)
cargo fmt --manifest-path src-tauri/Cargo.toml -- --check
cargo clippy --manifest-path src-tauri/Cargo.toml -- -D warnings
cargo test --manifest-path src-tauri/Cargo.toml        # Rust unit & red-team tests (55 tests)
```

---

## Contributing, Security & License

- See [CONTRIBUTING.md](CONTRIBUTING.md) for local setup and PR checks.
- See [SECURITY.md](SECURITY.md) for vulnerability reporting and the full threat model.
- See [CHANGELOG.md](CHANGELOG.md) for version history.
- Licensed under the [MIT License](LICENSE).
