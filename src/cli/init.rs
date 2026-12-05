use super::scan::{ScanArgs, fill_tokens, inventory};
use super::{Env, Format, Output, need, parse_format, resolve};
use crate::init;
use std::path::PathBuf;
/// `init` flags. `--force` is separate from `--auto-approve` on purpose:
/// this writes its OWN config, never the corpus, so it is not the
/// destructive path V20 guards.
#[derive(Debug, Default)]
pub struct InitArgs {
    pub force: bool,
    pub cwd: Option<PathBuf>,
    pub json: bool,
}

pub fn parse_init(args: &[String]) -> Result<InitArgs, String> {
    let mut out = InitArgs::default();
    let mut rest = args.iter();
    while let Some(flag) = rest.next() {
        apply_init_flag(&mut out, flag, &mut rest)?;
    }
    Ok(out)
}

fn apply_init_flag<'a>(
    out: &mut InitArgs,
    flag: &str,
    rest: &mut impl Iterator<Item = &'a String>,
) -> Result<(), String> {
    match flag {
        "--force" => out.force = true,
        "--format" => {
            out.json = parse_format(&need(flag, rest)?)? == Format::Json
        }
        "-C" => out.cwd = Some(PathBuf::from(need(flag, rest)?)),
        other => return Err(format!("unknown flag `{other}`")),
    }
    Ok(())
}

/// Run `init` end to end.
pub fn init_command(flags: &[String], env: &Env) -> Result<Output, String> {
    let args = parse_init(flags)?;
    let base = args.cwd.clone().unwrap_or_else(|| env.cwd.clone());
    let mut report = init::run(&base, env.home.as_deref(), args.force)
        .map_err(|error| error.to_string())?;
    let (diagnosis, warnings) = diagnose(&base, env.home.as_deref());
    report.diagnosis = diagnosis;
    Ok(Output {
        text: render_init(&report, args.json)?,
        warnings,
    })
}

/// Scan what `init` just configured and diagnose it (T46). Report-only: a
/// scan that cannot run leaves the diagnosis out and says why, never failing
/// a config that was already written.
fn diagnose(
    base: &std::path::Path,
    home: Option<&str>,
) -> (Option<init::Diagnosis>, Vec<String>) {
    let args = ScanArgs::default();
    let outcome = resolve(base)
        .and_then(|resolved| inventory(&resolved, &args, base, home));
    match outcome {
        Ok(mut outcome) => {
            let mut warnings = fill_tokens(&mut outcome);
            let spec = read_spec(base, &mut warnings);
            let diagnosis =
                init::diagnose(&outcome.report.rows, spec.as_deref());
            (Some(diagnosis), warnings)
        }
        Err(error) => (None, vec![format!("diagnosis skipped: {error}")]),
    }
}

/// A missing SPEC.md is normal and leaves the spec diagnosis out. Any other
/// read failure is reported as a warning, and the corpus diagnosis still runs.
fn read_spec(
    base: &std::path::Path,
    warnings: &mut Vec<String>,
) -> Option<String> {
    match std::fs::read_to_string(base.join("SPEC.md")) {
        Ok(text) => Some(text),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => None,
        Err(error) => {
            warnings.push(format!("SPEC.md unreadable: {error}"));
            None
        }
    }
}

