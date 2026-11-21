# Formal generic declarations in extended CLI — 2026-11-21

This slice persists existing unconstrained, invariant top-level generic classes and
structs with standard TypeDef and GenericParam rows. Parameter names, zero-based
ordinals, owners and tokens survive. Fields, method parameters/returns and locals
can use owner-scoped VAR signatures. Object/ValueType ancestry and Raven semantics
are unchanged. Runtime names retain the existing name-plus-arity model; metadata
origins retain physical backtick arity names. Identity<T> and Identity<T,U> remain
distinct; duplicate name/arity pairs reject.

The mapping follows [ECMA-335](https://www.ecma-international.org/wp-content/uploads/ECMA-335_6th_edition_june_2012.pdf)
II.22.20 and II.23.2: GenericParam uses Number/Flags/Owner/Name, and ELEMENT_TYPE_VAR
uses 0x13 plus a compressed ordinal. It requires no #Nex record or custom attribute.
The authored extended image itself loads and executes on .NET for these ordinary
signatures, and its metadata snapshot preserves the exact image.

## Validation

- C# authoring and reading preserve generic class/struct fields and Echo(T) methods,
  including a T local and an instance field getter. CLR reflection closes the types
  over Int32 and invokes Echo. Both authored and Raven fixtures include Identity<T>
  and Identity<T,U>, proving arity-distinct declarations. Runtime hosts also invoke
  both arities together in one program.
- Rust validates names/arity, row ownership/order, flags and VAR scope. Malformed
  parameter rows, field/return/local ordinals reject in both readers.
- A Raven library containing generic class and struct Echo methods compiles with the
  updated metadata DLL. Runtime test hosts select closed Int32 and structural-tuple
  owners and invoke those Raven methods in the interpreter and macOS ARM64 backend.
  The native tests load the actual extended CLI library as a dependency. These are
  not Raven-generated constructed-call-site tests; that encoding is still pending.
- This exposed an existing import return check performed before owner substitution.
  It now compares the substituted return type while retaining exact assembly/revision,
  namespace, ownership and parameter checks. A mismatched return contract still rejects.
  Native specialization also now selects type definitions by name and arity, matching
  the runtime contract, and gives their closed forms distinct internal names. Named
  retained types select arity zero. Previously different arities could report ambiguity.
- 64 extended nominal tests and 203 metadata contract groups pass. The final generic
  fixture check and native tests are rerun after fixture refresh and arity validation.
  All 13 existing generic-class runtime tests and seven relevant native linking tests
  also pass. API reference fingerprints are checked, with no guest API signature
  changes or unrelated website build.

Use the repository SDK environments; create fresh output directories first:

```sh
dotnet run --project tools/metadata/NeoCLR.Metadata.Experimental.Tests -- --extended-generic-declarations fresh/contracts
dotnet target/cli-generic-declarations-20261121/compiler/rvnc.dll neoclr --extended-cli --library --core-reference api-docs/reference/NeoCLR.CoreProbe.dll -o fresh/RavenGenericDeclarations.dll samples/metadata-forwarding/generic-declarations/Library.rvn
cargo test --test cli_nominal_extended
cargo test --test generic_classes
cargo test -p neoclr-codegen --test linking generic_
python3 scripts/build-api-docs.py --check
```

The compiler is Raven source 5cadb9164 (subsequent main commits only updated integration
documentation) with this metadata library. See saved logs and sha256.txt. No compiler
source, target ownership or Runtime Contract configuration changes are required.

## Remaining work

This is declaration/formal-signature support, not complete extended CLI generics.
Constructed GENERICINST signatures and TypeSpec-owned members, method generics,
constraints/variance, nested generic ownership, generic properties/interfaces and memory
views remain unqualified. Uninstantiated generic bases/signatures reject. The existing
runtime already supports closed instantiations; this slice uses that contract, rather
than changing its generic type model.

An attempted Raven generic field declaration reached `local.initialize` in the writer
(the ordinary CLI representation is initobj). The retained Raven fixture uses fieldless
identity types; the authored fixture separately covers formal field storage metadata.
An authored closed generic struct field/getter also executes in both engines.
Generic default initialization and constructed generic references are the next persistence
prerequisites. The current full-core evidence remains the 263-source ReadOnlySlice<T>
rejection from the literal-field slice; its memory-view/generic-use gate is not resolved
here, so no redundant full-core run or default-format completion is claimed.
