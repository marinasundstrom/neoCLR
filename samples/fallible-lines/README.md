# Filtering lines with typed read failures

`reader.Lines(4)` borrows a synchronous text reader. Each pull reads one line using the reader’s delimiter and per-line UTF-8 byte limit. The filter skips empty lines. The first input produces `red`, `blue`, then clean exhaustion. The second input yields `ok` before the next pull fails with `TextReadError.LimitExceeded`.

The caller closes each reader. Pulls share its current position. After a read failure, further reads follow the underlying reader’s recovery behavior.

[Sample](Main.rvn)
