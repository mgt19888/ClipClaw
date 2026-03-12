use std::path::PathBuf;

use crate::export::{bundle_to_json, bundle_to_markdown, item_to_json, items_to_json};
use crate::model::{AppError, AppResult, BundleItemRef, ClipboardItem};
use crate::platform::{read_clipboard, read_stdin};
use crate::policy::{analyze_content, redact_content};
use crate::storage::{
    append_bundle_items, bundle_exists, create_bundle, ensure_store, item_exists, list_items,
    load_bundle, load_item, next_id, now_string, resolve_item_ref, save_item, stable_hash,
    write_output,
};

pub fn run(args: Vec<String>) -> AppResult<()> {
    ensure_store()?;

    if args.is_empty() {
        print_help();
        return Ok(());
    }

    match args[0].as_str() {
        "grab" => handle_grab(&args[1..]),
        "list" => handle_list(&args[1..]),
        "show" => handle_show(&args[1..]),
        "export" => handle_export(&args[1..]),
        "redact" => handle_redact(&args[1..]),
        "bundle" => handle_bundle(&args[1..]),
        "doctor" => handle_doctor(),
        "version" | "--version" | "-V" => {
            println!("clipclaw {}", env!("CARGO_PKG_VERSION"));
            Ok(())
        }
        "help" | "--help" | "-h" => {
            print_help();
            Ok(())
        }
        other => Err(AppError::new(format!("unknown command: {other}"), 1)),
    }
}

fn handle_grab(args: &[String]) -> AppResult<()> {
    let mut use_stdin = false;
    let mut json = false;
    let mut tag: Option<String> = None;
    let mut index = 0;

    while index < args.len() {
        match args[index].as_str() {
            "--stdin" => use_stdin = true,
            "--json" => json = true,
            "--tag" => {
                index += 1;
                let value = args
                    .get(index)
                    .ok_or_else(|| AppError::new("missing value for --tag", 1))?;
                tag = Some(value.clone());
            }
            other => return Err(AppError::new(format!("unknown flag for grab: {other}"), 1)),
        }
        index += 1;
    }

    let content = if use_stdin {
        read_stdin()?
    } else {
        read_clipboard()?
    };
    let content = content.trim_end_matches('\0').to_string();
    if content.trim().is_empty() {
        return Err(AppError::new("clipboard is empty", 1));
    }

    let (sensitivity, detections) = analyze_content(&content);
    let mut transforms = vec!["captured".to_string()];
    if content != content.trim_end() {
        transforms.push("trimmed-trailing".to_string());
    }

    let item = ClipboardItem {
        id: next_id("cli"),
        content_type: detect_content_type(&content),
        source_app: if use_stdin {
            "stdin".to_string()
        } else {
            "SystemClipboard".to_string()
        },
        source_title: String::new(),
        captured_at: now_string(),
        hash: stable_hash(&content),
        language: detect_language(&content),
        sensitivity,
        tags: tag.into_iter().collect(),
        detections,
        transforms,
        content,
    };

    save_item(&item)?;

    if json {
        println!("{}", item_to_json(&item));
    } else {
        println!("Captured item {}", item.id);
        println!("Type: {}", item.content_type);
        println!("Source: {}", item.source_app);
        println!("Sensitivity: {}", item.sensitivity);
        if !item.detections.is_empty() {
            println!("Detections: {}", summarize_detections(&item));
        }
    }

    Ok(())
}

fn handle_list(args: &[String]) -> AppResult<()> {
    let mut limit: usize = 20;
    let mut json = false;
    let mut index = 0;

    while index < args.len() {
        match args[index].as_str() {
            "--limit" => {
                index += 1;
                let value = args
                    .get(index)
                    .ok_or_else(|| AppError::new("missing value for --limit", 1))?;
                limit = value
                    .parse::<usize>()
                    .map_err(|_| AppError::new("invalid limit", 1))?;
            }
            "--json" => json = true,
            other => return Err(AppError::new(format!("unknown flag for list: {other}"), 1)),
        }
        index += 1;
    }

    let items = list_items(limit)?;
    if json {
        println!("{}", items_to_json(&items));
    } else {
        for item in items {
            println!(
                "{}  [{}]  ({})  {}",
                item.id,
                item.content_type,
                item.sensitivity,
                preview(&item.content, 72)
            );
        }
    }

    Ok(())
}

