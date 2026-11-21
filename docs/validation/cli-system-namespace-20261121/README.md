# Ordinary System namespace admission — 2026-11-21

During generic-interface review, both extended readers were found to reject every
ordinary System.* TypeDef. The writer validates its image with the C# reader, so this
also blocked otherwise supported class-library declarations from being emitted.
The blanket namespace rule is replaced by exact intrinsic-name checks. Ordinary
nominal namespace identity is retained; canonical primitives, Object/ValueType and
memory views still require their established bindings/ancestry.

Validation:
- Authored Probe classes in System, System.Collections and System.Runtime construct,
  store/read Int32 fields and return 42 in both engines. CLR controls instantiate each
  nominal class and read the same field; namespace alone adds no intrinsic meaning.
- Exact C# snapshots retain bytes. Unbound primitive/carrier/handle/memory-view names
  still reject. A mutated unbound System.Int32 image rejects in both readers.
- Raven System.Collections.Probe compiles and returns 42 in both engines without
  special ownership or Runtime Contract settings. Source semantics are unchanged.
- 98 nominal interpreter tests, one native test covering four entries, 203 C# metadata
  contract groups and API snapshot check pass. Adjacent logs retain evidence.
- Compiler source remains Raven 8b49fc998 on unified main with refreshed metadata DLL.

The generic-interface audit remains open: Sequence<out T> : Collection<T> needs variance
flags, constructed InterfaceImpl targets, owner-scoped signatures and instantiated
interface dispatch. The preceding full-core diagnostic at generic Sequence<T> admission
is unaffected by this reader fix; no redundant full-source build was run. Evidence is
../cli-nominal-constraints-20261121/full-core.txt. Full-library qualification and default
format switching remain open.

Reproduce with repository SDK environments and fresh output directories:

```sh
dotnet run --project tools/metadata/NeoCLR.Metadata.Experimental.Tests -- --extended-system-namespace fresh/authored
dotnet path/to/rvnc.dll neoclr --extended-cli --library --core-reference api-docs/reference/NeoCLR.CoreProbe.dll -o fresh/RavenSystemNamespace.dll samples/metadata-forwarding/system-namespace/Consumer.rvn
cargo test --test cli_nominal_extended
cargo test -p neoclr-codegen --test linking system_namespace
dotnet run --project tools/metadata/NeoCLR.Metadata.Experimental.Tests
python3 scripts/build-api-docs.py --check
```
