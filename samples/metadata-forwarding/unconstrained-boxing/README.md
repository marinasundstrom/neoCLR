# Unconstrained generic boxing

Compile Consumer.rvn with Raven neoclr --extended-cli --library, the matching
--core-reference api-docs/reference/NeoCLR.CoreProbe.dll, --reference
tests/fixtures/cli-nominal-extended/RavenObjectRoot.dll and --object-library RavenObjectRoot2.

Main, Reference, Null, OwnerValue and OwnerReference return 42 in both engines.
Reference mutates through the returned alias to verify object identity. Null verifies
a null reference survives unconstrained box/unbox.any. Method and owner generic
parameters use the same existing runtime specialization. No structural boxing or
split-foundation enum qualification is implied.
