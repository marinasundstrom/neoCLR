# Localize a run summary and an inbox count

`GET /elapsed` describes a run that started at 09:00 UTC and took two hours, five minutes and half a second. The sample fixes the comparison instant at 12:00 UTC so each request describes the same run.

| Accept-Language | Content-Language | Response body |
| --- | --- | --- |
| `en-US` | `en` | Started 2024-03-01T09:00:00.0000000Z. Duration: 2:05:00.5. |
| `fr-CH` or `fr-FR` | `fr` | Début : il y a 3 heures. Durée : 2 heures et 5 minutes. |
| `sv-SE, en-US;q=0.4` | `en` | Started 2024-03-01T09:00:00.0000000Z. Duration: 2:05:00,5. |

The [handler](Main.rvn) selects the message with `context.UILanguage` and calls `messages.Format("RunSummary", context.Culture, started, elapsed)`. The [English catalogue](resources/en.json) requests a UTC timestamp and a short duration. The [French catalogue](resources/fr.json) requests a relative instant and a duration in words. Swedish formatting is available with an English message, so the duration can use a decimal comma.

The endpoint sets `Content-Language` to identify the message language. Neo.Web adds `Accept-Language` to the existing `Vary: Origin` header so caches can distinguish these representations.

## Show an inbox count in digits or words

`GET /inbox?count=1` binds the query value to the handler’s `count: int` parameter. The endpoint chooses an English or Swedish catalogue from the negotiated UI language and passes `HumanizedQuantity(count, files)` to its message. The English template selects `digits`. The Swedish template selects `words` and uses the common gender of `fil`.

| Request | `Accept-Language: en-US` | `Accept-Language: sv-SE` |
| --- | --- | --- |
| `/inbox?count=0` | Inbox: 0 files. | Inkorgen innehåller noll filer. |
| `/inbox?count=1` | Inbox: 1 file. | Inkorgen innehåller en fil. |
| `/inbox?count=21` | Inbox: 21 files. | Inkorgen innehåller tjugoen filer. |

Supply a nonnegative 32-bit integer. A missing, malformed, out-of-range or negative count returns HTTP 400.

The combined provider uses the request’s number conventions and the selected catalogue’s language for wording. The inbox falls back to English for French requests. Both endpoints report the language actually served. The inbox’s typed response also varies on `Accept` because Neo.Web negotiates its representation. [English catalogue](resources/en.json) · [Swedish catalogue](resources/sv.json)

## Read the count as JSON

Request `GET /inbox.json?count=21` with `Accept: application/json`. The handler returns a `public record InboxMessage(count: int, label: string)` through `TypedResults.Ok`. Neo.Web’s JSON formatter reads the two public properties. Its integer `count` is suitable for calculations, and its string `label` is ready to display.

| Accept-Language | JSON response |
| --- | --- |
| `en-US` | `{"count":21,"label":"Inbox: 21 files."}` |
| `sv-SE` | `{"count":21,"label":"Inkorgen innehåller tjugoen filer."}` |

## Run the sample

Set `NeoClrBundleRoot` to a matching development SDK and put its compiler and runtime on your path (or set `RVNC` and `NEOCLR`). From this folder, run:

```sh
./run.sh interpreter
./run.sh jit
```

The [retention file](WebLocalization.retention.json) selects the handlers’ parameter attributes and the response record’s properties and attributes for JIT execution. Each run starts an ephemeral loopback listener, sends requests, checks the status, body and headers, then stops the application. The checks include weighted preferences, wildcard exclusion, malformed input and the US English default for an absent header.
