# Primitive union round-trips

`Consumer.rvn` checks all 14 authorable primitive kinds through union locals,
parameters, return values, patterns and extraction. Main returns 42 on success.
Both neoCLR metadata formats pass in interpreter and native/JIT execution.

See [validation](../../../docs/validation/cli-primitive-unions-20261127/README.md)
for the reproducible commands and the separate Raven .NET native-integer emission
discrepancy. The .NET subset excludes two calls; neoCLR runs all cases.
