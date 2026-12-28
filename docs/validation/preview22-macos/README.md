# Preview 22 macOS ARM64 qualification

The distribution uses runtime revision `f109a9911aeced5a674609adc9348947dc1a137d`, [Raven `3a8af4092`](https://github.com/marinasundstrom/raven/commit/3a8af4092455eb76aa8f3e615487885b5fc2be58) and libraries built from main with the packaged compiler. The [release manifest](https://github.com/marinasundstrom/neoCLR/releases/download/v0.1.0-preview.22/release-manifest.json) records the inputs and archive hashes.

- The interpreter verifier checked 3970 files from the extracted archive and passed the collections, tasks and JSON examples. HTTP requests returned 200, 201, 400 and 404 as expected, and the bundled HTTP client and server both exited successfully. On the shared build machine, the tasks sample exceeded the verifier’s 180-second wall-clock limit, and the HTTP server exceeded its 60-second readiness limit. The qualification rerun retained successful receipts and used a longer time limit with the same output checks.
- The extracted SDK compiled the included stopwatch, JSON, XML, collection query and PostgreSQL people projects. The collection query printed Ada and Jo followed by the ages 36, 15 and 22 on both the interpreter and JIT. The JIT emitted DAM2004, its warning about reflection inside dynamically dispatched bodies.
- All packaged VSIX server files matched the SDK language server. The SDK's NuGet dependencies were checked against the tool attribution inventory.

The PostgreSQL sample qualification covers compilation. The standalone AOT kit and Windows are outside this release.
