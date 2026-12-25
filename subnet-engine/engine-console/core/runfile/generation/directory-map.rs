use std::collections::HashSet;

use crate::buffer::Buffer;
use crate::database_index_layouts::layout_records;
use crate::parser::{parse, Node};

fn line_value(value: &str, name: &str) -> Result<(), String> {
    if value.trim().is_empty() || value.contains('\n') || value.contains('\r') {
        return Err(format!("{} must be a non-empty single line", name));
    }
    Ok(())
}

fn layout_name(block: &crate::parser::Block) -> Option<&str> {
    block
        .declarations
        .iter()
        .find(|declaration| declaration.keyword == "name")
        .map(|declaration| declaration.value.trim())
        .filter(|name| !name.is_empty())
}

fn collect_layout_names(nodes: &[Node], names: &mut Vec<String>) {
    for node in nodes {
        if let Node::Block(block) = node {
            if block.name == "layout" {
                if let Some(name) = layout_name(block) {
                    names.push(name.to_string());
                }
            }
            collect_layout_names(&block.children, names);
        }
    }
}

pub fn layout_names(text: &str) -> Result<Vec<String>, String> {
    let buffer = Buffer::from_text(text);
    let tree = parse(&buffer);
    if !tree.errors().is_empty() {
        return Err(format!(
            "README.run has {} parse error(s)",
            tree.errors().len()
        ));
    }
    let mut names = Vec::new();
    collect_layout_names(&tree.nodes, &mut names);
    Ok(names)
}

pub fn new_directory_readme(
    folder_title: &str,
    description: &str,
    map_name: &str,
    readme_target: &str,
) -> Result<String, String> {
    line_value(folder_title, "directory title")?;
    line_value(description, "directory description")?;
    line_value(map_name, "map name")?;
    line_value(readme_target, "README target")?;
    Ok(format!(
        "title start\nkind: default\ncaption: {description}\n{folder_title}\ntitle end\n\n\
         paragraph start\nDirectory introduction and mind-map layout. Edit this page to describe the folder.\nparagraph end\n\n\
         layout start\nname: {map_name}\ncaption: {folder_title}\n\
         card start\ntarget: {readme_target}\nplace: 0 0\ncaption: {description}\ncard end\nlayout end\n"
    ))
}

pub fn ensure_layout(
    text: &str,
    folder_title: &str,
    description: &str,
    map_name: &str,
    readme_target: &str,
) -> Result<String, String> {
    if !layout_names(text)?.is_empty() {
        return Ok(text.to_string());
    }
    let generated = new_directory_readme(folder_title, description, map_name, readme_target)?;
    if text.trim().is_empty() {
        return Ok(generated);
    }
    let mut out = text.to_string();
    if !out.ends_with('\n') {
        out.push('\n');
    }
    out.push('\n');
    let layout_start = generated
        .find("layout start\n")
        .ok_or_else(|| String::from("generated README has no layout block"))?;
    out.push_str(&generated[layout_start..]);
    Ok(out)
}

pub fn has_card(text: &str, layout: &str, target: &str) -> bool {
    layout_records("README.run", text).iter().any(|record| {
        record.field("what") == Some("card")
            && record.field("layout") == Some(layout)
            && record.field("target") == Some(target)
    })
}

pub fn next_place(text: &str, layout: &str) -> (i64, i64) {
    let taken: HashSet<(i64, i64)> = layout_records("README.run", text)
        .iter()
        .filter(|record| record.field("layout") == Some(layout))
        .filter_map(|record| record.field("place"))
        .filter_map(|place| {
            let mut parts = place.split_whitespace();
            let x = parts.next()?.parse::<i64>().ok()?;
            let y = parts.next()?.parse::<i64>().ok()?;
            if parts.next().is_some() {
                return None;
            }
            Some((x, y))
        })
        .collect();
    for y in 0..=taken.len() as i64 {
        if !taken.contains(&(0, y)) {
            return (0, y);
        }
    }
    (0, taken.len() as i64 + 1)
}

pub fn append_card(
    text: &str,
    layout: &str,
    target: &str,
    caption: &str,
    place: (i64, i64),
) -> Result<String, String> {
    line_value(layout, "layout name")?;
    line_value(target, "card target")?;
    line_value(caption, "card description")?;

    let buffer = Buffer::from_text(text);
    let tree = parse(&buffer);
    if !tree.errors().is_empty() {
        return Err(format!(
            "README.run has {} parse error(s)",
            tree.errors().len()
        ));
    }
    let mut matches = Vec::new();
    collect_matching_layouts(&tree.nodes, layout, &mut matches);
    if matches.len() != 1 {
        return Err(format!(
            "README.run must contain exactly one layout named {}",
            layout
        ));
    }
    if has_card(text, layout, target) {
        return Err(format!("{} is already placed in layout {}", target, layout));
    }

    let block = matches[0];
    let end = block.span.end.min(text.len());
    let start = block.span.start.min(end);
    let layout_text = &text[start..end];
    let close = layout_text
        .rfind("layout end")
        .ok_or_else(|| format!("layout {} has no closing block", layout))?;
    let insert_at = start + close;
    let card = format!(
        "card start\ntarget: {}\nplace: {} {}\ncaption: {}\ncard end\n",
        target, place.0, place.1, caption
    );
    let mut out = String::with_capacity(text.len() + card.len() + 1);
    out.push_str(&text[..insert_at]);
    out.push_str(&card);
    out.push_str(&text[insert_at..]);
    Ok(out)
}

fn collect_matching_layouts<'a>(
    nodes: &'a [Node],
    wanted: &str,
    matches: &mut Vec<&'a crate::parser::Block>,
) {
    for node in nodes {
        if let Node::Block(block) = node {
            if block.name == "layout" && layout_name(block) == Some(wanted) {
                matches.push(block);
            }
            collect_matching_layouts(&block.children, wanted, matches);
        }
    }
}
