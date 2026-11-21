# Generic value boxing persistence — 2026-11-21

The full-core diagnostic identifies System.Enum.Parse's object.unbox !!0. The
writer previously allowed only local/imported nominal value operands. Primitive
and value-constrained VAR/MVAR operands now use standard box/unbox.any TypeSpec
tokens. Both execution engines retain their existing exact-type, value-copy and
terminal-failure semantics. Generic scope and value constraints are validated by
the runtime reader; unconstrained/reference generic boxing is still a migration
gap, not a new language rule. Structural boxing is not added in this slice.

## Reproduction

Use the rebuilt metadata DLL in Raven's driver output directory.

```
dotnet run --project tools/metadata/NeoCLR.Metadata.Experimental.Tests -- --extended-generic-boxes fresh/authored
dotnet run --project tools/metadata/NeoCLR.Metadata.Experimental.Tests -- --extended-nominal fresh/nominal
dotnet path/to/rvnc.dll neoclr --extended-cli --library --core-reference api-docs/reference/NeoCLR.CoreProbe.dll --reference tests/fixtures/cli-nominal-extended/RavenObjectRoot.dll --object-library RavenObjectRoot2 -o fresh/RavenGenericBoxes.dll samples/metadata-forwarding/generic-boxing/Consumer.rvn
cargo test --test cli_nominal_extended value_constrained_generic_boxes
cargo test -p neoclr-codegen --test linking cli_value_constrained_generic_boxes
python3 scripts/build-api-docs.py --check
```

- Dedicated C# check compares .NET execution, snapshot roundtripping and wrong-box
  rejection. The nominal generator also passes its existing boxing regressions.
  The default C# suite passed 203 checks; it is separate from these generators.
- Interpreter: 2 tests pass. Native: 1 test passes. Both execute authored integer,
  Boolean, floating, direct primitive and enum roundtrips, plus wrong-box rejection;
  Raven covers integer, Boolean, floating and declaring-type parameter roundtrips.
  All successful entries return 42. Mismatch ends terminally in neoCLR; the .NET
  control throws InvalidCastException. No new catch/throw semantics.
- Raven uses an explicitly selected Object provider. Its stable fixture filename is
  RavenGenericBoxes.dll; the final assembly identity is RavenGenericBoxes3.
- API source/reference fingerprints pass. Host API reference is updated; no public
  guest signature or compiler-source changes and no unrelated website build.

The final fixture hashes and logs are adjacent. Earlier failing test attempts
were not used as passing evidence; final runs use the regenerated authored fixture
and the four-entry Raven consumer.

## Foundation ownership finding

EnumConsumer.rvn retains the Raven enum case to compile alongside Consumer.rvn.
Its separate Object provider and CLI bootstrap core produce an Enum base scoped
to NeoCLR.CoreProbe. The existing runtime requires Object, ValueType and Enum to
share foundation ownership. A synthetic core missing Enum first reported an unknown
scoped type; filling ValueType/Enum in the separate core still correctly failed the
foundation ownership requirement. Those fixture experiments were removed.
This split configuration remains unqualified. The authored enum check uses one
consistent foundation and proves generic enum boxing in both engines. This does
not claim Raven enum execution with split foundations or full-core execution.

## Next boundary

The retry at target/cli-box-20261121/full-core/full-core.rvnproj passes Enum.Parse's
unbox.any !!0 and reports `extended CLI instruction outside profile: convertDouble`.
Continue standard floating conversion persistence next. Full source-core execution,
remaining metadata migration gaps and default-format selection remain open.
