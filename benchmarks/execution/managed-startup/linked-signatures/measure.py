"""Measure original-scope function signature validation with both traversal policies."""
import argparse
import filecmp
import json
from pathlib import Path
import subprocess
import sys
import tempfile

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
from run import EXPECTED, command, sha


def run(args, case, engine, borrow, output=None):
    cmd, env = command(args, case, engine, 0)
    env.pop('BORROW_SIGNATURES', None)
    if borrow:
        env['BORROW_SIGNATURES'] = '1'
    if case == 'http':
        env['STOP_AFTER_VERIFY'] = '1'
    if output:
        env.update(BOUND_OUTPUT=str(output/'bound.json'), LINK_OUTPUT=str(output))
    result = subprocess.run(cmd, env=env, capture_output=True, text=True, check=True)
    expected = [] if case == 'http' else EXPECTED[case].splitlines()
    assert result.stdout.splitlines() == expected
    if case == 'http':
        assert 'VERIFIED_BOUNDARY' in result.stderr.splitlines()
    rows = [line.split()[3:] for line in result.stderr.splitlines()
            if line.startswith('LINK_PHASE validation function_signatures ')]
    assert len(rows) == 1, rows
    return list(map(int, rows[0]))


def main(args):
    with args.results.open('x') as out, tempfile.TemporaryDirectory() as work:
        def save(row):
            print(json.dumps(row), file=out, flush=True)

        save(dict(executable_sha256=sha(args.codegen),
                  columns=['cpu_ns', 'elapsed_ns', 'allocation_calls', 'requested_bytes']))
        for case in ('entry', 'reflection', 'http'):
            for i in range(5):  # First round warms the file cache.
                for engine in (('eager', 'lazy') if i % 2 == 0 else ('lazy', 'eager')):
                    first = bool((i + (engine == 'lazy')) % 2)
                    for borrow in (first, not first):
                        phase = run(args, case, engine, borrow)
                        if i:
                            save(dict(case=case, engine=engine, borrow=borrow, round=i, phase=phase))
            for engine in ('eager', 'lazy'):
                paths = []
                for borrow in (False, True):
                    path = Path(work)/f'{case}-{engine}-{borrow}'
                    path.mkdir()
                    run(args, case, engine, borrow, path)
                    paths.append(path)
                files = ['bound.json'] if case == 'http' else ['bound.json', 'module.neox', 'report.json']
                for file in files:
                    assert filecmp.cmp(paths[0]/file, paths[1]/file, shallow=False), file
                save(dict(case=case, engine=engine, hashes={f: sha(paths[0]/f) for f in files}))
            print('qualified', case, flush=True)


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    for key in ('out', 'sdk', 'codegen', 'host', 'results'):
        parser.add_argument('--'+key, type=Path, required=True)
    main(parser.parse_args())
