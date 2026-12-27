# A nominal request handler

The experimental Neo.Web assembly declares the request pipeline's existing
call shape as a nominal type.

```raven
public type RequestDelegate = (context: HttpContext) -> Task<Result<unit, WebError>>
```

The consumer registers its dispatcher with `WebApplication.Run`. Inside the
dispatcher, a lambda becomes a RequestDelegate through target typing, and a
function already held in a structural function variable becomes a second
RequestDelegate. Each handles a real HTTP request through direct call syntax.
The two response bodies identify which delegate served each request.

**Design decision.** Keep the structural function signature for fixed-shape
handlers. Generic endpoint registrations accept `T: func` and use the handler
plan for dynamic invocation. Revisit a nominal RequestDelegate if multiple
parts of Neo.Web need to identify the same request-handler contract.

Run `verify.py --sdk SDK --compiler RVNC_DLL --hover-probe HOVER_PROBE_DLL`
with the matching experiment builds. The fixture compiles Neo.Web from source,
then compiles the consumer against its binary, checks hover and sends both
requests on the interpreter and JIT.
