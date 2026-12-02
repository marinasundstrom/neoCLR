# Imported final virtual calls — 2026-12-02

Raven commit `2a5a31ce5` admits nonabstract final virtual methods through the
existing symbol-only callable contract. The previous projection-only checkpoint
is in [finality integration](../cli-compiler-finality-20261202/README.md).
The new regression checks HashMap.Find finality and emits a caller through the
project-selected backend: it fails before this fix and passes afterward. This is
a compiler admission correction, with no metadata flag, Runtime Contract, source
syntax or output-default changes. There is no Raven port of the adapter yet.

The copied Find provider and Consumer projects compile. The provider imports
HashMap.Find; the consumer creates a map with explicit equality/hash callbacks,
stores 42 and reads it through the separately compiled provider. Both interpreter
and JIT return 42. The first consumer draft omitted the required comparer and was
correctly rejected; the retained fixture uses the actual public constructor.
The JIT retains the existing DAM2004 warning. Exact engine commands and binary
hashes are retained; the probe source and README in Raven specify its invocation.
Both driver and probe were rebuilt against current NeoCLR.Metadata.Experimental.
No runtime code, Rust build, cache cleanup or ordinary .NET emitter change occurred.

All four implementation libraries were rebuilt with the retained full core and
abstractions, using run-libraries.py from the repository root:

- Configuration: passes (existing obsolete SliceUtf8/unreachable-code warnings).
- DependencyInjection: passes.
- Options: passes.
- Logging: fails with `class slot requires an ordinary nongeneric instance method`.

The runner exits zero independently of individual compiler results: inspect
libraries-results.json. This checkpoint does not qualify generic final-method
encoding or a fresh entire-class-library build. Library consumers and the complete
integration gates remain open before any default-format change.

Author clarification: complete this metadata integration, then resume the ordinary
dependency-ordered compiler porting procedure. The two remain one bootstrapping
effort with porting primary, not an indefinite metadata-only workstream.
