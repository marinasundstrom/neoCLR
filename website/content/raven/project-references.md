# Create a Raven app and reference libraries

Build a console app that converts 36 km/h to metres per second using the SDK’s Neo.Units library. Then use a library supplied as a private DLL or as another Raven project. Start in a shell configured with the [Preview 24 SDK](../try/#development), so `rvnc` is the bundled Raven compiler and `NeoClrBundleRoot` points to the shared framework.

## Create the app

Create a directory called `Trip` outside the SDK. Save these two files in it. The import in `Trip.rvnproj` selects Raven’s neoCLR target and supplies the framework assembly references, including Neo.Units.

`Trip.rvnproj`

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

`Main.rvn`

```raven
import System.*
import Neo.Units.*

func Main() {
    let speed = Speed.FromKilometersPerHour(36m)
    Console.WriteLine(speed.ToString())
}
```

From the project directory, compile with Raven and run the resulting assembly with neoCLR:

```sh
rvnc neoclr --project Trip.rvnproj --no-build-references
neoclr run bin/neoclr/Trip.dll
```

The program prints `10 m/s`. The runtime finds Neo.Units in the installed SDK. Explore the [units guide](../features/units/) for other conversions and display formats.

## Choose a project or assembly reference

| What you have | What to put in the app project | What Raven does when you build |
| --- | --- | --- |
| The library’s source and its `.rvnproj` | `ProjectReference` to the project file | Builds the library and uses its output to compile your app. |
| A compiled assembly such as `ParcelTools.dll` | `Reference` with a `HintPath` to the DLL | Reads the assembly’s public types and members. The library supplier provides the build. |

Choose one reference for each private library. Your Raven source uses the same namespace and types either way. When you launch the app, pass the compiled DLL to `neoclr run --module` in both cases. The examples below show the paths for each layout.

## Reference a third-party DLL

Choose a managed library built for neoCLR or verified to work with its supported assembly format and APIs. A DLL built for .NET can depend on runtime features or libraries outside that profile.

For example, suppose a vendor supplies `ParcelTools.dll` with a `Weights.GramsPerKilogram()` method in the `ParcelTools` namespace. Put the DLL in `Trip/lib/` and add this item group inside the existing `Project` element:

```xml
<ItemGroup>
  <Reference Include="ParcelTools">
    <HintPath>lib/ParcelTools.dll</HintPath>
  </Reference>
</ItemGroup>
```

The reference lets Raven resolve the library’s public types when compiling. Add `import ParcelTools.*` alongside the imports in `Main.rvn`, then add this line inside `Main`:

```raven
Console.WriteLine(Weights.GramsPerKilogram())
```

Rebuild, then give neoCLR the private assembly to load:

```sh
rvnc neoclr --project Trip.rvnproj --no-build-references
neoclr run bin/neoclr/Trip.dll --module lib/ParcelTools.dll
```

With this example library, the app prints `10 m/s` and then `1000`. Preview 24 discovers the shared SDK framework automatically. Supply a separate `--module` for each additional private dependency, before any `--` separator for application arguments.

## Reference another Raven project

If you have the library source, use a project reference so Raven builds it with your app. For the ParcelTools example, place its project beside the Trip directory and replace the DLL reference with this item group:

```xml
<ItemGroup>
  <ProjectReference Include="../ParcelTools/ParcelTools.rvnproj" />
</ItemGroup>
```

From Trip, run the following commands. Omitting `--no-build-references` lets Raven build both projects. At launch, neoCLR loads the compiled library:

```sh
rvnc neoclr --project Trip.rvnproj
neoclr run bin/neoclr/Trip.dll --module ../ParcelTools/bin/neoclr/ParcelTools.dll
```

To create the library used here, follow [Build a Raven library](build-a-library.md).
