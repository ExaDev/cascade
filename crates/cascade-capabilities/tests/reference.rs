//! `docs/capability-reference.md` is the rendering of the registry, and a test fails when the two differ. Run it with `UPDATE_CAPABILITY_REFERENCE=1` to rewrite the document after changing a capability.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::indexing_slicing)]

use cascade_capabilities::{Node, Ports, Reach, exposure, registry};
use herald::{Contract, exposure::Surface};
use serde_json::Value;
use std::{fmt::Write as _, path::PathBuf, sync::Arc};

const fn dead(_: &std::path::Path, _: u32) -> bool {
    false
}

/// One row per top-level property of an object schema: its name, type, whether it is required and its description.
fn properties(schema: &Value) -> Vec<(String, String, bool, String)> {
    let required: Vec<&str> = schema["required"]
        .as_array()
        .map(|names| names.iter().filter_map(Value::as_str).collect())
        .unwrap_or_default();
    let Some(properties) = schema["properties"].as_object() else {
        return Vec::new();
    };
    let mut rows: Vec<_> = properties
        .iter()
        .map(|(name, property)| {
            let kind = match &property["type"] {
                Value::String(kind) => kind.clone(),
                Value::Array(kinds) => kinds
                    .iter()
                    .filter_map(Value::as_str)
                    .collect::<Vec<_>>()
                    .join(" or "),
                _ if property["enum"].is_array() => "enum".to_owned(),
                _ => "any".to_owned(),
            };
            (
                name.clone(),
                kind,
                required.contains(&name.as_str()),
                property["description"].as_str().unwrap_or("").to_owned(),
            )
        })
        .collect();
    rows.sort();
    rows
}

fn table(out: &mut String, schema: &Value, secrets: &[String]) {
    let rows = properties(schema);
    if rows.is_empty() {
        out.push_str("None.\n\n");
        return;
    }
    out.push_str("| Field | Type | Required | Description |\n| --- | --- | --- | --- |\n");
    for (name, kind, required, description) in rows {
        let secret = if secrets.contains(&format!("/{name}")) {
            " Secret: never kept in an operation record."
        } else {
            ""
        };
        let _ = writeln!(
            out,
            "| `{name}` | {kind} | {} | {}{secret} |",
            if required { "yes" } else { "no" },
            description.replace('|', "\\|").replace('\n', " "),
        );
    }
    out.push('\n');
}

fn render() -> String {
    let dir = tempfile::tempdir().unwrap();
    let node = Arc::new(Node::new(dir.path().to_path_buf(), dead));
    let dispatcher = registry(&node, &Arc::new(Ports::new(Arc::clone(&node)))).unwrap();
    let local = exposure(&dispatcher, Reach::Local);
    let network = exposure(&dispatcher, Reach::Network);
    let mut contracts: Vec<&Contract> = dispatcher.contracts().collect();
    contracts.sort_by(|a, b| a.id.name.cmp(&b.id.name));

    let mut out = String::from(
        "# Capability reference\n\nGenerated from the capability registry by `crates/cascade-capabilities/tests/reference.rs`: do not edit it by hand. Run `UPDATE_CAPABILITY_REFERENCE=1 cargo test -p cascade-capabilities --test reference` after changing a capability.\n\nEach capability is a versioned contract. The command line, the HTTP API (`/v1/capabilities`, with the machine-readable form at `/v1/openapi.json`) and MCP are all derived from the same contract, so they accept and return the same fields. A caller needs the Cascade capability named under *Needs* over the folder or scope the call names; a capability marked *confirmation* is first answered with a challenge that the caller resubmits.\n\n",
    );
    for contract in contracts {
        let id = &contract.id;
        let _ = writeln!(out, "## `{}`\n", id.name);
        let metadata = &contract.metadata;
        let title = metadata.title.as_deref().unwrap_or_default();
        let _ = writeln!(
            out,
            "{title}. {}\n",
            metadata.description.as_deref().unwrap_or_default()
        );
        let mut facts = vec![
            format!("version {}", id.version),
            format!("kind {:?}", contract.kind).to_lowercase(),
            format!("needs `{}`", contract.required_capabilities.join("`, `")),
        ];
        if let Some(resource) = &contract.resource {
            facts.push(format!("scoped by `{resource}`"));
        }
        if contract.confirmation_required {
            facts.push("confirmation".to_owned());
        }
        if metadata.destructive {
            facts.push("destructive".to_owned());
        }
        if metadata.idempotent {
            facts.push("idempotent".to_owned());
        }
        let cli = local.exposes(Surface::Cli, &id.clone());
        let api = network.exposes(Surface::Api, &id.clone());
        facts.push(
            match (cli, api) {
                (true, true) => "offered on the command line, MCP and the HTTP API",
                (true, false) => "offered on the command line and over local MCP only",
                (false, true) => "offered on the HTTP API and network MCP only",
                (false, false) if network.exposes(Surface::Peer, &id.clone()) => {
                    "offered to peers over the node protocol only"
                }
                (false, false) => "offered nowhere",
            }
            .to_owned(),
        );
        let _ = writeln!(out, "{}.\n", facts.join("; "));
        out.push_str("**Input**\n\n");
        table(&mut out, &contract.input_schema, &contract.secrets.input);
        out.push_str("**Output**\n\n");
        table(&mut out, &contract.output_schema, &contract.secrets.output);
    }
    out
}

#[test]
fn the_capability_reference_matches_the_registry() {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../docs/capability-reference.md");
    let rendered = render();
    if std::env::var_os("UPDATE_CAPABILITY_REFERENCE").is_some() {
        std::fs::write(&path, &rendered).unwrap();
    }
    // A Windows checkout may have converted the line endings.
    let committed = std::fs::read_to_string(&path)
        .unwrap_or_default()
        .replace("\r\n", "\n");
    assert!(
        committed == rendered,
        "docs/capability-reference.md is out of date: run `UPDATE_CAPABILITY_REFERENCE=1 cargo test -p cascade-capabilities --test reference` and commit the result"
    );
}
