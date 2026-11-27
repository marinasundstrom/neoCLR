# Managed array element addresses — 2026-11-27

The extended writer previously omitted array.address and the CLI parser did not
recognize ldelema. Both now use standard opcode 0x8f and its type token. Lowering
consumes the exact element array plus I4 index and produces ByRef<element>, preserving
the existing runtime address contract. Complete token framing is checked even for
unreachable instructions. No custom feature or metadata table is needed.

Native byte addresses already existed. Initialized scalar and Int32 enum arrays now
use their ordinary one-lane data layout at offset 24, checking null and unsigned
index bounds before exposing an address. Existing typed ldobj/stobj and calls handle
the address. No new allocation or native ABI. Reserved arrays retain the existing
borrow rejection; this is not permission to borrow uninitialized storage.

## Evidence

- C# snapshot round-trip and stock .NET execute an imported enum array: zero through
  ldobj, ldelema passed to Set(ref Choice, int), undefined -1 written/read, result42.
  A scalar Int32 address writes42 and reads through ordinary indexed access.
- Null and empty-array address consumers produce NullReference/IndexOutOfRange in
  both engines, matching .NET exception categories without introducing exceptions.
- All 218 nominal metadata tests pass; focused native address tests pass.
- The token test covers full and truncated ldelema operands.
- Direct Raven ref values[0] fails NEOMETA001 before persistence. The diagnostic is
  retained. Provider.rvn compiles its ordinary Write(ref int) function; a C# metadata
  harness creates an Int32 array and passes its element address to that Raven body.
  This harness returns42 in both engines with the full extended core. It is not
  evidence that direct Raven element-address emission works.
- API fingerprints pass. Public authoring API already existed; XML/manual and website
  scope are updated. No website build or compiler-source change.

## Reproduction

Metadata test commands: --extended-array-addresses OUTPUT and
--array-address-raven PROVIDER.dll OUTPUT.dll. Rust: cargo test --test
cli_nominal_extended; cargo test -p neoclr-codegen --test linking array_addresses;
cargo test --lib cil::array_token_tests. Use CARGO_INCREMENTAL=0 and the Xcode SDK.

Compile the saved Provider.rvnproj with rvnc.dll neoclr --project, then create
RavenHarness.dll using the second metadata command. Execute the harness with full
extended System.Runtime and RavenArrayAddressProvider.dll as --module, full core as
--object-root and target/cli-full-core-qualification-20261126/Seed.neoil as --system.
Interpreter uses --execution interpreter --show-result. Native uses --execution jit,
--jit-compiler target/debug/neoclr-codegen and --jit-host
target/structural-value-20261114/staging-final/bundle/bin/neoclr-jit-host.dylib.

Consumer.rvnproj reproduces the source failure. Integration must add array-element
lvalue lowering to Raven's address emitter. The unchanged Runtime Contract is in the
saved projects. Readonly prefixes, reference-element covariance, general record and
structural addresses, and GC stress with interior borrows remain unqualified.
Full-library/compiler gaps, default-format cleanup and final handoff remain open.
