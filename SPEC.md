# SPEC -- rekall

Self-contained spec. `rekall` develops inside a larger workspace but is designed to leave it standalone. It carries its own law: no load-bearing reference outside this directory (V14). Lineage (`itok` - `microlith`) is SEE-ALSO, cited as evidence, never as authority. Both are PUBLIC ∴ an outside reader can CHECK a §R row. A row an outsider cannot check is marked `internal` & carries no name (V21).

## §G GOAL

Turn always-on agent prose into TANGIBLES: mine agent memory & `CLAUDE.md`-class corpora for statements that are MECHANICAL (become a CPU rule with a runner) or SITUATIONAL (become a skill with a trigger), extract them, and GATE that the extraction stayed honest.

MOTIVATING SHAPE: a rule a model must REMEMBER is already lost. Prose stated at turn 3 competes with everything after it, dies at compaction, and costs window on every turn it does NOT fire. A rule that arrives at its trigger point uninvited costs nothing until it matters.

CAPABILITY ⊥ MEMORY ∴ a stronger model is ⊥ the fix: the rule left the WINDOW, it was ⊥ too hard to apply. & the second cost outlives the first -- rationale decays, ∴ nobody dares DELETE & the file only grows (R13). `--dead` (`src:V11`) answers that with a MEASUREMENT, ⊥ with nerve: a rule that never fired is one you can drop & PROVE you could.

## §F FEDERATION

dir|owns|⊥owns|tokens
src|the CRATE, federated one node per module: what each verb & each subsystem ! hold true|the crate-wide law, which stays HERE ∵ it is what every node INHERITS|-

## §N NAV

rel|path|lens
up|-|-
self|.|-

## §C CONSTRAINTS

- Rust, edition **2024**, MSRV **1.95** = the FLEET PIN, ⊥ a local choice: `nixpkgs-lock` pins `nixos-26.05` for every repo in the fleet (R8) ∴ CONFORM -- a crate that picks its own floor is a crate whose `nix build` reproduces only on its author's box. `itok` & `microlith` both declare 1.95, AGREEING with the pin ⊥ setting it. MEASURE here regardless: a declared floor MIRRORS the pin until a build PROVES it ∴ this crate proves its own IN THE GATE.
- ONE bin `rekall`; CRATE `rekall`; REPO `rekall`. MIT.
- NAME: repo = crate = theme = invocation, ONE word, ⊥ a short form ∴ nothing here is an exception to record. 6 chars is the `cargo`/`docker` rung; an `rkl` abbreviation would buy nothing & cost muscle memory. Theme = Total Recall's memory-implant company, named ∵ the job is memory NOBODY has to hold. THREE names were REJECTED & each reason is load-bearing, stated ONCE in the row that measured it: `tr` SHADOWS a POSIX bin (R1) · `total-recall` TAKEN (R2) · `outception` renames what Inception already calls extraction (R10).
- CPU-ONLY, WHOLE CRATE -- ⊥ a "core" qualifier, ∵ a qualifier is where an exception later hides. ∀ verb deterministic & offline; ⊥ NETWORK, ⊥ MODEL, ⊥ INFERENCE, at ANY flag ∴ ⊥ an opt-in inference tier (V5). THREE reasons, each SUFFICIENT ALONE: `check` is the GATE ∴ it ! run with no key & no network (`src:V6`) · the corpus is PRIVATE -- agent memory & `CLAUDE.md` hold user facts ∴ ⊥ a byte egresses (V15) · a DETERMINISTIC classifier IS the product (V10), & a model tier makes a class depend on a remote's uptime.
- ASCII-only Rust source (Trojan-Source, LLM-friendliness). SPEC symbols are FORMAT, ⊥ source.
- ONE config file `rekall.toml` from commit one. `itok` grew four dotfiles then began migrating back to unified (R6) -- start where it landed.
- Token accounting is `itok`'s, TOKENIZER-backed ∴ counts are MEASURED & deterministic, ⊥ estimated by a model & ⊥ a char/4 heuristic. ⊥ reimplemented here (V8).
- `SPEC.md` FORMAT owned by `microlith`, enforced by `mth` in the gate.
- Zero host-project internals ∴ extraction of THIS crate is a move.
- PLATFORMS = `nixpkgs-lock`'s `supportedSystems`, ALL FOUR: `aarch64-darwin` · `x86_64-darwin` · `x86_64-linux` · `aarch64-linux` (R12). SUPPORT & CI COVERAGE are ⊥ the same set: GitHub offers ⊥ a free x86_64 macOS runner ∴ CI builds THREE & `x86_64-darwin` is SUPPORTED-BUT-UNBUILT. NAME that gap in CI output & in the README: the SKIP is legal, the SILENCE is ⊥ (V26).
- `.envrc` = `use flake`, `.direnv/` gitignored. `flake.nix` at the repo ROOT, ⊥ a subdirectory: a flake's source root is its OWN dir ∴ a nested one cannot SEE `Cargo.toml`/`src/` & cannot offer a real package. ENTERING the shell IS the toolchain CI uses (V23) ∴ "works on my box" & "passes CI" stop being two questions.
- A spec COUNT is rows, not distinct ids; every node numbers its own (`V64`, `B27` repeat). A bug lives in its owning node, ⊥ copied up.
- The dev shell puts `mth` & `rekall` on PATH via cargo-run shims ∴ the gate's own tools need ⊥ a global install, & this crate checks its OWN spec & its OWN corpus (T19, consumer #0). A tool absent from PATH FAILS the gate (V26).
- Gate = `hk` (`hk.pkl`), ONE definition, local & CI (V23). Coverage floor RATCHETS (V27).
- GATE SET, tiered by COST. COMMIT: `cargo fmt --check` · `cargo clippy --all-targets -- -D warnings` · `cargo test` · `mth fmt --check` · `mth check --records` · ASCII gate · the `.context-limits` runner (V22). PUSH: coverage · doctest · rustdoc · `--no-default-features` · `cargo package`. A ~60s COMMIT step is learned bypassed, & a bypassed hook is worse than none.
- `-D warnings` goes AFTER `--`, ⊥ in `RUSTFLAGS`: RUSTFLAGS reaches PATH DEPS, & `itok` is one (V8) ∴ a sibling's stray warning would redden THIS gate for code this crate ⊥ owns.
- ⊥ a lint-debt file & ⊥ an allow-list: this crate starts at ZERO code ∴ `-D warnings` runs CLEAN from commit one. An allow added later NAMES what it exempts & why -- an exemption is ⊥ a suppression.

