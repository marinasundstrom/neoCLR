# Optional, Result and propagation

When a console program asks for a line, three things can happen. The reader can
supply text, reach the end of the stream, or encounter a read error.
`Console.ReadLine()` expresses all three in `Result<Optional<string>, TextReadError>`.

> **Preview availability** — The examples use the development SDK.

<a id="handling"></a>
<a id="error-and-optional-result-handling-in-raven"></a>
<a id="optional-result-and-propagation-in-raven"></a>
<a id="example"></a>

## Read one line

```raven
{{CONSOLE_PROPAGATION_SAMPLE}}
```

The `?` in `result1?` extracts the successful `Optional<string>` or returns
the read error to the caller. The `Some(input)` pattern then decides whether
there is a line to process:

| Input | Read outcome | What the sample does |
| --- | --- | --- |
| A line containing `Ada` | `Ok(Some("Ada"))` | Prints `Input is: Ada`. |
| An empty line | `Ok(Some(""))` | Prints the `Input is: ` prefix with an empty value. |
| End of stream | `Ok(None)` | Prints `No input` and returns success. |
| Invalid UTF-8 | `Failure(...)` | Propagates the error. The entry point writes `Could not read input` to standard error. |

### Use if let for a success branch

```raven
{{CONSOLE_IF_LET_SAMPLE}}
```

The guard in the first version makes `input` available after the guard. The
second version keeps it inside the success branch. Both produce the outcomes
above. [Download the console examples](/samples/console-streams.zip)

<a id="operators"></a>

## Composing outcomes

Use `Map` when the next operation returns a value and `Then` when it returns
another outcome. Use `OrElse` when absence or failure should trigger a fallback:

```raven
{{OUTCOME_OPERATORS_SAMPLE}}
```

[Complete operator example](/samples/library-outcome-operators.rvn) ·
[Expected output](/samples/library-outcome-operators.expected.txt)

<a id="operator-list"></a>

<a id="the-current-operator-set"></a>

### Choose a fallback

Use `UnwrapOr` for a value you already have. Use `UnwrapOrElse` when computing
the fallback should happen only on absence or failure. If the caller needs
the reason for a failure, keep the `Result`; converting it to an iterable
drops the error. [Optional operators](/docs/api/System/OptionalOperators/index.html) ·
[Result operators](/docs/api/System/ResultOperators/index.html)

<a id="error-payloads"></a>
<a id="errors-are-ordinary-values"></a>
<a id="adhoc-errors"></a>
<a id="preserve-several-error-types"></a>
<a id="limits"></a>

## Behavior and limits

Use `None` to represent absence. A default, uninitialized union carrier has no
active case. To preserve the reason an operation failed, return `Failure(error)`.
The error can be an ordinary value, including a named error type or a union of
several types. [Choose a recovery contract](/features/error-handling/#choose-the-outward-error-contract)

<a id="direction"></a>
<a id="planned-work-and-open-questions"></a>
<a id="feedback"></a>
<a id="questions-and-contributions"></a>
<a id="printing-the-current-call-stack"></a>

[Union contracts](/docs/unions.html) · [Capture a stack for diagnostics](/features/error-handling/#capture-stacks-deliberately)
