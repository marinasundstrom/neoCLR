"""Run direct checks and conservative candidate filtering with a private release binary and shipping database."""
import argparse
import filecmp
import hashlib
import http.client
import json
import os
import shlex
import subprocess
import time
from pathlib import Path

def digest(path):
    with path.open('rb') as f:
        h = hashlib.sha256()
        for block in iter(lambda: f.read(1024*1024), b''):
            h.update(block)
        return h.hexdigest()

def cpu_seconds(pid):
    value = subprocess.check_output(['ps','-p',str(pid),'-o','time='], text=True).strip()
    total = 0.
    for field in value.split(':'):
        total = 60 * total + float(field)
    return total

def verify(port, body, text):
    connection = http.client.HTTPConnection('127.0.0.1', port, timeout=180)
    try:
        connection.request('POST' if body else 'GET', '/quote' if body else '/', body,
                           {'Accept-Language':'en-US','Content-Type':'application/x-www-form-urlencoded'})
        response = connection.getresponse()
        assert response.status == 200 and text in response.read()
    finally:
        connection.close()

def main():
    parser = argparse.ArgumentParser(description=__doc__)
    for name in ('binary','arguments','cwd','out'):
        parser.add_argument('--'+name, type=Path, required=True)
    parser.add_argument('--port', type=int, default=55571)
    args = parser.parse_args()
    args.out.mkdir(exist_ok=True)
    launch = shlex.split(args.arguments.read_text())
    launch[0] = str(args.binary.resolve())
    inputs = {}
    for arg in launch:
        path = args.cwd / arg
        if path.is_file():
            inputs[path.name] = digest(path)
    (args.out/'inputs.json').write_text(json.dumps(inputs, indent=2)+'\n')
    order = [('lazy','direct'),('lazy','filter'),('eager','filter'),('eager','direct')]
    reference = args.out/'reference.bin'
    for i,(engine,mode) in enumerate([('lazy','audit')] + order + list(reversed(order))):
        run = f'{i+1:02}-{engine}-{mode}'
        dest = args.out/(run+'.json')
        if dest.exists():
            continue
        port = args.port+i
        launch[-3] = str(port)
        full = mode != "audit"
        image = args.out/(run+'.bin')
        env = dict(os.environ, FILTER_MODE=mode, NEG_OUTPUT=str(image),
                   NEOCLR_JIT_LAZY=str(int(engine=='lazy')))
        log = args.out/(run+'.log')
        result = dict(engine=engine, mode=mode, full=full, exe_sha256=digest(args.binary),
                      phases=[], passes=[], milestones={})
        assert result['exe_sha256']==inputs[args.binary.name]
        start = time.monotonic()
        def mark(name,pid):
            result['milestones'][name] = [round(time.monotonic()-start,3), cpu_seconds(pid)]
        with log.open('wb') as sink:
            proc = subprocess.Popen(launch,cwd=args.cwd,env=env,stderr=sink,stdout=sink)
        try:
            with log.open() as stream:
                while True:
                    position = stream.tell()
                    line = stream.readline()
                    if not line.endswith('\n'):
                        stream.seek(position)
                        if proc.poll() is not None or time.monotonic()-start>3600:
                            raise RuntimeError(f'{run}: see {log}')
                        time.sleep(.025)
                    elif line.startswith('COUNTS '):
                        result['phases'].append(list(map(int,line.split()[1:])))
                    elif line.startswith('EXPAND '):
                        result['passes'].append(list(map(int,line.split()[1:])))
                    elif line.startswith('NEG_MARK '):
                        mark(line.split()[1],proc.pid)
                        if not full and line.strip()=='NEG_MARK output':
                            break
                    elif line.startswith('LISTENING http://'):
                        mark('listen',proc.pid)
                        break
            if full:
                verify(port,None,b'Parcel quote')
                mark('page',proc.pid)
                verify(port,'country=SE&weight=2.5',b'120.00')
                mark('quote',proc.pid)
        finally:
            if proc.poll() is None:
                proc.terminate()
            proc.wait()
        assert [p[2] for p in result['passes']]==[11392,11395]
        assert len(result['phases'])==2 and len(result['milestones'])==(6 if full else 2)
        result['linked_sha256']=digest(image)
        assert result['linked_sha256']=='e5ac1aadd124d34c5741b3d0406e8cf2b88582fc30b61af70d3ddde9aba2d148'
        if reference.exists():
            assert filecmp.cmp(image,reference,shallow=False)
            image.unlink()
        else:
            image.rename(reference)
        result['linked_bytes']=reference.stat().st_size
        dest.write_text(json.dumps(result,indent=2)+'\n')
        print(run, 'specialization CPU',sum(p[1] for p in result['passes'])/1e9,
              'first quote (wall, CPU)', result['milestones'].get('quote'), flush=True)
if __name__=='__main__':
    main()
