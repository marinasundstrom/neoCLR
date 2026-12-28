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
