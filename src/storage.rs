use std::fs;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use crate::model::{AppError, AppResult, BundleItemRef, ClipboardItem, ContextBundle, Detection};

const ITEM_SEPARATOR: &str = "\n---\n";

pub fn ensure_store() -> AppResult<PathBuf> {
    let root = data_root()?;
    fs::create_dir_all(root.join("items"))
        .map_err(|err| AppError::new(format!("failed to create items directory: {err}"), 2))?;
    fs::create_dir_all(root.join("bundles"))
        .map_err(|err| AppError::new(format!("failed to create bundles directory: {err}"), 2))?;
    Ok(root)
}

pub fn save_item(item: &ClipboardItem) -> AppResult<()> {
    let root = ensure_store()?;
    let path = root.join("items").join(format!("{}.txt", item.id));
    fs::write(path, serialize_item(item))
        .map_err(|err| AppError::new(format!("failed to persist item: {err}"), 2))
}

pub fn load_item(id: &str) -> AppResult<ClipboardItem> {
    let root = ensure_store()?;
    let path = root.join("items").join(format!("{}.txt", id));
    let body =
        fs::read_to_string(&path).map_err(|_| AppError::new(format!("item not found: {id}"), 1))?;
    parse_item(&body)
}

pub fn list_items(limit: usize) -> AppResult<Vec<ClipboardItem>> {
    let root = ensure_store()?;
    let mut items = Vec::new();
    let entries = fs::read_dir(root.join("items"))
        .map_err(|err| AppError::new(format!("failed to read items directory: {err}"), 2))?;

    for entry in entries.flatten() {
        let path = entry.path();
        if !path.is_file() {
            continue;
        }
        if let Ok(body) = fs::read_to_string(path) {
            if let Ok(item) = parse_item(&body) {
                items.push(item);
            }
        }
    }

    items.sort_by(|a, b| b.captured_at.cmp(&a.captured_at));
    items.truncate(limit);
    Ok(items)
}

pub fn create_bundle(name: &str, target: &str) -> AppResult<ContextBundle> {
    let bundle = ContextBundle {
        id: next_id("bun"),
        name: name.to_string(),
        target: target.to_string(),
        created_at: now_string(),
        summary: String::new(),
        items: Vec::new(),
    };
    save_bundle(&bundle)?;
    Ok(bundle)
}

pub fn save_bundle(bundle: &ContextBundle) -> AppResult<()> {
    let root = ensure_store()?;
    let path = root.join("bundles").join(format!("{}.txt", bundle.id));
    fs::write(path, serialize_bundle(bundle))
        .map_err(|err| AppError::new(format!("failed to persist bundle: {err}"), 2))
}

pub fn load_bundle(id: &str) -> AppResult<ContextBundle> {
    let root = ensure_store()?;
    let path = root.join("bundles").join(format!("{}.txt", id));
    let body = fs::read_to_string(&path)
        .map_err(|_| AppError::new(format!("bundle not found: {id}"), 1))?;
    parse_bundle(&body)
}

pub fn append_bundle_items(
    bundle_id: &str,
    new_items: &[BundleItemRef],
) -> AppResult<ContextBundle> {
    let mut bundle = load_bundle(bundle_id)?;
    bundle.items.extend_from_slice(new_items);
    bundle.summary = format!(
        "{} item(s) prepared for {}",
        bundle.items.len(),
        bundle.target
    );
    save_bundle(&bundle)?;
    Ok(bundle)
}

pub fn resolve_item_ref(reference: &str) -> AppResult<Vec<ClipboardItem>> {
    if reference == "last" {
        let items = list_items(1)?;
        if items.is_empty() {
            return Err(AppError::new("no clipboard items captured yet", 1));
        }
        return Ok(items);
    }

    if let Some(count) = reference.strip_prefix("last:") {
        let parsed = count
            .parse::<usize>()
            .map_err(|_| AppError::new("invalid last:N item reference", 1))?;
        let items = list_items(parsed)?;
        if items.is_empty() {
            return Err(AppError::new("no clipboard items captured yet", 1));
        }
        return Ok(items);
    }

    Ok(vec![load_item(reference)?])
}

