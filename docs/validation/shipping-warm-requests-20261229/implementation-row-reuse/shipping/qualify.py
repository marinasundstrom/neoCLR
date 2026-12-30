"""Measure local shipping readiness with one instrumented release executable."""
import argparse
import filecmp
import hashlib
import html
import http.client
import json
import os
from pathlib import Path
import re
import shlex
import socket
import subprocess
import time


def digest(path):
    with path.open('rb') as stream:
        result = hashlib.sha256()
        for block in iter(lambda: stream.read(1024 * 1024), b''):
            result.update(block)
    return result.hexdigest()


def process_sample(pid):
    cpu, rss = subprocess.check_output(['ps','-p',str(pid),'-o','time=,rss='], text=True).split()
    seconds = 0.0
    for field in cpu.split(':'):
        seconds = 60 * seconds + float(field)
    return dict(cpu_s=seconds, resident_bytes=int(rss)*1024)


def verify(port, quote):
    client = http.client.HTTPConnection('127.0.0.1', port, timeout=180)
    try:
        client.request('POST' if quote else 'GET', '/quote' if quote else '/',
                       'country=SE&weight=2.5' if quote else None,
                       {'Accept-Language': 'en-US', 'Content-Type': 'application/x-www-form-urlencoded'})
        response = client.getresponse()
        body = ' '.join(html.unescape(response.read().decode('utf-8')).split())
        assert response.status == 200 and 'text/html' in response.getheader('Content-Type', '')
        if quote:
            prices = re.findall(r'<strong>([^<]*)</strong>', body)
            assert 'SEK 120.00' in prices or '120.00 SEK' in prices, prices
            return next(p for p in prices if '120.00' in p)
        assert 'Parcel quote' in body and 'action="/quote"' in body
        return 'Parcel quote'
    finally:
        client.close()


