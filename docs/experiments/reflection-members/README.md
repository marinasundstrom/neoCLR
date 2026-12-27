# Public reflection member consumer

Run against the matching development bridge, runtime and generated library:

```sh
python3 docs/experiments/reflection-members/verify.py \
  --bridge docs/experiments/raven-target/bin/Debug/net11.0/Probe.dll \
  --runtime target/release/neoclr \
  --runner target/release/examples/measure_async
```

The consumer checks constructor metadata, typed construction with params arguments,
instance/static invocation, nullable void results, field read/write, source access
and read-only rejection, exact scalar validation and incompatible typed activation.
It uses the public library extensions, not application copies. See the
[contract and limitations](../../reflection-members.md).

## Native typed-construction relationship check

`TypeRelationships.rvnproj` exercises the updated public result guard through the
native source libraries: exact result type, Object widening and incompatible string
rejection. Build with the matching `NeoClrBundleRoot` and execute the emitted native
metadata using the interpreter with that bundle's modules. This focused fixture
avoids unrelated invocation and field-access paths in the older bridge consumer.
The broader fixture retains explicit TypeInfo assignment/instance assertions too;
its old CLI harness is not qualification of the current native compiler.

## Interpreter and JIT invocation parity

[Invocation.rvn](Invocation.rvn) exercises unique, missing and ambiguous
constructor matches, typed result checks, virtual dispatch, static methods,
typed nulls, integer and structural-union arguments and results, unit results, visibility and invalid
receivers and arguments. The `Choice` constructor receives both alternatives of `int | bool` through the array and sequence overloads. Both engines print `Passed reflection invocation parity`.
[Invocation.retention.json](Invocation.retention.json) retains executable methods
on the base class and constructors on all three classes. With only `methods` retained
on `Meter`, passing `inspect-only` checks the JIT’s metadata-only behavior.

## Boxed carrier argument

[BoxedCarrier.rvn](BoxedCarrier.rvn) calls a reflected method with an `Object` parameter through boxed `Invoke`. The generic `Box<T>` helper emits ordinary boxing with `T = Value`. The method checks for the carrier, unpacks its declared `int | bool`, and distinguishes both alternatives from a plain boxed integer. The interpreter passes. The JIT currently rejects boxing `Value` during code generation, before the method executes.
