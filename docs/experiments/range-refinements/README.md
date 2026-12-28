# Percentage across assemblies (experiment)

The Contracts library declares a named inclusive range. Its public method accepts
a Percentage and widens it to int on return. The consumer sees only the compiled
library. It supplies both endpoints, narrows a mutable local with a pattern,
and establishes a new range after reassigning the local.

Run with a native-enabled Raven compiler from the matching experiment branch,
the matching semantic-model probe, and a neoCLR SDK:

```sh
python3 docs/experiments/range-refinements/verify.py \
  --compiler /path/to/rvnc.dll --sdk /path/to/sdk-bundle --probe /path/to/Probe.dll
```

The runner removes the producer source before compiling the app. It checks the
imported parameter and annotation with Raven's semantic model, executes the
same consumer assembly on the interpreter and JIT, and compiles invalid callers.
Each rejected caller must receive the range diagnostic. Cases include inputs
outside either bound, an unchecked argument or cast, invalid local initialization
and assignment, a wider guard, an alternate branch, and using a different or
reassigned local.

The experiment emits a small struct with two constant bounds and uses existing
native struct conversions. Reflection and generic instantiation therefore see a
distinct type. The generated narrowing conversion retains a defensive range
check for entry paths outside the prototype's static analysis. Only inclusive
Int32 ranges containing zero are admitted, so default initialization is valid.
Structural erasure, an official metadata encoding, and proofs across arbitrary
calls or control-flow joins are open design questions.

## Erased method signatures

The [signature fixture](signatures/Contracts.rvn) compares two declarations:

```raven
static func Named(value: Percentage) -> Percentage => value
static func Inline(value: int is 0..=100) -> int is 0..=100 => value
```

Both methods take and return an ordinary Int32. Each parameter and return slot
has its own `Raven.Experimental.Int32RangeAttribute`. Both forms carry inclusive
bounds. The named form adds a type operand identifying the declared Percentage
in its defining assembly. Inline ranges have no public declaration. Raven checks
the logical return and imported call arguments. Reflection checks the supplied
integer before invoking the target and reports `MethodInvocationError.InvalidArguments`
for an out-of-range value, including through `InvokeValues`.

Build the experiment's runtime and code generator with
`cargo build -p neoclr -p neoclr-codegen`. On macOS ARM64, use the matching
native Raven compiler, probe and SDK:

```sh
python3 docs/experiments/range-refinements/signatures/verify.py \
  --compiler /path/to/rvnc.dll --probe /path/to/Probe.dll \
  --sdk /path/to/sdk-bundle --bin target/debug
```

The runner supplies the experimental metadata attribute from a separate assembly
and opts the native project compiler into signature lowering. The test only
covers by-value Int32 method parameters, results, properties and explicit fields. The named declaration
continues to use the earlier marker struct for its identity. This experiment
does not define erasure for generic arguments or overloads differing
only by their refinements.

## Property reads and writes

```raven
var NamedLevel: Percentage { get; set; }
var InlineLevel: int is 0..=100 { get; set; }
```

The property row, getter result and setter parameter preserve the declared
refinement. Both auto-properties store Int32 in their backing fields. A
consumer can pass either read to a method requiring the same range.
`PropertyInfo.SetValue` and `SetExactValue` validate the integer before calling
the setter. Writing 101 returns `PropertyWriteError.InvalidValue` and preserves
the previous value. The [consumer](signatures/Consumer.rvn) also writes 101
to an unrestricted Int32 property for comparison.

## Field storage and reflection

```raven
field NamedField: Percentage
field InlineField: int is 0..=100 = 17
```

Both fields store an Int32 directly. Their field metadata records the bounds;
the named field also records the Percentage declaration. A separately compiled application can assign one field to the other:

```raven
let progress = Progress()
progress.NamedField = 42
progress.InlineField = progress.NamedField
```

The [consumer](signatures/Consumer.rvn) also writes through
`FieldInfo.SetValue` and `SetExactValue`. An out-of-range write returns
`FieldWriteError.InvalidValue` and leaves the stored integer intact.
The fixture covers instance fields and a static field. Writes through raw
addresses and by-reference aliases are outside this experiment's qualification.
