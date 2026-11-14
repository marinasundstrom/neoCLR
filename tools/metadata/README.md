# C# metadata API and persistence

**Direction, 2026-11-14:** This library is intended to become `NeoCLR.Metadata`,
the supported Cecil-like reader/writer API used by the C# Raven compiler and a
reference for a future neoCLR-hosted implementation. The current project/namespace
name remains during migration. Existing definition, authoring and introspection
views are the semantic API; wire-format changes should stay behind those views.

The [extended CLI v1 persistence profile](../../docs/design/extended-cli-v1.md)
provides explicit `WriteExtendedCliAssembly` output and version-aware reads through
`AssemblyDefinition`. It covers namespace functions, scoped imports and nested named
tuples, Int32/Boolean structural unions and empty-local-interface intersections without changing Raven's syntax or default producer format. Unsupported
producer metadata fails; old formats remain supported. Structural TypeSpec rows and
ldtoken now use the same grammar, with immutable token/signature views in the C# API.
Standard Param rows preserve argument names. Raven main can explicitly select this
output for bounded forwarding libraries; see [the tested sample](../../samples/metadata-forwarding/README.md). Earlier experiments below
are historical context, not the intended permanent status of this API.


`NeoCLR.Metadata.Experimental` is the first .NET-hosted reusable format library for
future Raven symbol-loader and code-generation adapters. `MetadataConformance` is a
separate executable consumer. Both target .NET 10, are non-packable and depend only
on the platform libraries; neither requires Raven or Mono.Cecil.

The Cecil-style API remains an independent library project. Raven's neoCLR target
will consume it through compiler-owned semantic-loader and emitter adapters. Format
code and metadata objects stay here; compiler symbols, lowering and target diagnostics
stay in Raven. The dependency is one-way, from that target to this library. The current
.NET compiler provider remains the default. Package distribution and a possible
repository split have not been selected.

The current library covers NEOX 0.1 envelope framing, immutable section ownership
and structural signature syntax/context validation, reference-table codecs and
explicit-catalog structural identity and synthesized-member contracts. MetadataProfile
provides typed Read/Create/Write entry points with owned documents and section-profile
validation. Bounded PE32 recognition/extraction, explicit AssemblyRef/TypeRef binding
and the emitted static-method MemberRef subset are implemented. The Model namespace
exposes assembly, type and callable declarations, alongside controlled PE/native writers.
Compiler adapters remain pending. It is not the future neoCLR guest metadata/Introspection/Emit
library. Names and contracts are experimental.

- [Complete API contract](../../api-docs/experimental-metadata.md)
- [Format design](../../docs/design/extended-cli-metadata.md)
- [Wire schemas and probe history](../../docs/experiments/extended-cli-metadata/README.md)

From the repository root:

```sh
python3 docs/experiments/extended-cli-metadata/verify_dotnet.py
python3 docs/experiments/extended-cli-metadata/verify_dotnet_signatures.py
python3 docs/experiments/extended-cli-metadata/verify_dotnet_references.py
python3 docs/experiments/extended-cli-metadata/verify_dotnet_members.py
python3 docs/experiments/extended-cli-metadata/verify_dotnet_profiles.py
python3 docs/experiments/extended-cli-metadata/verify_dotnet_artifacts.py
python3 docs/experiments/extended-cli-metadata/verify_dotnet_model.py
```

The verifier builds the library/consumer, runs ownership and writer checks, cross-reads
four existing fixtures and independent .NET emission, and compares malformed-input
rejection with Python. Output binaries go under `target/extended-cli-metadata`; a
versioned evidence record goes beside the existing experiment records. No package is
published or installed. Prefer focused conformance over unrelated runtime/website builds.

The signature consumer compares 14 positive payloads and 103 rejection vectors against
Python, including nominal syntax (without resolution), nested Self/generic contexts,
Function modes and no-result, and resource limits. TypeExpression preserves wire syntax;
it is not the eventual Raven symbol model or resolved neoCLR type identity.

The reference consumer compares 95 shared table/identity vectors, including 69
rejections. Catalog scopes are host-assigned, not physical CLI assembly identities.
Reference numbering is erased from resolved equality; declaring owners, Function
contracts and array storage remain significant. General PE support and actual CLI
declaration loading remain separate work.

