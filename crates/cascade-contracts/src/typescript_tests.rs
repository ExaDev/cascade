//! Tests for the TypeScript declarations, declared from `typescript.rs` so they stay a child module.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::indexing_slicing)]

use super::*;
use serde_json::json;

#[test]
fn an_object_has_optional_members_where_the_schema_does_not_require_them() {
    let schema = json!({
        "type": "object",
        "properties": {
            "path": {"type": "string"},
            "recursive": {"type": "boolean", "default": true},
            "size": {"type": ["integer", "null"]}
        },
        "required": ["path"],
        "additionalProperties": false
    });
    assert_eq!(
        ts_type(&schema, 0).unwrap(),
        "{\n  path: string;\n  recursive?: boolean;\n  size?: number | null;\n}"
    );
}

#[test]
fn an_object_without_members_takes_no_keys_and_a_schema_valued_one_is_a_map() {
    assert_eq!(
        ts_type(&json!({"type": "object", "additionalProperties": false}), 0).unwrap(),
        "Record<string, never>"
    );
    assert_eq!(
        ts_type(
            &json!({"type": "object", "additionalProperties": {"type": "string"}}),
            0
        )
        .unwrap(),
        "{\n  [key: string]: string;\n}"
    );
}

#[test]
fn enumerations_constants_arrays_and_unions_have_their_forms() {
    assert_eq!(
        ts_type(&json!({"type": "string", "enum": ["file", "dir"]}), 0).unwrap(),
        "\"file\" | \"dir\""
    );
    assert_eq!(ts_type(&json!({"const": "x"}), 0).unwrap(), "\"x\"");
    assert_eq!(
        ts_type(&json!({"type": "array", "items": {"type": "string"}}), 0).unwrap(),
        "string[]"
    );
    assert_eq!(
        ts_type(
            &json!({"oneOf": [{"type": "string"}, {"type": "integer"}]}),
            0
        )
        .unwrap(),
        "string | number"
    );
}

#[test]
fn a_keyword_with_no_form_is_an_error_naming_it() {
    let error = ts_type(&json!({"type": "string", "pattern": "^a"}), 0).unwrap_err();
    assert!(error.contains("pattern"), "{error}");
}

/// The page's copy of the declarations is the one the registry produces.
#[test]
fn the_pwas_declarations_match_the_registry() {
    let produced = declarations(&Contracts::embedded()).unwrap();
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../apps/web/src/api/generated/capabilities.ts");
    if std::env::var_os("UPDATE_CAPABILITY_TYPES").is_some() {
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(&path, &produced).unwrap();
    }
    let held = std::fs::read_to_string(&path).unwrap_or_default();
    // A checkout on Windows may have converted line endings.
    assert_eq!(
        held.replace("\r\n", "\n"),
        produced,
        "apps/web/src/api/generated/capabilities.ts is stale: regenerate it with UPDATE_CAPABILITY_TYPES=1 cargo test -p cascade-contracts"
    );
}
