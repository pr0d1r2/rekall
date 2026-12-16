# SPEC

## §G GOAL

THE STORE: extracted rows, candidate rows, fire counts, and prefix lookup.

## §N NAV

rel|path|lens
up|.|-
up|src|the CRATE, federated one node per module: what each verb & each subsystem ! hold true
self|src/ledger|THE STORE: extracted rows, candidate rows, fire counts, and prefix lookup.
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

V11: ledger counts FIRES ∴ a never-fired artifact is DETECTABLE. A rule that never fires is a wrong trigger or dead law; both need to be visible, ⊥ inferred. SHARPNESS predicts what `--dead` MEASURES ∴ the two are checkable against each other: a `1` gone dead is a CLASSIFIER defect, a `3` that fires often is a LADDER defect. Neither is visible without both numbers.

## §T TASKS

id|status|task|cites
