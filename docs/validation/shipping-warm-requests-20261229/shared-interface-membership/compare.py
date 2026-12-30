"""Audit shared receiver membership and compare three local links in reversed order."""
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
    for index, mode in enumerate(('audit', 'baseline', 'iterator', 'shared', 'shared', 'iterator', 'baseline')):
        image = (args.out / f'{index}.bin').resolve()
        log = args.out / f'{index}.log'
        env = dict(os.environ, FAMILY_MODE=mode, ITER_IMAGE=str(image), NEOCLR_JIT_LAZY='1')
        before, cpu = time.monotonic(), child_cpu()
        with log.open('wb') as stream:
            subprocess.run(command, cwd=args.cwd, env=env, stdout=stream, stderr=stream,
                           check=True, timeout=3600)
        run = dict(mode=mode, elapsed_s=time.monotonic()-before, process_cpu_s=child_cpu()-cpu)
        passes = [json.loads(line.split(' ', 1)[1]) for line in log.read_text().splitlines()
                  if line.startswith('FAMILIES ')]
        assert len(passes) == 2
        expected = [(4195114, 8142), (2158433, 4903), (1861301, 4248), (1801259, 4049)]
        for i, p in enumerate(passes):
            assert [(n, yes) for n, skip, fallback, yes in p['counts']] == expected
            if mode == 'shared':
                audited = results['runs'][0]['passes'][i]
                assert p['counts'] == audited['counts']
                assert p['distinct_prepared'] == audited['distinct_prepared']
            if mode == 'iterator':
                assert p['counts'][0][1:3] == [3829026, 4256]
                assert all(c[1] == 0 for c in p['counts'][1:])
            if mode == 'baseline':
                assert all(c[1] == 0 for c in p['counts'])
        run['passes'] = passes
        assert digest(image) == reference['linked_sha256']
        assert filecmp.cmp(first, image, shallow=False)
        results.update(linked_sha256=reference['linked_sha256'], linked_bytes=image.stat().st_size)
        results['runs'].append(run)
        (args.out / 'results.json').write_text(json.dumps(results, indent=2)+'\n')
        print(index, mode, run, flush=True)


if __name__ == '__main__':
    main()
