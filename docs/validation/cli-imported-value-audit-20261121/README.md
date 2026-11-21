# Imported-value audit — 2026-11-21

Baseline neoCLR c1aff8f73 / Raven d243e37a2. This is an audit and reproducible probe,
not new imported-value support or Raven execution qualification.

The probe creates two provider/consumer graphs: ordinary Example.Payload and
explicitly designated System.Character grapheme storage. Native serialization and
metadata-context resolution preserve exact provider return-type identity in both.
Extended emission rejects both imported signatures. The native runtime's five
existing grapheme tests pass, including its non-integer/non-inline contract.

```sh
dotnet run --project docs/experiments/cli-imported-value-audit/Probe.csproj
cargo test --test grapheme_chars
```

Use repository .NET and Xcode SDK environment settings. No Raven source/compiler,
API snapshot, website or full-core rebuild was needed: runtime/public contracts are
unchanged and the existing Character/full-core blockers remain. The probe reports
future extended success without fixing today's rejection into a permanent test rule.

[Implementation plan and primary sources](../../design/extended-cli-imported-values.md).
