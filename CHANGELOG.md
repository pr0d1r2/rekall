# Changelog

All notable changes to this project are documented here.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## Version ladder

A minor version here is a level of **guarantee**, not a feature count. Each rung
answers one question: *what can you rely on at this tag?*

| version | what you can rely on | status |
|---------|----------------------|--------|
| `0.1` | it builds reproducibly on every supported platform, and the gate runs | reached |
| `0.2` | every verb but `catch` does its job end to end, and the tool runs against its own corpus | reached |
| `0.3` | second intake: `catch` mines a transcript, so a rule stated once outlives the session | reached |
| `0.4` | the HANDOVER: an extraction leaves this repo for a registry with no window where the rule is enforced by nothing, and the gate proves a skill can actually be loaded | reached |
| `0.5` | the diagnostic half — `init` names the first cut, `--dead` answers across a team rather than one checkout | planned |
| `1.0` | the contract frozen: the CLI surface, the JSON anatomy, the trigger format and the ledger schema | reached |

Pre-1.0 SemVer permits a minor to break, and here each rung *is* a behaviour
change, so that permission is used honestly rather than worked around.

This ladder is not yet `§V` law in [`SPEC.md`](SPEC.md); it records the rungs as
they were actually earned. Promoting it to an invariant is spec work and goes
through `/spec`.

`0.4.0` is the first version published to crates.io.

## [Unreleased]

### Security

- `serde_json` 1.0.151 → 1.0.157 in `Cargo.lock`, clearing RUSTSEC-2026-0649
  (deserializing `RawValue` from a `Map` skipped JSON validation) and
  RUSTSEC-2026-0650 (a crafted `RawValue` input could bypass the nesting limit
  and overflow the stack). `deny-advisories` was red on `main` because of them,
  so every pull request inherited a refusal no fix-up round could settle.

### Changed

- The `.crate-files` record is checked by a new commit-tier `crate-files` step,
  and the pre-commit hook records and stages it. It used to be checked only by
  the push-tier `package` step. A commit that added a file passed the hook and
  was refused at push, which is how `plan:T48` (adding `src/plan/gates.rs`) was
  dropped. `package` now only proves the tarball builds.

## [1.1.0] — 2026-11-10

**Additive on the 1.0 contract.** The CLI surface, trigger format and ledger
schema are unchanged, and `cargo semver-checks` against `v1.0.0` finds no
public-API break. The JSON anatomy only grows: every `catch --format json` row
now carries an `at` field (`null` when the input has no timestamp), so a
caller that rejects unknown fields must accept it; no field is removed or
renamed. What a caller can observe: `catch` accepts
a second input dialect, its JSON rows carry `at`, `catch::catch_dated` sits
beside `catch::catch`, the runner stubs
`apply` writes and the stale-plan errors it gives say what to do next, and the
`x86_64-darwin` dev shell evaluates.

### Added

- `catch` reads a `chert export` JSONL. The dialect is sniffed from the first
  non-empty line, not chosen by a flag. Only `user-prompt-submit` rows count as
  evidence, and each candidate's `src` is the row's `ref` and its `at` is the
  row's `ts` in seconds. A prompt with no `ref` is dropped, because it has no
  evidence to point back at. In `catch --format json` a row's `at` is `null`
  for a transcript, which carries no timestamp (V52, T65).
- `catch::catch_dated` returns a `#[non_exhaustive]` `catch::Dated`: the same
  `Report` that `catch::catch` returns, plus each caught row's `at`. The
  timestamp sits beside `Caught`, not in it, so code that builds a `Caught`
  with a struct literal still compiles.

### Fixed

- The ready-to-copy `docs/set-and-setting/hk.pkl` fragment opened with `///`
  doc comments. Pasted into a host's `steps` object, as `docs/INTEGRATION.md`
  says to, they stopped hk loading the host's whole gate. They are `//` now,
  and the gate refuses `///` in that fragment.
