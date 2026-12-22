//! Issuing and revoking capability tokens: portable, signed grants a bearer presents to this node.
//!
//! A token is signed by the node's own key, so issuing one is conferring authority and is bounded the way `grant.add` is: a caller issues only what it holds itself, over no wider a scope and for no longer than its own authority lasts. The token is a bearer credential, so it is declared secret and a durable runtime never stores it.

use crate::{
    Acting, Declaration, Flags,
    grants::{conferral, input, label, out, parse_capabilities, parse_time, refused, scope_of},
    node::Node,
    operation_as,
    schema::Failure,
};
use cascade_engine::manage::{
    Capability, authorises,
    token::{CapabilityToken, derive_token_id},
};
use chrono::Utc;
use herald::Contract;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::sync::Arc;

/// A token to mint.
#[derive(Debug, Clone, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct TokenIssue {
    /// The device that may present it.
    #[schemars(length(min = 1))]
    pub bearer: String,
    /// The capability it confers, as its wire name such as `status:read`.
    pub capability: String,
    /// The scope: a folder path, or `*` for the whole node. Dangerous capabilities and the data verbs are never issued node-wide.
    pub scope: String,
    /// When it lapses, as an RFC 3339 timestamp. A token always lapses, and never later than the issuer's own authority.
    pub expires: String,
}

/// A token that was issued.
#[derive(Debug, Clone, Serialize, JsonSchema)]
pub struct Issued {
    /// The handle a revoke names.
    pub token_id: String,
    pub capability: String,
    pub bearer: String,
    pub scope: String,
    pub expires: String,
    /// The signed token as JSON, for the bearer to carry. It is a credential: anyone who holds it and is the bearer can use it.
    pub token: String,
}

/// A token to revoke.
#[derive(Debug, Clone, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct TokenRevoke {
    /// The id `token.list` shows.
    #[schemars(length(min = 1))]
    pub token_id: String,
}

/// What revoking a token did.
#[derive(Debug, Clone, Copy, Serialize, JsonSchema)]
pub struct TokenRevoked {
    /// The token was valid until now.
    pub revoked: bool,
    /// How many sessions and tokens it approved or minted were revoked with it.
    pub descendants_revoked: usize,
}

fn issued(node: &Arc<Node>, acting: &Acting, issue: TokenIssue) -> Result<Value, Failure> {
    let TokenIssue {
        bearer,
        capability,
        scope,
        expires,
    } = issue;
    if bearer.trim().is_empty() {
        return Err(refused(
            "invalid_input",
            "a token needs a bearer device".to_owned(),
        ));
    }
    let capability = parse_capabilities(&[capability])?
        .pop()
        .ok_or_else(|| refused("invalid_input", "a token needs a capability".to_owned()))?;
    let scope = scope_of(&scope);
    let requested = parse_time(&expires)?;
    let mut conferral = conferral(node, acting, &[capability], &scope, Some(requested))?;
    let expiry = conferral
        .expiries
        .pop()
        .flatten()
        .ok_or_else(|| refused("denied", "the token would not lapse".to_owned()))?;
    // The full identity is loaded so the signature proves possession of the node's key, not anything derivable from its public device id.
    let identity = node.owner_identity()?;
    let issuer = cascade_engine::manage::DeviceId::new(identity.device_id.clone());
    let bearer_id = cascade_engine::manage::DeviceId::new(bearer.clone());
    let issued_at = Utc::now();
    let token_id = derive_token_id(&issuer, &bearer_id, capability, &scope, expiry, issued_at);
    let token = CapabilityToken::issue(
        token_id.clone(),
        &identity,
        &bearer_id,
        capability,
        scope.clone(),
        expiry,
    )
    .map_err(|error| refused("signing", format!("the node's key could not sign: {error}")))?;
    let json = serde_json::to_string(&token).map_err(|e| Failure::store(&e))?;
    node.open_db()?
        .insert_token(&token, issued_at)
        .map_err(|e| Failure::store(&e))?;
    out(&Issued {
        token_id,
        capability: capability.as_wire().to_owned(),
        bearer,
        scope: label(&scope),
        expires: expiry.to_rfc3339_opts(chrono::SecondsFormat::Secs, true),
        token: json,
    })
}

