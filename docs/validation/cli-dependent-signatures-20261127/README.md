# Dependent method signatures — 2026-11-27

The existing native public FunctionType and boxed implementation ABI now persist in
extended CLI under required feature `0x10000`. Physical MethodDef signatures/bodies remain
ordinary CLI. C# restores MethodSignature.FunctionType/InteropObjectType; Rust restores
function_type/boxed_arguments and format 6 before existing materialization/adapter logic.
No new runtime calling convention or compiler source change is introduced.

## Qualification

- `--dependent-function-signatures`: existing native checks now also inspect the extended
  abstract declaration and materialize zero-, one- and two-parameter function shapes.
  Use NEOCLR_DEPENDENT_OUTPUT to save Abstract.dll. Native imported constructed-call
  checks remain in the same test; they do not qualify extended imported execution.
- `--extended-dependent-body OUTPUT`: authored Forwarder<T> has public signature T and
  an Object(Object[]) instance implementation. Main invokes Forwarder<(Int32)->Int32>
  with 42. Snapshots preserve both signatures and byte-identical images. Invalid method/
  type tokens, mode, abstract/boxed mismatch, typed-call mismatch and missing feature
  controls reject in both C# inspection and Rust decoding.
- `cargo test --test cli_nominal_extended dependent_method_signatures`: one pass;
  metadata verification and interpreter result 42, plus all malformed fixtures.
- `cargo test -p neoclr-codegen --test linking dependent_method_signatures`: one pass,
  native result 42. The boxed adapter performs ordinary runtime argument/result conversion.
- Raven main compiles `samples/metadata-forwarding/dependent-signatures/Consumer.rvn`
  against full System.Runtime. It forwards through FunctionReflection.Invoke<T> and
  returns 42 in both interpreter and native; native emits existing DAM2004 warning.
- Complete unchanged Neo.Signals and existing SignalsDemo source sets both emit extended
  CLI. Executing SignalsDemo still rejects during initial dependency declaration
  admission: ``unsupported external type in nominal profile: Neo.Signals.SignalSource`1``.
  Both engines reject. The decoder error now includes the type name to identify this
  next gap. Initial admission does not recognize this TypeRef's constructed TypeSpec
  member-owner usage. Do not call full Signals execution qualified.
- API source/reference fingerprint check passes; no routine website build.

Saved projects preserve absolute source/dependency paths and Runtime Contract settings.
Run `rvnc.dll neoclr --project PROJECT` after deploying the rebuilt metadata DLL/PDB to
Raven's main driver. Runtime arguments use the core path in sha256.txt as --module and
--object-root, plus --system target/cli-full-core-qualification-20261126/Seed.neoil.
For SignalsDemo add --module target/cli-signals-library-20261127/bin/neoclr/Neo.Signals.dll.
Interpreter uses --execution interpreter --show-result. Native uses --execution jit
--jit-compiler target/debug/neoclr-codegen --jit-host
 target/structural-value-20261114/staging-final/bundle/bin/neoclr-jit-host.dylib.
Rust builds use CARGO_INCREMENTAL=0 and the repository Xcode SDK; .NET targets net10.0.

## Limits

This slice qualifies owner-constrained boxed instance methods and closed local owner
calls. Open dependent call sites and method-generic invocation combinations remain
unqualified. Imported dependent execution, complete libraries, default selection and
handoff are still open gates. Existing function constraints, reference identities and
boxed adapter semantics are retained; stock CLR cannot infer the public signature from
the physical transport. See the format specification for the required mapping.
