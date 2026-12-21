//! Owner sessions: the logins that prove control of this node.
//!
//! An owner session is the one session class that may mint any capability token and revoke any token, so it follows only from evidence that the caller controls the node: a pairing code the node's CLI printed, the shared secret the node's CLI printed, or a device code the node's CLI (or an existing owner session) approved. Each login mints a root token this node signs and records it in the owner-session registry; [`is_owner_session`] is the only test for the class. A token's claims alone never make an owner: every token the node signs names the node as its issuer, and a peer can name any bearer in a delegation.

use cascade_p2p::identity::DeviceIdentity;
use chrono::{DateTime, Duration, Utc};
use data_encoding::{BASE32_NOPAD, BASE64URL_NOPAD, HEXLOWER};
use ring::rand::{SecureRandom, SystemRandom};
use sha2::{Digest, Sha256};

use crate::db::{
    Approver, AuthCodeKey, AuthCodeKind, AuthCodeState, AuthCodeStatus, DeviceCodeRefusal,
    NewDeviceCode, StateDb,
};
use crate::manage::token::{CapabilityToken, derive_token_id};
use crate::manage::{Capability, DeviceId, Scope};

/// How long an owner session's token lasts, in seconds (one day).
pub const OWNER_SESSION_TTL_SECONDS: i64 = 86_400;

/// Random bytes in an owner session's bearer device id: 128 bits, so two sessions never share a bearer and a bearer cannot be predicted.
const OWNER_BEARER_RANDOM_BYTES: usize = 16;

/// The prefix of an owner session's bearer device id, marking it as a browser login rather than a peer device.
const OWNER_BEARER_PREFIX: &str = "pwa-";

/// How an owner session was obtained, recorded with the session.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OwnerSessionSource {
    /// A pairing code from `cascade auth pair`.
    PairingCode,
    /// The shared secret from `cascade auth secret`.
    SharedSecret,
    /// A device code approved by `cascade auth device approve` or an owner session.
    DeviceCode,
}

impl OwnerSessionSource {
    /// The stored string.
    #[must_use]
    pub const fn wire(self) -> &'static str {
        match self {
            Self::PairingCode => "pairing_code",
            Self::SharedSecret => crate::db::SHARED_SECRET_SOURCE,
            Self::DeviceCode => "device_code",
        }
    }
}

