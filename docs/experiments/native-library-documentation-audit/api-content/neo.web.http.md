---
uid: N:Neo.Web.Http
---
## Typed HTTP outcomes

Development response contracts live in this module. `HttpResult` exposes status
and execution; `Results<TResult1, …>` restricts a handler to two through six
alternatives. Concrete outcomes convert directly into the union and can be
matched with inferred payload types. `Http.Ok(let value)` is unambiguous when
`Http` aliases `Neo.Web.Http`, even with the standard Result.Ok in scope.

See the [type/member contract, examples and current writer limits](/docs/neo-web.html#typed-buffered-results).
The old `Neo.Web.HttpResult<T>` API has been removed.
