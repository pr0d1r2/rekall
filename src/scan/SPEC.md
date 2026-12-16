# SPEC

## §G GOAL

the INVENTORY: one row per statement, filtered, sorted, report-only.

## §N NAV

rel|path|lens
up|.|-
up|src|the CRATE, federated one node per module: what each verb & each subsystem ! hold true
self|src/scan|the INVENTORY: one row per statement, filtered, sorted, report-only.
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
sib|src/log|-
sib|src/plan|-
sib|src/recall|-
sib|src/revert|-
sib|src/runner|-
sib|src/show|-
sib|src/statement|-
sib|src/tokens|-
sib|src/trigger|-

## §V INVARIANTS

V69: a POSITIONAL is a PATH & a PATH is a FILTER, ⊥ a root. `rekall.toml` decides what the corpus IS ∴ an argument that could WIDEN it would make the config advisory. A directory covers what is beneath it, a file covers itself, & the comparison is on the STABLE NAME `scan` already prints ∴ what narrows the output is the string the output shows. A named path the corpus never reached is a USAGE error, ⊥ an empty table: `--class M` matching nothing is a fact about the CORPUS, a path matching nothing is a fact about the ARGUMENT (`.:V26`).

## §T TASKS

id|status|task|cites

## §B BUGS

id|date|cause|fix
B27|2026-09-06|§I has said `rekall scan [<path>...]` since commit one & `ScanArgs` held ⊥ a path field ∴ ∀ positional hit the flag arm: `rekall scan set/skills/gnu/sed.md` answered `unknown flag`, CALLING A PATH A FLAG in the one message a reader works from. FOUND by dogfooding against a 1388-statement corpus -- wanted within FOUR MINUTES of real use|V69
