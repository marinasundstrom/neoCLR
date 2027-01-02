# Raven testing helpers

<a id="raven-testing-helpers-development"></a>

The [Neo.Testing API](/docs/api/Neo/Testing/) provides assertions, serial test execution and reports. Reference the `Neo.Testing` project under `extensions/Neo.Testing/src` or include its Raven sources in your test project. The compiler source generator is a separate host dependency.

## TestAttribute

```raven
[AttributeUsage(AttributeTargets.Method)]
public class TestAttribute : Attribute {
    init()
    init(description: string)
    var Description: string { get; set; }
    var Id: string { get; set; }
}
```

Marks a test method. The parameterless constructor sets Description to `""`; the
string constructor stores its argument. Named Description assignment is supported
and takes precedence over constructor data. Discovery reads metadata without
executing the constructor or setter. Empty text selects the qualified function
name for display. Changing the description does not change the test ID or order.

The repository convention prefers backtick identifiers when stating behavior.
Traditional names are valid when already clear. Whenever a test needs a prose
description, put it in the identifier and use `[Test]`; do not add a Test attribute
description. Attribute-description arguments remain supported for compatibility
and are exercised by dedicated framework contract fixtures:

```raven
[Test]
func `IPv4 parsing and canonical formatting round trip`() -> Result<unit, TestFailure> {
    CheckAddress("0.0.0.0", "0.0.0.0", false)?
    CheckAddress("127.0.0.1", "127.0.0.1", false)?
    CheckAddress("255.255.255.255", "255.255.255.255", false)?
    return Assert.True(true, "Valid address corpus completed")
}
```

