use std::collections::HashMap;
use std::fmt;
use std::fs;
use std::io::{self, BufRead, BufReader, Cursor};
use std::path::{Component, Path, PathBuf};

pub fn run_file(p: &Path) -> bool {
    text_of(p).ends_with(".run")
}

pub fn spec_file_name(p: &Path) -> bool {
    let text = text_of(p);
    text.ends_with(".rktd") || text.ends_with(".run")
}

fn text_of(p: &Path) -> String {
    p.to_string_lossy().into_owned()
}

fn run_file_error(message: String) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, message)
}

/// What a `.run` file is to the package manager. Two kinds of files share
/// the syntax, and the kind decides what the PM does with them:
///
/// - `Package`: a declaration of what to install (origin local/git, forge
///   stages, deliver lines). `call_with_spec` converts it to the spec text
///   the install path reads.
/// - `Document`: one of the console's own files (plans, architecture,
///   notes). The PM loads it as a self file; it is never an install spec.
///
/// An explicit `kind:` wins. Without one, an `identity` or `code` box means
/// package (the shapes specs already have); anything else is a document.
pub enum RunFile {
    Package,
    Document { kind: String, lines: Vec<String> },
}

/// The `kind:` a page declares in its first (title) block, if it has one.
pub fn run_kind(lines: &[String]) -> Option<String> {
    let mut in_title = false;
    for line in lines {
        let trimmed = line.trim();
        if trimmed == "title start" {
            in_title = true;
            continue;
        }
        if in_title {
            if trimmed == "title end" || trimmed.ends_with(" start") {
                break;
            }
            if let Some(value) = trimmed.strip_prefix("kind:") {
                let value = value.trim().trim_matches('"').trim_matches('\'');
                if !value.is_empty() {
                    return Some(value.to_string());
                }
            }
        }
    }
    None
}

/// Classifies a `.run` file without converting it.
pub fn load_run(path: &Path) -> io::Result<RunFile> {
    if !run_file(path) {
        return Ok(RunFile::Package);
    }
    let lines = file_lines(path)?;
    match run_kind(&lines) {
        Some(kind) if kind != "package" => Ok(RunFile::Document { kind, lines }),
        Some(_) => Ok(RunFile::Package),
        None => {
            let mut in_code = false;
            let mut has_identity = false;
            let mut has_code = false;
            let mut has_tangle_target = false;
            for line in &lines {
                let trimmed = line.trim();
                match trimmed {
                    "identity start" => has_identity = true,
                    "code start" => {
                        in_code = true;
                        has_code = true;
                    }
                    "code end" => in_code = false,
                    _ if in_code && trimmed.starts_with("file:") => {
                        has_tangle_target = true;
                    }
                    _ => {}
                }
            }
            // A code block that declares a `file:` target is a literate
            // code file, not a legacy spec: `tangle` turns it into files.
            let is_package = has_identity || (has_code && !has_tangle_target);
            if is_package {
                Ok(RunFile::Package)
            } else {
                Ok(RunFile::Document {
                    kind: "default".to_string(),
                    lines,
                })
            }
        }
    }
}

/// Loads a console self file (a document `.run`): its kind and lines.
/// Package declarations are refused here: they are install instructions,
/// not documents.
pub fn load_document(path: &Path) -> io::Result<(String, Vec<String>)> {
    match load_run(path)? {
        RunFile::Document { kind, lines } => Ok((kind, lines)),
        RunFile::Package => Err(run_file_error(format!(
            "{}: kind 'package' declares what to install; it is not a self document",
            path.display()
        ))),
    }
}
/// One tangled output file: a `file:` target and its full text.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TangledFile {
    pub target: String,
    pub text: String,
}

