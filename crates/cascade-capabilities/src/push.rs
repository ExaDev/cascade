//! Merging a `.cascade` fragment into a folder's rules: the pins and lifecycle policies it declares.
//!
//! The folder the fragment is rooted at is the resource the authoriser checks against `config:push`, and the engine confines every rule path to it before applying any, so a fragment that escapes its folder is refused whole.

use crate::{
    Declaration, Flags,
    grants::{input, out},
    node::Node,
    operation,
    schema::Failure,
};
use cascade_engine::manage::ManageCommandExecutor;
use cascade_engine::manage::command::ManageConfigFormat;
use herald::Contract;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::sync::Arc;

/// How a fragment is written.
#[derive(Debug, Clone, Copy, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Format {
    /// `.gitignore` lines, which become ignore rules.
    Gitignore,
    /// A TOML fragment.
    Toml,
    /// A YAML fragment.
    Yaml,
    /// A JSON fragment.
    Json,
}

impl From<Format> for ManageConfigFormat {
    fn from(format: Format) -> Self {
        match format {
            Format::Gitignore => Self::Gitignore,
            Format::Toml => Self::Toml,
            Format::Yaml => Self::Yaml,
            Format::Json => Self::Json,
        }
    }
}

/// A fragment to merge into a folder.
#[derive(Debug, Clone, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ConfigPush {
    /// The folder the fragment is rooted at.
    #[schemars(length(min = 1))]
    pub folder: String,
    /// How the fragment is written.
    pub format: Format,
    /// The fragment itself.
    pub body: String,
}

/// What merging a fragment did.
#[derive(Debug, Clone, Serialize, JsonSchema)]
pub struct Pushed {
    /// The engine's account of the merge.
    pub summary: String,
}

async fn config_push(node: Arc<Node>, value: Value) -> Result<Value, Failure> {
    let ConfigPush {
        folder,
        format,
        body,
    } = input(value)?;
    let summary = node
        .engine()?
        .manage_config_push(format.into(), &folder, &body)
        .await
        .map_err(|error| Failure {
            code: "rejected".to_owned(),
            message: format!("the fragment was refused: {error}"),
        })?;
    out(&Pushed { summary })
}

/// The config push capability with its handler.
pub fn capabilities(node: &Arc<Node>) -> Vec<(Contract, Arc<dyn herald::Handler>)> {
    let (mut contract, handler) = operation::<ConfigPush, Pushed, _, _>(
        node,
        &Declaration {
            name: "config.push",
            title: "Merge a configuration fragment into a folder",
            description: "Merge a fragment of `.cascade` rules into a folder: the pins and lifecycle policies it declares are applied, and a fragment with a rule outside the folder is refused whole.",
            needed: "config:push",
        },
        // Merging the same fragment again adds its policies a second time.
        Flags {
            destructive: false,
            idempotent: false,
            confirm: false,
        },
        config_push,
    );
    contract.resource = Some("/folder".to_owned());
    vec![(contract, handler)]
}

/// `config.push` as text for a terminal.
#[must_use]
pub fn pushed_text(result: &Value) -> String {
    result["summary"].as_str().unwrap_or_default().to_owned()
}
