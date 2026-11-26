# Native owned-member identity — 2026-11-26

A full-core Raven ArrayList<int> allocation exposed a native-linker projection bug.
The private-name pass renamed every selected function matching a bundled-System
name, including owned methods. The constructor became `$aot_linked_4`, so native
constructor admission failed. Preserving only the ..ctor suffix was insufficient:
normal VM validation also requires the declaring-owner prefix. The getter has the
same owner-qualified naming requirement.

The final change limits this private free-function projection to ownerless functions.
Owned methods retain their nominal names and exact definition IDs; closed generic
owners remain distinct from bundled open definitions. Existing whole-type projections
still rename their owned members together. No metadata format, source semantics,
compiler source or Runtime Contract change. The constructor diagnostic now identifies
the caller, callee and result/instance flags when admission fails.

The independent CollectionConstructor.rvn sample allocates ArrayList<int> and reads
Capacity, without any consumer field of an imported type. Both interpreter and native
execution return exit code 42 against the full extended production core. This isolates
the linker fix from the subsequent imported-storage slice.

Build samples/metadata-forwarding/full-core/CollectionConstructor.rvnproj with the
matching Raven driver. The original run used an equivalent generated project under
target/cli-imported-storage-20261126. Run its RavenCollectionConstructor.dll with:

- --module target/cli-method-bounds-20261121/full-core/bin/neoclr/System.Runtime.dll
- --system target/cli-full-core-qualification-20261126/Seed.neoil
- --object-root pointing to the same core
- --execution interpreter --show-result, or --execution jit with
  --jit-compiler target/debug/neoclr-codegen and
  --jit-host target/structural-value-20261114/staging-final/bundle/bin/neoclr-jit-host.dylib

Focused existing native regression command: `cargo test -p neoclr-codegen --test linking system_`.
No public API change, website build or API snapshot refresh is required for this fix.
