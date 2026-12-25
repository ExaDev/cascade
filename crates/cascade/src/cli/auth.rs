//! `cascade backend auth` — authenticate a named backend.
//!
//! For Google Drive, uses the localhost redirect `OAuth2` flow by default
//! (full Drive scope). Pass `--device-code` to use the device code flow
//! directly (headless environments, limited to `drive.file` scope).
//!
//! Also contains `cascade auth pair`, `cascade auth device approve` and `cascade auth secret`: the PWA logins' node-side halves, which print a pairing code, approve a device code, and generate or rotate the shared secret.

use anyhow::{Context as _, Result};
use cascade_backend_gdrive::auth::{
    poll_for_token, resolve_credentials, save_tokens, start_device_code, start_local_redirect,
};
use std::io::Write;

use cascade_engine::db::{
    APPROVER_CLI, AUDIT_ALLOWED, Approver, AuditEntry, AuthCodeState, StateDb,
};
use cascade_engine::manage::owner_session::{self, AuthCodeError};
use cascade_engine::manage::{Capability, DeviceId, Scope};
use chrono::{DateTime, Utc};

use super::CliContext;

/// Authenticate a named backend via `OAuth2`.
///
/// By default uses the localhost redirect flow (full `drive` scope).
/// Pass `device_code_only = true` to use the device code flow directly
/// (`drive.file` scope only).
pub async fn authenticate(
    ctx: &CliContext,
    name: &str,
    cli_client_id: Option<&str>,
    cli_client_secret: Option<&str>,
    device_code_only: bool,
) -> anyhow::Result<()> {
    let config_path = ctx.config_dir.join(format!("{name}.toml"));

    let raw = std::fs::read_to_string(&config_path)
        .with_context(|| format!("backend '{}' not found ({})", name, config_path.display()))?;

    let config: toml::Value = toml::from_str(&raw)
        .with_context(|| format!("failed to parse {}", config_path.display()))?;

    let backend_type = config
        .get("type")
        .and_then(|v| v.as_str())
        .ok_or_else(|| anyhow::anyhow!("backend config is missing the 'type' field"))?;

    if backend_type != "gdrive" {
        anyhow::bail!("backend auth is only supported for gdrive backends");
    }

    let config_client_id = config.get("client_id").and_then(|v| v.as_str());
    let config_client_secret = config.get("client_secret").and_then(|v| v.as_str());

    // CLI flags > config file > compile-time defaults.
    let effective_client_id = cli_client_id.or(config_client_id);
    let effective_client_secret = cli_client_secret.or(config_client_secret);

    let oauth = resolve_credentials(effective_client_id, effective_client_secret)?;

    let http = reqwest::Client::new();

    if device_code_only {
        let (verification_url, user_code, device_code, interval_secs) =
            start_device_code(&http, &oauth).await?;
        println!("Visit {verification_url} and enter code: {user_code}");
        println!("Note: device code flow only grants per-file access (drive.file scope).");
        println!("Waiting for authorisation...");
        let tokens = poll_for_token(&http, &oauth, &device_code, interval_secs).await?;
        save_tokens(name, &tokens)?;
        println!("Authenticated successfully (per-file access only).");
        return Ok(());
    }

    // Localhost redirect flow — full Drive scope.
    match start_local_redirect(&http, &oauth).await {
        Ok(tokens) => {
            save_tokens(name, &tokens)?;
            println!("Authenticated successfully (full Drive access).");
            Ok(())
        }
        Err(e) => {
            eprintln!("Localhost redirect failed: {e}");
            eprintln!(
                "To authenticate from a headless environment, run:\n  cascade backend-auth {name} --device-code"
            );
            eprintln!("Note: device code flow only grants per-file access (drive.file scope).");
            Err(anyhow::anyhow!("authentication failed"))
        }
    }
}

// ── PWA authentication commands ──

use super::{AuthCommands, DeviceCommands};

