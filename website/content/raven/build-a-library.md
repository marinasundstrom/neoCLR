# Build a Raven library

Package a public Raven type in `ParcelTools.dll` so another app can call it. Start in a shell configured for the [Preview 24 SDK](../try/#development).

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

Run the Raven compiler from the `ParcelTools` directory:

```sh
rvnc neoclr --project ParcelTools.rvnproj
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

From `Trip`, compile the app and its library. **Preview 24 requires `--module` for each private DLL at launch**, including a DLL built from a project reference:

```sh
rvnc neoclr --project Trip.rvnproj
neoclr run bin/neoclr/Trip.dll --module ../ParcelTools/bin/neoclr/ParcelTools.dll
```

The app prints `1000`. After changing `Weights.rvn`, use the same commands to rebuild the library and run the app with its new implementation.


With a matching development SDK, the application build stages this DLL automatically. See [running a relocated app](project-references.md#run-from-a-relocated-directory-development-sdk).