/// The code blocks of a literate `.run` document (org-babel style), pulled
/// out as real files. A code block may declare, as its first lines:
///
/// - `name: <id>` — the block can be linked from other blocks as `<<id>>`
///   (alone on a line); tangling expands the link with the named block.
/// - `file: <path>` — the block tangles into this relative path; blocks
///   naming the same file concatenate in document order.
///
/// Blocks with neither are examples for the reader only. This is how code
/// keeps its explanation in the one `.run` format and still becomes the
/// files the tools read: the tangled files are generated, never edited.
pub fn tangle_document(lines: &[String]) -> io::Result<Vec<TangledFile>> {
    #[derive(Default)]
    struct Block {
        name: Option<String>,
        file: Option<String>,
        body: Vec<String>,
    }
    let mut blocks: Vec<Block> = Vec::new();
    let mut current: Option<Block> = None;
    for line in lines {
        let trimmed = line.trim_end();
        if trimmed == "code start" {
            current = Some(Block::default());
        } else if trimmed == "code end" {
            if let Some(block) = current.take() {
                blocks.push(block);
            }
        } else if let Some(block) = current.as_mut() {
            // Declarations lead the block: `name:`/`file:` lines before
            // any code line.
            let declared = block.body.is_empty()
                && (trimmed.starts_with("name: ") || trimmed.starts_with("file: "));
            if declared && trimmed.starts_with("name: ") {
                block.name = Some(trimmed["name: ".len()..].trim().to_string());
            } else if declared && trimmed.starts_with("file: ") {
                block.file = Some(trimmed["file: ".len()..].trim().to_string());
            } else {
                block.body.push(line.clone());
            }
        }
    }
    if current.is_some() {
        return Err(run_file_error("unclosed code block".to_string()));
    }
    let mut named: HashMap<String, Vec<String>> = HashMap::new();
    for block in &blocks {
        if let Some(name) = &block.name {
            if named.insert(name.clone(), block.body.clone()).is_some() {
                return Err(run_file_error(format!(
                    "duplicate code block name {name:?}"
                )));
            }
        }
    }
    let mut order: Vec<String> = Vec::new();
    let mut grouped: HashMap<String, Vec<String>> = HashMap::new();
    for block in &blocks {
        if let Some(target) = &block.file {
            let expanded = expand_noweb(&block.body, &named, &mut Vec::new())?;
            if !grouped.contains_key(target) {
                order.push(target.clone());
            }
            grouped.entry(target.clone()).or_default().extend(expanded);
        }
    }
    Ok(order
        .into_iter()
        .map(|target| {
            let body = grouped.remove(&target).unwrap_or_default();
            let text = if body.is_empty() {
                String::new()
            } else {
                format!("{}\n", body.join("\n"))
            };
            TangledFile { target, text }
        })
        .collect())
}

/// Expands `<<name>>` link lines (a link alone on its line) with the named
/// block's body, recursively; a cycle or an unknown name is an error.
fn expand_noweb(
    lines: &[String],
    named: &HashMap<String, Vec<String>>,
    visiting: &mut Vec<String>,
) -> io::Result<Vec<String>> {
    let mut out: Vec<String> = Vec::new();
    for line in lines {
        let trimmed = line.trim();
        let link = trimmed
            .strip_prefix("<<")
            .and_then(|rest| rest.strip_suffix(">>"));
        match link {
            None => out.push(line.clone()),
            Some(name) => {
                let body = named.get(name).ok_or_else(|| {
                    run_file_error(format!("code block <<{name}>> is not defined"))
                })?;
                if visiting.iter().any(|seen| seen == name) {
                    return Err(run_file_error(format!(
                        "code block <<{name}>> links to itself"
                    )));
                }
                visiting.push(name.to_string());
                let expanded = expand_noweb(body, named, visiting)?;
                visiting.pop();
                out.extend(expanded);
            }
        }
    }
    Ok(out)
}

#[cfg(test)]
mod tangle_tests {
    use super::*;

    fn lines(text: &str) -> Vec<String> {
        text.lines().map(str::to_string).collect()
    }

    #[test]
    fn tangle_expands_links_and_groups_by_file() {
        let doc = lines(
            "title start\nkind: code\ntitle end\nparagraph start\nExplained code.\nparagraph end\ncode start\nname: lib\nfn helper() {}\ncode end\ncode start\nfile: src/main.rs\nfn main() {\n<<lib>>\n}\ncode end\ncode start\nfile: src/main.rs\nfn tail() {}\ncode end\n",
        );
        let tangled = tangle_document(&doc).unwrap();
        assert_eq!(tangled.len(), 1);
        assert_eq!(tangled[0].target, "src/main.rs");
        assert_eq!(
            tangled[0].text,
            "fn main() {\nfn helper() {}\n}\nfn tail() {}\n"
        );
    }

