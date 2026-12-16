# SPEC

## §G GOAL

READING the ledger back: fire counts, net reclaim, and what never fired.

## §N NAV

rel|path|lens
up|.|-
up|src|the CRATE, federated one node per module: what each verb & each subsystem ! hold true
self|src/log|READING the ledger back: fire counts, net reclaim, and what never fired.
sib|src/apply|-
sib|src/catch|-
sib|src/check|-
sib|src/classify|-
sib|src/cli|-
sib|src/config|-
sib|src/corpus|-
sib|src/hook|-
sib|src/init|-
sib|src/issue|-
sib|src/ledger|-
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

V55: `fires` counts ONE DELIVERY PATH & the artifacts travel THREE ∴ `--dead` ! ⊥ speak for the other two. A `hook` fire is DELIVERED-TO-AN-AGENT; an hk step running the runner is ENFORCED; a host indexing the head is INDEXED -- three quantities, & only the first is instrumented. ∴ ⊥ fire JOURNAL = UNMEASURED, ⊥ dead: `--dead` SAYS which it is & names ⊥ a single row when the counter has never been written, ∵ "delete this, it never fired" over a rule the gate runs on every commit is the most expensive thing this crate could say. MEASURED 2026-09-05 in this repo: 8 of 8 rows at `fires = 0`, 7 of them wired into `hk.pkl` BY PATH & executed on every commit, `record_fire` reached from ONE non-test caller (`src/cli/hook.rs`), `.rekall/fires` never created. REJECTED: counting an hk run as a fire -- a gate step runs whether or ⊥ the rule was RELEVANT ∴ it inflates the count & makes ∀ rule look alive, which breaks the measurement in the OTHER direction.
V65: INSTRUMENTED means the counter has been WRITTEN, ⊥ that the JOURNAL still exists. `save` FOLDS the tail into the rows & UNLINKS it (`src/ledger:FIRES`) ∴ the FIRST mutating verb after a fire erases the witness V55 reads, & `--dead` then goes blind on a ledger HOLDING the very counts it denies. ∴ TWO witnesses, OR'd: journal PRESENT ∨ ∃ row with `fires` > 0. Either means COUNTED; only BOTH absent means UNMEASURED. REJECTED: keeping the journal after a fold -- two stores of one number is `.:V8`'s defect, & the fold is what makes the count survive a `revert` at all.
V66: the ENFORCED count is a SECOND counter with its OWN journal (`.rekall/enforced`), ⊥ a second meaning of `fires`: one column holding two quantities is the V55 defect again. THE GATE CONTRACT: the RUNNER calls back, ⊥ `hk` & ⊥ a wrapper -- a generated runner ends a PASSING check with one `rekall` call naming its id, so the count means "the check ran & the rule HELD", ⊥ "a step was scheduled" (V55's rejection stands: scheduling ⊥ relevance). The callback is ADVISORY to the verdict (`.:V24`): a failed or absent `rekall` ⊥ changes the runner's exit, & an absent one is NAMED in output (`.:V26`). It is the ONE further writer beside `hook` (`.:V7`) & writes that journal alone. `hook` ALSO runs M-rule runners (`src/hook`) ∴ a hook-launched run ! ⊥ count as ENFORCED: `src/runner` marks the child it spawns & the callback records NOTHING under that mark -- that run was DELIVERED, & `fires` already counts it. A PERSON running the runner by hand ALSO calls back & IS counted: ⊥ mark tells a gate from a shell without the host's cooperation (`src:V41`) ∴ ENFORCED means "ran & HELD outside `rekall`", ⊥ "a gate runs it", & `log` & `--dead` say so. That error lands on ALIVE, the cheap side per V55: a rule run only by hand escapes `--dead`, ⊥ a gated one is named. `--dead` then means zero DELIVERED & zero ENFORCED, each witnessed by its own journal (V65); a row enforced-but-never-delivered is ALIVE. `log` shows both columns. REJECTED: `hk` calling back (the host's gate file is ⊥ ours, `src:V41`) · inferring a count from `hk.pkl` (a format this crate ⊥ parses) · folding both into `fires` · sniffing a gate's env to drop hand runs (host-specific, `src:V41`). REVERSED BY: a host whose runner cannot call a binary.

## §T TASKS

id|status|task|cites
T69|x|`--dead` REPORTS its own instrumentation: ⊥ journal = `unmeasured`, & a row is named dead ONLY where the counter has been written & stayed 0|V55,`.:V22`
T70|x|SECOND counter: an ENFORCED count the gate increments, separate from the delivered one. Needs the runner to call back ∴ a decision about the gate contract first|V55
T83|x|`instrumented` reads BOTH witnesses ∴ a folded count still answers `--dead`|V65,`.:V22`
T84|x|build the ENFORCED counter V66 decides: ledger journal & fold (`src/ledger`), the runner callback line (`src/apply`), the hook-run mark (`src/runner`), both columns in `log` & `--dead`|V66

## §B BUGS

id|date|cause|fix
B3|2026-08-24|`log` reported GROSS statement tokens as reclaimed while `apply` wrote a POINTER back 8 lines away in the same module ∴ TWO real extractions each made the corpus BIGGER & the column said smaller|`.:V39`
B11|2026-09-05|`--dead` named ALL 8 extractions droppable, 7 of them runners `hk.pkl` executes every commit. The counter measures `hook` deliveries & the generated runner note tells you to wire the rule into your GATE ∴ the path this crate RECOMMENDS is the path that records nothing, & the report that exists to end a rule pointed at the seven enforcing this repo|V55
B22|2026-09-06|`--dead` printed "the fire counter has never been written" in the SAME output as a row reading `fires=1`. `save` folds the journal & deletes it ∴ ONE `apply`/`revert`/`issue`/`catch` after a fire blinded the measurement PERMANENTLY, & V55's banner stated a falsehood the report itself disproved two lines down. MEASURED 2026-09-06: `hook` once, then `catch`, then `--dead` naming nothing|V65
