# Formatting a length into UTF-8

LengthDemo formats 2,400 metres as `2,40 km` using an explicit Swedish culture. The sample converts integral metres to decimal kilometres by setting the decimal scale and removing trailing zeros, preserving the exact value across the full signed Int32 range. The application’s LengthFormatter selects the unit and delegates the number to System.Globalization.DecimalFormatter. Call `formatter.Format(Length(2400), LengthUnit.Kilometers, Culture.SwedishSweden)` to return a string. Both formatters append to the same writer.

Build LengthDemo.rvnproj against a matching development bundle. The [formatting contract](../../api-docs/text-numbers.md#composable-utf-8-formatting-development) describes capacity failures and nested rollback.

The same sample formats a USD price of 1234.5. In en-US it prints `$1,234.50` with the default MoneyFormatter and `USD 1,234.50` with CurrencyDisplay.Code. In sv-SE those become `1 234,50 US$` and `1 234,50 USD`. The spaces in the Swedish output and after the US currency code are nonbreaking.
