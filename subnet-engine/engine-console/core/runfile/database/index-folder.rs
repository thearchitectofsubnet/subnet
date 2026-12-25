use std::collections::{BTreeMap, HashMap, HashSet};
use std::fs;
use std::path::{Path, PathBuf};

use crate::database_file_format::save;
use crate::database_index_blocks::index_blocks;
use crate::database_index_files::index_file;
use crate::database_index_layouts::index_layouts;
use crate::database_index_links::{broken_links, index_links};
use crate::database_index_marks::index_marks;
use crate::database_index_names::{duplicate_names, index_duplicates, index_names};
use crate::database_index_references::index_references;
use crate::database_index_tags::index_tags;
use crate::database_index_todos::index_todos;
use crate::database_index_tracks::{index_progress, index_tracks};
use crate::database_store::Store;

fn skipped_folder(name: &str) -> bool {
    name == "target" || name == "compiled" || name == ".runfile" || name == ".git"
}

fn collect_run_files(folder: &Path, out: &mut Vec<PathBuf>) -> Result<(), String> {
    let entries = fs::read_dir(folder)
        .map_err(|e| format!("cannot read folder {}: {}", folder.display(), e))?;
    let mut paths: Vec<PathBuf> = entries.filter_map(|e| e.ok()).map(|e| e.path()).collect();
    paths.sort();
    for path in paths {
        let name = match path.file_name() {
            Some(n) => n.to_string_lossy().to_string(),
            None => String::new(),
        };
        if path.is_dir() {
            if !skipped_folder(&name) {
                collect_run_files(&path, out)?;
            }
        } else if name.ends_with(".run") {
            out.push(path);
        }
    }
    Ok(())
}

fn source_name(root: &Path, path: &Path) -> String {
    let relative = path.strip_prefix(root).unwrap_or(path);
    let parts: Vec<String> = relative
        .components()
        .map(|c| c.as_os_str().to_string_lossy().to_string())
        .collect();
    parts.join("/")
}

pub fn index_one(root: &Path, path: &Path, store: &mut Store) -> Result<(), String> {
    let name = path
        .file_name()
        .map(|n| n.to_string_lossy().to_string())
        .unwrap_or_default();
    if !name.ends_with(".run") {
        return Ok(());
    }
    let source = source_name(root, path);
    let text =
        fs::read_to_string(path).map_err(|e| format!("cannot read {}: {}", path.display(), e))?;
    index_file(store, &source, &text)?;
    index_blocks(store, &source, &text)?;
    index_tags(store, &source, &text)?;
    index_todos(store, &source, &text)?;
    index_links(store, &source, &text)?;
    index_layouts(store, &source, &text)?;
    index_marks(store, &source, &text)?;
    index_tracks(store, &source, &text)?;
    index_references(store, &source, &text)?;
    index_names(store, &source, &text)?;
    index_duplicates(store)?;
    let database = root.join(".runfile").join("index.db");
    save(store, &database).map_err(|e| format!("cannot save {}: {}", database.display(), e))
}

/// Every folder under root that holds a .run file but no README.run, the
/// introduction that controls it. The root itself is ".".
pub fn folders_without_introduction(root: &Path) -> Vec<String> {
    fn walk(dir: &Path, root: &Path, out: &mut Vec<String>) {
        let mut has_run = false;
        let mut has_intro = false;
        let mut children: Vec<PathBuf> = Vec::new();
        if let Ok(entries) = fs::read_dir(dir) {
            for entry in entries.filter_map(|e| e.ok()) {
                let path = entry.path();
                let name = path
                    .file_name()
                    .map(|n| n.to_string_lossy().to_string())
                    .unwrap_or_default();
                if path.is_dir() {
                    if !skipped_folder(&name) {
                        children.push(path);
                    }
                } else if name == "README.run" {
                    has_intro = true;
                } else if name.ends_with(".run") {
                    has_run = true;
                }
            }
        }
        if has_run && !has_intro {
            let name = source_name(root, dir);
            out.push(if name.is_empty() {
                String::from(".")
            } else {
                name
            });
        }
        for child in children {
            walk(&child, root, out);
        }
    }
    let mut out: Vec<String> = Vec::new();
    walk(root, root, &mut out);
    out.sort();
    out
}

fn valid_place(value: &str) -> bool {
    let mut parts = value.split_whitespace();
    let Some(x) = parts.next().and_then(|v| v.parse::<f64>().ok()) else {
        return false;
    };
    let Some(y) = parts.next().and_then(|v| v.parse::<f64>().ok()) else {
        return false;
    };
    x.is_finite() && y.is_finite() && parts.next().is_none()
}

