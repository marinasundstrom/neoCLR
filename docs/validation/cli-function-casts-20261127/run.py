from pathlib import Path
import hashlib
import json
import os
import subprocess

root = Path.cwd()
out = root / 'target/cli-function-casts-20261127'
out.mkdir(parents=True, exist_ok=True)
evidence = root / 'docs/validation/cli-function-casts-20261127'
(out / 'Consumer.rvnproj').write_text((evidence / 'Consumer.rvnproj').read_text())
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
    assert result.returncode == expected, text
    return text

run('Authoring', ['/Users/robert/.dotnet/dotnet',
    root / 'tools/metadata/NeoCLR.Metadata.Experimental.Tests/bin/Debug/net10.0/NeoCLR.Metadata.Experimental.Tests.dll',
    '--extended-function-casts', out / 'authored', core], 0)
run('Raven', ['/Users/robert/.dotnet/dotnet', driver, 'neoclr', '--project', out / 'Consumer.rvnproj'], 0)
run('DotNetCompile', ['/Users/robert/.dotnet/dotnet', driver, '--framework', 'net10.0', '--output-type', 'console', '-o', out / 'DotNet.dll', root / 'samples/metadata-forwarding/function-casts/Consumer.rvn'], 0)
run('DotNetRun', ['/Users/robert/.dotnet/dotnet', out / 'DotNet.dll'], 42)
native_core = root / 'runtime/System.Runtime/src/System.Runtime/bin/neoclr/System.Runtime.dll'
artifacts = [native_core, driver, driver.parent / 'NeoCLR.Metadata.Experimental.dll', core, seed,
             root / 'target/debug/neoclr', root / 'target/debug/neoclr-codegen', host]
cases = [('Raven', out / 'bin/neoclr/Consumer.dll', False)]
for name in ('Cast', 'Test', 'Mismatch', 'NullCast', 'NullTest', 'FailedCast'):
    for extension in ('dll', 'neox'):
        cases.append((name + '-' + extension, out / 'authored' / (name + '.' + extension), name == 'FailedCast'))
for name, app, fails in cases:
    artifacts.append(app)
    selected_core = native_core if app.suffix == '.neox' else core
    for engine in ('interpreter', 'jit'):
        command = [root / 'target/debug/neoclr', 'run', app, '--module', selected_core,
                   '--system', seed, '--object-root', selected_core, '--execution', engine]
        if engine == 'interpreter': command += ['--show-result']
        else: command += ['--jit-compiler', root / 'target/debug/neoclr-codegen', '--jit-host', host]
        text = run(name + '-' + engine, command, 1 if fails else 42)
        if fails: assert 'does not satisfy' in text or 'InvalidCast' in text or 'invalid cast' in text.lower(), text
(out / 'hashes.json').write_text(json.dumps({str(p): hashlib.sha256(p.read_bytes()).hexdigest() for p in artifacts}, indent=2) + '\n')