fn handle_show(args: &[String]) -> AppResult<()> {
    if args.is_empty() {
        return Err(AppError::new("usage: clipclaw show <item-id> [--json]", 1));
    }

    let id = args[0].clone();
    let json = args.iter().any(|arg| arg == "--json");
    let item = load_item(&id)?;

    if json {
        println!("{}", item_to_json(&item));
    } else {
        println!("Id: {}", item.id);
        println!("Type: {}", item.content_type);
        println!("Source: {}", item.source_app);
        println!("Captured At: {}", item.captured_at);
        println!("Hash: {}", item.hash);
        println!("Sensitivity: {}", item.sensitivity);
        if !item.tags.is_empty() {
            println!("Tags: {}", item.tags.join(", "));
        }
        if !item.transforms.is_empty() {
            println!("Transforms: {}", item.transforms.join(", "));
        }
        if !item.detections.is_empty() {
            println!("Detections: {}", summarize_detections(&item));
        }
        println!();
        println!("{}", item.content);
    }

    Ok(())
}

fn handle_export(args: &[String]) -> AppResult<()> {
    if args.is_empty() {
        return Err(AppError::new(
            "usage: clipclaw export <item-id> [--format json|text|markdown] [--output path] [--stdout]",
            1,
        ));
    }

    let id = &args[0];
    let mut format = "text".to_string();
    let mut output_path: Option<PathBuf> = None;
    let mut force_stdout = false;
    let mut index = 1;

    while index < args.len() {
        match args[index].as_str() {
            "--format" => {
                index += 1;
                format = args
                    .get(index)
                    .ok_or_else(|| AppError::new("missing value for --format", 1))?
                    .clone();
            }
            "--output" => {
                index += 1;
                output_path =
                    Some(PathBuf::from(args.get(index).ok_or_else(|| {
                        AppError::new("missing value for --output", 1)
                    })?));
            }
            "--stdout" => force_stdout = true,
            other => {
                return Err(AppError::new(
                    format!("unknown flag for export: {other}"),
                    1,
                ))
            }
        }
        index += 1;
    }

    let item = load_item(id)?;
    let body = match format.as_str() {
        "json" => item_to_json(&item),
        "markdown" => item_to_markdown(&item),
        "text" => item.content.clone(),
        other => {
            return Err(AppError::new(
                format!("unsupported export format: {other}"),
                1,
            ))
        }
    };

    if force_stdout || output_path.is_none() {
        println!("{}", body);
    }
    if let Some(path) = output_path {
        write_output(&path, &body)?;
        eprintln!("Wrote export to {}", path.display());
    }

    Ok(())
}

