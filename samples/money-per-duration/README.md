# Calculate a price for elapsed time

The sample constructs `MoneyPerDuration(Money(20m, Currency.SEK), Duration.FromMinutes(30))`, writes the original quote to JSON, reads it back, then multiplies the restored rate by 45 minutes. It prints:

```text
20 SEK/30 min
40 SEK/h
{"money":{"amount":20,"currency":"SEK"},"per":{"value":30,"unit":"min"}}
30 SEK
```

The sample owns the JSON contract. It writes the exact decimal amount, currency code and signed period. Whole hours or minutes are encoded with `h` or `min`; other periods use 100 ns ticks. Display culture affects only the formatted rate.

With `NeoClrBundleRoot` pointing to a development SDK built with `--with-units`, build `MoneyPerDurationDemo.rvnproj` and run the resulting `bin/neoclr/MoneyPerDurationDemo.dll`.
