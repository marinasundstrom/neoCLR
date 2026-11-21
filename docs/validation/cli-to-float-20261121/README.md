# Standard floating conversions — 2026-11-21

Extended CLI now writes and reads conv.r4 (0x6b), conv.r8 (0x6c), and conv.r.un
(0x76). Existing native conversion instructions perform the work. A conv.r4 result
is promoted back to the common F category after binary32 rounding, keeping the
interpreter and native engine consistent without changing language semantics.

Validation:
- Metadata console --extended-to-float target/cli-to-float-20261121/authored:
  seven authored cases, exact metadata snapshot roundtrip, and actual CLR controls.
- Raven compiled samples/metadata-forwarding/to-floating/Consumer.rvn with neoclr
  --extended-cli --library --core-reference api-docs/reference/NeoCLR.CoreProbe.dll.
  Signed/unsigned 32/64-bit values and narrowing precision boundaries return 42.
- cargo test --test cli_nominal_extended cli_to_float: seven authored entry points
  plus Raven Example.Main, all return 42.
- cargo test -p neoclr-codegen --test linking cli_to_float: same eight outcomes
  using native execution on macOS arm64.
- cargo test --test cil: all 28 decoder tests pass.
- python3 scripts/build-api-docs.py --check: matching fingerprints pass.

Authored source is ExtendedToFloatChecks.cs in the metadata test console; persisted
fixtures are tests/fixtures/cli-to-float. The sample uses runtime Bits(-1L) so the
unsigned high-bit case does not require an overflowing compile-time constant cast.
Compiler source and Runtime Contract settings are unchanged. The updated metadata
DLL was copied beside rvnc before the Raven/full-core checks.

Full source-core retry using target/cli-to-float-20261121/full-core/full-core.rvnproj
passes convertDouble and stops at tuple.load. This is emission progress, not proof
of full source-core execution. Extended CLI is still opt-in pending the full goal.
No new custom metadata encoding or changed floating-to-integer policy is introduced.
The native rendered API archive is unchanged; only existing host Emit operations
gain extended persistence support.
