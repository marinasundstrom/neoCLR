# Archived branch comparison — 2026-12-10

## Scope and revisions

This records the initial read-only comparison. The subsequently authorized
[integration and validation](../managed-reference-locals-20261210/README.md)
implements the identified follow-up; the findings below preserve the audit checkpoint.

- neoCLR main/origin/main: `b27bb95f8`.
- Raven local main: `9b3dabcfb`.
- Raven bootstrap branch `codex/raven-compiler-port`: `9d8411269`.
- Raven origin was fetched before comparison. Local bootstrap work also contains
  uncommitted optional-parameter changes; these were inspected as working-tree
  evidence and left untouched. The neoCLR parameter-default worktree was untouched.
- Raven main has zero commits absent from the bootstrap branch; the bootstrap
  branch has 645 commits beyond main. This establishes main-to-port ancestry,
  not completion of the port or qualification of all target behavior.

## Managed-reference locals: still missing from neoCLR main

Archive: `archive/2026-12-10/raven-constructor-delegation`, `ed3bcf4c2`.
The unique commit admits managed-reference locals, projects standard CLI BYREF
local signatures, admits them in the native metadata reader, and tests alias
mutation. Its constructor-delegation predecessors are already ancestors of main.

The current bootstrap branch contains Raven `26cd46d60` (implicit Index access
with captured indexer locations); Raven main does not contain that commit.
Current portable lowering admits compiler-generated reference locals under
`AllowsManagedReferences`. `NeoClrTypeMapper.Map` maps `IsByReference` to
`SignatureType.ByReference`, and `NeoClrLinearMethodBuilder.DeclareLocal` forwards
that signature to the external neoCLR metadata builder. The adapter references
`$(NeoClrMetadataProject)`, so its behavior depends on the selected dependency.
This is a coupled Raven/neoCLR contract, not an isolated obsolete writer patch.

Raven's `docs/compiler/neoclr-cli-bridge.md`, under “Implicit Index access:
captured mutable locations”, and its `raven-port-progress.md` explicitly name
`ed3bcf4c2` as the required metadata dependency. Current neoCLR main still:

- validates local declarations without `allowByReference`;
- emits local signatures without the BYREF marker;
- rejects native ByRef local signatures;
- asserts rejection of a by-reference local in `ByReferenceChecks`.

A fresh minimal net10.0 consumer referencing the current neoCLR metadata project
created an ordinary Int32 local, then attempted
`DeclareLocal(SignatureType.ByReference(PrimitiveType.Int32))`:

```text
PASS ordinary Int32 local
CONFIRMED by-reference local rejected: managed references require supported method parameter storage
```

This confirms the authoring gap only; it is not native execution validation.
The archived interpreter result 42 and CLR/native round-trip results remain
historical evidence, not proof against current main.

**Disposition:** bring the substance of this fix into neoCLR main as a focused
integration change supporting the existing bootstrap compiler. Revalidate alias
mutation, CLI/native round-tripping, invalid-reference controls and the Raven
captured struct-indexer consumer with the matching rebuilt dependency. Validate
current native execution separately; do not infer JIT/AOT qualification from the
old interpreter result. Update API/bridge documentation for the implemented
contract. No compiler feature needs to be restored from this neoCLR archive.
This audit identifies the required follow-up; it does not implement it.

## Consolidation documentation: no implementation to restore

Archive: `archive/2026-12-10/raven-two-target-integration`, `6ed729907`.
This unique commit changes only AGENTS.md, changelog, conversation history and
bridge documentation. Its policy wording has been superseded by current target
ownership instructions. Raven main and the bootstrap branch already retain the
substantive October consolidation record in
`docs/compiler/architecture/target-reconciliation-2026-10.md`, including the
2,034 runtime executions, 208 import/incremental tests and 270 language-server
passes (three skips), plus target boundaries and semantic gaps.

**Disposition:** do not cherry-pick the old document wholesale or restore its
old policy/status wording. The archive and this audit preserve the provenance;
no missing implementation is hidden in this commit. Historical validation is not
current bootstrap or native-target qualification.

## Bootstrap validation and roadmap correction

Raven's `raven-port-progress.md`, “Main reconciliation (2026-12-02; validated
2026-12-03)”, records 4,428 Raven parity and 4,364 C# parity passes and declares
the main-to-port gate complete. Commit `e2b235aaf` records the successful parity;
`b6eefa27f` merges main into the port. These are retained reported results, not
reruns in this audit. Tests ran on .NET 11; the record explicitly excludes native
neoCLR execution qualification. Recent working-tree optional-parameter evidence
also explicitly describes .NET 11 validation, not native execution/encoding.
Some tests exercise neoCLR binding/policy contracts on the .NET host; that does
not amount to executing emitted programs on neoCLR.

The bootstrap procedure says to continue metadata integration as gaps arise
within porting/stabilization and to merge the port back to Raven main only after
completion and validation. Therefore neoCLR's pending December 2 main-to-port
gate was stale. Completion of that intermediate gate must not be confused with
final port-to-main integration or a working self-hosted neoCLR compiler.

The author clarified that both projects evolved together: neoCLR changes support
Raven's target, while current Raven bootstrapping primarily validates .NET.
That distinction explains why this missing native metadata dependency can coexist
with passing bootstrap parity tests.
