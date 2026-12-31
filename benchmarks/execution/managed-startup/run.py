"""Fresh-process startup benchmarks on macOS, with private loopback HTTP listeners."""
import argparse
import hashlib
import http.client
import json
import os
from pathlib import Path
import platform
import shutil
import signal
import socket
import subprocess
import tempfile
import time
from build import CASES

POLICIES = {
    'default': {}, 'no-r2r': {'DOTNET_ReadyToRun': '0'},
    'no-tier': {'DOTNET_TieredCompilation': '0'},
    'quick': {'DOTNET_TieredCompilation': '1', 'DOTNET_TC_QuickJit': '1',
              'DOTNET_TC_QuickJitForLoops': '1'},
    'no-quick': {'DOTNET_TieredCompilation': '1', 'DOTNET_TC_QuickJit': '0'},
}
EXPECTED = dict(entry='', hello='Hello, World!', collections='8128', reflection='Weight', di='Hello from DI')
WEB = ('http', 'database')

def sha(path):
    return hashlib.sha256(Path(path).read_bytes()).hexdigest()

def port_number():
    with socket.socket() as sock:
        sock.bind(('127.0.0.1', 0))
        return sock.getsockname()[1]

def command(args, name, policy, port, diagnostic=False):
    # Discard inherited runtime knobs. Both comparisons use framework defaults
    # except for the explicit overrides recorded with the results.
    env = {k:v for k,v in os.environ.items() if not k.upper().startswith(('DOTNET_', 'COMPLUS_', 'NEOCLR_','ASPNETCORE_'))}
    case = args.out / name
    if policy in POLICIES:
        dll = case / 'core'
        if name not in ('entry', 'hello'):
            dll = dll / 'bin/Release/net11.0'
        env.update(POLICIES[policy])
        env['ASPNETCORE_URLS'] = f'http://127.0.0.1:{port}'
        return [shutil.which('dotnet'), str(dll / (name + '.dll'))], env
    lib = args.sdk / 'lib'
    modules = ['System.Runtime']
    if name in ('di', *WEB):
        modules += ['Neo.DependencyInjection.Abstractions', 'Neo.DependencyInjection']
    if name in WEB:
        modules += ['System.Data','System.Networking','System.Web','Neo.Configuration.Abstractions',
                    'Neo.Configuration','Neo.Configuration.Json','Neo.Configuration.Toml',
                    'Neo.Configuration.EnvironmentVariables','Neo.Options.Abstractions','Neo.Options',
                    'Neo.Options.Configuration','Neo.Logging.Abstractions','Neo.Logging',
                    'Neo.Logging.Configuration','Neo.Localization.Abstractions','Neo.Localization','Neo.Web']
    if name == 'database':
        modules += ['System.Data.PostgreSql', 'Neo.Units']
    cmd = [str(args.codegen), '--jit-managed' if diagnostic else '--jit-run', '--closed-world',
           str(case / 'bin/neoclr' / (name + '.dll')), '@entry', str(args.host),
           '--system',str(lib / 'System.runtime.neox'),'--object-root',str(lib/'System.Runtime.dll')]
    for module in modules:
        cmd.extend(['--module', str(lib / (module + '.dll'))])
    cmd.extend(('--compile-system --bind-user-fault --bind-stack-trace --reference-arena --native-gc '
                '--bind-console-read-byte --bind-console-write-line --bind-console-stream-output '
                '--bind-int32-to-string --bind-utf8-text --native-stack-budget --bind-integer-text '
                '--bind-character-text --bind-system-culture --bind-environment-platform --bind-time-zone-rules '
                '--bind-cryptography --bind-tls --bind-task-queue --bind-scheduler --bind-timers '
                '--bind-socket-listener --bind-socket-accept --bind-socket-transfer --bind-socket-client '
                '--bind-runtime-async --bind-file-watch --bind-paths --bind-file-input --bind-file-output').split())
    if policy in ('demand', 'jit'):
        cmd.append("--jit-demand")
    if name in WEB:
        if policy not in ('demand', 'jit'):
            cmd.extend(['--reflection-roots', str(case/'bin/neoclr'/(name+'.reflection.json'))])
        cmd.extend(['--jit-entry-argument', str(port)])
    if policy in ('closed-jit', 'lazy'):
        env['NEOCLR_JIT_LAZY'] = '1'
    return cmd, env

