use crate::model::{BundleItemRef, ClipboardItem, ContextBundle, Detection};

pub fn item_to_json(item: &ClipboardItem) -> String {
    let tags = item
        .tags
        .iter()
        .map(|tag| format!("\"{}\"", json(tag)))
        .collect::<Vec<_>>()
        .join(",");
    let detections = item
        .detections
        .iter()
        .map(detection_to_json)
        .collect::<Vec<_>>()
        .join(",");
    let transforms = item
        .transforms
        .iter()
        .map(|value| format!("\"{}\"", json(value)))
        .collect::<Vec<_>>()
        .join(",");

    format!(
        concat!(
            "{{",
            "\"id\":\"{}\",",
            "\"content\":\"{}\",",
            "\"content_type\":\"{}\",",
            "\"source_app\":\"{}\",",
            "\"source_title\":\"{}\",",
            "\"captured_at\":\"{}\",",
            "\"hash\":\"{}\",",
            "\"language\":\"{}\",",
            "\"sensitivity\":\"{}\",",
            "\"tags\":[{}],",
            "\"detections\":[{}],",
            "\"transforms\":[{}]",
            "}}"
        ),
        json(&item.id),
        json(&item.content),
        json(&item.content_type),
        json(&item.source_app),
        json(&item.source_title),
        json(&item.captured_at),
        json(&item.hash),
        json(&item.language),
        json(&item.sensitivity),
        tags,
        detections,
        transforms,
    )
}

pub fn items_to_json(items: &[ClipboardItem]) -> String {
    let body = items.iter().map(item_to_json).collect::<Vec<_>>().join(",");
    format!("[{}]", body)
}

pub fn bundle_to_json(bundle: &ContextBundle, items: &[ClipboardItem]) -> String {
    let refs = bundle
        .items
        .iter()
        .map(bundle_ref_to_json)
        .collect::<Vec<_>>()
        .join(",");
    let items_body = items.iter().map(item_to_json).collect::<Vec<_>>().join(",");

    format!(
        "{{\"version\":\"1.0\",\"bundle\":{{\"id\":\"{}\",\"name\":\"{}\",\"target\":\"{}\",\"created_at\":\"{}\",\"summary\":\"{}\",\"items\":[{}]}},\"resolved_items\":[{}]}}",
        json(&bundle.id),
        json(&bundle.name),
        json(&bundle.target),
        json(&bundle.created_at),
        json(&bundle.summary),
        refs,
        items_body,
    )
}

pub fn bundle_to_markdown(bundle: &ContextBundle, items: &[ClipboardItem]) -> String {
    let mut output = String::new();
    output.push_str(&format!("# Context Bundle: {}\n\n", bundle.name));
    output.push_str(&format!("Target: {}\n", bundle.target));
    output.push_str(&format!("Created At: {}\n", bundle.created_at));
    if !bundle.summary.is_empty() {
        output.push_str(&format!("Summary: {}\n", bundle.summary));
    }
    output.push('\n');

    for (index, item) in items.iter().enumerate() {
        let role = bundle
            .items
            .iter()
            .find(|member| member.item_id == item.id)
            .map(|member| member.role.clone())
            .unwrap_or_else(|| "context".to_string());

        output.push_str(&format!("## Item {}\n", index + 1));
        output.push_str(&format!("Role: {}\n", role));
        output.push_str(&format!("Source App: {}\n", item.source_app));
        output.push_str(&format!("Type: {}\n", item.content_type));
        output.push_str(&format!("Sensitivity: {}\n", item.sensitivity));
        if !item.detections.is_empty() {
            let detection_line = item
                .detections
                .iter()
                .map(|d| format!("{}:{}", d.kind, d.action))
                .collect::<Vec<_>>()
                .join(", ");
            output.push_str(&format!("Detections: {}\n", detection_line));
        }
        output.push('\n');
        output.push_str("```text\n");
        output.push_str(&item.content);
        if !item.content.ends_with('\n') {
            output.push('\n');
        }
        output.push_str("```\n\n");
    }

    output
}

fn bundle_ref_to_json(item: &BundleItemRef) -> String {
    format!(
        "{{\"item_id\":\"{}\",\"role\":\"{}\",\"note\":\"{}\"}}",
        json(&item.item_id),
        json(&item.role),
        json(&item.note),
    )
}

fn detection_to_json(detection: &Detection) -> String {
    format!(
        "{{\"kind\":\"{}\",\"severity\":\"{}\",\"action\":\"{}\",\"count\":{}}}",
        json(&detection.kind),
        json(&detection.severity),
        json(&detection.action),
        detection.count,
    )
}

fn json(value: &str) -> String {
    value
        .replace('\\', "\\\\")
        .replace('"', "\\\"")
        .replace('\n', "\\n")
        .replace('\r', "\\r")
        .replace('\t', "\\t")
}
