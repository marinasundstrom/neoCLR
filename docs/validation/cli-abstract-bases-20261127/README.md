# Imported abstract class slots — 2026-11-27

Imported public abstract methods on nongeneric reference classes now persist through
ordinary TypeRef-owned MemberRef and callvirt. The provider retains its abstract
MethodDef and the concrete consumer its override. No new extension encoding or
runtime implementation is needed. The preceding writer rejection is in before.log.

`ImportReference(MethodDefinition, ...)` now admits a public, instance, virtual,
abstract, nonfinal, nongeneric slot on a nongeneric abstract reference class.
It retains abstract/virtual metadata in the reference-only method node. Existing
symbol-fact authoring remains supported. IsInterfaceMethod now tests the declaring
interface instead of treating every abstract method as an interface member; callers
should use RequiresVirtualDispatch when selecting callvirt. Direct calls to abstract
slots still reject before modifying the body.

## Evidence

- clr.log: authored provider and consumer round-trip byte-for-byte and execute on
  .NET. Main dispatches to the concrete override and returns 42; a null receiver
  throws NullReferenceException. Direct abstract-call authoring rejects. Both the
  symbol-authored and metadata-imported class slot report the correct category.
- interface.log: existing imported-interface dispatch and snapshot controls pass,
  including an explicit assertion that interface classification remains true.
- interpreter-test.log and native-test.log: checked-in provider/consumer fixtures
  return 42 in each engine and report the existing terminal NullReference fault
  for null. This does not introduce catchable neoCLR exceptions.
- AbstractBase.log, AbstractBaseConsumer.log, results.json, interpreter.log and
  jit.log: the direct Raven two-assembly sample compiles as ExtendedCli against full
  core, then returns 42 in both engines. No opcode rewriting or authored caller.
- hashes.json identifies the Raven artifacts and runtime tools. api.log records
  API reference fingerprint validation.

## Reproduction

```sh
dotnet run --project tools/metadata/NeoCLR.Metadata.Experimental.Tests -- --extended-abstract-base target/cli-abstract-bases-20261127/recheck
dotnet run --project tools/metadata/NeoCLR.Metadata.Experimental.Tests -- --extended-imported-interfaces target/cli-abstract-bases-20261127/interface-regression
CARGO_INCREMENTAL=0 cargo test --test cli_nominal_extended imported_abstract_class_methods
CARGO_INCREMENTAL=0 cargo test -p neoclr-codegen --test linking imported_abstract_class_methods
python3 docs/validation/cli-abstract-bases-20261127/run.py
python3 scripts/build-api-docs.py --check
```

The runner uses local SDK/core/seed/JIT paths, adjustable for another checkout.
The final fixture uses definition-based import. The class implementation is unchanged;
this slice removes authoring/persistence restrictions and corrects classification.
The preceding 230-test nominal suite remains evidence for unchanged runtime loading;
only the new abstract-slot tests are claimed here. Constructed external ancestry,
other generic abstract combinations, full-library/default-format and handoff gates
remain open. Raven compiler source and Runtime Contract settings are unchanged.