fn handle_redact(args: &[String]) -> AppResult<()> {
    if args.is_empty() {
        return Err(AppError::new(
            "usage: clipclaw redact <item-id> [--policy warn|mask|block] [--apply] [--json]",
            1,
        ));
    }

    let id = &args[0];
    let mut policy = "warn".to_string();
    let mut apply = false;
    let mut json = false;
    let mut index = 1;

    while index < args.len() {
        match args[index].as_str() {
            "--policy" => {
                index += 1;
                policy = args
                    .get(index)
                    .ok_or_else(|| AppError::new("missing value for --policy", 1))?
                    .clone();
            }
            "--apply" => apply = true,
            "--json" => json = true,
            other => {
                return Err(AppError::new(
                    format!("unknown flag for redact: {other}"),
                    1,
                ))
            }
        }
        index += 1;
    }

    let mut item = load_item(id)?;
    let (redacted_content, mut transforms) = redact_content(&item.content, &policy)?;
    let (sensitivity, detections) = analyze_content(&item.content);
    item.sensitivity = sensitivity;
    item.detections = detections;

    if apply {
        item.content = redacted_content.clone();
        item.transforms.append(&mut transforms);
        item.hash = stable_hash(&item.content);
        save_item(&item)?;
    }

    if json {
        if apply {
            println!("{}", item_to_json(&item));
        } else {
            let preview = ClipboardItem {
                id: item.id.clone(),
                content: redacted_content,
                content_type: item.content_type.clone(),
                source_app: item.source_app.clone(),
                source_title: item.source_title.clone(),
                captured_at: item.captured_at.clone(),
                hash: stable_hash(&item.content),
                language: item.language.clone(),
                sensitivity: item.sensitivity.clone(),
                tags: item.tags.clone(),
                detections: item.detections.clone(),
                transforms,
            };
            println!("{}", item_to_json(&preview));
        }
    } else {
        println!("Item: {}", item.id);
        println!("Policy: {}", policy);
        println!("Sensitivity: {}", item.sensitivity);
        if !item.detections.is_empty() {
            println!("Detections: {}", summarize_detections(&item));
        }
        if apply {
            println!("Applied redaction and saved item.");
        } else {
            println!("Preview:");
            println!("{}", redacted_content);
        }
    }

    Ok(())
}

fn handle_bundle(args: &[String]) -> AppResult<()> {
    if args.is_empty() {
        return Err(AppError::new(
            "usage: clipclaw bundle <create|add|show|export> ...",
            1,
        ));
    }

    match args[0].as_str() {
        "create" => handle_bundle_create(&args[1..]),
        "add" => handle_bundle_add(&args[1..]),
        "show" => handle_bundle_show(&args[1..]),
        "export" => handle_bundle_export(&args[1..]),
        other => Err(AppError::new(format!("unknown bundle command: {other}"), 1)),
    }
}

fn handle_bundle_create(args: &[String]) -> AppResult<()> {
    if args.is_empty() {
        return Err(AppError::new(
            "usage: clipclaw bundle create <name> [--target target] [--json]",
            1,
        ));
    }

    let name = args[0].clone();
    let mut target = "generic".to_string();
    let mut json = false;
    let mut index = 1;

    while index < args.len() {
        match args[index].as_str() {
            "--target" => {
                index += 1;
                target = args
                    .get(index)
                    .ok_or_else(|| AppError::new("missing value for --target", 1))?
                    .clone();
            }
            "--json" => json = true,
            other => {
                return Err(AppError::new(
                    format!("unknown flag for bundle create: {other}"),
                    1,
                ))
            }
        }
        index += 1;
    }

    let bundle = create_bundle(&name, &target)?;
    if json {
        println!("{}", bundle_to_json(&bundle, &[]));
    } else {
        println!("Created bundle {}", bundle.id);
        println!("Name: {}", bundle.name);
        println!("Target: {}", bundle.target);
    }
    Ok(())
}

fn handle_bundle_add(args: &[String]) -> AppResult<()> {
    if args.len() < 2 {
        return Err(AppError::new(
            "usage: clipclaw bundle add <bundle-id> <item-ref> [--role role] [--note text] [--json]",
            1,
        ));
    }

    let bundle_id = &args[0];
    if !bundle_exists(bundle_id) {
        return Err(AppError::new(format!("bundle not found: {bundle_id}"), 1));
    }

    let item_ref = &args[1];
    let mut role = "context".to_string();
    let mut note = String::new();
    let mut json = false;
    let mut index = 2;

    while index < args.len() {
        match args[index].as_str() {
            "--role" => {
                index += 1;
                role = args
                    .get(index)
                    .ok_or_else(|| AppError::new("missing value for --role", 1))?
                    .clone();
            }
            "--note" => {
                index += 1;
                note = args
                    .get(index)
                    .ok_or_else(|| AppError::new("missing value for --note", 1))?
                    .clone();
            }
            "--json" => json = true,
            other => {
                return Err(AppError::new(
                    format!("unknown flag for bundle add: {other}"),
                    1,
                ))
            }
        }
        index += 1;
    }

    let items = resolve_item_ref(item_ref)?;
    let members = items
        .iter()
        .map(|item| BundleItemRef {
            item_id: item.id.clone(),
            role: role.clone(),
            note: note.clone(),
        })
        .collect::<Vec<_>>();

    let bundle = append_bundle_items(bundle_id, &members)?;
    if json {
        let resolved = resolve_bundle_items(&bundle.items)?;
        println!("{}", bundle_to_json(&bundle, &resolved));
    } else {
        println!("Added {} item(s) to {}", members.len(), bundle.id);
    }
    Ok(())
}