    #[test]
    fn tangle_rejects_unknown_link() {
        let doc = lines("code start\nfile: a.rs\n<<missing>>\ncode end\n");
        assert!(tangle_document(&doc).is_err());
    }
}

fn file_lines(path: &Path) -> io::Result<Vec<String>> {
    Ok(fs::read_to_string(path)?
        .lines()
        .map(str::to_string)
        .collect())
}

fn simplify_path(path: &Path) -> PathBuf {
    let mut out = PathBuf::new();
    for component in path.components() {
        match component {
            Component::Prefix(prefix) => out.push(prefix.as_os_str()),
            Component::RootDir => out.push(Component::RootDir.as_os_str()),
            Component::CurDir => {}
            Component::ParentDir => {
                if !out.pop() && !path.is_absolute() {
                    out.push("..");
                }
            }
            Component::Normal(name) => out.push(name),
        }
    }
    out
}

fn source_root(path: &Path) -> io::Result<String> {
    let complete = if path.is_absolute() {
        path.to_path_buf()
    } else {
        std::env::current_dir()?.join(path)
    };
    let dir = complete.parent().unwrap_or_else(|| Path::new("/"));
    let simplified = simplify_path(&dir.join("..").join(".."));
    Ok(simplified
        .to_string_lossy()
        .trim_end_matches('/')
        .to_string())
}

fn is_name_line(line: &str) -> bool {
    line.starts_with("name: ")
}

fn run_to_text(path: &Path) -> io::Result<String> {
    let mut kept: Vec<String> = Vec::new();
    let mut open = false;
    for line in file_lines(path)? {
        let trimmed = line.trim_end();
        if trimmed == "code start" {
            kept.push(String::new());
            open = true;
        } else if trimmed == "code end" {
            kept.push(String::new());
            open = false;
        } else if open && !is_name_line(trimmed) {
            kept.push(line);
        } else {
            kept.push(String::new());
        }
    }
    if open {
        return Err(run_file_error(format!(
            "unclosed code block in {}",
            path.display()
        )));
    }
    let mut parts = Vec::with_capacity(kept.len() + 1);
    parts.push("(spec (format-version 2)".to_string());
    if !kept.is_empty() {
        parts.extend(kept.iter().skip(1).cloned());
    }
    parts.push(")".to_string());
    let text = parts.join("\n");
    Ok(text.replace(
        "(local \".\")",
        &format!("(local {})", racket_string(&source_root(path)?)),
    ))
}

fn page_to_text(path: &Path) -> io::Result<String> {
    let lines = file_lines(path)?;
    if lines.iter().any(|line| line.trim() == "identity start") {
        package_to_text(&drop_asides(&lines), path)
    } else {
        run_to_text(path)
    }
}

fn drop_asides(lines: &[String]) -> Vec<String> {
    let mut kept: Vec<String> = Vec::new();
    let mut skip: Option<String> = None;
    for line in lines {
        let trimmed = line.trim();
        match skip.take() {
            Some(marker) => {
                if trimmed != marker {
                    skip = Some(marker);
                }
            }
            None => {
                if trimmed == "contract start" {
                    skip = Some("contract end".to_string());
                } else if trimmed == "answer start" {
                    skip = Some("answer end".to_string());
                } else if trimmed.starts_with("name: ") {
                    // aside line, dropped
                } else {
                    kept.push(line.clone());
                }
            }
        }
    }
    kept
}

fn box_(lines: &[String], name: &str) -> Vec<String> {
    let start = format!("{} start", name);
    let end = format!("{} end", name);
    let is_mark = |mark: &str, line: &str| mark == line.trim();
    let mut found = false;
    let mut out = Vec::new();
    for line in lines {
        if !found {
            if is_mark(&start, line) {
                found = true;
            }
        } else if is_mark(&end, line) {
            break;
        } else if !is_mark("", line) {
            out.push(line.clone());
        }
    }
    out
}

