# Fluent endpoint registration — 2026-12-13

Used the [endpoint builder setup](../web-builder-20261213/README.md) with
stable Raven main `544e0ed8a0f142596aad375d36778e46787817e0` on macOS ARM64.
RavenDoc rendered EndpointBuilderExtensions and all four methods. The source
fingerprint check passed.

## Operator probes

Compiled small library consumers with rvnc neoclr. In a function returning
`Result<EndpointBuilder, WebError>`, the following expression supplied
an EndpointBuilder to `return Ok(endpoint)` with the extensions enabled.

```raven
let api = app.MapGroup("/api/{apiVersion}")?
let v2 = api.WithApiVersion("2")?

let endpoint = v2.MapGet("/items/{id}", GetItem)
   .WithName("GetItemV2")
   .WithSummary("Get an item")
   .WithDescription("Returns the requested item.")
   .WithTags(["Items"])?
```

Adding `?` before every line break in the chain failed at WithSummary
with RAV0117 against the preceding API. With the new extensions the return
statement failed with RAV1503 because the result was nested. With the
original builder API, `input!.WithName("Item")!` and a separate
`let builder = input?` followed by `return builder.WithName("Item")`
compiled. These operator probes check compilation only.

Two additional probes exposed stable target gaps. Returning
`input?.WithName("Item")` as a nested Result reached NEOMETA001 for
BoundCarrierConditionalAccessExpression. Returning
`(input?).WithName("Item")` reached NEOMETA001 for a value block exiting
its enclosing expression. The fluent sample uses neither lowering.

Two more variants placed `?.` at the start of each continuation line
or at the end of each preceding line. Both produced RAV1503 at
`return Ok(endpoint)` with a nested Result. This follows Raven's documented
conditional mapping semantics and is separate from the native emission
gaps above. Changing line breaks alone cannot provide propagation.

## Execution

All [24 framework tests](tests.log) passed, including mapping failures,
first-error preservation, skipped updates, earlier metadata surviving a
later failure, and a final unwrap returning a usable builder. The HTTP
consumer that timed out in the preceding slice passed in this run.
This does not establish a fix for the intermittent timeout.

Native and interpreter [endpoint listings](endpoints.log) agreed on 22
registrations with ReadItemV2 on the version 2 GET. Interpreter coverage
is limited to registration and discovery. All [61 native HTTP checks](responses.json)
and [four sample tests](sample-tests.log) passed. The [build fingerprints](results.json)
cover the final sources. RavenDoc and staged diff checks passed.
