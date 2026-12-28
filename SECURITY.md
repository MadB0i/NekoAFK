# Security Policy

## Reporting a Vulnerability

Please do **not** open a public GitHub issue for security or privacy vulnerabilities.
Use GitHub's private advisory form instead:
<https://github.com/MadB0i/NekoAFK/security/advisories/new>

Include a concise description, reproduction steps, and affected version. Please
strip any prompts, tokens, source code, or private file paths before reporting.

## Security & Privacy Model

- **Zero network surface:** NekoAFK opens no TCP/UDP listeners, makes no cloud calls, and uses a strict WebView CSP (`connect-src ipc: http://ipc.localhost`).
- **Sanitized local spool:** Agent bridges emit only schema-v1 classifications, bounded tool labels, timestamps, and counts into `%LOCALAPPDATA%\com.nekoafk.desktop\bridge\queue`. Prompts, source contents, and tool outputs are never transmitted.
- **Trust boundary:** The local spool queue is **not** a security boundary against arbitrary programs already running as the same Windows user. On Windows NTFS, access relies on the per-user `%LOCALAPPDATA%` directory ACL (POSIX `0o600` mode bits do not enforce ACLs on Windows).
- **Hardened verification sandbox:** Local verification runs inside a Windows Job Object (`JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE`) spawned with `CREATE_SUSPENDED` prior to assignment and resumed only after isolation succeeds. Completion claims require unchanged source fingerprints before celebration.
- **Filesystem hardening:** Spool ingestion enforces queue filename matching, `symlink_metadata` checks, and bounded 16 KiB reads. Fingerprint walking and bridge installers reject symlinks and NTFS reparse points. Verification log reads are bounded to the last 128 KiB.
- **Redacted diagnostics:** Lifecycle logs and Rust panic hooks exclude prompts, file paths, command payloads, and exception messages.
