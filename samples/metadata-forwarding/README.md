# Raven forwarding through extended CLI metadata

Development sample, 2026-11-14. Both sources are compiled by Raven main targeting
neoCLR. `Forward.rvn` forwards a nested tuple; `ForwardUnion.rvn` forwards either
Int32 or Boolean. Their dependencies are the C#-authored TypeSpec fixtures; no
synthetic tuple/union nominal carrier is introduced. Argument name `value` persists
in an ordinary Param row. Source semantics and native output defaults are unchanged.

Build Raven main against the matching neoCLR metadata project, then select the new
persistence path explicitly (output paths must not already exist):

```sh
dotnet /path/to/rvnc.dll neoclr --extended-cli --library \
  --native-core-reference /path/to/bundle/lib/System.Runtime.dll \
  --reference tests/fixtures/cli-typespec/tuple-library.dll \
  -o /fresh/output/TupleConsumer.dll samples/metadata-forwarding/Forward.rvn

dotnet /path/to/rvnc.dll neoclr --extended-cli --library \
  --native-core-reference /path/to/bundle/lib/System.Runtime.dll \
  --reference tests/fixtures/cli-typespec/union-library.dll \
  -o /fresh/output/UnionConsumer.dll samples/metadata-forwarding/ForwardUnion.rvn
```

The checked-in compiler outputs are in `tests/fixtures/raven-extended-cli`. Runtime
hosts construct the input values, call these Raven functions and verify the results:

```sh
cargo test --test raven_extended_cli
cargo test -p neoclr-codegen --test linking raven_extended_cli_forwarders
```

The tuple host reads all three integers and returns 84. Both union alternatives
return 42. Execution is qualified in the interpreter and compiled arm64 host.
[Evidence and compiler hashes](../../docs/validation/raven-extended-cli-20261114/README.md).

These are libraries, not standalone applications. The bounded writer does not yet admit general bodies. The original sources use
global functions calling namespaced dependency functions; the later explicit-module
sample below also preserves source namespace/module manifests. Project-format selection, general tuple construction, parameter defaults,
nullable annotations and external interface references remain subsequent work.
The porting branch is not used or modified.

## Vector arrays

`ForwardArray.rvn` forwards `int[]` through `Example.Arrays.Echo` and `int[][]`
through `Example.Arrays.EchoJagged`. Build its supplier
with the metadata test driver's `--extended-arrays tests/fixtures/cli-arrays`, then:

```sh
dotnet /path/to/rvnc.dll neoclr --extended-cli --library \
  --native-core-reference /path/to/bundle/lib/System.Runtime.dll \
  --reference tests/fixtures/cli-arrays/array-library.dll \
  -o /fresh/output/ArrayConsumer.dll samples/metadata-forwarding/ForwardArray.rvn

cargo test --test cli_arrays
cargo test -p neoclr-codegen --test linking extended_cli_array_forwarders
```

Mutation after forwarding is visible through the original reference (result 42).
The jagged case replaces an outer slot through the returned reference and observes
it through the original outer array. Both engines execute the Raven forwarders.
[Jagged-import validation](../../docs/validation/raven-jagged-imports-20261114/README.md);
[earlier metadata qualification](../../docs/validation/extended-cli-arrays-20261114/README.md).

## Explicit logical modules

`ForwardModule.rvn` declares `Example.App.Forward` and an empty `Example.Empty`.
Build it against `tests/fixtures/cli-authoritative/tuple-library.dll` using the same
`--extended-cli --library` and native-core options above, with output name
`TupleConsumer.dll`. Use metadata/runtime readers supporting #Nex bit 0x10.

```sh
cargo test --test cli_extended_modules
cargo test -p neoclr-codegen --test linking raven_explicit_module
```

The nested-tuple result is 84 in both engines; logical names and the empty sibling
survive. No `Example` parent is synthesized. The ordinary CLI Module row continues
to describe the physical image. [Validation](../../docs/validation/extended-cli-modules-20261114/README.md).

## Typed locals

`ForwardLocals.rvn` uses scalar and structural-tuple locals. `Forward` stores the
result of Echo, reassigns it through another imported call, then returns it; Answer
returns an Int32 local. Compile with the same options and supplier as ForwardModule,
using output name TupleConsumer.dll and a fresh output directory.

