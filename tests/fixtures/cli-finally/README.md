# CLI normal-exit cleanup fixtures

`Cleanup.dll` contains namespace-level Run, Choose and Loop functions with ordinary
small/fat CLI finally clauses. `DotNet.dll` exposes identical code through a static
facade for ordinary .NET imports. `Consumer.dll` is compiled from
`samples/metadata-forwarding/FinallyConsumer.rvn` using Raven main and extended CLI.
`bodies.json` records fixture offsets for malformed-input tests.

The C# `ExtendedFinallyChecks --finally` generator reserves method-body space with
the graph API, then writes standard CLI instructions and clauses. It does not claim
that authored EH graph editing is implemented. PE timestamps/MVIDs may vary between
runs; pinned fixture hashes and reproduction are in
`docs/validation/cli-finally-20261114/README.md`.
