# Run and publish the Neo Web greeting

With the development SDK on your path, start the project from this directory:

```sh
neo run
```

Open `http://127.0.0.1:8080/hello/Ada` to see `Hello, Ada!`. Press Ctrl-C to stop the server.

## Linux x64

To publish it as a native executable, extract a Linux x64 development SDK that includes the HTTP AOT profile. Install the .NET 10 SDK to compile the Raven project, and Python 3, a C compiler, glibc development headers and GNU binutils to publish it.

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

## Windows x64

Extract an HTTP-enabled Windows development SDK. Open an x64 Visual Studio developer PowerShell with Python 3 and the .NET 10 SDK installed.

```powershell
$env:NeoClrBundleRoot = (Resolve-Path .\neoclr-win-x64).Path
$env:Path = "$env:NeoClrBundleRoot\bin;$env:NeoClrBundleRoot\sdk\bin;$env:Path"
Copy-Item "$env:NeoClrBundleRoot\samples\web\hello" hello -Recurse
Set-Location hello
rvnc neoclr --project WebHello.rvnproj --no-build-references
Copy-Item WebHello.retention.json bin/neoclr/
neoclr publish -r win-x64 --profile http bin/neoclr/WebHello.dll
.\bin\neoclr\publish\win-x64\WebHello.exe
```

The sample reads `appsettings.toml` from the current directory. From a second terminal, run `curl.exe -fsS -H "Accept: text/plain" http://127.0.0.1:8080/hello/Linus`. The expected response body is `Hello, Linus!`.