- `rekall apply` no longer writes a rule runner that is only a bare `exit 1`.
  Each runner stub carries a commented example for its class -- `M1` a
  deterministic check, `M2` one human-set parameter, `M3` a detector that
  advises with `exit 0` -- and each skill a matching example for `S1`-`S3`.
  The examples are inert, so a stub still fails until someone writes the
  check (T47, V42).
- Every reason `rekall apply` gives for refusing a stale plan now names the
  fix, ``Re-run `rekall plan` ``. A plan written in another build's format used
  to report only the format mismatch.
- The `x86_64-darwin` dev shell evaluates. `microlith` has no package for that
  system, so the shell builds `mth` from the pinned `microlith` source there
  instead of failing evaluation, which would have failed every commit and push
  at the `runners` presence gate (V26). `sherd` does list the system, so its
  federation checks run. CI now builds `x86_64-darwin` on `macos-15-intel`, and
  the `eval-x86_64-darwin` job checks the package and the dev shell with
  `nix eval`.

## [1.0.0] — 2026-10-25

**The contract rung, and the first tag since 0.4.0.** The number was decided on
2026-10-01 and then sat in `Cargo.toml` untagged, so every consumer pinning a
tag was still on `v0.4.0` -- and `v0.4.0` does not evaluate on
`x86_64-darwin`. This entry is dated by the tag, not by the decision.

### Changed

- The public `trigger::Situation` gained the `cwd` field used by `recall` and
  is now `#[non_exhaustive]`. Callers that construct `Situation` values must
  add `..` to their struct literals (or use `Situation::default()`), and may
  not rely on the set of fields staying fixed. This breaking API change ships
  in 1.0.0.
- The package evaluates on `x86_64-darwin`. The flake always listed it, but
  the package build needs `itok`, and the `itok` rev pinned at `v0.4.0` (and
  until now on `main`) had no `x86_64-darwin` package, so evaluation stopped
  with "attribute 'x86_64-darwin' missing". The pin now names an `itok` that
  lists all four systems. CI has no `x86_64-darwin` runner, so this is checked
  with `nix eval .#packages.x86_64-darwin.default.drvPath`, not with a build.
  The `x86_64-darwin` dev shell still does not evaluate, because its
  `microlith` input has the same gap; that is the gate's toolchain, not what a
  consumer installs.
- `rekall recall` says what a match buys rather than only that it matched: a
  matched `S` says its payload is injected, a matched `M` says the rule runs
  there and speaks only if it fails. The verdict column is unchanged (B28,
  V70).
- `rekall plan` and `rekall apply` say when an extraction would leave a file
  holding only a heading and a pointer, at `plan` and again at `apply` before
  the consent prompt. The note is computed per file from the whole corpus; the
  file is still left in place (B29, V71).

### Added

- Ready-to-copy `set-and-setting` gate fragments for lefthook and `hk`, in
  `docs/set-and-setting/`, both running the same pinned `rekall check`. The
  repository gate checks both fragments and the example corpus pin, so the
  snippet cannot drift from what was tested (T20).

### Fixed

- `rekall scan <path>` answered `unknown flag`. Section I has documented
  `rekall scan [<path>...]` since commit one, and the argument parser had no
  path field. A positional is now a filter over what `rekall.toml` already
  reaches, never a second root, and a path the corpus never reached is a usage
  error rather than an empty table (B27, V69).

## [0.4.0] — 2026-09-06

**The handover rung, and the first version on crates.io.** `rekall issue`
moves a proven extraction to the registry that tends it with no window where
the rule is enforced by nothing, and `check` refuses a skill nothing can load.
The repository went public the same day, so the two reasons an rc published
nothing -- a `repository` URL pointing nowhere, and a registry that cannot
delete -- are down to one, and that one argues for spending the number on a
rung rather than on a candidate.

