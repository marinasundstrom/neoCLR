# Dynamic array length allocation — 2026-11-21

Author-directed overload: `ArrayReflection.Create(arrayType: TypeInfo, length: int)
-> Object`. It retains the existing array-descriptor argument (for example
`typeof(int[])`), runtime-backed provider validation and terminal-failure policy.
It uses ordinary initialized NewArray/newarr behavior: zero scalar defaults, null
reference defaults, empty arrays, normal bounds/allocation limits and GC rooting.
The values overload also allocates initialized storage before copying its elements.
No uninitialized slots are exposed.

Compared with [.NET Array.CreateInstance(Type, int)](https://learn.microsoft.com/en-us/dotnet/api/system.array.createinstance?view=net-10.0),
initialization and zero-based vector behavior agree. .NET takes an element type;
neoCLR keeps the array type to remain consistent with the existing values overload.
Invalid inputs fail terminally rather than throwing catchable exceptions. The
existing bounded reflection element profile remains: scalars, reference types and
Int32-backed enums; arbitrary structs/unions and multidimensional arrays are not
added. Native allocation uses retained shapes, not new runtime code generation.
Native GetValue retains its narrower existing boxing profile.

Both runtime engines recognize the exact bodyless ReflectionArrayAllocate service.
The public Raven facade delegates to it. The temporary CLI reference/bridge admits
the new public overload and service signature; no Raven code generation change is
needed. Rebuild source/reference/runtime consumers together. The bounded reference
projection adds only the public member to the established reference because full
reference generation still has the previously recorded union-identity blocker.
The XML and manual member fallback cover the native rendered snapshot's missing
member until publication regeneration.

Validation:

- `cargo test --test reflection_arrays`: 5 passed. Int32 defaults, null reference
  slots, zero length, negative length, non-array descriptor and exact signatures;
  existing copying/boxing/rejection and root-release checks remain green.
- `cargo test -p neoclr-codegen --test console native_reflection_array`: 4 passed.
  The new authored fixture runs seven interpreter/native modes: Int32 defaults,
  negative length, nonvector descriptor, null descriptor, Double allocation,
  String null default and empty allocation. Existing copy/access/native root
  checks remain green. Fault category and stack locations agree. Native negative
  allocation still reports generic RuntimeError text rather than interpreter detail.
- Bounded reference projection validates the overload's bridge signature.
- `python3 scripts/build-api-docs.py --check`: matched source/reference fingerprints.

## Raven extended-CLI qualification still open

The usage example is `samples/metadata-forwarding/dynamic-arrays/Consumer.rvn`.
It was compiled during experimental bootstrap fixture work, but that fixture did
not execute successfully in both engines and is not retained as a passing artifact.
The final production path is qualified at the service boundary above, not as a
complete extended-CLI class-library build.

The attempt identified existing prerequisites: static-class Abstract|Sealed reader
admission; nullable/init marker AssemblyRefs must not introduce an unrelated Object
TypeRef; default class bases/constructors must retain the selected Object provider;
and source/imported RuntimeTypeHandle and ValueType ownership must remain coherent.
The imported RuntimeTypeHandle writer currently requires a local attached binding.
Object-to-array casts and some primitive unboxing also reached existing writer
limits. Experimental metadata changes were removed from this bounded overload
commit; these are migration gaps, not intentional new type semantics. Full-core
optional parameter defaults and previously recorded migration work remain open.
