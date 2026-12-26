# Request language and formatting

[Main.rvn](Main.rvn) runs a Neo.Web endpoint and an HttpClient over loopback. The app supports English and French messages, and US and Swedish formatting. It defaults to US English for both. With `Accept-Language: fr-CH, sv;q=0.8`, the endpoint returns:

```http
Content-Language: fr
Vary: Origin, Accept-Language

Temps écoulé: 0:00:01,5
```

The endpoint selects its message and sets Content-Language. Neo.Web sets the request's formatting culture and adds Accept-Language to the existing Vary header. The sample checks weighted preferences split over two header fields, language fallback, wildcard selection with a zero-weight exclusion, malformed input, and an absent header.

Build [WebLocalization.rvnproj](WebLocalization.rvnproj) with a matching development bundle. The sample starts an ephemeral listener, issues its own requests and stops the application.
