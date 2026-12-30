"""Fresh-process macOS empty-entry profile; both binaries are cached in the OS file cache."""
import argparse
import hashlib
import json
import os
from pathlib import Path
import platform
import subprocess
import sys
import tempfile
import time

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
from run import EXPECTED, command, sha


def run(args, engine, case, instrument, audit=None):
    cmd, env = command(args, case, engine, 0)
    if not instrument:
        cmd[0] = str(args.control)
    if audit:
        env['LINK_PROFILE_AUDIT'] = str(audit)
    with tempfile.TemporaryFile() as output, tempfile.TemporaryFile() as trace:
        start = time.monotonic()
        child = subprocess.Popen(cmd, stdout=output, stderr=trace, env=env)
        _, status, usage = os.wait4(child.pid, 0)
        child.returncode = os.waitstatus_to_exitcode(status)
        elapsed = time.monotonic()-start
        trace.seek(0)
        log = trace.read().decode().splitlines()
        output.seek(0)
        assert not child.returncode and output.read().decode().splitlines() == EXPECTED[case].splitlines(), log
    phases = {}
    counts = None
    for line in log:
        if line.startswith('LINK_PHASE '):
            _, group, name, *values = line.split()
            target = phases.setdefault(group, {}).setdefault(name, [0]*4)
            for i, value in enumerate(values):
                target[i] += int(value)
        if line.startswith('VERIFY_COUNTS '):
            counts = list(map(int, line.split()[1:]))
    if instrument:
        assert set(phases) == {'total', 'native', 'link', 'validation', 'verification'} and counts
        assert counts[0] > 0 and counts[1] > 0
    return dict(engine=engine, instrumented=instrument, elapsed_s=elapsed,
                cpu_s=usage.ru_utime+usage.ru_stime, peak_rss_bytes=usage.ru_maxrss,
                phases=phases, verified_counts=counts)


def fingerprint(rows):
    return hashlib.sha256(json.dumps(rows, separators=(',', ':'), sort_keys=True).encode()).hexdigest()


def check_name_collision(args, work, rows):
    # Choose a concrete framework owner's actual native declaration name.
    name = next(row[3]['Named'] for row in rows
                if isinstance(row[3], dict) and '.T_' in row[3].get('Named', ''))
    for engine in ('eager','lazy'):
        cmd, env = command(args, 'entry', engine, 0)
        fixture = work/'ownership.neoil'
        cmd[3] = str(fixture)
        for declared in ('Application.ProfileProbe', name):
            fixture.write_text(f'.module ProfileTest\n.entry Main\n.type {declared}\n.end\n'
                               '.function Main() -> int32\nldc.i4 0\nret\n.end\n')
            child = subprocess.run(cmd, env=env, capture_output=True)
            if declared == name:
                assert child.returncode and b'duplicate type name' in child.stderr, child.stderr
            else:
                assert child.returncode == 0 and not child.stdout, child.stderr
    return dict(framework_type=name, accepted_distinct_name=True, rejected_duplicate_on_both=True)


def audit_apps(args):
    with tempfile.TemporaryDirectory() as work:
        baseline = None
        audits = []
        for case in ('entry', 'hello', 'collections', 'reflection'):
            path = Path(work)/'verified.json'
            trial = run(args, 'lazy', case, True, path)
            rows = json.loads(path.read_text())
            stable = [r[1:] for r in rows]
            if baseline is None:
                baseline = rows
            previous = {json.dumps(r[1],sort_keys=True):r for r in baseline}
            current = {json.dumps(r[1],sort_keys=True):r for r in rows}
            assert len(previous)==len(baseline) and len(current)==len(rows)
            common = previous.keys() & current.keys()
            audits.append(dict(case=case, verified_counts=trial['verified_counts'],
                               added=len(current.keys()-previous.keys()), removed=len(previous.keys()-current.keys()),
                               changed_framework_summaries=sum(current[k][1:]!=previous[k][1:] for k in common),
                               shifted_framework_indices=sum(current[k][0]!=previous[k][0] for k in common),
                               framework_reports_sha256=fingerprint(stable),
                               with_linked_indices_sha256=fingerprint(rows)))
        return audits, check_name_collision(args, Path(work), baseline)


if __name__ == '__main__':
    p = argparse.ArgumentParser(description=__doc__)
    for name in ('out', 'sdk', 'codegen', 'control', 'host', 'results'):
        p.add_argument('--'+name, type=Path, required=True)
    args = p.parse_args()
    binaries = [args.codegen, args.control, args.host, args.sdk/'lib/System.Runtime.dll',
                args.sdk/'lib/System.runtime.neox']
    binaries += [args.out/c/'bin/neoclr'/(c+'.dll') for c in ('entry','hello','collections','reflection')]
    for engine in ('eager','lazy'):
        for instrument in (False, True):
            run(args, engine, 'entry', instrument)
    trials = []
    for repeat in range(4):
        engines = ('eager','lazy') if repeat%2==0 else ('lazy','eager')
        for engine in engines:
            order = (False, True) if (repeat+(engine=='lazy'))%2==0 else (True, False)
            for instrument in order:
                trials.append(dict(repeat=repeat+1, **run(args, engine,'entry',instrument)))
        print('Completed timing round', repeat+1, flush=True)
    result = dict(platform=platform.platform(), phases_columns=['process_cpu_ns','elapsed_ns','allocation_calls','requested_bytes'],
                  count_columns=['application_bodies','framework_bodies','distinct_construct_targets'],
                  binaries={str(b.name):sha(b) for b in binaries}, trials=trials)
    args.results.write_text(json.dumps(result, indent=2)+'\n')
    result['application_audits'], result['collision_check'] = audit_apps(args)
    args.results.write_text(json.dumps(result, indent=2)+'\n')