```sh
cargo test --test cli_extended_locals
cargo test -p neoclr-codegen --test linking raven_typed_locals
```

The checked-in driver output uses standard local signatures; both engines return
84/42. [Validation](../../docs/validation/extended-cli-locals-20261114/README.md).


`Arithmetic.rvn` demonstrates parameterized Int32 addition, subtraction,
multiplication and negation through extended CLI output. The fixture tests ordinary
values and wrapping boundaries in interpreter and native arm64; see
[qualification](../../docs/validation/extended-cli-arithmetic-20261114/README.md).


Bitwise.rvn demonstrates parameterized Int32 bitwise operations and eager Boolean
AND/OR/XOR. [Qualification](../../docs/validation/extended-cli-bitwise-20261114/README.md)
covers masks, sign bits, complement and complete Boolean truth tables in both engines.


Shifts.rvn demonstrates parameterized Int32 left and signed-right shifts.
[Qualification](../../docs/validation/extended-cli-shifts-20261114/README.md)
compares native and extended output in both engines, including negative and
oversized counts under the existing five-bit masking rule.


Division.rvn demonstrates signed Int32 division/remainder. Its
[qualification](../../docs/validation/extended-cli-division-20261114/README.md)
compares native and extended output in both engines, including terminal faults.


Comparisons.rvn demonstrates Int32 equality/signed ordering, Boolean equality and
a Boolean local. [Qualification](../../docs/validation/extended-cli-comparisons-20261114/README.md)
compares native/extended Raven output and ordinary CLI Int32 results in both engines.


Booleans.rvn demonstrates literals, negation, <=/>=/!=, Boolean locals and calls.
[Qualification](../../docs/validation/cli-boolean-stack-20261114/README.md) compares
native and extended output in both engines while low-level tests exercise CLI
Boolean byte storage and Int32 evaluation semantics.


Branches.rvn demonstrates conditionals, early returns, loops, break/continue and
short-circuit expressions. [Qualification](../../docs/validation/cli-branches-20261114/README.md)
compares both persistence formats in both engines, including skipped and executed
divisions by zero. The reader additionally validates short branches and CFG joins.

`ComparisonBranches.rvn` exercises all six signed integer relations at conditional
branches. Native and extended fixtures execute in both engines; see
[validation](../../docs/validation/cli-comparison-branches-20261114/README.md).

`UnsignedBranches.rvn` tests UInt32 ordering across the sign bit, including locals,
calls and returns. See [both-engine evidence](../../docs/validation/cli-unsigned-branches-20261114/README.md).

`FloatingBranches.rvn` tests six relations for Single and Double, including NaN,
signed zero and infinities, with local/call boundaries. See
[both-engine evidence](../../docs/validation/cli-floating-branches-20261114/README.md).

`ReferenceBranches.rvn` checks array identity and null tests. The same source runs
on .NET and in both neoCLR engines; see [evidence](../../docs/validation/cli-reference-branches-20261114/README.md).

## Switch imports

`SwitchConsumer.rvn` imports the authored `Switches.dll` fixture and exercises real
CLI switch tables through calls, locals and conditionals. It does not force a change
to Raven match lowering. Select `--core-reference api-docs/reference/NeoCLR.CoreProbe.dll`
and `--reference tests/fixtures/cli-switch/Switches.dll` for extended output; native
output uses `tests/fixtures/cli-switch/native/Switches.dll`. The .NET fixture has a
static facade for ordinary imports. See [commands and results](../../docs/validation/cli-switch-20261114/README.md).

## Structural functions

`FunctionConsumer.rvn` forwards simple and nested managed callbacks imported from
`Functions.dll`. See [reproduction and engine evidence](../../docs/validation/cli-functions-20261116/README.md).

`CallbackConsumer.rvn` goes further: it binds a local function and an imported
function, then invokes callbacks directly inside extended CLI bodies. The same
source runs on .NET. [Commands and validation](../../docs/validation/cli-callbacks-20261120/README.md).