fn handle_bundle_show(args: &[String]) -> AppResult<()> {
    if args.is_empty() {
        return Err(AppError::new(
            "usage: clipclaw bundle show <bundle-id> [--json]",
            1,
        ));
    }
    let bundle = load_bundle(&args[0])?;
    let json = args.iter().any(|arg| arg == "--json");
    let items = resolve_bundle_items(&bundle.items)?;

    if json {
        println!("{}", bundle_to_json(&bundle, &items));
    } else {
        println!("Bundle: {}", bundle.id);
        println!("Name: {}", bundle.name);
        println!("Target: {}", bundle.target);
        println!("Items: {}", bundle.items.len());
        for item in items {
            println!(
                "- {} [{}] ({}) {}",
                item.id,
                item.content_type,
                item.sensitivity,
                preview(&item.content, 72)
            );
        }
    }

    Ok(())
}

fn handle_bundle_export(args: &[String]) -> AppResult<()> {
    if args.is_empty() {
        return Err(AppError::new(
            "usage: clipclaw bundle export <bundle-id> [--format json|markdown] [--target target] [--output path] [--stdout]",
            1,
        ));
    }

    let bundle_id = &args[0];
    let mut format = "markdown".to_string();
    let mut output_path: Option<PathBuf> = None;
    let mut force_stdout = false;
    let mut target_override: Option<String> = None;
    let mut index = 1;

    while index < args.len() {
        match args[index].as_str() {
            "--format" => {
                index += 1;
                format = args
                    .get(index)
                    .ok_or_else(|| AppError::new("missing value for --format", 1))?
                    .clone();
            }
            "--target" => {
                index += 1;
                target_override = Some(
                    args.get(index)
                        .ok_or_else(|| AppError::new("missing value for --target", 1))?
                        .clone(),
                );
            }
            "--output" => {
                index += 1;
                output_path =
                    Some(PathBuf::from(args.get(index).ok_or_else(|| {
                        AppError::new("missing value for --output", 1)
                    })?));
            }
            "--stdout" => force_stdout = true,
            other => {
                return Err(AppError::new(
                    format!("unknown flag for bundle export: {other}"),
                    1,
                ))
            }
        }
        index += 1;
    }

    let mut bundle = load_bundle(bundle_id)?;
    if let Some(target) = target_override {
        bundle.target = target;
    }
    let items = resolve_bundle_items(&bundle.items)?;

    let body = match format.as_str() {
        "json" => bundle_to_json(&bundle, &items),
        "markdown" => bundle_to_markdown(&bundle, &items),
        other => {
            return Err(AppError::new(
                format!("unsupported export format: {other}"),
                1,
            ))
        }
    };

    if force_stdout || output_path.is_none() {
        println!("{}", body);
    }
    if let Some(path) = output_path {
        write_output(&path, &body)?;
        eprintln!("Wrote export to {}", path.display());
    }

    Ok(())
}

