# Money rates supplied by a library

The billing library defines a record struct holding an hourly fee. Importing
`Example.Billing.*` supplies both arithmetic operators to the consuming app.
Dividing USD 100 by an hour and multiplying the rate by 90 minutes produces
USD 150. A zero denominator panics. Conversion to the hourly basis and the
final charge use Decimal arithmetic with its usual precision and range.

Run `python3 verify.py <neoCLR-bundle> <experimental-rvnc.dll>` from this
directory. The fixture builds two provider assemblies and compiles the consumer
against both. Each provider can be selected by its namespace import. Importing
neither leaves division undefined. Importing both makes division ambiguous
in either order.

The fixture uses the accompanying Raven patch (base commit `162c905a1`) for
native emission and discovery of imported binary extension operators.