`SelfContracts.rvn` demonstrates interface-owned Self and Self[] signatures. Its
ownership JSON selects the existing Self runtime contract. See
[the qualified scope and commands](../../docs/validation/cli-self-20261120/README.md);
the dispatch host uses existing native IR until extended CLI callself is ported.

`InheritedSelfContracts.rvn` adds a diamond of local interface bases. Standard
InterfaceImpl rows retain the relationships; Self methods remain owned by Factory.
Its ownership JSON uses the same existing runtime contract. Both engines execute
an implementation of only Derived through the inherited Factory contract; the
implementation/dispatch host still uses native IR. See
[commands, evidence and remaining gaps](../../docs/validation/cli-inheritance-20261121/README.md).

`NominalContracts.rvn` demonstrates root classes and structs, intentional public
fields, constructors and static methods. StructMain mutates a copy and verifies the
original remains unchanged. The extended format preserves Object/ValueType ancestry;
[validation](../../docs/validation/cli-nominal-extended-20261121/README.md) records the
selected core and both execution engines.

`NominalContracts.rvn` also exercises direct class instance reads and mutable struct
instance calls; `StructInstanceMain` checks that mutating a copy preserves its source.
Both instance entry points return 42 in both engines.

`VirtualMain` calls a virtual method on the explicitly open Raven `Cell` class.
It returns 42 in both engines from the persisted standard `callvirt` body.

`DerivedMain` constructs `DerivedCell(17, 25)`, invokes through a `Cell` base view,
and returns 42 from the override using both inherited and declared fields.

`AbstractMain` constructs a concrete implementation of an abstract source through
an abstract intermediate override and invokes a base method that dispatches to Read.
The result is 42 in both engines.

`InterfaceMain` invokes the concrete override through an interface inherited from
ValueSource. `CellInterfaceMain` calls a nonvirtual implementation through ICellReader.
Both return 42 in both engines using standard InterfaceImpl/castclass/callvirt emission.

`ReferenceFieldMain` and `StructReferenceFieldMain` exercise class/interface fields,
shared object identity and independent struct field replacement. Both return 42 in
the interpreter and native engine.

The `NominalContracts.rvnproj` development fixture builds through
`rvnc neoclr --project samples/metadata-forwarding/NominalContracts.rvnproj`. It uses
the explicit test core and temporary `RavenNeoClrOutputFormat=ExtendedCli` selector;
it does not represent full class-library readiness. Extended CLI will become the
neoCLR target default after migration, with redundant selectors removed.

`Constants.rvn` is a constant-only module. Compile it as an extended CLI library,
then compile `ConstantConsumer.rvn` with `--reference <Constants.dll>`. Its
`ConstantImportMain` returns 42 in both engines without runtime constant storage.
`ConstantMain` in the nominal project also qualifies local inlining.

## Physical module attributes

`AssemblyAttributes.rvn` demonstrates distinct `[assembly: ...]` and `[module: ...]`
ownership; `AttributeDefinitions.rvn` supplies the marker definition. Compile the
marker against a source-built native core as a reference, then compile the consumer
with `--extended-cli`. The interpreter/native tests execute the consumer with explicit
faulting metadata dependencies, not the native reference assemblies: their hashed
legacy identities are not yet directly linkable to extended AssemblyRefs. This sample
qualifies metadata emission and inspection, not full-core migration. Exact commands
and restrictions: `docs/validation/cli-attributes-20261121/README.md`.

`LocalAttributes.rvn` demonstrates a locally declared marker with a MethodDef-backed
module annotation, plus explicit construction returning 42 through its field. Emit
with `--extended-cli --library --native-core-reference <source-built-core>`; runtime
tests use an explicit synthetic core while full-core persistence remains incomplete.
See `docs/validation/cli-local-attributes-20261121/README.md` for provenance and limits.

## String persistence

`Strings.rvn` uses standard String method/local signatures and Unicode literals,
including `\u0000`. Emit with `--extended-cli --library --native-core-reference` and
a source-built core reference. Interpreter tests check exact text; native tests consume
the exported result across an assembly boundary and use the existing UTF-8 byte-count
binding to check the 12-byte UTF-8 length, including NUL. The runtime core remains an
explicit fixture while source-owned root migration is pending. See
`docs/validation/cli-strings-20261121/README.md` for exact coverage and commands.

