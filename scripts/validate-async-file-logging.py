#!/usr/bin/env python3
"""Qualify queued file logging and lifecycle in the interpreter, JIT and native host."""
import argparse
import hashlib
import json
import os
from pathlib import Path
import subprocess
import sys

from suite_transcript import result_lines

ROOT = Path(__file__).resolve().parents[1]
p = argparse.ArgumentParser(description=__doc__)
p.add_argument('--bundle', type=Path, required=True)
p.add_argument('--output', type=Path, required=True)
a = p.parse_args()
bundle, output = a.bundle.resolve(), a.output.resolve()
output.mkdir(parents=True, exist_ok=False)
project = ROOT / 'extensions/Neo.Logging/test/Neo.Logging.File.Tests/Neo.Logging.File.Tests.rvnproj'
exe = '.exe' if os.name == 'nt' else ''
runtime, compiler = bundle / 'bin' / ('neoclr' + exe), bundle / 'bin' / ('neoclr-codegen' + exe)
host = bundle / 'bin' / ('neoclr-jit-host.dll' if os.name == 'nt' else 'neoclr-jit-host.dylib')
sha = lambda path: hashlib.sha256(path.read_bytes()).hexdigest()
report = dict(passed=False, cases={}, bundleManifestSha256=sha(bundle / 'manifest.json'),
              runtimeSha256=sha(runtime), compilerSha256=sha(compiler), jitHostSha256=sha(host),
              validatorSha256=sha(Path(__file__)),
              sources={str(path.relative_to(ROOT)): sha(path) for path in [project, *project.parent.rglob('*.rvn')]
                       if not {'bin', 'obj'}.intersection(path.parts)})
try:
    build = output / 'native'
    command = [sys.executable, str(ROOT / 'scripts/build-native-project.py'), '--profile',
               'windows-http' if os.name == 'nt' else 'http', '--bundle', str(bundle),
               '--aot', str(compiler), '--project', str(project), '--output', str(build)]
    result = subprocess.run(command, cwd=ROOT, capture_output=True, text=True, timeout=600)
    (output / 'build.log').write_text(result.stdout + result.stderr)
    result.check_returncode()
    lib = bundle / 'lib'
    interpreted = [str(runtime), 'run', str(build / 'app.dll'), '--system', str(lib / 'System.runtime.neox'),
                   '--object-root', str(lib / 'System.Runtime.dll'), '--module', str(lib / 'System.Runtime.dll')]
    for name in ('System.Data', 'System.Networking', 'System.Web', 'Neo.DependencyInjection.Abstractions',
                 'Neo.DependencyInjection', 'Neo.Configuration.Abstractions', 'Neo.Configuration',
                 'Neo.Configuration.Json', 'Neo.Configuration.EnvironmentVariables', 'Neo.Logging.Abstractions',
                 'Neo.Logging', 'Neo.Logging.Configuration'):
        interpreted += ['--module', str(lib / (name + '.dll'))]
    interpreted += ['--module', str(build / 'modules/Neo.Testing.dll')]
    commands = {
        'native': [str(build / ('app' + exe))],
        'interpreter': [*interpreted, '--execution', 'interpreter', '--instructions', '100000000'],
        'jit': [*interpreted, '--execution', 'jit', '--jit-host', str(host), '--jit-compiler', str(compiler)],
    }
    for mode, command in commands.items():
        cwd = output / (mode + '-files')
        cwd.mkdir()
        result = subprocess.run(command, cwd=cwd, capture_output=True, text=True, timeout=180)
        report['cases'][mode] = dict(command=command, returncode=result.returncode, stdout=result.stdout, stderr=result.stderr)
        assert result.returncode == 0 and result_lines(result.stdout).endswith('Tests: 4, passed: 4, failed: 0, skipped: 0\n'), report['cases'][mode]
    report['passed'] = True
finally:
    (output / 'results.json').write_text(json.dumps(report, indent=2) + '\n')
print('Asynchronous file logging: interpreter/JIT/native PASS')
