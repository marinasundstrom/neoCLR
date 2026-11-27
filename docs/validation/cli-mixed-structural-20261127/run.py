from pathlib import Path
import hashlib
import json
import os
import subprocess

root = Path.cwd()
out = root / 'target/cli-mixed-structural-20261127'
out.mkdir(parents=True, exist_ok=True)
evidence = root / 'docs/validation/cli-mixed-structural-20261127'
for name in ('ImportProbe', 'SourceProbe', 'UnionProbe'):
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
    return text

provider = out / 'provider/MixedContracts.dll'
run('Provider', ['/Users/robert/.dotnet/dotnet',
    root / 'tools/metadata/NeoCLR.Metadata.Experimental.Tests/bin/Debug/net10.0/NeoCLR.Metadata.Experimental.Tests.dll',
    '--extended-mixed-structural-constraints', out / 'provider', core], 0)

for name, diagnostic in [('ImportProbe', 'Intersection bounds must be interfaces'), ('SourceProbe', 'RAV0364'), ('UnionProbe', 'RAV0103')]:
    probe = run(name, ['/Users/robert/.dotnet/dotnet', driver, 'neoclr', '--project', out / (name + '.rvnproj')], 1)
    assert diagnostic in probe
artifacts = [provider, driver, driver.parent / 'NeoCLR.Metadata.Experimental.dll', core, seed, root / 'target/debug/neoclr', root / 'target/debug/neoclr-codegen', host]
for name, app in [('Extended', provider), ('Native', out / 'provider/MixedContracts.neox')]:
    artifacts.append(app)
    for engine in ('interpreter', 'jit'):
        command = [root / 'target/debug/neoclr', 'run', app, '--module', core,
                   '--system', seed, '--object-root', core, '--execution', engine]
        if engine == 'interpreter': command += ['--show-result']
        else: command += ['--jit-compiler', root / 'target/debug/neoclr-codegen', '--jit-host', host]
        run(name + '-' + engine, command, 42)
(out / 'hashes.json').write_text(json.dumps({str(p): hashlib.sha256(p.read_bytes()).hexdigest() for p in artifacts}, indent=2) + '\n')
