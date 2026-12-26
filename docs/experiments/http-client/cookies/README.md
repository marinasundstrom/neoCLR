# HTTP client cookies

Build ClientCookies.rvnproj against the development bundle. Pass the interpreter
or JIT command for ClientCookies.dll to `python3 verify.py`, with System.Runtime,
System.Networking, System.Data and System.Web loaded. The driver starts a loopback
HTTP peer and passes its origin to the guest.

The peer checks the complete Cookie field on ten requests. These include a retry
after a 503 sets cookies, two default clients, two handlers sharing a container,
and a handler with automatic cookies disabled. It also checks replacement,
expiry, path boundaries, Secure filtering and application-supplied headers.