See the executable [IP address tests](https://github.com/marinasundstrom/neoCLR/blob/main/runtime/System.Networking/test/IpAddressValuesTests/NeoClr/RuntimeTests/Tests.rvn)
for the helper and complete corpus. Helper and data-source functions keep ordinary
meaningful names. Existing clear test names such as AnyWithoutCurrent need no
rename. Moving description text into the function name changes its ID,
name-based filters and ordinal registration order. Backticks themselves are absent
from metadata, selectors and reports.

The marker uses .NET Method targeting, AllowMultiple=false and Inherited=true
usage defaults. The current discovery adapter inspects declarations only; it does
not implement inherited fixture discovery. `[Test(Description: "text")]` is the
named form, analogous to NUnit's Description property.

## Discovery and registration

`Neo.Testing.SourceGenerator` implements Raven’s compiler generator interface. Import its `Registration.props` into a Raven project and call `RegisterDiscoveredTests(suite: TestSuite)` once. Mark each module function with `[Test]`. The compiler generates typed calls in ordinal name order, including inline and provider rows. `Id` is optional. When supplied it must be nonempty and unique after row expansion. Use it to keep a selector stable across renames. [Build and project setup](https://github.com/marinasundstrom/neoCLR/tree/main/tools/testing#compiler-source-generation)


The host `NeoCLR.TestDiscovery` tool accepts a native test assembly, output registry
path, output JSON manifest path and explicit dependency files. It resolves exact
metadata identities through neoCLR introspection. It does not load executable code
or probe for dependencies. Unsupported signatures, missing dependencies, duplicate
IDs and an empty discovered set fail with exit code 2. Failure diagnostics identify
the declaration when its signature is available.

Supported tests are public/internal, nongeneric module functions
returning exactly `System.Result<System.Void, Neo.Testing.TestFailure>` from the
selected runtime/test catalogs. Other attributed declarations fail rather than
being ignored. Development discovery accepts Unicode and spaced function names,
including Raven backtick identifiers. Generated references quote namespace
components and the complete function name separately, so a period in a function
name is preserved. This requires the unreleased backtick-capable Raven compiler;
Preview 18's compiler predates that syntax. neoCLR metadata already carries these
names; this is a source-adapter change. Class fixtures and async tests remain gaps.
Parameterized tests require data attributes.

`scripts/discover-runtime-tests.py` compiles an inspection artifact and generates
`RegisterDiscoveredTests(suite: TestSuite)` plus `tests.json`. Include its output via
`NeoClrTestRegistry` in the test project, then compile the executable. The generated
typed function references retain precisely the selected test bodies for AOT.
Discovery is a host build step; guest module scanning/late loading remain gaps.
This is not a compiler source-generator API.

## Runner contract

The runner exposes the following APIs.

- `TestSuite.Add(id: string, name: string, body: () -> Result<unit, TestFailure>)`
  registers an executable case. `Skip(id, name, reason)` registers a skipped case.
  Nonempty unique IDs/names and nonempty skip reasons are required. Manual and
  discovered registrations may be combined; duplicate IDs fail configuration.
- `TestSuite.Run() -> TestRunReport` runs serially in registration order, continues
  after Result failures, and returns an error for invalid/empty registration before
  running bodies. Runtime Faults remain terminal; they are not assertion failures.
- `TestRunReport` has Results, Passed, Failed, Skipped, Error and ExitCode. ExitCode
  is 0 for successful runs, 1 for test failures, and 2 for configuration errors.
- `TestOutcome` has Passed, Failed(TestFailure) and Skipped(string) cases.
  `TestExecution` carries Id, Name and Outcome.
- `Assert.True(condition, message)` and `Assert.False(condition, message)` check Boolean conditions.
- `Assert.Equal(expected, actual)` and `Assert.NotEqual(unexpected, actual)` accept
  `bool`, `int`, `long` and `string` values.
- `Assert.Contains(substring, actual)` and `Assert.DoesNotContain(substring, actual)`
  use ordinal, case-sensitive string matching.
- `Assert.SequenceEqual(expected, actual)` compares two byte arrays in order. A failure
  identifies a length difference or the first mismatching index. Expected and Actual
  contain the lengths or decimal byte values.
- `Assert.Same(expected, actual)` and `Assert.NotSame(unexpected, actual)` compare object identity, including null references.
- `Assert.ApproximatelyEqual(expected, actual, tolerance)` accepts doubles and an inclusive, finite, nonnegative absolute tolerance. Equal infinities pass. Any NaN operand fails.
- `Assert.InRange(actual, minimum, maximum)` checks inclusive 64-bit integer bounds.
  An inverted range fails with both supplied bounds.
- `Assert.Empty(items)` and `Assert.Single(items)` check the length of a Raven array.
- `Assert.IsSome(value)` and `Assert.IsNone(value)` check an `Optional<T>`.
  `Assert.IsOk(value)` and `Assert.IsFailure(value)` check a `Result<T, E>`.
  Use a Raven case pattern when the test also needs to inspect a payload.
- Assertions return `Result<unit, TestFailure>`. Use `?` or return the result to
  propagate a failure. `TestFailure` provides Message, Expected and Actual strings.
- `ConsoleReporter.Write(report)` writes human-readable results. Its text is not a
  versioned machine protocol.

### Assertion failure data

A failed assertion returns `Failure(TestFailure)`. The suite stores that value in
`TestOutcome.Failed`. Read `failure.Kind` to identify the assertion and pattern-match
`failure.Data` to retrieve its operands. The runner does no reflection or serialization
of the values under test.

| Assertion | `AssertionData` on failure |
| --- | --- |
| Boolean condition or scalar comparison | `Booleans`, `Integers`, `Longs` or `Strings` with both original operands |
| Ordinal substring check | `Strings(substring, actualText)` |
| Object identity | `References(expected, actual)` retains both references |
| Floating-point proximity | `FloatingPoint(expected, actual, tolerance)` |
| Inclusive range | `Range(minimum, maximum, actual)` |
| Array count or unequal sequence lengths | `SequenceLengths(expected, actual)` |
| Equal-length byte arrays | `ByteMismatch(length, index, expected, actual)` for the first difference |
| Optional or Result case check | `Cases(expected, actual)` with the Raven case names |
| Custom failure | `Strings(expected, actual)` supplied to the constructor |

For `NotEqual`, the first operand holds the disallowed value. A byte mismatch keeps
a snapshot of the differing bytes even if the caller later mutates the arrays.
Existing fixtures can construct `TestFailure(message, expected, actual)`; these
failures have kind `Custom`. The console uses `Message`. JUnit writes
`AssertionName` as the failure's `type`, with the expected and actual display values
in the failure body.

Test IDs use length-prefixed assembly name, logical module name and qualified
function name followed by `()`. IDs are scoped to the selected assembly; descriptions,
metadata tokens and assembly versions are excluded. Discovery sorts ordinally by
qualified function name; manual additions retain their chosen registration order.

See the [complete repository contract and validation](https://github.com/marinasundstrom/neoCLR/blob/main/runtime/legacy/raven/tests/README.md).
Parallel scheduling and class fixtures remain proposals.


<a id="argumentsattribute-and-methoddatasourceattribute-development"></a>

## ArgumentsAttribute and MethodDataSourceAttribute

Testing follows [TUnit's attribute names](https://tunit.dev/docs/comparison/attributes/).
Both attributes target methods, allow multiple annotations and accompany `[Test]`.
They belong to `Neo.Testing`; they have no benchmark framework dependency.

`ArgumentsAttribute` constructor overloads are `(int)`, `(string)`, `(bool)`,
`(int, int)`, `(int, int, int)`, `(string, string)`, and `(string, int)`.
Each annotation supplies one complete row, whose values must exactly match the
function parameters. Null and general attribute arrays are unsupported native
metadata gaps. There are no data attribute properties or named arguments yet.

`MethodDataSourceAttribute(methodName: string)` names a public/internal parameterless,
nongeneric module function returning `T[]` for a test accepting one `T`. Unqualified
names resolve in the test's module; qualified names resolve in the same assembly.
Generated registration calls the provider once and captures each element. The
provider must return 1–10,000 rows in deterministic order. Sources execute at suite
registration, not during metadata inspection. Empty/oversized sources fault; invalid
provider signatures, duplicate sources/inline rows, and inline arity/type mismatches
fail discovery. An input object can contain multiple fields; sequences, tuple
spreading, async sources and source arguments are not yet supported.

Each row is a separately reported/filterable test. Inline selectors append `(values)`;
source selectors append `/Qualified.Provider[index]`. Indices are zero-based and
change meaning if source order changes. Source entries in the metadata inventory
have `dynamic: true`; they describe registration templates rather than enumerated
runtime cases. See the [tested data examples](https://github.com/marinasundstrom/neoCLR/blob/main/runtime/System.Runtime/test/TestDiscoveryContract/NeoClr/DiscoveryTests/Tests.rvn).


<a id="categoryattribute-development"></a>

## CategoryAttribute

`[Category("name")]` tags a `[Test]` module function and all its argument rows.
`CategoryAttribute : Attribute` has `init(name: string)` and read-only `Name: string`.
It targets methods and allows repeated annotations. Discovery rejects empty category
names; repeated identical names are deduplicated, and categories are sorted ordinally
in the metadata inventory. Categories affect selection, not case identity or order.
Class/assembly category inheritance is not supported yet.

`TestSuite.Add(id, name, body, categories: string[])` registers manual categories,
copying the array contents. Empty category names produce a registration error.
The existing three-argument overload registers an untagged test.
`RunCategory(category: string) -> TestRunReport` selects exact, case-sensitive category
matches. Combine `--category <name>` with an exact `--id` or substring
`--filter`. Empty input and unmatched selections return exit code 2.

### TraitAttribute

Use repeatable `[Trait("feature", "shipping")]` attributes for key/value
metadata. Generated and metadata-based registrations apply them to every row.
`--list --category integration --trait feature=shipping` shows their
intersection without executing tests. Omit `--list` to run it. The first
equals sign separates a nonempty key and value. Both match exactly and are
case sensitive. Manual registration accepts category and trait arrays, such
as `["integration"], ["feature=shipping"]`. `suite.RunTrait(key, value)`
selects a trait programmatically.

See the [testing project guide](https://github.com/marinasundstrom/neoCLR/blob/main/tools/testing/README.md)
for build/discovery commands, runner selection and project ownership.

### Escaped names and source adapters (development)

Data-source attributes take logical metadata names without backticks, either a
local function name or its qualified name. Ambiguous matches are rejected.
Generated adapters preserve Unicode text, including supplementary characters,
in both source references and string literals. Inline-row ID suffixes retain
canonical JSON spelling independently of Raven literal spelling.

Raven identifiers cannot contain a backtick or line break; discovery rejects names
it cannot represent in generated Raven source. These are source limitations, not
neoCLR metadata restrictions. Namespace metadata is still interpreted as dotted
qualification. Flattened qualified-name collisions are rejected as duplicate IDs;
this change does not introduce a new identity format.

### Async tests and per-case fixtures

Apply `[Test]` to a module function returning `Task<Result<unit, TestFailure>>`.
Generated registrations bind each test directly, including async methods and data rows.
Metadata discovery can supply the same typed registrations at build time.
Register the suite with `RegisterDiscoveredTests(suite)` and return
`await TestRunner.RunAsync(suite, arguments)` from async Main. A mixed suite
can contain synchronous and asynchronous cases. ID, name and category filters
run before the selected body starts. Manual registration uses `AddAsync`.

`suite.SetLifecycle(setup, cleanup)` installs synchronous callbacks around
each selected, runnable case. Cleanup runs after an awaited assertion failure
as well as success. For asynchronous resources, await release in the fixture
before returning the saved test outcome. Shipping’s integration tests demonstrate
this pattern and keep their original IDs for existing callers.

Use `--list` to print registered IDs and names without running fixtures or
test bodies. Add `--junit <path>` to a run (including a filtered run) for
a JUnit XML file with per-case elapsed seconds, expected and actual failure
values, and skip reasons. The console keeps its existing pass/fail summary.
Exit codes are 0 for success, 1 for failed assertions and 2 for runner errors.
