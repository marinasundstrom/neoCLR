"""Compile a library, remove its sources and use the binary from each consumer."""
import argparse
import os
from pathlib import Path
import re
import subprocess
import sys
import tempfile

here = Path(__file__).resolve().parent
sys.path.insert(0, str(here.parents[1] / 'validation/associated-types'))
from native_build import build

parser = argparse.ArgumentParser(description=__doc__)
for flag in ('compiler', 'sdk', 'probe'):
    parser.add_argument('--' + flag, type=Path, required=True)
args = parser.parse_args()
compiler, sdk, probe = (path.resolve() for path in (args.compiler, args.sdk, args.probe))
with tempfile.TemporaryDirectory() as temporary:
    work = Path(temporary)
    library = build(compiler, sdk, work, 'Contracts', (here / 'Contracts.rvn').read_text(), [])
    source = (here / 'Consumer.rvn').read_text()
    app = build(compiler, sdk, work, 'Consumer', source, [library], True)
    project = work / 'Consumer'
    (project / 'Consumer.rvn').write_text(source)
    subprocess.run(['dotnet', probe, project / 'Consumer.rvnproj'], check=True,
                   env=dict(os.environ, NeoClrBundleRoot=str(sdk)))
    for engine in ('interpreter', 'jit'):
        subprocess.run([sdk / 'bin/neoclr', 'run', app, '--execution', engine, '--system',
                        sdk / 'lib/System.runtime.neox', '--object-root', sdk / 'lib/System.Runtime.dll',
                        '--module', sdk / 'lib/System.Runtime.dll', '--module', library], check=True)
        print(engine, 'passed', flush=True)
    rejected = {
        'Below': 'return Progress.Read(-1)',
        'Above': 'return Progress.Read(101)',
        'BadCast': 'return Progress.Read((Percentage)input)',
        'BadLocal': 'let n: Percentage = 150\n    return Progress.Read(n)',
        'BadAssignment': 'var n: Percentage = 0\n    n = 101\n    return Progress.Read(n)',
        'Unproven': 'return Progress.Read(input)',
        'Else': 'if input is 0..=100 { return 0 } else { return Progress.Read(input) }',
        'TooWide': 'if input is 0..=101 { return Progress.Read(input) }\n    return 0',
        'Reassigned': 'var n = input\n    if n is 0..=100 {\n        n = 101\n        return Progress.Read(n)\n    }\n    return 0',
        'WrongLocal': 'let other = 200\n    if input is 0..=100 { return Progress.Read(other) }\n    return 0',
    }
    sources = {name + '.rvn': 'import Demo.Progress.*\nfunc ' + name + '(input: int) -> int {\n    ' + body + '\n}'
               for name, body in rejected.items()}
    try:
        build(compiler, sdk, work, 'Rejected', sources, [library], capture_output=True)
    except subprocess.CalledProcessError as error:
        output = error.stdout + error.stderr
        actual = set(re.findall(r'/([A-Za-z]+)\.rvn\(\d+,\d+\): error (\w+):', output))
        expected = {(name, 'RAVX102') for name in rejected}
        if actual != expected:
            raise AssertionError(f'{output}\nMissing: {expected - actual}; unexpected: {actual - expected}') from error
        print(f'{len(expected)} rejected cases verified')
    else:
        raise AssertionError('Invalid consumer unexpectedly compiled')
