#!/usr/bin/env python3
"""Build and exercise the standalone file-logging sample in isolated directories."""
import argparse
import json
import os
from pathlib import Path
import shutil
import subprocess
import sys

ROOT = Path(__file__).resolve().parents[1]
p = argparse.ArgumentParser(description=__doc__)
p.add_argument('--bundle', type=Path, required=True)
p.add_argument('--output', type=Path, required=True)
a = p.parse_args()
bundle, output = a.bundle.resolve(), a.output.resolve()
output.mkdir(parents=True, exist_ok=False)
project = ROOT / 'samples/extensions/src/FileLoggingIntro/FileLoggingIntro.rvnproj'
command = [sys.executable, str(ROOT / 'scripts/build-native-project.py'), '--profile',
           'windows-http' if os.name == 'nt' else 'http', '--bundle', str(bundle),
           '--aot', str(bundle / 'bin' / ('neoclr-codegen.exe' if os.name == 'nt' else 'neoclr-codegen')),
           '--project', str(project), '--output', str(output / 'native')]
r = subprocess.run(command, cwd=ROOT, capture_output=True, text=True)
(output / 'build.log').write_text(r.stdout + r.stderr)
r.check_returncode()
working = output / 'working'
working.mkdir()
shutil.copy2(ROOT / 'samples/extensions/filelogging.json', working)
app = output / 'native' / ('app.exe' if os.name == 'nt' else 'app')
env = {k: v for k, v in os.environ.items() if not k.upper().startswith('NEOCLR_')}
lines = ['info: FileLoggingIntro[0] Hello from file logging',
         'warn: FileLoggingIntro[0] Configuration reloaded; this logger keeps following its settings']
for _ in range(2):
    r = subprocess.run([str(app)], cwd=working, env=env, capture_output=True, text=True, timeout=60)
    assert r.returncode == 0 and not r.stderr, r
    assert r.stdout == 'Log file: filelogging.log\n', r.stdout
assert (working / 'filelogging.log').read_text().splitlines() == lines * 2
r = subprocess.run([str(app)], cwd=working, env={**env, 'NEOCLR_Logging__File__Path': 'override.log',
                   'NEOCLR_Logging__LogLevel__Default': 'Debug'}, capture_output=True, text=True, timeout=60)
assert r.returncode == 0 and not r.stderr, r
assert r.stdout == 'Log file: override.log\n', r.stdout
assert (working / 'override.log').read_text().splitlines() == [lines[0],
    'debug: FileLoggingIntro[0] Filtered at the default Information level', lines[1]]
assert (working / 'filelogging.log').read_text().splitlines() == lines * 2
report = dict(passed=True, buildCommand=command, defaultLog=(working / 'filelogging.log').read_text(),
              overrideLog=(working / 'override.log').read_text(), runs=3)
(output / 'results.json').write_text(json.dumps(report, indent=2) + '\n')
print('File logging sample: PASS')
