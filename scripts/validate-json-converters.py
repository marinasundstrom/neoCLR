#!/usr/bin/env python3
"""Build and execute the focused JSON converter suite and public async sample."""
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
    parser.add_argument('--case', choices=('tests', 'sample'), help='Run one consumer; default runs both')
    args = parser.parse_args()
    output = args.output.resolve()
    output.mkdir(parents=True, exist_ok=False)
    report = {'passed': False, 'commands': [], 'sources': {}}
    for folder in ('samples/json-converters', 'runtime/System.Data/test/JsonConverterTests',
                   'runtime/System.Data/src/System.Data/System/Data/Json'):
        for path in sorted((ROOT / folder).glob('*')):
            if path.is_file() and path.suffix in ('.rvn', '.rvnproj', '.json'):
                report['sources'][str(path.relative_to(ROOT))] = hashlib.sha256(path.read_bytes()).hexdigest()

    def run(command):
        result = subprocess.run([str(item) for item in command], cwd=ROOT,
                                capture_output=True, text=True, timeout=1200)
        report['commands'].append(dict(command=[str(item) for item in command],
                                       exitCode=result.returncode, stdout=result.stdout, stderr=result.stderr))
        if result.returncode:
            raise RuntimeError('Command failed: ' + str(command[0]) + '\n' + result.stderr)
        return result.stdout

    try:
        for name, project in (
            ('tests', 'runtime/System.Data/test/JsonConverterTests/JsonConverterTests.rvnproj'),
            ('sample', 'samples/json-converters/JsonConverters.rvnproj')):
            if args.case and args.case != name:
                continue
            run([sys.executable, ROOT / 'scripts/build-native-project.py', '--project', ROOT / project,
                 '--bundle', args.bundle.resolve(), '--aot', args.aot.resolve(), '--profile', 'http',
                 '--command-timeout', '900', '--output', output / name])
            actual = run([output / name / 'app'])
            if name == 'tests' and 'Tests: 11, passed: 11, failed: 0, skipped: 0' not in actual:
                raise RuntimeError('Incomplete converter test report')
            if name == 'sample' and json.loads(actual) != {
                    'Featured': 'A-1', 'Codes': ['B-2'], 'Aliases': {'new': 'C-3'}}:
                raise RuntimeError('Unexpected sample round trip')
        report['passed'] = True
    finally:
        (output / 'report.json').write_text(json.dumps(report, indent=2) + '\n')
    print(output / 'report.json')


if __name__ == '__main__':
    main()
