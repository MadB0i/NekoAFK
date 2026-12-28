# Changelog

All notable changes to NekoAFK are documented here.

## [0.2.0] - 2026-12-28

### Added
- Real native **Claude Code** hook integration (`--hook` stdin mapper + 1-click Settings installer/uninstaller with automatic backup).
- Host-managed **Google Antigravity** transcript watcher (`Start`/`Stop` toggle inside Settings, standalone bundled script embedded in the binary).
- **AFK alerts:** Windows toast notifications (cooldown-throttled, XML-escaped), companion speech bubble, and **Focus workspace IDE** button across companion, HUD, dock, and tray.
- **Multi-agent parallel session strip** inside the telemetry dock.
- **Auto-detected verification presets** (`npm`/`pnpm`/`yarn`/`bun test`, `cargo test`, `pytest`, `go test ./...`, `dotnet test`) and per-workspace saved verification profiles.
- Explicit **System / Light / Dark** color mode selector synced with native window themes and opaque companion backgrounds.
- First-run quick-start onboarding card and per-window least-privilege Tauri capability split (`desktop.json`, `draggable.json`).
- Automated GitHub Release workflow (`release.yml`), Dependabot config, issue/PR templates, `SECURITY.md`, and `CONTRIBUTING.md`.

### Fixed
- **Windsurf** adapter support added to Rust `SUPPORTED_ADAPTERS`, `adapter_display_name()`, and `progress.rs`.
- **Antigravity bridge:** matched start/end operation IDs (fixing permanently blocked verification), preserved `null` for unknown exit codes, stopped mapping `USER_INPUT` to `writing`, made entrypoint check Node 18+ compatible, added dynamic transcript switching and line-buffered JSONL reading.
- **Sound & lifecycle:** chimes play on the companion surface only (eliminating overlapping audio), added permission chime, wired `playClick()`, and added `destroy()` cleanup for `Character` and `KuroCharacter`.
- **Settings isolation:** clicking companion cards uses targeted `set_character` without stomping unrelated unsaved form fields; dock companion switch handles errors cleanly.
- **Red-team hardening:** redacted Rust panic hook (no file path/message leaked), closed Job Object spawn race with `CREATE_SUSPENDED`, added symlink/reparse-point rejection across spool/storage/installers, tightened clock-skew clamping, added `auto_verify` revision/cooldown rate limiting, bounded verification log reads, normalized workspace session keys, and recovered cleanly from poisoned mutexes.
- **UI & theme polish:** defined `--font-medium`, replaced hardcoded amber glows with `--accent-glow`, and replaced hardcoded `OpenCode` copy with active adapter names.

### Changed
- Converted Kuro assets from PNG (13.15 MB) to optimized WebP with cropped eye-blink overlays (**0.76 MB**, −94.2%), cutting `dist/` from ~13.8 MB to **0.90 MB** and `nekoafk.exe` from 22.19 MB to **10.67 MB**.
- Added **Kuro** state parity (`offline`/`closed`, `permission`, `planning`, `quiet`) with 30 Hz frame pacing.
- Modularized `src-tauri/src/main.rs` into `state.rs`, `windows.rs`, `commands.rs`, and `poller.rs`.
- Removed legacy `archive/`, `.artifacts/`, `.zcode/`, and obsolete archive scripts.

## [0.1.0] - 2026-11-23

- Initial Tauri 2 desktop companion with Nova, Neko, and Kuro rigs, OpenCode local plugin, live progress HUD, telemetry dock, and local Windows Job Object verification.
