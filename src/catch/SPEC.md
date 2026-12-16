# SPEC

## §G GOAL

the SECOND intake: a transcript read tolerantly, a human turn recognised, a candidate proposed.

## §N NAV

rel|path|lens
up|.|-
up|src|the CRATE, federated one node per module: what each verb & each subsystem ! hold true
self|src/catch|the SECOND intake: a transcript read tolerantly, a human turn recognised, a candidate proposed.
sib|src/apply|-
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
sib|src/tokens|-
sib|src/trigger|-

## §V INVARIANTS

V44: a VIOLATION in a transcript is a USER turn the CLASSIFIER calls a RULE -- ⊥ `U`. WHO: the ASSISTANT's own text is ⊥ EVIDENCE ∵ a model RESTATING the rule it just broke would mint a candidate from its own apology, & the ledger would fill with rules NOBODY WROTE. WHAT: the CLASS, ⊥ a SIGNAL FAMILY -- §I said "classed like any other" & that IS the test ∴ `U` filters a transcript's REQUESTS on its own. SAME classifier as `scan`: a violation classed by different code is TWO implementations of one judgment (`apply:V1`), & `.:V10` makes a class a CLAIM ∴ arguable by the SAME `show`. DETERMINISTIC & CPU-only (`.:V5`). REJECTED: a MODEL reading the transcript (`.:V5`) · DIFFING assistant output against the existing rules (CIRCULAR -- it needs the rules this verb exists to FIND) · EVERY user turn (a transcript is mostly REQUESTS) · SCOPING to `classify:V40`'s MOOD families, which this invariant SAID for one commit until B8 MEASURED the miss. REVERSES on a harness that MARKS a correction STRUCTURALLY ∴ read the MARK, ⊥ the class.
V45: REPORT-ONLY is about the CORPUS, ⊥ about the DISK. TWO stores & they are ⊥ the same KIND: the CORPUS is someone's PROSE (`.:V15`, `apply:V16`) & the LEDGER is this crate's OWN record (`revert:V9`). `.:V7` forbids a report-only verb touching the FIRST; `catch` writes the SECOND & that is ⊥ an exception to it. §I stated both halves in ONE sentence ("Report-only FOR THE CORPUS ... writes CANDIDATE rows") ∴ the QUALIFIER carried the whole rule with ⊥ an invariant behind it (T29) -- state it or lose it at the first refactor. A CANDIDATE is ⊥ an EXTRACTION: `src` is the TRANSCRIPT ⊥ a corpus span · ⊥ an artifact · ⊥ a span deleted ∴ `check` ⊥ gate it & `revert` has NOTHING to reverse. PROMOTION is `plan` then `apply`, which is where the corpus is finally touched & where `apply:V20`'s consent ALREADY sits ∴ ⊥ a second consent here. REJECTED: a SECOND file for candidates (two stores, one record -- `apply:V1`) · `catch` PRINTING only (copy-paste IS the failure the verb exists to remove) · writing them as `U` statements into the corpus (`apply:V16`, & a REPORT would GROW the corpus).
V46: a transcript is SOMEONE ELSE'S DOCUMENT on its own release cadence ∴ READ what is known & IGNORE the rest. Its FORMAT is the AGENT's, ⊥ a constant: Claude Code writes one JSONL per session, Codex nests a turn under `payload`, names the human `user` there & puts the words at `payload.content[].text`, & opencode writes ⊥ JSONL at all -- one JSON per message, with the TEXT in a SECOND tree. An UNKNOWN field is IGNORED ⊥ rejected -- `hook` already learned this shape (`hook:B7`, `hook:T57`) & a reader that refuses an unfamiliar payload BREAKS on the harness's next release. An UNPARSABLE line is SKIPPED & COUNTED, & the count is REPORTED: a silent skip reads as "⊥ violations found", which is `.:V26`'s lie in a verb instead of a step. ABSENT `<session>` = the NEWEST transcript under the CONFIGURED root ∴ the common case needs ⊥ a path a human would have to look up. REJECTED: REQUIRING a path always (the EPHEMERALITY §I names is the whole reason this verb exists) · a HARDCODED harness directory, ∵ a path baked into the binary reproduces on ONE box.

V51: an INSTRUCTION turn is ⊥ a violation, & excluding it CUTS A LOOP rather than tidying one. MEASURED 2026-09-05 over 20 real Codex rollouts (R16): the human speaks as `payload.role` = `user`, 40 turns, while `developer` appears EXACTLY ONCE PER SESSION -- 20 turns over 20 files -- & is the injected `AGENTS.md`. Reading `developer` as the human, which the only public writeup of that format says to do, MISSES every real turn & proposes the agent's OWN RULES FILE back as candidates: the tool mining what it already extracted, non-empty & confident & wrong. ∴ the human slot is NAMED per agent & the instruction slot is NAMED beside it -- a role this crate does ⊥ know is ⊥ a human by default. V44 & this are ONE rule at two doors: ⊥ evidence is anything the AGENT was GIVEN or the AGENT SAID.
V52: a MEMORY-STORE EXPORT is a dialect of its own, sniffed from its FIRST non-empty line: an object with `kind`, a `ref` starting `chert:`, & `ts` (`chert export`, one observation per line). Unlike a transcript it is SNIFFED ⊥ located, ∵ an export is a file anyone names; the test rests on a field PRESENT in this dialect & in ⊥ a transcript one, ⊥ on an absence (`src:V47`). Only `user-prompt-submit` is EVIDENCE: a tool body is the AGENT's action & the tool's output, & `stop` & the session edges carry ⊥ human words (V44, V51). `src` = `ref` so a candidate points back at its evidence, `at` = `ts`/1000, & `id` is still minted by the SAME classifier -- ⊥ a second candidate store. `chert` ⊥ writes under `.rekall/`; rekall READS the export. REJECTED: reading failures too (an error is the tool's words, ⊥ a human's) · a `v` field required to sniff (an unknown field is IGNORED, V46).

## §T TASKS

id|status|task|cites
T18|x|`rekall catch` transcript intake|§I,`.:V10`,V44,V45,V46
T29|x|CHOSEN: `catch` persists CANDIDATE rows to the LEDGER; report-only is about the CORPUS, ⊥ the disk|`.:V7`,V45,`.:T3`

T64|x|`catch` ITERATES every known transcript root; the CODEX adapter reads `payload.role`, human is `user`, text at `payload.content[].text`, & `developer` is EXCLUDED|`src:V47`,V51,V46
T65|x|`catch` SNIFFS a `chert export` JSONL: prompts only, `src` = `ref`, `at` = `ts`/1000|V52,V46,V44

## §B BUGS

id|date|cause|fix
B8|2026-09-05|V44 scoped a transcript VIOLATION to MOOD & the verb found almost nothing. MEASURED on the three forms a correction takes: "Never commit a `.env` file" = `M1` on `never` & "Always run the gate before pushing" = `M2` on `always` -- both DIRECTIVE, both with no mood signal, both INVISIBLE, while "Use the helper, not the macro" was caught on `contrast`. Mood is HALF a directive (`classify:V40`) therefore the scope DROPPED the whole-weight vocabulary that states a rule outright -- the strongest evidence, excluded for not needing a mood word|V44
