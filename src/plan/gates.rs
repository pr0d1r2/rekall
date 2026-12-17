//! The host's own gates, named before a file they police is rewritten.
//!
//! `apply` deletes a span from a file this crate does not own (`apply:V16`),
//! and the host may gate that file's FORMAT: a markdown formatter, a spec
//! checker, a link checker. A span that goes leaves a pointer behind, and
//! the host's gate may refuse the result. Saying so at plan time, before a
//! byte moves, keeps the red gate from being a surprise (`.:V7`, V57's
//! shape).
//!
//! Reads `hk.pkl` as TEXT -- this crate does not parse the host's gate
//! format (`src:V41`) -- and names only steps that carry a `glob`: a step
//! without one runs on everything, and naming it on every file is noise.
//! Only a `glob = List(...)` of globs is read. The schema also takes a single
//! string or a `Regex`, and this crate has no regex engine to match the
//! latter, so a step written either way is NOT named: the note can miss a
//! gate, and its absence does not promise the file is ungated.

use crate::corpus;

/// Names of the glob-carrying steps in `pkl` whose globs cover `path`.
///
/// A path that is absolute or `~/`-prefixed lives outside the repo, where
/// repo-relative globs say nothing, so it is covered by none. A bare `~`
/// (`~draft/CLAUDE.md`) is an ordinary relative name, as `resolve_name` reads it.
/// A step's globs are matched under its `dir`, read as hk reads it: only the
/// literal part before the first template expression.
#[must_use]
pub fn gates_for(path: &str, pkl: &str) -> Vec<String> {
    if path.starts_with("~/") || path.starts_with('/') {
        return Vec::new();
    }
    let mut names = Vec::new();
    for step in steps(pkl) {
        if covers(&step, path) && !names.contains(&step.name) {
            names.push(step.name);
        }
    }
    names
}

/// A glob-carrying step: its name, its literal `dir` (empty for the repo
/// root), and its globs.
struct Step {
    name: String,
    dir: String,
    globs: Vec<String>,
}

/// Each glob-carrying step, with `dir` and `glob` read wherever they sit.
fn steps(pkl: &str) -> Vec<Step> {
    let mut found = Vec::new();
    let mut current: Option<Step> = None;
    for line in live_lines(pkl) {
        if let Some(name) = step_name(line) {
            found.extend(current.take());
            current = Some(header_step(name, line));
        } else if let Some(step) = current.as_mut() {
            member_of(step, line);
        }
    }
    found.extend(current);
    found.retain(|step| !step.globs.is_empty());
    found
}

/// A step opened on its header line, with any members written after its `{`.
fn header_step(name: String, line: &str) -> Step {
    let mut step = Step {
        name,
        dir: String::new(),
        globs: Vec::new(),
    };
    if let Some((_, body)) = line.split_once('{') {
        body.split(';')
            .for_each(|member| member_of(&mut step, member.trim()));
    }
    step
}

/// Reads one member of a step, `glob = ...` or `dir = ...`, into `step`.
fn member_of(step: &mut Step, member: &str) {
    if let Some(globs) = globs_of(member) {
        step.globs.extend(globs);
    } else if let Some(dir) = dir_of(member) {
        step.dir = dir;
    }
}

/// The trimmed lines outside `//` and `/* ... */` comments.
fn live_lines(pkl: &str) -> Vec<&str> {
    let mut live = Vec::new();
    let mut in_block = false;
    for line in pkl.lines().map(str::trim) {
        if in_block || line.starts_with("/*") {
            in_block = !line.contains("*/");
        } else if !line.starts_with("//") {
            live.push(line);
        }
    }
    live
}

/// `["fmt"] {` -> `fmt`, and `["eslint"] = (Builtins.eslint) {` -> `eslint`.
fn step_name(line: &str) -> Option<String> {
    let inner = line.strip_prefix("[\"")?;
    let (name, rest) = inner.split_once("\"]")?;
    let (head, _) = rest.split_once('{')?;
    let head = head.trim();
    let amended = head
        .strip_prefix('=')
        .is_some_and(|value| value.trim_start().starts_with('('));
    (head.is_empty() || amended).then(|| name.to_string())
}

/// `dir = "docs/{{x}}"` -> `docs/`, cut at the first template expression.
fn dir_of(member: &str) -> Option<String> {
    let rest = member.strip_prefix("dir")?.trim_start().strip_prefix('=')?;
    let (dir, _) = rest.trim_start().strip_prefix('"')?.split_once('"')?;
    let literal = dir.split_once("{{").map_or(dir, |(literal, _)| literal);
    Some(
        literal
            .trim_start_matches("./")
            .trim_end_matches('/')
            .to_string(),
    )
}

