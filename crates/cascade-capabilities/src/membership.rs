//! Membership of wire-mesh groups: taking over a group's records, and linking peers to a group so that one removal from it ends what they were granted here.
//!
//! All of it covers the whole node, so only the node's own authority reaches it.

use crate::{
    Declaration, Flags, act_query,
    grants::{input, out, refused},
    node::Node,
    operation,
    schema::{Failure, Nothing},
};
use cascade_membership::{GroupState, Import, LinkState, Membership, MembershipError};
use data_encoding::BASE64;
use herald::Contract;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::{collections::BTreeSet, sync::Arc};

/// Records of a group to take over.
#[derive(Debug, Clone, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct MembershipImport {
    /// The group's id: 64 lowercase hexadecimal digits.
    #[schemars(length(min = 1))]
    pub group: String,
    /// Its `group-record`s, each in base64: the admin chain and the admins' logs. The founding record has to be among them the first time.
    #[serde(default)]
    pub records: Vec<String>,
    /// Its `group-signer-record`s, each in base64: the statements that its records are the last, and what else its freshness signers sign.
    #[serde(default)]
    pub signer_records: Vec<String>,
    /// `revocation-entry`s, each in base64, which end device certificates.
    #[serde(default)]
    pub revocations: Vec<String>,
}

/// A record that was not taken over.
#[derive(Debug, Clone, Serialize, JsonSchema)]
pub struct NotTaken {
    /// Which list it was in: `records`, `signer_records` or `revocations`.
    pub list: String,
    /// Its place in the list, from 0.
    pub index: usize,
    /// Why.
    pub reason: String,
}

/// A group as this node holds it.
#[derive(Debug, Clone, Serialize, JsonSchema)]
pub struct Group {
    pub group: String,
    /// The wire-mesh ids of its members.
    pub members: Vec<String>,
    /// Until when its records are known to be the last. Absent when they are not, and then none of its members is admitted.
    pub current_until: Option<String>,
}

/// What an import did.
#[derive(Debug, Clone, Serialize, JsonSchema)]
pub struct MembershipImported {
    /// The group afterwards.
    pub group: Group,
    /// How many records were new here.
    pub new: usize,
    /// The records that were not taken over, which stopped none of the others.
    pub not_taken: Vec<NotTaken>,
}

/// A peer to link to a group.
#[derive(Debug, Clone, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct MembershipLink {
    /// The peer's TLS certificate in PEM, which `cascade p2p-identity --certificate` prints on its node for the folder's identity. Its device id and its wire-mesh id are both derived from it.
    #[schemars(length(min = 1))]
    pub certificate: String,
    /// The group's id: 64 lowercase hexadecimal digits.
    #[schemars(length(min = 1))]
    pub group: String,
    /// The wire-mesh device certificate, in base64, that says which member's device the peer is. Leave it out when the peer's own key is the member's. Link the peer again with a renewed one before it lapses.
    #[serde(default)]
    pub device_certificate: Option<String>,
}

/// A linked peer.
#[derive(Debug, Clone, Serialize, JsonSchema)]
pub struct Linked {
    /// The peer's device id.
    pub peer: String,
    /// The group it is linked to.
    pub group: String,
    /// The wire-mesh id of its key, which the group's admins admit when the peer's own key is the member's.
    pub key_id: String,
    /// Whether a device certificate says whose device it is.
    pub has_device_certificate: bool,
    /// Whether it may use what it is granted now.
    pub admitted: bool,
    /// Why it may not.
    pub refusal: Option<String>,
}

/// A peer whose link to end.
#[derive(Debug, Clone, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct MembershipUnlink {
    /// The device id of the peer.
    #[schemars(length(min = 1))]
    pub peer: String,
}

/// What ending a link did.
#[derive(Debug, Clone, Copy, Serialize, JsonSchema)]
pub struct Unlinked {
    /// Whether the peer had a link.
    pub unlinked: bool,
}

/// The linked peers and their groups.
#[derive(Debug, Clone, Serialize, JsonSchema)]
pub struct MembershipList {
    pub links: Vec<Linked>,
    /// The groups they are linked to whose records this node holds.
    pub groups: Vec<Group>,
}

