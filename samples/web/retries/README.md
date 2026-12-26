# Retry a Neo.Web endpoint

[Main.rvn](Main.rvn) runs the server and client in one process over loopback TCP.
Neo.Web maps GET `/report` and listens on an ephemeral port. The first read
returns `503 Service Unavailable` with `Retry-After: 1`. The client makes one
`Get` call with `MaxRetries = 1`, waits at least one second, and receives the
report on its second attempt. The sample checks the delay at the endpoint and
checks the final status, body and request count before exiting.

Run from the repository root with a matching development bundle and Raven compiler:

```sh
python3 samples/web/retries/verify.py \
  --bundle "$BUNDLE" --compiler "$RVNC_DLL" --runtime "$NEOCLR" \
  --jit-host "$JIT_HOST" --jit-compiler "$JIT_COMPILER"
```

Each engine prints the same exchange:

```text
Server GET /report -> 503 (Retry-After: 1)
Server GET /report -> 200
Client received 200: Report ready
```
