# Imported generic abstract-class slots — 2026-11-27

Definition-based import previously threw `unsupported imported instance method contract`
for `Base<T>.Read() -> T`. Direct Raven output already passed both engines through
symbol-authored references. Removing only the generic declaring-class exclusion makes
the definition path consistent with that existing behavior; method-generic abstract
slots remain outside this change.

`ExtendedAbstractBaseChecks` runs in generic and nongeneric modes. The generic fixture
imports the definition before testing symbol-authored reference reuse, constructs the
owner with Int32, and calls a derived override through the abstract base. It verifies
ordinary .NET dispatch (42), null receivers (NullReferenceException), rejection of direct
abstract calls, and exact extended reader/writer snapshots. The generated consumer also
returns 42 in both neoCLR engines; the null entry terminates with NullReference in each.
The existing nongeneric mode passes unchanged.

The separate two-assembly Raven sample compiles and returns 42 in both engines against
full extended System.Runtime. No emitted IL is patched and no substitute core is used.
Results/logs/hashes identify the tested artifacts. Reproduce from the repository root:

```sh
dotnet run --project tools/metadata/NeoCLR.Metadata.Experimental.Tests -- --extended-generic-abstract-base target/cli-generic-abstract-base-20261127/authored
dotnet run --project tools/metadata/NeoCLR.Metadata.Experimental.Tests -- --extended-abstract-base target/cli-generic-abstract-base-20261127/nongeneric
python3 docs/validation/cli-generic-abstract-base-20261127/run-authored.py
python3 docs/validation/cli-generic-abstract-base-20261127/run.py
python3 scripts/build-api-docs.py --check
```

Runners use checkout-specific SDK/dependency paths; update these for another checkout.
Sync the matching metadata bridge into the Raven driver directory before compilation.
The host API manual and XML summary are updated; the API fingerprint check passes.
No Rust implementation changed or Rust cache rebuild was needed. This is a bounded
metadata API fix, not completion of the full-library/default-format/handoff gates.