fn render_init(report: &init::Report, json: bool) -> Result<String, String> {
    if json {
        return serde_json::to_string_pretty(report)
            .map(|text| format!("{text}\n"))
            .map_err(|error| error.to_string());
    }
    Ok(init::render_human(report))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cli::scan::scan_command;
    use crate::cli::testing::*;
    use crate::cli::{Action, USAGE_EXIT, decide, perform};

    #[test]
    fn init_is_dispatched() {
        assert_eq!(
            decide(&args(&["init", "--force"])),
            Action::Init(args(&["--force"]))
        );
    }

    #[test]
    fn init_flags_parse() {
        assert_eq!(
            parse_init(&args(&["--force", "--format", "json"]))
                .map(|parsed| (parsed.force, parsed.json))
                .ok(),
            Some((true, true))
        );
    }

    #[test]
    fn an_unknown_init_flag_is_an_error() {
        assert!(parse_init(&args(&["--nope"])).is_err());
        assert!(parse_init(&args(&["-C"])).is_err());
    }

    #[test]
    fn init_writes_a_config_and_names_it() {
        let dir = PathBuf::from("target").join("cli-init").join("fresh");
        let _ = std::fs::remove_dir_all(&dir);
        let _ = std::fs::create_dir_all(&dir);
        let _ = std::fs::write(dir.join("CLAUDE.md"), "- a rule\n");
        let flags = args(&["-C", &dir.to_string_lossy()]);
        let text = init_command(&flags, &env())
            .map(|out| out.text)
            .unwrap_or_default();
        assert!(text.contains("root   CLAUDE.md"), "text was {text}");
    }

    /// init then scan, with nothing hand-written in between. That is the
    /// cold start, and it is the whole reason this verb exists.
    #[test]
    fn init_then_scan_works_with_no_hand_written_config() {
        let dir = PathBuf::from("target").join("cli-init").join("cold-start");
        let _ = std::fs::remove_dir_all(&dir);
        let _ = std::fs::create_dir_all(&dir);
        let _ =
            std::fs::write(dir.join("CLAUDE.md"), "- never commit to `main`\n");
        let flags = args(&["-C", &dir.to_string_lossy()]);
        assert!(init_command(&flags, &env()).is_ok());
        let scanned = scan_command(&flags, &env())
            .map(|out| out.text)
            .unwrap_or_default();
        assert!(scanned.contains("M1"), "scan output was {scanned}");
    }

    #[test]
    fn init_diagnoses_the_corpus_it_just_configured() {
        let dir = PathBuf::from("target").join("cli-init").join("diagnose");
        let _ = std::fs::remove_dir_all(&dir);
        let _ = std::fs::create_dir_all(&dir);
        let _ =
            std::fs::write(dir.join("CLAUDE.md"), "- never commit to `main`\n");
        let flags = args(&["-C", &dir.to_string_lossy(), "--format", "json"]);
        let text = init_command(&flags, &env())
            .map(|out| out.text)
            .unwrap_or_default();
        assert!(text.contains("\"u_rate_pct\""), "text was {text}");
    }

    /// A fresh project holding one rule, so the diagnosis has a corpus.
    ///
    /// Named by process id and a tag under the system temp dir, so no two
    /// tests (or overlapping runs) share a directory. Removed when the guard
    /// drops, so each test keeps it alive until it is done with it.
    struct Project(PathBuf);

    impl Project {
        fn new(name: &str) -> Self {
            let dir = std::env::temp_dir()
                .join(format!("rekall-cli-init-{}-{name}", std::process::id()));
            let _ = std::fs::remove_dir_all(&dir);
            let _ = std::fs::create_dir_all(&dir);
            let _ = std::fs::write(
                dir.join("CLAUDE.md"),
                "- never commit to `main`\n",
            );
            Self(dir)
        }
    }

    impl Drop for Project {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    /// `init` in `dir`. A failed init is a failed test: every caller
    /// asserts on what a SUCCESSFUL init reports, and an error's empty
    /// warnings would otherwise satisfy a "no warning" assertion.
    fn init_in(dir: &std::path::Path) -> (String, Vec<String>) {
        // Through `Env.cwd`, not a `-C` string: a temp dir may hold bytes
        // that are not UTF-8, and a lossy flag would name another path.
        let at = Env {
            cwd: dir.to_path_buf(),
            ..env()
        };
        let result = init_command(&[], &at);
        assert!(result.is_ok(), "init failed: {result:?}");
        result
            .map(|out| (out.text, out.warnings))
            .unwrap_or_default()
    }

    /// The project's own SPEC.md is what `init` reads for the cut, so a
    /// monolith on disk has to reach the report, not just the pure helper.
    #[test]
    fn init_names_the_first_cut_of_a_monolithic_spec_on_disk() {
        let project = Project::new("monolith");
        let mut spec = String::from("# SPEC\n## G GOAL\nx\n## V INVARIANTS\n");
        spec.push_str(&"V1: a rule\n".repeat(600));
        let _ = std::fs::write(project.0.join("SPEC.md"), spec);
        let (text, _) = init_in(&project.0);
        assert!(text.contains("cut `V INVARIANTS`"), "text was {text}");
    }

    /// A SPEC.md that exists but cannot be read is NAMED, and the corpus
    /// diagnosis still runs. Only a missing one is silent.
    #[test]
    fn an_unreadable_spec_is_warned_and_the_diagnosis_still_runs() {
        let project = Project::new("bad-spec");
        let _ = std::fs::create_dir_all(project.0.join("SPEC.md"));
        let (text, warnings) = init_in(&project.0);
        let named = warnings.iter().any(|w| w.contains("SPEC.md"));
        assert!(named, "warnings were {warnings:?}");
        assert!(text.contains("U rate"), "text was {text}");
    }

    #[test]
    fn a_missing_spec_is_not_a_warning() {
        let project = Project::new("no-spec");
        let (_, warnings) = init_in(&project.0);
        let named = warnings.iter().any(|w| w.contains("SPEC.md"));
        assert!(!named, "warnings were {warnings:?}");
    }

    #[test]
    fn init_refusing_to_clobber_exits_two() {
        let dir = PathBuf::from("target").join("cli-init").join("clobber");
        let _ = std::fs::remove_dir_all(&dir);
        let _ = std::fs::create_dir_all(&dir);
        let _ = std::fs::write(dir.join("rekall.toml"), "[sources]\n");
        let flags = args(&["-C", &dir.to_string_lossy()]);
        assert_eq!(perform(Action::Init(flags), &env()), USAGE_EXIT);
    }

    #[test]
    fn a_successful_init_exits_zero() {
        let dir = PathBuf::from("target").join("cli-init").join("exit-zero");
        let _ = std::fs::remove_dir_all(&dir);
        let _ = std::fs::create_dir_all(&dir);
        let flags = args(&["-C", &dir.to_string_lossy()]);
        assert_eq!(perform(Action::Init(flags), &env()), 0);
    }

    #[test]
    fn init_json_is_parseable() {
        let dir = PathBuf::from("target").join("cli-init").join("json");
        let _ = std::fs::remove_dir_all(&dir);
        let _ = std::fs::create_dir_all(&dir);
        let flags = args(&["-C", &dir.to_string_lossy(), "--format", "json"]);
        let text = init_command(&flags, &env())
            .map(|out| out.text)
            .unwrap_or_default();
        assert!(
            serde_json::from_str::<serde_json::Value>(&text).is_ok(),
            "text was {text}"
        );
    }
}