## §I INTERFACES

- `rekall init` -- `--format human|json` · `--force`. THE COLD START. DETECT corpus roots (memory dir · `CLAUDE.md` · `AGENTS.md` · skill dirs) & write `rekall.toml`. Names every file before writing; ⊥ overwrites an existing config without `--force`. ⊥ this verb, first contact is `scan` failing on a config nothing ever wrote. The PROJECT file gets PROJECT roots ONLY (`src:V36`): a USER root is NAMED in output & left OUT of the tracked file.
- `rekall scan [<path>...]` -- `--format human|json` · `--class M|S|U` · `--sharpness 1|2|3` · `--top N` · `--sources` · `-C <dir>`. Inventory the corpus: one row per STATEMENT -- `id` · `src` (`file:line-line`) · `tokens` · `class` · `sharpness` · `signals`. A rekall POINTER is STRUCTURE, ⊥ a statement -- it is this tool's OWN mark, & scanning it feeds the output back in as input: phantom `U` rows that inflate the very rate `init` DIAGNOSES (`src:T46`), & an id that MOVES as a neighbour is extracted, ∴ two adjacent pointers merge into one. Its token COST is still counted where it belongs, in V39's net. Deterministic, report-only. THE CPU CORE.
- ID = `<hash>` -- the first 7 hex of a digest over the statement's NORMALIZED text, scoped by source PATH. A second identical statement in one file takes `<hash>.2`, `.3`. Input accepts any unambiguous PREFIX & a shorter one that matches two ids is a USAGE error, ⊥ a coin toss. STABLE means: an edit ELSEWHERE in the file ⊥ moves this id -- which is what `file:line` fails & why `src:V13` rules it out. Editing THE STATEMENT ITSELF changes its id, & that is CORRECT: a reworded rule is a new CLAIM & ! be reclassified, ⊥ silently inherit a verdict passed on different words. Deterministic, offline, STATELESS ∴ `scan` stays report-only (V7) -- an id assigned at first sight would have to be PERSISTED, & then scanning would mutate.
- CLASS × SHARPNESS. Class = `M`|`S`|`U`, R7's vocabulary UNCHANGED. Sharpness = `1`|`2`|`3`, printed joined ∴ `M2`. Sharpness is a property of the STATEMENT, ⊥ of the classifier: how sharp a runner or trigger the statement ADMITS, ⊥ how confident the classifier FEELS. `M1` runner deterministic, ⊥ judgment · `M2` runner needs ONE human-set parameter · `M3` runner DETECTS, ⊥ resolves. `S1` trigger EXACT (tool · path · extension) · `S2` trigger a signal-matchable CLASS of situations · `S3` trigger SEMANTIC ∴ only a model notices it. `U` carries ⊥ sharpness -- absence of a class has no ladder. Both ladders run SHARP -> FUZZY ∴ the digit PREDICTS fire rate & the `3` rows are where `--dead` (`src:V11`) comes from. ⊥ a third word (R7): `M`/`S` stand, the digit is a DEGREE. `--class M` matches ∀ `M*`; `--sharpness` filters across classes. JSON carries `class` · `sharpness` · `label` as SEPARATE fields ∴ an agent ⊥ string-surgery `M2` (`src:V17`).
- `rekall show <id>` -- `--format human|json`. ONE statement or artifact in FULL: source span · ORIGINAL TEXT · class × sharpness · EVERY signal that fired & its weight · artifact path & FIRE count if extracted. Report-only. `scan` truncates to a row ∴ `show` is where a class is ARGUED with (V10: a class is a claim, & a claim ! be inspectable).
- `rekall plan <id>...` -- `--format human|json` · `--out FILE`. The DIFF of an extraction: per statement, the source span to DELETE, the artifact to WRITE, the wiring to ADD. Report-only, writes ⊥ except the plan file itself. `--out` makes the plan an ARTIFACT ∴ reviewable, diffable, committable before a byte of corpus moves. A STEP carries an optional `runner` NAMING an existing gate step ∴ the wiring becomes a MOVE (`src:V41`).
- `rekall apply <id>... | <PLAN>` -- `--format human|json` · `--auto-approve`. EXECUTE. ⊥ a `--to`: the artifact lands in the CANONICAL store & TRAVELS by `issue` (`src/issue:V54`) ∴ a second destination here would be two ways to place one file. `M` -> script + runner wiring. `S` -> skill file + trigger. Deletes the source span & leaves a pointer (`src:V1`). Names EVERY file touched. The ONLY mutating verb besides `catch`/`revert`. Given a PLAN it re-checks the corpus FINGERPRINT first & REFUSES a stale plan (`src:V19`). Confirms on a tty; off-tty demands `--auto-approve` (`src:V20`).
- `rekall check` -- `--format human|json`. THE GATE. ∀ extracted `M` ! has a runner (`src:V2`) · ∀ `S` ! has a trigger (`src:V3`) & a ⊥-fire clause (`src:V4`) · ⊥ orphan artifact · ⊥ source span still present. Exit 1 on drift. CPU-only ∴ runs in `hk` & CI with no key & no network (`src:V6`).
- `rekall recall <situation>` -- `--format human|json` · `--tool X` · `--path P` · `--cwd D`. Which situational skills ! load HERE. Deterministic matcher, report-only. This is the reload rule `src:V3` demands. SAME matcher as `hook` (`src:V18`).
- TRIGGER FORMAT. `## Fires when` & `## Does NOT fire when` each carry a FENCED `rekall` block in TOML -- §C's ONE format & ONE parser, ⊥ a third grammar for three keys. Keys: `tool` (exact names) · `path` (globs) · `word` (literals vs the situation text). Within a key ANY value matches; across keys ALL PRESENT keys ! match. ⊥-fire takes the SAME keys & WINS (`src:V29`). `S1` admits `tool`/`path`, `S2` `word`, `S3` an EMPTY block (`src:V29`).
- `rekall hook` -- harness hook JSON on stdin -> decision JSON on stdout. ADAPTER shape: no daemon, no interception, ⊥ in the request path. Signals in JSON, ⊥ via exit code. INJECTS `S` skills & fires the `M` rules that carry a trigger, at the TRIGGER point (`src:V37`). SAME matcher as `recall` (`src:V18`) ∴ what `recall` PRINTS is what `hook` DECIDES. COUNTS the fire (`src:V11`) & that counter is the ONLY thing it writes (`src:V34`).
- `rekall log` -- `--format human|json` · `--dead` · `--since D`. READS the ledger. Per artifact: source span · original text · artifact path · FIRE count · tokens reclaimed. `--dead` = never fired (`src:V11`). VERB is `log`, STORE is the ledger -- the store is a ledger & is called one everywhere it is described.
- `rekall catch [<session>]` -- `--format human|json`. ⊥ an `--agent`: a transcript DECLARES its own dialect ∴ `catch` SNIFFS per file (`src/catch:V52`), ⊥ the caller's word. Second intake: a VIOLATION in a transcript -> candidate statement, classed like any other. A VIOLATION is a USER turn the classifier calls a RULE, ⊥ `U` (`src:V44`) ∴ the assistant's own text is ⊥ evidence. Report-only FOR THE CORPUS: it writes CANDIDATE rows to the LEDGER (`src:V45`) & touches ⊥ a source file, ⊥ an artifact. Promotion goes through `plan` then `apply`. `<session>` is a JSONL transcript, unknown fields IGNORED & unreadable lines SKIPPED-&-COUNTED (`src:V46`); ABSENT, it is the newest under the configured root. A transcript is EPHEMERAL ∴ a violation seen at turn 200 is gone tomorrow unless the candidate outlives the session that produced it -- which is the whole reason this verb exists.
- `rekall revert <id>` -- `--format human|json` · `--auto-approve`. Reverse one extraction from the ledger, verbatim (`src:V9`). MUTATES ∴ confirms like `apply` (`src:V20`).
- `rekall issue <id>... --to <dir>` -- `--format human|json` · `--auto-approve`. ISSUE an extraction where a loop TENDS it: a PORTABLE `SKILL.md` at a path the caller NAMES. LOCAL WRITE ONLY -- ⊥ a remote, ⊥ a `--push` (V5, V15). Knows ⊥ a destination's layout ∴ the registry ADOPTS what it is given. MUTATES ∴ CONFIRMS before it writes, as `apply` does.
- Config: `rekall.toml` -- `[sources]` corpus roots & globs · `[signals]` classifier weights · `[triggers]` matcher defaults & the runner TIMEOUT (`src:B5`) · `[budget]` ceilings.
- CONFIG SCOPE: TWO files, ONE format, ONE parser ∴ ⊥ the sprawl R6 records (that was four files & four grammars). PROJECT `./rekall.toml`, found by walking UP from cwd to the repo root; USER `~/.config/rekall/rekall.toml`. Merge is PER KEY & project WINS -- except `[sources]` roots, which UNION. That exception is the whole reason two scopes exist: the corpus SPANS them (per-user memory dir & `~/.claude/CLAUDE.md`; per-project `./CLAUDE.md` & `./AGENTS.md`) ∴ letting a project file REPLACE the roots would silently stop scanning the user's memory -- the largest half of the corpus, gone with no error. `init` writes the PROJECT file & names which scope each root came from.
- Exit: 0 ok · 1 drift/violation · 2 usage. ⊥ a network code ∵ ⊥ a network path.

