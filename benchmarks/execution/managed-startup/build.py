"""Build independent entry assemblies so a sibling workload cannot enlarge the link graph."""
import argparse
import os
from pathlib import Path
import runpy
import shutil
import subprocess

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[2]
CASES = ('entry', 'hello', 'collections', 'reflection', 'di', 'http', 'database')

def build(out, sdk, names):
    for name in names:
        case = out / name
        case.mkdir(parents=True, exist_ok=True)
        source = HERE / name / 'Main.rvn'
        if name == 'di':
            source = next((ROOT / 'samples/extensions/src/DependencyInjectionIntro').rglob('Main.rvn'))
        shutil.copyfile(source, case / 'Main.rvn')
        project = (ROOT / 'samples/web/hello/WebHello.rvnproj').read_text().replace('WebHello', name)
        if name == 'database':
            shutil.copyfile(ROOT / 'samples/web/shipping/src/ShippingRates.rvn', case / 'ShippingRates.rvn')
            project = project.replace('</ItemGroup>', '<Compile Include="ShippingRates.rvn" /></ItemGroup>')
        rvnproj = case / (name + '.rvnproj')
        rvnproj.write_text(project)
        subprocess.run(['rvnc', 'neoclr', '--project', rvnproj, '--no-build-references'],
                       env=dict(os.environ, NeoClrBundleRoot=str(sdk)), check=True)
        if name in ('http','database'):
            roots = runpy.run_path(str(ROOT / 'scripts/run-native-sample.py'))['reflection_roots']
            roots(os.environ.get('NEOCLR','neoclr'), case / 'bin/neoclr' / (name+'.dll'),
                  [], subprocess.check_call, module_attributes=[dict(assembly=name, name='')])
        core = case / 'core'
        core.mkdir(exist_ok=True)
        if name in ('entry', 'hello'):
            subprocess.run(['rvnc', '--framework', 'net11.0', '-o', core / (name + '.dll'), source], check=True)
            continue
        shutil.copyfile(HERE / name / 'Program.cs', core / 'Program.cs')
        web = name in ('http', 'database')
        csproj = core / (name + '.csproj')
        package = {'database': '<PackageReference Include="Npgsql" Version="10.0.3" />',
                   'di': '<FrameworkReference Include="Microsoft.AspNetCore.App" />'}.get(name, '')
        csproj.write_text(f'<Project Sdk="Microsoft.NET.Sdk{".Web" if web else ""}"><PropertyGroup>'
                          '<OutputType>Exe</OutputType><TargetFramework>net11.0</TargetFramework>'
                          '<ImplicitUsings>enable</ImplicitUsings></PropertyGroup>'
                          f'<ItemGroup>{package}</ItemGroup></Project>')
        subprocess.run(['dotnet', 'build', csproj, '-c', 'Release', '-p:NuGetAudit=false'], check=True)

if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('out', type=Path)
    parser.add_argument('sdk', type=Path)
    parser.add_argument('cases', nargs='*', default=CASES)
    args = parser.parse_args()
    build(args.out.resolve(), args.sdk.resolve(), args.cases)
