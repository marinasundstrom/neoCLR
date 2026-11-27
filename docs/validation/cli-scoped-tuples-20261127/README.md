# Open tuple element boundary audit (2026-11-27)

This is a rejected migration experiment, not an implemented feature or proposed
semantic contract. Production reader/writer/runtime sources were restored afterwards.

`tests/structural_tuples.rs::tuple_substitution_traverses_both_generic_scopes_and_self`
proves structural substitution mechanics, but does not establish executable admission.
A provisional metadata patch admitted method/type parameters inside tuples, propagated
those parameters through generic calls and tuple instruction checks, and admitted scope
in tuple TypeSpecs and synthetic field/constructor MemberRefs. Host snapshot and invalid
MVAR tests passed, as did the focused Rust reader test. Those successes were insufficient.

The Raven sample compiled to Native using that provisional bridge. Both interpreter
and JIT modes rejected program validation with:
`tuple elements require closed scalar, nominal or tuple types`.
`src/vm.rs` explicitly rejects symbolic tuple elements in `check_type_context_seen`.
The runtime verification rule was never changed during this experiment, so Native
rejection establishes that this is not solely a persistence gap.

Open tuple elements would require a deliberate extension of currently admitted runtime
semantics, outside this migration's preserve-semantics direction. Keep the closed-tuple
API/runtime contract and defer the extension to later type-system work. Standard CLI
VAR/MVAR encoding remains a possible future mapping, not a shipped capability.
The preceding generic-free-function slice with closed tuple elements remains valid.

Evidence: `Consumer.rvn`, commands/results and both rejection logs. `exploratory.patch`
records the discarded changes for diagnosis only; it must not be applied as a supported
fix. It includes a test referencing generated binary fixtures that were not retained.
No production sources or API contracts change in this audit commit. Full-library,
default-format and handoff gates remain open. The next migration audit should prioritize
already admitted shapes and metadata facade gaps rather than symbolic tuple expansion.

`restored-runtime-results.json` repeats both rejections after rebuilding the committed
runtime sources; matching executable and input-image hashes are retained. The metadata
bridge beside Raven was also restored.
