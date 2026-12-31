"""Serial framework-fact trials. Saves logs and results in a new private directory."""
import argparse
from concurrent.futures import ThreadPoolExecutor
import hashlib
import http.client
import json
from pathlib import Path
import importlib.util
import socket
import subprocess
import sys
import threading
import time

from fixtures import make
sys.path.insert(0,str(Path(__file__).resolve().parents[1]))
from run import command

p=argparse.ArgumentParser(description=__doc__)
for name in ('out','sdk','codegen','host','work'):
    p.add_argument('--'+name, type=Path, required=True)
args=p.parse_args()
args.work.mkdir(mode=0o700)
cache=args.work/'cache'
cache.mkdir(mode=0o700)
suite=args.out
sdk=args.sdk
make(suite,sdk,args.work)
previous = Path(__file__).resolve().parents[1] / 'forwarding-descriptors'
spec = importlib.util.spec_from_file_location('invalid_fixtures', previous / 'invalid.py')
invalid = importlib.util.module_from_spec(spec)
spec.loader.exec_module(invalid)
invalid.make(suite, args.work)
expected_failures = json.loads((previous / 'entry-audit-results.json').read_text())['load_failures']
results=[]

def run(case,mode,alloc=False,bad=False,overrides=None,concurrent_first=False):
    args.out = suite if case in ('base','dependency') else args.work/case
    args.sdk = args.work/'sdk' if case=='dependency' else sdk
    with socket.socket() as reserve:
        reserve.bind(('127.0.0.1',0))
        port=reserve.getsockname()[1]
    cmd,env=command(args,'http','lazy',port)
    if not results:
        fingerprints = {Path(path).name: hashlib.sha256(Path(path).read_bytes()).hexdigest()
                        for path in cmd if Path(path).is_file()}
        (args.work/'fingerprints.json').write_text(json.dumps(fingerprints,indent=2))
    env.update(NEOCLR_DEMAND_ASYNC_ENTRY='1',NEOCLR_FLOW_TRIAL='direct' if mode=='direct' else str(cache))
    if alloc: env['NEOCLR_FLOW_ALLOC']='1'
    if overrides: env.update(overrides)
    lines=[]
    stages={}
    ready=threading.Event()
    start=time.monotonic()
    child=subprocess.Popen(cmd,env=env,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)
    def read():
        for line in child.stdout:
            lines.append(line.rstrip())
            if line.strip() in ('STARTING','ROUTES READY',f'LISTENING {port}'):
                stages[line.split()[0]]=time.monotonic()-start
                if line.startswith('LISTENING'): ready.set()
        ready.set()
    reader=threading.Thread(target=read)
    reader.start()
    try:
        if not ready.wait(75): raise RuntimeError('listener timeout')
        if bad:
            assert child.wait(10)==1 and not stages and not any(l.startswith('ENTRY_PUBLISHED') for l in lines)
        else:
            assert 'LISTENING' in stages,lines[-10:]
            expected={'body':'19','binding':'42'}.get(case,'17')
            for path,body,label in [('/hello/Ada','Hello, Ada!','first_response'),('/hello/Lin','Hello, other!','other'),('/unvisited',expected,'edit_response')]:
                def request():
                    c=http.client.HTTPConnection('127.0.0.1',port,timeout=30)
                    try:
                        c.request('GET',path)
                        response=c.getresponse()
                        actual=response.read()
                        assert (response.status,actual)==(200,body.encode()),(response.status,actual)
                    finally: c.close()
                if concurrent_first and label=='first_response':
                    with ThreadPoolExecutor(max_workers=4) as clients:
                        futures=[clients.submit(request) for _ in range(4)]
                        for future in futures: future.result()
                    assert not any(' ChooseLast ' in l or ' Forward [Int32]' in l for l in lines)
                else:
                    request()
                stages[label]=time.monotonic()-start
    finally:
        if child.poll() is None:child.terminate()
        child.wait(10);reader.join()
        (args.work/f'{len(results):02}-{case}-{mode}.log').write_text('\n'.join(lines)+'\n')
    record=dict(case=case,mode=mode,alloc=alloc,stages=stages)
    for line in lines:
        words=line.split()
        if line.startswith('FLOW_COST'):record.setdefault('cost',{})[words[1]]=list(map(int,words[2:]))
        if line.startswith('FLOW_WITNESS'):record['witness']=list(map(int,words[1:]))
        if line.startswith('FLOW_ELIGIBLE'):record['eligible_analysis']=list(map(int,words[1:]))
        if line.startswith('FLOW_FACTS'):record['facts']=words[1:]
        if line.startswith('FLOW_CONSTRUCTORS'):record['constructors']=words[1:]
        if line.startswith('FLOW_REPORT'):record['report']=words[1]
        if line.startswith('neoclr-codegen:'):record['error']=line
    print(case,mode,record.get('facts',record.get('error')),flush=True)
    results.append(record)
    (args.work/'runs.json').write_text(json.dumps(results,indent=2))
    return record

def qualify():
    for case in ['base','body','constructor','binding','shifted','dependency']:
        direct=run(case,'direct')
        if case=='base':
            build=run(case,'build')
            assert build['facts'][0]=='absent'
            original=(cache/'facts').read_bytes()
        replay=run(case,'reuse')
        assert direct['report']==replay['report']
        assert replay['facts'][0]==('incompatible' if case=='dependency' else 'compatible')
        if case!='dependency':
            assert replay['facts'][1:4]==['7','35','0']
            assert (cache/'facts').read_bytes()==original
        else:
            assert (cache/'facts').read_bytes()!=original
            (cache/'facts').write_bytes(original)

    for case in ['typed-error','competing-errors']:
        assert run(case,'direct',bad=True)['error']==run(case,'reuse',bad=True)['error']
    for case, expected in expected_failures.items():
        for mode in ('direct','reuse'):
            assert run(case,mode,bad=True)['error']==expected['error']

    # An inaccessible artifact must never mask a guest diagnostic or overwrite a symlink.
    file=cache/'facts'
    file.unlink()
    external=args.work/'protected'
    external.write_bytes(b'prior')
    file.symlink_to(external)
    assert run('typed-error','unavailable',bad=True)['error']==next(r['error'] for r in results if r['case']=='typed-error')
    assert run('base','unavailable')['facts'][0]=='unavailable'
    assert file.is_symlink() and external.read_bytes()==b'prior'
    file.unlink()
    file.touch(mode=0o600)
    file.write_bytes(original)

    data=bytearray(original)
    data[80+68]^=1
    data[-32:]=hashlib.sha256(data[:-32]).digest()
    file.write_bytes(data)
    assert run('base','bad-report')['facts'][3]=='1' and file.read_bytes()==original
    for field in ('truncated','checksum','runtime','verifier','executable'):
        data=bytearray(original)
        if field=='truncated':data=data[:19]
        elif field=='checksum':data[-1]^=1
        else:
            data[{'runtime':8,'verifier':12,'executable':48}[field]]^=1
            data[-32:]=hashlib.sha256(data[:-32]).digest()
        (cache/'facts').write_bytes(data)
        trial=run('base',field)
        assert trial['facts'][0] in ('invalid','incompatible') and (cache/'facts').read_bytes()==original

    for trial in range(2):
        for mode in (('direct','reuse') if trial==0 else ('reuse','direct')):
            run('base',mode)
    (cache/'facts').unlink()
    for mode in ('direct','build','reuse'):
        run('base',mode,alloc=True)


if __name__ == "__main__":
    qualify()
