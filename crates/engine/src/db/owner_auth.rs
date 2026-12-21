//! State for the logins that prove control of this node: the owner-session registry and the pairing and device codes.
//!
//! [`crate::manage::owner_session`] holds the rules; this module holds only the storage they need, with every multi-row change in one transaction.

use std::sync::MutexGuard;

use anyhow::Result;
use chrono::{DateTime, Utc};
use rusqlite::{Connection, OptionalExtension};

use super::{AuditEntry, StateDb, insert_audit_row, insert_token_row, revoke_tree};
use crate::manage::token::CapabilityToken;
use crate::manage::{Capability, Scope};

/// The `owner_sessions.source` of a session a shared-secret login issued; matches `OwnerSessionSource::SharedSecret`.
pub const SHARED_SECRET_SOURCE: &str = "shared_secret";

impl StateDb {
    fn lock(&self) -> Result<MutexGuard<'_, Connection>> {
        self.conn
            .lock()
            .map_err(|e| anyhow::anyhow!("lock poisoned: {e}"))
    }

    /// Record `token` as issued, as an owner session obtained through `source`, and in the audit log, in one transaction, so a token is never stored as issued without its owner record and audit row or the reverse. A pairing-code or shared-secret session has no parent.
    pub fn insert_owner_session(
        &self,
        token: &CapabilityToken,
        source: &str,
        issued_at: DateTime<Utc>,
    ) -> Result<()> {
        let mut conn = self.lock()?;
        let tx = conn.transaction()?;
        insert_owner_session_rows(&tx, token, source, None, issued_at)?;
        tx.commit()?;
        Ok(())
    }

    /// Replace the shared secret's hash with `secret_hash` and revoke every unrevoked owner session a shared-secret login issued, with the sessions they approved and the tokens they minted, in one transaction, so nothing from the old secret outlives the rotation. Returns the number of tokens revoked.
    pub fn replace_shared_secret_hash(
        &self,
        secret_hash: &str,
        now: DateTime<Utc>,
    ) -> Result<usize> {
        let mut conn = self.lock()?;
        let tx = conn.transaction()?;
        tx.execute(
            "INSERT OR REPLACE INTO shared_secret (id, secret_hash, created_at) VALUES (1, ?1, ?2)",
            (secret_hash, now.timestamp()),
        )?;
        let sessions = {
            let mut stmt = tx.prepare(
                "SELECT o.token_id FROM owner_sessions o
                 WHERE o.source = ?1
                   AND NOT EXISTS (SELECT 1 FROM token_revocations r WHERE r.token_id = o.token_id)",
            )?;
            stmt.query_map([SHARED_SECRET_SOURCE], |row| row.get::<_, String>(0))?
                .collect::<rusqlite::Result<Vec<_>>>()?
        };
        let mut revoked = 0;
        for session in &sessions {
            revoked += revoke_tree(&tx, session, now)?;
        }
        tx.commit()?;
        Ok(revoked)
    }

    /// Whether `token_id` names an owner session issued to `bearer`.
    pub fn is_owner_session(&self, token_id: &str, bearer: &str) -> Result<bool> {
        let conn = self.lock()?;
        let count: i64 = conn.query_row(
            "SELECT COUNT(*) FROM owner_sessions WHERE token_id = ?1 AND bearer = ?2",
            (token_id, bearer),
            |row| row.get(0),
        )?;
        Ok(count > 0)
    }
}

/// What a stored login code is for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AuthCodeKind {
    /// A pairing code the node's CLI printed; redeeming it yields an owner session.
    Pairing,
    /// A device code a page requested; an authenticated principal approves it and the page collects the session.
    Device,
}

impl AuthCodeKind {
    const fn wire(self) -> &'static str {
        match self {
            Self::Pairing => "pairing",
            Self::Device => "device",
        }
    }
}

/// Where a stored login code is in its life.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AuthCodeStatus {
    /// Created and not yet approved or used.
    Pending,
    /// A device code an authenticated principal approved, not yet collected.
    Approved,
    /// Used: its owner session has been issued.
    Consumed,
}

impl AuthCodeStatus {
    const fn wire(self) -> &'static str {
        match self {
            Self::Pending => "pending",
            Self::Approved => "approved",
            Self::Consumed => "consumed",
        }
    }

    fn parse(wire: &str) -> Result<Self> {
        match wire {
            "pending" => Ok(Self::Pending),
            "approved" => Ok(Self::Approved),
            "consumed" => Ok(Self::Consumed),
            other => Err(anyhow::anyhow!("unknown auth code status `{other}`")),
        }
    }
}

/// How a stored login code is looked up: by the hash of its code, or for a device code by the hash of its poll secret.
#[derive(Debug, Clone, Copy)]
pub enum AuthCodeKey<'a> {
    /// The hash of a code of `kind`.
    Code {
        /// The kind of code.
        kind: AuthCodeKind,
        /// The code's hash.
        hash: &'a str,
    },
    /// The hash of a device code's poll secret.
    Poll {
        /// The poll secret's hash.
        hash: &'a str,
    },
}

