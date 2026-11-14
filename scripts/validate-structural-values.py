#!/usr/bin/env python3
"""Qualify runtime-typed structural Value transport and exact extraction in both engines."""
import argparse
import hashlib
import json
from pathlib import Path
import subprocess
import sys

ROOT = Path(__file__).resolve().parents[1]


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--bundle', type=Path, required=True)
    parser.add_argument('--aot', type=Path, required=True)
    parser.add_argument('--output', type=Path, required=True)
    args = parser.parse_args()
    bundle = args.bundle.resolve()
    output = args.output.resolve()
    output.mkdir(parents=True, exist_ok=False)
    manifest = json.loads((bundle / 'manifest.json').read_text())
    runtime = manifest['runtime']
    if runtime not in manifest['files'] or hashlib.sha256((bundle / runtime).read_bytes()).hexdigest() != manifest['files'][runtime]:
        raise ValueError('Interpreter is not the verified bundle runtime')
    report = {'passed': False, 'commands': []}

    def run(command, rejection=False):
        result = subprocess.run(list(map(str, command)), cwd=ROOT, capture_output=True,
                                text=True, timeout=1200)
        report['commands'].append({'command': list(map(str, command)), 'exitCode': result.returncode,
                                   'stdout': result.stdout, 'stderr': result.stderr})
        if rejection:
            if result.returncode == 0 or not any(marker in result.stdout + result.stderr for marker in ('erased value contains', 'RuntimeError')):
                raise RuntimeError('Expected exact erased-type rejection: ' + result.stdout + result.stderr)
        elif result.returncode:
            raise RuntimeError(result.stdout + result.stderr)
        return result.stdout

    try:
        run([sys.executable, ROOT / 'scripts/build-native-project.py', '--project',
             ROOT / 'samples/structural-values/StructuralValues.rvnproj', '--bundle', bundle,
             '--aot', args.aot.resolve(), '--profile', 'http', '--output', output / 'sample'])
        lib = bundle / 'lib'
        catalog = json.loads((lib / 'bundle.json').read_text())
        for command in ([output / 'sample/app'],
                        [bundle / runtime, 'run', output / 'sample/app.dll', '--execution', 'interpreter',
                         '--system', lib / catalog['runtimeSeed'],
                         *[arg for name in catalog['assemblyNames'] for arg in ('--module', lib / (name + '.dll'))],
                         '--object-root', lib / 'System.Runtime.dll', '--instructions', '100000000']):
            if run(command).strip() != 'Structural Value round-trips passed':
                raise RuntimeError('Incomplete structural Value sample')
            run([*command, *(['--'] if len(command) > 1 else []), 'invalid'], rejection=True)
        report['passed'] = True
    finally:
        (output / 'report.json').write_text(json.dumps(report, indent=2) + '\n')
    print(output / 'report.json')


if __name__ == '__main__':
    main()
