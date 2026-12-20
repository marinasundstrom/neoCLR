---
uid: T:System.Runtime.Value
---
Development runtime-typed transport for nominal and structural values. See the
[complete Value contract](/docs/value.html), including exact extraction, explicit
Raven casts, null/copy/identity rules and native storage limits.

Inherited Object entries reflect the compiler's nominal reference projection;
this facade does not qualify Object boxing or Object-method dispatch for Value.
Use `Type` for the represented payload type.
