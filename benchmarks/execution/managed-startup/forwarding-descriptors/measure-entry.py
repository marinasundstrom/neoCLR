"""Measure the experimental async HTTP entry against an already-built frozen fixture."""
import argparse
import hashlib
import http.client
import json
from pathlib import Path
import socket
import subprocess
import sys
import threading
import time

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
from run import command

parser = argparse.ArgumentParser(description=__doc__)
for option in ('codegen', 'sdk', 'host', 'out', 'log'):
    parser.add_argument('--' + option, type=Path, required=True)
parser.add_argument('--invalid', choices=['untaken-target', 'unused-substitution', 'transitive-body', 'multiple'])
args = parser.parse_args()
with socket.socket() as reservation:
    reservation.bind(('127.0.0.1', 0))
    port = reservation.getsockname()[1]
cmd, env = command(args, 'http', 'lazy', port)
env['NEOCLR_DEMAND_ASYNC_ENTRY'] = '1'
files = [Path(s) for s in cmd if Path(s).is_file()]
fingerprints = {p.name: hashlib.sha256(p.read_bytes()).hexdigest() for p in files}
if args.invalid:
    baseline = json.loads(Path(__file__).with_name('entry-audit-results.json').read_text())['load_failures'][args.invalid]
    result = subprocess.run(cmd, env=env, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True, timeout=100)
    args.log.write_text(result.stdout)
    assert result.returncode == baseline['status']
    assert fingerprints['http.dll'] == baseline['http.dll']
    assert result.stdout.splitlines() == [baseline['error']], result.stdout
    print(json.dumps(dict(case=args.invalid, error=baseline['error'], exit=result.returncode)))
    sys.exit(0)
start = time.monotonic()
rows = []
counts = (0, 0, 0, 0, 0)
ready = threading.Event()
published = []
first_publication = []
def mark(name):
    rows.append(dict(milestone=name, seconds=round(time.monotonic()-start, 4), counts=counts, publications=len(published)))
with subprocess.Popen(cmd, env=env, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True, bufsize=1) as proc:
    def read():
        global counts
        with args.log.open('w') as log:
            for line in proc.stdout:
                log.write(line)
                if line.startswith('ENTRY_COUNTS '):
                    counts = tuple(map(int, line.split()[1:]))
                elif line.startswith('ENTRY_PUBLISHED '):
                    if not published:
                        first_publication.append(round(time.monotonic() - start, 4))
                    published.append(line.strip())
                elif line.strip() in ('STARTING', 'ROUTES READY', f'LISTENING {port}'):
                    mark(line.strip().replace(str(port), '<port>'))
                    if line.startswith('LISTENING'):
                        ready.set()
        ready.set()
    reader = threading.Thread(target=read)
    reader.start()
    try:
        if not ready.wait(180) or not any(r['milestone'].startswith('LISTENING') for r in rows):
            raise RuntimeError(f'listener not reached, see {args.log}')
        for name, expected in [('Ada','Ada'), ('Lin','other'), ('Lin','other'), ('Ada','Ada')]:
            c = http.client.HTTPConnection('127.0.0.1', port, timeout=60)
            try:
                c.request('GET', '/hello/' + name)
                response = c.getresponse()
                body = response.read()
                if (response.status, body) != (200, f'Hello, {expected}!'.encode()):
                    raise RuntimeError((response.status, body))
                mark(name)
            finally:
                c.close()
    finally:
        if proc.poll() is None:
            proc.terminate()
        proc.wait(timeout=10)
        reader.join()
        print(json.dumps(dict(inputs=fingerprints, first_publication=first_publication, milestones=rows, publications=published), indent=2))

assert len(rows) == 7, rows
compiled = [line.split(maxsplit=3)[2:] for line in published]
first = compiled[:rows[3]['publications']]
second = compiled[:rows[4]['publications']]
assert ['Start', '[Int32]'] in first
assert ['ChooseFirst', '[String]'] in first and ['ChooseLast', '[String]'] not in first
assert ['ChooseLast', '[String]'] in second
assert len(second) == len(compiled)
assert not any(name == 'Forward' and args == '[Int32]' for name, args in compiled)
assert len(published) == len(set(published)), published
