// SPDX-License-Identifier: Apache-2.0 OR MIT

//! The documents of the command checked against the schemas of the docs
//! (`everygraph_fixtures::schema`).

use serde_json::Value;

/// Checks `doc` against the schema `urn:everygraph:schema:NAME:1`.
pub fn check(name: &str, doc: &Value) -> Result<(), String> {
    let errors = everygraph_fixtures::schema::errors(&format!("{name}:1"), doc);
    if errors.is_empty() {
        Ok(())
    } else {
        Err(format!("{name}:1: {}", errors.join("; ")))
    }
}
