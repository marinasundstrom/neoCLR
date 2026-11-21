# Existing Value operations in extended CLI — 2026-11-21

The writer persists existing value.pack, value.is and value.unpack with opcodes F0, F1,
and F2, respectively. Each has a four-byte TypeDef/TypeRef/TypeSpec token. Required #Nex
bit 0x800 gates instruction decoding; ordinary CLI decoding and extended images without
the bit reject these opcodes. No Value storage, identity or execution contract changes.

Comparison: ordinary CLR box/unbox.any retains its existing independent implementation.
Value is an exact-type carrier, including structural types, without public box identity
or subtype extraction. Reusing box would conflate two supported contracts. CLI typedref
also has different borrowed-location semantics. These encodings use ECMA-335 III.1.2.1's
experimental first-byte range F0–FB, not standardized opcodes. Standard CLR execution is
not claimed; tools must recognize the extension to disassemble these bodies.
[ECMA-335](https://www.ecma-international.org/wp-content/uploads/ECMA-335_6th_edition_june_2012.pdf).
The existing semantic contract is [Value storage](../../value-storage.md).

The runtime loader validates operand tokens and method scope, applies existing CLI stack/
storage conversions, and lowers to the existing PackValue/IsValue/UnpackValue operations.
No new backend implementation. Metadata snapshots preserve the bodies and required feature;
the C# declaration reader does not perform executable instruction verification.

Coverage:
- Authored generic Pack<T>/Is<T>/Unpack<T>: scalar round-trip, exact true/false tests,
  mismatched extraction, and tuple transport through a native-format caller.
- Raven bootstrap sample: source-owned Value helpers, public From/Is forwarding,
  checked extraction through the existing internal helper, and tuple forwarding.
  The first minimal sample's explicit casts were rejected because that bootstrap
  configuration does not select the public extraction contract. Direct internal helpers
  exercise persistence without adding a compiler workaround or claiming cast qualification.
- Runtime mismatch remains terminal RuntimeError. Native entry wrappers return Int32;
  an initial Double entry was rejected by the existing native entry profile and corrected
  without changing the operation under test.
- Decoder tests reject missing extension enablement, nil/wrong-table and truncated operands.
  A mutated assembly with the required bit removed rejects in runtime admission.
- Raven source baseline remains unified main 8b49fc998; no compiler source or Runtime
  Contract behavior change. The sample explicitly selects its existing Value ownership.
- Full 263-source core emission advances beyond Value helpers to unsupported array.reserve.
  Full-library/default-output qualification remains incomplete.

The bootstrap sample is a focused runtime-integration fixture, not advice for applications
to redefine System.Runtime.Value. The real class-library API and existing limits remain.

Reproduce using repository SDK environments and fresh directories:

```sh
dotnet run --project tools/metadata/NeoCLR.Metadata.Experimental.Tests -- --extended-value-operations fresh/authored
dotnet path/to/rvnc.dll neoclr --extended-cli --library --core-reference api-docs/reference/NeoCLR.CoreProbe.dll --bootstrap-intrinsics --bootstrap-ownership samples/metadata-forwarding/value-operations/ownership.json -o fresh/RavenValueOperations.dll samples/metadata-forwarding/value-operations/Value.rvn samples/metadata-forwarding/value-operations/Payload.rvn samples/metadata-forwarding/value-operations/Consumer.rvn
cargo test --test cli_nominal_extended
cargo test --lib value_operation_tests
cargo test -p neoclr-codegen --test linking cli_value_operations
dotnet run --project tools/metadata/NeoCLR.Metadata.Experimental.Tests
python3 scripts/build-api-docs.py --check
```

Results: 118 nominal interpreter tests passed before the final typed-null sample addition;
the two focused Value tests then passed with that case. The native test executed ten
entries, including both tuple callers, exact false and typed null. All 203 C# contract
groups, the opcode-gating decoder test and API snapshot check passed. Existing warnings
remain. The final typed-null case preserves null as a String payload, not an empty carrier.
