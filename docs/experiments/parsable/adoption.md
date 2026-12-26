# Evaluating Parsable adoption

On 2026-12-26 we tested which existing System.Runtime parsers could satisfy
both static members with only a conformance declaration. The proposed first
adopters are the eight fixed-width integers, Single, Double and Decimal.
They cover real configuration values and preserve NumberParseError through a
separately compiled reader. Each type retains the grammar and default culture
of its existing overloads.

| Existing parsers | Interpreter | JIT | Adoption decision to make |
| --- | --- | --- | --- |
| SByte, Byte, Int16, UInt16, Int32, UInt32, Int64, UInt64 | Pass | Pass | Adopt with NumberParseError |
| Single, Double, Decimal | Pass | Pass | Adopt with NumberParseError |
| Date, TimeOfDay, LocalDateTime | Pass | Pass | Review DateTimeParseError before adoption. OffsetMismatch describes a named-zone failure outside these three parsers |
| IntPtr, UIntPtr | Pass | Both rejected during generic specialization | Qualify native-width generic arguments first |

## Test conditions

The stable-based Raven experiment at 66fb7b48b compiled a scratch copy of
System.Runtime from neoCLR bd4bace92 with Parsable.rvn added and the matching
interface listed on each of the sixteen structs. Their Parse bodies were
unchanged. The parent Raven main compiler at d051acbc2 also compiled these
declarations. The inferred reader calls used the experiment compiler.

Compile the [reader](library/Reader.rvn) against this core as a library.
For each type, give the consuming app a typed fallback and call
`Read(settings, key, fallback, Culture.Invariant)` without explicit type
arguments. Compare the returned value with the type's direct Parse result.
Use 42 for integers and binary floating point, 1.25 for Decimal, 2024-02-29
for Date, 13:04:05.0000001 for TimeOfDay, and the same date and time joined
by T for LocalDateTime. For the malformed input xyz, infer the result in
a local before assigning it to the expected concrete Result type and
matching Failure with InvalidFormat. Run the same binaries on both engines.

Separate IntPtr and UIntPtr apps each reproduced the JIT error
“generic method arguments require supported closed shapes” at the generic
reader specialization. The other fourteen passed when compiled and run
without the two native-width calls. This qualifies the constrained call and
inference for the tested inputs. The existing parser suites remain responsible
for the individual grammars, culture behavior and numeric range boundaries.

## Contract and integration

Keep native Self and the invariant, unconstrained error parameter. A generic
reader can propagate a domain-specific error without requiring any common
error members. Callers that need a shared capability can constrain their own
operation. [.NET IParsable](https://learn.microsoft.com/en-us/dotnet/api/system.iparsable-1?view=net-10.0)
also supports static generic parsing with an explicit format provider. The
neoCLR contract lets a caller recover the parser's specific failure from Result.

Text-only types such as Boolean, Guid and Instant need an explicit policy
before adding a culture overload. Money needs a currency and ZonedDateTime
needs a time zone. Leave those contracts intact until a caller has a way to
supply the required context.

Integrate the metadata and runtime support first, then build Raven against
that metadata SDK. Exercise overload resolution on both Raven targets,
including competing overloads and ambiguous interface implementations.
Finally add the public interface, selected conformances and API reference in
neoCLR, and build the core and its generic consumer using the matching SDK.

At assessment time the experiment changes merged cleanly in Git with the
published neoCLR parents (498cf6144 and eb39670cb) and Raven parents
(d051acbc2 and e6b669124). The in-progress Raven bootstrap checkout at
96000f31d had a changelog conflict in the trial merge. Coordinate with its
owner and qualify the resulting compiler before integrating there. This
assessment leaves the four parent branches untouched.
