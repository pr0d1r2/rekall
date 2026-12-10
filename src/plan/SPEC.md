# SPEC

## §G GOAL

the extraction DIFF: which span goes, which artifact arrives, what wiring is named, and the corpus fingerprint that makes it stale.

## §N NAV

rel|path|lens
up|.|-
up|src|the CRATE, federated one node per module: what each verb & each subsystem ! hold true
self|src/plan|the extraction DIFF: which span goes, which artifact arrives, what wiring is named, and the corpus fingerprint that makes it stale.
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
sib|src/recall|-
sib|src/revert|-
sib|src/runner|-
sib|src/scan|-
sib|src/show|-
sib|src/statement|-
sib|src/tokens|-
sib|src/trigger|-

## §V INVARIANTS

V71: an extraction that leaves a source file with ⊥ a statement SAYS SO, at `plan` & again at `apply` BEFORE the prompt. `.:V1` wants the pointer ∴ the husk is LEGAL, & in a one-concept-per-file corpus it is also a skill that still exists, still loads & says NOTHING -- a shape nobody pictures from a `net` line. The note is per-FILE, computed from the WHOLE corpus ∵ the question is what would be LEFT, which the steps cannot answer alone; & RECOMPUTED at `apply` ∵ a saved plan (`.:V19`) may predate a statement the file has since gained.
V19: a PLAN carries a corpus FINGERPRINT: a content hash per source file it touches. `apply <PLAN>` REHASHES & REFUSES on mismatch, exit 1, ⊥ an override flag. Spans are addressed `file:line-line` & the corpus is LIVE prose a human edits between the two commands ∴ a stale plan deletes the WRONG lines from the user's private memory. `revert` restores the BYTES but ⊥ the trust: the artifact was materialized from text that was never the rule, & the ledger records the mistake as if it were intended. `apply:V16` makes memory dirs near-sacred; a plan is the only place the promise can be CHECKED.
V57: `plan` NAMES the DELIVERY wiring, ⊥ only the artifact's own. An `M` row already says "add the script to the gate" ∵ writing the artifact ⊥ enforces it; an `S` row ! say the SAME about `rekall hook`, ∵ `src/apply:V52` turns the host's own loading OFF & the skill then reaches ⊥ ONE READER until a hook is wired. SAID AT PLAN TIME, before a byte moves (`.:V7`, `.:V19`), ∴ `src/check:V56`'s refusal is a PROMISE KEPT & ⊥ a surprise at the gate. ONLY where a hook is ⊥ already wired: a sentence telling you to do what you have done is the noise people learn to read past. MEASURED 2026-09-05: `apply` in a fresh project wrote a guarded skill & `check` refused the SAME tree seconds later, with ⊥ a word about it at plan time -- the two verbs disagreed & the user met the disagreement as a red gate on their first run.

## §T TASKS

id|status|task|cites
T48|.|`plan` NAMES the host's own format gates before rewriting a file this crate ⊥ owns|`apply:V16`
T73|x|`wiring_for` takes DELIVERED: an `S` row in a project with ⊥ hook names wiring `rekall hook` beside its trigger obligation|V57,`src/check:V56`

## §B BUGS

id|date|cause|fix
B13|2026-09-05|`apply` wrote the `src/apply:V52` guard UNCONDITIONALLY & `src/check:V56` called the result drift ∴ the crate shipped a default its OWN gate refuses: fresh project, one `S` extraction, `apply` exit 0 & `check` exit 1 seconds later. Two verbs decided hours apart, & ⊥ verb told the user at the point the decision was theirs|V57
B29|2026-09-06|extracting `set/skills/gnu/sed.md` reduced the file to a heading & a pointer, & ⊥ `plan` ⊥ `apply` said anything: the corpus is ONE CONCEPT PER FILE ∴ the whole file was the statement. MEASURED while dogfooding a real extraction into `set-and-setting`. `net +65` is true & tells a reader nothing about the husk it leaves|V71
