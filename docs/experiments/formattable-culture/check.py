#!/usr/bin/env python3
"""Validate Culture-aware formatting across execution engines."""
import argparse
import hashlib
import json
import os
from pathlib import Path
import subprocess
import sys

ROOT = Path(__file__).resolve().parents[3]
sys.path.insert(0, str(ROOT / 'benchmarks/framework'))
from process import RETENTION_WARNING

EXPECTED = 'PASS Culture formatting preserves duration civil values and shared culture dispatch\nPASS shared format provider\nTests: 2, passed: 2, failed: 0, skipped: 0\n'

parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument('bundle', type=Path)
parser.add_argument('application', type=Path)
parser.add_argument('--output', type=Path, required=True)
parser.add_argument('--fault', choices=['duration', 'date', 'time', 'local'])
args = parser.parse_args()
bundle = args.bundle.resolve()
application = args.application.resolve()
rows = []
common = ['--system', str(bundle / 'lib/System.runtime.neox'),
          '--object-root', str(bundle / 'lib/System.Runtime.dll'),
          '--module', str(bundle / 'lib/System.Runtime.dll')]
for engine in ['interpreter', 'jit', 'aot']:
    if engine == 'aot':
        command = [str(application / 'app')]
    else:
        command = [str(bundle / 'bin/neoclr'), 'run', str(application / 'app.dll'),
                   '--execution', engine, *common]
        if engine == 'interpreter':
            command += ['--instructions', '100000000']
        else:
            command += ['--jit-compiler', str(bundle / 'bin/neoclr-codegen'),
                        '--jit-host', str(bundle / 'bin/neoclr-jit-host.dylib')]
    if args.fault:
        command += ([args.fault] if engine == "aot" else ["--", args.fault])
    result = subprocess.run(command, text=True, capture_output=True, timeout=120)
    passed = (result.returncode != 0 and not result.stdout and 'Unsupported ' in result.stderr and 'format' in result.stderr
              if args.fault else
              result.returncode == 0 and result.stdout == EXPECTED and result.stderr in (('', RETENTION_WARNING.decode()) if engine == 'jit' else ('',)))
    rows.append(dict(case=engine, command=command, exitCode=result.returncode,
                     stdout=result.stdout, stderr=result.stderr, passed=passed))
    print(f'{engine}: {"PASS" if passed else "FAIL"}', flush=True)
compiler = bundle / 'sdk/tools/rvnc/rvnc.dll'
paths = [Path(__file__), *Path(__file__).parent.glob('*.rvn'),
         *Path(__file__).parent.glob('*.rvnproj'),
         *(ROOT / 'tools/testing/NeoCLR.Testing/NeoClr/Testing').glob('*.rvn'),
         bundle / 'manifest.json', application / 'app', application / 'app.dll', compiler,
         compiler.with_name('Raven.CodeAnalysis.NeoClr.dll'), bundle / 'bin/neoclr',
         bundle / 'bin/neoclr-codegen', bundle / 'lib/System.Runtime.dll']
report = dict(expectedFault=args.fault, passed=all(row['passed'] for row in rows), executions=rows,
              hashes={str(p): hashlib.sha256(p.read_bytes()).hexdigest() for p in paths})
args.output.parent.mkdir(parents=True, exist_ok=True)
args.output.write_text(json.dumps(report, indent=2) + '\n')
raise SystemExit(0 if report['passed'] else 1)