The member consumer compares 49 shared vectors: 14 derived contracts, five identity
comparisons and 30 rejections. Array length returns native unsigned, tuple projection/
deconstruction preserve element contracts, and Function invocation preserves modes
and no-result. Descriptors have no runtime invocation or dispatch capability.

The profile consumer covers 36 shared cases (29 rejections), independent typed
emission, optional preservation, ownership and explicit catalog failures. The facade
is a foundation for a later Raven compiler adapter; general assembly IO is pending.
A Raven port may underpin Metadata Introspection, with shared conformance contracts.

The artifact reader requires recognized extended input by default, with explicit
ordinary classification available. Fifty shared cases pass, including 44 rejections.
Support is bounded unsigned IL-only PE32, not a general loader or verifier.
The [Cecil-inspired object model direction](../../docs/design/extended-cli-metadata.md#cecil-inspired-object-model-direction-2026-09-30)
is now the selected primary compiler abstraction; the existing profile/codec APIs remain lower layers.

The model consumer reads a generated generic/nested Unicode fixture through owned
AssemblyDefinition/ModuleDefinition/TypeDefinition/TypeReference objects. It checks
snapshot-local resolution, absence of input/reader lifetime coupling, and malformed
CLI tables even with valid extension binding. Nominal cross-module resolution and controlled new-assembly writing now exist; general
rewriting remains pending.


The Cecil-like model is the selected primary compiler abstraction for metadata and PE
manipulation. Reading, explicit nominal resolution and a bounded editable PE producer
exist; general import, declaration mutation and arbitrary rewriting remain pending. Adaptations to neoCLR are intentional, not a
promise of Cecil source compatibility.

Run the dedicated C# contract tests independently of the Python conformance drivers:

```sh
dotnet run --project tools/metadata/NeoCLR.Metadata.Experimental.Tests/NeoCLR.Metadata.Experimental.Tests.csproj --no-launch-profile
```

This is an executable test runner (nonzero exit on failure), not a dotnet-test discovery
project. Its 21 contract groups generate PE metadata in C#, exercise exact identities and resolver
contracts, and cover invalid inputs, limits and ownership. It uses only .NET platform
libraries and the project under test.


## Compiler producer baseline

Physical TypeRef resolution supports local, assembly and nested scopes. Controlled
AssemblyBuilder/TypeBuilder/MethodBuilder objects emit new ordinary CLI PE assemblies
with static Int32 methods, validated linear bodies and imported cross-assembly calls.
Fourteen C# contract groups cover the model and writer. The runtime integration runner
emits an application/library pair and requires neoCLR verification plus exit code 42:

```sh
dotnet run --project tools/metadata/NeoCLR.Metadata.Experimental.Tests -- \
  --runtime-integration /path/to/neoclr /path/to/Probe.dll \
  /path/to/NeoCLR.CoreProbe.dll /path/to/System.neoil /fresh/output
```

Use matching bridge/core and composed Raven System inputs. The test serializes the
bridge output to native JSON and loads it in neoCLR; no hand-authored application IL
or JSON is substituted. This establishes the existing Raven bridge route, not direct
PE/#Neo runtime loading. The writer's deliberately bounded subset and every public
member are described in the API reference. General rewriting and wider codegen remain
pending rather than silently dropping unsupported metadata.

## Direct native producer and top-level functions

`AssemblyBuilder.AddFunction` creates a function with no declaring type.
`WriteNativeAssembly()` emits the current native format-5 assembly directly, including
cross-assembly top-level calls. `Write()` still emits PE; local globals map to CLI
`<Module>` methods, while cross-assembly global calls are explicitly unsupported there.

```sh
dotnet run --project tools/metadata/NeoCLR.Metadata.Experimental.Tests -- \
  --native-integration target/debug/neoclr target/metadata-native-proof
```

Use a fresh output directory. This C# test directly loads the API-produced native
application and library, verifies them and executes to 42; it also rejects missing and
wrong-revision dependencies. No bridge is used. See the [API reference](../../api-docs/experimental-metadata.md#controlled-pe-and-native-assembly-construction)
for ownership, limits and transport details. The 21 contract groups additionally check
CLI global-method rows and native ownership. This is a compiler/backend baseline for
the bounded Int32 subset, not complete NEOX structural execution or Raven integration.

The PE reader exposes `ModuleDefinition.Methods` (all rows), `Functions` (top-level
functions), `TypeDefinition.Methods`, `GetMethodDefinition` and `AssemblyDefinition.EntryPoint`.
`MethodDefinition` retains flags and owned CLI signature bytes, with explicit recognition
of the emitted static Int32/no-result subset. General signatures remain opaque; bodies
and general signature/member import remain pending. Physical MemberRefs now resolve
the writer's static Int32/no-result method subset through explicit dependencies. See the manual API reference for
ownership and reader resource bounds.


## Raven consumer, first stage

Raven's `tools/NeoClrMetadataProbe` at commit `7e18edb66` on
`codex/metadata-consumer` consumes this project through an explicit
`NeoClrMetadataProject` project-reference property. Its source program binds against
an API-produced PE dependency through the existing .NET provider, then its operations
adapter emits a native application through this API. neoCLR verifies/runs the resulting
application and dependency with result 42. [Recorded evidence](../../docs/experiments/extended-cli-metadata/raven-compiler-validation.json).

This is an independent compiler-side consumer, not Raven code moved into this library.
It is not yet an installed native loader/emitter target. Production target composition,
native metadata symbol loading and wider signatures remain staged follow-ups. The
consumer also checks unsupported operators and compiler binding failures.

Read-only callable imports now let compiler consumers emit PE/native calls without
the dependency builder graph. See the [host API reference](../../api-docs/experimental-metadata.md#importing-a-read-only-callable-development).

The native declaration reader now projects compiler-only PE references from the
writer's format-5 output. Bodies stay opaque; execute only the original native artifact.
See the host API reference for strict bounds and the temporary input bridge contract.

## Direct native metadata containers

`RuntimeAssemblyContainer.Write(nativeBytes, core)` embeds the authoritative native
format-5 payload in a required PE/#Neo execution section. `Read` retrieves owned native
bytes; `ReadCliProjection` supplies a Cecil-style snapshot of the reference declarations.
The same PE file can be a Raven compiler reference and a neoCLR runtime input.
Schema 1 contains JSON. `WriteBinary` normally selects schema 2 (bounded CBOR), which the
runtime decodes directly without JSON parsing. Read/ReadCliProjection accept both.
See the [load comparison](../../docs/experiments/extended-cli-metadata/binary-loading.md);
indexed tables and broader signature coverage remain future work.

```sh
cargo build
dotnet run --project tools/metadata/NeoCLR.Metadata.Experimental.Tests -- \
  --container-integration target/debug/neoclr target/extended-cli-metadata/container
cargo test --test metadata_container
```

The compiler-side `EmitMetadataAssembly` and the two-library acceptance case live on
Raven's `codex/metadata-consumer`. See the [public API contract](../../api-docs/experimental-metadata.md#runtimeassemblycontainer).


### Existing native JSON bootstrap

```sh
# Assemble the current source manifest (including checked-in generated Raven IL).
target/debug/neoclr assemble runtime/legacy/bootstrap/System.neoil target/System.neo.json
dotnet run --project tools/metadata/NeoCLR.Metadata.Translate -- target/System.neo.json target/System.neox
target/debug/neoclr verify target/System.neox
target/debug/neoclr run examples/hello.neoil --system target/System.neox
```

The translator now emits required standalone schema 3 (32 MiB JSON / 8 MiB binary,
full UInt64 operands); older schema-2-only runtimes reject it. The C# WriteBinary API
remains available for schema-2 compatibility. The translator creates a new output file and refuses overwrites. It uses the independent
NativeModuleContainer API; runtime validation is a separate required step. These are
standalone native containers, not PE references. The checked-in `runtime/legacy/raven/generated/*.json`
files are bootstrap manifests, not format-5 executable modules, and are rejected.

Run the C# full-library and generic dependency consumer check from the repository root
with a fresh output directory (the assembler refuses overwriting artifacts):

```sh
dotnet run --project tools/metadata/NeoCLR.Metadata.Experimental.Tests -- \
  --module-integration target/debug/neoclr target/extended-cli-metadata/native-module-bootstrap
```

Direct Raven source compilation through the new emitter and broad compiler symbol
import are subsequent milestones. Translation preserves the existing pipeline output
as a regression baseline for those compiler changes, not independent proof of its semantics.


### Direct neoil assembly

`neoclr assemble input.neoil output.neox --format neox` now writes schema 3 directly
from the native model, without JSON. The separate .NET API can read these assemblies;
`NeoCLR.Metadata.Experimental.Tests --compare-native <assembly.neox> <baseline.json>`
compares all values through that independent reader. See the
[direct assembler consumer](../../docs/experiments/extended-cli-metadata/direct-assembly.md).

### Imported reference-type signatures

The producer supports explicit public external reference-type imports and generic
constructions, with standard CLI TypeRef/TypeSpec and native dependency identity.
Run the C# contract groups normally, or verify the separate binary library/application:

```sh
dotnet run --project tools/metadata/NeoCLR.Metadata.Experimental.Tests -- \
  --imported-type-integration /absolute/path/to/neoclr /tmp/fresh-imported-types
```

The runtime case returns 42 with Box<consumer Order>, interface references, fields,
scoped generic forwarding, defaults and array operands. This is signature support;
imported constructors/members and translated-System linkage remain pending. See
[the API reference](../../api-docs/experimental-metadata.md#imported-type-signatures-development-2026-10-01).


The graph-based `WriteBinary` overload selects existing schema 3 when a Double
literal's raw bits require UInt64. The native-bytes overload remains schema 2.
Single/Double signatures, literal overloads on `IILGenerator`, conversions and their
validation are documented in the [public API reference](../../api-docs/experimental-metadata.md#floating-point-signatures-and-il-generation-development-2026-10-04).

### Finalizing a retained bootstrap catalog (development)

`NeoCLR.Metadata.Translate <source.json> <output.neox> --reference <native-artifact>`
adds an explicit module/revision dependency read from a PE/#Neo or NEOX artifact through
metadata reader APIs. Repeat `--reference` for distinct dependencies. Each must have an
explicit revision; missing, malformed, duplicate and self references reject before
output creation. Existing references are preserved. This does not resolve signatures,
load dependencies implicitly, or prove runtime validity. Normal two-argument translation
is unchanged.

`audit-native-bootstrap.py --case full-owned-handle` emits `System.neox` for compilation
and, after successful source compilation, `System.runtime.neox` for execution. The latter
explicitly depends on the emitted owner; hashes and finalization commands are recorded.
Use `verify_retained_catalog.py` to verify the load set and execute a control, including
wrong-revision and failed-publication cases. See the
[bootstrap catalog evidence](../../docs/experiments/extended-cli-metadata/retained-catalog-2026-10-07.md).

Native erased-result inspection is available through `Emit(OpCode.ValueIs, type)`
and `Emit(OpCode.ValueUnpack, type)`. Both require an erased Value input; only the
first returns Boolean. Extraction faults on a mismatched tag. Executable CLI
emission rejects these native storage operations. Run the focused metadata test
mode `--erased-values <fresh-directory>` for admission and round-trip checks.

### Initialization-only property accessors (development)

`PropertyDefinition` and `TypeBuilder.AddProperty` accept the optional trailing
`isInitOnly` Boolean (default false). True requires an instance setter and preserves
all normal ownership/signature checks. Immutable `PropertyDefinition.IsInitOnly`
and introspection `PropertyInfo.IsInitOnly` expose the native fact. Both containers
retain it; CLI projection writes the setter-return `IsExternalInit` modreq, which
the CLI property reader recognizes. Native imports retain it in CLI member references.
The ordinary-call API remains usable: this is a source restriction, not a runtime
freeze. See [the contract and validation](../../docs/init-accessors.md).


## Temporary source-runtime bootstrap preparation

The Translate executable also accepts
`--prepare-source-attribute-core INPUT.dll OUTPUT.dll`. This explicit development
mode uses Mono.Cecil to remove the temporary System.AttributeTargets and
System.AttributeUsageAttribute declarations and their type-level policy annotations
from a selected primitive CLI core. It rejects retained signatures using either
removed type, refuses input/output identity and existing outputs, and never loads
or executes the assembly. It is intended only for the primitive core used by
`prepare-native-bootstrap.py`; it is not a general assembly trimmer. The reusable
metadata library remains independent of Mono.Cecil. Native source libraries replace
these declarations; the complete API reference remains separate and unchanged by
this preparation. See the [consumer and limits](../../docs/experiments/attribute-usage/README.md).


Nested generic class authoring and generic enclosing scopes are now supported.
See the [API contract](../../api-docs/experimental-metadata.md#nested-generic-lexical-owners-development-2026-10-11).
Run the focused `--generic-nested-types` contract group for CLI execution, native
round-trip and translated dependency scope validation.

### Static storage authoring (development, 2026-10-14)

`TypeBuilder.AddField(..., isStatic: true)` places the field in `StaticFields`,
separate from instance `Fields`. `LoadField`/`StoreField` select static opcodes
from the operand's storage kind; constructed references retain the closed owner.
`CreateFieldReference(..., isStatic: true)` asserts a static ordinal (not an
instance offset). Imported definitions preserve CLI Static and InitOnly flags.

Native rows use `static_fields`; CLI output uses ordinary static field opcodes.
Only default storage and later mutable assignment are admitted in this slice.
There is no type-initializer execution or static readonly initialization yet;
readonly stores, static field addresses and custom attributes on static fields
are rejected. See [runtime storage](../../docs/runtime-static-storage.md).

Focused check: `dotnet run --project tools/metadata/NeoCLR.Metadata.Experimental.Tests -- --static-fields`.


### Branch-only reference composition reads (2026-10-14)

`AssemblyDefinition.ReadNativeAssembly(image, allowExperimentalCompositions: true)`
reads bounded native Union/Intersection free-function signatures as immutable
`SignatureType.Composition` descriptors. The default overload remains unchanged;
ordinary callable import, authored storage and compound CLI projection are rejected.
`ImportExperimentalCompositionReference` now offers a separate native-only callable
import path preserving exact descriptors and output-owned nominal identities.
The host verifier supports equivalent compound stack values between calls; it does
not yet prove nominal/compound conversions. Raven source emission remains gated. See the
[manual API contract](../../api-docs/experimental-metadata.md#read-only-reference-compositions-experiment-2026-10-14)
and run `dotnet run --project tools/metadata/NeoCLR.Metadata.Experimental.Tests -- --reference-compositions`
from the repository root for the focused checks.

Run `dotnet run --project tools/metadata/NeoCLR.Metadata.Experimental.Tests -- --composition-imports <output-directory>`
to check the import/serialization gates and write three native provider/caller pairs
for the opt-in interpreter. See the experiment's reproducible execution commands.


### Native interface variance inspection (development)

Native snapshots expose `TypeDefinition.GenericParameterVariance` and
`GenericParameterTypeInfo.Variance`. Missing native annotations normalize to invariant;
CLI snapshots and authored generic definitions retain annotations too. Snapshot writes
preserve original bytes. `TypeBuilder.SetVariance` enables explicit annotations, with
write-time polarity validation and native/CLI emission. Emission imports and CLI
projections preserve annotations; native bindings reject conflicting declarations.
Call-site conversions remain a separate validation layer. See the [manual API reference](../../api-docs/experimental-metadata.md#read-only-variance-api--development).

Run the bounded checks with
`dotnet run --project tools/metadata/NeoCLR.Metadata.Experimental.Tests -- --interface-variance`.


### Managed array addresses (2026-10-16)

The typed `Emit` overload now accepts `OpCode.Ldelema`, producing a managed element
reference with normal null/bounds checks. CLI and native output use the standard
existing instruction. See the [host API reference](../../api-docs/experimental-metadata.md#managed-array-element-addresses-development-2026-10-16).
Run the focused check with a fresh output directory:

```sh
dotnet run --project tools/metadata/NeoCLR.Metadata.Experimental.Tests -- \
  --array-address-integration target/debug/neoclr target/array-address-check
```


### Checked arithmetic authoring (2026-10-16)

The operand-free `Emit` overload accepts `Add_Ovf`, `Sub_Ovf`, `Mul_Ovf` and their
`_Un` forms, with matching integer stack validation and standard CLI/native
encoding. Signedness comes from the opcode. This enables compiler emission of
checked operations; it does not add Raven checked syntax or numeric conversions.
See the [host reference](../../api-docs/experimental-metadata.md#checked-integer-arithmetic-development-2026-10-16)
and [execution evidence](../../docs/validation/checked-arithmetic/README.md).

```sh
dotnet run --project tools/metadata/NeoCLR.Metadata.Experimental.Tests -- \
  --checked-arithmetic target/checked-arithmetic-images
```

The output directory must be fresh. Omitting it runs the CLI execution and native
write validation without saving images. The check is also in the normal SDK suite.

Checked conversions are also available through all 20 Conv_Ovf_* codes. Run
`--checked-conversions [fresh-output]` for the .NET/native-emission matrix.
The interpreter and native JIT/AOT now support these operations; see the qualified platform scope. See the
[conversion qualification](../../docs/validation/checked-conversions/README.md).

### Native generic composition imports (2026-10-21)

The explicit `ImportExperimentalCompositionReference` path now accepts native static
methods (including generic extension methods) as well as free functions. Generic
class, value-type and interface wrappers retain composed arguments through the
ordinary checked generic construction/substitution path. This repairs the
`HttpClientJsonExtensions.GetFromJson<T>` import of
`Task<Result<T, HttpError | JsonError>>`; the public HTTP API is unchanged.
Default imports still reject compositions. Generic closure involving composed
storage still requires `EnableExperimentalCompositionStorage`, and normal access,
arity, constraints, nesting limits and provider identity checks remain in force.
Instance composition-call import is not introduced by this change.

This is a native metadata SDK correction, with no CLI projection, Runtime Contract
configuration or ABI change. The existing explicit Raven native backend owns
selection of this import path; ordinary .NET compilation is unchanged. SDK
composition-import and authored-composition tests pass, and the freshly compiled
HTTP client/server pass interpreter end-to-end requests (including UTF-8 JSON and
invalid input). Fresh packaged SDK/JIT qualification remains separate.

## Return custom attributes (development, 2026-10-28)

`MethodDefinition.ReturnCustomAttributes` is a mutable collection on authored methods
and read-only on loaded definitions. `Introspection.MethodInfo.GetReturnCustomAttributes()`
provides metadata-only discovery. CLI output uses the sequence-zero Param row;
native output uses optional `origin.return_token` and matching attribute target tokens.
Roundtrip, reference projection and malformed-target checks run with
`dotnet run --project tools/metadata/NeoCLR.Metadata.Experimental.Tests -- --return-attributes`.

Native emission now preserves custom attributes on ordinary static fields, using
existing exact field tokens. Literal/enum-field annotations remain outside this
writer extension. `--storage-attributes` tests instance/static fields and properties
through native/CLI reading, projection and introspection.

## Generic parameter custom attributes (development, 2026-10-28)

TypeDefinition and MethodDefinition expose `GetGenericParameterCustomAttributes`
by ordinal, with mutable authored/read-only loaded collections. Generic parameter
introspection exposes `GetCustomAttributes`. Native/CLI read, write and reference
projection preserve attributes through optional GenericParam origin tokens.
See the [API contract](../../api-docs/experimental-metadata.md#generic-parameter-custom-attributes-development-2026-10-28).
Run `--generic-attributes` for roundtrip, immutability and malformed-identity checks.

Development update (2026-11-14): extended CLI vector/jagged signatures now use
standard SZARRAY and TypeSpec rows, preserving existing array references. Raven
main's `--extended-cli` vector forwarder is qualified in both engines; the subsequent Raven emitter follow-up also admits jagged callable imports
using recursive vector checks. Multidimensional ARRAY shapes and
array-view/type-system changes are outside this slice.

`--extended-modules <output>` in the metadata test driver checks explicit, empty
and global declaration-module persistence plus malformed manifests. Extended CLI
now admits DefineModule through required #Nex bit 0x10; ordinary CLI Module rows
retain their physical-image meaning. Raven namespaced forwarding is qualified in
both engines; no language semantics change.

The metadata test driver `--extended-locals <output>` qualifies standard typed
local signatures, snapshot preservation and invalid/unassigned-local rejection.
Raven scalar/tuple consumers run in both engines. StandAloneSig is ordinary CLI
metadata; no new extension bit or public API signature is introduced.
