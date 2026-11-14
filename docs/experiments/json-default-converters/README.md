# Default JSON converter prerequisites

Development investigation, 2026-11-14. These are failing capability probes, not
implemented JSON defaults. See the [design comparison](../../design/json-api-foundation.md).

`UnionBoxing.rvn` isolates the generic serializer boundary: a structural union
passed as T must cross the Object-based converter dispatch boundary. Raven
`68481835e` compiles the equivalent probe against the enum-converter bundle, but
interpreter loading rejects `BoxValue(Union([Int32, String]))` with
`compound instruction operand is not supported`. No runtime value output is reached.
Do not erase the declared union type or inspect private fields to hide this gap.
Qualify union boxing identity, active-case extraction and reconstruction in both
execution paths before selecting a default JSON mapping implementation.

The same investigation found `ArrayReflection.Create(typeof(Color[]), values)`
unsupported in interpreter execution, and native enum-array casts lacking verified
backing. The enum converter slice supports root values and model properties;
array support needs separate reflection/backend qualification.

Nominal unions expose `IsUnionDeclaration` but no public general case/payload
construction contract. Introduce explicit compiler-owned metadata plus introspection
rather than infer semantics from nested type names or generated tag fields.
Closed/open inheritance should retain explicit JSON polymorphism policy; closedness
alone is not authorization to expose every derived payload.
