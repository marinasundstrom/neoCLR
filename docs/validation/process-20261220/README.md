# Child process qualification, 2026-12-20

On macOS ARM64, the native Raven project built from source. The interpreter and
managed JIT ran the same forwarding sample and lifecycle suite using Python 3 as
the child. The forwarding check passes a line through stdin, observes stdout and
stderr separately, verifies empty, spaced and Unicode arguments, and requires
the runtime CLI to return the child's exit code 7. A second child terminates
itself with SIGTERM to verify signal reporting.

The lifecycle suite checks argument snapshots, working directories, environment
removal and empty values, typed launch errors, two concurrent waits, repeated
disposal, termination, pre-cancelled runs and cancellation during an owned run.
The host unit checks cover malformed UTF-8 field boundaries and the default
interpreter capability setting. Windows execution and AOT process launch are
outside this qualification.

Reproduce with a matching development bundle and its Raven compiler:

```sh
python3 runtime/System.Diagnostics.Process/test/verify.py \
  --bundle "$bundle" --compiler "$rvnc" --runtime "$neoclr" \
  --jit-host "$jit_host" --jit-compiler "$jit_compiler"
cargo test --lib child_process
```