## §R RESEARCH

id|topic|finding|src
R1|name `tr`|TAKEN crates.io v0.1.11 (i18n) AND `tr` = POSIX coreutils ∴ bin would SHADOW it -- ⊥ regardless of registry|crates.io/api/v1/crates/tr
R2|name `total-recall`|TAKEN crates.io v0.3.0, GUI to-do app ∴ crate name unavailable|crates.io/api/v1/crates/total-recall
R3|name `rekall`|FREE on crates.io @ 2026-08-21 ∴ repo · crate · bin collapse to ONE word, no bend to document|crates.io/api/v1/crates/rekall
R4|context ceiling|RE-MEASURED 2026-08-24 on Apple M4 10-core 16GB, `itok estimate --bpe` (o200k): `itok` @ `f6b6b72` = 163,256 tok spec+code, & THIS crate = 136,279 ∴ BOTH overflow a 131,072 window -- including the tool whose PURPOSE is context economy. The 2026-08-21 figures (136,811, & 102,529 WORKING) came from an UNNAMED M-series 24GB box ∴ SUPERSEDED ⊥ back-filled: a token count is box-INDEPENDENT, but the WORKING half was never re-derivable (V31). T19's first slice reclaimed NET 35 tok of a 469-tok corpus|MEASURED, internal

