"""Prepare an installed-SDK benchmark project and inventory its registered cases."""
import hashlib
import json
import os
from pathlib import Path
import shutil
import subprocess
import sys
import xml.etree.ElementTree as ET

ROOT = Path(__file__).resolve().parents[2]


def prepare(sdk, output, project, *, generated=None, native_profile=None):
    sdk, output = sdk.resolve(), output.resolve()
    output.mkdir(parents=True, exist_ok=False)
    work = output / 'project'
    work.mkdir()
    inputs = [Path(__file__), project, project.parent / 'prepare.py', sdk / 'manifest.json',
              sdk / 'lib/bundle.json', sdk / 'lib/System.runtime.neox', *sdk.glob('lib/*.dll')]
    shutil.copy2(project, work)
    retention = project.with_suffix('.retention.json')
    inputs.append(work / project.name)
    if retention.is_file():
        shutil.copy2(retention, work)
        inputs.extend([retention, work / retention.name])
    for entry in ET.parse(project).findall('.//Compile'):
        source = project.parent / entry.attrib['Include']
        target = work / source.relative_to(project.parent)
        target.parent.mkdir(parents=True, exist_ok=True)
        if generated and source.name in generated:
            target.write_text(generated[source.name])
        else:
            shutil.copy2(source, target)
            inputs.append(source)
        inputs.append(target)
    compiler = sdk / 'sdk/tools/rvnc/rvnc.dll'
    subprocess.run(['dotnet', compiler, 'neoclr', '--project', work / project.name],
                   env={**os.environ, 'NeoClrBundleRoot': str(sdk)}, check=True)
    suffix = '.exe' if os.name == 'nt' else ''
    runtime = sdk / 'bin' / ('neoclr' + suffix)
    codegen = sdk / 'bin' / ('neoclr-codegen' + suffix)
    assembly = work / 'bin/neoclr' / (project.stem + '.dll')
    common = [str(runtime), 'run', str(assembly), '--execution']
    commands = {'interpreter': [*common, 'interpreter', '--instructions', '2000000000'],
                'jit': [*common, 'jit', '--jit-compiler', str(codegen)]}
    listing = subprocess.check_output([*commands['interpreter'], '--', '--list'], text=True).splitlines()
    if len(listing) < 3 or listing[0] != 'NEOBENCH/1 CASES' or listing[-1] != 'NEOBENCH/1 END':
        raise ValueError('Invalid benchmark inventory: ' + repr(listing))
    inputs.extend([compiler, runtime, codegen, *assembly.parent.glob('*.dll'),
                   *assembly.parent.glob('*.json'), *sdk.glob('bin/*neoclr-jit-host.*'),
                   sdk / 'sdk/frameworks/Neo.Benchmarking.SourceGenerator.dll'])
    if native_profile:
        native = output / 'native'
        subprocess.run([sys.executable, ROOT / 'scripts/build-native-project.py', '--profile', native_profile,
                        '--bundle', sdk, '--aot', codegen, '--project', work / project.name, '--output', native], check=True)
        app = native / ('app' + suffix)
        commands['aot'] = [str(app)]
        inputs.extend([app, native / 'build.json'])
    hashes = {str(path.resolve()): hashlib.sha256(path.read_bytes()).hexdigest() for path in inputs}
    manifest = dict(schemaVersion=1, cases=listing[1:-1], commands=commands, inputs=hashes,
                    benchmarkConfig={'measurement': 'steady-state'})
    (output / 'manifest.json').write_text(json.dumps(manifest, indent=2) + '\n')
