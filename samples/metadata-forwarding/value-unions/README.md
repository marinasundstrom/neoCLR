# Nominal value unions

`Consumer.rvn` checks ordinary and closed generic struct alternatives, rejects a
wrong constructed-type pattern, and extracts a stored field. Main returns 42.
`Importer.rvn` repeats the generic case against a separate provider generated from
the same source under the ValueUnionProvider module.

Both metadata formats and both neoCLR engines pass. The local source also runs on
.NET. See [validation](../../../docs/validation/cli-value-unions-20261127/README.md)
for reproducible commands and the enum-execution qualification limit.
