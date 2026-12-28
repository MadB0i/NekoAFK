# Contributing to NekoAFK

Thanks for helping improve NekoAFK!

## Prerequisites

- Windows 10 or 11 (64-bit)
- Node.js 18+ (20+ recommended)
- Rust stable toolchain (MSVC) with `clippy` and `rustfmt`
- Visual Studio Build Tools (Desktop development with C++)

## Local Development

```powershell
npm ci
npm run desktop
```

## Required Checks Before Opening a PR

```powershell
npm test
npm run build
cargo fmt --manifest-path src-tauri/Cargo.toml -- --check
cargo clippy --manifest-path src-tauri/Cargo.toml -- -D warnings
cargo test --manifest-path src-tauri/Cargo.toml
```

## Guidelines

- Follow **Conventional Commits** (`feat:`, `fix:`, `refactor:`, `perf:`, `chore:`, `ci:`, `docs:`).
- Keep changes focused and small; avoid mixing unrelated cleanups into feature PRs.
- Respect the privacy invariants: never emit prompts, source code, tool output, or private paths into the spool queue or diagnostics logs.
- Never claim completion/verification from agent metadata alone — unknown exits stay `null`.
- New agent adapters must be honestly labelled (`Plugin`, `Watcher`, `Hooks`, or `SDK / manual`).