R5|conditional load|~50% of a repo never loads for impl work; conditional slicing brings one node to ~6% of the whole ∴ trigger-gated load is MEASURED, ⊥ hoped|MEASURED, internal
R6|config sprawl|`itok` main carries FOUR dotfiles LIVE -- `.context-limits` · `.context-models` · `.context-policy` · `.context-hosts` ∴ the sprawl is the SHIPPED state, ⊥ a near miss. A unification to `itok.toml` (project root wins, `~/.config` the fallback) exists on an UNLANDED branch ∴ EVIDENCE OF INTENT, ⊥ of outcome. Unify from commit one & pay ⊥ the migration|github.com/pr0d1r2/itok SPEC.md @ main
R7|class taxonomy|`mth check` already ranks each direction `Mechanical` \| `Judgment` -- the SAME 2-class split this crate needs ∴ reuse the vocabulary, ⊥ invent a third word|github.com/pr0d1r2/microlith SPEC.md §I @ main
R8|MSRV|1.95 is fleet LAW, ⊥ this crate's preference. RE-READ 2026-09-07: there is NO single fleet REV -- 4 consumers lock `nixpkgs-lock` 4 ways (3 nixpkgs) & THIS crate holds `e70af6e`, ⊥ the `3677ad2` named here, which was ONE tree read as the fleet's. SUPERSEDED ⊥ back-filled (R4). What holds fleet-wide is AGREEMENT: all 4 declare `rust-version = "1.95"`|4 `flake.lock` read 2026-09-07; github.com/pr0d1r2/nixpkgs-lock flake.nix @ 3677ad2
R9|adapter shape|`itok guard` = hook JSON stdin -> decision JSON stdout, opt-in, ⊥ in request path ∴ proven shape, copy it|github.com/pr0d1r2/itok SPEC.md §V @ main
R10|name `outception`|FREE, but Inception's OWN word for the inverse of inception is EXTRACTION ∴ the coinage names an already-named thing; `extraction` also free but a generic-noun squat|the film's vocabulary
R12|platforms|`nixpkgs-lock` -- the fleet PIN repo, ∴ the authority -- declares `supportedSystems` = `aarch64-darwin` · `x86_64-darwin` · `x86_64-linux` · `aarch64-linux`. Consumers `itok` & `microlith` each declare that list MINUS `x86_64-darwin` ∴ the 4 are SUPPORT & the 3 are what GitHub CI can BUILD, ⊥ two disagreeing support claims. Read a consumer as authority & you conclude Intel-mac is unsupported -- it is UNBUILT|github.com/pr0d1r2/nixpkgs-lock flake.nix @ main
R13|instruction growth|MEASURED over 247,694 instruction lifetimes in 1,867 repos: agent instruction files grow +226% across their life at +4.9 net instructions/commit, & the deletion hazard FALLS with age (-0.032/commit) ∴ an old rule is never removed. A wholesale rewrite dropping ~40% is followed by FASTER regrowth (+4.9%/commit vs +4.1%) ∴ manual pruning is ⊥ a fix. "Catastrophic remembering" = the RATIONALE is lost ∴ deletion is UNSAFE, ⊥ merely unpleasant|alphaxiv.org/abs/2608.11095
R14|dev boxes|TWO boxes, ~5x apart: timings @ 2026-08-22 ran on Apple M4 10-core 16GB; the BUILD box is M1 Pro 8-core 32GB. CONSEQUENCE: one `itok` spawn per statement = 57ms fast ∴ 11s / 200 statements, but ~57s slow -- past §C's bypass threshold -- while ONE batched call = 74ms. The RATIO decides, ⊥ either absolute ∴ ∀ timing ! name its box (V31)|MEASURED, internal
R15|classifier mood gap|MEASURED on consumer #0 (`CLAUDE.md` @ `867a0c4`, Apple M4 10-core 16GB, 2026-08-24): `scan` = 17 statements, 9 `U` (53%), incl. the 3 gate bullets whose runners are ALREADY in `hk.pkl` (V26·V27·V28) ∴ a modal-only DIRECTIVE vocabulary reads ⊥ a bare imperative & ⊥ a declarative absolute. MOOD signals SCOPED to list items take `U` 9 -> 2, & the 2 left are the 2 prose PARAGRAPHS ∴ correctly `U`; UNSCOPED, one of those paragraphs classes `M`. A deterministic COUNT ∴ the box is named for V31, ⊥ ∵ it moves the figure|MEASURED, internal
R16|Codex transcript shape|MEASURED 2026-09-05, 20 rollouts, `codex-cli` 0.144.4, `originator` = `codex_exec` on a Linux box running unattended. A turn is `{type:response_item, payload:{type:message, role, content:[{type,text}]}}`. Roles COUNTED: `user` 40 · `developer` 20, exactly one per file & 4.4k chars, the injected `AGENTS.md` · `assistant` 95. The only public writeup calls `developer` the human ∴ it is WRONG, & building on it would have mined the rules file instead of the corrections (`catch:V51`). TWO LIMITS on this row: the box may run an OLD codex, & upstream is known to carry several session formats ∴ this is ONE version's shape, ⊥ the format's; & `codex_exec` means those `user` turns are a LOOP's prompts, ⊥ a human's corrections, so the row is evidence about SHAPE & ⊥ about what people correct. A rollout NAMES its writer in `session_meta.payload.cli_version` ∴ a future mismatch is DETECTABLE rather than silent, which is the cheap follow-up. Field paths, role names & char counts only; ⊥ a byte of message content was read (V15)|MEASURED, internal
R17|host skill discovery|Claude Code reads `SKILL.md` from `.claude/skills/<name>/` & the personal, enterprise & plugin copies; there is ⊥ a setting for a CUSTOM path -- `--add-dir` still looks for `.claude/skills/` INSIDE what it is given. A `<skill-name>` entry MAY be a SYMLINK: the docs say it follows the link, reads the target, & loads the skill ONCE where two locations reach the same target ∴ publishing by link is SUPPORTED, ⊥ a trick|https://code.claude.com/docs/en/skills

