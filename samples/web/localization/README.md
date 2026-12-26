# Request language and formatting

[Main.rvn](Main.rvn) runs a Neo.Web endpoint and an HttpClient over loopback. The app supports English and French messages, and US and Swedish formatting. It defaults to US English for both. With `Accept-Language: fr-CH, sv;q=0.8`, the endpoint returns:

```http
Content-Language: fr
Vary: Origin, Accept-Language

0:00:01,5 de temps écoulé
```

The application loads [the English catalogue](resources/en.json) and [the French catalogue](resources/fr.json) once before listening. Each translation owns the whole sentence, including the position and format of its duration field. The handler selects a catalogue by UI language and passes the typed duration to `String.Format(context.Culture, template, duration)`. With French messages and US formatting, the same French template produces `0:00:01.5 de temps écoulé`.

The endpoint sets `Content-Language`. Neo.Web adds `Accept-Language` to the existing `Vary` header. The sample checks weighted preferences split over two header fields, language fallback, wildcard selection with a zero-weight exclusion, malformed input, and an absent header.

Build [WebLocalization.rvnproj](WebLocalization.rvnproj) with a matching development bundle. Run from this sample directory so the process can read `resources/en.json` and `resources/fr.json`. Include Neo.Localization and its abstractions alongside the Neo.Web dependencies when supplying modules explicitly. The sample starts an ephemeral listener, issues its own requests and stops the application.
