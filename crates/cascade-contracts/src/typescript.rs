//! The capability contracts as TypeScript declarations, for the PWA.
//!
//! The PWA calls capabilities by name and needs their input and output types. Writing those by hand is how the page's types drifted from the daemon's before; here they are derived from the same schemas the daemon validates against, so a change to a contract changes the declarations in the same build, and a test fails when the page's copy is stale.
//!
//! Only the schema keywords the registry's derives produce are understood (objects, arrays, strings, numbers, booleans, null, enumerations, constants, unions and index signatures); a keyword outside that set is an error, so an unsupported schema is found here and not as a wrong type in the page.

use crate::Contracts;
use herald::{Contract, Kind};
use serde_json::{Map, Value};
use std::fmt::Write as _;

/// The declarations for every capability a network caller is offered.
///
/// # Errors
///
/// A message naming the capability and the schema keyword that cannot be expressed as a type.
pub fn declarations(contracts: &Contracts) -> Result<String, String> {
    let mut map = String::new();
    let mut kinds = String::new();
    let mut error = None;
    for contract in contracts.network() {
        let name = &contract.id.name;
        let entry = entry(contract).map_err(|message| format!("{name}: {message}"))?;
        writeln!(map, "  '{name}': {entry};").map_err(|e| e.to_string())?;
        let kind = kind_name(&contract.kind);
        writeln!(kinds, "  '{name}': '{kind}',").map_err(|e| e.to_string())?;
        error.get_or_insert_with(|| contract.error_schema.clone());
    }
    let error = error.ok_or("the registry offers the network no capability")?;
    let failure = ts_type(&error, 0).map_err(|message| format!("the error schema: {message}"))?;
    Ok(format!(
        "{HEADER}\nexport interface CapabilityMap {{\n{map}}}\n\nexport type CapabilityName = keyof CapabilityMap;\n\nexport type CapabilityInput<N extends CapabilityName> = CapabilityMap[N]['input'];\n\nexport type CapabilityOutput<N extends CapabilityName> = CapabilityMap[N]['output'];\n\nexport type CapabilityKind = CapabilityMap[CapabilityName]['kind'];\n\n/** The kind of each capability: an operation changes state and so carries an idempotency key, a query does not. */\nexport const capabilityKinds: Record<CapabilityName, CapabilityKind> = {{\n{kinds}}};\n\n/** What a capability reports when it fails: a stable code and a message. */\nexport type CapabilityFailure = {failure};\n"
    ))
}

const HEADER: &str = "// The capabilities a network caller is offered, with their input and output types.\n// Derived from the registry's JSON Schemas by `cargo test -p cascade-contracts` (regenerate with\n// `UPDATE_CAPABILITY_TYPES=1 cargo test -p cascade-contracts`). Do not edit by hand.\n";

const fn kind_name(kind: &Kind) -> &'static str {
    match kind {
        Kind::Query => "query",
        Kind::Operation => "operation",
        Kind::Subscription => "subscription",
        Kind::Content => "content",
        Kind::Stream => "stream",
    }
}

fn entry(contract: &Contract) -> Result<String, String> {
    let input = ts_type(&contract.input_schema, 4)?;
    let output = ts_type(&contract.output_schema, 4)?;
    let kind = kind_name(&contract.kind);
    let mut text = format!("{{\n    kind: '{kind}';\n    input: {input};\n    output: {output};\n");
    if matches!(contract.kind, Kind::Subscription) {
        let event = ts_type(&contract.event_schema, 4)?;
        writeln!(text, "    event: {event};").map_err(|e| e.to_string())?;
    }
    text.push_str("  }");
    Ok(text)
}

/// The keywords that carry no type and are skipped.
const ANNOTATIONS: &[&str] = &[
    "$schema",
    "title",
    "description",
    "default",
    "format",
    "minimum",
    "maximum",
    "minLength",
    "minItems",
];

