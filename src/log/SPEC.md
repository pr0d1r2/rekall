# SPEC

## §G GOAL

READING the ledger back: fire counts, net reclaim, and what never fired.

## §N NAV

rel|path|lens
up|.|-
up|src|the CRATE, federated one node per module: what each verb & each subsystem ! hold true
self|src/log|READING the ledger back: fire counts, net reclaim, and what never fired.
sib|src/apply|EXECUTING an extraction: the artifact written, the source span deleted, the pointer left in its place, and the ledger row that makes it reversible.
sib|src/catch|the SECOND intake: a transcript read tolerantly, a human turn recognised, a candidate proposed.
sib|src/check|THE GATE over extractions: a rule with no runner, a skill with no trigger or no refusal clause, an orphan artifact, a span that should have gone.
sib|src/classify|the VERDICT: signals, their weights, the deadband, and class x sharpness.
sib|src/cli|the VERB SURFACE: dispatch, argument parsing, the two output formats, and the exit codes.
sib|src/config|`rekall.toml`: the two scopes, the per-key merge, and the union that is the exception to it.
sib|src/corpus|REACHING the files: roots x globs, the walk, symlink loops, and what could not be read.
sib|src/hook|the HARNESS ADAPTER: a payload read tolerantly, a decision written, the fire counter, and the runner fired at the trigger point.
sib|src/init|THE COLD START: detecting roots and writing a project config without clobbering one.
sib|src/issue|ISSUING a proven extraction to the loop that tends it: the portable copy written out, the local copy left standing, and the ledger row that says which stage it is in.
sib|src/ledger|THE STORE: extracted rows, candidate rows, fire counts, and prefix lookup.
sib|src/plan|the extraction DIFF: which span goes, which artifact arrives, what wiring is named, and the corpus fingerprint that makes it stale.
sib|src/recall|WHICH situational skills load in a given situation.
sib|src/revert|REVERSING one extraction verbatim from what the ledger kept.
sib|src/runner|EXECUTING a rule's script under a CPU bound, and reporting what it said.
sib|src/scan|the INVENTORY: one row per statement, filtered, sorted, report-only.
sib|src/show|ONE statement argued in full: every signal that fired and what it was worth.
sib|src/statement|PROSE INTO STATEMENTS: block splitting, normalisation, the path-scoped id, and the line span.
sib|src/tokens|DELEGATING every count to `itok`, and the per-call scratch that keeps concurrent counts apart.
sib|src/trigger|the fenced `rekall` BLOCK: its keys, how they combine, and the refusal clause that wins.

## §V INVARIANTS

V55: `fires` counts ONE DELIVERY PATH & the artifacts travel THREE ∴ `--dead` ! ⊥ speak for the other two. A `hook` fire is DELIVERED-TO-AN-AGENT; an hk step running the runner is ENFORCED; a host indexing the head is INDEXED -- three quantities, & only the first is instrumented. ∴ ⊥ fire JOURNAL = UNMEASURED, ⊥ dead: `--dead` SAYS which it is & names ⊥ a single row when the counter has never been written, ∵ "delete this, it never fired" over a rule the gate runs on every commit is the most expensive thing this crate could say. MEASURED 2026-09-05 in this repo: 8 of 8 rows at `fires = 0`, 7 of them wired into `hk.pkl` BY PATH & executed on every commit, `record_fire` reached from ONE non-test caller (`src/cli/hook.rs`), `.rekall/fires` never created. REJECTED: counting an hk run as a fire -- a gate step runs whether or ⊥ the rule was RELEVANT ∴ it inflates the count & makes ∀ rule look alive, which breaks the measurement in the OTHER direction.
V65: INSTRUMENTED means the counter has been WRITTEN, ⊥ that the JOURNAL still exists. `save` FOLDS the tail into the rows & UNLINKS it (`src/ledger:FIRES`) ∴ the FIRST mutating verb after a fire erases the witness V55 reads, & `--dead` then goes blind on a ledger HOLDING the very counts it denies. ∴ TWO witnesses, OR'd: journal PRESENT ∨ ∃ row with `fires` > 0. Either means COUNTED; only BOTH absent means UNMEASURED. REJECTED: keeping the journal after a fold -- two stores of one number is `.:V8`'s defect, & the fold is what makes the count survive a `revert` at all.

