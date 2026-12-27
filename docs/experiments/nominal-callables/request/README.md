# A nominal request handler

Neo.Web declares the fixed request pipeline as a nominal callable.

```raven
public type RequestDelegate = (context: HttpContext) -> Task<Result<unit, WebError>>
```

The consumer registers its dispatcher with `WebApplication.Run`. Inside the
dispatcher, a lambda becomes a RequestDelegate through target typing, and a
function already held in a structural function variable becomes a second
RequestDelegate. Each handles a real HTTP request through direct call syntax.
The two response bodies identify which delegate served each request.

Middleware counts all three requests and calls its supplied `RequestDelegate`. The third request reaches a generic `MapGet` handler and returns its typed HTTP result.

Run `python3 verify.py --sdk SDK --compiler RVNC_DLL` with matching development builds. The fixture compiles Neo.Web from source, compiles the consumer against its binary, and sends the three requests on the interpreter and JIT. Supply `--hover-probe HOVER_PROBE_DLL` to check the imported type's hover text as well.
