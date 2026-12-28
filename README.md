<div align="center">

# NekoAFK

**A lightweight, privacy-first Windows desktop companion & AFK HUD for local AI coding agents.**

*Zero API keys. Zero open ports. Never celebrates until your real local tests pass.*

<p>
  <a href="https://github.com/MadB0i/NekoAFK/actions/workflows/ci.yml"><img src="https://github.com/MadB0i/NekoAFK/actions/workflows/ci.yml/badge.svg" alt="CI" /></a>
  <a href="https://github.com/MadB0i/NekoAFK/releases/tag/v0.2.0"><img src="https://img.shields.io/github/v/release/MadB0i/NekoAFK?label=release&color=d4910f" alt="Latest Release" /></a>
  <a href="https://github.com/MadB0i/NekoAFK/releases/tag/v0.2.0"><img src="https://img.shields.io/badge/installer-3.01%20MB%20NSIS-28715e" alt="Installer Size" /></a>
  <img src="https://img.shields.io/badge/platform-Windows%2010%2F11-0078D4" alt="Windows 10/11" />
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-MIT-62645e" alt="MIT License" /></a>
</p>

<p>
  <a href="https://github.com/MadB0i/NekoAFK/releases/latest/download/NekoAFK_0.2.0_x64-setup.exe"><strong>Download Windows Installer (3.01 MB)</strong></a>
  &nbsp;&middot;&nbsp;
  <a href="assets/nekoafk-demo.mp4"><strong>Watch 15s HD Video (MP4)</strong></a>
  &nbsp;&middot;&nbsp;
  <a href="#supported-agents">Supported Agents</a>
  &nbsp;&middot;&nbsp;
  <a href="SECURITY.md">Security Model</a>
</p>

<br />

<img src="assets/nekoafk-demo.gif" width="840" alt="NekoAFK v0.2.0 15-second live demo showcasing multi-agent telemetry, AFK permission alerts, independent verification, and Kuro sleep mode" />

<sub><em>15-second walkthrough rendered directly from real NekoAFK v0.2.0 WebView2 surfaces &mdash; <a href="assets/nekoafk-demo.mp4">download crisp 1280&times;720 MP4 (1.0 MB)</a>.</em></sub>

</div>

---

## Why NekoAFK?

| Privacy-First by Design | Independent Local Proof | Built for Real AFK |
|:---|:---|:---|
| Zero TCP/UDP ports, zero cloud calls, zero model keys. Bridges emit only sanitized event types and counts via a local spool queue &mdash; never prompts, source code, or tool output. | Completion claims stay **unverified** until a configured local check exits `0` inside a `CREATE_SUSPENDED` Windows Job Object with an unchanged source fingerprint. | Speech bubble, Windows toast notification, **Focus workspace IDE** button, Windows sign-in autostart, and optional opt-in HTTPS phone ping (`ntfy.sh` / Discord / Slack). |

---

## Meet Your Companions

Three desktop companions sharing the same live agent state machine, interactive petting sparkles, reduced motion support, and 30 Hz frame pacing:

| **Neko** &mdash; Midnight Cat | **Nova** &mdash; Floating Robot | **Kuro** &mdash; Anime Catgirl | **Live Progress HUD** |
|:---:|:---:|:---:|:---:|
| <img src="assets/neko-showcase.gif" width="200" alt="Neko Midnight Cat" /> | <img src="assets/nova-showcase.gif" width="200" alt="Nova Floating Robot" /> | <img src="assets/kuro-showcase.gif" width="200" alt="Kuro Anime Catgirl" /> | <img src="assets/live-hud.gif" width="240" alt="Live Progress HUD" /> |
| *Articulated SVG rig &amp; 12 seeded acting clips* | *Floating bot rig with keyboard &amp; lens props* | *WebP 2D puppet rig (0.76 MB) &amp; mood overlays* | *Docked progress overlay with edge avoidance* |

---

## Inside v0.2.0

### Desktop Surfaces & Settings

| Multi-Agent Dock (Active) | Multi-Agent Dock (Verified) | Quick Verification Presets |
|:---:|:---:|:---:|
| <img src="assets/screenshots/telemetry-dock.png" width="250" alt="Multi-agent telemetry dock showing OpenCode, Antigravity, and Claude Code" /> | <img src="assets/screenshots/telemetry-dock-verified.png" width="250" alt="Telemetry dock after independent local verification passed" /> | <img src="assets/screenshots/settings-verification.png" width="340" alt="Auto-detected verification presets in Light Mode" /> |

| Built-in Integrations (Dark Mode) | Companion Picker (Dark Mode) |
|:---:|:---:|
| <img src="assets/screenshots/settings-integrations.png" width="420" alt="1-click integrations for OpenCode, Antigravity, Claude Code, Cursor, and Codex" /> | <img src="assets/screenshots/settings-character.png" width="420" alt="Nova, Neko, and Kuro instant companion selector in Dark Mode" /> |

### Kuro Expressive Mood States

| Permission Needed | Thinking / Planning | Locally Verified | Offline Sleeping |
|:---:|:---:|:---:|:---:|
| <img src="assets/screenshots/kuro-permission.png" width="190" alt="Kuro permission alert overlay" /> | <img src="assets/screenshots/kuro-planning.png" width="190" alt="Kuro planning thinking dots" /> | <img src="assets/screenshots/kuro-verified.png" width="190" alt="Kuro verified celebration" /> | <img src="assets/screenshots/kuro-offline.png" width="190" alt="Kuro offline sleeping Zzz overlay" /> |

