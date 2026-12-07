// SPDX-License-Identifier: Apache-2.0 OR MIT

//! The closed schemas of `docs/ux-contract.md` and `docs/api-sketch.md`, as the
//! specifications write them, for the tests that check documents against them.

use std::collections::BTreeMap;
use std::sync::OnceLock;

use serde_json::Value;

/// Every ```` ```json ```` block with a `$schema` key in the two documents, by `$id`.
fn schemas() -> &'static BTreeMap<String, Value> {
    static SCHEMAS: OnceLock<BTreeMap<String, Value>> = OnceLock::new();
    SCHEMAS.get_or_init(|| {
        let docs = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs");
        let mut found = BTreeMap::new();
        for name in ["ux-contract.md", "api-sketch.md"] {
            let text = std::fs::read_to_string(docs.join(name))
                .unwrap()
                .replace("\r\n", "\n");
            for block in text.split("```json\n").skip(1) {
                let value: Value =
                    serde_json::from_str(block.split("\n```").next().unwrap()).unwrap();
                if let (Some(id), Some(_)) = (
                    value.get("$id").and_then(Value::as_str),
                    value.get("$schema"),
                ) {
                    found.insert(id.to_owned(), value.clone());
                }
            }
        }
        found
    })
}

/// What `doc` breaks of the schema `urn:everygraph:schema:NAME`, where `NAME` is a name,
/// its version and a JSON pointer into it, if any (`plan:1#/$defs/phase`). The other
/// schemas are in the registry for its references.
///
/// # Panics
///
/// If a document's schema block is not JSON, or no schema has that name.
#[must_use]
pub fn errors(name: &str, doc: &Value) -> Vec<String> {
    let id = format!("urn:everygraph:schema:{name}");
    let mut registry = jsonschema::Registry::new();
    for (uri, s) in schemas() {
        registry = registry.add(uri, s.clone()).unwrap();
    }
    let registry = registry.prepare().unwrap();
    let validator = jsonschema::options()
        .with_registry(&registry)
        .build(&serde_json::json!({ "$ref": id }))
        .unwrap();
    validator
        .iter_errors(doc)
        .map(|e| format!("{}: {e}", e.instance_path()))
        .collect()
}
