"""Profile one local shipping link with exact census, then repeat with batch timers."""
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
    h = hashlib.sha256()
    with path.open('rb') as f:
        for chunk in iter(lambda: f.read(1024 * 1024), b''):
            h.update(chunk)
    return h.hexdigest()

def cpu():
    usage = resource.getrusage(resource.RUSAGE_CHILDREN)
    return usage.ru_utime + usage.ru_stime

def main():
    parser = argparse.ArgumentParser(description=__doc__)
    for name in ('binary', 'arguments', 'cwd', 'out'):
        parser.add_argument('--' + name, type=Path, required=True)
    args = parser.parse_args()
    args.out.mkdir(exist_ok=True)
    launch = shlex.split(args.arguments.read_text())
    launch[0] = str(args.binary.resolve())
    data = {'inputs': {}, 'runs': {}}
    for arg in launch:
        path = args.cwd / arg
        if path.is_file():
            data['inputs'][path.name] = digest(path)
    for mode in ('audit', 'timing'):
        image = (args.out / (mode + '.bin')).resolve()
        log = args.out / (mode + '.log')
        assert digest(args.binary) == data['inputs'][args.binary.name]
        env = dict(os.environ, KINDS_MODE=mode, KINDS_OUTPUT=str(image), NEOCLR_JIT_LAZY='1')
        begin, start_cpu = time.monotonic(), cpu()
        with log.open('wb') as f:
            subprocess.run(launch, cwd=args.cwd, env=env, stdout=f, stderr=f, check=True, timeout=3600)
        duration, used = time.monotonic() - begin, cpu() - start_cpu
        lines = log.read_text().splitlines()
        assert 'PROFILE_LINK_COMPLETE' in lines
        phases = [json.loads(x[6:]) for x in lines if x.startswith('KINDS ')]
        assert len(phases) == 2
        for p in phases:
            assert p['skipped'] == 3525159
            assert sum(g['calls'] for g in p['groups']) == 10604576 + 37691
            assert sum(g['positive'] for g in p['groups']) == 37691
        sha = digest(image)
        assert sha == 'e5ac1aadd124d34c5741b3d0406e8cf2b88582fc30b61af70d3ddde9aba2d148'
        data['runs'][mode] = {'seconds': duration, 'process_cpu_seconds': used, 'passes': phases}
        print(mode, round(duration, 2), round(used, 2), sha, flush=True)
    assert filecmp.cmp(args.out/'audit.bin', args.out/'timing.bin', shallow=False)
    for a,b in zip(data['runs']['audit']['passes'],data['runs']['timing']['passes']):
        for key in ('groups','families'):
            fields=('kind','calls','positive','batches','singletons') + (('target',) if key=='families' else ())
            assert [tuple(x[f] for f in fields) for x in a[key]] == [tuple(x[f] for f in fields) for x in b[key]]
    data.update(linked_sha256=sha, linked_bytes=image.stat().st_size)
    (args.out/'results.json').write_text(json.dumps(data, indent=2)+'\n')

if __name__ == '__main__':
    main()
