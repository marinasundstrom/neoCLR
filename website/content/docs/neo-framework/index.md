# Neo framework

The `Neo.*` modules provide application services, web hosting, testing and benchmarking. Start with the module that owns the service your application uses.

| Application concern | Module |
| --- | --- |
| Tests and assertions | [Neo.Testing](/docs/api/Neo/Testing/) · [Discovery and runner](/docs/testing.html) |
| Benchmark workers and measurements | [Neo.Benchmarking](/docs/api/Neo/Benchmarking/) · [Engine selection](/docs/benchmarking.html#engine-selection) |
| Number words and ordinals | [Neo.Humanizer](/docs/api/Neo/Humanizer/) |
| Physical quantities and unit formatting | [Neo.Units](/docs/api/Neo/Units/) |
| Hosting and endpoints | [Neo.Web](/docs/api/Neo/Web/) · [Neo.Web.Http](/docs/api/Neo/Web/Http/) |
| Configuration and typed options | [Neo.Configuration](/docs/api/Neo/Configuration/) · [Neo.Options](/docs/api/Neo/Options/) |
| Service registration | [Neo.DependencyInjection](/docs/api/Neo/DependencyInjection/) |
| Logging and localization | [Neo.Logging](/docs/api/Neo/Logging/) · [Neo.Localization](/docs/api/Neo/Localization/) |

The [Neo Web guide](/features/neo-web/) shows these services in a running application. For the underlying HTTP client and server, see [System.Web.Http](/docs/api/System/Web/Http/).
