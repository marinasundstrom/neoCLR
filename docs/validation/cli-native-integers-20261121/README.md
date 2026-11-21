# Native integer metadata — 2026-11-21

Native signatures 0x18/0x19, explicit bindings and conv.i/conv.u retain existing
native-width storage. UIntPtr shares the CLI native stack category with IntPtr.
Format, comparison research and limits: ../../design/extended-cli-v1.md.

Validation on macOS ARM64 (64-bit):
- 20 authored conversion/arithmetic/bitwise/shift/unary/branch/comparison probes return 42 on .NET and
  both neoCLR engines from the same PE. Exact snapshot and binding inspection pass.
- Raven SignedMain, UnsignedMain and ConversionMain return 42 in both engines.
  Interpreter Echo round-trips UIntPtr 0, 42 and usize::MAX through a struct field.
- Mixed I8/native arithmetic rejects; malformed scalar signatures still reject.
- 81 nominal metadata tests and 203 C# metadata groups pass. The remaining native
  transport rejection test passes after removing the now-supported addition case.
- Full core attempts all 263 sources without exclusions; reports Console.inputReader
  storage admission first. An earlier attempt reported .Ok`1 generic declaration
  admission. Ordering does not prove other declarations pass.
- API snapshot check retained. No website build/publication or format-default change.

Raven compiler source remains main 5cadb9164 (later commits docs only), using refreshed
metadata library. Runtime Contract settings are unchanged. Native arithmetic is
not currently accepted in Raven source, so those probes use the metadata API rather
than changing Raven semantics. Current Ptr<T> discussion is independent of this slice.
32-bit execution, mixed I4/native arithmetic, native shift counts, floating/native
conversions, pointer signatures and full-core qualification remain open.

Reproduction with repository SDK environments and fresh output paths:

```sh
dotnet run --project tools/metadata/NeoCLR.Metadata.Experimental.Tests -- --extended-native-integers fresh/authored
dotnet target/cli-native-integers-20261121/compiler/rvnc.dll neoclr --extended-cli --library --core-reference api-docs/reference/NeoCLR.CoreProbe.dll -o fresh/RavenNativeIntegers.dll samples/metadata-forwarding/native-integers/Consumer.rvn
cargo test --test cli_nominal_extended
cargo test -p neoclr-codegen --test linking native_integer_cli
cargo test -p neoclr-codegen --test native_imports native_integer_transport_rejects
dotnet run --project tools/metadata/NeoCLR.Metadata.Experimental.Tests
python3 scripts/build-api-docs.py --check
```

Copy full-core.rvnproj into a fresh directory for a project-emission retry. Fixture
checksums and logs are retained. Existing native execution lowering is reused; changed
backend admission now permits its existing target-width operations.
