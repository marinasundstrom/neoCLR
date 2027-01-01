# Build a Raven library

Package a public Raven type in `ParcelTools.dll` so another app can call it. These commands use the development SDK. With [Preview 25](../try/#development), use `rvnc neoclr --project ParcelTools.rvnproj` to build the library.

## Write the library

Create a `ParcelTools` directory and save this type in `Weights.rvn`. Its public method returns the number of grams in one kilogram.

```raven
namespace ParcelTools

public class Weights {
    static func GramsPerKilogram() -> int => 1000
}
```

## Build the DLL

Save `ParcelTools.rvnproj` beside the source file. Set the output type to `Library` and include `Weights.rvn`:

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

Build from the `ParcelTools` directory:

```sh
neo build
```

The compiler writes `bin/neoclr/ParcelTools.dll`. You can give that assembly and its private dependencies to a developer who wants to [reference the DLL](project-references.md#reference-a-third-party-dll).

## Call the library from another project

To develop the two projects together, [create a console app](project-references.md#create-the-app) named `Trip` alongside `ParcelTools`. Add the library project to `Trip.rvnproj`:

```xml
<ItemGroup>
  <ProjectReference Include="../ParcelTools/ParcelTools.rvnproj" />
</ItemGroup>
```

Replace `Trip/Main.rvn` with this program:

```raven
import System.*
import ParcelTools.*

func Main() {
    Console.WriteLine(Weights.GramsPerKilogram())
}
```

From `Trip`, run the project. Raven builds the referenced library before the app:

```sh
neo run
```

The app prints `1000`. With Preview 25, use `rvnc neoclr --project Trip.rvnproj` followed by `neoclr run bin/neoclr/Trip.dll`. Raven placed `ParcelTools.dll` and `Trip.deps.json` beside `Trip.dll`. You can [move the complete output directory](project-references.md#run-from-a-relocated-directory) and launch the copy with `neo Trip.dll` (`neoclr run Trip.dll` in Preview 25).
