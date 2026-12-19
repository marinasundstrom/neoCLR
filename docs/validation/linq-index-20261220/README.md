# LINQ Index validation, 2026-12-20

Stable Raven main `544e0ed8a0f142596aad375d36778e46787817e0`, macOS ARM64.
Rebuilt System.Runtime and compiled the [collections sample](../../experiments/native-collections/Main.rvn)
with the HTTP profile to cover the bundle's networking dependencies.
Release native codegen and the interpreter both produced `collections passed`.
The sample checks loop deconstruction, order and duplicates after filtering,
empty input, deferred acquisition, repeated Current reads, disposal on break
and restart at zero. The Int32 overflow guard was reviewed only.

The interpreter ran the [website example](../../../website/content/features/collections/index.md)
separately. See [hashes and captured output](checks.json).
The native reference render and API snapshot checks passed.

A generic named tuple failed interface conversion (RAV1503). With a generic
projection factory, native metadata emission instead reported a method type
parameter outside its declared scope (NEOMETA001). The tested value record
supports positional deconstruction and named properties. It has a distinct
type identity from a tuple.
