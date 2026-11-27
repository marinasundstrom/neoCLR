# Rebuilt implementation audit and imported enum conversion gap — 2026-11-27

The Raven driver was rebuilt against the symbol-authored init API. Four complete
implementation projects were rebuilt from unchanged source against the full extended
core and existing abstraction outputs. Every project still fails before metadata
writing; logs, exact commands and exit codes are under implementation-libraries/.

| Library | Current first failure |
| --- | --- |
| Configuration | ConfigurationKeys.rvn:50, keys.Count; BoundMemberAccessExpression |
| DI | Services.rvn:105, registrations.Count; BoundMemberAccessExpression |
| Logging | DefaultLoggerFactory.rvn:195, factory.Active or targets.Count member access; BoundMemberAccessExpression |
| Options | DefaultOptions.rvn:45, HashMap.Find; supported symbol-only callable contract required |

Logging's first location changed from the preceding FileLoggerProvider generic-call
failure. This is not proof that all earlier methods or generic virtual calls are now
supported. No compiler changes are made to bypass correct metadata flags. Existing
compiler-integration ownership and full-library qualification gates remain open.

## Confirmed next metadata gap

The saved public API probe defines an Int32 enum in a provider and creates an explicit
CreateEnumReference in its consumer. ConvertToEnum and ConvertFromEnum author normally.
The ordinary CLI writer output executes on .NET and returns 42. The extended writer
rejects with `extended enum conversions require a local enum`.

The unchanged Raven probe casts 42 to the full core's System.StringComparison and
back to int. Its ExtendedCli project reaches the same writer rejection (NEOMETA003),
so this gap is independently confirmed through Raven rather than inferred from a
writer guard. The Native control compiles and returns 42 in both execution engines
with the matching native System.Runtime. Undefined enum values remain permitted;
no range validation or semantic change is proposed.

An initial native control run with extended core failed module-identity resolution.
Using the matching native core establishes the control; it does not establish
mixed-format load interoperability. Both cores and compiler artifacts are hashed.

## Next bounded implementation

Preserve standard CLI I4 evaluation semantics for imported Int32 enum conversions,
locals, arguments and returns. Reuse provider-scoped enum classification already used
for attribute validation, rather than copying nominal definitions or inventing a
new instruction/feature bit. Extended emission should erase the nominal conversion
pseudo-operations just as it does for local enums. Lowering must distinguish nominal
storage from the I4 evaluation stack on both sides of imports.

Test named and undefined values, negative/boundary values, exact provider identity and
wrong-category rejection, then repeat this Raven consumer in both engines. Imported
enum boxing, type tests and managed-address storage have separate existing guards;
this audit does not claim them implemented or qualified. Imported enum signatures and
attribute constants already have supported paths, so this is not a blanket absence
of enum imports. These are next actions, not completed work.

## Reproduce

From the neoCLR root, run implementation-libraries/run-audit.py with the repository
.NET SDK environment. It creates isolated projects under
 target/cli-implementation-rebuilt-20261127 and captures all four first failures.

Copy the enum probe/project files to target/cli-imported-enum-audit-20261127 (C# files
under probe/). Run dotnet run --project .../probe. Compile Consumer.rvnproj and
NativeControl.rvnproj with rvnc.dll neoclr --project. Their only format distinction
is RavenNeoClrOutputFormat, with distinct output names to retain both results.
Run ImportedEnumNativeControl.dll using the native System.Runtime in sha256.txt as
--module and --object-root, with --system
 target/cli-full-core-qualification-20261126/Seed.neoil.
Interpreter uses --execution interpreter --show-result. Native uses --execution jit
--jit-compiler target/debug/neoclr-codegen --jit-host
 target/structural-value-20261114/staging-final/bundle/bin/neoclr-jit-host.dylib.

No executable implementation, API, Runtime Contract or format-default changes in
this audit. No broad suite or website build was needed. Full-library compilation,
remaining metadata mappings, default-format cleanup and final handoff remain open.
