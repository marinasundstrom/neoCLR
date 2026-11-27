# Authored jagged-array method imports (2026-11-27)

The baseline local Raven `Echoer.Echo<T>(T[][])` consumer compiles and returns 42 in
Native/ExtendedCli and both engines. Its cross-assembly call fails in the metadata
facade with `unsupported authored method signature`. A focused host test reproduces
the same failure independently of Raven. The method whitelist retained a single-level
array restriction after authored free-function references gained recursive vectors.

`CreateMethodReference` now recursively admits vector elements, matching function
references. Existing signature validation recursively checks generic scope and output
ownership. The change reuses standard CLI SZARRAY, MemberRef and MethodSpec encodings;
there is no new extension, instruction, array layout or runtime semantic. This aligns
array signature recursion with .NET while keeping neoCLR's existing Array<T> view.
Compiler source, Runtime Contracts and format defaults are unchanged.

Host coverage includes interning, generic specialization, Native writing, exact
ExtendedCli snapshots, foreign nested nominal elements and out-of-scope nested method
parameters. The broader authored-reference regression retains its existing owner,
visibility and virtual/generic restrictions. The Raven sample checks actual indexing
through nested arrays, locally and across assemblies; the same local source is the
.NET control. No runtime rebuild or Rust cache regeneration is needed.

Run `python3 docs/validation/cli-jagged-method-imports-20261127/run.py` from the repository
root after building the metadata test tool. The script synchronizes the bridge beside
Raven and records commands, outcomes and executable/dependency hashes. Runtime/core
artifacts are reused from prior qualification. Baseline logs retain the original gap.
Full-library/default-format/handoff gates remain open.

All 17 runner outcomes pass, including eight local/importing neoCLR executions across
both formats and engines returning 42, and the local .NET execution returning 42.
The authored-reference regression and API fingerprint validation also pass.
