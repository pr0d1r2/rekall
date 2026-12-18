# SPEC

## §G GOAL

PROSE INTO STATEMENTS: block splitting, normalisation, the path-scoped id, and the line span.

## §N NAV

rel|path|lens
up|.|-
up|src|the CRATE, federated one node per module: what each verb & each subsystem ! hold true
self|src/statement|PROSE INTO STATEMENTS: block splitting, normalisation, the path-scoped id, and the line span.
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
sib|src/tokens|-
sib|src/trigger|-

## §I INTERFACES

- `split(text, path) -> Vec<Statement>`. THE PATH TRAP: the id is scoped by the `path` string AS GIVEN, ⊥ by the file it names. The SAME file via two root spellings (`CLAUDE.md` vs `./CLAUDE.md`, relative vs absolute, a symlinked root) is TWO path strings & ∴ TWO ids for one statement -- the ledger entry of one points at nothing under the other (`src:V13`). This node ⊥ canonicalizes: it is pure & ⊥ touches the filesystem. The CALLER passes ONE stable spelling per file (`scan`'s `stable_name`) & is where the trap is closed.

## §V INVARIANTS

V62: an INDEX ENTRY is ⊥ a STATEMENT. `- [name](file.md) -- hook` POINTS at prose; it does ⊥ STATE policy ∴ it is ⊥ a candidate, & splicing one DESTROYS the index. MEASURED 2026-09-05: a `MEMORY.md` line scored `M2` on the `always` in its hook, `apply` replaced the whole entry with a pointer, & the memory file it named was ORPHANED -- reachable by nothing -- while the runner took its slug from markdown syntax (`a-factafactmd-...`). ⊥ `apply:B20`, which FAILED loudly: this SUCCEEDS. DETECTED ⊥ assumed: a file is an INDEX where ≥2 lines are entries & ≥1 target EXISTS beside it. The SIBLING is the evidence -- a bullet carrying a link is ordinary prose, & a directory of the files it names is ⊥.

V64: a STATEMENT CARRIES its SECTION. The LAST heading before it, or `None` where it sits before the first -- read off the SPLIT, ∵ `split` is the ONE pass that sees a heading at all: `is_structure` DROPS heading lines ∴ by the time the classifier has the text, WHICH SECTION it came from is gone & ⊥ recoverable from the bytes. A `#` INSIDE a FENCE is ⊥ a heading -- it is a comment or a shell prompt, & taking one hands the NEXT statement a section that exists only in an EXAMPLE (∀ skill file showing a `sh` snippet has one). The heading is CARRIED, ⊥ JUDGED: what it is WORTH is `classify:V64`'s, ∵ this module OWNS the split & that one owns the verdict. `heading` does ⊥ enter the ID (`src:V13`): a statement RE-FILED under a renamed heading is the SAME claim & ! keep its id, ⊥ silently become a new row whose ledger entry points nowhere.

## §T TASKS

id|status|task|cites
T49|x|id PORTABILITY: same file via two root spellings = two ids. NAME the trap in §I|§I,`src:V13`
T78|x|`scan` emits ⊥ statements from a DETECTED index: ≥2 entry lines & ≥1 linked target existing beside the file|V62,`apply:V60`
T81|x|a `Statement` CARRIES the last heading before it; a fenced `#` is ⊥ one|V64,`classify:V64`

## §B BUGS

id|date|cause|fix
B21|2026-09-05|`scan` offered a `MEMORY.md` INDEX LINE as an extraction & `apply` TOOK it: the entry became `<!-- rekall <id> -->` & the memory file it named was orphaned from its own index. SILENT, ⊥ `apply:B20` which at least failed ∴ rekall CORRUPTED a file it does ⊥ own, which is what `apply:V16` exists to stop|V62
