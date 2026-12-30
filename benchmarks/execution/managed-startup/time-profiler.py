"""Record a separate native CoreCLR profile, from process launch through both requests."""
import importlib.util
import json
import os
import signal
import subprocess
import time
from pathlib import Path
from run import command, parser, port_number, response

module = Path(__file__).with_name('native-samples.py')
spec = importlib.util.spec_from_file_location('native_samples',module)
samples = importlib.util.module_from_spec(spec)
spec.loader.exec_module(samples)

def profile(args, policy):
    port = port_number()
    cmd, env = command(args,'database',policy,port)
    name = 'native-database-'+policy
    trace = args.out / (name+'.trace')
    xml = args.out / (name+'.xml')
    log = args.out / (name+'.stdout')
    args_record = ['xcrun','xctrace','record','--template','Time Profiler','--time-limit','20s',
                   '--output',str(trace),'--target-stdout',str(log),'--env','ASPNETCORE_URLS='+env['ASPNETCORE_URLS']]
    if policy == 'no-r2r':
        args_record.extend(['--env','DOTNET_ReadyToRun=0'])
    with subprocess.Popen([*args_record,'--launch','--',*cmd],env=env) as recorder:
        limit = time.monotonic()+60
        while not log.exists() or f'127.0.0.1:{port}' not in log.read_text():
            if recorder.poll() is not None or time.monotonic()>limit:
                raise RuntimeError('No private profiler listener')
            time.sleep(.02)
        pid, = subprocess.check_output(['lsof','-nP','-t',f'-iTCP:{port}','-sTCP:LISTEN'],text=True).split()
        try:
            response('database',port)
            response('database',port)
        finally:
            os.kill(int(pid),signal.SIGTERM)
        if recorder.wait(timeout=120):
            raise RuntimeError('Native recording failed')
    subprocess.run(['xcrun','xctrace','export','--input',trace,'--xpath',
                    '/trace-toc/run/data/table[@schema="time-profile"]','--output',xml],check=True)
    return samples.summarize(xml,'dotnet')

if __name__ == '__main__':
    args = parser().parse_args()
    with args.results.open('x') as out:
        for policy in ('default','no-r2r'):
            print(json.dumps(dict(policy=policy,**profile(args,policy))),file=out,flush=True)
