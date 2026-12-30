"""Profile the two fixed-point dispatch passes of the local shipping link."""
import argparse
import filecmp
import hashlib
import json
import os
from pathlib import Path
import resource
import shlex
import subprocess
import time


def digest(path):
    with path.open('rb') as stream:
        h = hashlib.sha256()
        for chunk in iter(lambda: stream.read(1024 * 1024), b''):
            h.update(chunk)
        return h.hexdigest()


def child_cpu():
    usage = resource.getrusage(resource.RUSAGE_CHILDREN)
    return usage.ru_utime + usage.ru_stime


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    for name in ('binary', 'arguments', 'cwd', 'out', 'reference'):
        parser.add_argument('--' + name, type=Path, required=True)
    args = parser.parse_args()
    args.out.mkdir()
    reference = json.loads(args.reference.read_text())
    command = shlex.split(args.arguments.read_text())
    command[0] = str(args.binary.resolve())
    inputs = {path.name: digest(path) for arg in command[1:]
              if (path := args.cwd / arg).is_file()}
    assert inputs == {k: v for k, v in reference['inputs'].items() if k != 'runner'}
    results = {'inputs': inputs, 'binary_sha256': digest(args.binary), 'runs': []}
    first = args.out / '0.bin'
    # Initial adjacent control and two shared runs bracketed by direct links.
    sequence = ('baseline', 'baseline', 'shared', 'baseline', 'shared', 'baseline')
    for index, mode in enumerate(sequence):
        assert digest(args.binary) == results['binary_sha256']
        image = (args.out / f'{index}.bin').resolve()
        log = args.out / f'{index}.log'
        env = dict(os.environ, FAMILY_MODE=mode, ITER_IMAGE=str(image), NEOCLR_JIT_LAZY='1')
        with log.open('wb') as stream:
            before, cpu = time.monotonic_ns(), child_cpu()
            subprocess.run(command, cwd=args.cwd, env=env, stdout=stream, stderr=stream,
                           check=True, timeout=3600)
            wall_ns = time.monotonic_ns() - before
            cpu_ns = round((child_cpu() - cpu) * 1e9)
        phases = [json.loads(line.split(' ', 1)[1]) for line in log.read_text().splitlines()
                  if line.startswith('PHASE ')]
        names = [p['name'] for p in phases]
        assert names[0] == 'cli' and names[-1] == 'serialize_report_and_flush'
        assert names.count('materialize_shapes_and_specialization_report') == 2
        expected = [(4195114, 3829026, 4256, 8142), (2158433, 1872790, 2204, 4903),
                    (1861301, 1629746, 1910, 4248), (1801259, 1582921, 1852, 4049)]
        for p in phases:
            c = p['counts']
            if p['name'] == 'discovery':
                assert c['family_counts'] == [[n, skip if mode=='shared' else 0,
                                               fallback if mode=='shared' else 0, yes]
                                              for n,skip,fallback,yes in expected]
            if p['name'] == 'release_membership':
                assert c['freed_bytes'] == c['owned_bytes']
                assert (c['owned_bytes'] > 0) == (mode == 'shared')
        if not results['runs']:
            reference_phases = phases
        if results['runs']:
            previous = reference_phases
            assert names == [p['name'] for p in previous]
            for p, q in zip(phases, previous):
                if p['name'] not in ('discovery','release_membership'):
                    assert p['counts'] == q['counts'], p['name']
                elif p['name'] == 'discovery':
                    assert p['counts']['visited'] == q['counts']['visited']
        details = [json.loads(line.split(' ',1)[1]) for line in log.read_text().splitlines()
                   if line.startswith('DISPATCH ')]
        calibration, = [int(line.split()[1]) for line in log.read_text().splitlines()
                        if line.startswith('CALIBRATION ')]
        outer = [p for p in phases if p['name']=='dispatch_fixed_point']
        assert len(details)==len(outer)==2
        for pass_index, (detail, phase) in enumerate(zip(details,outer)):
            c=phase['counts']
            q=detail['queries']
            assert sum(map(sum,q))==c['queries']
            assert sum(detail['target_discovery'])==c['targets_returned']
            assert detail['implementation_attempts']-detail['no_override']==c['targets_returned']
            assert detail['pairs'][0]>=detail['distinct_successful_pairs']
            assert all(q[i][1]<=detail['eligible'][i]<=sum(q[i]) for i in (0,1))
            for inner, outer_key in [('cpu_ns','cpu_ns'),('elapsed_ns','elapsed_ns'),
                                     ('requested_bytes','allocated_bytes'),('allocation_calls','allocation_calls')]:
                assert sum(p[inner] for p in detail['parts'].values())<=phase[outer_key]
            if results['runs']:
                old=results['runs'][0]['dispatch'][pass_index]
                assert {k:v for k,v in detail.items() if k!='parts'}=={k:v for k,v in old.items() if k!='parts'}
                for name,part in detail['parts'].items():
                    assert part['entries']==old['parts'][name]['entries']
        assert digest(image) == reference['linked_sha256']
        assert filecmp.cmp(first, image, shallow=False)
        results.update(linked_sha256=reference['linked_sha256'], linked_bytes=image.stat().st_size)
        results['runs'].append(dict(mode=mode, elapsed_ns=wall_ns, cpu_ns=cpu_ns, phases=outer, dispatch=details, calibration_ns_per_100k=calibration,
            remainder_elapsed_ns=wall_ns-sum(p['elapsed_ns'] for p in phases),
            remainder_cpu_ns=cpu_ns-sum(p['cpu_ns'] for p in phases)))
        (args.out / 'results.json').write_text(json.dumps(results, indent=1)+'\n')
        print(index, mode, f'{cpu_ns/1e9:.2f} CPU, {wall_ns/1e9:.2f} elapsed', flush=True)

    for arg in command[1:]:
        path = args.cwd / arg
        if path.is_file():
            assert digest(path) == inputs[path.name]


if __name__ == '__main__':
    main()