## Property persistence

`Properties.rvn` assigns and reads an instance Int32 property and declares a static
String property. It uses the same getter/setter code generation and standard metadata
associations as the existing Raven target. Compile with the matching compiler and
source-built reference:

```sh
dotnet compiler/rvnc.dll neoclr --extended-cli --library \
  --native-core-reference target/cli-typespec-20261114/bundle/lib/System.Runtime.dll \
  -o fresh/RavenProperties.dll samples/metadata-forwarding/Properties.rvn
```

The explicit test core executes `Example.Properties.PropertyMain` as 42 in both
engines. C# contract fixtures additionally cover tuple indexers and struct/interface
property descriptors. See [validation](../../docs/validation/cli-properties-20261121/README.md).
This does not qualify full System.Runtime, external member imports or init-only metadata.

## Narrow integer persistence

`NarrowIntegers.rvn` checks signed/unsigned byte and 16-bit conversions, typed calls,
and arithmetic followed by narrowing. Runtime-parameter conversion helpers deliberately
avoid out-of-range constant casts, which Raven correctly diagnoses at compile time.
Compile as an extended library with the matching compiler and native core reference;
`Example.NarrowIntegers.NarrowMain` returns 42 in both engines. See
[validation](../../docs/validation/cli-narrow-20261121/README.md) for the command and
remaining primitive declaration/conversion limits.

## Struct storage (development, 2026-11-21)

`StructStorage.rvn` copies a struct, mutates the original through an instance method,
and returns 42 from `Example.StructStorage.StorageMain`. The saved copy stays 20.

```sh
dotnet compiler/rvnc.dll neoclr --extended-cli --library --native-core-reference target/cli-typespec-20261114/bundle/lib/System.Runtime.dll -o fresh/RavenStructStorage.dll samples/metadata-forwarding/StructStorage.rvn
```

[Both-engine evidence and explicit test-core limits](../../docs/validation/cli-storage-20261121/README.md).

## Primitive storage provider (development, 2026-11-21)

`primitive-storage/SByte.rvn` and its ownership manifest demonstrate existing
source-owned primitive Read/Replace methods. `System.PrimitiveMain` checks signed
boundaries and returns 42 after reading and replacing scalar storage.

```sh
dotnet compiler/rvnc.dll neoclr --extended-cli --library --core-reference api-docs/reference/NeoCLR.CoreProbe.dll --bootstrap-intrinsics --bootstrap-ownership samples/metadata-forwarding/primitive-storage/ownership.json -o fresh/RavenPrimitiveStorage.dll samples/metadata-forwarding/primitive-storage/SByte.rvn
```

This is an isolated provider qualification, not a replacement core library.
[Both-engine evidence and reproduction](../../docs/validation/cli-binding-20261121/README.md).

## Type-level attributes (development, 2026-11-21)

`TypeAttributes.rvn` annotates a class, struct and interface with fixed String/Int32/
Boolean values and the named field `Number: 9`. The attribute constructor would fail
if called with the stored value 7; metadata inspection does not call it. Explicit
construction with 42 returns 42 from `TypeAttributeMain` in both engines.

```sh
dotnet compiler/rvnc.dll neoclr --extended-cli --library --native-core-reference target/cli-typespec-20261114/bundle/lib/System.Runtime.dll -o fresh/RavenTypeAttributes.dll samples/metadata-forwarding/TypeAttributes.rvn
```

[Validation and core-selection limits](../../docs/validation/cli-type-attributes-20261121/README.md).

## Local enum storage (2026-11-21)

`EnumStorage.rvn` retains a Flags enum with aliases and a negative member. Calls,
mutable local storage, a class field and explicit Int32 conversions preserve signed,
unnamed and extreme values. Compile with the same `--extended-cli --library` and
explicit native core reference used above. `Example.Enums.EnumMain()` returns 42 in
both engines. [Evidence](../../docs/validation/cli-enum-20261121/README.md) also covers
metadata-authored managed-address storage; imported/wider enums remain unsupported.

## Enum-valued attributes (2026-11-21)