fn layout_violations(root: &Path, files: &[PathBuf], store: &Store) -> Vec<String> {
    let sources: Vec<String> = files.iter().map(|path| source_name(root, path)).collect();
    let mut basename_counts = HashMap::new();
    for source in &sources {
        if let Some(name) = source.rsplit('/').next() {
            *basename_counts.entry(name.to_string()).or_insert(0usize) += 1;
        }
    }
    let mut folders: BTreeMap<PathBuf, Vec<usize>> = BTreeMap::new();
    for (index, path) in files.iter().enumerate() {
        if let Some(parent) = path.parent() {
            folders.entry(parent.to_path_buf()).or_default().push(index);
        }
    }

    let layout_items = store.of_kind("layout-item");
    let mut problems = Vec::new();
    for (folder, page_indexes) in folders {
        let readme_path = folder.join("README.run");
        if !readme_path.is_file() {
            continue;
        }
        let readme_source = source_name(root, &readme_path);
        let items: Vec<_> = layout_items
            .iter()
            .copied()
            .filter(|item| item.source == readme_source)
            .collect();
        if store
            .get("file", &readme_source)
            .and_then(|file| file.field("errors"))
            .unwrap_or("0")
            != "0"
        {
            problems.push(format!("{} has parse errors", readme_source));
            continue;
        }
        let layouts: HashSet<String> = items
            .iter()
            .filter(|item| item.field("what") == Some("layout"))
            .filter_map(|item| item.field("layout"))
            .map(str::to_string)
            .filter(|name| !name.is_empty())
            .collect();
        if layouts.is_empty() {
            problems.push(format!("{} has no named layout block", readme_source));
        }

        for index in page_indexes {
            let source = &sources[index];
            let Some(file) = store.get("file", source) else {
                problems.push(format!("{} could not be indexed", source));
                continue;
            };
            if file.field("title").unwrap_or("").trim().is_empty() {
                problems.push(format!("{} has no title for its map card", source));
            }
            let basename = source.rsplit('/').next().unwrap_or(source);
            let card = items.iter().find(|item| {
                if item.field("what") != Some("card")
                    || !layouts.contains(item.field("layout").unwrap_or(""))
                    || !valid_place(item.field("place").unwrap_or(""))
                {
                    return false;
                }
                let target = item.field("target").unwrap_or("");
                target == source
                    || (target == basename && basename_counts.get(basename).copied() == Some(1))
            });
            let Some(card) = card else {
                problems.push(format!(
                    "{} has no placed card in {}",
                    source, readme_source
                ));
                continue;
            };
            if card.field("caption").unwrap_or("").trim().is_empty()
                && file.field("caption").unwrap_or("").trim().is_empty()
            {
                problems.push(format!(
                    "{} has no map description; add a card caption or title caption",
                    source
                ));
            }
        }
    }
    problems
}

pub fn index_folder(root: &Path) -> Result<String, String> {
    let mut files: Vec<PathBuf> = Vec::new();
    collect_run_files(root, &mut files)?;
    if let Some(first) = files.first() {
        if let Some(found) = crate::block_registry::load_near(first.as_path()) {
            eprintln!("runfile: block types from {}", found);
        }
    }
    let mut store = Store::new();
    let mut unreadable = 0usize;
    let mut indexed = 0usize;
    for path in &files {
        let source = source_name(root, path);
        let text = match fs::read_to_string(path) {
            Ok(t) => t,
            Err(_) => {
                unreadable += 1;
                continue;
            }
        };
        index_file(&mut store, &source, &text)?;
        index_blocks(&mut store, &source, &text)?;
        index_tags(&mut store, &source, &text)?;
        index_todos(&mut store, &source, &text)?;
        index_links(&mut store, &source, &text)?;
        index_layouts(&mut store, &source, &text)?;
        index_marks(&mut store, &source, &text)?;
        index_tracks(&mut store, &source, &text)?;
        index_references(&mut store, &source, &text)?;
        index_names(&mut store, &source, &text)?;
        index_duplicates(&mut store)?;
        indexed += 1;
    }
    for (name, places) in duplicate_names(&store) {
        eprintln!("runfile: duplicate name {} at {}", name, places.join(", "));
    }
    let broken = broken_links(&store);
    for (place, target) in &broken {
        let shown = if target.is_empty() {
            "<nothing>"
        } else {
            target.as_str()
        };
        eprintln!("runfile: broken link to {} at {}", shown, place);
    }
    let dups = duplicate_names(&store).len();
    let without = folders_without_introduction(root);
    let mut violations: Vec<String> = without
        .iter()
        .map(|folder| format!("{} has .run files but no README.run", folder))
        .collect();
    violations.extend(layout_violations(root, &files, &store));
    if !violations.is_empty() {
        return Err(format!(
            "directory map validation failed:\n- {}",
            violations.join("\n- ")
        ));
    }
    index_progress(&mut store, root)?;
    let database = root.join(".runfile").join("index.db");
    save(&store, &database).map_err(|e| format!("cannot save {}: {}", database.display(), e))?;
    Ok(format!(
        "indexed {} files, {} records, {} unreadable, {} duplicate names, {} broken links, saved {}",
        indexed,
        store.len(),
        unreadable,
        dups,
        broken.len(),
        database.display()
    ))
}
