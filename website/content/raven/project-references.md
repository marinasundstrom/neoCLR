# Create a Raven app and reference libraries

Use the Raven compiler to build a console app that converts 36 km/h to metres per second. It uses Neo.Units from the [installed neoCLR SDK](../try/#development).

## Create the app

Create a directory named `Trip` and save this program as `Main.rvn`:

```raven
import System.*
import Neo.Units.*

func Main() {
    let speed = Speed.FromKilometersPerHour(36m)
    Console.WriteLine(speed.ToString())
}
```

Beside it, create `Trip.rvnproj`. The SDK import selects the neoCLR target and supplies the reference to Neo.Units.

```xml
<Project Sdk="Microsoft.NET.Sdk">
  <Import Project="$(NeoClrBundleRoot)/lib/NeoCLR.ClassLibrary.props" />
  <PropertyGroup>
    <TargetFramework>net10.0</TargetFramework>
    <OutputType>Exe</OutputType>
    <AssemblyName>Trip</AssemblyName>
    <EnableDefaultCompileItems>false</EnableDefaultCompileItems>
  </PropertyGroup>
  <ItemGroup>
    <Compile Include="Main.rvn" />
  </ItemGroup>
</Project>
```

From `Trip`, build and run the app:

```sh
rvnc neoclr --project Trip.rvnproj --no-build-references
neoclr run bin/neoclr/Trip.dll
```

The output is `10 m/s`. For other conversions and display formats, see [Units of measurement](../features/units/).

## Choose a project or assembly reference

**Preview 24 requires `--module` for each private DLL at launch.** This applies to project references and assembly references on both the JIT and interpreter. The SDK locates shared framework libraries such as Neo.Units automatically.

Raven currently uses MSBuild to read `.rvnproj` files, so the two reference forms work much as they do in a C# project. Choose one based on what you have:

| Library input | Reference in `Trip.rvnproj` | What Raven does |
| --- | --- | --- |
| Source project (`.rvnproj`) | `ProjectReference` | Builds the library before compiling the app. |
| Compiled assembly (`.dll`) | `Reference` with `HintPath` | Reads the types and members from the supplied DLL. |

For either path below, use the [ParcelTools example library](build-a-library.md). Add `import ParcelTools.*` to `Main.rvn` and this line inside `Main`:

```raven
Console.WriteLine(Weights.GramsPerKilogram())
```

When you run the app, expect a second line of output: `1000`.

### Reference another Raven project

Place the `ParcelTools` project beside the `Trip` directory. Add this item group inside the app’s `Project` element:

```xml
<ItemGroup>
  <ProjectReference Include="../ParcelTools/ParcelTools.rvnproj" />
</ItemGroup>
```

From `Trip`, build both projects with one command, then pass the library output to the runtime:

```sh
rvnc neoclr --project Trip.rvnproj
neoclr run bin/neoclr/Trip.dll --module ../ParcelTools/bin/neoclr/ParcelTools.dll
```

### Reference a third-party DLL

Use a managed DLL compatible with neoCLR. A library built for .NET may depend on APIs or runtime features outside neoCLR’s supported profile.

Put `ParcelTools.dll` in `Trip/lib/` and use this item group for the dependency:

```xml
<ItemGroup>
  <Reference Include="ParcelTools">
    <HintPath>lib/ParcelTools.dll</HintPath>
  </Reference>
</ItemGroup>
```

From `Trip`, build the app against the DLL and load that same file at launch:

```sh
rvnc neoclr --project Trip.rvnproj --no-build-references
neoclr run bin/neoclr/Trip.dll --module lib/ParcelTools.dll
```

If the library has private dependencies of its own, supply each DLL with another `--module` before any `--` separator for application arguments.


## Run from a relocated directory (development SDK)

A matching development Raven compiler and neoCLR runtime can stage private DLLs automatically. Build the project as above and copy the entire `Trip/bin/neoclr` directory. From the copy, run:

```sh
neoclr run Trip.dll
neoclr run --interpreter Trip.dll
```

Raven places the private DLLs and `Trip.deps.json` beside the app for both project and DLL references. Launching the result requires neither MSBuild nor the original project file. The shared framework still comes from the installed SDK. If a private dependency has no manifest entry, neoCLR looks for its assembly name beside the app. A listed dependency must exist at its recorded path and match its recorded identity.