impl AuthCodeKey<'_> {
    /// The column matched, the hash, and the kind; the column is one of two fixed names, never caller text.
    const fn parts(&self) -> (&'static str, &str, AuthCodeKind) {
        match *self {
            Self::Code { kind, hash } => ("code_hash", hash, kind),
            Self::Poll { hash } => ("poll_hash", hash, AuthCodeKind::Device),
        }
    }
}

/// The state of a stored login code.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AuthCodeState {
    /// Where the code is in its life.
    pub status: AuthCodeStatus,
    /// When the code was created.
    pub created_at: DateTime<Utc>,
    /// When the code stops being usable.
    pub expires_at: DateTime<Utc>,
    /// For a device code, the address of the page that requested it, as the server saw it.
    pub requester: Option<String>,
    /// For a device code, the label and user agent the requesting page sent; supplied by the requester.
    pub client: Option<String>,
}

/// Who approved a device code: the node's CLI, or an owner session.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Approver<'a> {
    /// `cascade auth device approve` on the node.
    Cli,
    /// The owner session with this token id.
    Session(&'a str),
}

impl Approver<'_> {
    /// The stored form: `cli`, or the session's token id.
    #[must_use]
    pub const fn stored(&self) -> &str {
        match self {
            Self::Cli => APPROVER_CLI,
            Self::Session(token_id) => token_id,
        }
    }
}

/// The stored approver of a device code the node's CLI approved. A token id is a hex digest, so it never equals this.
pub const APPROVER_CLI: &str = "cli";

/// A pending device code to record: the hashes of its code and poll secret, and what the requester sent.
#[derive(Debug, Clone, Copy)]
pub struct NewDeviceCode<'a> {
    /// The hash of the code the operator approves.
    pub code_hash: &'a str,
    /// The hash of the poll secret the requesting page keeps.
    pub poll_hash: &'a str,
    /// The address the request came from, the key of the per-requester bound.
    pub requester: &'a str,
    /// The label and user agent the requester sent, already sanitised.
    pub client: &'a str,
}

/// Why a device code was not recorded.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DeviceCodeRefusal {
    /// The node-wide bound of pending codes is reached.
    NodeLimit,
    /// The bound of pending codes from this requester is reached.
    RequesterLimit,
}

impl StateDb {
    /// Delete every login code that expired at or before `now`. Returns the number removed.
    pub fn purge_expired_auth_codes(&self, now: DateTime<Utc>) -> Result<usize> {
        let conn = self.lock()?;
        Ok(conn.execute(
            "DELETE FROM auth_codes WHERE expires_at <= ?1",
            [now.timestamp()],
        )?)
    }

    /// Record a pending pairing code by its hash.
    pub fn insert_pairing_code(
        &self,
        code_hash: &str,
        created_at: DateTime<Utc>,
        expires_at: DateTime<Utc>,
    ) -> Result<()> {
        let conn = self.lock()?;
        conn.execute(
            "INSERT INTO auth_codes (code_hash, kind, poll_hash, status, created_at, expires_at)
             VALUES (?1, ?2, NULL, ?3, ?4, ?5)",
            (
                code_hash,
                AuthCodeKind::Pairing.wire(),
                AuthCodeStatus::Pending.wire(),
                created_at.timestamp(),
                expires_at.timestamp(),
            ),
        )?;
        Ok(())
    }