/// Why an owner session could not be issued.
#[derive(Debug, thiserror::Error)]
pub enum OwnerSessionError {
    /// The operating system's random source failed.
    #[error("the system random source failed")]
    Random,
    /// The node's key could not sign the token.
    #[error("could not sign the owner token: {0}")]
    Sign(String),
    /// The state database failed.
    #[error("state database error: {0}")]
    Db(#[from] anyhow::Error),
}

/// Fill `N` bytes from the operating system's random source.
///
/// # Errors
///
/// [`OwnerSessionError::Random`] when the source fails.
pub fn random_bytes<const N: usize>() -> Result<[u8; N], OwnerSessionError> {
    let mut bytes = [0u8; N];
    SystemRandom::new()
        .fill(&mut bytes)
        .map_err(|_| OwnerSessionError::Random)?;
    Ok(bytes)
}

/// Mint, without recording, an owner session's token.
///
/// The token is `status:read` over the node for [`OWNER_SESSION_TTL_SECONDS`], signed by `identity`, for a fresh random bearer. Its own claims confer only `status:read`; the owner class comes from the registry entry [`issue_owner_session`] writes.
///
/// # Errors
///
/// [`OwnerSessionError::Random`] or [`OwnerSessionError::Sign`].
pub fn mint_owner_token(
    identity: &DeviceIdentity,
    now: DateTime<Utc>,
) -> Result<CapabilityToken, OwnerSessionError> {
    let expires = now + Duration::seconds(OWNER_SESSION_TTL_SECONDS);
    let random = random_bytes::<OWNER_BEARER_RANDOM_BYTES>()?;
    let bearer = DeviceId::new(format!("{OWNER_BEARER_PREFIX}{}", HEXLOWER.encode(&random)));
    let issuer = DeviceId::new(identity.device_id.clone());
    let token_id = derive_token_id(
        &issuer,
        &bearer,
        Capability::StatusRead,
        &Scope::Node,
        expires,
        now,
    );
    CapabilityToken::issue(
        token_id,
        identity,
        &bearer,
        Capability::StatusRead,
        Scope::Node,
        expires,
    )
    .map_err(|e| OwnerSessionError::Sign(e.to_string()))
}

/// Mint an owner session's token and record it as issued and as an owner session.
///
/// The caller must already hold the evidence `source` names; this function only issues.
///
/// # Errors
///
/// Any [`OwnerSessionError`].
pub fn issue_owner_session(
    db: &StateDb,
    identity: &DeviceIdentity,
    source: OwnerSessionSource,
    now: DateTime<Utc>,
) -> Result<CapabilityToken, OwnerSessionError> {
    let token = mint_owner_token(identity, now)?;
    db.insert_owner_session(&token, source.wire(), now)?;
    Ok(token)
}

/// Whether the verified `token` is an owner session of the node `node`: a root token (no delegation parent) that `node` issued and whose id and bearer the registry holds.
///
/// The caller must have verified the token's signature, expiry and revocation first.
///
/// # Errors
///
/// A state database error.
pub fn is_owner_session(
    db: &StateDb,
    token: &CapabilityToken,
    node: &DeviceId,
) -> anyhow::Result<bool> {
    if token.parent.is_some() || token.claims.issuer != *node {
        return Ok(false);
    }
    db.is_owner_session(&token.claims.token_id, token.claims.bearer.as_str())
}

/// How long a device code stays approvable and collectable, in seconds (ten minutes).
pub const DEVICE_CODE_TTL_SECONDS: i64 = 600;

/// How long a pairing code stays redeemable, in seconds (five minutes).
pub const PAIRING_CODE_TTL_SECONDS: i64 = 300;

/// The most device codes that may be pending at once on the node. Requesting a code needs no session, so without this bound the requesters together could grow the table without limit; past it a request is refused until a pending code expires or is approved.
pub const MAX_PENDING_DEVICE_CODES: u32 = 64;

/// The most device codes one requester address may hold pending at once, so a single address cannot take the node-wide bound and lock every other device out of device-code login. A person signs in one browser at a time; a few allow for retries. Every process on the node's own machine shares the loopback address, so a local process can still take this share, which only delays the other loopback logins.
pub const MAX_PENDING_PER_REQUESTER: u32 = 4;

/// The most characters of requester-supplied label and user agent kept with a device code and shown to the operator approving it.
pub const MAX_CLIENT_CHARS: usize = 200;

/// Random bytes in a device code's user code: 40 bits, eight base32 characters. The user code only names a request for the operator to approve and is safe to show or type; collecting the session needs the poll secret.
const USER_CODE_BYTES: usize = 5;

/// Random bytes in a pairing code: 80 bits, sixteen base32 characters, because a pairing code alone yields an owner session.
const PAIRING_CODE_BYTES: usize = 10;

/// Random bytes in a device code's poll secret: 256 bits.
const POLL_SECRET_BYTES: usize = 32;

/// The length of a poll secret on the wire: `POLL_SECRET_BYTES` random bytes in unpadded base64url.
pub const POLL_SECRET_CHARS: usize = (POLL_SECRET_BYTES * 4).div_ceil(3);

/// Random bytes in the shared secret: 128 bits, thirty-two hex characters.
const SHARED_SECRET_BYTES: usize = 16;

/// The longest code [`normalise_code`] accepts once separators are removed: a pairing code's length.
pub const MAX_CODE_CHARS: usize = PAIRING_CODE_BYTES * 8 / 5;

/// Domain tags for the stored hashes, so a code hash and a poll-secret hash can never collide.
const CODE_HASH_DOMAIN: &[u8] = b"cascade-auth-code-v2\0";
const POLL_HASH_DOMAIN: &[u8] = b"cascade-device-poll-v1\0";

/// Why a pairing or device code could not be used.
#[derive(Debug, thiserror::Error)]
pub enum AuthCodeError {
    /// No code matches: unknown, malformed, or already purged after expiry.
    #[error("no such code")]
    NotFound,
    /// The code has expired.
    #[error("the code has expired")]
    Expired,
    /// The code has already been approved or used.
    #[error("the code has already been used")]
    AlreadyUsed,
    /// The device code has not been approved yet.
    #[error("the code has not been approved yet")]
    Pending,
    /// [`MAX_PENDING_DEVICE_CODES`] codes are already pending on the node.
    #[error("too many device codes are pending")]
    TooManyPending,
    /// [`MAX_PENDING_PER_REQUESTER`] codes are already pending from this requester.
    #[error("too many device codes are pending from this address")]
    TooManyPendingFromRequester,
    /// Issuing or storing the session failed.
    #[error(transparent)]
    Session(#[from] OwnerSessionError),
}

impl From<anyhow::Error> for AuthCodeError {
    fn from(error: anyhow::Error) -> Self {
        Self::Session(OwnerSessionError::Db(error))
    }
}

/// A device code request: the user code to show, the poll secret only the requesting page keeps, and when both expire.
#[derive(Debug, Clone)]
pub struct DeviceCodeRequest {
    /// The code the operator approves (`cascade auth device approve <code>`).
    pub user_code: String,
    /// The secret the requesting page presents to collect the session once the code is approved.
    pub poll_secret: String,
    /// When the code stops being approvable or collectable.
    pub expires_at: DateTime<Utc>,
}

/// Normalise a code as an operator may type it (any case, with spaces or hyphens between groups) to its stored form, or `None` when it cannot be a code this node issued.
#[must_use]
pub fn normalise_code(input: &str) -> Option<String> {
    if input.len() > MAX_CODE_CHARS * 4 {
        return None;
    }
    let code: String = input
        .chars()
        .filter(|c| !c.is_whitespace() && *c != '-')
        .map(|c| c.to_ascii_uppercase())
        .collect();
    let in_alphabet = code
        .bytes()
        .all(|b| b.is_ascii_uppercase() || (b'2'..=b'7').contains(&b));
    (!code.is_empty() && code.len() <= MAX_CODE_CHARS && in_alphabet).then_some(code)
}

/// The stored form of a normalised code. Codes are stored and looked up only by this hash, so the lookup compares no secret byte by byte and the database never holds a usable code.
fn code_hash(code: &str) -> String {
    let mut hasher = Sha256::new();
    hasher.update(CODE_HASH_DOMAIN);
    hasher.update(code.as_bytes());
    HEXLOWER.encode(&hasher.finalize())
}

/// The stored form of a poll secret.
fn poll_hash(poll_secret: &str) -> String {
    let mut hasher = Sha256::new();
    hasher.update(POLL_HASH_DOMAIN);
    hasher.update(poll_secret.as_bytes());
    HEXLOWER.encode(&hasher.finalize())
}

/// Refuse a code that has expired or is not in `expected`.
fn check_usable(
    state: &AuthCodeState,
    expected: AuthCodeStatus,
    now: DateTime<Utc>,
) -> Result<(), AuthCodeError> {
    if now >= state.expires_at {
        return Err(AuthCodeError::Expired);
    }
    if state.status != expected {
        return Err(AuthCodeError::AlreadyUsed);
    }
    Ok(())
}

/// Generate a shared secret from the operating system's random source.
fn generate_shared_secret() -> Result<String, OwnerSessionError> {
    Ok(HEXLOWER.encode(&random_bytes::<SHARED_SECRET_BYTES>()?))
}

/// Generate and store a shared secret for `cascade auth secret`, unless one is already set.
///
/// Only the secret's hash is stored, so the secret is returned this once for the operator to copy; `None` means a secret was already set (by an earlier run, or by a concurrent one that won), which cannot be shown again.
///
/// # Errors
///
/// [`OwnerSessionError::Random`] or a state database error.
pub fn create_shared_secret(
    db: &StateDb,
    now: DateTime<Utc>,
) -> Result<Option<String>, OwnerSessionError> {
    let secret = generate_shared_secret()?;
    Ok(db
        .insert_shared_secret_hash(&crate::db::shared_secret_hash(&secret), now)?
        .then_some(secret))
}

/// A rotated shared secret: the new secret, shown once, and how many sessions from the old one were revoked.
#[derive(Debug)]
pub struct RotatedSecret {
    /// The new shared secret.
    pub secret: String,
    /// The owner sessions shared-secret logins had issued, now revoked.
    pub revoked_sessions: usize,
}

/// Replace the shared secret for `cascade auth secret --rotate`, revoking every session a shared-secret login issued.
///
/// # Errors
///
/// [`OwnerSessionError::Random`] or a state database error.
pub fn rotate_shared_secret(
    db: &StateDb,
    now: DateTime<Utc>,
) -> Result<RotatedSecret, OwnerSessionError> {
    let secret = generate_shared_secret()?;
    let revoked_sessions =
        db.replace_shared_secret_hash(&crate::db::shared_secret_hash(&secret), now)?;
    Ok(RotatedSecret {
        secret,
        revoked_sessions,
    })
}

/// Whether `presented` is the shared secret: its hash equals the stored hash, compared in constant time. `false` when no secret is set, so a caller cannot tell an unset secret from a wrong one.
///
/// # Errors
///
/// A state database error.
pub fn verify_shared_secret(db: &StateDb, presented: &str) -> anyhow::Result<bool> {
    let presented = crate::db::shared_secret_hash(presented);
    let Some(stored) = db.shared_secret_hash()? else {
        return Ok(false);
    };
    let differ = presented
        .bytes()
        .zip(stored.bytes())
        .fold(u8::from(presented.len() != stored.len()), |acc, (a, b)| {
            acc | (a ^ b)
        });
    Ok(differ == 0)
}

/// Create a pairing code for `cascade auth pair`. Only the node's own CLI calls this: printing the code to the operator is what makes redeeming it proof of control.
///
/// # Errors
///
/// [`OwnerSessionError::Random`] or a state database error.
pub fn create_pairing_code(db: &StateDb, now: DateTime<Utc>) -> Result<String, OwnerSessionError> {
    db.purge_expired_auth_codes(now)?;
    let code = BASE32_NOPAD.encode(&random_bytes::<PAIRING_CODE_BYTES>()?);
    db.insert_pairing_code(
        &code_hash(&code),
        now,
        now + Duration::seconds(PAIRING_CODE_TTL_SECONDS),
    )?;
    Ok(code)
}

/// Redeem a pairing code for an owner session. A code is used at most once, even under concurrent redemptions.
///
/// # Errors
///
/// [`AuthCodeError::NotFound`], [`AuthCodeError::Expired`], [`AuthCodeError::AlreadyUsed`], or [`AuthCodeError::Session`].
pub fn redeem_pairing_code(
    db: &StateDb,
    identity: &DeviceIdentity,
    code: &str,
    now: DateTime<Utc>,
) -> Result<CapabilityToken, AuthCodeError> {
    let hash = normalise_code(code)
        .map(|code| code_hash(&code))
        .ok_or(AuthCodeError::NotFound)?;
    let key = AuthCodeKey::Code {
        kind: AuthCodeKind::Pairing,
        hash: &hash,
    };
    let state = db.auth_code(key)?.ok_or(AuthCodeError::NotFound)?;
    check_usable(&state, AuthCodeStatus::Pending, now)?;
    let token = mint_owner_token(identity, now)?;
    if db.redeem_auth_code(
        key,
        AuthCodeStatus::Pending,
        now,
        &token,
        OwnerSessionSource::PairingCode.wire(),
    )? {
        Ok(token)
    } else {
        Err(AuthCodeError::AlreadyUsed)
    }
}

/// What a page sent with its device-code request, kept for the operator approving it.
#[derive(Debug, Clone, Copy)]
pub struct DeviceRequester<'a> {
    /// The network address the request came from, as the server keys it (see the web API's requester key).
    pub address: &'a str,
    /// The label the page gave itself, if any.
    pub label: Option<&'a str>,
    /// The `User-Agent` the request carried, if any.
    pub user_agent: Option<&'a str>,
}

/// The label and user agent a requester sent, as one line safe to print to a terminal: control characters (which could rewrite what the operator sees) become spaces, runs of whitespace collapse, and the result is cut to [`MAX_CLIENT_CHARS`] characters.
#[must_use]
pub fn describe_client(label: Option<&str>, user_agent: Option<&str>) -> String {
    let joined = match (label, user_agent) {
        (Some(label), Some(agent)) => format!("{label} ({agent})"),
        (Some(only), None) | (None, Some(only)) => only.to_owned(),
        (None, None) => String::new(),
    };
    let cleaned: String = joined
        .chars()
        .map(|c| if c.is_control() { ' ' } else { c })
        .collect();
    cleaned
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .chars()
        .take(MAX_CLIENT_CHARS)
        .collect()
}

/// Start a device-code login: record a pending code with what its requester sent, bounded by [`MAX_PENDING_DEVICE_CODES`] on the node and [`MAX_PENDING_PER_REQUESTER`] per requester address.
///
/// # Errors
///
/// [`AuthCodeError::TooManyPending`], [`AuthCodeError::TooManyPendingFromRequester`] or [`AuthCodeError::Session`].
pub fn request_device_code(
    db: &StateDb,
    requester: DeviceRequester<'_>,
    now: DateTime<Utc>,
) -> Result<DeviceCodeRequest, AuthCodeError> {
    db.purge_expired_auth_codes(now)?;
    let user_code = BASE32_NOPAD.encode(&random_bytes::<USER_CODE_BYTES>()?);
    let poll_secret = BASE64URL_NOPAD.encode(&random_bytes::<POLL_SECRET_BYTES>()?);
    let expires_at = now + Duration::seconds(DEVICE_CODE_TTL_SECONDS);
    let code_hash = code_hash(&user_code);
    let poll_hash = poll_hash(&poll_secret);
    let client = describe_client(requester.label, requester.user_agent);
    db.insert_device_code(
        NewDeviceCode {
            code_hash: &code_hash,
            poll_hash: &poll_hash,
            requester: requester.address,
            client: &client,
        },
        now,
        expires_at,
        MAX_PENDING_DEVICE_CODES,
        MAX_PENDING_PER_REQUESTER,
    )?
    .map_err(|refusal| match refusal {
        DeviceCodeRefusal::NodeLimit => AuthCodeError::TooManyPending,
        DeviceCodeRefusal::RequesterLimit => AuthCodeError::TooManyPendingFromRequester,
    })?;
    Ok(DeviceCodeRequest {
        user_code,
        poll_secret,
        expires_at,
    })
}

/// The pending device code `user_code` names, for the operator to review before approving it: when and from where it was requested and what the requester sent.
///
/// # Errors
///
/// [`AuthCodeError::NotFound`], [`AuthCodeError::Expired`], [`AuthCodeError::AlreadyUsed`], or [`AuthCodeError::Session`].
pub fn pending_device_code(
    db: &StateDb,
    user_code: &str,
    now: DateTime<Utc>,
) -> Result<AuthCodeState, AuthCodeError> {
    let hash = normalise_code(user_code)
        .map(|code| code_hash(&code))
        .ok_or(AuthCodeError::NotFound)?;
    let state = db
        .auth_code(AuthCodeKey::Code {
            kind: AuthCodeKind::Device,
            hash: &hash,
        })?
        .ok_or(AuthCodeError::NotFound)?;
    check_usable(&state, AuthCodeStatus::Pending, now)?;
    Ok(state)
}

/// Approve a pending device code, recording `approver` so the session it yields can be revoked with its approver.
///
/// The caller must be an authenticated principal that controls the node: the node's own CLI (which reaches the state database only through the node's local configuration) or an owner session.
///
/// # Errors
///
/// [`AuthCodeError::NotFound`], [`AuthCodeError::Expired`], [`AuthCodeError::AlreadyUsed`], or [`AuthCodeError::Session`].
pub fn approve_device_code(
    db: &StateDb,
    user_code: &str,
    approver: Approver<'_>,
    now: DateTime<Utc>,
) -> Result<(), AuthCodeError> {
    pending_device_code(db, user_code, now)?;
    let hash = normalise_code(user_code)
        .map(|code| code_hash(&code))
        .ok_or(AuthCodeError::NotFound)?;
    if db.approve_device_code(&hash, approver, now)? {
        Ok(())
    } else {
        Err(AuthCodeError::AlreadyUsed)
    }
}

/// Collect the owner session of an approved device code with its poll secret. The session is issued at most once, at the first poll after approval.
///
/// # Errors
///
/// [`AuthCodeError::Pending`] before approval, then [`AuthCodeError::AlreadyUsed`]; [`AuthCodeError::NotFound`], [`AuthCodeError::Expired`], or [`AuthCodeError::Session`].
pub fn poll_device_code(
    db: &StateDb,
    identity: &DeviceIdentity,
    poll_secret: &str,
    now: DateTime<Utc>,
) -> Result<CapabilityToken, AuthCodeError> {
    if poll_secret.len() != POLL_SECRET_CHARS {
        return Err(AuthCodeError::NotFound);
    }
    let hash = poll_hash(poll_secret);
    let key = AuthCodeKey::Poll { hash: &hash };
    let state = db.auth_code(key)?.ok_or(AuthCodeError::NotFound)?;
    if state.status == AuthCodeStatus::Pending && now < state.expires_at {
        return Err(AuthCodeError::Pending);
    }
    check_usable(&state, AuthCodeStatus::Approved, now)?;
    let token = mint_owner_token(identity, now)?;
    if db.redeem_auth_code(
        key,
        AuthCodeStatus::Approved,
        now,
        &token,
        OwnerSessionSource::DeviceCode.wire(),
    )? {
        Ok(token)
    } else {
        Err(AuthCodeError::AlreadyUsed)
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used)]
mod tests {
    use super::*;

