# Closed function alternatives in unions (2026-11-27)

Raven already compiles a function value widened to `(() -> int) | int` in Native
format. The baseline consumer returns 42 in both engines. ExtendedCli previously
failed with NEOMETA003 because its union writer admitted only scalar/nominal
alternatives. Baseline compiler and execution logs are retained here.

The C# writer and reader now admit closed function signatures as union alternatives.
The existing union tag (0x51), function tag (0x53), feature bits and ordinary TypeSpec
operands compose recursively; no nominal carrier, extra table, new opcode or runtime
representation is introduced. The Rust type decoder and engines already support
the runtime shape. CLI-body lowering now materializes literal null in its destination
union storage instead of casting the private array-typed null placeholder into a
mixed union. The initial full-core JIT failure is retained; the interpreter already
preserved null. The destination's existing default value supplies the same semantics.

Function signatures retain the existing by-value callable profile. Open function
alternatives still reject, and functions remain ineligible intersection constituents.
Structural method bounds retain their closed nominal-reference restriction, now
checked before writing their TypeSpec. This prevents the expanded union signature
profile from silently expanding the separate constraint profile. These restrictions
are current support boundaries, not a new language design.

## Validation

- Host authoring: exact snapshots retain function alternatives; imported Echo
  forwarders also write/read exactly. Nested functions can themselves return unions.
- Rust Native/ExtendedCli comparisons: local/argument/return round-trips, nested
  function-returning-union invocation, retained class receiver fields, null,
  signature mismatch and terminal wrong-signature casts. Malformed intersections reject.
- Full-core execution of all six authored cases in both formats and both engines.
- Raven widening/pattern-binding/invocation on both engines; the same source on .NET.
  The .NET consumer needs its existing Raven.Core.dll dependency beside the executable.
- Previous local, constructed and mixed structural-constraint authoring checks pass.
- API documentation fingerprint check.

Run from the repository root with the built metadata test tool, synchronized bridge
DLL/PDB beside Raven's driver, existing full cores and qualified Rust executables:

```
python3 docs/validation/cli-function-unions-20261127/run.py
```

The API-authored native images have no explicit imported bootstrap Object dependency;
both formats can use the selected extended core. The independent Raven Native baseline
uses its native core. Hashes identify the actual executables and libraries used.
Runtime Contract configuration, source semantics and output defaults are unchanged.
Full-library compilation, default-format cleanup and final integration handoff remain open.

## Equality audit that selected this slice

The earlier concern about Ceq changing callable value equality during persistence was
not confirmed: MethodBuilder.Flow records callable Ceq as ReferenceComparisons,
NativeAssemblyWriter emits ref.eq for those sites, and ExtendedCliWriter emits CLI
ceq. Both therefore preserve reference identity. No change to that mapping was made.
The runtime's separate callable value-equality operation still needs its own authoring/
persistence qualification; Raven's direct function operators remain a compiler gap.
