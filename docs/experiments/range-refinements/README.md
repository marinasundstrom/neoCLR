# Percentage across assemblies (experiment)

The Contracts library declares a named inclusive range. Its public method accepts
a Percentage and explicitly extracts its integer on return. The consumer sees only the compiled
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
integer ranges containing zero are admitted, so default initialization is valid.
Structural erasure, an official metadata encoding, and proofs across arbitrary
calls or control-flow joins are open design questions.

## Erased method signatures

The [signature fixture](signatures/Contracts.rvn) compares two declarations:

```raven
static func Named(value: Percentage) -> Percentage => value
static func Inline(value: int is 0..=100) -> int is 0..=100 => value
```

Both methods take and return an ordinary Int32. Each parameter and return slot
has its own `Raven.Experimental.RefinementValidatorAttribute`. Each attribute
references the type carrying the compiler-generated static `Validate` method.
The named flag and bounds describe the range to importing compilers. Reflection
unpacks the physical value and calls the validator. Raven checks
the logical return and imported call arguments. Reflection checks the supplied
integer before invoking the target and reports `MethodInvocationError.InvalidArguments`
for an out-of-range value, including through `InvokeValues`.

When the app imports `Progress.Named`, its logical return is `Percentage`.
The physical return remains `int` for reflection. The consumer can use an
explicit cast when it needs the underlying integer:

```raven
let percentage: Percentage = 42
let inferred = Progress.Named(percentage)
let value = (int)inferred
```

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
covers by-value Int32 method parameters, results, properties and fields, plus an Int64 field with a bound above Int32.MaxValue. The named declaration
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
the named field also records the Percentage declaration. A separately compiled application can keep the declared type or explicitly extract its integer:

```raven
let progress = Progress()
progress.NamedField = 42
let percentage = progress.NamedField
let value = (int)percentage
```

The [consumer](signatures/Consumer.rvn) also writes through
`FieldInfo.SetValue` and `SetExactValue`. An out-of-range write returns
`FieldWriteError.InvalidValue` and leaves the stored integer intact.
The fixture covers instance fields and a static field. The compiler rejects a writable reference to the imported Percentage field.
Unsafe or hand-authored bytecode remains outside the experiment.

## Value sets, identity and target support

An inline range denotes the values of its underlying machine type that satisfy
the bounds. This makes interval containment useful evidence for a by-value
conversion. A named declaration also introduces domain identity. Two
declarations over the same interval can represent different quantities.

F* uses predicate implication to support refinement subtyping. Dafny offers both
subset types and nominal newtypes, giving a close precedent for separating these
decisions. Ada likewise distinguishes a type from a subtype obtained by
constraining its values. [F* tutorial](https://fstar-lang.org/tutorial/book/part1/part1_getting_off_the_ground.html),
[Dafny reference](https://dafny.org/dafny/DafnyRef/DafnyRef), [Ada reference](https://ada-rapporteur-group.github.io/ARM/Ada_2022/RM-3-2.html).

A proposed shared Raven contract would check endpoints in the declared integer
type, prove interval containment, preserve named identity and require explicit
extraction. Arithmetic must use the target operation's overflow semantics.
Intervals excluding zero need a separate initialization policy before mutable
fields or zero-initialized arrays can safely expose them.

For .NET, a candidate named representation is a value type with checked
construction and an explicit conversion to the underlying scalar. An inline
parameter could retain its primitive signature and check incoming values in
the callee. Public mutable primitive fields cannot enforce such a check on
ordinary external writes. For neoCLR, the next design question is how native
metadata and reflection should expose declared identity alongside storage type,
including boxing and generic arguments. These are target design options.
