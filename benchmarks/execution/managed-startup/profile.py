"""One separate diagnostic process per case and policy. Keep raw logs outside Git."""
import json
import os
from pathlib import Path
import signal
import subprocess
import time
from run import EXPECTED, POLICIES, WEB, command, parser, port_number, response, sha

HERE = Path(__file__).resolve().parent

def run_profile(args, case, policy):
    core = policy in POLICIES
    demand = policy in ('jit', 'demand')
    port = port_number()
    cmd, env = command(args,case,policy,port,diagnostic=not demand)
    if demand:
        env["NEOCLR_PUBLICATION_COUNTS"] = "1"
    artifact = args.out / f'{case}-{policy}'
    log = artifact.with_suffix('.log')
    trace = artifact.with_suffix('.nettrace')
    hook = HERE / 'counters/bin/Release/net11.0/Counters.dll'
    if core and args.counters_only:
        env['DOTNET_STARTUP_HOOKS'] = str(hook)
        log = args.out / f'counter-only-{case}-{policy}.log'
    elif core:
        cmd = ['dotnet-trace','collect','--profile','dotnet-sampled-thread-time','--providers',
               'Microsoft-Windows-DotNETRuntime:0x100003801D:5,System.Runtime:0:4:EventCounterIntervalSec=0.1',
               '--show-child-io','-o',str(trace),'--','/usr/bin/env','DOTNET_STARTUP_HOOKS='+str(hook),*cmd]
    milestones = {}
    epoch_ns = {}
    with log.open('wb',buffering=0) as writer, log.open('rb') as reader:
        start = time.monotonic()
        child = subprocess.Popen(cmd,env=env,stdout=writer,stderr=subprocess.STDOUT,start_new_session=True)
        try:
            if case in WEB:
                marker = (f'Now listening on: http://127.0.0.1:{port}' if core else f'LISTENING {port}').encode()
                pid = None
                while True:
                    line = reader.readline()
                    if line.startswith(b'DIAGNOSTIC_PID '):
                        pid = int(line.split()[1])
                    if marker in line:
                        break
                    if time.monotonic()-start > 1200 or child.poll() is not None:
                        raise RuntimeError(f'Missing listener in {log}')
                    if not line:
                        time.sleep(.005)
                epoch_ns['listener'] = time.time_ns()
                milestones['listener'] = (time.monotonic()-start,reader.tell())
                for stage in ('response','second_response'):
                    response(case,port)
                    epoch_ns[stage] = time.time_ns()
                    milestones[stage] = (time.monotonic()-start,log.stat().st_size)
                os.kill(pid if core else child.pid,signal.SIGTERM)
            status = child.wait(timeout=1200)
            if status not in ((0,) if core or case not in WEB else (-signal.SIGTERM,)):
                raise RuntimeError(f'{cmd[0]} returned {status}, see {log}')
        finally:
            if child.poll() is None:
                os.killpg(child.pid,signal.SIGKILL)
                child.wait()
    data = log.read_bytes()
    lines = data.decode().splitlines()
    if core:
        if case in EXPECTED and EXPECTED[case] and EXPECTED[case] not in lines:
            raise RuntimeError(f'Unexpected result in {log}')
        counter, = [l.split()[1:] for l in lines if l.startswith('COUNTERS ')]
        totals = dict(zip(('allocated_bytes','jit_count','jit_time_100ns','compiled_il_bytes'),map(int,counter)))
        if args.counters_only:
            return dict(counters=totals,log_sha256=sha(log))
        events = json.loads(subprocess.check_output(['dotnet', HERE / 'eventpipe/bin/Release/net11.0/Reader.dll', trace,
                *[str(ns//100 + 621355968000000000) for ns in epoch_ns.values()]]))
        if events['lost']:
            raise RuntimeError(f'Lost events in {trace}')
        hook_ticks, = [int(l.split()[2]) for l in lines if l.startswith('DIAGNOSTIC_PID ')]
        to_listener = (epoch_ns['listener']//100 + 621355968000000000 - hook_ticks)*1e-7 if epoch_ns else None
        return dict(counters=totals,events=events,stage_order=list(epoch_ns),
                    startup_hook_to_listener_s=to_listener,trace_sha256=sha(trace))
    if demand:
        if case in EXPECTED and EXPECTED[case] and EXPECTED[case] not in lines:
            raise RuntimeError(f'Unexpected diagnostic result in {log}')
        def publications(chunk):
            return sum(line.startswith(b'DEMAND_COMPILED ') for line in chunk.splitlines())
        return dict(compiled=publications(data), log_sha256=sha(log),
                    milestones={stage:dict(elapsed_s=ts, compiled=publications(data[:end]))
                                for stage,(ts,end) in milestones.items()})
    if case not in WEB:
        guest, = [json.loads(l[11:]) for l in lines if l.startswith('JIT_RESULT ')]
        if guest['guestExitCode'] or (EXPECTED[case] and EXPECTED[case] not in lines):
            raise RuntimeError(f'Unexpected diagnostic result in {log}')
    def summary(chunk):
        result = dict(phase_s={}, allocations_to_entry=None, compiled={}, requests=0,
                      wait_s=0., lower_s=0., publish_s=0., queue_s=0., reply_s=0.)
        for line in chunk.decode().splitlines():
            fields = line.split()
            if line.startswith('PHASE '):
                result['phase_s'].setdefault(fields[1],[]).append(float(fields[2]))
            if line.startswith('ALLOC '):
                result['allocations_to_entry'] = dict(calls=int(fields[1]),bytes=int(fields[2]))
            if line.startswith('JIT_COMPILE '):
                _, symbol, cpu, size = fields
                if symbol.startswith('neoclr_lazy_body_'):
                    category = 'managed'
                elif symbol.startswith('neoclr_value_'):
                    category = 'trampoline' if policy in ('lazy','closed-jit') else 'managed'
                else:
                    category = 'helper'
                group = result['compiled'].setdefault(category,dict(count=0,cpu_ns=0,bytes=0))
                group['count'] += 1
                group['cpu_ns'] += int(cpu)
                group['bytes'] += int(size)
            if line.startswith('WAIT '):
                result['requests'] += 1
                result['wait_s'] += float(fields[2])
                result['reply_s'] += float(fields[3])
            if line.startswith('QUEUE '):
                result['queue_s'] += float(fields[1])
            if line.startswith('BODY '):
                result['lower_s'] += float(fields[2])
                result['publish_s'] += float(fields[3])
        return result
    entry_ns, = [int(l.split()[1]) for l in lines if l.startswith('ENTRY_EPOCH_NS ')]
    return dict(total=summary(data), managed_entry_to_listener_s=(epoch_ns['listener']-entry_ns)*1e-9 if epoch_ns else None,milestones={stage:dict(elapsed_s=ts,**summary(data[:end]))
                for stage,(ts,end) in milestones.items()},log_sha256=sha(log))

if __name__ == '__main__':
    p = parser()
    p.add_argument('--counters-only', action='store_true',
                   help='CoreCLR control with the same startup hook and no EventPipe session')
    args = p.parse_args()
    if args.counters_only and any(policy not in POLICIES for policy in args.policies):
        p.error('--counters-only requires CoreCLR policies')
    with args.results.open('x') as out:
        for case in args.cases:
            for policy in args.policies:
                print(case,policy,flush=True)
                row = run_profile(args,case,policy)
                print(json.dumps(dict(case=case,policy=policy,**row)),file=out,flush=True)
