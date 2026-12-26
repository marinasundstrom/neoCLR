#!/usr/bin/env python3
"""Stage and archive explicit native POC tooling/dependencies; does not publish a release."""
import argparse
import hashlib
import json
from pathlib import Path
import platform
import shutil
import subprocess
import tarfile
import xml.etree.ElementTree as X
from native_bundle_samples import sample_definitions, configure_editor_tasks

ROOT = Path(__file__).resolve().parent.parent


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    for name in ('sdk', 'vsix', 'libraries', 'runtime', 'output'):
        parser.add_argument('--' + name, type=Path, required=True)
    parser.add_argument('--core', type=Path, help='Legacy aggregate bundle primitive core')
    parser.add_argument('--seed', type=Path, help='Legacy aggregate bundle runtime seed')
    parser.add_argument('--runtime-revision', required=True, help='Declared source revision of supplied runtime binary')
    args = parser.parse_args()
    sha = lambda path: hashlib.sha256(path.read_bytes()).hexdigest()
    split = (args.libraries / 'bundle.json').is_file()
    if split:
        if args.core or args.seed:
            raise ValueError('Split bundle owns its core and seed; omit --core and --seed')
        catalog = json.loads((args.libraries / 'bundle.json').read_text())
        core_assemblies = ['System.Runtime', 'System.Data', 'System.Networking', 'System.Web']
        # Neo.Web is an optional final extension; all catalog hashes are still checked.
        selection = catalog.get('assemblyNames', [])
        if 'System.Diagnostics.Process' in selection:
            core_assemblies.insert(1, 'System.Diagnostics.Process')
        options = ('Neo.Options.Abstractions', 'Neo.Options', 'Neo.Options.Configuration')
        if any(name in selection for name in options):
            if any(selection.count(name) != 1 for name in options) or not all(
                    name in selection for name in ('Neo.DependencyInjection.Abstractions', 'Neo.Configuration.Abstractions')):
                raise ValueError('Neo.Options requires its complete library group and DI/Configuration abstractions')
            # Normalize optional options libraries only for the legacy profile check;
            # the original catalog still supplies every module and fingerprint.
            selection = [name for name in selection if name not in options]
        if 'Neo.Configuration.Toml' in selection:
            if selection.count('Neo.Configuration.Toml') != 1 or 'Neo.Configuration' not in selection:
                raise ValueError('TOML configuration requires the configuration library')
            selection = [name for name in selection if name != 'Neo.Configuration.Toml']
        if selection and selection[-1] == 'Neo.Web':
            if 'Neo.Configuration' not in selection or 'Neo.Logging' not in selection:
                raise ValueError('Neo.Web requires configuration and logging libraries')
            selection = selection[:-1]
        if selection not in (core_assemblies, core_assemblies + ['System.Data.PostgreSql'],
                core_assemblies + ['Neo.DependencyInjection', 'Neo.Localization'],
                core_assemblies + ['Neo.DependencyInjection', 'Neo.Localization', 'System.Data.PostgreSql'],
                core_assemblies + ['Neo.DependencyInjection', 'Neo.Localization', 'Neo.Logging'],
                core_assemblies + ['Neo.DependencyInjection', 'Neo.Localization', 'Neo.Logging', 'System.Data.PostgreSql'],
                core_assemblies + ['Neo.DependencyInjection.Abstractions', 'Neo.DependencyInjection', 'Neo.Localization.Abstractions', 'Neo.Localization', 'Neo.Logging.Abstractions', 'Neo.Logging'],
                core_assemblies + ['Neo.DependencyInjection.Abstractions', 'Neo.DependencyInjection', 'Neo.Localization.Abstractions', 'Neo.Localization', 'Neo.Logging.Abstractions', 'Neo.Logging', 'System.Data.PostgreSql'],
                core_assemblies + ['Neo.DependencyInjection.Abstractions', 'Neo.DependencyInjection', 'Neo.Localization.Abstractions', 'Neo.Localization', 'Neo.Logging.Abstractions', 'Neo.Logging', 'Neo.Configuration.Abstractions', 'Neo.Configuration', 'Neo.Configuration.Json'],
                core_assemblies + ['Neo.DependencyInjection.Abstractions', 'Neo.DependencyInjection', 'Neo.Localization.Abstractions', 'Neo.Localization', 'Neo.Logging.Abstractions', 'Neo.Logging', 'Neo.Configuration.Abstractions', 'Neo.Configuration', 'Neo.Configuration.Json', 'System.Data.PostgreSql'],
                core_assemblies + ['Neo.DependencyInjection.Abstractions', 'Neo.DependencyInjection', 'Neo.Localization.Abstractions', 'Neo.Localization', 'Neo.Logging.Abstractions', 'Neo.Logging', 'Neo.Configuration.Abstractions', 'Neo.Configuration', 'Neo.Configuration.Json', 'Neo.Configuration.EnvironmentVariables'],
                core_assemblies + ['Neo.DependencyInjection.Abstractions', 'Neo.DependencyInjection', 'Neo.Localization.Abstractions', 'Neo.Localization', 'Neo.Logging.Abstractions', 'Neo.Logging', 'Neo.Configuration.Abstractions', 'Neo.Configuration', 'Neo.Configuration.Json', 'Neo.Configuration.EnvironmentVariables', 'System.Data.PostgreSql'],
                core_assemblies + ['Neo.DependencyInjection.Abstractions', 'Neo.DependencyInjection', 'Neo.Localization.Abstractions', 'Neo.Localization', 'Neo.Logging.Abstractions', 'Neo.Logging', 'Neo.Configuration.Abstractions', 'Neo.Configuration', 'Neo.Configuration.Json', 'Neo.Configuration.EnvironmentVariables', 'Neo.Logging.Configuration'],
                core_assemblies + ['Neo.DependencyInjection.Abstractions', 'Neo.DependencyInjection', 'Neo.Localization.Abstractions', 'Neo.Localization', 'Neo.Logging.Abstractions', 'Neo.Logging', 'Neo.Configuration.Abstractions', 'Neo.Configuration', 'Neo.Configuration.Json', 'Neo.Configuration.EnvironmentVariables', 'Neo.Logging.Configuration', 'System.Data.PostgreSql']):
            raise ValueError('Unsupported split class-library selection')
        for relative, expected in catalog['files'].items():
            path = (args.libraries / relative).resolve()
            if args.libraries.resolve() not in path.parents or sha(path) != expected:
                raise ValueError('Class-library bundle mismatch: ' + relative)
        build = json.loads((args.libraries / 'build-evidence.json').read_text())
        if not build['commands'] or any(command['exitCode'] for command in build['commands']):
            raise ValueError('Library build did not pass')
        original_bundle = Path(build['output']) if 'output' in build else Path(build['environment']['RavenNeoClrRuntimeSeed']).parent
        built_files = {Path(path).relative_to(original_bundle).as_posix(): digest
                       for path, digest in build['hashes'].items()
                       if original_bundle in Path(path).parents}
        if catalog['files'] != built_files:
            raise ValueError('Bundle file catalog differs from build evidence')
        required = [name + '.dll' for name in catalog['assemblyNames']] + [
            'ownership.json', catalog['runtimeSeed'], catalog['projectConfiguration']]
        if catalog.get('kind') != 'native-source-core-class-library':
            required.append('Core.dll')
        if any(name not in catalog['files'] for name in required):
            raise ValueError('Bundle is missing required dependency hashes')
        producer = Path(build['commands'][0]['command'][1]).parent
        for name in ('rvnc.dll', 'Raven.CodeAnalysis.dll', 'Raven.CodeAnalysis.NeoClr.dll', 'NeoCLR.Metadata.Experimental.dll'):
            if sha(args.sdk / 'tools/rvnc' / name) != build['hashes'][str((producer / name).resolve())]:
                raise ValueError('SDK compiler differs from library producer: ' + name)
        for source, expected in build['hashes'].items():
            path = Path(source).resolve()
            if ROOT in path.parents and sha(path) != expected:
                raise ValueError('Source differs from library build evidence: ' + source)
        library_names = catalog['assemblyNames']
        seed_name = catalog['runtimeSeed']
    else:
        if not args.core or not args.seed:
            raise ValueError('Legacy aggregate libraries require --core and --seed')
        build = json.loads((args.libraries / 'build.json').read_text())
        if not build['passed']:
            raise ValueError('Library build did not pass')
        for entry in build['builds']:
            if sha(args.libraries / (entry['name'] + '.dll')) != entry['sha256']:
                raise ValueError('Library differs from build evidence: ' + entry['name'])
        for relative, expected in build['sources'].items():
            source = (ROOT / relative).resolve()
            if ROOT not in source.parents or sha(source) != expected:
                raise ValueError('Source differs from library build evidence: ' + relative)
        first = build['builds'][0]['command']
        for flag, supplied in [('--core-reference', args.core), ('--runtime-seed', args.seed)]:
            if sha(supplied) != build['inputs'][first[first.index(flag) + 1]]:
                raise ValueError('Bootstrap dependency differs from build evidence: ' + flag)
        for name in ('rvnc.dll', 'Raven.CodeAnalysis.dll', 'Raven.CodeAnalysis.NeoClr.dll', 'NeoCLR.Metadata.Experimental.dll'):
            original = str(Path(first[1]).parent / name)
            if sha(args.sdk / 'tools/rvnc' / name) != build['inputs'][original]:
                raise ValueError('SDK compiler differs from library producer: ' + name)
        if sha(args.libraries / 'ownership.json') != sha(ROOT / 'runtime/System.Runtime/src/System.Runtime/native/poc-ownership.json'):
            raise ValueError('Unexpected ownership selection')
        library_names = ['Numbers', 'Http']
        seed_name = 'System.neox'
    output = args.output.resolve()
    output.mkdir(parents=True, exist_ok=False)
    staged = output / 'neoclr-native-poc'
    (staged / 'lib').mkdir(parents=True)
    (staged / 'bin').mkdir()
    (staged / 'editor').mkdir()
    (staged / 'tools').mkdir()
    if not split:
        shutil.copy2(ROOT / 'runtime/System.Runtime/src/System.Runtime/native/poc-seed.neoil', staged / 'lib/System.neoil')
    shutil.copytree(args.sdk, staged / 'sdk')
    executable = 'neoclr.exe' if platform.system() == 'Windows' else 'neoclr'
    shutil.copy2(args.runtime, staged / 'bin' / executable)
    shutil.copy2(args.vsix, staged / 'editor/raven-vscode.vsix')
    if split:
        for relative in catalog['files']:
            destination = staged / 'lib' / relative
            destination.parent.mkdir(parents=True, exist_ok=True)
            shutil.copy2(args.libraries / relative, destination)
        shutil.copy2(args.libraries / 'bundle.json', staged / 'lib/bundle.json')
    else:
        for source, name in [(args.core, 'Core.dll'), (args.seed, 'System.neox'),
                             (args.libraries / 'ownership.json', 'ownership.json')]:
            shutil.copy2(source, staged / 'lib' / name)
        for name in ('Numbers', 'Http'):
            shutil.copy2(args.libraries / (name + '.dll'), staged / 'lib' / (name + '.dll'))
            shutil.copy2(ROOT / 'api-docs/NeoCLR.CoreProbe.xml', staged / 'lib' / (name + '.xml'))
    for name in ('verify-native-bundle.py', 'verify-native-http-json.py', 'run-native-sample.py'):
        shutil.copy2(ROOT / 'scripts' / name, staged / 'tools' / name)
    shutil.copytree(ROOT / 'third-party', staged / 'third-party')
    for name in ('LICENSE', 'THIRD_PARTY_NOTICES.md'):
        shutil.copy2(ROOT / name, staged / name)
    samples = sample_definitions()
    for name, (sources, expected, roots) in samples.items():
        folder = staged / 'samples' / name
        folder.mkdir(parents=True)
        for source in sources:
            shutil.copy2(ROOT / 'docs/experiments' / source, folder / Path(source).name)
        project = X.Element('Project', Sdk='Microsoft.NET.Sdk')
        if split:
            X.SubElement(project, 'Import', Project='../../lib/' + catalog['projectConfiguration'])
            group = X.SubElement(project, 'PropertyGroup')
            for key, value in dict(TargetFramework='net10.0', OutputType='Exe', AssemblyName='App').items():
                X.SubElement(group, key).text = value
        else:
            group = X.SubElement(project, 'PropertyGroup')
            for key, value in dict(TargetFramework='net10.0', OutputType='Exe', AssemblyName='App',
                RavenTargetPlatform='NeoCLR', RavenMetadataFormat='NeoCLR',
                RavenNeoClrCoreReference='../../lib/Core.dll', RavenNeoClrRuntimeSeed='../../lib/System.neox',
                RavenNeoClrBootstrapOwnership='../../lib/ownership.json', RavenNeoClrAsyncLibrary='Numbers',
                RavenNeoClrBootstrapIntrinsics='true').items():
                X.SubElement(group, key).text = value
            items = X.SubElement(project, 'ItemGroup')
            for library in ('Numbers', 'Http'):
                X.SubElement(X.SubElement(items, 'Reference', Include=library), 'HintPath').text = '../../lib/' + library + '.dll'
        X.indent(project)
        X.ElementTree(project).write(folder / 'App.rvnproj', encoding='unicode')
        settings = folder / '.vscode'
        settings.mkdir()
        (settings / 'settings.json').write_text(json.dumps({'raven.sdkPath': '../../sdk'}, indent=2) + '\n')
        (settings / 'tasks.json').write_text(json.dumps({'version': '2.0.0', 'tasks': [dict(
            label='neoCLR: Run', type='process', command='dotnet', args=[
                '${workspaceFolder}/../../sdk/tools/rvnc/rvnc.dll', 'neoclr', '--project', '${workspaceFolder}/App.rvnproj',
                '--run', '${workspaceFolder}/../../bin/' + executable], problemMatcher=[])]}, indent=2) + '\n')
    configure_editor_tasks(staged, samples)
    core_description = (
        'The libraries are built from native metadata and explicit runtime-service contracts.\n'
        'Production compilation has no CLI primitive-core or CoreProbe dependency. The\n'
        'retained runtime seed supplies execution support, not semantic CLI references.\n'
        if split and catalog.get('kind') == 'native-source-core-class-library' else
        'This historical profile retains an explicit CLI primitive core and runtime seed.\n'
        'It does not represent native source-core construction.\n'
    )
    (staged / 'README.md').write_text('''# Native neoCLR POC bundle

This is an experimental native-metadata POC bundle. The host needs the
.NET SDK/runtime required by the included Raven SDK (net11 compiler, net10 project
reference packs), Python 3 and VS Code for editor use. This candidate is host-specific.

Run from this extracted directory:

```
python3 tools/verify-native-bundle.py --report ../acceptance.json
```

Open an individual samples folder in VS Code after installing editor/raven-vscode.vsix.
Use the `neoCLR: Run` task. Project references and task paths are relative to this
bundle. The compiler and runtime execute native metadata libraries; their source
files are deliberately absent from these consumer projects.

''' + core_description + '''The manifest identifies the shipped assemblies and their runtime seed. Documentation
sidecars do not imply full API-help coverage. No library translation bridge is run.
The original library build evidence and declared revisions are in provenance.json.
''')
    (staged / 'provenance.json').write_text(json.dumps(dict(libraryBuild=build,
        declaredRuntimeRevision=args.runtime_revision, runtimeSha256=sha(args.runtime),
        packagerSha256=sha(Path(__file__)),
        sdkVersion=(args.sdk / 'VERSION').read_text().strip(), vsixSha256=sha(args.vsix)), indent=2) + '\n')
    manifest = dict(format='neoclr-native-poc-v1', sourceRevision=subprocess.check_output(['git', 'rev-parse', 'HEAD'], cwd=ROOT, text=True).strip(),
        sourceDirty=bool(subprocess.check_output(['git', 'status', '--porcelain'], cwd=ROOT, text=True).strip()),
        platform=platform.platform(), runtime='bin/' + executable,
        objectRoot=('lib/' + catalog['objectAssembly'] + '.dll') if split else None,
        runtimeSeed='lib/' + seed_name, modules=['lib/' + name + '.dll' for name in library_names],
        samples={name: dict(expected=expected, reflectionTypes=roots) for name, (_, expected, roots) in samples.items()},
        files={p.relative_to(staged).as_posix(): sha(p) for p in sorted(staged.rglob('*')) if p.is_file()})
    (staged / 'manifest.json').write_text(json.dumps(manifest, indent=2) + '\n')
    archive = output / 'neoclr-native-poc.tar.gz'
    with tarfile.open(archive, 'w:gz') as tar:
        tar.add(staged, arcname=staged.name)
    print(archive)


if __name__ == '__main__':
    main()
