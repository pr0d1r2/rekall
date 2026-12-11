# SPEC

## §G GOAL

DELEGATING every count to `itok`, and the per-call scratch that keeps concurrent counts apart.

## §N NAV

rel|path|lens
up|.|-
up|src|the CRATE, federated one node per module: what each verb & each subsystem ! hold true
self|src/tokens|DELEGATING every count to `itok`, and the per-call scratch that keeps concurrent counts apart.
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
sib|src/scan|-
sib|src/show|-
sib|src/statement|-
sib|src/trigger|-

## §V INVARIANTS

V32: a SCRATCH path is unique PER CALL, ⊥ per process. A pid-named dir is shared by every thread in that process ∴ concurrent runs delete each other's files, & the symptom shows ONLY under load -- the kind that passes review & every hand-run.

## §T TASKS

id|status|task|cites

## §B BUGS

id|date|cause|fix
B1|2026-08-22|`tokens` scratch dir named by PID alone ∴ concurrent counts in ONE process deleted each other's files mid-count. Symptom appeared ONLY under load, never on a hand-run|V32
