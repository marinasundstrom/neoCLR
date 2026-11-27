# Pointer casts

The unsafe sample retargets Int32* through Byte* and back without dereferencing it.
Run `python3 docs/validation/cli-pointer-casts-20261127/run.py` from the repository root
with matching tools to check .NET and both neoCLR engines. Separate Rust host tests
call its library form with zero and nonzero addresses.
