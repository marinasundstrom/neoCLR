# Extended CLI scalar union validation — 2026-11-14

The existing composition API now emits/reads union signature code `0x51` with
required feature bit `0x4`. This bounded C# profile admits Int32/Boolean alternatives.
No Raven language, compiler default, Object/ValueType or union semantics change.

Commands (macOS arm64; SDKROOT MacOSX26.2.sdk, XcodeDefault toolchain first in PATH):

```sh
dotnet run --project tools/metadata/NeoCLR.Metadata.Experimental.Tests -- --extended-unions /tmp/union-final
dotnet run --project tools/metadata/NeoCLR.Metadata.Experimental.Tests --no-build -- --extended-cli /tmp/tuple-after-union
cargo test --test cli_union --test cli_extended
cargo test -p neoclr-codegen --test linking extended_cli_scalar_union_imports_execute_natively
python3 scripts/build-api-docs.py --check
```

- [C#](metadata-api.log): authored composition → extended output → immutable view →
  composition import → consumer output. Reversed alternatives compare equal.
  Invalid arity and Void alternatives fail. Existing tuple producer regression passes.
- [Runtime](runtime.log): nine tests pass, including both scalar alternatives crossing
  consumer and library boundaries, malformed union input, duplicate normalization,
  plus the six prior extended tuple/import checks.
- [Native](native.log): both alternatives return 42 through the same two dependencies,
  compiled and executed on arm64 with the existing reference-arena host.
- [API snapshot](api-snapshot.log): passes. Host API profile/XML documentation updated;
  no guest signature change and no unrelated website build.

Validation initially exposed two test setup errors: the inserted call needed branch
label relocation, and native scalar queries needed the established compile-system /
reference-arena core setup. It also exposed an existing native lowering limitation:
direct unbox of a call-produced union takes the Object query path. The final fixture
stores/reloads the union through a typed local, following existing qualified union
consumers. Direct-call extraction remains a documented gap; this persistence slice
does not change native lowering. No performance claim is made.