/// Handle `cascade auth pair`, `cascade auth device approve` and `cascade auth secret`.
///
/// Each reaches the node's state database directly, so it is authenticated by the node's local configuration (the operator's access to the config directory), never by a call to the web API.
pub fn pwa_auth(ctx: &super::CliContext, command: AuthCommands) -> Result<()> {
    let db = StateDb::open(&ctx.db_path).context("could not open state database")?;

    match command {
        AuthCommands::Pair => {
            let code = owner_session::create_pairing_code(&db, Utc::now())
                .context("could not create a pairing code")?;
            println!("Pairing code: {code}");
            println!(
                "Enter this code in the Cascade web UI within {} minutes.",
                owner_session::PAIRING_CODE_TTL_SECONDS / 60
            );
            Ok(())
        }
        AuthCommands::Device {
            command: DeviceCommands::Approve { code, yes },
        } => approve_device(&db, &code, Utc::now(), &mut std::io::stdout(), |_| {
            if yes {
                return Ok(true);
            }
            confirm_on_terminal()
        }),
        AuthCommands::Secret { rotate: false } => {
            if let Some(secret) = owner_session::create_shared_secret(&db, Utc::now())
                .context("could not create the shared secret")?
            {
                println!("Shared secret: {secret}");
                println!(
                    "Use this secret in the Cascade web UI to sign in. It is shown only now: the node stores only its hash."
                );
            } else {
                println!(
                    "A shared secret is already set and cannot be shown again: the node stores only its hash."
                );
                println!(
                    "Run `cascade auth secret --rotate` to replace it; that signs out every session that used it."
                );
            }
            Ok(())
        }
        AuthCommands::Secret { rotate: true } => {
            let rotated = owner_session::rotate_shared_secret(&db, Utc::now())
                .context("could not rotate the shared secret")?;
            println!("Shared secret: {}", rotated.secret);
            println!(
                "Use this secret in the Cascade web UI to sign in. It is shown only now: the node stores only its hash."
            );
            println!(
                "Revoked {} session(s) signed in with the previous secret.",
                rotated.revoked_sessions
            );
            Ok(())
        }
    }
}

/// Show the pending device code `code` to the operator on `out`, ask `confirm`, and approve it on a yes, recording the approval in the audit log with the node's CLI as approver and actor.
fn approve_device(
    db: &StateDb,
    code: &str,
    now: DateTime<Utc>,
    out: &mut impl Write,
    confirm: impl FnOnce(&AuthCodeState) -> Result<bool>,
) -> Result<()> {
    let request = owner_session::pending_device_code(db, code, now).map_err(approve_error)?;
    let age = (now - request.created_at).num_seconds().max(0);
    writeln!(
        out,
        "Device code requested {} ago from {}.",
        describe_age(age),
        request
            .requester
            .as_deref()
            .unwrap_or("an unrecorded address")
    )?;
    writeln!(
        out,
        "The requester describes itself as: {}",
        request
            .client
            .as_deref()
            .filter(|client| !client.is_empty())
            .unwrap_or("(nothing)")
    )?;
    writeln!(
        out,
        "Approving signs that browser in as this node's owner. Approve only a code you requested yourself, on a page you opened."
    )?;
    if !confirm(&request)? {
        writeln!(out, "Not approved.")?;
        return Ok(());
    }
    owner_session::approve_device_code(db, code, Approver::Cli, now).map_err(approve_error)?;
    db.append_audit(&AuditEntry {
        timestamp: now,
        actor_device: DeviceId::new(APPROVER_CLI.to_owned()),
        capability: Capability::GrantAdmin,
        scope: Scope::Node,
        command: "device code approve by cli".to_owned(),
        outcome: AUDIT_ALLOWED.to_owned(),
    })
    .context("recording the approval in the audit log")?;
    writeln!(out, "Approved. The web UI will connect automatically.")?;
    Ok(())
}

/// A device code's age in the largest whole unit that fits.
fn describe_age(seconds: i64) -> String {
    match seconds {
        0..60 => format!("{seconds} s"),
        60..3600 => format!("{} min", seconds / 60),
        _ => format!("{} h", seconds / 3600),
    }
}

