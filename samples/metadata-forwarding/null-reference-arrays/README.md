# Null reference-array fault probe

Consumer.rvn intentionally suppresses nullable analysis and reads a null array.
Raven emits the expected suppression warning. The executable is expected to terminate
with NullReference, not return 42. Both original typed output and a test copy normalized
with `--compact-reference-array-raven INPUT.dll OUTPUT.dll` retain that fault in both
engines. The normalizer is for this known String-array-only fixture, not arbitrary IL.

Separate metadata-authored fixtures prove no Object TypeRef is needed for literal-null
compact reads/stores and for a String return consumer. See the validation record.
