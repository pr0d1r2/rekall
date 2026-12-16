# SPEC

## §G GOAL

ONE statement argued in full: every signal that fired and what it was worth.

## §N NAV

rel|path|lens
up|.|-
up|src|the CRATE, federated one node per module: what each verb & each subsystem ! hold true
self|src/show|ONE statement argued in full: every signal that fired and what it was worth.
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
sib|src/statement|-
sib|src/tokens|-
sib|src/trigger|-

## §V INVARIANTS

V67: an ID OUTLIVES its statement ∴ `show` resolves against the CORPUS, then the LEDGER. `apply` DELETES the span & leaves a pointer (`src/apply:V1`) ∴ the id `scan` printed, the ledger recorded & `log` echoes stops resolving the moment it is ACTED ON -- & the verdict most worth arguing with (`.:V10`) is precisely the one already acted on. The ledger keeps the TEXT verbatim (`.:V9`) & ⊥ the heading it sat under ∴ the class is RE-DERIVED from marker form alone & `recorded` carries the ledger's own label WHERE THE TWO DIFFER: printing one verdict as if it were the other would be a claim about context this crate threw away. ONE anatomy across both halves (`.:V17`) -- `artifact` & `fires` are ABSENT for a live statement, ⊥ empty.

## §T TASKS

id|status|task|cites
T85|x|`show` falls back to the ledger: an extracted id prints its span, text, signals, artifact & fire count|V67,`.:V22`

## §B BUGS

id|date|cause|fix
B24|2026-09-06|`rekall show <id>` answered `no statement matches` for EVERY extracted id, exit 2. §I has claimed "ONE statement OR ARTIFACT in FULL ... artifact path & FIRE count if extracted" since commit one & the module read the CORPUS only ∴ the branch was ⊥ built, ⊥ tested & ⊥ noticed -- `.:V22`'s shape, one clause out. MEASURED 2026-09-06 on a corpus of 4: every live id resolved, every extracted id failed|V67
