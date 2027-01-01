# Create a Raven app and reference libraries

Use the Raven compiler to build a console app that converts 36 km/h to metres per second. It uses Neo Units from the installed SDK. The commands below use the development SDK. With [Preview 25](../try/#run), build with `rvnc neoclr --project Trip.rvnproj` and run with `neoclr run bin/neoclr/Trip.dll`.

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

Beside it, create `Trip.rvnproj`. The SDK import selects the neoCLR target and supplies the reference to `Neo.Units`.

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
neo run
```

The output is `10 m/s`. For other conversions and display formats, see [Units of measurement](../features/units/).

## Choose a project or assembly reference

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

From `Trip`, run `neo build`. Raven builds the library and stages its DLL in the app output.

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

If the DLL references other private assemblies, put those DLLs beside it in `lib/`. Run `neo build` from `Trip` to stage the private dependencies.

<a id="run-from-a-relocated-directory-development-sdk"></a>

## Run from a relocated directory

For either reference form, copy the **entire** `Trip/bin/neoclr` directory to a new location. It contains `Trip.dll`, the private libraries and `Trip.deps.json`. Open a terminal in the copy and run:

```sh
neo Trip.dll
```

You should see `10 m/s` and `1000` on separate lines. The manifest locates the private libraries relative to the app. Neo Units and the other shared framework libraries come from the installed SDK. To use the interpreter, run `neoclr --interpreter Trip.dll`. In Preview 25, launch the copy with `neoclr run Trip.dll`.

If you are upgrading from Preview 24, rebuild the app with the Preview 25 compiler to produce the manifest and stage its dependencies.
