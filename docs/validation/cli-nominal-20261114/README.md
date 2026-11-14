# Nominal CLI admission — validation, 2026-11-14

Host: macOS arm64; independent fixture generator uses .NET SDK
11.0.100-rc.3.26522.148, running .NET 10.0.0. The application fixture is ordinary CLI,
with no #Neo payload. Its explicit native core fixture represents the existing
Object/ValueType runtime contract, not a full CLR core-library import.

## Commands and results

```sh
dotnet run --project tests/fixtures/cli-authoritative/generator -- tests/fixtures/cli-authoritative
cargo test --test cli_nominal --test cli_metadata --test metadata_container --test object_root_identity --test pe --test cil
cargo test -p neoclr-codegen --test linking
cargo test --lib --features native-metadata scoped_projection_tests
python3 scripts/build-api-docs.py --check
```

Cargo runs use `SDKROOT=/Applications/Xcode.app/Contents/Developer/Platforms/MacOSX.platform/Developer/SDKs/MacOSX26.2.sdk`
and prepend `/Applications/Xcode.app/Contents/Developer/Toolchains/XcodeDefault.xctoolchain/usr/bin`
to PATH. The default CommandLineTools SDK is incompatible with the installed linker;
no platform code change was made to work around it.

- [Independent .NET comparison](dotnet-comparison.log): class and struct paths each
  return 42; scalar fixture remains 42. The generator records the actual core
  assembly identity and table/signature/body offsets for independent mutation tests.
- [Runtime tests](runtime-tests.log): **52 passed** (6 nominal, 9 scalar CLI,
  6 native containers, 20 existing root/ValueType ancestry, 4 PE framing, 7 CIL).
  Nominal tests verify Extends, type/member tokens, class/value signatures, fields,
  constructors, locals, exact core identity and identity-preserving native transport.
  They reject wrong signature categories/field owners, unsealed structs, invalid
  bases/member ranges/scopes, invalid constructor references and malformed foundations.
- [Native linking](native-linking.log): **20 passed**. Both imported class and struct
  paths compile and execute with result 42 in linked arm64 hosts. The entire focused
  linking file also exercises original scope/access verification, exact identities,
  generic selection and explicit runtime contexts after the normalization fix.
- [API snapshot](api-snapshot.log): reference assembly/source fingerprints pass.
  Rust host/compiler contracts are manually documented; no guest signatures change.
  Website content reviewed without an unrelated website build.

- [Scope projection](scoped-projection.log): **1 passed**. Binding preserves existing
  nominal array signatures and source inputs while rejecting a wrong definition owner.

Total: **73 focused tests passed**.

## Baseline assertions corrected

The first broader linking run exposed two existing negative-test expectations.
The [baseline comparison](baseline-assertions.log) restored only linking.rs to
commit 10e75fda6's implementation, ran those two tests, and restored the working
implementation afterward. Both failed identically without the scope fix:

- The test added a value constraint to Forward<Byte> and expected rejection. Byte
  already satisfies that supported constraint. The fixture now uses an incompatible
  reference constraint, preserving its rejection purpose.
- The missing --system case expected a --compile-system diagnostic. The test now
  checks the relevant missing option; duplicate --compile-system still checks that
  option. No admission behavior was weakened to satisfy either assertion.

## Scope

This is a bounded local nominal importer with explicit core foundations. General
external types, forwarding/version unification, instance/interface dispatch, enums,
generics, arrays, wider field/layout support and structural extensions remain later
slices. No ancestry removal, independent category semantics or array-view runtime
change is included. No Raven compiler, Runtime Contract configuration or CLI bridge
encoding change is required. The native scope projection fix is shared behavior,
not a new experimental language rule.
