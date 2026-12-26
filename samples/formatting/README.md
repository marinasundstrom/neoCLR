# Formatting a length into UTF-8

LengthDemo formats 2,400 metres as `2,40 km` using an explicit Swedish culture. The application’s LengthFormatter selects the unit and delegates the number to System.Globalization.DecimalFormatter. Both formatters append to the caller’s FormatWriter. Decode the committed bytes when a string is needed.

Build LengthDemo.rvnproj against a matching development bundle. The [formatting contract](../../api-docs/text-numbers.md#composable-utf-8-formatting-development) describes capacity failures and nested rollback.
