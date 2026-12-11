# SPEC

## §G GOAL

the VERB SURFACE: dispatch, argument parsing, the two output formats, and the exit codes.

## §N NAV

rel|path|lens
up|.|-
up|src|the CRATE, federated one node per module: what each verb & each subsystem ! hold true
self|src/cli|the VERB SURFACE: dispatch, argument parsing, the two output formats, and the exit codes.
sib|src/apply|-
sib|src/catch|-
sib|src/check|-
sib|src/classify|-
sib|src/config|-
sib|src/corpus|-
sib|src/hook|-
sib|src/init|-
sib|src/issue|-
sib|src/ledger|-
sib|src/log|-
sib|src/plan|-
sib|src/recall|-
sib|src/revert|-
sib|src/runner|-
sib|src/scan|-
sib|src/show|-
sib|src/statement|-
sib|src/tokens|-
sib|src/trigger|-

## §V INVARIANTS

V17: ∀ verb -> BOTH `--format human` & `--format json`, SAME anatomy, ⊥ a verb exempt. An agent ⊥ parse prose, & an unknown format is a USAGE error, ⊥ a silent fall back. ⊥ a json-only verb (a human then reads a wire format to debug) & ⊥ a human-only verb (an agent then regex-scrapes it). ONE exception, & it is ⊥ a verb: `hook` speaks the harness's JSON on BOTH ends ∵ a harness is its only caller.
V63: the corpus HOME is OVERRIDABLE & the override is read AT THE EDGE. `REKALL_HOME` stands in for `HOME` when the corpus resolves a `~` root, EMPTY = unset (`config`'s `XDG_CONFIG_HOME=""` trap, one file over), & `main` reads it beside `HOME` ∴ the library still takes both as ARGUMENTS & ⊥ test can reach a real one. WHY: this crate's corpus is agent MEMORY -- MEASURED 164 files across 30 projects on one machine -- & dogfooding a tool against the data it studies is the one experiment that can destroy its own subject. It does ⊥ make the REAL corpus safe: FORGETTING the variable gives today's behaviour ∴ the guard that matters stays `.:V7`, `plan` naming every file BEFORE the move. REJECTED: a `--home` flag alone -- every verb would need it, & the point is a whole SESSION pointed elsewhere.

## §T TASKS

id|status|task|cites
T41|x|move each verb's TESTS to its cli module|`.:T3`
T79|x|`main` reads `REKALL_HOME` for the corpus home, empty treated as unset|V63