    fn node() -> (StateDb, DeviceIdentity, DeviceId) {
        let db = StateDb::open_in_memory().unwrap();
        let identity = DeviceIdentity::generate().unwrap();
        let node = DeviceId::new(identity.device_id.clone());
        (db, identity, node)
    }

    #[test]
    fn an_issued_owner_session_is_recognised() {
        let (db, identity, node) = node();
        let token =
            issue_owner_session(&db, &identity, OwnerSessionSource::SharedSecret, Utc::now())
                .unwrap();
        assert!(is_owner_session(&db, &token, &node).unwrap());
        assert_eq!(db.list_tokens().unwrap().len(), 1);
    }

    #[test]
    fn a_minted_but_unrecorded_token_is_not_an_owner_session() {
        let (db, identity, node) = node();
        let token = mint_owner_token(&identity, Utc::now()).unwrap();
        assert!(!is_owner_session(&db, &token, &node).unwrap());
    }

    #[test]
    fn a_recorded_session_of_another_node_is_not_an_owner_session_here() {
        let (db, identity, _) = node();
        let token =
            issue_owner_session(&db, &identity, OwnerSessionSource::PairingCode, Utc::now())
                .unwrap();
        let other = DeviceId::new(DeviceIdentity::generate().unwrap().device_id);
        assert!(!is_owner_session(&db, &token, &other).unwrap());
    }