## §V INVARIANTS

V5: CPU-ONLY, ∀ verb, ⊥ exception. Deterministic & offline everywhere. ⊥ model, ⊥ network, ⊥ inference tier at ANY opt-in. An opt-in that CAN fire is a path that WILL fire, & then the classifier's floor is a remote model's uptime. If inference is EVER wanted it is a SEPARATE consumer reading `scan --format json`, ⊥ a tier inside this crate (V8).
V7: report-only DEFAULT. Only `apply` · `catch` -> ledger · `revert` touch the CORPUS or the LEDGER, & each NAMES every file touched before writing. `init` writes ONE file & only its OWN (`rekall.toml`), refusing an existing one without `--force` ∴ it is ⊥ in that set: it cannot reach a source span, & `src:V20`'s confirm guards the DESTRUCTIVE path, ⊥ every write. `hook` is the ONE further exception & is narrower still (`src:V34`): it writes the FIRE COUNTER & nothing else.
V8: token counts DELEGATED to `itok`. Two estimators disagreeing is the same defect as two rule sets. GENERALIZE it, ∵ the shape recurs: ⊥ a second implementation of a capability a sibling already OWNS, in ANY domain. Cite this row, ⊥ restate it.
V10: a class is a CLAIM, ⊥ truth. ∀ row carries the SIGNALS that fired & its SHARPNESS. `U` (unknown) is legal & is the DEFAULT. A classifier that never says "I do not know" is lying at a fixed rate. Sharpness is DERIVED from the same signals ∴ also a claim, & a `3` is the spec SAYING OUT LOUD that this artifact may never fire.
V12: spec CAPS ITSELF from commit one. `.context-limits` ceiling lands BEFORE the file grows into it -- a ceiling set after the growth RATIFIES it -- & lands IN THE SAME COMMIT as the runner that EXITS NONZERO on it (V22).
V14: SELF-CONTAINED spec. ⊥ load-bearing reference outside this dir. Lineage rows in §R are EVIDENCE; every invariant stands on its own reasoning.
V15: ⊥ EGRESS of corpus content, ZERO exception. Memory & `CLAUDE.md` hold private user facts. `scan` READS; ⊥ ONE byte leaves the process. ⊥ a LAN host, ⊥ a user-named host, ⊥ an opt-in flag -- an egress path that EXISTS is an egress path that FIRES, & the corpus is the user's private facts.
V21: ∀ §R src is either PUBLICLY RESOLVABLE (a URL, pinned at a ref) or marked `internal` & carrying ⊥ a name. This crate SHIPS ∴ a src an outside reader cannot fetch is ⊥ evidence, it is an ASSERTION wearing a citation's clothes; & a src naming an unpublished repo is a LEAK. VERIFY against the REMOTE ref, ⊥ a local checkout: a checkout is one BRANCH at one MOMENT, & both drift.
V22: ⊥ SHIP A DECLARATION NO RUNNER READS. A ceiling, a registry, a budget, a limit file: if nothing EXITS NONZERO on it, it is a WISH, & wishes drift silently ∵ nothing reports them. The runner lands in the SAME COMMIT as the declaration, ⊥ a task later -- "later" is how a limit file sits unread while every number under it goes over. A command someone REMEMBERS to type is the same defect one step on.
V23: ONE gate DEFINITION, many callers. `hk.pkl` holds the ops; CI CALLS it, ⊥ COPIES it. A second copy in a workflow file is a second rule set that passes review ∵ both halves look right alone -- & the copy is the one that rots, ∵ the local one is the one anybody runs.
V24: a gate step is a PLAIN command a human can PASTE. `hk` decides WHEN a step runs -- which files changed, which hook, what order -- & NEVER what it means to pass. A verdict that rests on the runner's own logic is ⊥ reproducible without the runner.
V25: the GATE is NETWORKLESS, extending `src:V6` to the RUNNER. Its schema is VENDORED, ⊥ fetched at eval. A gate that resolves a URL to decide anything goes soft on a plane, in a locked-down CI, & on the day that host is down.
V26: a MISSING runner is ⊥ a pass. A step this crate OWNS -> FAIL. An OPTIONAL third-party tool -> SKIP, NAMED IN OUTPUT. A silent skip is a pass nobody earned, & it reads GREEN.
V27: a RATCHET moves ONE WAY & its floor TRACKS REALITY. Its `fix` half REFUSES to record a regression -- a ratchet that writes down whatever it measures files down its own teeth on the commit it should have refused. & an UNRECORDED RISE is a FAILURE too: a floor below what the code actually reaches is a floor LYING about what it protects, & every line above it may silently go uncovered again. ∴ new code RAISES the floor, & the gate ⊥ green until it does -- the same shape as `cargo fmt --check` red on an unformatted file, cleared by ONE command.
V28: success is SILENCE; a FAILING gate NAMES THE FIX. Output that ALWAYS appears is output nobody reads ∴ the one real failure hides in noise everyone learned to scroll past.

