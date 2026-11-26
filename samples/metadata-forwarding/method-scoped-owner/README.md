# Method-scoped constructed owners

Roundtrip<T> constructs and reads Box<T>, where T belongs to the method rather than
the class. Main returns 42. Build Consumer.rvnproj with the matching Raven driver;
it selects the existing source-core reference bundle and its runtime contracts.
The direct CLI shorthand without those contracts cannot resolve imported Self.

```sh
dotnet compiler/rvnc.dll neoclr --project samples/metadata-forwarding/method-scoped-owner/Consumer.rvnproj
```

This persists Box<!!0> as an ordinary GENERICINST TypeSpec owning constructor/method
MemberRefs. See [qualification](../../../docs/validation/cli-method-scoped-owner-20261126/README.md).

Main now passes Roundtrip as a callback to Apply<T>, exercising an Invoke MemberRef
whose structural function owner contains the enclosing method parameter.