fn words(s: &str) -> Vec<String> {
    let chars: Vec<char> = s.chars().collect();
    let mut out = Vec::new();
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        if c.is_whitespace() {
            i += 1;
            continue;
        }
        let mut token = String::new();
        if c == '"' || c == '\'' {
            token.push(c);
            i += 1;
            while i < chars.len() && chars[i] != c {
                token.push(chars[i]);
                i += 1;
            }
            if i < chars.len() {
                token.push(chars[i]);
                i += 1;
            }
        } else {
            while i < chars.len() && !chars[i].is_whitespace() {
                token.push(chars[i]);
                i += 1;
            }
        }
        out.push(strip_quotes(&token));
    }
    out
}

fn strip_quotes(word: &str) -> String {
    let chars: Vec<char> = word.chars().collect();
    if chars.len() >= 2 {
        let quote = chars[0];
        if (quote == '"' || quote == '\'') && chars[chars.len() - 1] == quote {
            return chars[1..chars.len() - 1].iter().collect();
        }
    }
    word.to_string()
}

fn is_kind_or_tags_line(line: &str) -> bool {
    let trimmed = line.trim_start();
    trimmed.starts_with("kind:") || trimmed.starts_with("tags:")
}

fn package_to_text(lines: &[String], path: &Path) -> io::Result<String> {
    let bad = |what: &str| run_file_error(format!("{}: {}", path.display(), what));

    let need = |name: &str| -> io::Result<Vec<String>> {
        let found = box_(lines, name);
        if found.is_empty() {
            Err(bad(&format!("missing {} box", name)))
        } else {
            Ok(found)
        }
    };

    let title: Vec<String> = need("title")?
        .into_iter()
        .filter(|line| !is_kind_or_tags_line(line))
        .collect();

    let mut ids: HashMap<String, String> = HashMap::new();
    for line in need("identity")? {
        let mut fields = line.split_whitespace();
        let key = fields.next().unwrap_or("");
        if !matches!(key, "version" | "license" | "home") {
            return Err(bad(&format!("unknown identity line {}", key)));
        }
        ids.insert(key.to_string(), fields.collect::<Vec<_>>().join(" "));
    }

    let id = |key: &str| -> io::Result<String> {
        ids.get(key)
            .cloned()
            .ok_or_else(|| bad(&format!("no {}", key)))
    };

    let home = id("home")?;

    let origin = need("origin")?;
    let o: Vec<String> = origin[0]
        .split_whitespace()
        .map(str::to_string)
        .collect();

    let source = if o.len() == 2 && o[0] == "local" && o[1] == "." {
        Sexpr::List(vec![
            Sexpr::Sym("local".to_string()),
            Sexpr::Str(source_root(path)?),
        ])
    } else if o.len() == 2 && o[0] == "local" {
        Sexpr::List(vec![
            Sexpr::Sym("local".to_string()),
            Sexpr::Str(o[1].clone()),
        ])
    } else if o.len() == 3 && o[0] == "git" {
        Sexpr::List(vec![
            Sexpr::Sym("git".to_string()),
            Sexpr::Str(o[1].clone()),
            Sexpr::Str(o[2].clone()),
        ])
    } else {
        return Err(bad("origin is 'local .' or 'git URL COMMIT'"));
    };

    if !box_(lines, "needs").is_empty() {
        return Err(bad("needs box is not supported yet"));
    }

    let mut cmds: Vec<String> = Vec::new();
    let mut ind: usize = 1000;
    let mut naming = false;
    for line in need("forge")? {
        let trimmed = line.trim();
        let depth = line.chars().count() - line.trim_start().chars().count();
        if trimmed == "stage start" {
            naming = true;
            ind = 1000;
        } else if trimmed == "stage end" {
            ind = 1000;
        } else if naming {
            naming = false;
        } else if depth > ind && !cmds.is_empty() {
            let first = cmds.first_mut().unwrap();
            first.push(' ');
            first.push_str(trimmed);
        } else {
            cmds.insert(0, trimmed.to_string());
            ind = depth;
        }
    }

    let deliver = words(&need("deliver")?.join(" "));
    let mut items: Vec<Sexpr> = Vec::new();
    let mut rest: &[String] = &deliver;
    loop {
        if rest.is_empty() {
            break;
        }
        let tree = rest[0] == "tree";
        let x: &[String] = if tree { &rest[1..] } else { rest };
        if !(x.len() >= 3 && x[1] == "->") {
            return Err(bad("deliver lines look like FROM -> TO"));
        }
        let kind = if tree { "copy-tree" } else { "bin" };
        items.push(Sexpr::List(vec![
            Sexpr::Sym(kind.to_string()),
            Sexpr::Str(x[0].clone()),
            Sexpr::Str(x[2].clone()),
        ]));
        rest = &x[3..];
    }

    let name = title
        .first()
        .map(|line| line.trim())
        .unwrap_or("")
        .to_string();
    let version = id("version")?;
    let summary = need("summary")?
        .iter()
        .map(|line| line.trim())
        .collect::<Vec<_>>()
        .join(" ");
    let homepage = if home.contains("://") {
        home
    } else {
        format!("https://{}", home)
    };
    let license = id("license")?;

    let steps: Vec<Sexpr> = cmds
        .iter()
        .rev()
        .map(|command| {
            let argv = words(command).into_iter().map(Sexpr::Str).collect();
            Sexpr::List(vec![
                Sexpr::Sym("run".to_string()),
                Sexpr::Sym("#:argv".to_string()),
                Sexpr::List(argv),
            ])
        })
        .collect();

    let spec = Sexpr::List(vec![
        Sexpr::Sym("spec".to_string()),
        Sexpr::List(vec![Sexpr::Sym("format-version".to_string()), Sexpr::Num(2)]),
        Sexpr::List(vec![Sexpr::Sym("name".to_string()), Sexpr::Sym(name)]),
        Sexpr::List(vec![Sexpr::Sym("version".to_string()), Sexpr::Str(version)]),
        Sexpr::List(vec![
            Sexpr::Sym("summary".to_string()),
            Sexpr::Str(summary),
        ]),
        Sexpr::List(vec![
            Sexpr::Sym("homepage".to_string()),
            Sexpr::Str(homepage),
        ]),
        Sexpr::List(vec![Sexpr::Sym("license".to_string()), Sexpr::Sym(license)]),
        Sexpr::List(vec![Sexpr::Sym("source".to_string()), source]),
        Sexpr::List(vec![
            Sexpr::Sym("build".to_string()),
            Sexpr::List(
                std::iter::once(Sexpr::Sym("steps".to_string()))
                    .chain(steps)
                    .collect(),
            ),
        ]),
        Sexpr::List(vec![
            Sexpr::Sym("install".to_string()),
            Sexpr::List(
                std::iter::once(Sexpr::Sym("prefix".to_string()))
                    .chain(items)
                    .collect(),
            ),
        ]),
    ]);

    Ok(spec.to_string())
}

