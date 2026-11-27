# Interface dispatch inherited through an imported generic base — 2026-11-27

The provider declares Reader<T> and Base<T> : Reader<T>. The separate Raven consumer
inherits Base<U> through Derived<U>, adds private storage, overrides Read in Leaf,
and invokes it through a provider Reader<int> reference. Both engines return 42
against full extended System.Runtime. No additional runtime, writer or compiler
implementation change was needed after constructed ancestry support.

This checks that inherited interface conformance and slot dispatch survive imported
generic ancestry, including the concrete leaf override and provider/local fields.
It is direct Raven output: no opcode rewriting, authored caller or substitute core.
The existing C# `--external-constructed-bases` control also passes .NET inherited
storage/interface dispatch, protected initialization and invariant-conversion rejection.
That control compares the existing Native API/ordinary CLI projection; it is not
claimed as another execution of the new Raven extended image.

`results.json` records compilation and both engine exit codes; logs retain output.
`hashes.json` identifies the compiler/core/seed/runtime/app/provider/JIT artifacts.
`clr.log` records the existing .NET control. Reproduce with:

```sh
python3 docs/validation/cli-inherited-generic-interface-20261127/run.py
dotnet run --project tools/metadata/NeoCLR.Metadata.Experimental.Tests -- --external-constructed-bases
```

The project/runner use checkout-specific SDK and validation dependency paths, adjustable
elsewhere. The committed sample is samples/metadata-forwarding/inherited-generic-interface.

The [fresh full-source library checkpoint](../cli-library-checkpoint-20261127/README.md)
still fails four implementation-library builds in compiler admission. This passing
consumer does not close those gates, change format defaults or authorize final handoff.
No public API changed, so no API snapshot regeneration or website build is needed.
