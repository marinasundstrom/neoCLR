# Build a Raven library

Build a library that exposes a weight conversion constant, then call it from a separate app. The library produces `ParcelTools.dll`. You can share its Raven project with other developers or give them the compiled DLL.

## Create the library project

[Set up the Preview 24 SDK](../try/#development) and create a directory named `ParcelTools`. Save this file as `ParcelTools.rvnproj` inside it. The SDK import selects the neoCLR target. The `Library` output type lets you publish types without writing a `Main` entry point.

```xml
<Project Sdk="Microsoft.NET.Sdk">
  <Import Project="$(NeoClrBundleRoot)/lib/NeoCLR.ClassLibrary.props" />
  <PropertyGroup>
    <TargetFramework>net10.0</TargetFramework>
    <OutputType>Library</OutputType>
    <AssemblyName>ParcelTools</AssemblyName>
    <EnableDefaultCompileItems>false</EnableDefaultCompileItems>
  </PropertyGroup>
  <ItemGroup>
    <Compile Include="Weights.rvn" />
  </ItemGroup>
</Project>
```

## Expose a type and build the DLL

Save the following as `Weights.rvn` beside the project file. The public class can be imported from another assembly.

```raven
namespace ParcelTools

public class Weights {
    static func GramsPerKilogram() -> int => 1000
}
```

From the `ParcelTools` directory, build with the Raven compiler:

```sh
rvnc neoclr --project ParcelTools.rvnproj
```

Look for `bin/neoclr/ParcelTools.dll` in the compiler output.

## Call it from an app

[Create a console project](project-references.md#create-the-app) named `Trip` alongside `ParcelTools`. In `Trip.rvnproj`, add this group inside the `Project` element:

```xml
<ItemGroup>
  <ProjectReference Include="../ParcelTools/ParcelTools.rvnproj" />
</ItemGroup>
```

Replace `Trip/Main.rvn` with a caller:

```raven
import System.*
import ParcelTools.*

func Main() {
    Console.WriteLine(Weights.GramsPerKilogram())
}
```

From `Trip`, build the app and its referenced project, then run it:

```sh
rvnc neoclr --project Trip.rvnproj
neoclr run bin/neoclr/Trip.dll --module ../ParcelTools/bin/neoclr/ParcelTools.dll
```

The app prints `1000`. Use the same two commands after editing the library. To distribute the compiled library separately, give the consumer `ParcelTools.dll` and any private DLLs it requires. The consumer can [reference a third-party DLL](project-references.md#reference-a-third-party-dll) from their own project.