V66: the ENFORCED count is a SEPARATE counter, called BACK by the gate step, ⊥ inferred by `log`. CONTRACT: the step stays a PLAIN pasteable command (`.:V24`) that runs the runner & THEN names itself -- `(rc=0; sh .rekall/rules/<slug>.sh || rc=$?; test -r .rekall/rules/<slug>.sh || exit $rc; rekall enforce <id> || echo "rekall: WARNING enforce <id> failed, run NOT counted" >&2; exit $rc)` (hk runs a step under errexit: the `||` guards keep a failing runner from skipping the count & a failing callback from reddening a passing gate; `test -r`: ABSENT script ran nothing ∴ ⊥ counted, still red; the subshell keeps a paste from exiting the caller's shell) -- ∴ `hk` decides WHEN, ⊥ what counts. `enforce` is CPU-only, offline, writes ONLY an `enforced` journal beside the ledger (`src:V34`'s shape) & NEVER alters the exit code: a missing ledger or id is a NAMED warning, ⊥ a red gate, ⊥ silent (`.:V26`). It counts a RUN, pass or fail: ENFORCED = the gate EVALUATED the rule, ⊥ that it held. `fires` keeps meaning DELIVERED (V55) & the two are ⊥ summed -- `log` prints both, & `--dead` NAMES a `fires = 0` row with `enforced` > 0 as gate-enforced, ⊥ droppable. Witness rule is V65's: journal PRESENT ∨ ∃ row `enforced` > 0. REJECTED: counting an hk run as a fire (V55: inflates `fires`) · `log` scanning `hk.pkl` to GUESS which steps call a rule (a format this crate ⊥ parses, `src:V41`) · the runner process calling back (it runs at the hook path under a bound, `src:V38`; the gate path is a different caller). REVERSE IF: callback lines rot (a step edited, the `enforce` line dropped) -- then `check` must VERIFY the line is present (`.:V22`).
V72: `--dead` names a row DEAD ONLY at `fires = 0` ∧ `enforced = 0` with BOTH counters COUNTED (V65's witness, each); either UNMEASURED -> the row reads UNMEASURED, ⊥ dead (V55: one path ⊥ speaks for another). The `enforced` witness is LEDGER-wide ∴ ⊥ proof THIS row's step calls back: a step wired without its `enforce` line reads 0 beside a row that counts, & naming it dead repeats B11. That 0 is trusted ONLY ∵ `check` FAILS a gate step that runs a rule's script without its callback (T73), ⊥ ∵ another row counted. REJECTED: a PER-ROW witness (UNMEASURED until that row's `enforced` > 0) -- a rule no gate runs, & ∀ skill, could then NEVER be named dead · the ledger-wide witness ALONE -- a partly wired gate names its unwired rules droppable. REVERSE IF: `check` cannot see which steps run a rule -- then a 0/0 row reads UNMEASURED until it can.

## §T TASKS

id|status|task|cites
T69|x|`--dead` REPORTS its own instrumentation: ⊥ journal = `unmeasured`, & a row is named dead ONLY where the counter has been written & stayed 0|V55,`.:V22`
T70|x|SECOND counter: an ENFORCED count the gate increments, separate from the delivered one. Needs the runner to call back ∴ a decision about the gate contract first|V55
T71|.|ledger: `enforced` column on rows + `enforced` journal & fold, witness per V66 (node src/ledger)|V66,V65
T72|.|`rekall enforce <id>` verb & the `plan` wiring line appending it to a gate step (nodes src/cli, src/plan)|V66
T73|.|`log`: print `enforced` beside `fires`, scope `--dead` per V66; `check` verifies the callback line|V66,V72,V55
T83|x|`instrumented` reads BOTH witnesses ∴ a folded count still answers `--dead`|V65,`.:V22`

## §B BUGS

id|date|cause|fix
B3|2026-08-24|`log` reported GROSS statement tokens as reclaimed while `apply` wrote a POINTER back 8 lines away in the same module ∴ TWO real extractions each made the corpus BIGGER & the column said smaller|`.:V39`
B11|2026-09-05|`--dead` named ALL 8 extractions droppable, 7 of them runners `hk.pkl` executes every commit. The counter measures `hook` deliveries & the generated runner note tells you to wire the rule into your GATE ∴ the path this crate RECOMMENDS is the path that records nothing, & the report that exists to end a rule pointed at the seven enforcing this repo|V55
B22|2026-09-06|`--dead` printed "the fire counter has never been written" in the SAME output as a row reading `fires=1`. `save` folds the journal & deletes it ∴ ONE `apply`/`revert`/`issue`/`catch` after a fire blinded the measurement PERMANENTLY, & V55's banner stated a falsehood the report itself disproved two lines down. MEASURED 2026-09-06: `hook` once, then `catch`, then `--dead` naming nothing|V65
