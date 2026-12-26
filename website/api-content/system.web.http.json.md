---
uid: N:System.Web.Http.Json
---
## JSON over HTTP

`JsonContent.Create` and `RespondJson` report `JsonWriteMappingError`.
`CreateNode` reports `JsonWriteLimitError`. A converter or factory rejection
retains its original error inside `ConverterFailure(cause)`.

`JsonContent.ReadNode` parses a buffered UTF-8 body. `JsonContent.Read<T>` and
the runtime-type overload can also report `JsonReadMappingError`. The async
content extensions accept buffered or one-shot streaming bodies and preserve
cancellation as a task outcome. `JsonContentBufferError` distinguishes unavailable
content from a buffered sequence that exceeds the snapshot limit.

`GetFromJson<T>` reports HTTP or buffered model-read failures and checks for a
successful status before decoding. `PostAsJson<T>` reports HTTP or mapping-write
failures and returns the response, including a non-success status.

`RespondJson` configures status 200 or the supplied status after serialization
succeeds. The exchange owner sends the response. Native model conversion requires
retained reflection metadata for the mapped types and their converters.

See the [HTTP JSON error contracts](/docs/json.html#http-content-conversion).
