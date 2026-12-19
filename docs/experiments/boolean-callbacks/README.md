# Boolean callbacks — 2026-12-20

Import System.* for `OnTrue(action: () -> Void) -> bool` and
`OnFalse(action: () -> Void) -> bool`. The matching method invokes its
action synchronously once. Each method returns its receiver unchanged.
The callback expression itself follows ordinary argument evaluation.
A terminal callback failure prevents a return.

[System.Boolean in .NET](https://learn.microsoft.com/en-us/dotnet/api/system.boolean?view=net-10.0)
supports conditional code through ordinary language control flow.
NeoCLR adds these extensions for reporting a condition in a return
expression. They introduce a callback invocation on the matching path.
There is no change to Boolean storage or short-circuit operators.

The [sample](Main.rvn) checks both values, both chain orders, exact
callback counts and returning the status directly. See the
[native and interpreter checks](../../validation/boolean-20261220/checks.json).