/// The quoted strings of a `glob = List(...)` line.
fn globs_of(line: &str) -> Option<Vec<String>> {
    let rest = line.strip_prefix("glob")?.trim_start();
    let list = rest.strip_prefix('=')?.trim_start().strip_prefix("List(")?;
    quoted_strings(list)
}

/// The quoted strings at the head of a list, read in order and stopping at
/// the first token that is not one, so a trailing comment is never read.
/// A custom-delimited string (`#"..."#`) is read as the plain one it is.
fn quoted_strings(mut list: &str) -> Option<Vec<String>> {
    let mut found = Vec::new();
    list = list.trim_start();
    loop {
        let hashes = list.bytes().take_while(|&b| b == b'#').count();
        let Some(quoted) = list.get(hashes..)?.strip_prefix('"') else {
            break;
        };
        let (glob, after) = quoted.split_once(&closing(hashes))?;
        found.push(glob.to_string());
        list = after.trim_start().strip_prefix(',').unwrap_or(after).trim();
    }
    Some(found)
}

/// The text that ends a string opened by `hashes` hashes: `"`, or `"#` for `#"`.
fn closing(hashes: usize) -> String {
    format!("\"{}", "#".repeat(hashes))
}

/// Whether `step`'s globs match `path` once it is taken relative to `step.dir`.
fn covers(step: &Step, path: &str) -> bool {
    let Some(relative) = under(&step.dir, path) else {
        return false;
    };
    corpus::matcher(&step.globs)
        .is_ok_and(|held| held.is_match(std::path::Path::new(relative)))
}

/// `path` with `dir` stripped off its front, or `None` if it does not lie under `dir`.
fn under<'a>(dir: &str, path: &'a str) -> Option<&'a str> {
    if dir.is_empty() {
        Some(path)
    } else {
        path.strip_prefix(dir)?.strip_prefix('/')
    }
}

/// One note per touched file that a host gate covers, in path order.
#[must_use]
pub fn notes(srcs: &[&str], pkl: &str) -> Vec<String> {
    let mut seen = std::collections::BTreeSet::new();
    srcs.iter()
        .filter(|src| seen.insert(**src))
        .filter_map(|src| {
            let names = gates_for(src, pkl);
            (!names.is_empty()).then(|| note(src, &names))
        })
        .collect()
}

