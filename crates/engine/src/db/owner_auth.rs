//! State for the logins that prove control of this node: the owner-session registry and the pairing and device codes.
//!
//! [`crate::manage::owner_session`] holds the rules; this module holds only the storage they need, with every multi-row change in one transaction.

use std::sync::MutexGuard;

use anyhow::Result;
use chrono::{DateTime, Utc};
use rusqlite::{Connection, OptionalExtension};

use super::{StateDb, insert_token_row};
use crate::manage::token::CapabilityToken;

/// The `owner_sessions.source` of a session a shared-secret login issued; matches `OwnerSessionSource::SharedSecret`.
pub const SHARED_SECRET_SOURCE: &str = "shared_secret";

impl StateDb {
    fn lock(&self) -> Result<MutexGuard<'_, Connection>> {
        self.conn
            .lock()
            .map_err(|e| anyhow::anyhow!("lock poisoned: {e}"))
    }

    /// Record `token` as issued and as an owner session obtained through `source`, in one transaction, so a token is never stored as issued without its owner record or the reverse.
    pub fn insert_owner_session(
        &self,
        token: &CapabilityToken,
        source: &str,
        issued_at: DateTime<Utc>,
    ) -> Result<()> {
        let mut conn = self.lock()?;
        let tx = conn.transaction()?;
        insert_owner_session_rows(&tx, token, source, issued_at)?;
        tx.commit()?;
        Ok(())
    }

    /// Replace the shared secret's hash with `secret_hash` and revoke every unrevoked owner session a shared-secret login issued, in one transaction, so no session from the old secret outlives the rotation. Returns the number of sessions revoked.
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
        let revoked = tx.execute(
            "INSERT INTO token_revocations (token_id, revoked_at)
             SELECT o.token_id, ?2 FROM owner_sessions o
             WHERE o.source = ?1
               AND NOT EXISTS (SELECT 1 FROM token_revocations r WHERE r.token_id = o.token_id)",
            (SHARED_SECRET_SOURCE, now.timestamp()),
        )?;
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
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AuthCodeState {
    /// Where the code is in its life.
    pub status: AuthCodeStatus,
    /// When the code stops being usable.
    pub expires_at: DateTime<Utc>,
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

    /// Record a pending device code by the hashes of its code and poll secret, unless `max_pending` unexpired device codes are already pending. The count and the insert are one statement, so concurrent requests cannot overshoot the bound. Returns whether the code was recorded.
    pub fn insert_device_code(
        &self,
        code_hash: &str,
        poll_hash: &str,
        created_at: DateTime<Utc>,
        expires_at: DateTime<Utc>,
        max_pending: u32,
    ) -> Result<bool> {
        let conn = self.lock()?;
        let rows = conn.execute(
            "INSERT INTO auth_codes (code_hash, kind, poll_hash, status, created_at, expires_at)
             SELECT ?1, ?3, ?2, ?4, ?5, ?6
             WHERE (SELECT COUNT(*) FROM auth_codes
                    WHERE kind = ?3 AND status = ?4 AND expires_at > ?5) < ?7",
            (
                code_hash,
                poll_hash,
                AuthCodeKind::Device.wire(),
                AuthCodeStatus::Pending.wire(),
                created_at.timestamp(),
                expires_at.timestamp(),
                max_pending,
            ),
        )?;
        Ok(rows == 1)
    }

    /// The state of the login code `key` names, if one is stored.
    pub fn auth_code(&self, key: AuthCodeKey<'_>) -> Result<Option<AuthCodeState>> {
        let (column, hash, kind) = key.parts();
        let conn = self.lock()?;
        let row: Option<(String, i64)> = conn
            .query_row(
                &format!(
                    "SELECT status, expires_at FROM auth_codes WHERE {column} = ?1 AND kind = ?2"
                ),
                (hash, kind.wire()),
                |row| Ok((row.get(0)?, row.get(1)?)),
            )
            .optional()?;
        row.map(|(status, expires_at)| {
            Ok(AuthCodeState {
                status: AuthCodeStatus::parse(&status)?,
                expires_at: DateTime::from_timestamp(expires_at, 0)
                    .ok_or_else(|| anyhow::anyhow!("invalid auth code expiry {expires_at}"))?,
            })
        })
        .transpose()
    }

    /// Move the unexpired login code `key` names from `from` to `to`. Returns whether it moved: `false` when another caller moved it first or it expired.
    pub fn transition_auth_code(
        &self,
        key: AuthCodeKey<'_>,
        from: AuthCodeStatus,
        to: AuthCodeStatus,
        now: DateTime<Utc>,
    ) -> Result<bool> {
        let conn = self.lock()?;
        transition(&conn, key, from, to, now)
    }

    /// Consume the unexpired login code `key` names, if it is in `from`, and record `token` as the owner session it yields through `source`, in one transaction. Returns whether the code was consumed; when it was not, nothing is recorded.
    pub fn redeem_auth_code(
        &self,
        key: AuthCodeKey<'_>,
        from: AuthCodeStatus,
        now: DateTime<Utc>,
        token: &CapabilityToken,
        source: &str,
    ) -> Result<bool> {
        let mut conn = self.lock()?;
        let tx = conn.transaction()?;
        if !transition(&tx, key, from, AuthCodeStatus::Consumed, now)? {
            return Ok(false);
        }
        insert_owner_session_rows(&tx, token, source, now)?;
        tx.commit()?;
        Ok(true)
    }
}

/// Move the unexpired login code `key` names from `from` to `to` on `conn`.
fn transition(
    conn: &Connection,
    key: AuthCodeKey<'_>,
    from: AuthCodeStatus,
    to: AuthCodeStatus,
    now: DateTime<Utc>,
) -> Result<bool> {
    let (column, hash, kind) = key.parts();
    let rows = conn.execute(
        &format!(
            "UPDATE auth_codes SET status = ?3
             WHERE {column} = ?1 AND kind = ?2 AND status = ?4 AND expires_at > ?5"
        ),
        (hash, kind.wire(), to.wire(), from.wire(), now.timestamp()),
    )?;
    Ok(rows == 1)
}

/// Insert the `capability_tokens` and `owner_sessions` rows for an owner session on `conn`, which the caller runs inside a transaction.
fn insert_owner_session_rows(
    conn: &Connection,
    token: &CapabilityToken,
    source: &str,
    issued_at: DateTime<Utc>,
) -> Result<()> {
    insert_token_row(conn, token, issued_at)?;
    conn.execute(
        "INSERT INTO owner_sessions (token_id, bearer, source, issued_at)
         VALUES (?1, ?2, ?3, ?4)",
        (
            &token.claims.token_id,
            token.claims.bearer.as_str(),
            source,
            issued_at.timestamp(),
        ),
    )?;
    Ok(())
}
