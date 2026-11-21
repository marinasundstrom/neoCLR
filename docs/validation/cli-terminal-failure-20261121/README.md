# Terminal failure persistence — 2026-11-21

Author-directed mapping: keep neoCLR's `fail` API and existing UserFault semantics;
persist its literal diagnostic as `ldstr <#US token>; throw` (0x72 / 0x7a).
No experimental opcode or feature bit. Ordinary instruction framing and string heaps
remain standard CLI. The neoCLR runtime deliberately assigns terminal-failure meaning
to this use of throw; it does not construct an exception or search for a catch handler.

Comparison: ECMA-335 III.4.24 throw consumes an exception object and initiates exception
handling. neoCLR's bounded mapping consumes a literal string diagnostic and lowers to
its existing immediate Fault instruction. This keeps IL decodable by standard tools,
but these methods are not claimed executable/verifiable on the CLR. A runtime-owned
string call, arbitrary object throw, dynamic diagnostics and guest catch/rethrow are
not introduced. The rejected experimental-opcode alternative would require tooling
changes without improving this migration. Existing exception-free semantics take priority.
Source: [ECMA-335, sixth edition](https://www.ecma-international.org/wp-content/uploads/ECMA-335_6th_edition_june_2012.pdf).

The current loader admits an adjacent literal ldstr/throw pair at an empty-stack boundary.
It rejects nonstring operands, branches/switches entering between the two instructions,
and nonempty-stack failure. These are persistence limits, not new Raven language rules.
Existing finally admission still rejects fault-capable bodies; this does not promise
panic unwinding or broaden the previously qualified normal-exit cleanup profile.
The C# reader preserves the image; executable body verification belongs to the runtime.

Validation:
- Authored Fail emits exactly the two standard instructions and round-trips through
  the C# snapshot. UTF-8 diagnostic content survives the CLI user-string heap.
- Authored normal, direct failure and failure-through-caller paths execute in both
  engines. Failures retain UserFault and the diagnostic; native processes exit 1.
- Raven matches all declared enum cases; an undeclared enum value reaches its existing
  compiler-generated non-exhaustive-match guard. Normal and failure paths execute in
  both engines. An initial non-exhaustive integer sample was rejected by Raven and
  replaced, without suppressing diagnostics or changing the language/compiler.
- Malformed nonstring/nonempty-stack fixtures and normalization edge tests cover
  terminal admission. API reference snapshot check passes.
- Raven compiler source baseline remains unified main 8b49fc998, using the matching
  updated metadata library. No compiler source or Runtime Contract setting changed.
- The full 263-source core build advances from fail to method metadata on
  neoCLR.Runtime.GCKeepAlive. Its nullable object parameter is a candidate cause;
  the generic writer rejection does not alone prove which field is responsible.
  Full-library qualification and default-format migration remain incomplete.

Reproduce with repository SDK environments:

```sh
dotnet run --project tools/metadata/NeoCLR.Metadata.Experimental.Tests -- --extended-terminal-failure fresh/authored
dotnet path/to/rvnc.dll neoclr --extended-cli --library --core-reference api-docs/reference/NeoCLR.CoreProbe.dll -o fresh/RavenTerminalFailure.dll samples/metadata-forwarding/terminal-failure/Consumer.rvn
cargo test --test cli_nominal_extended terminal_fail
cargo test --lib terminal_failure_tests
cargo test -p neoclr-codegen --test linking cli_terminal_failures
dotnet run --project tools/metadata/NeoCLR.Metadata.Experimental.Tests
python3 scripts/build-api-docs.py --check
```

Final checks: 113 nominal interpreter tests, 203 C# contract groups, two normalization
unit tests, one native test executing five normal/failure entries, and API snapshot
validation passed. Existing unrelated warnings remain.