pub fn call_with_spec<R, F>(path: &Path, proc: F) -> io::Result<R>
where
    F: FnOnce(&mut dyn BufRead) -> R,
{
    if run_file(path) {
        if let RunFile::Document { kind, .. } = load_run(path)? {
            return Err(run_file_error(format!(
                "{}: kind '{}' is a self/document .run file, not a package declaration (load it with load_document)",
                path.display(),
                kind
            )));
        }
        let text = page_to_text(path)?;
        let mut reader = Cursor::new(text.into_bytes());
        Ok(proc(&mut reader))
    } else {
        let file = fs::File::open(path)?;
        let mut reader = BufReader::new(file);
        Ok(proc(&mut reader))
    }
}

fn racket_string(s: &str) -> String {
    let mut out = String::from("\"");
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            _ => out.push(c),
        }
    }
    out.push('"');
    out
}

enum Sexpr {
    Sym(String),
    Str(String),
    Num(u32),
    List(Vec<Sexpr>),
}

impl fmt::Display for Sexpr {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Sexpr::Sym(s) => write!(f, "{}", s),
            Sexpr::Str(s) => write!(f, "{}", racket_string(s)),
            Sexpr::Num(n) => write!(f, "{}", n),
            Sexpr::List(items) => {
                write!(f, "(")?;
                for (i, item) in items.iter().enumerate() {
                    if i > 0 {
                        write!(f, " ")?;
                    }
                    write!(f, "{}", item)?;
                }
                write!(f, ")")
            }
        }
    }
}