/// The sentence a reader gets for a gated file.
#[must_use]
pub fn note(path: &str, names: &[String]) -> String {
    format!(
        "{path} is gated by the host's own step(s) {} -- rekall does not run them; run them after `apply`, since the pointer it leaves may not pass",
        names.join(", ")
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    const PKL: &str = r#"
  ["fmt"] {
    glob = List("**/*.rs")
  }
  // ["old"] { glob = List("CLAUDE.md") }
  ["docs"] {
    glob = List("README.md", "CLAUDE.md")
    check = "x"
  }
  ["always"] {
    check = "y"
  }
"#;

    #[test]
    fn a_step_whose_glob_covers_the_file_is_named() {
        assert_eq!(gates_for("CLAUDE.md", PKL), vec!["docs"]);
    }

    #[test]
    fn a_step_with_no_glob_is_not_named() {
        assert!(!gates_for("CLAUDE.md", PKL).contains(&"always".to_string()));
    }

    #[test]
    fn a_file_outside_the_repo_is_covered_by_nothing() {
        assert!(gates_for("~/CLAUDE.md", PKL).is_empty());
        assert!(gates_for("/x/CLAUDE.md", PKL).is_empty());
    }

    #[test]
    fn a_repo_directory_named_tilde_is_matched_not_read_as_home() {
        let pkl = "[\"docs\"] {\n  glob = List(\"**/CLAUDE.md\")\n}\n";
        assert_eq!(gates_for("./~/CLAUDE.md", pkl), vec!["docs"]);
        assert!(gates_for("~/CLAUDE.md", pkl).is_empty());
    }

    #[test]
    fn a_relative_name_with_a_tilde_is_still_matched() {
        assert_eq!(gates_for("~draft/lib.rs", PKL), vec!["fmt"]);
    }

    #[test]
    fn a_quoted_name_in_a_trailing_comment_is_not_a_glob() {
        let pkl = "[\"docs\"] {\n  glob = List(\"README.md\") // not \"CLAUDE.md\"\n}\n";
        assert!(gates_for("CLAUDE.md", pkl).is_empty());
        assert_eq!(gates_for("README.md", pkl), vec!["docs"]);
    }

    #[test]
    fn a_custom_delimited_glob_is_read_and_the_list_still_stops() {
        let pkl = "[\"docs\"] {\n  glob = List(#\"README.md\"#, \"CLAUDE.md\") // \"x\"\n}\n";
        assert_eq!(gates_for("README.md", pkl), vec!["docs"]);
        assert_eq!(gates_for("CLAUDE.md", pkl), vec!["docs"]);
        assert!(gates_for("x", pkl).is_empty());
    }

    #[test]
    fn a_step_inside_a_block_comment_is_not_named() {
        let pkl = "/*\n[\"old\"] {\n  glob = List(\"CLAUDE.md\")\n}\n*/\n/* [\"one\"] { glob = List(\"CLAUDE.md\") } */\n";
        assert!(gates_for("CLAUDE.md", pkl).is_empty());
    }

    #[test]
    fn a_glob_on_the_step_header_line_is_named() {
        let pkl = "[\"docs\"] { glob = List(\"CLAUDE.md\") }\n";
        assert_eq!(gates_for("CLAUDE.md", pkl), vec!["docs"]);
    }

    #[test]
    fn a_glob_after_another_member_on_the_header_line_is_named() {
        let pkl = "[\"docs\"] { check = \"x\"; glob = List(\"CLAUDE.md\") }\n";
        assert_eq!(gates_for("CLAUDE.md", pkl), vec!["docs"]);
    }

    #[test]
    fn an_amended_step_entry_is_named_and_its_glob_is_not_the_previous_steps() {
        let pkl = "[\"fmt\"] {\n  check = \"f\"\n}\n[\"eslint\"] = (Builtins.eslint) {\n  glob = List(\"CLAUDE.md\")\n}\n";
        assert_eq!(gates_for("CLAUDE.md", pkl), vec!["eslint"]);
    }

    #[test]
    fn a_plain_value_with_a_brace_in_its_comment_is_not_a_step() {
        let pkl = "[\"HK\"] = \"v\" // {\n  glob = List(\"CLAUDE.md\")\n";
        assert!(gates_for("CLAUDE.md", pkl).is_empty());
    }

    #[test]
    fn a_regex_or_single_string_glob_is_not_read() {
        let pkl = "[\"re\"] {\n  glob = Regex(#\"^CLAUDE\\.md$\"#)\n}\n[\"one\"] {\n  glob = \"CLAUDE.md\"\n}\n";
        assert!(gates_for("CLAUDE.md", pkl).is_empty());
    }

    #[test]
    fn a_glob_is_matched_under_the_step_dir() {
        let pkl =
            "[\"docs\"] {\n  dir = \"docs\"\n  glob = List(\"CLAUDE.md\")\n}\n";
        assert_eq!(gates_for("docs/CLAUDE.md", pkl), vec!["docs"]);
        assert!(gates_for("CLAUDE.md", pkl).is_empty());
        assert!(gates_for("docs-old/CLAUDE.md", pkl).is_empty());
    }

    #[test]
    fn a_dir_on_the_header_line_scopes_the_glob() {
        let pkl = "[\"docs\"] { dir = \"docs\"; glob = List(\"CLAUDE.md\") }\n";
        assert_eq!(gates_for("docs/CLAUDE.md", pkl), vec!["docs"]);
        assert!(gates_for("CLAUDE.md", pkl).is_empty());
    }

    #[test]
    fn a_templated_dir_is_scoped_to_its_literal_part_only() {
        let pkl = "[\"docs\"] {\n  dir = \"docs/{{workspace}}\"\n  glob = List(\"CLAUDE.md\")\n}\n[\"root\"] {\n  dir = \"{{workspace}}\"\n  glob = List(\"CLAUDE.md\")\n}\n";
        assert_eq!(gates_for("docs/CLAUDE.md", pkl), vec!["docs"]);
        assert_eq!(gates_for("CLAUDE.md", pkl), vec!["root"]);
    }

    #[test]
    fn a_file_no_step_covers_gets_no_note() {
        assert!(notes(&["notes.txt"], PKL).is_empty());
    }

    #[test]
    fn a_file_is_noted_once_however_many_steps_take_it() {
        let found = notes(&["CLAUDE.md", "CLAUDE.md"], PKL);
        assert_eq!(found.len(), 1, "{found:?}");
        let first = found.first().map_or("", String::as_str);
        assert!(first.contains("docs") && first.contains("CLAUDE.md"));
    }
}