fn handle_doctor() -> AppResult<()> {
    let root = ensure_store()?;
    println!("ClipClaw doctor");
    println!("Version: {}", env!("CARGO_PKG_VERSION"));
    println!("Data root: {}", root.display());
    println!("Items directory: ok");
    println!("Bundles directory: ok");
    println!("Agent output: stdout/json ready");
    match read_clipboard() {
        Ok(_) => println!("Clipboard access: ok"),
        Err(err) => println!("Clipboard access: warning ({})", err),
    }
    Ok(())
}

fn resolve_bundle_items(members: &[BundleItemRef]) -> AppResult<Vec<ClipboardItem>> {
    let mut items = Vec::new();
    for member in members {
        if item_exists(&member.item_id) {
            items.push(load_item(&member.item_id)?);
        }
    }
    Ok(items)
}

fn detect_content_type(content: &str) -> String {
    let trimmed = content.trim();
    if trimmed.starts_with("http://") || trimmed.starts_with("https://") {
        return "url".to_string();
    }
    if (trimmed.starts_with('{') && trimmed.ends_with('}'))
        || (trimmed.starts_with('[') && trimmed.ends_with(']'))
    {
        return "json".to_string();
    }
    if trimmed.contains("\t") || trimmed.lines().take(3).all(|line| line.contains('|')) {
        return "table".to_string();
    }
    if trimmed.starts_with("# ") || trimmed.contains("```") {
        return "markdown".to_string();
    }
    if trimmed.contains("fn ")
        || trimmed.contains("const ")
        || trimmed.contains("let ")
        || trimmed.contains("class ")
        || trimmed.contains("function ")
        || trimmed.contains("=>")
        || trimmed.contains(';')
    {
        return "code".to_string();
    }
    "text".to_string()
}

fn detect_language(content: &str) -> String {
    if content.is_ascii() {
        "en".to_string()
    } else {
        "unknown".to_string()
    }
}

fn summarize_detections(item: &ClipboardItem) -> String {
    item.detections
        .iter()
        .map(|d| format!("{}:{}:{}", d.kind, d.severity, d.action))
        .collect::<Vec<_>>()
        .join(", ")
}

fn item_to_markdown(item: &ClipboardItem) -> String {
    let mut output = String::new();
    output.push_str(&format!("# Clipboard Item: {}\n\n", item.id));
    output.push_str(&format!("Type: {}\n", item.content_type));
    output.push_str(&format!("Source App: {}\n", item.source_app));
    output.push_str(&format!("Captured At: {}\n", item.captured_at));
    output.push_str(&format!("Sensitivity: {}\n", item.sensitivity));
    if !item.detections.is_empty() {
        output.push_str(&format!("Detections: {}\n", summarize_detections(item)));
    }
    output.push_str("\n```text\n");
    output.push_str(&item.content);
    if !item.content.ends_with('\n') {
        output.push('\n');
    }
    output.push_str("```\n");
    output
}

fn preview(content: &str, max: usize) -> String {
    let one_line = content.replace('\n', " ");
    let shortened = one_line.trim();
    if shortened.chars().count() <= max {
        shortened.to_string()
    } else {
        let mut output = shortened
            .chars()
            .take(max.saturating_sub(1))
            .collect::<String>();
        output.push('…');
        output
    }
}

fn print_help() {
    println!(
        "ClipClaw\n\nCommands:\n  clipclaw grab [--stdin] [--tag TAG] [--json]\n  clipclaw list [--limit N] [--json]\n  clipclaw show <item-id> [--json]\n  clipclaw export <item-id> [--format json|text|markdown] [--output PATH] [--stdout]\n  clipclaw redact <item-id> [--policy warn|mask|block] [--apply] [--json]\n  clipclaw bundle create <name> [--target TARGET] [--json]\n  clipclaw bundle add <bundle-id> <item-ref> [--role ROLE] [--note TEXT] [--json]\n  clipclaw bundle show <bundle-id> [--json]\n  clipclaw bundle export <bundle-id> [--format json|markdown] [--target TARGET] [--output PATH] [--stdout]\n  clipclaw doctor\n"
    );
}
