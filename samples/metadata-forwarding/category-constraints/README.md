# Generic category constraints

This sample preserves existing Raven `class`, `struct` and `new()` requirements
through standard CLI GenericParam flags. Four entry functions each return 42, using
valid closed types. No generic construction instruction or pointer API redesign is
introduced. The runtime's existing constraint checks remain in effect.

Compile with the matching compiler/metadata bundle:

```sh
dotnet path/to/rvnc.dll neoclr --extended-cli --library --core-reference api-docs/reference/NeoCLR.CoreProbe.dll -o fresh/RavenCategoryConstraints.dll samples/metadata-forwarding/category-constraints/Consumer.rvn
```

See docs/validation/cli-category-constraints-20261121 for both-engine evidence.
