"""Compare the two traversal policies in one release executable (macOS)."""
import argparse
import ctypes
import filecmp
import json
import os
from pathlib import Path
import signal
import subprocess
import sys
import tempfile
import time

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
from run import EXPECTED, command, port_number, response, sha

libproc = ctypes.CDLL('/usr/lib/libproc.dylib')
# macOS proc_taskinfo contains six 64-bit counters followed by twelve int32s.
task = ctypes.create_string_buffer(96)


def rss(pid):
    size = libproc.proc_pidinfo(pid, 4, ctypes.c_uint64(0), task, len(task))
    return ctypes.c_uint64.from_buffer(task, 8).value if size == len(task) else 0


def trial(args, case, engine, visit, *, stop=False, audit=None):
    port = port_number() if case == 'http' else 0
    cmd, env = command(args, case, engine, port)
    env['READ_ONLY'] = str(int(visit))
    if stop:
        env['STOP_AFTER_VERIFY'] = '1'
    if audit:
        audit.mkdir(exist_ok=True)
        env['BOUND_OUTPUT'] = str(audit/'bound.json')
        if not stop:
            env['LINK_OUTPUT'] = str(audit)
            if case=='http':
                env['LINK_LARGE'] = '1'
    server = case == 'http' and not stop
    with tempfile.TemporaryFile() as log:
        begin = time.time_ns()
        start = time.monotonic()
        p = subprocess.Popen(cmd, stdout=log, stderr=subprocess.STDOUT, env=env)
        samples = []
        served = False
        try:
            while True:
                pid, status, usage = os.wait4(p.pid, os.WNOHANG)
                if pid:
                    p.returncode = os.waitstatus_to_exitcode(status)
                    break
                elapsed = time.monotonic()-start
                if elapsed > 1200:
                    raise RuntimeError(f'timeout: {case}, {engine}')
                value = rss(p.pid)
                if value:
                    samples.append((time.time_ns(), value))
                if server and not served:
                    size = os.fstat(log.fileno()).st_size
                    tail = os.pread(log.fileno(), min(size,4096), max(0,size-4096))
                    if f'LISTENING {port}'.encode() in tail:
                        response('http', port)
                        served = True
                        p.terminate()
                time.sleep(.002 if elapsed < 20 else .02)
        finally:
            if p.returncode is None:
                p.kill()
                p.wait()
        log.seek(0)
        lines = log.read().decode().splitlines()
    phases = {}
    diagnostics = []
    entry = None
    opened = {}
    for line in lines:
        fields = line.split()
        if line.startswith('VSTART '):
            opened[fields[1]] = int(fields[2])
        elif line.startswith('VEND '):
            name = fields[1]
            end, cpu, calls, size, visits, clones = map(int, fields[2:])
            since = opened.pop(name)
            peak = max((v for t,v in samples if since<=t<=end), default=0)
            row = phases.setdefault(name, [0]*6)
            for i,n in enumerate([cpu,calls,size,visits,clones]):
                row[i] += n
            row[5] = max(row[5],peak)
        elif line.startswith('MEASURE_ENTRY '):
            epoch,cpu,calls,size = map(int,fields[1:])
            entry = dict(elapsed_ns=epoch-begin, cpu_ns=cpu, calls=calls, requested_bytes=size)
        elif not line.startswith(('VERIFY_COUNTS ', 'LINK_PHASE ', 'LISTENING ', 'VERIFIED_BOUNDARY')):
            diagnostics.append(line)
    assert not opened and set(phases)=={'access','references'}, (p.returncode,lines[-10:])
    if server:
        assert served and p.returncode in (0,-signal.SIGTERM), lines[-12:]
    else:
        assert p.returncode==0, lines[-12:]
        assert ('VERIFIED_BOUNDARY' in lines) == stop
        expected = [] if stop else EXPECTED[case].splitlines()
        assert [x for x in diagnostics if not x.startswith('warning:')] == expected, diagnostics
    assert (entry is None)==stop
    assert all(v[-1]>0 for v in phases.values()), 'missed phase RSS window'
    return dict(case=case, engine=engine, policy='visit' if visit else 'clone',
                phases=phases, managed_entry=entry, peak_rss_bytes=usage.ru_maxrss,
                process_cpu_s=usage.ru_utime+usage.ru_stime, served=served, diagnostics=diagnostics)


def main(args):
    with args.results.open('a') as out, tempfile.TemporaryDirectory() as work:
        def save(row):
            out.write(json.dumps(row)+'\n')
            out.flush()
        for case in args.cases:
            stop = case=='http'
            for e in ('eager','lazy'):
                for policy in (False,True):
                    trial(args,case,e,policy,stop=stop)
            for i in range(args.repeats):
                for e in (('eager','lazy') if i%2==0 else ('lazy','eager')):
                    for policy in ((False,True) if (i+(e=='lazy'))%2==0 else (True,False)):
                        save(dict(round=i+1,**trial(args,case,e,policy,stop=stop)))
                print(case, 'round',i+1,flush=True)
            for e in ('eager','lazy'):
                dirs=[Path(work)/name for name in ('clone','visit')]
                rows=[trial(args,case,e,v,stop=stop,audit=dirs[int(v)]) for v in (False,True)]
                assert rows[0]['diagnostics']==rows[1]['diagnostics']
                hashes={}
                for file in (['bound.json'] if stop else ['bound.json','module.neox','report.json']):
                    assert filecmp.cmp(dirs[0]/file,dirs[1]/file,shallow=False), (e,case,file)
                    hashes[file]=sha(dirs[0]/file)
                save(dict(audit=case, engine=e, hashes=hashes, diagnostics=rows[0]['diagnostics']))


if __name__=='__main__':
    p=argparse.ArgumentParser(description=__doc__)
    for key in ('out','sdk','codegen','host','results'):
        p.add_argument('--'+key,type=Path,required=True)
    p.add_argument('--cases',nargs='+',choices=['entry','reflection','http'],required=True)
    p.add_argument('--repeats',type=int,default=4)
    main(p.parse_args())
