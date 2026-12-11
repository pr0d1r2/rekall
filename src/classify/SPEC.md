# SPEC

## §G GOAL

the VERDICT: signals, their weights, the deadband, and class x sharpness.

## §N NAV

rel|path|lens
up|.|-
up|src|the CRATE, federated one node per module: what each verb & each subsystem ! hold true
self|src/classify|the VERDICT: signals, their weights, the deadband, and class x sharpness.
sib|src/apply|-
sib|src/catch|-
sib|src/check|-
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

V30: `[signals]` WEIGHTS decide CLASS, ⊥ SHARPNESS. Class is a BALANCE -- directive against hedge -- ∴ it takes a weight & a DEADBAND, & that deadband IS `.:V10`'s "I do not know". Sharpness is a LADDER of KINDS (§I: `M2` = runner needs ONE human-set parameter) ∴ ⊥ a score: a sum cannot say WHICH KIND of runner a statement admits, & rounding one to a rung INVENTS the property `.:V10` assigns to the STATEMENT. `show` prints â signal WITH its weight ∴ the balance is ARGUABLE.
V40: MOOD is a SIGNAL, & it counts ONLY inside a LIST ITEM. Modal vocabulary ALONE left 53% `U` on this crate's OWN corpus, & 3 of those rows are gate rules whose runners ALREADY exist (`.:R15`) ∴ the classifier answered "I do ⊥ know" exactly where the gate ENFORCES -- a VOCABULARY gap wearing `.:V10`'s humility, & it BLOCKS `.:T19`. THREE families, each worth HALF a directive (as a CONDITIONAL is half a hedge) ∴ ONE hedge still BEATS a bare imperative: IMPERATIVE opener · ABSOLUTE quantifier (`every`·`all`·`only`·`no`·`none`·`nothing`·`any`) · a `, not ` CONTRAST, ∵ a statement naming its own NEGATIVE case is STATING a rule -- `trigger:V4`'s logic one level out. The SCOPE is the load-bearing half: a corpus states its RULES as bullets & its CONTEXT as paragraphs, & UNSCOPED these families read the PARAGRAPH "Read that as a warning ..., ⊥ a claim ..." as an `M` rule (`.:R15`) ∴ prose becomes law inside the dir `apply:V16` makes near-sacred. REJECTED: a POS tagger or a model (`.:V5`) · UNSCOPED mood (that false positive) · a WIDER deadband to force corroboration ("when editing `.rs`, never unwrap" sums to +1 & ! stay `M` ∴ the deadband is tuned for HEDGES, ⊥ for moods) · leaving it `U` for a human to override (there is ⊥ a class override on `plan`/`apply`). REVERSES on a corpus that states its rules in PARAGRAPHS; `[signals]` tunes every weight & `0` switches one OFF.

V64: a HEADING PROMOTES a paragraph to a LIST ITEM's mood treatment. `.:V40` is REFINED, ⊥ REVERSED: it suppressed mood in paragraphs ∵ "a corpus states its RULES as bullets & its CONTEXT as paragraphs", & that reading is TRUE of a `CLAUDE.md` & FALSE of a SKILL file, where the rule IS the prose under `## Applying X` · `## Signals of violation` · `## Limits`. MEASURED (Apple M1 Pro 8-core 32GB, 2026-09-06, `set-and-setting` @ `set/skills`, 193 files, 1388 statements): 107 `U` rows were PARAGRAPHS under a heading, incl. POLA's whole thesis ("Every interface ... should behave the way its user would reasonably expect"). WITH the 13 new IMPERATIVE words (`.:V40`'s vocabulary, ⊥ a new rule), `U` 828 -> 613 of 1388 (59.7% -> 44.2%) & `U` TOKENS 23097 -> 14817 of 41986 (55.0% -> 35.3%). The SECTION is EVIDENCE of the SAME KIND as the bullet marker, ONE LEVEL UP: a heading is the corpus SAYING OUT LOUD that what follows is a section & ⊥ preamble. `.:V40`'s MEASURED false positive is still CAUGHT & that was VERIFIED ⊥ asserted -- this crate's own "Read that as a warning ..., ⊥ a claim ..." sits BEFORE the first `##` ∴ stays `U`, while the bullet under `## Working agreement` is `M2`. REJECTED: a WHITELIST of heading names (`Applying`·`Limits`·`Signals of violation`) -- an English vocabulary that ROTS per corpus, & the PRESENCE of any heading already carries the evidence · heading DEPTH (H2+ only, H1 = title) -- measured NOTHING extra here & adds a rule a reader ! hold · a corpus-level `form = "skill"` switch -- `[signals]` already tunes per word ∴ a second, coarser switch is a SECOND RULE SET · a POS tagger or a model (`.:V5`). REVERSES on a corpus writing genuine CONTEXT in paragraphs UNDER headings -- a narrative `## Background` now scores as rules; `[signals]` tunes every weight & `0` switches one OFF, the same escape `.:V40` names.

## §T TASKS

id|status|task|cites
T82|x|`Form` reads the HEADING beside the marker ∴ a paragraph in a SECTION is classified as a rule|V64,`statement:V64`