**The rc did its job.** The 0.4.0-rc.1 entry below closes by naming what to
exercise, in the order the defects were found: `log --dead` against a corpus
that already has extractions, then `check` on a checkout where `rekall hook`
is not wired. Both were run against a fresh corpus, and both were where the
first two of these came from.

### Fixed

- `rekall log --dead` reported "the fire counter has never been written" in
  the same output as a row reading `fires=1`. `ledger::save` folds the fire
  journal into the rows and unlinks it, so the first `apply`, `revert`,
  `issue` or `catch` after a fire erased the only witness the report was
  reading — and the measurement that exists to end a rule went blind on a
  ledger holding the counts it was denying. It now reads the folded rows as
  well as the journal (B22, V65).
- An unclaimed `SKILL.md` under `.rekall/skills/` passed the gate silent while
  an unclaimed `.sh` one directory over was refused: the orphan sweep listed
  the rules directory and the publish directory, and not the skills directory
  `apply` actually writes. Every half-finished revert of a situational
  extraction was invisible, and invisible always on a host with no
  `.claude/skills/` at all (B23, V66).
- `rekall show <id>` answered "no statement matches" and exited 2 for every
  extracted id. Section I has promised "one statement OR ARTIFACT in full ...
  artifact path and fire count if extracted" since commit one, and the module
  only ever read the corpus. It now falls back to the ledger, printing the
  artifact and the fire count beside the usual anatomy. The class is
  re-derived from the kept text, and where that disagrees with the label the
  extraction was made under, both are printed (B24, V67).

### Changed

- Section I named three flags the CLI has never accepted — `plan --to`,
  `apply --to` and `catch --agent`, each `unknown flag` at exit 2. Two were
  superseded by `issue` and one by dialect sniffing. The law now states the
  decision and what it rejected, rather than a surface that moved without it
  (B25).
- `readme-counts` gates the README's gate-step sentence, not only its badge.
  The prose said 21 and 27 against a real 25 and 31 while the generated badge
  above it was correct. `hk.pkl` joined that step's glob, because adding a
  step changes the number and the file stating it would otherwise never wake.

### Documentation

- The `Status` section and `Cargo.toml` claim the rung rather than a
  candidate, and the install block names `cargo install rekall` -- true from
  the moment this version is uploaded, which is the only moment anybody
  reads the copy inside the tarball.

- The worked example's "Finishing the extraction" filled the trigger and the
  runner and then showed `check` silent at 0. Run as written it exits 1 with
  `undelivered`: the guard that turns the host's own loading off landed after
  that section was written. Wiring `rekall hook` is now shown as the third
  step it is, verified against the gate in the form printed.
- The third `hook` example — the `.env` rule firing on a `git commit` — was
  unreachable from the state the walkthrough builds, and the `recall` output
  three blocks above says so in those words. It is a sentence stating the
  condition now, rather than an example quietly assuming it.
- Nineteen node specs lose the template line telling the reader to delete it.
  The manifest ships `SPEC.md` deliberately, as records worth reading.

## [0.4.0-rc.1] — 2026-09-05

**A release candidate, for testing before the rung is claimed.** Nothing is
published to crates.io from an rc: `Cargo.toml`'s `repository` still points at
a repository that does not exist yet, and crates.io versions can be yanked but
never deleted. This is a tag to install from and run against real corpora.

Numbered `0.4.0-rc.1` and not `0.3.0-rc.1`, because `0.3.0` is already an
earned rung above and SemVer sorts a pre-release BEFORE its own version — an
rc named for `0.3.0` would ship as older than the thing it was testing.

**The tag was cut once, tested, and re-cut.** The first attempt could not be
built by `nix build .#default` — the install path the README and CI both name
— so it was not a candidate anyone could install. Two defects, both found by
testing the candidate rather than by reading it, and both fixed here:

### Fixed

