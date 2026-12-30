"""Measure implementation-row reuse locally in forward and reverse order."""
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
    result = hashlib.sha256()
    with path.open('rb') as stream:
        for chunk in iter(lambda: stream.read(1024 * 1024), b''):
            result.update(chunk)
    return result.hexdigest()


def cpu():
    usage = resource.getrusage(resource.RUSAGE_CHILDREN)
    return usage.ru_utime + usage.ru_stime


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    for name in ('binary', 'arguments', 'cwd', 'out', 'reference'):
        parser.add_argument('--' + name, type=Path, required=True)
    args = parser.parse_args()
    args.out.mkdir()
    command = shlex.split(args.arguments.read_text())
    command[0] = str(args.binary.resolve())
    reference = json.loads(args.reference.read_text())
    files = [args.cwd / a for a in command[1:] if (args.cwd / a).is_file()]
    fingerprints = {p.name: digest(p) for p in files}
    assert fingerprints == reference['inputs']
    results = {'inputs': fingerprints, 'binary_sha256': digest(args.binary), 'runs': []}
    first = args.out / '0.bin'
    for index, mode in enumerate(('direct', 'cached', 'cached', 'direct', 'audit')):
        assert digest(args.binary) == results['binary_sha256']
        image = args.out / f'{index}.bin'
        env = dict(os.environ, TARGET_MODE=mode, TARGET_IMAGE=str(image.resolve()),
                   NEOCLR_JIT_LAZY='1')
        log = args.out / f'{index}.log'
        with log.open('wb') as stream:
            start, initial_cpu = time.monotonic_ns(), cpu()
            subprocess.run(command, cwd=args.cwd, stdout=stream, stderr=stream,
                           env=env, check=True, timeout=3600)
            elapsed_ns = time.monotonic_ns() - start
            cpu_ns = round((cpu() - initial_cpu) * 1e9)
        passes = [json.loads(line[7:]) for line in log.read_text().splitlines()
                  if line.startswith('TARGET ')]
        assert len(passes) == 2
        for p in passes:
            assert p['attempts'] == 80160
            if mode != 'direct':
                assert p['attempts'] == p['rows'] + p['hits_found'] + p['hits_missing']
                assert p['hits_found'] and p['hits_missing']
            else:
                assert p['rows'] == p['hits_found'] == p['hits_missing'] == 0
        assert digest(image) == reference['linked_sha256']
        assert filecmp.cmp(first, image, shallow=False)
        results.update(linked_sha256=reference['linked_sha256'], linked_bytes=image.stat().st_size)
        results['runs'].append(dict(mode=mode, cpu_ns=cpu_ns, elapsed_ns=elapsed_ns, passes=passes))
        (args.out / 'results.json').write_text(json.dumps(results, indent=2)+'\n')
        print(index, mode, f'{cpu_ns/1e9:.2f} CPU, {elapsed_ns/1e9:.2f} elapsed', flush=True)
    assert fingerprints == {p.name: digest(p) for p in files}


if __name__ == '__main__':
    main()
