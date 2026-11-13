#!/usr/bin/env python3
"""Recheck logging fault guards against an already validated compiled suite."""
import argparse
import hashlib
import json
from pathlib import Path
import subprocess

p = argparse.ArgumentParser(description=__doc__)
p.add_argument('--bundle', type=Path, required=True)
p.add_argument('--tests', type=Path, required=True)
p.add_argument('--report', type=Path, required=True)
a = p.parse_args()
bundle, tests = a.bundle.resolve(), a.tests.resolve()
lib = bundle / 'lib'
manifest = json.loads((bundle / 'manifest.json').read_text())
base = [str(bundle / 'bin/neoclr'), 'run', str(tests / 'logging-build/app.dll'), '--system', str(lib / 'System.runtime.neox'),
        '--object-root', str(lib / 'System.Runtime.dll')]
for module in manifest['modules']:
    base += ['--module', str(bundle / module)]
guards = {'invalid-level': 'Unsupported logging level', 'multiple-wildcards': 'Logging category permits at most one wildcard',
          'file-path': 'Invalid log file path', 'file-write': 'Unable to append log file'}
commands = {'interpreter': base + ['--execution', 'interpreter', '--instructions', '100000000', '--'],
            'jit': base + ['--execution', 'jit', '--jit-host', str(bundle / 'bin/neoclr-jit-host.dylib'),
                           '--jit-compiler', str(bundle / 'bin/neoclr-codegen'), '--reflection-roots',
                           str(tests / 'logging-build/app.reflection.json'), '--'],
            'native': [str(tests / 'logging-isolated/app')]}
report = dict(passed=False, cases=[], bundleManifestSha256=hashlib.sha256((bundle / 'manifest.json').read_bytes()).hexdigest(),
              assemblySha256=hashlib.sha256((tests / 'logging-build/app.dll').read_bytes()).hexdigest())
try:
    for mode, command in commands.items():
        for guard, message in guards.items():
            r = subprocess.run(command + ['--guard', guard], cwd=tests / 'logging-isolated', capture_output=True, text=True, timeout=180)
            assert r.returncode and message in r.stderr and not r.stdout, (mode, guard, r)
            report['cases'].append(dict(mode=mode, guard=guard, exitCode=r.returncode, stdout=r.stdout, stderr=r.stderr))
            print(mode, guard, 'PASS', flush=True)
    report['passed'] = True
finally:
    a.report.write_text(json.dumps(report, indent=2) + '\n')
