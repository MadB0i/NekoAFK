## Summary

Briefly describe what changed and why.

## Type of Change

- [ ] Bug fix
- [ ] New feature
- [ ] Security / red-team hardening
- [ ] UI / asset / performance polish
- [ ] Docs / CI / chore

## Verification Checklist

- [ ] `npm test` passes
- [ ] `npm run build` passes
- [ ] `cargo fmt --manifest-path src-tauri/Cargo.toml -- --check` passes
- [ ] `cargo clippy --manifest-path src-tauri/Cargo.toml -- -D warnings` passes
- [ ] `cargo test --manifest-path src-tauri/Cargo.toml` passes
- [ ] No prompts, secrets, raw file contents, or private paths added to logs/events
