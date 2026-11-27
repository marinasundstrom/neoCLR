# Pointer-cast fixtures

PointerCasts.dll comes from `--extended-pointer-casts OUTPUT`.
RavenPointerCasts.dll comes from the Library.rvnproj in the validation directory.
Both expose Equal(Int32*, Int32*) and round-trip through Byte* without dereferencing.
See docs/validation/cli-pointer-casts-20261127/README.md for controls and regeneration.
