//! Schemas for the capabilities' inputs, outputs and failures, derived from the Rust types so the contract and the code cannot disagree.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::Value;

/// The JSON Schema of `T`.
pub fn of<T: JsonSchema>() -> Value {
    Value::from(schemars::schema_for!(T))
}

/// The input of a capability that takes none.
#[derive(Debug, Clone, Copy, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Nothing {}

/// How a capability reports that it could not answer.
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct Failure {
    /// A stable, machine-readable code, such as `store`.
    pub code: String,
    /// What went wrong, for a person.
    pub message: String,
}

impl std::fmt::Display for Failure {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}: {}", self.code, self.message)
    }
}

impl std::error::Error for Failure {}

impl Failure {
    /// A failure reading the node's state database.
    pub fn store(error: &impl std::fmt::Display) -> Self {
        Self {
            code: "store".to_owned(),
            message: error.to_string(),
        }
    }
}
