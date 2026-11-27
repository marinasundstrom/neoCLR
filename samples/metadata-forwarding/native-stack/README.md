# Native integer stack flow

Consumer.rvn returns an array count through a nuint function and local before
explicitly converting to int. It compiles against full extended core and returns 42
in both engines. No opcode normalization or metadata-authored caller is used.

The separate metadata fixture exercises raw ldlen directly in array load/store/address,
locals, calls and returns, plus all-high-bits native signed/unsigned round-trips.