V31: a MEASURED figure carries its BOX & DATE, or it is ⊥ EVIDENCE. V21 one level in: `src` says WHO can check it, the box says WHAT ! be re-created to check it. R14's two boxes are ~5x apart ∴ a timing compared across them without both names compares NOTHING, & what survives is the RATIO.
V33: a gate MESSAGE is DATA, ⊥ CODE. ⊥ backticks & ⊥ `$(...)` in a shell-quoted advisory: the shell EXECUTES them & the advice is REPLACED by what it ran.

V35: a JUDGMENT records what it REJECTED & what would REVERSE it. Alternatives unrecorded cannot be UNDONE knowingly -- the next reader sees only the survivor & re-derives or repeats. ONE decision per COMMIT ∴ `git revert <sha>` undoes exactly one, & spec-then-build reverts SEPARATELY, in that order. ⊥ ceremony: §C's three rejected NAMES (R1, R2, R10) are the load-bearing half of that bullet, & `mth check --records` enforces the shape (T38).

V39: RECLAIM is NET, ⊥ GROSS. An extraction leaves a POINTER that is itself always-on ∴ the saving is (statement − pointer) & can be NEGATIVE. MEASURED 2026-08-24 on a foreign corpus: an 18-token statement left a 28-token pointer (NET −10); a 22-token one left 29 (NET −7). `log` called both RECLAIMED. §G's claim is ⊥ automatic ∴ `log` reports NET, & `plan` NAMES it before the move. ANTI-CORRELATED with sharpness: an `M1` is a one-liner, exactly where a fat pointer swamps the payload. The SAME arithmetic governs FEDERATION -- `§N`+`§F` are the always-on residue of a conditional load -- & is unmeasured there too. rekall's OWN spec ⊥ federates: 162 lines is under FORMAT's one-file rule ∴ the DIAGNOSIS is for corpora that need it (`src:T46`), ⊥ for this one.













