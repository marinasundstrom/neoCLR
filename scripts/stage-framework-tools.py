#!/usr/bin/env python3
"""Build optional Neo framework libraries and discovery plugins with the staged SDK."""
import argparse
import hashlib
import os
from pathlib import Path
import shutil
import subprocess
import tempfile

ROOT = Path(__file__).resolve().parents[1]


def stage(sdk):
    sdk = sdk.resolve()
    compiler = sdk / 'sdk/tools/rvnc/rvnc.dll'
    environment = {**os.environ, 'NeoClrBundleRoot': str(sdk)}
    with tempfile.TemporaryDirectory() as directory:
        work = Path(directory)
        output = work / 'frameworks'
        output.mkdir()
        for kind in ('Testing', 'Benchmarking'):
            name = 'Neo.' + kind
            plugin = name + '.SourceGenerator'
            tool = ROOT / 'tools' / kind.lower() / plugin
            subprocess.run(['dotnet', 'build', str(tool), '-c', 'Release',
                            '-p:RavenCompilerDir=' + str(compiler.parent),
                            '-o', str(work / 'plugins')], env=environment, check=True)
            shutil.copy2(work / 'plugins' / (plugin + '.dll'), output)
            if kind == 'Testing':
                generator = output / (plugin + '.dll')
                # Registration reads only the compilation. Replacing the binary
                # makes the build driver run the generator live again.
                (output / (generator.name + '.compilation-only.sha256')).write_text(
                    hashlib.sha256(generator.read_bytes()).hexdigest() + '\n')
            project = work / name
            project.mkdir()
            sources = ((ROOT / 'tools/testing/Neo.Testing/Neo/Testing').glob('*.rvn') if kind == 'Testing'
                       else [ROOT / 'benchmarks/framework' / f for f in ('Worker.rvn', 'BenchmarkAttribute.rvn')])
            for source in sources:
                shutil.copy2(source, project)
            project_file = project / (name + '.rvnproj')
            project_file.write_text('<Project Sdk="Microsoft.NET.Sdk">\n'
                                    '  <Import Project="$(NeoClrBundleRoot)/lib/NeoCLR.ClassLibrary.props" />\n'
                                    '  <PropertyGroup><TargetFramework>net10.0</TargetFramework>'
                                    '<OutputType>Library</OutputType></PropertyGroup>\n</Project>\n')
            subprocess.run(['dotnet', str(compiler), 'neoclr', '--project', str(project_file),
                            '--no-build-references'], env=environment, check=True)
            shutil.copy2(project / 'bin/neoclr' / (name + '.dll'), output)
            registry = 'NeoClrTestRegistry' if kind == 'Testing' else 'NeoClrBenchmarkRegistry'
            (output / (name + '.props')).write_text(f'''<Project>
  <ItemGroup>
    <Reference Include="{name}"><HintPath>$(MSBuildThisFileDirectory){name}.dll</HintPath></Reference>
    <SourceGenerator Include="$(MSBuildThisFileDirectory){plugin}.dll" Condition="'$({registry})' == ''" />
    <Compile Include="$({registry})" Condition="'$({registry})' != ''" />
  </ItemGroup>
</Project>
''')
        shutil.copy2(ROOT / 'scripts/verify-framework-sdk.py', output)
        runner = output / 'benchmark-runner'
        runner.mkdir()
        for filename in ('runner.py', 'process.py', 'configuration.py'):
            shutil.copy2(ROOT / 'benchmarks/framework' / filename, runner)
        shutil.copytree(output, sdk / 'sdk/frameworks', dirs_exist_ok=True)
        shutil.copytree(ROOT / 'samples/frameworks', sdk / 'samples/frameworks', dirs_exist_ok=True,
                        ignore=shutil.ignore_patterns('bin', 'obj'))


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('sdk', type=Path)
    stage(parser.parse_args().sdk)
