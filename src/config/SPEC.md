# SPEC

## §G GOAL

`rekall.toml`: the two scopes, the per-key merge, and the union that is the exception to it.

## §N NAV

rel|path|lens
up|.|-
up|src|the CRATE, federated one node per module: what each verb & each subsystem ! hold true
self|src/config|`rekall.toml`: the two scopes, the per-key merge, and the union that is the exception to it.
sib|src/apply|-
sib|src/catch|-
sib|src/check|-
sib|src/classify|-
sib|src/cli|-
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

V36: a TRACKED config names only what the REPO owns. A USER-scope root in `./rekall.toml` hard-codes one developer's home into every checkout & drags private memory into a measurement meant to be reproducible by anyone who clones it. Nothing is lost: roots UNION across scopes (§I), which is the entire reason two scopes exist.

## §T TASKS

id|status|task|cites
