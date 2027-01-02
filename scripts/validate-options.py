#!/usr/bin/env python3
"""Exercise options lifetimes/reload and the JSON/environment/DI sample in all execution modes."""
import argparse
import hashlib
import json
import os
from pathlib import Path
import shutil
import subprocess
import sys

from suite_transcript import result_lines

ROOT = Path(__file__).resolve().parents[1]
p = argparse.ArgumentParser(description=__doc__)
p.add_argument('--bundle', type=Path, required=True)
p.add_argument('--output', type=Path, required=True)
p.add_argument('--component', choices=('all', 'contracts', 'sample'), default='all')
a = p.parse_args()
bundle, output = a.bundle.resolve(), a.output.resolve()
output.mkdir(parents=True, exist_ok=False)
exe = '.exe' if os.name == 'nt' else ''
runtime, compiler = bundle / 'bin' / ('neoclr' + exe), bundle / 'bin' / ('neoclr-codegen' + exe)
host = bundle / 'bin' / ('neoclr-jit-host.dll' if os.name == 'nt' else 'neoclr-jit-host.dylib')
sha = lambda path: hashlib.sha256(path.read_bytes()).hexdigest()
projects = {
    'contracts': ROOT / 'extensions/Neo.Options/test/Neo.Options.Tests/Neo.Options.Tests.rvnproj',
    'sample': ROOT / 'samples/extensions/src/OptionsIntro/OptionsIntro.rvnproj',
}
if a.component != 'all':
    projects = {a.component: projects[a.component]}
report = dict(passed=False, cases={}, bundleManifestSha256=sha(bundle / 'manifest.json'),
              runtimeSha256=sha(runtime), compilerSha256=sha(compiler), jitHostSha256=sha(host),
              validatorSha256=sha(Path(__file__)), sources={})
for project in projects.values():
    for path in [project, *project.parent.rglob('*.rvn')]:
        if not {'bin', 'obj'}.intersection(path.parts):
            report['sources'][str(path.relative_to(ROOT))] = sha(path)
env = {k: v for k, v in os.environ.items() if not k.upper().startswith('NEOCLR_')}
try:
    for name, project in projects.items():
        build = output / (name + '-native')
        command = [sys.executable, str(ROOT / 'scripts/build-native-project.py'), '--profile',
                   'windows-http' if os.name == 'nt' else 'http', '--bundle', str(bundle),
                   '--aot', str(compiler), '--command-timeout', '600', '--project', str(project), '--output', str(build)]
        result = subprocess.run(command, cwd=ROOT, capture_output=True, text=True, timeout=900)
        (output / (name + '-build.log')).write_text(result.stdout + result.stderr)
        result.check_returncode()
        lib = bundle / 'lib'
        interpreted = [str(runtime), 'run', str(build / 'app.dll'), '--system', str(lib / 'System.runtime.neox'),
                       '--object-root', str(lib / 'System.Runtime.dll')]
        for module in ('System.Runtime', 'System.Data', 'Neo.DependencyInjection.Abstractions',
                       'Neo.DependencyInjection', 'Neo.Configuration.Abstractions', 'Neo.Configuration',
                       'Neo.Configuration.Json', 'Neo.Configuration.EnvironmentVariables', 'Neo.Options.Abstractions',
                       'Neo.Options', 'Neo.Options.Configuration'):
            interpreted += ['--module', str(lib / (module + '.dll'))]
        if name == 'contracts':
            interpreted += ['--module', str(build / 'modules/Neo.Testing.dll')]
        commands = {
            'native': [str(build / ('app' + exe))],
            'interpreter': [*interpreted, '--execution', 'interpreter', '--instructions', '100000000'],
            'jit': [*interpreted, '--execution', 'jit', '--jit-host', str(host), '--jit-compiler', str(compiler)],
        }
        for mode, command in commands.items():
            cwd = output / (name + '-' + mode + '-files')
            cwd.mkdir()
            variants = [('default', env, 'Hello from options', 3)]
            if name == 'sample':
                shutil.copyfile(ROOT / 'samples/extensions/options.json', cwd / 'options.json')
                variants.append(('environment', {**env, 'NEOCLR_App__Greeting': 'Environment', 'NEOCLR_App__Repeat': '7'}, 'Environment', 3))
            for variant, environment, greeting, repeat in variants:
                result = subprocess.run(command, cwd=cwd, env=environment, capture_output=True, text=True, timeout=180)
                key = name + '-' + mode + '-' + variant
                report['cases'][key] = dict(command=command, returncode=result.returncode, stdout=result.stdout, stderr=result.stderr)
                if name == 'contracts':
                    assert result.returncode == 0 and result_lines(result.stdout).endswith('Tests: 5, passed: 5, failed: 0, skipped: 0\n'), report['cases'][key]
                    continue
                expected = (
                    f'Initial: {greeting} ({repeat})\nReloaded: Updated\nCurrent: Updated ({repeat})\n'
                    f'Cached: {greeting}\nExisting scope: {greeting}\nNew scope: Updated\n')
                assert result.returncode == 0 and result.stdout == expected, report['cases'][key]
                if name == 'sample':
                    assert (cwd / 'options.json').read_bytes() == (ROOT / 'samples/extensions/options.json').read_bytes()
    report['passed'] = True
finally:
    (output / 'results.json').write_text(json.dumps(report, indent=2) + '\n')
print('Options ' + a.component + ': interpreter/JIT/native PASS')
