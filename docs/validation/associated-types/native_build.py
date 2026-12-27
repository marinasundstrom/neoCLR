"""Build a native Raven fixture using only the supplied assembly references."""
import os
import subprocess
from xml.etree import ElementTree as XML


def build(compiler, sdk, work, name, source, references, executable=False, capture_output=False, contracts=None):
    directory = work / name
    directory.mkdir()
    project = XML.Element("Project", Sdk="Microsoft.NET.Sdk")
    XML.SubElement(project, "Import", Project="$(NeoClrBundleRoot)/lib/NeoCLR.ClassLibrary.props")
    properties = XML.SubElement(project, "PropertyGroup")
    XML.SubElement(properties, "TargetFramework").text = "net10.0"
    XML.SubElement(properties, "OutputType").text = "Exe" if executable else "Library"
    XML.SubElement(properties, "AssemblyName").text = name
    if contracts is not None:
        XML.SubElement(properties, "RavenNeoClrRuntimeContracts").text = str(contracts)
    items = XML.SubElement(project, "ItemGroup")
    for reference in references:
        item = XML.SubElement(items, "Reference", Include=reference.stem)
        XML.SubElement(item, "HintPath").text = str(reference)
    path = directory / f"{name}.rvnproj"
    XML.ElementTree(project).write(path)
    sources = source if isinstance(source, dict) else {f"{name}.rvn": source}
    for filename, contents in sources.items():
        (directory / filename).write_text(contents)
    subprocess.run(["dotnet", compiler, "neoclr", "--project", path],
                   env=dict(os.environ, NeoClrBundleRoot=str(sdk)), check=True, capture_output=capture_output, text=True)
    for filename in sources:
        (directory / filename).unlink()
    return directory / "bin/neoclr" / f"{name}.dll"
