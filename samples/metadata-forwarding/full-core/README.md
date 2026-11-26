# Full extended-core consumer

Main allocates an initialized array, reads its elements, and calls the public
System.Math.Max namespace function imported from the freshly built System.Runtime.
It returns 42.

Run the qualification harness from the repository root, supplying matching tools:

```sh
python3 scripts/verify-extended-core.py \
  --compiler /path/to/rvnc.dll \
  --runtime /path/to/neoclr \
  --jit-compiler /path/to/neoclr-codegen \
  --jit-host /path/to/neoclr-jit-host.dylib \
  --output /path/to/fresh-output
```

The harness builds every source from the production System.Runtime project using
extended CLI, then builds this consumer against that exact image. It uses an empty
runtime seed, explicitly selects the emitted Object root, verifies the load set,
and checks interpreter/native exit code 42. It records commands, outputs, source
hashes and artifact hashes. A failed run does not receive a qualification marker.

This qualifies the full core's load and typed-stack verification plus this consumer.
It does not claim that every public API has been executed, dependent libraries are
ported, or extended CLI is already the compiler default.