    #[test]
    fn only_the_first_shared_secret_is_stored_and_it_is_shown_once() {
        let (db, _, _) = node();
        let now = Utc::now();
        assert!(!verify_shared_secret(&db, "anything").unwrap());
        let secret = create_shared_secret(&db, now).unwrap().unwrap();
        // A second run, or a concurrent one that loses, stores nothing and gets nothing to show.
        assert!(create_shared_secret(&db, now).unwrap().is_none());
        assert!(verify_shared_secret(&db, &secret).unwrap());
        assert!(!verify_shared_secret(&db, "wrong").unwrap());
        assert_ne!(db.shared_secret_hash().unwrap().unwrap(), secret);
    }

    #[test]
    fn rotating_the_shared_secret_revokes_the_sessions_it_issued() {
        let (db, identity, _) = node();
        let now = Utc::now();
        let old = create_shared_secret(&db, now).unwrap().unwrap();
        let by_secret =
            issue_owner_session(&db, &identity, OwnerSessionSource::SharedSecret, now).unwrap();
        let by_pairing =
            issue_owner_session(&db, &identity, OwnerSessionSource::PairingCode, now).unwrap();

        let rotated = rotate_shared_secret(&db, now).unwrap();
        assert_eq!(rotated.revoked_sessions, 1);
        assert!(!verify_shared_secret(&db, &old).unwrap());
        assert!(verify_shared_secret(&db, &rotated.secret).unwrap());
        assert!(db.is_token_revoked(&by_secret.claims.token_id).unwrap());
        assert!(!db.is_token_revoked(&by_pairing.claims.token_id).unwrap());
    }

    #[test]
    fn owner_session_bearers_are_distinct() {
        let (_, identity, _) = node();
        let now = Utc::now();
        let first = mint_owner_token(&identity, now).unwrap();
        let second = mint_owner_token(&identity, now).unwrap();
        assert_ne!(first.claims.bearer, second.claims.bearer);
        assert_ne!(first.claims.token_id, second.claims.token_id);
    }
}