- `nix build .#default` now succeeds. It never had, and `ci.yml` runs it, so
  CI was going to be red on the public repository's first push — unnoticed
  because that repository does not exist, so the workflow has never executed
  once. Five of the eleven sandbox failures were `itok` missing from
  `nativeCheckInputs`: V8 delegates every token count to the sibling, which
  makes it a dependency of the suite rather than a convenience of the dev
  shell.
- The runner's bound is **wall-clock**, and `docs/INTEGRATION.md` said CPU
  time. V38's fix for B5 made the bound configurable and never changed what
  it measures, so the page described a repair nobody performed while B5 went
  on recurring behind it. Six runner tests were racing that bound under
  ordinary test parallelism; they now use a generous one and say why.

Verified end to end: `./result/bin/rekall` from the nix build reports
`0.4.0-rc.1` and runs `init`, `scan`, `plan`, `apply`, `check` and
`log --dead` against a fresh corpus.

What to exercise, in the order the defects were found: point it at a corpus
that already has extractions and run `rekall log --dead`, then `rekall check`
on a checkout where `rekall hook` is not wired, then `rekall issue --to` a
scratch directory and see whether the local copy stays live.

## [0.3.0] — 2026-09-05

**The second-intake rung.** Every verb the spec names now does its job; there
is no longer one that reports itself unimplemented.

### Added

- `rekall catch [<session>]` — reads a JSONL transcript and proposes what a
  human stated as a rule mid-session. A violation is a **user** turn the
  classifier does not call `U`; the assistant's own text is not evidence,
  because a model restating the rule it just broke would mint a candidate out
  of its own apology. Candidates go to the ledger, never to the corpus, and
  promotion still runs through `plan` then `apply`.
- Unreadable transcript lines are **skipped and counted**, and the count is
  printed even when it is zero. "Few candidates" and "few violations" are the
  same output otherwise.
- `cargo-deny` in the gate: `bans`, `licenses` and `sources` on commit, and
  `advisories` — the one step in the whole gate that touches the network — on
  push only.
- A relative-link check (`lychee --offline`) across every tracked file, not
  only markdown.
- `.crate-files`, recording what the published tarball ships, with a gate step
  that fails on any change to it.
- `release.toml` and `AGENTS.md`.
- `tests/cli.rs` — twelve tests over the built binary, pinning the exit codes
  and the JSON anatomy that a unit test cannot observe.

### Fixed

- The `.crate` shipped a generated skill from `.claude/skills/` while
  excluding the `.rekall/` ledger that records it — an orphan artifact, the
  exact state `check` exits 1 on, inside the tarball of the tool that refuses
  it. `cargo package` was green throughout, because a tarball with the wrong
  files in it still builds.
- `typos --write-changes` renamed **HashiCorp** to "HashCorp" inside the
  third-party trademark notices and committed the result. The word list now
  carries the proper noun; the underlying shape — a gate step that rewrites
  rather than reports — is recorded as a spec matter.
- `V44` shipped wrong for one commit: it scoped a transcript violation to the
  mood signals, which are half a directive by construction, so `catch` missed
  both "never X" and "always X" — the two forms a correction actually takes.
  Measured, recorded as `§B8`, and corrected to the class. (`§B8`)

### Changed

- Documentation caught up with the code: the `docs/` set the rest of the fleet
  carries — code of conduct, contributing, security policy, third-party
  notices, integration, LLM disclaimer — plus a README worked example that is
  real command output rather than an illustration.
- `resolve` moved out of `src/cli.rs` into `src/cli/resolve.rs` when the
  module-size gate fired at 502 lines. Dispatch and resolution are different
  jobs and the seam was already there.
- Two gate wirings were removed from `INTEGRATION.md` because nobody had run
  them. What remains is `hk` and a plain git hook, both exercised.

## [0.2.0] — 2026-09-05

**The working rung.** Every verb but `catch` does its job end to end, and the
loop closes on this repository's own `CLAUDE.md` as consumer #0.

### Added

