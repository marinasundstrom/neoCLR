"""Paired fresh-process DAM analysis and preparation measurements (macOS)."""
import argparse
import filecmp
import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile
import time

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
from run import EXPECTED, command, port_number, response, sha


def run_trial(args, case, engine, borrow, output):
    port = port_number() if case == 'http' else 0
    cmd, env = command(args, case, engine, port)
    env.pop('DAM_BORROW', None)
    if borrow:
        env['DAM_BORROW'] = '1'
    env['DAM_AUDIT_DIR'] = str(output)
    with tempfile.TemporaryFile() as log:
        proc = subprocess.Popen(cmd, env=env, stdout=log, stderr=subprocess.STDOUT)
        try:
            if case == 'http':
                deadline = time.monotonic() + 1200
                while f'LISTENING {port}'.encode() not in os.pread(log.fileno(), 65536, 0):
                    if proc.poll() is not None or time.monotonic() > deadline:
                        raise RuntimeError(os.pread(log.fileno(), 65536, 0))
                    time.sleep(.1)
                response(case, port)
                proc.terminate()
            status = proc.wait(timeout=1200)
        finally:
            if proc.poll() is None:
                proc.kill()
                proc.wait()
        log.seek(0)
        lines = log.read().decode().splitlines()
    assert status == (-15 if case == 'http' else 0), lines
    phases = {}
    diagnostics = []
    notices = []
    for line in lines:
        if line.startswith('LINK_PHASE '):
            _, group, _, *values = line.split()
            assert group not in phases
            phases[group] = list(map(int, values))
        elif line.startswith('DAM_VISITS '):
            visits = int(line.split()[1])
        elif line.startswith('warning:'):
            diagnostics.append(line)
        elif not line.startswith(f'LISTENING {port}'):
            notices.append(line)
    assert notices == ([] if case == 'http' else EXPECTED[case].splitlines()), notices
    assert set(phases) == {'dam', 'total'}
    return dict(case=case, engine=engine, borrow=borrow, visits=visits, phases=phases,
                diagnostics=diagnostics)


def main(args):
    with args.results.open('x') as out, tempfile.TemporaryDirectory() as work:
        def save(row):
            print(json.dumps(row), file=out, flush=True)

        save(dict(executable_sha256=sha(args.codegen),
                  columns=['cpu_ns', 'elapsed_ns', 'allocation_calls', 'requested_bytes']))
        for case in ('http', 'entry', 'reflection'):
            for engine in ('eager', 'lazy'):
                dirs = [Path(work)/f'{case}-{engine}-{i}' for i in range(2)]
                for path in dirs:
                    path.mkdir()
                for repeat in range(1 if case == 'http' else 4):
                    first = bool((repeat + (engine == 'lazy')) % 2)
                    pair = []
                    for borrow in (first, not first):
                        row = run_trial(args, case, engine, borrow, dirs[int(borrow)])
                        save(dict(round=repeat+1, **row))
                        pair.append(row)
                        print(case, engine, borrow, repeat+1, row['phases'], flush=True)
                    assert pair[0]['diagnostics'] == pair[1]['diagnostics']
                    assert pair[0]['visits'] == pair[1]['visits']
                    for name in ('selected.json', 'report.json'):
                        assert filecmp.cmp(dirs[0]/name, dirs[1]/name, shallow=False), name
                report = json.loads((dirs[0]/'report.json').read_bytes())
                save(dict(case=case, engine=engine, dynamicAccess=report['dynamicAccess'],
                          hashes={n:sha(dirs[0]/n) for n in ('selected.json', 'report.json')}))


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    for key in ('out', 'sdk', 'codegen', 'host', 'results'):
        parser.add_argument('--'+key, type=Path, required=True)
    main(parser.parse_args())
