# Follow a pending read through cancellation

You start a read, request cancellation and want to reuse the buffer.
**Wait for the read to finish.** The producer can still write to the buffer
after you request cancellation.

Imagine a read that completes through a queued callback.
It fills a four-byte buffer with `9` and reserves two bytes for the result.
The producer will either copy `Hi` into those two bytes or acknowledge
cancellation.

## 1. Request cancellation

The consumer awaits the result. Before the producer runs its callback,
you request cancellation. The task stays pending and the producer still
owns the buffer. What can you safely read at this point? Neither of the
reserved bytes.

## 2. Compare the next producer event

| What happens first? | Task outcome | Reserved bytes |
| --- | --- | --- |
| The producer acknowledges cancellation | Cancelled | Both still contain `9` |
| The producer completes the transfer | Success, two bytes read | The UTF-8 bytes for `Hi` |

Here is the trace for two runs with different event orders.

```text
{{PENDING_OUTCOMES}}
```

<a id="verify-the-event-order"></a>

## 3. Reuse the buffer

In either case, wait for the terminal outcome before passing the buffer
to another operation. On success, use the returned count. If the producer
copies just one byte, the second byte still belongs to the previous contents.

[Request cancellation](/features/tasks/#request-cancellation) · [Stream ownership](/docs/streams.html)