pub fn data_root() -> AppResult<PathBuf> {
    if let Some(override_dir) = std::env::var_os("CLIPCLAW_DATA_DIR") {
        return Ok(PathBuf::from(override_dir));
    }

    let home = std::env::var_os("HOME")
        .or_else(|| std::env::var_os("USERPROFILE"))
        .ok_or_else(|| AppError::new("could not locate home directory", 2))?;
    let home = PathBuf::from(home);

    let path = match std::env::consts::OS {
        "macos" => home
            .join("Library")
            .join("Application Support")
            .join("clipclaw"),
        "windows" => std::env::var_os("APPDATA")
            .map(PathBuf::from)
            .unwrap_or_else(|| home.join("AppData").join("Roaming"))
            .join("ClipClaw"),
        _ => std::env::var_os("XDG_DATA_HOME")
            .map(PathBuf::from)
            .unwrap_or_else(|| home.join(".local").join("share"))
            .join("clipclaw"),
    };

    Ok(path)
}

pub fn next_id(prefix: &str) -> String {
    let millis = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis();
    format!("{prefix}_{millis}")
}

pub fn now_string() -> String {
    let seconds = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs();
    seconds.to_string()
}

pub fn stable_hash(input: &str) -> String {
    let mut hash: u64 = 0xcbf29ce484222325;
    for byte in input.as_bytes() {
        hash ^= *byte as u64;
        hash = hash.wrapping_mul(0x100000001b3);
    }
    format!("fnv64:{hash:016x}")
}

fn serialize_item(item: &ClipboardItem) -> String {
    let tags = item.tags.join(",");
    let detections = item
        .detections
        .iter()
        .map(serialize_detection)
        .collect::<Vec<_>>()
        .join(";");
    let transforms = item.transforms.join(",");
    format!(
        concat!(
            "id={}\n",
            "content_type={}\n",
            "source_app={}\n",
            "source_title={}\n",
            "captured_at={}\n",
            "hash={}\n",
            "language={}\n",
            "sensitivity={}\n",
            "tags={}\n",
            "detections={}\n",
            "transforms={}{}{}"
        ),
        escape(&item.id),
        escape(&item.content_type),
        escape(&item.source_app),
        escape(&item.source_title),
        escape(&item.captured_at),
        escape(&item.hash),
        escape(&item.language),
        escape(&item.sensitivity),
        escape(&tags),
        escape(&detections),
        escape(&transforms),
        ITEM_SEPARATOR,
        item.content,
    )
}

fn parse_item(body: &str) -> AppResult<ClipboardItem> {
    let (header, content) = split_body(body)?;
    let mut id = String::new();
    let mut content_type = String::new();
    let mut source_app = String::new();
    let mut source_title = String::new();
    let mut captured_at = String::new();
    let mut hash = String::new();
    let mut language = String::new();
    let mut sensitivity = String::new();
    let mut tags = Vec::new();
    let mut detections = Vec::new();
    let mut transforms = Vec::new();

    for line in header.lines() {
        if let Some((key, value)) = line.split_once('=') {
            let value = unescape(value);
            match key {
                "id" => id = value,
                "content_type" => content_type = value,
                "source_app" => source_app = value,
                "source_title" => source_title = value,
                "captured_at" => captured_at = value,
                "hash" => hash = value,
                "language" => language = value,
                "sensitivity" => sensitivity = value,
                "tags" => {
                    tags = split_csv(&value);
                }
                "detections" => {
                    detections = value
                        .split(';')
                        .filter(|part| !part.is_empty())
                        .map(parse_detection)
                        .collect::<AppResult<Vec<_>>>()?;
                }
                "transforms" => {
                    transforms = split_csv(&value);
                }
                _ => {}
            }
        }
    }

    Ok(ClipboardItem {
        id,
        content: content.to_string(),
        content_type,
        source_app,
        source_title,
        captured_at,
        hash,
        language,
        sensitivity,
        tags,
        detections,
        transforms,
    })
}

fn serialize_bundle(bundle: &ContextBundle) -> String {
    let item_lines = bundle
        .items
        .iter()
        .map(|item| {
            format!(
                "{}|{}|{}",
                escape(&item.item_id),
                escape(&item.role),
                escape(&item.note)
            )
        })
        .collect::<Vec<_>>()
        .join("\n");

    format!(
        "id={}\nname={}\ntarget={}\ncreated_at={}\nsummary={}{}{}",
        escape(&bundle.id),
        escape(&bundle.name),
        escape(&bundle.target),
        escape(&bundle.created_at),
        escape(&bundle.summary),
        ITEM_SEPARATOR,
        item_lines,
    )
}

