# Authored generic union function imports (2026-11-27)

The preceding [baseline](../cli-open-nominal-unions-20261127/README.md) rejected Raven
cross-assembly generic calls in both formats with `unsupported authored function
signature`. Tracing that diagnostic identifies neoCLR's `CreateFunctionReference`
signature whitelist, not a Raven compiler rejection. This corrects the previous
ownership attribution; the baseline diagnostics remain valid historical evidence.

The API now recursively admits union alternatives, matching existing method-reference
admission. Existing owner/admission and method-parameter scope checks still apply.
No runtime type semantics, instruction, carrier or metadata extension is added.
Extended persistence uses the existing union TypeSpec, scoped nominal GENERICINST and
ordinary generic-call machinery. .NET has no structural union TypeSpec; its ordinary
generic scope/call conventions are reused within the neoCLR extension. Native format
also benefits because the same metadata facade builds both outputs.

Host tests cover interning, scoped imported value alternatives, invalid scope rejection,
closed generic forwarding calls, Native writing and exact ExtendedCli snapshots. The
existing authored-reference contract suite also passes, retaining dependency/digest,
ownership and scope checks. The Raven runner uses the unchanged local and importing
samples from the previous slice, reuses qualified runtime binaries and records exact
commands and hashes. No Rust rebuild is required. It qualifies local and cross-assembly
Native/ExtendedCli execution in both engines and the local .NET control.

Run from the repository root after building the metadata test tool:
`python3 docs/validation/cli-authored-union-imports-20261127/run.py`.
The runner synchronizes the bridge beside Raven; Runtime Contracts, compiler source,
output defaults and runtime representation are unchanged. The metadata facade owns
this fix. Other signatures and complete implementation-library/default-format/handoff
gates remain unqualified.

## Recorded results

All 17 runner outcomes pass: host contracts, local/provider/importer compilation,
eight neoCLR executions returning 42 (local/importing × formats × engines), and the
local .NET compile/run returning 42. The separate `--authored-references` suite passes,
as does `python3 scripts/build-api-docs.py --check`. No Rust caches were regenerated.
