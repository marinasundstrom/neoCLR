# Collection materializers — 2026-12-20

Stable Raven main `544e0ed8a0f142596aad375d36778e46787817e0`, macOS ARM64.
Rebuilt the source core with rvnc neoclr and the System.Runtime project.
Staged its assembly and documentation in a copy of the development bundle
from [fluent endpoint validation](../web-fluent-20261213/README.md).
The console profile rejected SocketClose from the bundled networking library.
The native build used the HTTP profile to include the library's runtime
services. Regenerated the native API reference and checked its fingerprints.

The [collections consumer](../../experiments/native-collections/Main.rvn)
passed natively and under the interpreter. It checks order, isolation, scalar
replacement, growth, set equality, pair and selector maps, insertion,
replacement and iterator disposal. Compiling [invalid writes](ReadOnlyRejections.rvn)
in the same project in place of Main.rvn gave the four expected RAV0117 errors.

Ran the duplicate-pairs and duplicate-selectors projects in the interpreter,
then repeated with ToMutableMap in place of ToMap. Each emitted one disposal
marker before the duplicate-key fault. See [checks and hashes](checks.json).

Also compiled the migrated array tour, collection capabilities and order
collection samples with the stable native compiler. Duplicate checks began
before the list rename and exercised unchanged map code. The native and
interpreter collections runs and rejected writes used the final ToSequence
API. Legacy CLI tools and archived binaries were outside this qualification.
