# Networking

Use `System.Networking` to resolve host names and connect to peers over TCP.
For an HTTP service, see [Web and HTTP](/features/web/).

## Resolve a host name

This program prints the addresses your machine resolves for `localhost`,
one per line. A typical IPv4 result is `127.0.0.1`.

```raven
import System.*
import System.Concurrency.Tasks.*
import System.Networking.*

async func Main() -> Task<Result<(), DnsError>> {
    let addresses = (await Dns.GetHostAddresses("localhost"))?
    for address in addresses {
        Console.WriteLine(address.ToString())
    }
    return Ok(())
}
```

## Resolve and connect

The [socket client sample](/samples/socket-client/Main.rvn) uses those
addresses to send `Hi` to a TCP echo server.

On success the client connects to the test server, sends its greeting and
reads until the peer finishes sending. Its output includes `Sent Hi` and
`Received Hi; peer finished sending`. Name lookup can return a `DnsError`;
the subsequent connection can return a `SocketError`. The transport supports IPv4.

[Download the client and verifier](/samples/socket-client.zip) ·
[Download the two-process echo example](/samples/socket-echo.zip)

> **Preview availability** — The TLS and memory-window examples use the development libraries.

## Exchange bytes

TCP is a byte stream: reads and writes can complete with fewer bytes than requested.
Loop until your protocol has transferred its complete message, and distinguish EOF
from an error. Stream operations represent work that may complete later; a returned
Task does not imply a separate thread.

Own the connection for the whole exchange and dispose it when finished. Cancellation
is cooperative; buffers must remain valid until the operation acknowledges completion
and cleanup. [Stream APIs](/docs/streams.html) describe the common contracts.

<a id="development-memory-windows"></a>

### Memory windows

Socket receives take `Memory<byte>` and sends take `ReadOnlyMemory<byte>`,
including cancellation and shared-deadline forms. Whole arrays convert implicitly;
explicit windows preserve offsets without copying. Receives retain the destination
until completion; sends preserve the existing snapshot behavior. See the
[migration and lifetime contracts](/docs/sockets.html#development-memory-window-migration-2026-10-19).

<a id="shared-budgets-development"></a>

## Addresses and deadlines

`IPAddress.Parse` parses an address without DNS. Address values compare by family
and bytes. IPv4Address and IPv6Address have distinct concrete types; the current
socket backend rejects IPv6 before starting I/O. URI brackets and IPv6 scope
identifiers are not supported.

`NetworkDeadline` lets lookup, connection attempts and partial transfers share a
budget. A default deadline is expired. HTTP adds its own configurable total request
timeout, which does not remove shorter transport limits.

<a id="default-arguments-development"></a>

### Default arguments

Cancellation-aware operations now use `cancellationToken: CancellationToken = default`
in place of redundant forwarding overloads. Omitting it uses a non-cancellable token;
passing an explicit token keeps the existing cancellation behavior. Rebuild binary
consumers against matching libraries. See [parameter defaults and migration](https://github.com/marinasundstrom/neoCLR/blob/main/docs/parameter-defaults.md#runtime-api-consolidation-2026-10-30).

## Secure a connection

`SslStream` adds TLS over an owned byte transport, with explicit
certificate credentials and trust. Follow the [TLS guide](/docs/ssl-streams.html)
for supported hosts, setup and limitations. Each higher-level protocol still owns
its negotiation; HTTPS support does not enable PostgreSQL TLS automatically.

TLS plaintext handling now retains selected managed memory windows across awaits
and borrows slices for synchronous copy/control operations. The TLS staging buffers
remain owned arrays; public stream signatures still await coordinated migration.

## Read further

- [Socket contracts and limits](/docs/sockets.html).
- [System.Networking API](xref:System.Networking).
- [HTTP applications](/features/web/) and [SQL databases](/features/sql/).