fn failed(error: &MembershipError) -> Failure {
    let code = match error {
        MembershipError::Storage(_) => "store",
        MembershipError::Unfounded(_) => "not_found",
        MembershipError::Group(_)
        | MembershipError::Founding(_)
        | MembershipError::Certificate(_)
        | MembershipError::DeviceCertificate(_) => "invalid_input",
    };
    refused(code, error.to_string())
}

fn decoded(name: &str, texts: &[String]) -> Result<Vec<Vec<u8>>, Failure> {
    texts
        .iter()
        .enumerate()
        .map(|(index, text)| {
            BASE64
                .decode(text.trim().as_bytes())
                .map_err(|error| refused("invalid_input", format!("{name}[{index}]: {error}")))
        })
        .collect()
}

fn group_view(state: GroupState) -> Result<Group, Failure> {
    let current_until = state
        .current_until
        .map(|at| {
            i64::try_from(at)
                .ok()
                .and_then(chrono::DateTime::from_timestamp_millis)
                .map(|at| at.to_rfc3339_opts(chrono::SecondsFormat::Secs, true))
                .ok_or_else(|| refused("store", format!("{at} is no time a statement can end")))
        })
        .transpose()?;
    Ok(Group {
        group: state.group,
        members: state.members,
        current_until,
    })
}

fn link_view(state: LinkState) -> Linked {
    Linked {
        peer: state.peer,
        group: state.group,
        key_id: state.key_id,
        has_device_certificate: state.has_device_certificate,
        admitted: state.refusal.is_none(),
        refusal: state.refusal,
    }
}

async fn import(node: Arc<Node>, value: Value) -> Result<Value, Failure> {
    let request = input::<MembershipImport>(value)?;
    let import = Import {
        records: decoded("records", &request.records)?,
        signer_records: decoded("signer_records", &request.signer_records)?,
        revocations: decoded("revocations", &request.revocations)?,
    };
    let imported = node
        .membership()
        .import(&request.group, &import)
        .await
        .map_err(|error| failed(&error))?;
    out(&MembershipImported {
        group: group_view(imported.state)?,
        new: imported.new,
        not_taken: imported
            .not_taken
            .into_iter()
            .map(|entry| NotTaken {
                list: entry.list.to_owned(),
                index: entry.index,
                reason: entry.reason,
            })
            .collect(),
    })
}

async fn link(node: Arc<Node>, value: Value) -> Result<Value, Failure> {
    let request = input::<MembershipLink>(value)?;
    let certificate = request
        .device_certificate
        .map(|text| decoded("device_certificate", &[text]))
        .transpose()?;
    let state = node
        .membership()
        .link(
            &request.certificate,
            &request.group,
            certificate
                .as_ref()
                .and_then(|list| list.first())
                .map(Vec::as_slice),
        )
        .await
        .map_err(|error| failed(&error))?;
    out(&link_view(state))
}

async fn unlink(node: Arc<Node>, value: Value) -> Result<Value, Failure> {
    let request = input::<MembershipUnlink>(value)?;
    let unlinked = node
        .membership()
        .unlink(&request.peer)
        .await
        .map_err(|error| failed(&error))?;
    out(&Unlinked { unlinked })
}

async fn listed(membership: &Membership) -> Result<MembershipList, Failure> {
    let links = membership.links().await.map_err(|error| failed(&error))?;
    let ids: BTreeSet<&str> = links.iter().map(|link| link.group.as_str()).collect();
    let mut groups = Vec::new();
    for id in ids {
        if let Some(state) = membership.group(id).await.map_err(|error| failed(&error))? {
            groups.push(group_view(state)?);
        }
    }
    Ok(MembershipList {
        links: links.into_iter().map(link_view).collect(),
        groups,
    })
}

async fn list(node: Arc<Node>, _: Value) -> Result<Value, Failure> {
    // Reading never creates the database of a node that was never started.
    if !node.has_state() {
        return out(&MembershipList {
            links: vec![],
            groups: vec![],
        });
    }
    out(&listed(&node.membership()).await?)
}