    /// Record a pending device code unless `max_pending` unexpired device codes are already pending on the node or `max_per_requester` from `code.requester`. The counts and the insert run in one immediate transaction, so concurrent requests cannot overshoot either bound.
    ///
    /// # Errors
    ///
    /// A state database error.
    pub fn insert_device_code(
        &self,
        code: NewDeviceCode<'_>,
        created_at: DateTime<Utc>,
        expires_at: DateTime<Utc>,
        max_pending: u32,
        max_per_requester: u32,
    ) -> Result<Result<(), DeviceCodeRefusal>> {
        let mut conn = self.lock()?;
        let tx = conn.transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)?;
        let pending = |requester: Option<&str>| -> Result<u32> {
            Ok(tx.query_row(
                "SELECT COUNT(*) FROM auth_codes
                 WHERE kind = ?1 AND status = ?2 AND expires_at > ?3
                   AND (?4 IS NULL OR requester = ?4)",
                (
                    AuthCodeKind::Device.wire(),
                    AuthCodeStatus::Pending.wire(),
                    created_at.timestamp(),
                    requester,
                ),
                |row| row.get(0),
            )?)
        };
        if pending(None)? >= max_pending {
            return Ok(Err(DeviceCodeRefusal::NodeLimit));
        }
        if pending(Some(code.requester))? >= max_per_requester {
            return Ok(Err(DeviceCodeRefusal::RequesterLimit));
        }
        tx.execute(
            "INSERT INTO auth_codes
                 (code_hash, kind, poll_hash, status, created_at, expires_at, requester, client)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
            (
                code.code_hash,
                AuthCodeKind::Device.wire(),
                code.poll_hash,
                AuthCodeStatus::Pending.wire(),
                created_at.timestamp(),
                expires_at.timestamp(),
                code.requester,
                code.client,
            ),
        )?;
        tx.commit()?;
        Ok(Ok(()))
    }

    /// The state of the login code `key` names, if one is stored.
    pub fn auth_code(&self, key: AuthCodeKey<'_>) -> Result<Option<AuthCodeState>> {
        let (column, hash, kind) = key.parts();
        let conn = self.lock()?;
        let row: Option<(String, i64, i64, Option<String>, Option<String>)> = conn
            .query_row(
                &format!(
                    "SELECT status, created_at, expires_at, requester, client
                     FROM auth_codes WHERE {column} = ?1 AND kind = ?2"
                ),
                (hash, kind.wire()),
                |row| {
                    Ok((
                        row.get(0)?,
                        row.get(1)?,
                        row.get(2)?,
                        row.get(3)?,
                        row.get(4)?,
                    ))
                },
            )
            .optional()?;
        let instant = |seconds: i64| {
            DateTime::from_timestamp(seconds, 0)
                .ok_or_else(|| anyhow::anyhow!("invalid auth code time {seconds}"))
        };
        row.map(|(status, created_at, expires_at, requester, client)| {
            Ok(AuthCodeState {
                status: AuthCodeStatus::parse(&status)?,
                created_at: instant(created_at)?,
                expires_at: instant(expires_at)?,
                requester,
                client,
            })
        })
        .transpose()
    }

    /// Approve the pending, unexpired device code whose code hashes to `code_hash`, recording `approver`. Returns whether it moved: `false` when another caller approved it first or it expired.
    pub fn approve_device_code(
        &self,
        code_hash: &str,
        approver: Approver<'_>,
        now: DateTime<Utc>,
    ) -> Result<bool> {
        let conn = self.lock()?;
        let rows = conn.execute(
            "UPDATE auth_codes SET status = ?3, approved_by = ?4
             WHERE code_hash = ?1 AND kind = ?2 AND status = ?5 AND expires_at > ?6",
            (
                code_hash,
                AuthCodeKind::Device.wire(),
                AuthCodeStatus::Approved.wire(),
                approver.stored(),
                AuthCodeStatus::Pending.wire(),
                now.timestamp(),
            ),
        )?;
        Ok(rows == 1)
    }

    /// Consume the unexpired login code `key` names, if it is in `from`, and record `token` as the owner session it yields through `source`, with the code's approver as its parent, in one transaction. Returns whether the code was consumed; when it was not, nothing is recorded.
    pub fn redeem_auth_code(
        &self,
        key: AuthCodeKey<'_>,
        from: AuthCodeStatus,
        now: DateTime<Utc>,
        token: &CapabilityToken,
        source: &str,
    ) -> Result<bool> {
        let (column, hash, kind) = key.parts();
        let mut conn = self.lock()?;
        let tx = conn.transaction()?;
        let approved_by: Option<Option<String>> = tx
            .query_row(
                &format!(
                    "UPDATE auth_codes SET status = ?3
                     WHERE {column} = ?1 AND kind = ?2 AND status = ?4 AND expires_at > ?5
                     RETURNING approved_by"
                ),
                (
                    hash,
                    kind.wire(),
                    AuthCodeStatus::Consumed.wire(),
                    from.wire(),
                    now.timestamp(),
                ),
                |row| row.get(0),
            )
            .optional()?;
        let Some(parent) = approved_by else {
            return Ok(false);
        };
        insert_owner_session_rows(&tx, token, source, parent.as_deref(), now)?;
        tx.commit()?;
        Ok(true)
    }
}

/// Insert the `capability_tokens`, `owner_sessions` and `manage_audit` rows for an owner session on `conn`, which the caller runs inside a transaction. `parent` is the approver of the device code the session came from.
fn insert_owner_session_rows(
    conn: &Connection,
    token: &CapabilityToken,
    source: &str,
    parent: Option<&str>,
    issued_at: DateTime<Utc>,
) -> Result<()> {
    insert_token_row(conn, token, issued_at, None)?;
    conn.execute(
        "INSERT INTO owner_sessions (token_id, bearer, source, issued_at, parent)
         VALUES (?1, ?2, ?3, ?4, ?5)",
        (
            &token.claims.token_id,
            token.claims.bearer.as_str(),
            source,
            issued_at.timestamp(),
            parent,
        ),
    )?;
    let approved = parent.map_or_else(String::new, |parent| format!(" approved by {parent}"));
    insert_audit_row(
        conn,
        &AuditEntry {
            timestamp: issued_at,
            actor_device: token.claims.bearer.clone(),
            capability: Capability::GrantAdmin,
            scope: Scope::Node,
            command: format!(
                "owner session {} issued through {source}{approved}",
                token.claims.token_id
            ),
            outcome: super::AUDIT_ALLOWED.to_owned(),
        },
    )?;
    Ok(())
}
