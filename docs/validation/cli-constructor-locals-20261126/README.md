# Constructor local initialization — 2026-11-26

Native constructor validation now accepts leading LocalAddress/InitializeObject pairs
before loading the receiver and performing the single base constructor call. Extended
CLI InitLocals lowering can generate this prefix; it initializes local slots without
observing or exposing the uninitialized receiver. The existing typed-stack verifier
still validates local indexes and initialization types. Instructions are not reordered.

The recognizer retains the absolute base-call index, and the caller uses that validated
index rather than independently requiring Arg(0) at instruction zero. Only complete
local-initialization pairs are admitted. Receiver address initialization, storing or
passing the receiver, incomplete prefixes and branches back into the initialization
region remain rejected. Existing base-argument expression/escape checks are preserved.
This aligns native admission with existing interpreter/CLI local-initialization behavior,
not a new constructor or error-handling semantic. See the existing
[InitLocals verification contract](../cli-null-verification-20261126/README.md).

The Raven Holder sample has an explicit nullable-field initializer. The fixture test
asserts its constructor starts with local-address initialization, verifies the program
and executes Main to 42. Native execution also returns 42. The recognizer tests cover
multiple local slots, malformed/escaping prefixes, conditional/unconditional/switch
re-entry and the unchanged receiver-independent argument cases. No compiler source,
Runtime Contract, public API, metadata encoding or website change is needed.

## Production-core boundary

The unchanged full-core CancellationTokenSource consumer still returns 42 in the
interpreter. Its native run passes the previous constructor-prefix rejection and now
reports `Fault: empty or duplicate type name`. The responsible type and selection
stage are not yet identified. This is the next separate native investigation; the
full-core consumer is **not yet qualified natively**. Results include exact command,
artifact and compiler hashes. Compiler Count/Dispose discrepancies and full dependent
library/default-format gates remain open.

## Reproduction

```sh
dotnet ../Raven/src/Raven.Compiler/bin/Debug/net10.0/rvnc.dll neoclr --extended-cli --library --native-core-reference target/cli-typespec-20261114/bundle/lib/System.Runtime.dll -o fresh/RavenConstructorLocals.dll samples/metadata-forwarding/constructor-locals/Consumer.rvn
cargo test -p neoclr-codegen --lib base_initializer
cargo test -p neoclr-codegen --lib base_arguments_cannot_pass
cargo test --test cli_nominal_extended raven_constructor_local_initialization
cargo test -p neoclr-codegen --test linking raven_constructor_local_initialization
```

Use the repository SDK environment. Copy freshly compiled Raven output to the fixture
before engine checks. The production-core probe uses the unchanged assembly retained
from the preceding constructor-persistence slice; results.json records its location.
