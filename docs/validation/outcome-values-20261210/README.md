# Erased standard outcomes — 2026-12-10

System.Result<T,E> implements ResultValue and System.Optional<T> implements
OptionalValue for infrastructure that cannot statically name their payload types.
The boolean observation result distinguishes present null from absent/inactive
cases; unsuccessful extraction clears the out parameter. Value payloads are boxed.
Ordinary consumers retain typed union patterns and the existing propagation APIs.

This explicit adapter contract avoids reflective method invocation (not currently
lowered by the native backend) and avoids enumerating closed generic types in web
middleware. .NET has no standard Result/Option pair with these contracts; this is a
neoCLR infrastructure addition, with a public-interface and boxing cost, not a
performance claim. No new compiler source, Runtime Contract configuration or CLI
bridge encoding is required. Native union/interface metadata remains authoritative.

[The independent consumer](Main.rvn) covers success, failure, Some, None, boxed
integers, null payloads and clearing previously written outputs. Both native and
interpreter executions return 42 ([results](results.json), [build inputs](build.json.gz)).
The compiler is stable Raven main 544e0ed8a0f142596aad375d36778e46787817e0.
This prerequisite makes no claim about Web middleware qualification.