fn parse_bundle(body: &str) -> AppResult<ContextBundle> {
    let (header, items_body) = split_body(body)?;
    let mut id = String::new();
    let mut name = String::new();
    let mut target = String::new();
    let mut created_at = String::new();
    let mut summary = String::new();

    for line in header.lines() {
        if let Some((key, value)) = line.split_once('=') {
            let value = unescape(value);
            match key {
                "id" => id = value,
                "name" => name = value,
                "target" => target = value,
                "created_at" => created_at = value,
                "summary" => summary = value,
                _ => {}
            }
        }
    }

    let mut items = Vec::new();
    for line in items_body.lines() {
        if line.trim().is_empty() {
            continue;
        }
        let mut parts = line.splitn(3, '|');
        let item_id = unescape(parts.next().unwrap_or_default());
        let role = unescape(parts.next().unwrap_or_default());
        let note = unescape(parts.next().unwrap_or_default());
        items.push(BundleItemRef {
            item_id,
            role,
            note,
        });
    }

    Ok(ContextBundle {
        id,
        name,
        target,
        created_at,
        summary,
        items,
    })
}

fn serialize_detection(detection: &Detection) -> String {
    format!(
        "{}|{}|{}|{}",
        escape(&detection.kind),
        escape(&detection.severity),
        escape(&detection.action),
        detection.count,
    )
}

fn parse_detection(value: &str) -> AppResult<Detection> {
    let mut parts = value.splitn(4, '|');
    let kind = unescape(parts.next().unwrap_or_default());
    let severity = unescape(parts.next().unwrap_or_default());
    let action = unescape(parts.next().unwrap_or_default());
    let count = parts
        .next()
        .unwrap_or("0")
        .parse::<usize>()
        .map_err(|_| AppError::new("invalid detection count", 2))?;

    Ok(Detection {
        kind,
        severity,
        action,
        count,
    })
}

fn split_body(body: &str) -> AppResult<(&str, &str)> {
    body.split_once(ITEM_SEPARATOR)
        .ok_or_else(|| AppError::new("invalid storage format", 2))
}

fn split_csv(value: &str) -> Vec<String> {
    value
        .split(',')
        .filter(|part| !part.is_empty())
        .map(ToOwned::to_owned)
        .collect()
}

fn escape(value: &str) -> String {
    value
        .replace('%', "%25")
        .replace('|', "%7C")
        .replace(';', "%3B")
        .replace(',', "%2C")
        .replace('\n', "%0A")
        .replace('\r', "%0D")
        .replace('=', "%3D")
}

fn unescape(value: &str) -> String {
    let bytes = value.as_bytes();
    let mut index = 0;
    let mut out = String::new();
    while index < bytes.len() {
        if bytes[index] == b'%' && index + 2 < bytes.len() {
            let code = &value[index + 1..index + 3];
            match code {
                "25" => out.push('%'),
                "7C" => out.push('|'),
                "3B" => out.push(';'),
                "2C" => out.push(','),
                "0A" => out.push('\n'),
                "0D" => out.push('\r'),
                "3D" => out.push('='),
                _ => {
                    out.push('%');
                    out.push_str(code);
                }
            }
            index += 3;
        } else {
            out.push(bytes[index] as char);
            index += 1;
        }
    }
    out
}

pub fn item_exists(id: &str) -> bool {
    data_root()
        .ok()
        .map(|root| root.join("items").join(format!("{}.txt", id)).exists())
        .unwrap_or(false)
}

pub fn bundle_exists(id: &str) -> bool {
    data_root()
        .ok()
        .map(|root| root.join("bundles").join(format!("{}.txt", id)).exists())
        .unwrap_or(false)
}

pub fn write_output(path: &Path, body: &str) -> AppResult<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|err| {
            AppError::new(format!("failed to prepare output directory: {err}"), 2)
        })?;
    }
    fs::write(path, body)
        .map_err(|err| AppError::new(format!("failed to write output file: {err}"), 2))
}
