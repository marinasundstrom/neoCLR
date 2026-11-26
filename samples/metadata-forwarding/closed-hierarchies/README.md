# Closed families in extended CLI

Raven's sealed class/interface declarations retain their existing closed-family
semantics. Root's protected constructor initializes a Child. Child implements Reader using
Root.Read; Root itself has no interface declarations. Example.Main dispatches through
Reader and returns 42.
The open Child and OpenContract remain extensible. This is not CLI Sealed: ordinary
abstract flags/base relationships and an explicit required extension retain the distinction.

```sh
dotnet path/to/rvnc.dll neoclr --extended-cli --library --core-reference api-docs/reference/NeoCLR.CoreProbe.dll -o fresh/RavenClosedHierarchies.dll samples/metadata-forwarding/closed-hierarchies/Consumer.rvn
```

Use the paired compiler/metadata bundle documented in
`docs/validation/cli-closed-hierarchies-20261121/README.md`.
