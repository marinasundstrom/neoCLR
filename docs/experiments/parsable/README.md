# Typed parsing with native Self

This experiment uses the existing Date.Parse overloads as witnesses for
[Parsable<TError>](Parsable.rvn). Both return the concrete Date and its
DateTimeParseError. The single-argument overload uses Culture.Current.
The culture-taking overload lets a configuration reader choose the convention
for its data. A static member lets callers parse the first value of a type
without constructing a receiver.

See the [real-type adoption assessment](adoption.md) for engine results and proposed integration order.

## Configuration reader

The experiment compiler infers a missing method argument from a single
implemented view of an invariant, one-parameter interface. In the example,
the fallback fixes `T` as `Date`. Its implementation of
`Parsable<DateTimeParseError>` then fixes `E`. The caller writes
`Read(settings, "date", fallback, Culture.Invariant)` and the generic reader
calls `T.Parse(text, culture)`. Ambiguous implementations leave the call
unresolved. Values already inferred from ordinary arguments still have to
satisfy the declared constraint.

The [library](library/Reader.rvn) owns the generic reader. The
[consuming app](app/Main.rvn) references its compiled DLL and calls the reader
with a Date fallback and no explicit type arguments. For malformed calendar
data, the app first binds the result to an unannotated local, then assigns it
to `Result<Date, DateTimeParseError>` and matches `OutOfRange`. It also checks
a leap day, a missing key, Egyptian Arabic digits and the ambient overload. The [callback reader](reader/Main.rvn) provides the comparison
without constraint inference. The [variance probe](variance/Main.rvn)
continues to fail native metadata encoding because variant interfaces cannot
use Self.

A second library, LoggingValues, defines [LogVerbosity and VerbosityParseError](logging/LogVerbosity.rvn).
It and ConfigurationReader compile independently. The [app](app/CheckVerbosity.rvn)
references both DLLs and supplies the imported value type to the imported reader.
Passing `LogVerbosity.Normal` as the fallback fixes the value type. The reader
calls its static parser for present settings, while the app infers the full
result before checking it against `Result<LogVerbosity, VerbosityParseError>`.
An empty setting produces `Empty`, an unrecognized token produces
`UnknownName(name)` with the original input, and a missing key returns the
fallback. Both this call and the Date call use the same compiled reader DLL.

LoggingValues also defines a [per-source logging switch](logging/LogSwitch.rvn).
Its declaration implements `Parsable<LogSwitchError<TSource>>`. For a
`LogSwitch<string>` fallback the implemented interface supplies
`LogSwitchError<string>` as the reader’s error type. The [consumer](app/CheckLogSwitch.rvn)
calls the same reader with integer and string source types, checks the parsed
switch state and a missing-key fallback, and matches each closed error union.
The invalid-token case retains the original setting text. A separate negative
compile check pairing `LogSwitch<string>` with `LogSwitchError<int>` produced
RAV0320. Both compiler tracks passed the positive calls on the interpreter
and JIT using their previously compiled reader DLLs.

A third library, LogSwitchReader, exposes [ReadSwitch<TSource>](switch-reader/ReadSwitch.rvn).
It references ConfigurationReader for the generic operation and LoggingValues
for the switch and its error union. It calls the compiled reader while
`TSource` is still open. Inside the helper, the unannotated local
`let result = Read(settings, key, fallback, Culture.Invariant)` infers
`Result<LogSwitch<TSource>, LogSwitchError<TSource>>` from the fallback.
The app imports the helper from its DLL, closes it at `int` and `string`,
and checks the resulting values, missing-key fallback, and typed failures. Forcing `LogSwitchError<int>` inside the open
helper produced RAV0320 because that error type cannot satisfy every caller. The
four-assembly app passed on both engines with each experiment compiler. A
consumer-side negative check assigning the result of `ReadSwitch<string>`
to `Result<LogSwitch<string>, LogSwitchError<int>>` produced RAV1504.

Use [run.sh](run.sh) with RVNC pointing at the experiment compiler,
NeoClrBundleRoot at a matching development bundle and JIT_HOST at its host
library. The script rebuilds a scratch core with the experimental interface
and compiles each library and the app in separate driver invocations. Both
engines load the same app with ConfigurationReader, LoggingValues, and
LogSwitchReader as separate modules. NEOCLR and
JIT_COMPILER can override the default release tools. Date’s conformance lives in the scratch core.

Raven main d051acbc2 initially returned RAV1501 for the inferred call.
Supplying both arguments reached native emission, which rejected the
declaration. The experiment retains the dependent interface bound in native
metadata. The native regression test checks that a mismatched error type is
rejected and that the method-parameter ordinal survives a metadata round trip.
When reading the library, the metadata importer resolves `Parsable<E>` using
the declaring method’s generic arguments. The consumer sees the very same
`E` that appears in the return type. The reader’s bound is still the simple `Parsable<E>` even when
the supplied `E` is a constructed type. Inferring a parameter nested inside
the reader’s constraint pattern, or inferring from variant or multiple-argument
interfaces, remains outside this experiment.

Keep the error parameter invariant and unconstrained for now. A diagnostic
consumer can require System.Error separately when it needs Message or Cause.
A future ParseError contract needs an operation shared by its consumers. A
bound alone gives the compiler no unique error type to select.

The culture overload selects Date's existing numeric grammar. For example,
ar-EG accepted ٢٠٢٤-٠٢-٢٩ on both engines. An initial en-GB probe with
29/02/2024 returned a parse failure. Parsing the ambient display produced
by Date.ToString() also failed on the test host. The contract therefore
does not promise that every culture's display string is parseable.

Both the stable-based and bootstrap-based C# compiler hosts compiled the
direct reader against the scratch core, and each binary passed on the neoCLR
interpreter and JIT. The bootstrap inference implementation written in Raven
also emitted in the focused compiler-port harness. These results qualify the
experiment separately from a full self-hosted compiler rebuild.