/// Map a device-code failure to what the operator should do.
fn approve_error(error: AuthCodeError) -> anyhow::Error {
    match error {
        AuthCodeError::NotFound => {
            anyhow::anyhow!("no pending device code matches; check the code the web UI shows")
        }
        AuthCodeError::Expired => {
            anyhow::anyhow!("the device code has expired; generate a new one in the web UI")
        }
        AuthCodeError::AlreadyUsed => {
            anyhow::anyhow!("the device code has already been approved or used")
        }
        other => anyhow::anyhow!("could not approve the device code: {other}"),
    }
}

/// Ask on the terminal whether to approve. Without a terminal there is no one to ask, so the command refuses rather than approving: re-run it with `--yes` after checking the details.
fn confirm_on_terminal() -> Result<bool> {
    use std::io::IsTerminal as _;
    if !std::io::stdin().is_terminal() {
        anyhow::bail!(
            "not approved: stdin is not a terminal, so there is no one to confirm; check the details above and re-run with --yes"
        );
    }
    eprint!("Approve this sign-in? [y/N] ");
    std::io::stderr().flush()?;
    let mut answer = String::new();
    std::io::stdin().read_line(&mut answer)?;
    Ok(matches!(answer.trim(), "y" | "Y" | "yes" | "Yes" | "YES"))
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::indexing_slicing)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    fn make_ctx(dir: &TempDir) -> CliContext {
        let config_dir = dir.path().to_path_buf();
        CliContext {
            db_path: config_dir.join("state.db"),
            pid_path: config_dir.join("cascade.pid"),
            config_dir,
        }
    }

    #[tokio::test]
    async fn authenticate_errors_when_config_missing() {
        let dir = TempDir::new().unwrap();
        let ctx = make_ctx(&dir);

        let result = authenticate(&ctx, "missing", None, None, false).await;
        assert!(result.is_err());
    }

    #[tokio::test]
    async fn authenticate_errors_for_non_gdrive_backend() {
        let dir = TempDir::new().unwrap();
        let ctx = make_ctx(&dir);

        let config_path = ctx.config_dir.join("mybackup.toml");
        std::fs::write(&config_path, "type = \"s3\"\n").unwrap();

        let result = authenticate(&ctx, "mybackup", None, None, false).await;
        assert!(result.is_err());
    }

    fn request_device_code(db: &StateDb) -> owner_session::DeviceCodeRequest {
        owner_session::request_device_code(
            db,
            owner_session::DeviceRequester {
                address: "192.0.2.7",
                label: Some("Cascade web UI"),
                // A requester can send control sequences; they must never reach the operator's terminal.
                user_agent: Some("Agent\u{1b}[2J\u{1b}[HApproved by your administrator"),
            },
            Utc::now(),
        )
        .unwrap()
    }

    #[test]
    fn device_approve_shows_the_request_and_approves_once_on_confirmation() {
        let dir = TempDir::new().unwrap();
        let ctx = make_ctx(&dir);
        let db = StateDb::open(&ctx.db_path).unwrap();
        let request = request_device_code(&db);

        // Lower case and a separator are accepted, as an operator may type them.
        let (head, tail) = request.user_code.split_at(4);
        let typed = format!("{}-{tail}", head.to_ascii_lowercase());
        let mut shown = Vec::new();
        let mut asked = None;
        approve_device(&db, &typed, Utc::now(), &mut shown, |pending| {
            asked = pending.requester.clone();
            Ok(true)
        })
        .unwrap();
        let shown = String::from_utf8(shown).unwrap();
        assert_eq!(asked.as_deref(), Some("192.0.2.7"));
        assert!(shown.contains("from 192.0.2.7"), "{shown}");
        assert!(shown.contains("Cascade web UI (Agent"), "{shown}");
        assert!(!shown.contains('\u{1b}'), "{shown}");
        assert!(shown.contains("Approved."), "{shown}");

        let second = approve_device(&db, &request.user_code, Utc::now(), &mut Vec::new(), |_| {
            Ok(true)
        })
        .unwrap_err();
        assert!(second.to_string().contains("already"), "{second}");

        let identity = cascade_engine::p2p::identity::DeviceIdentity::generate().unwrap();
        let token =
            owner_session::poll_device_code(&db, &identity, &request.poll_secret, Utc::now())
                .unwrap();
        let node = DeviceId::new(identity.device_id);
        assert!(owner_session::is_owner_session(&db, &token, &node).unwrap());
        let audit: Vec<String> = db
            .list_audit()
            .unwrap()
            .into_iter()
            .map(|record| record.entry.command)
            .collect();
        assert!(
            audit.iter().any(|c| c == "device code approve by cli"),
            "{audit:?}"
        );
        assert!(
            audit.iter().any(|c| c.ends_with("approved by cli")),
            "{audit:?}"
        );
    }

    #[test]
    fn device_approve_declined_approves_nothing() {
        let dir = TempDir::new().unwrap();
        let ctx = make_ctx(&dir);
        let db = StateDb::open(&ctx.db_path).unwrap();
        let request = request_device_code(&db);
        let mut shown = Vec::new();
        approve_device(&db, &request.user_code, Utc::now(), &mut shown, |_| {
            Ok(false)
        })
        .unwrap();
        assert!(String::from_utf8(shown).unwrap().contains("Not approved."));
        let identity = cascade_engine::p2p::identity::DeviceIdentity::generate().unwrap();
        assert!(matches!(
            owner_session::poll_device_code(&db, &identity, &request.poll_secret, Utc::now()),
            Err(AuthCodeError::Pending)
        ));
    }

    #[test]
    fn device_approve_with_yes_approves_without_asking() {
        let dir = TempDir::new().unwrap();
        let ctx = make_ctx(&dir);
        let request = request_device_code(&StateDb::open(&ctx.db_path).unwrap());
        pwa_auth(
            &ctx,
            AuthCommands::Device {
                command: DeviceCommands::Approve {
                    code: request.user_code,
                    yes: true,
                },
            },
        )
        .unwrap();
    }

    #[test]
    fn device_approve_refuses_an_unknown_code() {
        let dir = TempDir::new().unwrap();
        let ctx = make_ctx(&dir);
        let error = pwa_auth(
            &ctx,
            AuthCommands::Device {
                command: DeviceCommands::Approve {
                    code: "AAAAAAAA".to_owned(),
                    yes: true,
                },
            },
        )
        .unwrap_err();
        assert!(
            error.to_string().contains("no pending device code"),
            "{error}"
        );
    }

    #[test]
    fn pairing_codes_and_secrets_are_random() {
        let dir = TempDir::new().unwrap();
        let ctx = make_ctx(&dir);
        let db = StateDb::open(&ctx.db_path).unwrap();
        let now = Utc::now();
        // Two codes created in the same instant must differ: nothing derives them from the clock.
        let first = owner_session::create_pairing_code(&db, now).unwrap();
        let second = owner_session::create_pairing_code(&db, now).unwrap();
        assert_ne!(first, second);
        assert_eq!(first.len(), owner_session::MAX_CODE_CHARS);
        let secret = owner_session::create_shared_secret(&db, now)
            .unwrap()
            .unwrap();
        let rotated = owner_session::rotate_shared_secret(&db, now).unwrap();
        assert_ne!(secret, rotated.secret);
    }

    #[test]
    fn the_shared_secret_is_shown_once_and_stored_only_as_a_hash() {
        let dir = TempDir::new().unwrap();
        let ctx = make_ctx(&dir);
        let secret = |rotate| pwa_auth(&ctx, AuthCommands::Secret { rotate });
        secret(false).unwrap();
        secret(false).unwrap();
        secret(true).unwrap();

        let db = StateDb::open(&ctx.db_path).unwrap();
        let stored = db.shared_secret_hash().unwrap().unwrap();
        // The stored value is a hash, never a secret the web UI would accept.
        assert!(!owner_session::verify_shared_secret(&db, &stored).unwrap());
    }

    #[test]
    fn resolve_credentials_from_config() {
        let oauth =
            resolve_credentials(Some("test-client-id"), Some("test-client-secret")).unwrap();
        // Config values take priority over compile-time defaults.
        assert_eq!(oauth.client_id, "test-client-id");
        assert_eq!(oauth.client_secret, "test-client-secret");
    }
}
