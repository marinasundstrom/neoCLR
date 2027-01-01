# Publish Echo on Linux and Windows x64

The development SDKs with console AOT support can turn the [Echo sample](../samples/cli-arguments) into a native executable on the matching host. Published Preview 25 x64 archives support the JIT and interpreter. Use an AOT-enabled development archive for these steps.

## GNU/Linux x64

Extract the Linux SDK. Building the Raven project requires the .NET 10 SDK. Publishing requires Python 3, a C compiler, glibc development headers and GNU binutils on the build machine.

```sh
export NeoClrBundleRoot="$PWD/neoclr-linux-x64"
export PATH="$NeoClrBundleRoot/bin:$NeoClrBundleRoot/sdk/bin:$PATH"
cp -R "$NeoClrBundleRoot/samples/cli-arguments" echo
cd echo
rvnc neoclr --project Echo.rvnproj --no-build-references
cd bin/neoclr
neoclr publish -r linux-x64 Echo.dll
./publish/linux-x64/Echo "two words" café
```

## Windows x64

Extract the Windows SDK. Start an x64 Visual Studio developer PowerShell with MSVC, the Windows SDK, Python 3 and the .NET 10 SDK installed.

```powershell
$env:NeoClrBundleRoot = (Resolve-Path .\neoclr-win-x64).Path
$env:Path = "$env:NeoClrBundleRoot\bin;$env:NeoClrBundleRoot\sdk\bin;$env:Path"
Copy-Item "$env:NeoClrBundleRoot\samples\cli-arguments" echo -Recurse
Set-Location echo
rvnc neoclr --project Echo.rvnproj --no-build-references
Set-Location bin/neoclr
neoclr publish -r win-x64 Echo.dll
.\publish\win-x64\Echo.exe "two words" café
```

On either host, Echo prints the following lines and exits successfully.

```text
two words
café
```

The native program takes arguments directly. It can run with the operating system libraries alone. The publisher places it under `publish/<RID>` beside the input assembly.

## Qualification

The [January 1 clean-install run](https://github.com/marinasundstrom/neoCLR/actions/runs/53130336391) used runtime revision `1cbc6f452` and the compiler, framework and unmodified Echo source from the macOS ARM64 Preview 25 kit. Each target built the project from its extracted SDK on a fresh machine. The checks removed the source tree, ran the managed assembly on the JIT and interpreter, published it, deleted the managed assembly, and launched the native executable directly.

| Build and execution host | Published format | SDK archive SHA-256 |
| --- | --- | --- |
| [Ubuntu 22.04 x64](https://github.com/marinasundstrom/neoCLR/actions/runs/53130336391/job/164526980961) | x86-64 ELF | `74d0d7a5b384c7f804216ea9dc0cd5b32ee4d9ae288d2ab0fc438155050b6e61` |
| [Windows Server 2022 x64](https://github.com/marinasundstrom/neoCLR/actions/runs/53130336391/job/164527230486) | AMD64 PE | `60b0a12893c1c2538536eda64a6d4bf0f926dec6211f38247644ca6d7f61e754` |

Both programs printed all six arguments in order, including a space-containing argument, an empty argument, `café`, and three option-like strings. Both exited with status zero and empty standard error. Publishing an invalid replacement failed and preserved the previous executable byte-for-byte. This qualifies the synchronous console sample. HTTP hosting and other application profiles need their own executable workloads.

### Follow-up on Linux HTTP hosting

The [clean-install WebHello run on Ubuntu 22.04 x64](https://github.com/marinasundstrom/neoCLR/actions/runs/53133250730/job/164535369589) used development revision `7e36ed7ba` with the Preview 25 compiler and framework. The SDK archive SHA-256 was `34a423009feffd36bbc5ebe3d57418c4b726066cd584ae4bbd2c8d43ee2d6835`.

The runner built the installed greeting project, staged its route-parameter retention policy and published with `neoclr publish -r linux-x64 --profile http`. It deleted the managed assembly and launched the native executable in a fresh directory with only its configuration. The same process returned HTTP 200 with the exact bodies `Hello, Ada!` and `Hello, Linus!` on successive loopback requests. [Reproduce the greeting](../samples/web/hello/README.md).

### Follow-up on Windows HTTP hosting

The [Windows Server 2022 x64 clean-install check](https://github.com/marinasundstrom/neoCLR/actions/runs/53137686272/job/164548376016) built the same WebHello project using the Preview 25 compiler and framework. The development SDK combined the [native binaries built at 59349f82d](https://github.com/marinasundstrom/neoCLR/actions/runs/53135399505/job/164541005167) with the UTF-8 reflection reader from `33454925e`. Its archive SHA-256 was `f3de35ccb74f7e451bee92d80184b8f1fec0c72d03067e2f73dd39397d63a35b`.

The runner published with `neoclr publish -r win-x64 --profile http`, deleted the managed assembly and launched `WebHello.exe` with its configuration in a fresh directory. Successive requests to the same process returned HTTP 200 and the exact bodies `Hello, Ada!` and `Hello, Linus!`. [Reproduce the greeting](../samples/web/hello/README.md#windows-x64).