def response(name, port):
    client = http.client.HTTPConnection('127.0.0.1', port, timeout=120)
    try:
        if name == 'http':
            client.request('GET', '/hello/Ada')
            expected = b'Hello, Ada!'
        else:
            client.request('POST', '/quote', 'country=SE&weight=2.5',
                           {'Content-Type':'application/x-www-form-urlencoded'})
            expected = b'120.00 SEK'
        reply = client.getresponse()
        body = reply.read()
        if reply.status != 200 or body != expected:
            raise ValueError((reply.status,body[:200]))
    finally:
        client.close()

def process_sample(pid):
    fields = subprocess.check_output(['ps','-p',str(pid),'-o','time=,rss='], text=True).split()
    seconds = 0.
    for field in fields[0].split(':'):
        seconds = 60 * seconds + float(field)
    return dict(cpu_s=seconds,rss_bytes=int(fields[1])*1024)

def run_one(args, name, policy, diagnostic=False):
    port = port_number()
    cmd, env = command(args, name, policy, port, diagnostic)
    with tempfile.TemporaryFile() as log:
        start = time.monotonic()
        p = subprocess.Popen(cmd, stdout=log, stderr=subprocess.STDOUT, env=env)
        marks = {}
        try:
            if name in WEB:
                marker = f'LISTENING {port}' if policy in ('closed-jit','jit','lazy','demand') else f'Now listening on: http://127.0.0.1:{port}'
                while marker.encode() not in os.pread(log.fileno(), min(os.fstat(log.fileno()).st_size, 65536), 0):
                    if p.poll() is not None or time.monotonic()-start > 1200:
                        raise RuntimeError(os.pread(log.fileno(), 5000, 0).decode())
                    time.sleep(.005)
                marks['listener_s'] = time.monotonic()-start
                marks['listener_process'] = process_sample(p.pid)
                for milestone in ['response_s','second_response_s']:
                    response(name,port)
                    marks[milestone] = time.monotonic()-start
                    marks[milestone.removesuffix("_s")+"_process"] = process_sample(p.pid)
                p.terminate()
            pid, status, usage = os.wait4(p.pid,0)
            p.returncode = os.waitstatus_to_exitcode(status)
            elapsed = time.monotonic()-start
            log.seek(0)
            lines = log.read().decode().splitlines()
            if name not in WEB and (p.returncode != 0 or [l for l in lines if not l.startswith(('JIT_RESULT ', 'warning: DAM2004:'))] != EXPECTED[name].splitlines()):
                raise ValueError((p.returncode,lines[:10]))
            if name in WEB and p.returncode not in (0,-signal.SIGTERM):
                raise ValueError((p.returncode,lines[-5:]))
            result = dict(elapsed_s=elapsed,user_s=usage.ru_utime,system_s=usage.ru_stime,
                          peak_rss_bytes=usage.ru_maxrss,**marks)
            if diagnostic and name not in WEB:
                profile, = [l[11:] for l in lines if l.startswith('JIT_RESULT ')]
                result['jit'] = json.loads(profile)
            return result
        finally:
            if p.poll() is None:
                p.kill()
                p.wait()

def parser():
    p = argparse.ArgumentParser(description=__doc__)
    for key in ('out','sdk','codegen','host','results'):
        p.add_argument('--'+key,type=Path,required=True)
    p.add_argument('--cases',nargs='+',choices=CASES,default=CASES)
    p.add_argument('--policies',nargs='+',choices=[*POLICIES,'jit','closed-jit','lazy','demand'],default=[*POLICIES,'jit','closed-jit'])
    p.add_argument('--rounds',type=int,default=2)
    return p

if __name__ == '__main__':
    args = parser().parse_args()
    if platform.system() != 'Darwin':
        raise SystemExit('RSS units and process accounting are qualified on macOS')
    with args.results.open('x') as out:
        for name in args.cases:
            for n in range(args.rounds+1):
                for policy in (args.policies if n % 2 == 0 else reversed(args.policies)):
                    row = dict(case=name, policy=policy, round=n, warmup=n==0)
                    print(row,flush=True)
                    row.update(run_one(args,name,policy))
                    print(json.dumps(row),file=out,flush=True)
