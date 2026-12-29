# Format a run summary for the reader

`GET /elapsed` describes a run that started at 09:00 UTC and took two hours, five minutes and half a second. The sample fixes the comparison instant at 12:00 UTC so each request describes the same run.

| Accept-Language | Content-Language | Response body |
| --- | --- | --- |
| `en-US` | `en` | Started 2024-03-01T09:00:00.0000000Z. Duration: 2:05:00.5. |
| `fr-CH` or `fr-FR` | `fr` | Début : il y a 3 heures. Durée : 2 heures et 5 minutes. |
| `sv-SE, en-US;q=0.4` | `en` | Started 2024-03-01T09:00:00.0000000Z. Duration: 2:05:00,5. |

The [handler](Main.rvn) selects the message with `context.UILanguage` and calls `messages.Format("RunSummary", context.Culture, started, elapsed)`. The [English catalogue](resources/en.json) requests a UTC timestamp and a short duration. The [French catalogue](resources/fr.json) requests a relative instant and a duration in words. Swedish formatting is available with an English message, so the duration can use a decimal comma.

The endpoint sets `Content-Language` to identify the message language. Neo.Web adds `Accept-Language` to the existing `Vary: Origin` header so caches can distinguish these representations.

## Run the sample

Set `NeoClrBundleRoot` to a matching development SDK and put its compiler and runtime on your path (or set `RVNC` and `NEOCLR`). From this folder, run:

```sh
./run.sh interpreter
./run.sh jit
```

Each run starts an ephemeral loopback listener, sends requests, checks the status, body and headers, then stops the application. The checks include weighted preferences, wildcard exclusion, malformed input and the US English default for an absent header.
