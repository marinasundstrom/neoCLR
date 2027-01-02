#!/usr/bin/env python3
"""Build standalone projects with the installed compiler, libraries and discovery plugins."""
import os
import re
import xml.etree.ElementTree as ET
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile


def verify(sdk):
    sdk = sdk.resolve()
    env = {**os.environ, 'NeoClrBundleRoot': str(sdk)}
    runtime = sdk / 'bin' / ('neoclr.exe' if os.name == 'nt' else 'neoclr')
    compiler = sdk / 'sdk/tools/rvnc/rvnc.dll'
    with tempfile.TemporaryDirectory(prefix='Neo framework consumer ') as directory:
        for kind, selection, expected in [
            ('testing', ['--category', 'smoke', '--trait', 'area=arithmetic'],
             'Tests: 1, passed: 1, failed: 0, skipped: 0'),
            ('benchmarking', ['--list', '--category', 'cpu', '--trait', 'area=arithmetic'],
             'NEOBENCH/1 CASES\nSum(100)\nSum(1000)\nNEOBENCH/1 END'),
        ]:
            project = Path(directory) / kind
            shutil.copytree(sdk / 'samples/frameworks' / kind, project,
                            ignore=shutil.ignore_patterns('bin', 'obj'))
            if kind == 'testing':
                selection += ['--junit', str(project / 'tests.xml')]
            result = subprocess.run(['dotnet', compiler, 'neoclr', '--project', project / 'Example.rvnproj',
                                     '--no-build-references', '--run', runtime, '--execution', 'interpreter',
                                     '--', *selection], cwd=project, env=env, text=True,
                                    capture_output=True, timeout=240)
            transcript = result.stdout.rstrip()
            if kind == 'testing' and result.returncode == 0:
                transcript, _, duration = transcript.rpartition('\n')
                suite = ET.parse(project / 'tests.xml').getroot()
                seconds = suite.attrib['time']
                if not re.fullmatch(r'[0-9]+\.[0-9]{7}', seconds) or duration != f'Finished in: {seconds[:-4]} s':
                    raise RuntimeError(f'Inconsistent suite timing: {duration!r}, {seconds!r}')
            if result.returncode or not transcript.endswith(expected):
                raise RuntimeError(result.stdout + result.stderr)
            if kind == 'benchmarking':
                asynchronous = subprocess.run([runtime, 'run', project / 'bin/neoclr/Example.dll',
                                               '--execution', 'interpreter', '--', 'Completed(2)', '1', '2'],
                                              cwd=project, env=env, text=True, capture_output=True, timeout=240)
                if asynchronous.returncode or asynchronous.stdout.splitlines() != [
                        'NEOBENCH/1 READY', 'NEOBENCH/1 BEGIN', 'NEOBENCH/1 END', '2']:
                    raise RuntimeError(asynchronous.stdout + asynchronous.stderr)
            print(f'Passed installed {kind} example')


if __name__ == '__main__':
    verify(Path(sys.argv[1]))