- `init` — detects corpus roots and writes `rekall.toml`, refusing to clobber
  an existing one without `--force`. User roots are named in the output and
  deliberately left out of the tracked project file.
- `scan` — one row per statement: id, source span, tokens, class, sharpness,
  signals. Deterministic and report-only.
- `show` — one statement in full, with every signal that fired and its weight.
- `plan` — the extraction diff, with the net token result named *before* the
  move. `--out` makes it a reviewable artifact; `apply` refuses a stale one.
- `apply` — writes the artifact, deletes the source span, leaves a pointer.
  Confirms on a tty and demands `--auto-approve` off it.
- `check` — the gate. Exits 1 on a rule with no runner, a skill with no trigger
  or no do-not-fire clause, an orphan artifact, or a span that should have gone.
- `recall` and `hook` — one matcher behind two front doors, with the trigger
  format as fenced `rekall` TOML blocks.
- `log` and `log --dead` — the ledger, fire counts, and what has never fired.
- `revert` — reverses one extraction verbatim from the ledger.
- `itok` delegation for every token column. This project does not write a
  second counter.
- Classification by weighted signals with a deadband, including mood signals
  (imperative, absolute quantifier, `, not ` contrast) scoped to list items.
- `[triggers].runner_timeout_ms`, defaulting to 2000.

### Fixed

- Runners were bounded by wall-clock rather than CPU time, so under contention
  a rule costing milliseconds was killed. Two of three full test runs failed
  while the same tests passed alone in one to two seconds — meaning every
  green gate for that stretch rested on a suite failing two runs in three.
  (`§B5`)
- `apply` prefixed only the first line of a quoted statement, so every wrapped
  bullet put prose into a shell script as code. 509 tests were green; every
  fixture was one line, and the defect appeared on the first statement a human
  actually wrote. (`§B6`)
- `hook` built the situation text from `prompt` alone, so a `word` trigger
  could never match a tool call — the only event `hook` runs on. `recall` said
  the skill would load and `hook` said nothing loads, on the same payload.
  (`§B7`)
- `log` reported gross statement tokens as reclaimed while `apply` wrote a
  pointer back into the same file, so two real extractions each made the corpus
  bigger and the column said smaller. `log` now reports the net, and `plan`
  names it before the move. (`§B3`)
- `recall` and `hook` reported a generated mechanical artifact as "trigger
  could not be read". A missing block is gate-only, which is legal. (`§B4`)
- The token scratch directory was named by PID alone, so concurrent counts in
  one process deleted each other's files mid-count — visible only under load.
  (`§B1`)
- A gate message wrote its own advice in backticks inside a double-quoted shell
  string, so the shell executed it and printed `command not found` where the
  advice should have been. (`§B2`)

### Changed

- The pointer left behind shrank to `<!-- rekall <id> -->`, and `revert`
  locates by id rather than by artifact path.
- `cli.rs` split per verb, with a module-size limit and a runner enforcing it.

## [0.1.0] — 2026-08-21

**The scaffold rung.** The crate builds reproducibly on every supported
platform and the gate runs. No verb does its job yet — each is recognized and
reports that it is unimplemented, which is deliberately not the same as being
unknown.

### Added

- Root `flake.nix` covering all four supported systems, `Cargo.toml` with its
  own lints from commit one, vendored `hk.pkl` schema, MIT licence, the ASCII
  gate, and `mth` checking this crate's own spec.
- `.context-limits` with a ceiling per path and a runner enforcing it.
- A clippy deny list with no allow-list and no lint-debt file — affordable
  exactly once, at zero lines of code.

[1.1.0]: #110--2026-11-10
[1.0.0]: #100--2026-10-25
[0.4.0]: #040--2026-09-06
[0.4.0-rc.1]: #040-rc1--2026-09-05
[0.3.0]: #030--2026-09-05
[0.2.0]: #020--2026-09-05
[0.1.0]: #010--2026-08-21