`EnumAttributes.rvn` annotates a class with a negative enum value. Reading it must not
execute the constructor (which would divide by zero for that argument).
`EnumAttributeMain()` explicitly constructs with zero and returns 42 in both engines.
Use the same extended library invocation and explicit core reference as above.
[Evidence](../../docs/validation/cli-enum-attributes-20261121/README.md).

## Grapheme storage (2026-11-21)

`grapheme-storage/Character.rvn` declares the explicitly owned runtime Character
provider. GraphemeCopy replaces a whole local value and reads its immutable storage;
it does not mutate grapheme payloads. The driver probe supplies an isolated CLI
bootstrap with the current Character identity and the checked-in ownership manifest.
The original documentation bootstrap still uses Char and is not changed by the probe.
[Reproduction/evidence](../../docs/validation/cli-grapheme-20261121/README.md) includes
exact Unicode interpreter results and native preservation of decomposed UTF-8 length.

## Nested declarations (2026-11-21)

`NestedTypes.rvn` declares a struct and class named Cell inside distinct owners.
NestedMain constructs both and returns 42. Extended CLI retains lexical ownership,
ordinary field/constructor IL and the outer logical module. Both engines pass.
[Reproduction and bounds](../../docs/validation/cli-nested-20261121/README.md).

## Value overrides (2026-11-21)

`ValueOverrides.rvn` defines ToString and GetHashCode on a struct, then calls both
through its managed receiver. OverrideMain returns 42 in both engines. Ordinary private
storage keeps this fixture focused on override persistence; readonly field flags remain
an independently recorded migration gap. [Evidence](../../docs/validation/cli-value-override-20261121/README.md).

## Carrier storage (2026-11-21)

`CarrierStorage.rvn` uses a byte tag and nested struct payload. StorageMain copies a
carrier, mutates the original payload through its field address, and returns 42 from
the unchanged copy. The sample runs in both engines; C# authoring also checks implicit
CLI byte truncation with a direct stfld. [Evidence](../../docs/validation/cli-carrier-20261121/README.md).

## Scalar fields (2026-11-21)

`ScalarFields.rvn` stores Boolean, narrow/unsigned integer, floating and String fields
on Settings. ScalarMain validates values and mutation; TextReference returns stored
text. Constructor parameters avoid Raven's checked overflowing constant expressions.
[Both-engine comparison and bounds](../../docs/validation/cli-scalar-fields-20261121/README.md).

## Owned String storage (2026-11-21)

`string-storage/String.rvn` declares a small explicitly owned System.String provider.
Its Echo method uses the existing m_value runtime-storage convention; StringMain returns
42 and Roundtrip preserves decomposed Unicode text. The ownership manifest is required.
The standalone fixture uses the retained CLI CoreProbe bootstrap, not a complete native
core. [Commands and qualification](../../docs/validation/cli-string-binding-20261121/README.md).

## Nominal static imports (2026-11-21)

`static-import/Provider.rvn` defines equally named static methods on a class and struct.
Compile it first, then compile `static-import/Consumer.rvn` with `--reference` to that
extended artifact. ImportMain returns 42 in both engines with the provider supplied.
[Commands, .NET comparison and limits](../../docs/validation/cli-static-import-20261121/README.md).

### External core Object signatures

`object-signature/Object.rvn` passes a class through Object arguments/return values
and returns 42. It is verified in both engines with explicit core selection; see
`docs/validation/cli-object-20261121/README.md` for reproduction and limitations.

### Reference type tests

`type-test/TypeTest.rvn` combines class and String matches/misses and returns 42.
See `docs/validation/cli-isinst-20261121/README.md` for both-engine evidence.

### Direct imported instance calls

`instance-import/Consumer.rvn` calls the String provider in `string-storage/String.rvn`
using its explicit ownership manifest. Both engines return 42; exact commands and
reference identities are in `docs/validation/cli-instance-import-20261121/README.md`.

### Local value boxing

`value-boxing/Box.rvn` boxes a struct, tests its runtime type, and mutates an unboxed
copy. Reading the original box still returns 42. Both engines are covered by
`docs/validation/cli-local-value-boxing-20261121/README.md`.
