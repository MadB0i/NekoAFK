//! Optional AFK utilities: Windows sign-in autostart and opt-in HTTPS webhook pings.
//! Zero network calls ever happen unless the user explicitly enables `webhook_enabled`
//! and supplies a valid public HTTPS endpoint.
use crate::{model::sanitize_text, verification};
use std::{
    process::{Command, Stdio},
    thread,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WebhookKind {
    Discord,
    Slack,
    Generic,
}

/// Strictly validate opt-in webhook URLs (HTTPS only, no control chars, blocks loopback/link-local/RFC1918 SSRF).
pub fn validate_webhook_url(raw: &str) -> Result<(), String> {
    let url = raw.trim();
    if url.is_empty() {
        return Ok(());
    }
    if url.len() > 512 || url.chars().any(|c| c.is_control() || c.is_whitespace()) {
        return Err("Webhook URL must be a single line under 512 characters".into());
    }
    let Some(rest) = url.strip_prefix("https://") else {
        return Err("Webhook URL must use https://".into());
    };
    let authority = rest.split(['/', '?', '#']).next().unwrap_or("");
    if authority.is_empty() || authority.contains('@') {
        return Err("Webhook URL must have a valid public hostname".into());
    }
    let host = if authority.starts_with('[') {
        authority
            .split(']')
            .next()
            .unwrap_or("")
            .trim_start_matches('[')
    } else {
        authority.split(':').next().unwrap_or("")
    }
    .to_ascii_lowercase();
    if host.is_empty()
        || host == "localhost"
        || host.ends_with(".localhost")
        || host.ends_with(".local")
        || host == "::1"
        || host == "0.0.0.0"
        || is_private_ipv4(&host)
    {
        return Err("Webhook URL cannot target local or private network addresses".into());
    }
    Ok(())
}

fn is_private_ipv4(host: &str) -> bool {
    let parts: Vec<u8> = host
        .split('.')
        .filter_map(|p| p.parse::<u8>().ok())
        .collect();
    if parts.len() != 4 {
        return false;
    }
    matches!(
        (parts[0], parts[1]),
        (10, _) | (127, _) | (169, 254) | (192, 168) | (172, 16..=31) | (0, _)
    )
}

pub fn webhook_kind(url: &str) -> WebhookKind {
    let lower = url.to_ascii_lowercase();
    if lower.starts_with("https://discord.com/api/webhooks/")
        || lower.starts_with("https://discordapp.com/api/webhooks/")
        || lower.starts_with("https://ptb.discord.com/api/webhooks/")
        || lower.starts_with("https://canary.discord.com/api/webhooks/")
    {
        WebhookKind::Discord
    } else if lower.starts_with("https://hooks.slack.com/") {
        WebhookKind::Slack
    } else {
        WebhookKind::Generic
    }
}

pub fn format_webhook_body(kind: WebhookKind, title: &str, body: &str) -> (String, &'static str) {
    let t = sanitize_text(title, 80);
    let b = sanitize_text(body, 160);
    match kind {
        WebhookKind::Discord => (
            serde_json::json!({ "content": format!("**{t}**\n{b}") }).to_string(),
            "application/json",
        ),
        WebhookKind::Slack => (
            serde_json::json!({ "text": format!("*{t}*\n{b}") }).to_string(),
            "application/json",
        ),
        WebhookKind::Generic => (b, "text/plain; charset=utf-8"),
    }
}

/// Dispatch an opt-in HTTPS AFK notification on a background thread.
/// Parameters travel exclusively via environment variables (no shell interpolation).
pub fn send_webhook_async(url: String, title: String, body: String) {
    if url.trim().is_empty() || validate_webhook_url(&url).is_err() {
        return;
    }
    thread::spawn(move || {
        let _ = send_webhook_blocking(&url, &title, &body);
    });
}

pub fn send_webhook_blocking(url: &str, title: &str, body: &str) -> Result<(), String> {
    let trimmed = url.trim();
    if trimmed.is_empty() {
        return Err("Enter an HTTPS webhook URL first".into());
    }
    validate_webhook_url(trimmed)?;
    let kind = webhook_kind(trimmed);
    let (payload, content_type) = format_webhook_body(kind, title, body);
    let safe_title = sanitize_text(title, 80);

    #[cfg(windows)]
    {
        let script = r#"
$ErrorActionPreference = 'Stop'
$url = $env:NEKOAFK_WH_URL
$body = $env:NEKOAFK_WH_BODY
$ctype = $env:NEKOAFK_WH_CTYPE
$headers = @{}
if ($env:NEKOAFK_WH_KIND -eq 'generic' -and $env:NEKOAFK_WH_TITLE) {
    $headers['Title'] = $env:NEKOAFK_WH_TITLE
}
Invoke-RestMethod -Uri $url -Method Post -Body $body -ContentType $ctype -Headers $headers -TimeoutSec 5 | Out-Null
"#;
        let mut cmd = Command::new("powershell.exe");
        verification::hidden(&mut cmd);
        let status = cmd
            .args(["-NoProfile", "-NonInteractive", "-Command", script])
            .env("NEKOAFK_WH_URL", trimmed)
            .env("NEKOAFK_WH_BODY", payload)
            .env("NEKOAFK_WH_CTYPE", content_type)
            .env("NEKOAFK_WH_TITLE", safe_title)
            .env(
                "NEKOAFK_WH_KIND",
                match kind {
                    WebhookKind::Discord => "discord",
                    WebhookKind::Slack => "slack",
                    WebhookKind::Generic => "generic",
                },
            )
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()
            .map_err(|_| "Could not run webhook sender".to_string())?;
        if status.success() {
            Ok(())
        } else {
            Err("Webhook delivery failed. Check the HTTPS URL and network access.".into())
        }
    }
    #[cfg(not(windows))]
    {
        let _ = (payload, content_type, safe_title);
        Err("Webhook sender is supported on Windows".into())
    }
}

#[cfg(windows)]
const RUN_KEY: &str = r"HKCU\Software\Microsoft\Windows\CurrentVersion\Run";
#[cfg(windows)]
const RUN_VALUE: &str = "NekoAFK";

pub fn set_autostart(enabled: bool) -> Result<(), String> {
    #[cfg(windows)]
    {
        let mut cmd = Command::new("reg.exe");
        verification::hidden(&mut cmd);
        if enabled {
            let exe = std::env::current_exe().map_err(|e| e.to_string())?;
            let data = format!("\"{}\"", exe.to_string_lossy());
            let status = cmd
                .args([
                    "add", RUN_KEY, "/v", RUN_VALUE, "/t", "REG_SZ", "/d", &data, "/f",
                ])
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .status()
                .map_err(|e| e.to_string())?;
            if !status.success() {
                return Err("Could not enable Windows sign-in autostart".into());
            }
        } else {
            let _ = cmd
                .args(["delete", RUN_KEY, "/v", RUN_VALUE, "/f"])
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .status();
        }
        Ok(())
    }
    #[cfg(not(windows))]
    {
        let _ = enabled;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn webhook_url_validation_blocks_http_credentials_and_private_targets() {
        assert!(validate_webhook_url("").is_ok());
        assert!(validate_webhook_url("https://ntfy.sh/nekoafk-demo").is_ok());
        assert!(validate_webhook_url("https://discord.com/api/webhooks/123/abc").is_ok());
        assert!(validate_webhook_url("http://ntfy.sh/demo").is_err());
        assert!(validate_webhook_url("https://localhost/hook").is_err());
        assert!(validate_webhook_url("https://127.0.0.1:8080/hook").is_err());
        assert!(validate_webhook_url("https://192.168.1.5/hook").is_err());
        assert!(validate_webhook_url("https://10.0.0.1/hook").is_err());
        assert!(validate_webhook_url("https://169.254.169.254/latest/meta-data").is_err());
        assert!(validate_webhook_url("https://user:pass@ntfy.sh/topic").is_err());
        assert!(validate_webhook_url("https://ntfy.sh/bad\nline").is_err());
    }
    #[test]
    fn webhook_formats_match_discord_slack_and_ntfy() {
        assert_eq!(
            webhook_kind("https://discord.com/api/webhooks/1/2"),
            WebhookKind::Discord
        );
        assert_eq!(
            webhook_kind("https://hooks.slack.com/services/a/b/c"),
            WebhookKind::Slack
        );
        assert_eq!(
            webhook_kind("https://ntfy.sh/my-topic"),
            WebhookKind::Generic
        );
        let (body, ctype) = format_webhook_body(WebhookKind::Discord, "Alert", "Done");
        assert_eq!(ctype, "application/json");
        assert!(body.contains("\"content\""));
        let (body, ctype) = format_webhook_body(WebhookKind::Generic, "Alert", "Done");
        assert_eq!(ctype, "text/plain; charset=utf-8");
        assert_eq!(body, "Done");
    }
}
