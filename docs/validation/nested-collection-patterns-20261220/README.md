# Nested collection pattern validation, 2026-12-20

The [JSON contacts sample](../../../samples/json-contacts/Main.rvn) matches both
phone records before printing their labels and numbers. Its expected output
includes `Home: 206-555-0144` followed by `Work: 425-555-0145`.

| Coverage | Executable checks |
| --- | --- |
| Raven on .NET | Collection expression tests and rest-only reachability tests, 39 passed. Fixtures use CLR dictionaries, typed and heterogeneous lists, and parsed `System.Text.Json.Nodes` documents. |
| neoCLR interpreter and JIT | The [JSON DOM suite](../../../runtime/System.Data/test/JsonDomTests/NeoClr/RuntimeTests/JsonDom.rvn) exercises 16 JSON documents, seven integer sequence shapes and integer-keyed map lookups. The contacts sample also checks the actual extracted strings. |
| Raven bootstrap source | The Raven-language portable pattern emitter compiled against the bootstrap compiler contracts and its emitted assembly passed ILVerify. |

Raven main was tested at `561406c54`, and the published Raven bootstrap branch
at `ed70bea43`. Both compiler builds ran all 27 discovered JSON DOM tests and the contacts sample on each engine. A focused .NET harness executed the typed-list, heterogeneous-list
and JSON-node fixtures against the bootstrap compiler. The bootstrap test project
build also attempted to compile Raven.Macros and stopped on RAV0503 for repeated
`MacroExecutorParameterAttribute` declarations. The portable emitter check was a
focused source compilation, independent of a complete self-host build.

The cases cover empty and short inputs, missing keys, JSON null, incorrect node
kinds, unrelated fields, prefix and suffix elements, ignored gaps, alternate
literals, property extraction, guards and fallback arms. A typed CLR list test
omits the dictionary type test because its element type supplies that contract.
The heterogeneous list test requires the runtime type test.

The neoCLR tests use the runtime and JIT host from the development bundle with
the matching Raven compiler. The test registry is generated from assembly
metadata. These checks cover ignored gaps on interface sequences. Captured segments were qualified separately in the follow-up below.

## Capturing a sequence segment

The contacts sample adds a Mobile record. Its `...let additionalPhones` capture
has type `JsonValue[]`, and the sample prints `Mobile: 206-555-0199` after the
two required records. The regression test `Sequence captures copy exactly the
unmatched elements in order` covers leading, middle, trailing, empty and
fixed-width captures. It checks a short-input fallback, a guard on the
captured length, array independence after mutation, shared JSON node identity,
and a second sequence match on a captured array.

Both Raven main (`f614afb2f`) and bootstrap (`4f77cd88b`) compiled the sample
and all 28 metadata-discovered JSON DOM tests. Each build passed the sample
output check and all 28 tests on the interpreter and JIT. Focused compilations
of the two changed Raven-language portable emitter files passed ILVerify.
