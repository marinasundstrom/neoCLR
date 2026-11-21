# Constructed generic method calls — 2026-11-21

Local constructed method and constructor references now use standard TypeSpec-owned
MemberRefs with newobj/call/callvirt. This follows [ECMA-335](https://www.ecma-international.org/wp-content/uploads/ECMA-335_6th_edition_june_2012.pdf)
II.22.25 and II.23.2: bind the formal declaration signature first, then substitute the
constructed owner's arguments. The runtime reference retains the exact MemberId.
No #Nex record, source-language change or new runtime instruction is introduced.

## Validation

- The retained Raven source constructs generic classes and structs and invokes their
  instance, static and virtual methods using Raven-emitted call sites. ReplaceAndRead
  forwards through the open owner to another constructed method reference. A tuple
  parameter/result round-trips through Identity<(int,int)> using the same calls.
  Only tuple input/result projection is supplied by the test host; it does not supply
  constructed call sites. Each scalar Raven entry runs directly from the extended PE.
- Authored controls cover class/struct construction, open-owner virtual forwarding,
  static calls, static forwarding and Pick(T)/Pick(int) overloads closed over Int32. Those overloads retain
  different definition identities even though their closed signatures coincide; their
  results sum to 42. The extended image itself agrees on .NET. Reader snapshots preserve
  the exact original PE bytes.
- The authored null callvirt control raises .NET NullReferenceException and neoCLR's
  existing terminal NullReference fault. Raven rejects the analogous nullable source
  receiver with RAV0402, so that invalid source is not part of the retained sample.
  This does not introduce catchable exceptions or relax Raven's nullable rules.
- Both engines execute ten cases: five authored successful entries, authored null
  failure, three Raven scalar entries and the Raven tuple round-trip. Malformed VAR
  scope, mismatched member identity/signature and a static method used by newobj reject.
  A patched bare MethodDef call on the generic owner is rejected by CLR with
  InvalidProgramException and by runtime admission; no owner arguments are inferred.
- 67 nominal metadata tests and 203 C# metadata contract groups pass. Ten focused native
  generic linking regressions cover both the new cases and existing generic behavior,
  plus the existing nominal class/struct consumer matrix.
  See saved logs and fixture hashes. API reference fingerprints pass; no unrelated
  website build or full-core retry is needed for this local-call slice.

## Native specialization correction

The overload control exposed an existing native limitation: closed direct static
functions could acquire identical owner/name/parameter signatures. Specialization now
gives colliding selected static bodies distinct private names and updates their exact
MemberId references (including callable bindings and property references). Source names
and identities remain in the specialization report. The runtime's normal declaration
uniqueness validation is unchanged. Interface/virtual/constructor overload collisions
are not newly qualified by this correction.

## Reproduction and remaining work

Use the repository SDK environments and fresh Raven output directories:

```sh
dotnet run --project tools/metadata/NeoCLR.Metadata.Experimental.Tests -- --extended-generic-calls fresh/authored
dotnet target/cli-generic-calls-20261121/compiler/rvnc.dll neoclr --extended-cli --library --core-reference api-docs/reference/NeoCLR.CoreProbe.dll -o fresh/RavenGenericCalls.dll samples/metadata-forwarding/generic-calls/Consumer.rvn
cargo test --test cli_nominal_extended
cargo test -p neoclr-codegen --test linking generic_
python3 scripts/build-api-docs.py --check
```

Compiler source is Raven 5cadb9164 (subsequent main commits only changed documentation),
with this metadata DLL. Runtime Contract configuration and ordinary target ownership
remain unchanged. Imported generic owners/members, MethodSpec/method generics, generic
inheritance/constraints, nested constructed field storage and memory views remain
unqualified. The previous 263-source ReadOnlySlice<T> full-core gate is unaffected;
full-core qualification and making extended CLI the default are still pending.
