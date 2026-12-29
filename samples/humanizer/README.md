# Humanize numbers, time and identifiers

The [sample](Main.rvn) displays the same integer in three forms for each language.

```text
forty-two / forty-second / 42nd
fyrtiotvå / fyrtioandra / 42:a
You finished 2nd.
Du kom på andra plats.
1 file is ready.
1 fil är klar.
2 files are ready.
2 filer är klara.
Published yesterday.
Publicerad torsdag 29 februari 2024.
Publié hier.
Début : il y a 3 heures. Durée : 2 heures et 5 minutes.
Start: 2024-03-01T09:00:00.0000000Z. Tid: 02:05:00.
yesterday
3 hours ago
2 hours, 5 minutes
i går
för 3 timmar sedan
2 timmar, 5 minuter
il y a 3 heures
dans 3 heures
2 heures et 5 minutes
en fil
ett brev
2 people
two people
tjugoen filer
soixante-et-onze lettres
1re place / première place
quatre-vingt-dixième
septante-et-une lettres
1re place / première place
nonantième
HTTP server response ID
HttpServerResponseId
httpServerResponseId
http_server_response_id
http-server-response-id
```

For the ranking, the app passes `HumanizedInteger(2)` to both localizers. The [English catalogue](resources/en-US.json) uses `{0:ordinal}` and the [Swedish catalogue](resources/sv.json) uses `{0:ordinal-words}`.

For the file count, `GetPlural("Files", count)` selects the complete sentence from `Files.one` or `Files.other`.

The temporal examples compare two dates across leap day, compare two UTC instants, and describe a 125-minute duration. The sample supplies the reference date and instant so the output is repeatable.

The sample supplies the common gender for `fil` and the neuter gender for `brev`.

The counted-noun examples supply the English pair `person/people` and the Swedish pair `fil/filer`. Changing the display to words keeps the same plural form.

The last five lines turn `HTTPServerResponseID` into a label and four identifier styles. The label keeps HTTP and ID in capitals.

Build a development SDK with `--with-humanizer`, set `NeoClrBundleRoot` to that SDK and put its matching `rvnc` and `neoclr` on your path. Run `./run.sh interpreter` or `./run.sh jit` from this folder. [Neo.Humanizer](../../extensions/Neo.Humanizer/)


## Relative dates in messages

Pass `HumanizedDate(published, comparisonDate)` to `String.Format` or to a localizer. The resource chooses `{0:relative}` for wording such as “yesterday” or “i går”, or a date pattern such as `{0:dddd d MMMM yyyy}` for an absolute date. A plain `{0}` uses the ordinary date format for the supplied culture. Relative wording is available in English, Swedish and French. In France and Switzerland the three adjacent days read “hier”, “aujourd’hui” and “demain”. Larger differences use a count, such as “il y a 2 jours” or “dans 2 jours”. Other languages use the same fallback as `Date.Humanize`, the absolute date in the requested culture.


The `RunSummary` message receives `HumanizedInstant(start, asOf)` and `HumanizedDuration(elapsed)`. French selects `{0:relative}` and `{1:humanized}`. Swedish requests the same values as a UTC timestamp and a constant-format duration using `{0:O}` and `{1:c}`.
