from pathlib import Path
import hashlib
import json
import os
import subprocess

root = Path.cwd()
out = root / 'target/cli-generic-abstract-base-20261127'
out.mkdir(parents=True, exist_ok=True)
evidence = root / 'docs/validation/cli-generic-abstract-base-20261127'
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
    (out / 'authored-results.json').write_text(json.dumps(results, indent=2) + '\n')
    print(name, result.returncode, flush=True)
    assert result.returncode == expected, result.stdout + result.stderr

app = out / 'authored/Consumer.dll'
provider = out / 'authored/Provider.dll'
for engine in ('interpreter', 'jit'):
    command = [root / 'target/debug/neoclr', 'run', app, '--module', core, '--module', provider,
               '--system', seed, '--object-root', core, '--execution', engine]
    if engine == 'interpreter':
        command += ['--show-result']
    else:
        command += ['--jit-compiler', root / 'target/debug/neoclr-codegen', '--jit-host', host]
    run('authored-' + engine, command, 42)
    command[2] = out / 'authored/Null.dll'
    run('authored-null-' + engine, command, 1)
    assert 'NullReference' in (out / ('authored-null-' + engine + '.log')).read_text()
artifacts = [root / 'tools/metadata/NeoCLR.Metadata.Experimental/bin/Debug/net10.0/NeoCLR.Metadata.Experimental.dll', driver, core, seed, app, provider, out / 'authored/Null.dll', root / 'target/debug/neoclr', root / 'target/debug/neoclr-codegen', host]
(out / 'authored-hashes.json').write_text(json.dumps({str(p): hashlib.sha256(p.read_bytes()).hexdigest() for p in artifacts}, indent=2) + '\n')
