# First CLI-authoritative reader profile

Development slice, 2026-11-14. Ordinary CLI bytes are authoritative for this profile:
the runtime reads tables, heaps, signatures and method bodies directly. It lowers
validated input into its internal execution model without a generated JSON file,
compiler subprocess or duplicate #Neo payload. This starts the broader
[migration](design/cli-authoritative-metadata.md), not general .NET assembly support.

## Admitted input

- The existing bounded PE32/I386 IL-only container reader, with a 16 MiB image limit.
  This is a portable IL container profile, not a restriction to x86 execution.
- One Assembly and Module, unsigned/neutral, plus the standard `<Module>` TypeDef.
  Definitions use ordinary MethodDef rows and local MethodDef call tokens.
- Nongeneric static global methods with Int32 parameters and Int32 or void results.
  Public, assembly and private visibility are retained. No constructors or runtime
  implementation flags. Physical module names, assembly versions and source method
  tokens are retained in the runtime's existing origin model.
- Straight-line `nop`, integer constants, argument/local loads, local stores,
  `dup`, `pop`, local static `call`, and `ret`. Every admitted body must terminate
  in a return; code after a return is outside this first profile.
- Int32 locals through StandAloneSig; InitLocals supplies zero initialization.
  Without it, reads require prior assignment. Calls, returns, stack underflow,
  declared maxstack and slot/token bounds are checked before execution.
- `#~`, `#Strings`, `#Blob`, `#GUID` and optional `#US` streams. Small/wide heap
  indexes are decoded; row counts are bounded to 4096, parameters/locals to 256,
  each body to 64 KiB and cumulative body bytes to 1 MiB.

All declarations and bodies are checked, including unused methods. Unsupported
ordinary CLI facilities are coverage gaps, not revised semantics. TypeRef, fields,
ordinary nominal TypeDefs, external calls, generics, custom attributes, exception
handling, structural extensions and signed images are not admitted yet. No
ValueType ancestry change or new nullability semantics is implemented here.

## Format selection and runtime APIs

`metadata_container::decode(image: &[u8]) -> Result<Module, Fault>` recognizes a
legacy #Neo stream or native marker before choosing that legacy decoder. It never
retries a malformed legacy image as ordinary CLI. An image without either uses the
bounded CLI reader, which rejects unknown streams and unsupported tables. Required
extension negotiation remains a later migration step, so no unknown extension is
assumed to be optional or safe to ignore.

The returned Module is an internal semantic representation, not a new authoritative
wire format. `decode` does not run application code or establish full linked-program
validity. `metadata_container::load` adds existing legacy bundled-System validation;
`LoadedProgram::verify` performs runtime verification. Explicit load sets use
`assembler::ModuleInput::MetadataPe` and `read_modules` as before. Existing API
signatures are unchanged. Rust host API reference: [runtime hosting](../api-docs/runtime-hosting.md).

## Executable fixture and comparison

The independently emitted fixture uses .NET's System.Reflection.Metadata writer,
not neoCLR's native writer. Its Main loads 42, calls Identity(Int32), stores/reloads
an Int32 local and returns the result. The generator loads that same assembly in
.NET and checks that it returns 42. Native codegen selection and a linked macOS arm64 host
execute the same image with result 42. No #Neo stream exists.

```sh
dotnet run --project tests/fixtures/cli-authoritative/generator -- tests/fixtures/cli-authoritative
cargo run -- run tests/fixtures/cli-authoritative/scalar.dll --execution interpreter --show-result
```

The application exit code is **42**, so a shell reports a nonzero status despite
successful execution. `--show-result` writes the result diagnostic to stderr.
Changing the CLI constant to 43 changes neoCLR's result to 43 without modifying any
other metadata. Tests also reject inconsistent signatures, malformed tokens/heaps,
uninitialized locals, stack violations, unsupported metadata and every truncated
fixture prefix. Existing legacy-container and PE/CIL tests remain regression checks.

See [validation](validation/cli-authoritative-20261114/README.md) and the
[fixture source](../tests/fixtures/cli-authoritative/generator/Program.cs).