async fn token_issue(node: Arc<Node>, value: Value, acting: Acting) -> Result<Value, Failure> {
    let issue = input::<TokenIssue>(value)?;
    tokio::task::spawn_blocking(move || issued(&node, &acting, issue))
        .await
        .map_err(|e| Failure::store(&e))?
}

fn revoked(node: &Arc<Node>, acting: &Acting, token_id: &str) -> Result<Value, Failure> {
    let db = node.open_db()?;
    if !acting.is_node() {
        // A token's scope is a fact about the stored token, so a folder administrator reaches only tokens over that folder, and a token this node did not issue is the node's own to withdraw.
        let caller = acting
            .caller
            .as_ref()
            .map(|caller| caller.device.clone())
            .ok_or_else(|| refused("denied", "there is no caller".to_owned()))?;
        let scope = db
            .list_tokens()
            .map_err(|e| Failure::store(&e))?
            .into_iter()
            .find(|record| record.token.claims.token_id == token_id)
            .map(|record| record.token.claims.scope)
            .ok_or_else(|| {
                refused(
                    "denied",
                    "the caller cannot revoke a token it cannot see the scope of".to_owned(),
                )
            })?;
        let grants = crate::grants::backing(node, acting)?;
        if !authorises(&grants, &caller, Capability::GrantAdmin, &scope, Utc::now()) {
            return Err(refused(
                "denied",
                "the caller does not administer grants over that scope".to_owned(),
            ));
        }
    }
    let revocation = db
        .revoke_token_tree(token_id, Utc::now())
        .map_err(|e| Failure::store(&e))?;
    out(&TokenRevoked {
        revoked: revocation.newly_revoked,
        descendants_revoked: revocation.descendants_revoked,
    })
}

async fn token_revoke(node: Arc<Node>, value: Value, acting: Acting) -> Result<Value, Failure> {
    let TokenRevoke { token_id } = input(value)?;
    tokio::task::spawn_blocking(move || revoked(&node, &acting, &token_id))
        .await
        .map_err(|e| Failure::store(&e))?
}

/// The token capabilities with their handlers.
pub fn capabilities(node: &Arc<Node>) -> Vec<(Contract, Arc<dyn herald::Handler>)> {
    let (mut issue, issue_handler) = operation_as::<TokenIssue, Issued, _, _>(
        node,
        &Declaration {
            name: "token.issue",
            title: "Issue a capability token",
            description: "Mint a signed token that lets a device present one capability over a folder or the whole node until it lapses. A caller can issue only what it holds itself, over no wider a scope and for no longer than its own authority lasts. The token is a credential and is shown once.",
            needed: "grant:admin",
        },
        // Every issue mints a new token.
        Flags {
            destructive: false,
            idempotent: false,
            confirm: false,
        },
        token_issue,
    );
    issue.resource = Some("/scope".to_owned());
    issue.secrets.output = vec!["/token".to_owned()];
    vec![
        (issue, issue_handler),
        operation_as::<TokenRevoke, TokenRevoked, _, _>(
            node,
            &Declaration {
                name: "token.revoke",
                title: "Revoke a token",
                description: "Revoke a token by the id `token.list` shows, with every session and token it approved or minted. It stops authorising at once.",
                needed: "grant:admin",
            },
            Flags {
                destructive: true,
                idempotent: true,
                confirm: true,
            },
            token_revoke,
        ),
    ]
}

/// `token.issue` as text for a terminal: the token's JSON, for the bearer to carry.
#[must_use]
pub fn issued_text(result: &Value) -> String {
    result["token"].as_str().unwrap_or_default().to_owned()
}

/// `token.revoke` as text for a terminal.
#[must_use]
pub fn revoked_text(result: &Value) -> String {
    if result["revoked"] == Value::Bool(true) {
        format!(
            "Token revoked, with {} session(s) and token(s) it approved or minted.",
            result["descendants_revoked"]
        )
    } else {
        "The token was already revoked.".to_owned()
    }
}
