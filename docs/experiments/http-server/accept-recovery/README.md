# HTTP accept recovery

The fixture exercises the public HttpServer API with the real socket provider.
It fills the provider's socket table with loopback listeners and checks one-shot
failure, bounded Serve failure, and explicit shutdown during a pending retry.

For the recovery case the Python client opens a control connection first. Once
the server announces its HTTP port, the client sends a single GET, then signals
the server to free its sockets. The client must receive HTTP 200 and the body
`recovered` on that connection. The server checks its request counters.

Build AcceptRecovery.rvnproj against the development bundle, then pass the
normal interpreter or JIT command for the resulting assembly to the driver:

```sh
python3 verify.py neoclr run path/to/AcceptRecovery.dll --execution interpreter ...
```

Include the System.Runtime, System.Networking, System.Data and System.Web modules.
For the JIT use a matching compiler and native host.