fn indent(depth: usize) -> String {
    " ".repeat(depth)
}

fn ts_type(schema: &Value, depth: usize) -> Result<String, String> {
    let object = match schema {
        Value::Bool(true) => return Ok("unknown".to_owned()),
        Value::Bool(false) => return Ok("never".to_owned()),
        Value::Object(object) => object,
        other => {
            return Err(format!(
                "a schema must be an object or a boolean, not {other}"
            ));
        }
    };
    for key in object.keys() {
        let known = ANNOTATIONS.contains(&key.as_str())
            || [
                "type",
                "properties",
                "required",
                "additionalProperties",
                "items",
                "enum",
                "const",
                "oneOf",
            ]
            .contains(&key.as_str());
        if !known {
            return Err(format!(
                "the schema keyword `{key}` has no TypeScript form here"
            ));
        }
    }
    if let Some(constant) = object.get("const") {
        return Ok(constant.to_string());
    }
    if let Some(Value::Array(values)) = object.get("enum") {
        return Ok(values
            .iter()
            .map(Value::to_string)
            .collect::<Vec<_>>()
            .join(" | "));
    }
    if let Some(Value::Array(variants)) = object.get("oneOf") {
        let parts: Result<Vec<_>, _> = variants.iter().map(|v| ts_type(v, depth)).collect();
        return Ok(parts?.join(" | "));
    }
    match object.get("type") {
        Some(Value::String(name)) => typed(name, object, depth),
        Some(Value::Array(names)) => {
            let parts: Result<Vec<_>, String> = names
                .iter()
                .map(|name| {
                    name.as_str()
                        .ok_or_else(|| "a type name must be a string".to_owned())
                        .and_then(|name| typed(name, object, depth))
                })
                .collect();
            Ok(parts?.join(" | "))
        }
        None => Ok("unknown".to_owned()),
        Some(other) => Err(format!("`type` must be a string or an array, not {other}")),
    }
}

fn typed(name: &str, object: &Map<String, Value>, depth: usize) -> Result<String, String> {
    match name {
        "string" => Ok("string".to_owned()),
        "integer" | "number" => Ok("number".to_owned()),
        "boolean" => Ok("boolean".to_owned()),
        "null" => Ok("null".to_owned()),
        "array" => {
            let item = object
                .get("items")
                .map_or_else(|| Ok("unknown".to_owned()), |items| ts_type(items, depth))?;
            Ok(if item.contains(' ') || item.contains('\n') {
                format!("Array<{item}>")
            } else {
                format!("{item}[]")
            })
        }
        "object" => object_type(object, depth),
        other => Err(format!(
            "the schema type `{other}` has no TypeScript form here"
        )),
    }
}

fn object_type(object: &Map<String, Value>, depth: usize) -> Result<String, String> {
    let required: Vec<&str> = object
        .get("required")
        .and_then(Value::as_array)
        .map(|names| names.iter().filter_map(Value::as_str).collect())
        .unwrap_or_default();
    let properties = object.get("properties").and_then(Value::as_object);
    let mut lines = Vec::new();
    if let Some(properties) = properties {
        for (name, schema) in properties {
            let optional = if required.contains(&name.as_str()) {
                ""
            } else {
                "?"
            };
            let inner = ts_type(schema, depth + 2)?;
            lines.push(format!("{}{name}{optional}: {inner};", indent(depth + 2)));
        }
    }
    match object.get("additionalProperties") {
        Some(schema @ Value::Object(_)) => {
            let inner = ts_type(schema, depth + 2)?;
            lines.push(format!("{}[key: string]: {inner};", indent(depth + 2)));
        }
        _ if lines.is_empty() => return Ok("Record<string, never>".to_owned()),
        _ => {}
    }
    Ok(format!("{{\n{}\n{}}}", lines.join("\n"), indent(depth)))
}

#[cfg(test)]
#[path = "typescript_tests.rs"]
mod tests;
