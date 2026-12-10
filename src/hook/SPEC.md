# SPEC

## §G GOAL

the HARNESS ADAPTER: a payload read tolerantly, a decision written, the fire counter, and the runner fired at the trigger point.

## §N NAV

rel|path|lens
up|.|-
up|src|the CRATE, federated one node per module: what each verb & each subsystem ! hold true
self|src/hook|the HARNESS ADAPTER: a payload read tolerantly, a decision written, the fire counter, and the runner fired at the trigger point.
sib|src/apply|-
sib|src/catch|-
sib|src/check|-
sib|src/classify|-
sib|src/cli|-
sib|src/config|-
sib|src/corpus|-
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

V37: `hook` fires an `M` rule ONLY where it carries a TRIGGER, & runs ONLY what the LEDGER names. An EMPTY `M` block = GATE-ONLY, ⊥ broken & ⊥ nagged at: the runner lives in the gate (`.:V2`), a trigger is how it ADDITIONALLY arrives uninvited (§G) ∴ both hold. LEDGER-named is the teeth: a script DROPPED into `.rekall/rules/` is an ORPHAN, ⊥ something a tool call runs. Trust is a git hook's -- user-authored, user's repo -- ∴ the surface is SELECTION, ⊥ execution. REJECTED: firing ∀ `M` on ∀ call (a spawn per rule per call; `ledger:V11` would count invocations); `hook` never firing `M` (⊥ §I).
V34: `hook` writes the FIRE COUNTER & NOTHING ELSE -- ⊥ a span, ⊥ an artifact, ⊥ a row's content. `.:V7` named three writers & left `ledger:V11`'s counter with NO author ∴ `--dead` reports everything dead forever & `.:R13`'s argument collapses. `apply:V20` ⊥ applies: it guards the DESTRUCTIVE path, a counter deletes nothing, & `hook` is unattended ∴ a prompt hangs the harness `apply:V20` protects. `recall` counts NOTHING: the number ! mean LOADED. It ! survive CONCURRENT hooks -- one per tool call ∴ read-modify-write RACES. REJECTED: a second store (⊥ `ledger:V11`; two disagree -- `.:V8`); `hook` report-only (nothing counts).
V49: a DIALECT that cannot DELIVER at an event FAILS or SAYS SO, ⊥ emits a key the host ignores. MEASURED 2026-09-05: Codex `PreToolUse` accepts `permissionDecision` · `updatedInput` · `systemMessage` & ⊥ `additionalContext`, which is legal only at `SessionStart` · `SubagentStart` · `PostToolUse` ∴ rekall's CURRENT reply is a silent no-op on Codex -- exit 0, nothing loaded, nothing said. `.:V26` one level out: the rule there is that a SKIP ! BE SAID, & this is a skip wearing a successful exit. ∀ (agent, event) pair either RENDERS the injection or NAMES its refusal on stderr. The default agent is `claude` (`src:V47`) ∴ a Codex user who omits `--agent` gets the REFUSAL, ⊥ a silent no-op -- which is the whole difference this rule buys.
V58: `V49`'s refusal is SAID on stderr at exit 0, ⊥ a nonzero exit. This adapter sits in the request path of EVERY tool call ∴ a nonzero exit is ⊥ one bad report, it is the harness meeting an error on every action a person takes -- & the first fix anyone reaches for is deleting the hook line, which loses the delivery this rule was protecting. STDOUT stays a VALID EMPTY DECISION `{}` ∵ the harness parses it ∴ ⊥ a parse error on top of the refusal. `.:V26` is satisfied by the SAYING & ⊥ by the exiting: the skip is visible either way, & only one of the two costs the user their tool call. The (agent, event) pairs this crate has MEASURED are the only ones it renders: `claude` at any event takes `hookSpecificOutput.additionalContext` (RUNNING, this repo, 2026-09-05), `codex` at `PreToolUse` takes `systemMessage`. ∀ OTHER pair REFUSES & NAMES what was measured -- ⊥ a guess at an envelope nobody here has run, ∵ a shape guessed right is indistinguishable from one guessed wrong until it silently drops a skill.

## §T TASKS

id|status|task|cites
T39|x|`hook` FIRES an `M` rule that carries a trigger; empty block = gate-only; ADVISES ⊥ blocks, bounded time|V37,`.:V38`,`.:V2`,`.:T3`
T57|x|`hook`'s situation TEXT carries the TOOL INPUT, ⊥ `prompt` alone; `recall` & `hook` agree on ONE payload in a test|`.:V18`,B7

## §B BUGS

id|date|cause|fix
B7|2026-08-24|`hook` built the situation TEXT from `prompt` ALONE ∴ a `word` trigger could ⊥ EVER match a TOOL CALL -- the only event it runs on. MEASURED on this crate's FIRST `S` extraction: `recall "cargo test" --tool Bash` said `load`, the same payload through `hook` said `{}`. `.:V18`'s named failure, VERBATIM: "each looks correct alone, & the divergence only shows where a skill fails to load in production but `recall` swears it would". ⊥ two matchers -- ONE matcher fed two different SITUATIONS, which `.:V18` ⊥ say out loud|`.:V18`,T57