---

## Supported Agents

| Agent / IDE | Integration | Setup |
|:---|:---|:---|
| **OpenCode** | Built-in Plugin | 1-click install from **Settings &rarr; Agent connections** (`.opencode/plugins/nekoafk.js`) |
| **Google Antigravity** | Managed Transcript Watcher | 1-click **Start watcher** inside Settings (bundled standalone watcher, zero prompts read) |
| **Claude Code** | Built-in Native Hooks | 1-click **Install hooks** into `~/.claude/settings.json` (automatic backup + safe merge) |
| **Cursor** | Built-in Native Hooks | 1-click **Install hooks** into `~/.cursor/hooks.json` (`afterFileEdit`, shell, `stop`) |
| **OpenAI Codex CLI** | Built-in Native Hooks | 1-click **Install hooks** into `~/.codex/hooks.json` (run `/hooks` once in Codex to trust) |
| **Windsurf** | SDK / Manual Adapter | Programmatic bridge (`integrations/windsurf/nekoafk-windsurf.mjs`, `WindsurfBridge`) |
| **Zai** | SDK / Manual Adapter | Programmatic bridge (`integrations/zai/nekoafk-zai.mjs`, `ZaiBridge`) |

---

## Quick Install

### Option 1 &mdash; Windows Installer (Recommended)

1. Download **`NekoAFK_0.2.0_x64-setup.exe`** (3.01 MB) from the [v0.2.0 Release](https://github.com/MadB0i/NekoAFK/releases/tag/v0.2.0).
2. *(Optional)* Verify integrity against `SHA256SUMS.txt`.
3. Launch **NekoAFK**, follow the 60-second Quick Start card, pick a companion, and connect your agent in one click.

> A portable standalone executable (`nekoafk-windows-x64.exe`, 10.68 MB) is also attached to every release.

### Option 2 &mdash; Build from Source

**Prerequisites:** Windows 10/11 (64-bit), Node.js 18+, Rust stable (MSVC) + Visual Studio Build Tools, WebView2 runtime.

```powershell
git clone https://github.com/MadB0i/NekoAFK.git
cd NekoAFK
npm ci
npm run desktop               # Development mode
npm run build                 # TypeScript + Vite production bundle (~0.91 MB)
npx tauri build --no-bundle   # Standalone exe: src-tauri/target/release/nekoafk.exe
npm run package               # NSIS installer
```

---

## Highlights & Specs

<details>
<summary><strong>Architecture &amp; Security Guarantees</strong></summary>

- **Tech Stack:** Tauri 2, Rust (`state.rs`, `windows.rs`, `commands.rs`, `poller.rs`, `model.rs`, `storage.rs`, `verification.rs`, `afk.rs`, `progress.rs`, `diagnostics.rs`), TypeScript, Vite, Web Audio API.
- **Zero-Escape Verification Sandbox:** Child processes spawn with `CREATE_SUSPENDED`, attach to a `JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE` Windows Job Object, and resume only after isolation succeeds.
- **Hardened Local Spool:** Strict queue filename validation, `symlink_metadata` / NTFS reparse-point rejection, bounded 16 KiB event reads, 128 KiB bounded log tail reads, `+5s` clock-skew clamping, normalized workspace session keys, and 15s `auto_verify` cooldowns.
- **Opt-In Remote Alerts:** Disabled by default. Public HTTPS only (blocks `http://`, credentials-in-URL, loopback, link-local, and RFC 1918 targets), env-var passed with zero shell interpolation, and 1/15s rate-limited.
- **Accessibility &amp; Contrast:** Explicit **System / Light / Dark** mode with WCAG AAA dark accent contrast (`--accent-ink`), 4 accent themes (`Amber`, `Cyan`, `Emerald`, `Sakura`), keyboard focus indicators, reduced motion support, and **0 `axe-core` violations** across all 4 surfaces.
- **Least-Privilege Capabilities:** Window drag permissions scoped strictly to `neko` and `telemetry` (`capabilities/draggable.json`).
- **Redacted Diagnostics:** Panic hooks and lifecycle logs exclude file paths, prompts, command payloads, and exception messages.

</details>

<details>
<summary><strong>Running the Test Suite</strong></summary>

```powershell
npm test                                                         # 25 JS & bridge tests
cargo fmt --manifest-path src-tauri/Cargo.toml -- --check        # Formatting check
cargo clippy --manifest-path src-tauri/Cargo.toml -- -D warnings # Zero-warning lint gate
cargo test --manifest-path src-tauri/Cargo.toml                  # 55 Rust & red-team tests
```

</details>

---

<div align="center">

[Changelog](CHANGELOG.md) &nbsp;&middot;&nbsp;
[Security Policy](SECURITY.md) &nbsp;&middot;&nbsp;
[Contributing](CONTRIBUTING.md) &nbsp;&middot;&nbsp;
[MIT License](LICENSE)

<sub>Built with care by <a href="https://github.com/MadB0i">Rupjyoti Talukdar</a></sub>

</div>
