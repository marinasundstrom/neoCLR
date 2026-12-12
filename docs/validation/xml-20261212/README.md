# Basic XML serialization — 2026-12-12

All three contracts passed on macOS ARM64 in native and interpreter execution.
The same compiled consumer checked Unicode, XML references, line breaks, scalar
roots, reordered object properties, retained construction/access, malformed input
and the post-escaping byte bound. The first object test exposed a module-qualified
descriptor name. Both paths now select the simple root name.

Rebuild System.Data with scripts/prepare-json-foundation-bundle.py against the
matching development bundle, then use scripts/build-native-project.py with
the http profile and runtime/System.Data/test/XmlSerializerTests/XmlSerializerTests.rvnproj.
The full bundle contains networking imports, which the console profile rejected.
The consumer performs no networking. Run the resulting app or use neoclr run
with the bundle's modules, system image and object root in interpreter mode.
No JIT or general XML conformance claim is made. See [limits](../../../api-docs/xml.md).
