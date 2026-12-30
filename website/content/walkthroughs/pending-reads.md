# Follow a pending read through cancellation

A producer still owns a pending read’s buffer when the consumer asks to
cancel. Trace two event orders in the [pending-read example](https://github.com/marinasundstrom/neoCLR/tree/v0.1.0-preview.11/docs/experiments/pending-read)
to see when it becomes safe to use the buffer again. The example uses queued
callbacks to model a producer.

## 1. Request cancellation

Open `pending-read/Main.rvn`. In `Scenario`,
follow the first call to `read.RequestCancel()`. It records the request.
The task stays pending and its buffer is still owned by the read.

## 2. Compare the next producer event

In the acknowledgement case, the producer releases its resource and cancels
the task. In the completion case, the producer delivers the bytes for
`Hi` before acknowledging cancellation. The consumer receives the bytes once.
The two corresponding lines in `expected.txt` are:

```text
Cancellation acknowledged: consumer cancelled, bytes unchanged
Completion wins after request: Hi copied once
```

## 3. Verify the event order

For the macOS ARM64 run, extract the runtime, Raven SDK and source archives from [Preview 11](https://github.com/marinasundstrom/neoCLR/releases/tag/v0.1.0-preview.11). Set `NeoCLRRoot` to the extracted runtime directory and `RavenSdkRoot` to the extracted SDK directory. From `docs/experiments` in the source tree, link the SDK where the verifier expects it and run:

```sh
ln -s "$RavenSdkRoot" "$NeoCLRRoot/raven-sdk"
python3 pending-read/verify.py --toolchain-root "$NeoCLRRoot"
```

The verifier checks the output, including rejection of an oversized payload,
and ends with `Pending-read Task cancellation and GC contract: passed`.
Wait for the producer to acknowledge cancellation or complete the transfer
before reusing the buffer. See [stream ownership](/docs/streams.html).