/// The membership capabilities with their handlers.
pub fn capabilities(node: &Arc<Node>) -> Vec<(Contract, Arc<dyn herald::Handler>)> {
    vec![
        operation::<MembershipImport, MembershipImported, _, _>(
            node,
            &Declaration {
                name: "membership.import",
                title: "Take over a group's records",
                description: "Take over the records of a wire-mesh group, from wherever they were obtained: each proves itself. A removal among them counts from the next frame on. Import a new statement of the group's freshness signers before the last one ends, or the group's members are refused until one arrives.",
                needed: "grant:admin",
            },
            Flags::IDEMPOTENT,
            import,
        ),
        operation::<MembershipLink, Linked, _, _>(
            node,
            &Declaration {
                name: "membership.link",
                title: "Link a peer to a group",
                description: "Make what a peer is granted here depend on its membership of a wire-mesh group. It is restricted (`share.restrict`), so it has only what it is granted, and it can use that only while it is a member by records known to be current. Once it is removed from the group it reads, writes and calls nothing on this node.",
                needed: "grant:admin",
            },
            Flags::IDEMPOTENT,
            link,
        ),
        operation::<MembershipUnlink, Unlinked, _, _>(
            node,
            &Declaration {
                name: "membership.unlink",
                title: "End a peer's link to its group",
                description: "Stop asking for a peer's membership. It stays restricted and can use what it is still granted, also when it was removed from the group, so withdraw its grants first if it should have nothing.",
                needed: "grant:admin",
            },
            Flags {
                destructive: true,
                idempotent: true,
                confirm: true,
            },
            unlink,
        ),
        act_query::<Nothing, MembershipList, _, _>(
            node,
            &Declaration {
                name: "membership.list",
                title: "List linked peers",
                description: "The peers linked to a wire-mesh group, whether each is admitted now and why not, and what this node holds of their groups.",
                needed: "status:read",
            },
            list,
        ),
    ]
}

fn admitted_line(link: &Value) -> String {
    let text = |name: &str| link[name].as_str().unwrap_or_default();
    let state = link["refusal"].as_str().map_or_else(
        || "admitted".to_owned(),
        |reason| format!("refused: {reason}"),
    );
    format!("{} in group {}: {state}", text("peer"), text("group"))
}

/// `membership.link` as text for a terminal.
#[must_use]
pub fn linked_text(result: &Value) -> String {
    format!(
        "{}\nIts wire-mesh id is {}.",
        admitted_line(result),
        result["key_id"].as_str().unwrap_or_default()
    )
}

/// `membership.unlink` as text for a terminal.
#[must_use]
pub fn unlinked_text(result: &Value) -> String {
    if result["unlinked"] == Value::Bool(true) {
        "The peer is no longer linked to a group. It stays restricted to what it is granted."
            .to_owned()
    } else {
        "The peer is linked to no group.".to_owned()
    }
}

fn group_line(group: &Value) -> String {
    let members = group["members"].as_array().map_or(0, Vec::len);
    let standing = group["current_until"].as_str().map_or_else(
        || "not known to be current, so nobody is admitted".to_owned(),
        |until| format!("current until {until}"),
    );
    format!(
        "Group {}: {members} member(s), {standing}",
        group["group"].as_str().unwrap_or_default()
    )
}

/// `membership.import` as text for a terminal.
#[must_use]
pub fn imported_text(result: &Value) -> String {
    let mut lines = vec![
        group_line(&result["group"]),
        format!("{} new record(s)", result["new"]),
    ];
    lines.extend(
        result["not_taken"]
            .as_array()
            .into_iter()
            .flatten()
            .map(|entry| {
                format!(
                    "  not taken: {}[{}]: {}",
                    entry["list"].as_str().unwrap_or_default(),
                    entry["index"],
                    entry["reason"].as_str().unwrap_or_default()
                )
            }),
    );
    lines.join("\n")
}

/// `membership.list` as text for a terminal.
#[must_use]
pub fn list_text(result: &Value) -> String {
    let rows = |name: &str| result[name].as_array().cloned().unwrap_or_default();
    let links = rows("links");
    if links.is_empty() {
        return "No peer is linked to a group.".to_owned();
    }
    links
        .iter()
        .map(admitted_line)
        .chain(rows("groups").iter().map(group_line))
        .collect::<Vec<_>>()
        .join("\n")
}
