//! The text-first world view: one served envelope as aligned text.
//!
//! The view renders what the served family answered — the envelope is the
//! truth and the table is its shape. An empty answer is an honest line, never
//! a placeholder; an unreadable answer is named, never invented; truncation
//! is marked with the served flag, never guessed.
// spec: TUIG-RUNTIME-R019

use serde_json::{Map, Value};

/// Render one served envelope as text for the operation surface.
pub fn render(envelope: &Value) -> String {
    let Some(map) = envelope.as_object() else {
        return "The served family answered an unreadable envelope.".to_owned();
    };
    if map.contains_key("layers") {
        return render_census(map);
    }
    if map.contains_key("fixes") {
        return render_track(map);
    }
    if map.contains_key("node") {
        return render_resolve(map);
    }
    if let Some(items) = map.get("items").and_then(Value::as_array) {
        return render_items(map, items);
    }
    "The served family answered an envelope this view does not read.".to_owned()
}

/// The echo key the served envelope carries: bbox, center or window.
fn echo_of(map: &Map<String, Value>) -> String {
    for key in ["bbox", "center", "window"] {
        if let Some(value) = map.get(key) {
            let rendered = serde_json::to_string(value).unwrap_or_default();
            return format!(" ({key} {rendered})");
        }
    }
    String::new()
}

fn render_items(map: &Map<String, Value>, items: &[Value]) -> String {
    let mut lines = vec![format!("Served facts{}:", echo_of(map))];
    if items.is_empty() {
        lines.push("The platform reports no facts for this query.".to_owned());
    }
    for item in items {
        let id = item.get("id").and_then(Value::as_str).unwrap_or("?");
        let class = item.get("class").and_then(Value::as_str).unwrap_or("?");
        let coords = match (
            item.get("geoLatitude").and_then(Value::as_f64),
            item.get("geoLongitude").and_then(Value::as_f64),
        ) {
            (Some(lat), Some(lon)) => format!("{lat:.4},{lon:.4}"),
            _ => "unpositioned".to_owned(),
        };
        let observed = item
            .get("observedAt")
            .and_then(Value::as_str)
            .unwrap_or("untimed");
        let kind = item
            .get("estimateKind")
            .and_then(Value::as_str)
            .unwrap_or("unreported");
        lines.push(format!(
            "  {id:<44} {class:<20} {coords:<24} {observed:<30} {kind}"
        ));
    }
    if map.get("truncated") == Some(&Value::Bool(true)) {
        lines.push("The answer is truncated; narrow the query.".to_owned());
    }
    lines.join("\n")
}

fn render_census(map: &Map<String, Value>) -> String {
    let layers = map
        .get("layers")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    let total = map
        .get("classes_total")
        .and_then(Value::as_u64)
        .unwrap_or(layers.len() as u64);
    let mut lines = vec![format!("Layer census — {total} classes:")];
    if layers.is_empty() {
        lines.push("The census is empty.".to_owned());
    }
    for layer in layers {
        let class = layer.get("class").and_then(Value::as_str).unwrap_or("?");
        let count = layer.get("count").and_then(Value::as_u64).unwrap_or(0);
        let mut kinds = Vec::new();
        if let Some(kinds_map) = layer.get("estimate_kinds").and_then(Value::as_object) {
            for (kind, count) in kinds_map {
                if count.as_u64().unwrap_or(0) > 0 {
                    kinds.push(format!("{kind}: {count}"));
                }
            }
        }
        lines.push(format!("  {class:<22} {count:>6}  {}", kinds.join(", ")));
    }
    lines.join("\n")
}

