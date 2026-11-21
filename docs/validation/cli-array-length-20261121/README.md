# Array-length persistence — 2026-11-21

Existing array.length now writes standard CLI ldlen (0x8e). The decoder exposes
ArrayLength and the metadata lowering preserves native-sized storage in the native
integer evaluation category. Raven's existing LoadArrayLength helper keeps conv.i4.
This is persistence alignment, without array-layout or language-semantic changes.

The mapping follows [.NET ldlen](https://learn.microsoft.com/en-us/dotnet/api/system.reflection.emit.opcodes.ldlen?view=net-10.0).
The deliberate existing divergence is terminal NullReference instead of a catchable
exception. C# snapshot reading retains the body bytes; runtime decoding validates
array operands. Literal null is adapted to an internal byte-vector null solely to
preserve its terminal fault; no observable element type is manufactured.

## Validation

```
dotnet run --project tools/metadata/NeoCLR.Metadata.Experimental.Tests -- --extended-array-length fresh/authored
dotnet path/to/rvnc.dll neoclr --extended-cli --library --bootstrap-intrinsics --core-reference api-docs/reference/NeoCLR.CoreProbe.dll -o fresh/RavenLengths.dll samples/metadata-forwarding/array-length/Consumer.rvn
cargo test --test cil array_length_preserves
cargo test --test cli_nominal_extended cli_array_length
cargo test -p neoclr-codegen --test linking cli_array_lengths
python3 scripts/build-api-docs.py --check
```

Use the rebuilt metadata DLL in Raven's driver directory. No Raven compiler source
changed. --bootstrap-intrinsics is needed because this focused sample still uses
the CLI reference's Array<T>.Create mapping; it is not full-core qualification.

- Dedicated C# check: standard CLR execution and exact extended snapshot roundtrip.
- Authored and Raven Main/Bytes/References/Jagged/Empty return 42 in both engines.
  Null arrays fault with NullReference. The authored literal-null mutation also
  faults in both engines; a scalar ldlen operand is rejected during decoding.
- Focused Rust decoder test passes. Interpreter tests: 2 passed. Native test: 1
  passed, covering all 13 authored/Raven/literal-null entry outcomes.
- API source/reference fingerprints pass. Public host API documentation is updated;
  no guest API changes and no unrelated website build.

The broad `cargo test --test cil` audit reports 22 passed and 5 failed. These are
stale rejection expectations for already-supported MethodSpec calls, throw,
unsigned arithmetic and unsigned shifts. The relevant decoder arms already
exist in pre-slice commit b61561cdb; they are unrelated to ldlen. Retain the failing
log and correct them in a separate cleanup commit rather than weaken the decoder.

The source-core project was copied to target/cli-length-20261121/full-core and run
using `rvnc neoclr --project <project>`. It passes array.length emission and now
stops at `System.Enum.Parse (generic category constraints)`. Full-core execution,
remaining migration qualification and the default-format switch remain open.


## Separate decoder-test correction

The five audit failures were incorrect expectations, not runtime regressions:
valid MethodSpec tokens are accepted for call/callvirt (but remain rejected for
ldftn); throw is decoded for the existing terminal-failure lowering; unsigned
division/remainder and shifts already have standard decoder arms. Checked arithmetic
remains unsupported and its rejection checks are retained. Tests now assert the
supported operations and still reject nil/wrong-table tokens and unreachable
unsupported jmp. The full decoder suite passes 27/27; see decoder-correction.txt.
No implementation, compiler source or runtime semantics changed in this cleanup.
