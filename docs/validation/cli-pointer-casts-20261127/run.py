from pathlib import Path
import hashlib
import json
import os
import subprocess

root = Path.cwd()
out = root / 'target/cli-pointer-casts-20261127'
out.mkdir(parents=True, exist_ok=True)
evidence = root / 'docs/validation/cli-pointer-casts-20261127'
for name in ('Consumer', 'Library'):
    (out / (name + '.rvnproj')).write_text((evidence / (name + '.rvnproj')).read_text())
driver = root.parent / 'Raven/src/Raven.Compiler/bin/Debug/net10.0/rvnc.dll'
core = root / 'target/cli-method-bounds-20261121/full-core/bin/neoclr/System.Runtime.dll'
seed = root / 'target/cli-full-core-qualification-20261126/Seed.neoil'
host = root / 'target/structural-value-20261114/staging-final/bundle/bin/neoclr-jit-host.dylib'
env = dict(os.environ, DOTNET_ROOT='/Users/robert/.dotnet')
results = []

def run(name, command, expected):
    result = subprocess.run([str(x) for x in command], capture_output=True, text=True, env=env)
    text = (result.stdout + result.stderr).rstrip()
    (out / (name + '.log')).write_text(text + '\n' if text else '')
    results.append(dict(name=name, command=[str(x) for x in command], exitCode=result.returncode))
    (out / 'results.json').write_text(json.dumps(results, indent=2) + '\n')
    print(name, result.returncode, flush=True)
    assert result.returncode == expected, result.stdout + result.stderr

dotnet_app = out / 'DotNetConsumer.dll'
run('DotNetCompile', ['/Users/robert/.dotnet/dotnet', driver, '--framework', 'net10.0',
    '--unsafe', '--output-type', 'console', '-o', dotnet_app,
    root / 'samples/metadata-forwarding/pointer-casts/Consumer.rvn'], 0)
run('DotNetExecution', ['/Users/robert/.dotnet/dotnet', dotnet_app], 42)

for name in ('Consumer', 'Library'):
    run(name, ['/Users/robert/.dotnet/dotnet', driver, 'neoclr', '--project', out / (name + '.rvnproj')], 0)
artifacts = [out / 'bin/neoclr/RavenPointerCasts.dll', dotnet_app, driver, core, seed, root / 'target/debug/neoclr', root / 'target/debug/neoclr-codegen', host]
for name in ('Consumer',):
    app = out / ('bin/neoclr/' + name + '.dll')
    artifacts.append(app)
    for engine in ('interpreter', 'jit'):
        command = [root / 'target/debug/neoclr', 'run', app, '--module', core,
                   '--system', seed, '--object-root', core, '--execution', engine]
        if engine == 'interpreter': command += ['--show-result']
        else: command += ['--jit-compiler', root / 'target/debug/neoclr-codegen', '--jit-host', host]
        run(name + '-' + engine, command, 42)
(out / 'hashes.json').write_text(json.dumps({str(p): hashlib.sha256(p.read_bytes()).hexdigest() for p in artifacts}, indent=2) + '\n')
