# Retry a bodyless request

ClientRetries configures a real HttpClient and sends requests to a loopback peer.
The peer returns 503 twice for GET /items and 200 on the third attempt. For HEAD
it returns 429 with Retry-After, then 200. It records methods, attempt counts and
timestamps and checks that an unread intermediate response gets closed.

The client code for the GET is:

```raven
use client = HttpClient()
client.MaxRetries = 2
let body = (await client.GetString(origin + "/items"))!
```

The full fixture supplies a DelegatingHandler that appends a header. The peer
checks that the header occurs exactly once on every attempt. A custom policy
can also own retry decisions by leaving the client's count at zero.

Build ClientRetries.rvnproj against the development bundle, then pass the normal
interpreter or JIT command for ClientRetries.dll to `verify.py`. The driver
appends the ephemeral server origin as the first guest argument. Supply
System.Runtime, System.Networking, System.Data and System.Web as modules.
