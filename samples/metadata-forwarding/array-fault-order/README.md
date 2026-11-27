# Array fault-order probe

Consumer.rvn intentionally suppresses nullability and indexes a null String array at
-1. Expected behavior is terminal NullReference, not IndexOutOfRange. Both engines
produce that fault for original typed output and a test copy normalized using
`--compact-reference-array-raven INPUT.dll OUTPUT.dll`. The normalizer is only for
this known homogeneous sample. Raven emits the expected suppression warning.

The metadata fixtures separately exercise null plus negative I4/native and high-bit
indices for loads, stores and scalar element addresses. See the validation record.