def measure(command, cwd, mode, policy, port, log):
    command = command.copy()
    assert command[-4] == '--jit-entry-argument' and command[-2] == '--jit-entry-argument'
    command[-3] = str(port)
    with socket.socket() as check:
        check.bind(('127.0.0.1', port))
    env = dict(os.environ, NEOCLR_JIT_LAZY=str(int(mode == 'lazy')), TARGET_MODE=policy)
    result = {}
    start = time.monotonic()
    with log.open('wb') as sink:
        child = subprocess.Popen(command, cwd=cwd, env=env, stdout=sink, stderr=sink)
    def mark(name):
        result[name] = dict(elapsed_s=round(time.monotonic()-start, 3), **process_sample(child.pid))
    try:
        with log.open() as stream:
            while True:
                offset = stream.tell()
                line = stream.readline()
                if not line.endswith('\n'):
                    stream.seek(offset)
                    if child.poll() is not None or time.monotonic()-start > 3600:
                        raise RuntimeError(f'No listener: see {log}')
                    time.sleep(.025)
                elif line.startswith('LISTENING http://'):
                    mark('listener')
                    break
        for quote, milestone in [(False, 'page'), (True, 'quote')]:
            value = verify(port, quote)
            mark(milestone)
            result[milestone]['verified'] = value
        lines = log.read_text().splitlines()
        passes = [json.loads(l[7:]) for l in lines if l.startswith('TARGET ')]
        link, = [json.loads(l[5:]) for l in lines if l.startswith('LINK ')]
        assert len(passes) == 2
        for phase in passes:
            assert phase['attempts'] == 80160
            if policy == 'direct':
                assert all(phase[k] == 0 for k in ('rows','hits_found','hits_missing','released_bytes','released_allocations'))
            else:
                assert (phase['hits_found'],phase['hits_missing'],phase['rows']) == (45317,28274,6569)
                assert phase['released_allocations'] == 1 and phase['released_bytes'] > 0
        return dict(milestones=result, passes=passes, link=link)
    finally:
        if child.poll() is None:
            child.terminate()
        deadline = time.monotonic() + 15
        while child.returncode is None:
            pid, status, usage = os.wait4(child.pid, os.WNOHANG)
            if pid:
                child.returncode = os.waitstatus_to_exitcode(status)
                result['peak_rss_bytes'] = usage.ru_maxrss  # macOS reports bytes.
            elif time.monotonic() > deadline:
                child.kill()
                _, status, usage = os.wait4(child.pid, 0)
                child.returncode = os.waitstatus_to_exitcode(status)
                result['peak_rss_bytes'] = usage.ru_maxrss
            else:
                time.sleep(.025)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    for name in ['binary', 'arguments', 'cwd', 'out', 'reference']:
        parser.add_argument('--'+name, type=Path, required=True)
    parser.add_argument('--port', type=int, default=55741)
    args = parser.parse_args()
    args.out.mkdir(exist_ok=False)
    command = shlex.split(args.arguments.read_text())
    files = [args.cwd / a for a in command[1:] if (args.cwd / a).is_file()]
    inputs = {p.name: digest(p) for p in files}
    assert inputs == json.loads(args.reference.read_text())['inputs']
    binary = args.binary.resolve()
    fingerprint = digest(binary)
    command[0] = str(binary)
    results = dict(inputs=inputs, binary_sha256=fingerprint, runs=[], equivalence=[])
    first = [('lazy','direct'),('lazy','cached'),('eager','cached'),('eager','direct')]
    for index,(engine,policy) in enumerate(first + list(reversed(first))):
        assert digest(binary) == fingerprint
        run = measure(command, args.cwd, engine, policy, args.port+index, args.out/f'{index}.log')
        results['runs'].append(dict(engine=engine, policy=policy, **run))
        (args.out/'results.json').write_text(json.dumps(results, indent=2)+'\n')
        print(index+1, engine, policy, run['milestones'], flush=True)
    original = args.out/'reference.bin'
    expected = json.loads(args.reference.read_text())['linked_sha256']
    for index,(engine,policy) in enumerate(first):
        assert digest(binary) == fingerprint
        image = args.out/f'check-{index}.bin'
        env = dict(os.environ, TARGET_MODE=policy, TARGET_IMAGE=str(image.resolve()),
                   NEOCLR_JIT_LAZY=str(int(engine == 'lazy')))
        with (args.out/f'check-{index}.log').open('wb') as log:
            subprocess.run(command, cwd=args.cwd, env=env, stdout=log, stderr=log, check=True, timeout=3600)
        assert digest(image) == expected
        if original.exists():
            assert filecmp.cmp(original, image, shallow=False)
            image.unlink()
        else:
            image.rename(original)
            module,report = json.loads(original.read_bytes())
            tables = {k:v for k,v in report.items() if k.endswith('Dispatch')}
            assert tables['interfaceDispatch']
            encoded = json.dumps(tables, sort_keys=True, separators=(',',':')).encode()
            results.update(linked_sha256=expected, linked_bytes=original.stat().st_size,
                           dispatch_sha256=hashlib.sha256(encoded).hexdigest(),
                           dispatch_tables={k:len(v) for k,v in tables.items()})
            del module,report,tables,encoded
        verification_lines = (args.out/f'check-{index}.log').read_text().splitlines()
        verification_link, = [json.loads(l[5:]) for l in verification_lines if l.startswith('LINK ')]
        verification_passes = [json.loads(l[7:]) for l in verification_lines if l.startswith('TARGET ')]
        assert len(verification_passes) == 2
        results.setdefault('verification_only_timings', []).append(dict(engine=engine, policy=policy,
            link=verification_link, passes=verification_passes))
        results['equivalence'].append([engine,policy])
        (args.out/'results.json').write_text(json.dumps(results, indent=2)+'\n')
        print('identical', engine, policy, flush=True)
    assert inputs == {p.name: digest(p) for p in files}


if __name__ == '__main__':
    main()