fn render_track(map: &Map<String, Value>) -> String {
    let asset = map.get("asset").and_then(Value::as_str).unwrap_or("?");
    let count = map.get("count").and_then(Value::as_u64).unwrap_or(0);
    let first = map
        .get("first_seen")
        .and_then(Value::as_str)
        .unwrap_or("never");
    let last = map
        .get("last_seen")
        .and_then(Value::as_str)
        .unwrap_or("never");
    let mut lines = vec![format!(
        "Track {asset} — {count} fixes; first seen {first}; last seen {last}:"
    )];
    let fixes = map
        .get("fixes")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    if fixes.is_empty() {
        lines.push(format!("No fixes served for {asset}."));
    }
    for fix in fixes {
        let id = fix.get("id").and_then(Value::as_str).unwrap_or("?");
        let observed = fix
            .get("observedAt")
            .and_then(Value::as_str)
            .unwrap_or("untimed");
        let kind = fix
            .get("estimateKind")
            .and_then(Value::as_str)
            .unwrap_or("unreported");
        let sequence = fix
            .get("fixSequence")
            .and_then(Value::as_i64)
            .map_or_else(|| "?".to_owned(), |n| n.to_string());
        lines.push(format!(
            "  seq {sequence:>4}  {id:<44} {observed:<30} {kind}"
        ));
    }
    lines.join("\n")
}

fn render_resolve(map: &Map<String, Value>) -> String {
    let entity = map.get("entity").and_then(Value::as_str).unwrap_or("?");
    let mut lines = vec![format!("Entity {entity}:")];
    let Some(node) = map.get("node") else {
        lines.push("The platform does not know this entity.".to_owned());
        return lines.join("\n");
    };
    let id = node.get("id").and_then(Value::as_str).unwrap_or("?");
    let class = node.get("class").and_then(Value::as_str).unwrap_or("?");
    let source = node
        .get("provenance")
        .and_then(|provenance| provenance.get("source"))
        .and_then(Value::as_str)
        .unwrap_or("?");
    lines.push(format!("  node {id} ({class}); provenance {source}"));
    lines.join("\n")
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn items_render_the_served_facts_and_mark_the_gaps() {
        let envelope = json!({
            "version": 1,
            "bbox": { "west": 13, "south": 52, "east": 14, "north": 53 },
            "labels": ["Fix"],
            "items": [
                {
                    "id": "fix:in:1",
                    "class": "Fix",
                    "geoLatitude": 52.52,
                    "geoLongitude": 13.405,
                    "observedAt": "2024-12-06T00:00:00+00:00",
                    "estimateKind": "observed"
                }
            ],
            "total": 1,
            "truncated": true
        });
        let rendered = render(&envelope);
        assert!(rendered.contains("fix:in:1"));
        assert!(rendered.contains("Fix"));
        assert!(rendered.contains("52.5200,13.4050"));
        assert!(rendered.contains("observed"));
        assert!(rendered.contains("truncated"));
        // The empty answer is an honest line, never a placeholder.
        let empty = render(&json!({
            "version": 1,
            "bbox": { "west": 13, "south": 52, "east": 14, "north": 53 },
            "labels": [],
            "items": [],
            "total": 0,
            "truncated": false
        }));
        assert!(empty.contains("no facts"));
        assert!(!empty.contains("truncated"));
    }

    #[test]
    fn the_census_track_and_resolve_render_their_shapes() {
        let census = render(&json!({
            "version": 1,
            "layers": [
                { "class": "Fix", "count": 2, "estimate_kinds": { "observed": 1, "unreported": 1 }, "latest_observed_at": null }
            ],
            "classes_total": 20,
            "generated_at": "2026-12-06T00:00:00+00:00"
        }));
        assert!(census.contains("20 classes"));
        assert!(census.contains("Fix"));
        assert!(census.contains("observed: 1"));

        let track = render(&json!({
            "version": 1,
            "asset": "D-ABCD",
            "fixes": [],
            "count": 0,
            "first_seen": null,
            "last_seen": null
        }));
        assert!(track.contains("No fixes served for D-ABCD."));

        let resolve = render(&json!({
            "version": 1,
            "entity": "fix:one",
            "found": true,
            "node": {
                "id": "fix:one",
                "class": "Fix",
                "properties": {},
                "provenance": { "tenant": "tenant:one", "node": "fix:one", "source": "graph" }
            }
        }));
        assert!(resolve.contains("fix:one"));
        assert!(resolve.contains("graph"));

        // An unreadable answer is named, never invented.
        assert!(render(&json!("nope")).contains("unreadable"));
    }
}