V50: a SIZE gate MEASURES what its message NAMES, & what it names is what the READER PAYS. MEASURED 2026-09-05: module-size SAID "over 500 CODE lines" & COUNTED "lines before the first top-level `#[cfg(test)]`" -- a different quantity (B9). The stop is the TEST MODULE (`#[cfg(test)]` then `mod tests`), ⊥ whatever attribute comes first: an attribute is ⊥ a section boundary. A CODE cap alone leaves the FILE unbounded, which is how B9's second half went unseen ∴ a SECOND cap on TOTAL lines, ∵ an agent pays every line, tests included -- §G's arithmetic on this source. BOTH caps start PAYABLE: a limit nobody can meet is bypassed, ⊥ met (V27).

## §T TASKS

| id | scope | tasks | done-when |
|----|-------|-------|-----------|
| M5 | ships as `2.0.0` | T1,T3,T19,T20,T38,T63,T80,T86 | open: tag & publish = owner |

id|status|task|cites
T1|x|FOLDED, the 0.1.0 SCAFFOLD rung (was T1-T2): root `flake.nix`, `Cargo.toml`, `hk.pkl`, lint & ASCII gates, `mth`, `.context-limits` + runner|V12,V22,V23,V24,V25,§C
T3|x|FOLDED, the 0.2.0 WORKING rung (was T3-T17, T21-T28, T30-T37, T40, T42-T43, T45, T52-T55, T58-T59): config & corpus readers, splitter & ids, classifier, and every verb but `catch` with ledger, `itok`, triggers and artifacts|`src:B3`,`src:B6`,R14,R15,R4,R6,R9,T19,`src:T39`,`src:V1`,V10,`src:V11`,`src:V13`,V15,`src:V16`,`src:V17`,`src:V18`,`src:V19`,`src:V2`,`src:V20`,V22,V23,V26,V28,`src:V29`,`src:V3`,`src:V30`,V31,`src:V34`,`src:V36`,`src:V37`,V39,`src:V4`,`src:V40`,`src:V41`,`src:V42`,`src:V43`,V5,`src:V6`,V7,V8,`src:V9`,§C,§I
T19|x|EXTRACT this repo's own `M`/`S` statements & write their runners/triggers; the reclaim is then `rekall log`, RE-DERIVABLE ⊥ transcribed|R4,R5,T3
T20|x|`set-and-setting` integration: lefthook/`hk` fragment + check|V22,V23
T38|x|wire `mth check --records` into the gate ∴ V35's rejected-option shape is ENFORCED, ⊥ hoped|V35,V22,V26


