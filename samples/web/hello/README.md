# Publish the Neo Web greeting on Linux x64

The greeting takes a name from the request path and returns plain text. To publish it as a native executable, extract a Linux x64 development SDK that includes the HTTP AOT profile. Install the .NET 10 SDK to compile the Raven project, and Python 3, a C compiler, glibc development headers and GNU binutils to publish it.

From the directory where you extracted the SDK, run the following commands.

```sh
export NeoClrBundleRoot="$PWD/neoclr-linux-x64"
export PATH="$NeoClrBundleRoot/bin:$NeoClrBundleRoot/sdk/bin:$PATH"
cp -R "$NeoClrBundleRoot/samples/web/hello" hello
cd hello
rvnc neoclr --project WebHello.rvnproj --no-build-references
cp WebHello.retention.json bin/neoclr/
neoclr publish -r linux-x64 --profile http bin/neoclr/WebHello.dll
```

The retention file tells the publisher to keep the module metadata Neo Web inspects when binding the handler parameter. To run the server, place `appsettings.toml` in its working directory and start the published executable.

```sh
mkdir -p deploy
cp bin/neoclr/publish/linux-x64/WebHello appsettings.toml deploy/
(cd deploy && ./WebHello)
```

In another terminal, request a greeting. The sample listens on port 8080 by default. Set `Server__Port` when starting the executable to choose another port.

```sh
curl -fsS -H 'Accept: text/plain' http://127.0.0.1:8080/hello/Ada
```

The response body is `Hello, Ada!`. Press Ctrl+C in the server terminal to stop it.
