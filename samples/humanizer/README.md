# Spell a number and its position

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
```

For the ranking, the app passes `HumanizedInteger(2)` to both localizers. The [English catalogue](resources/en-US.json) uses `{0:ordinal}` and the [Swedish catalogue](resources/sv.json) uses `{0:ordinal-words}`.

For the file count, `GetPlural("Files", count)` selects the complete sentence from `Files.one` or `Files.other`.

Build a development SDK with `--with-humanizer`, set `NeoClrBundleRoot` to that SDK and put its matching `rvnc` and `neoclr` on your path. Run `./run.sh interpreter` or `./run.sh jit` from this folder. [Neo.Humanizer](../../extensions/Neo.Humanizer/)