T63|x|module-size: stop at TEST MODULE, not any `#[cfg(test)]`, & add a payable TOTAL-line cap|V50,V22
T80|x|README badge block GENERATED between markers: `check` renders & diffs, `fix` writes ∴ ALL 8 numbers DERIVED, alt-vs-URL drift IMPOSSIBLE ⊥ detected. Step counts from `hk run <hook> --plan --json` -- hk's plan, ∵ parsing `hk.pkl` is a 2nd gate definition (V23)|V22,V23
T86|x|MARKDOWN gate: 35 `.md` files, ⊥ linter. DECIDED, ⊥ BUILT: TOOL open -- `markdownlint` Node, `mdformat` Python, `dprint` FORMATS ⊥ LINTS ∴ ⊥ Rust answer as `typos`/`zizmor` were. UNCOVERED: heading order, fence hygiene, lying link text|`.:V22`,`.:V26`

## §B BUGS

id|date|cause|fix
B2|2026-08-22|a gate message put its fix in backticks inside a double-quoted shell string ∴ the shell RAN `direnv` & printed `command not found` instead of the advice|V33
B9|2026-09-05|module-size stopped at the FIRST top-level `#[cfg(test)]` ∴ a test-only `mod testing;` near the top made a 468-line file MEASURE 32. SILENT & DOWNWARD (a smaller number is ⊥ red)|V50
B17|2026-09-05|`nix build .#default` had NEVER succeeded & `ci.yml` runs it ∴ CI was to be red on first push. 11 sandbox failures: 5 want `itok` (V8 DELEGATES ∴ a real dependency), 6 are `runner:B16`.|`.:V22`
B18|2026-09-05|`git push <tag>` FAILS pre-push: hk diffs the TRACKED branch against the pushed ref & a tag is ⊥ a commit. `--no-verify` is CORRECT once its commit is CHECKED to have passed|`.:V22`
B19|2026-09-05|the git hook `exec`s whatever `hk` is on PATH ∴ gates with a STALE DEV SHELL, ⊥ the flake. A pre-`flake update` session kept `mth` 0.6.1 & ⊥ `sherd` ∴ old `mth` JOINED the `§F` header while `federation`, the ONE step catching it, SKIPPED for want of `sherd`. Corrupt & undetect in one run, 3x. V26 names MISSING tools, not STALE ones|`.:V26`
B25|2026-09-06|§I named THREE flags no code accepts: `plan --to`, `apply --to`, `catch --agent` -- each `unknown flag`, exit 2. Two became `issue` & one dialect SNIFFING ∴ the SURFACE moved & the law did ⊥. FOUND by typing them, ⊥ by the gate|`.:V22`
B28|2026-10-03|the Nix package source fileset omitted the declared `dev` workspace member ∴ Cargo could not read `dev/Cargo.toml` in the sandbox on every supported CI system|`flake.nix:V22`
B29|2026-11-12|`apply--T50` REFUSED on `readme-counts` 38/6 vs 39/5; fix-up added 0 commits; loop braked 12h. Main GREEN, the TRIP cannot gate: `hk` ⊥ on PATH ∴ hook SKIPS & `fix = true` ⊥ runs; dev-shell cargo fails ∵ the node's `~/.cargo/config.toml` `rustc-wrapper` (sccache) is ⊥ in the sandbox store (`CARGO_BUILD_RUSTC_WRAPPER=` clears it). RECURRED 11-14 ∴ the README ⊥ states the split: a landed task ⊥ touches README prose|`.:V26`
B30|2026-12-09|`cargo deny` failed: serde 1.0.229 YANKED upstream; `cargo update` to 1.0.230|Cargo.lock: serde 1.0.229 -> 1.0.230 (de7c553)
B31|2026-12-17|`gate (macos-15-intel)` hit its 25-min step timeout (cold cache)|`ci.yml`: 50-min step bound on that runner
