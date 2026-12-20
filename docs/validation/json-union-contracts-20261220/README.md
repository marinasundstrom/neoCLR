# JSON union contracts — 2026-12-20

Development builds on macOS ARM64 use stable Raven main compiler afe025c10.
System.Data owns the typed contract and the JSON token classifier. Neo.Web
consumes the same case metadata to describe JSON request and response bodies.

The serializer checks cover result success and failure payloads, optional
presence and absence, ambiguous string alternatives and an unmatched Boolean.
A custom Command union uses a classifier that selects Start or Stop from a
string value and rejects an unknown command. See the [executable cases](../../../runtime/System.Data/test/JsonConverterTests/UnionTests.rvn).

The HTTP checks send two messages through binding, handler execution and
negotiated JSON output. They inspect the aggregate and version 2 documents
and verify the anyOf alternatives for both properties and JSON media type.
[WebDemo consumer](../../../scripts/validate-neo-web.py).

These checks exposed a property adapter restriction. Both the interpreter and
the JIT use the complete closed property type to box the getter result and
unbox the setter argument. The owner and accessor visibility, receiver and
value checks still apply. The test DTO exercises this path with two distinct
closed generic value types.

The API snapshot includes System.Data and Neo.Web built from the same
source set. See the [JSON contract](../../../api-docs/json.md#json-union-contracts-development)
for classifier limits and explicit closed-type registration.

All 19 JSON converter tests and all 26 Neo.Web tests passed on the
interpreter. The three focused union tests passed on both the interpreter
and JIT. The live interpreter served 22 aggregate paths and 21 version 2
paths, and both documents passed OpenAPI 3.1.1 validation. RavenDoc built
and checked 8,043 website pages. WebDemo retains custom attributes as well
as properties and constructors for DTO converter lookup in the JIT.

The live JIT WebDemo round-tripped both union bodies and the greeting DTO.
Its aggregate and version 2 documents were byte-identical to their
interpreter counterparts.
