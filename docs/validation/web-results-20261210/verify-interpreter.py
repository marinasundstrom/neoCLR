#!/usr/bin/env python3
"""Compile and execute the Web consumers without requiring the native HTTP backend."""
import argparse
import hashlib
import json
import os
from pathlib import Path
import runpy
import shutil
import subprocess

ROOT = Path(__file__).resolve().parents[3]
parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument('--bundle', required=True, type=Path)
parser.add_argument('--output', required=True, type=Path)
parser.add_argument('--component', action='append', choices=['tests', 'sample-tests', 'sample'])
args = parser.parse_args()
bundle, output = args.bundle.resolve(), args.output.resolve()
manifest = json.loads((bundle / 'manifest.json').read_text())
sha = lambda p: hashlib.sha256(p.read_bytes()).hexdigest()
for relative, digest in manifest['files'].items():
    assert sha(bundle / relative) == digest, 'Bundle mismatch: ' + relative
output.mkdir(parents=True, exist_ok=False)
env = dict(os.environ, NeoClrBundleRoot=str(bundle))
compiler = bundle / 'sdk/tools/rvnc/rvnc.dll'
report = dict(bundleManifestSha256=sha(bundle / 'manifest.json'), cases=[], passed=False)
projects = {
    'tests': 'extensions/Neo.Web/test/Neo.Web.Tests/Neo.Web.Tests.rvnproj',
    'sample-tests': 'samples/web/test/WebDemo.Tests/WebDemo.Tests.rvnproj',
    'sample': 'samples/web/src/WebDemo/WebDemo.rvnproj',
}
try:
    for name in args.component or projects:
        directory = output / name
        directory.mkdir()
        command = ['dotnet', str(compiler), 'neoclr', '--project', str(ROOT / projects[name])]
        compiled = subprocess.run(command, cwd=ROOT, env=env, capture_output=True, text=True, timeout=300)
        (directory / 'compile.log').write_text(compiled.stdout + compiled.stderr)
        if compiled.returncode:
            raise RuntimeError(name + ': compilation failed')
        paths = [Path(line.removeprefix('Native build output: ')) for line in compiled.stdout.splitlines()
                 if line.startswith('Native build output: ')]
        if not paths:
            raise RuntimeError(name + ': compiler did not report an output')
        staged = []
        for path in paths:
            destination = directory / path.name
            shutil.copy2(path, destination)
            staged.append(destination)
        command = [str(bundle / 'bin/neoclr'), 'run', str(staged[-1]), '--execution', 'interpreter',
                   '--instructions', '100000000', '--system', str(bundle / 'lib/System.runtime.neox'),
                   '--object-root', str(bundle / 'lib/System.Runtime.dll')]
        for module in manifest['modules']:
            command += ['--module', str(bundle / module)]
        for dependency in staged[:-1]:
            command += ['--module', str(dependency)]
        if name == 'sample':
            helper = runpy.run_path(str(ROOT / 'scripts/validate-neo-web.py'))
            case = helper['sample'](command + ['--', '0', '120'], env, 'interpreter', directory)
            case['passed'] = True
        else:
            result = subprocess.run(command, cwd=ROOT, env=env, capture_output=True, text=True, timeout=600)
            (directory / 'run.log').write_text(result.stdout + result.stderr)
            count = 12 if name == 'tests' else 4
            case = dict(exitCode=result.returncode, stdout=result.stdout, stderr=result.stderr,
                        passed=result.returncode == 0 and
                        f'Tests: {count}, passed: {count}, failed: 0, skipped: 0' in result.stdout)
        case.update(name=name, command=command, artifacts={p.name: sha(p) for p in staged})
        report['cases'].append(case)
        if not case['passed']:
            raise RuntimeError(name + ': execution failed')
    report['passed'] = True
finally:
    (output / 'results.json').write_text(json.dumps(report, indent=2) + '\n')
print('Passed interpreter Web consumers')
