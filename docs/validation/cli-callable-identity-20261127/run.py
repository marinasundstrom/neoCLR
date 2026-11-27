from pathlib import Path
import hashlib
import json
import os
import subprocess

root = Path.cwd()
out = root / 'target/cli-callable-identity-20261127/verified'
out.mkdir(parents=True, exist_ok=True)
evidence = root / 'docs/validation/cli-callable-identity-20261127'
driver = root.parent / 'Raven/src/Raven.Compiler/bin/Debug/net10.0/rvnc.dll'
core = root / 'target/cli-method-bounds-20261121/full-core/bin/neoclr/System.Runtime.dll'
native_core = root / 'runtime/System.Runtime/src/System.Runtime/bin/neoclr/System.Runtime.dll'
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

cases = [('Runtime', root / 'runtime/codegen/tests/fixtures/callable-identity/Identity.neoil', core)]
for mode, selected_core in [('Native', native_core), ('ExtendedCli', core)]:
    directory = out / mode
    directory.mkdir(exist_ok=True)
    project = directory / 'Consumer.rvnproj'
    project.write_text((evidence / (mode + '.rvnproj')).read_text())
    run(mode + '-compile', ['/Users/robert/.dotnet/dotnet', driver, 'neoclr', '--project', project], 0)
    cases.append((mode, directory / 'bin/neoclr/Consumer.dll', selected_core))
run('DotNetCompile', ['/Users/robert/.dotnet/dotnet', driver, '--framework', 'net10.0', '--output-type', 'console', '-o', out / 'DotNet.dll', root / 'samples/metadata-forwarding/callable-identity/Consumer.rvn'], 0)
run('DotNetRun', ['/Users/robert/.dotnet/dotnet', out / 'DotNet.dll'], 42)
run('DotNetValueEqualityCompile', ['/Users/robert/.dotnet/dotnet', driver, '--framework', 'net10.0', '--output-type', 'console', '-o', out / 'ValueEquality.dll', evidence / 'ValueEquality.rvn'], 0)
run('DotNetValueEqualityRun', ['/Users/robert/.dotnet/dotnet', out / 'ValueEquality.dll'], 42)
artifacts = [driver, driver.parent / 'NeoCLR.Metadata.Experimental.dll', core, native_core,
             seed, root / 'target/debug/neoclr', root / 'target/debug/neoclr-codegen', host]
for name, app, selected_core in cases:
    artifacts.append(app)
    for engine in ('interpreter', 'jit'):
        command = [root / 'target/debug/neoclr', 'run', app, '--module', selected_core,
                   '--system', seed, '--object-root', selected_core, '--execution', engine]
        if engine == 'interpreter': command += ['--show-result']
        else: command += ['--jit-compiler', root / 'target/debug/neoclr-codegen', '--jit-host', host]
        run(name + '-' + engine, command, 42)
(out / 'hashes.json').write_text(json.dumps({str(p): hashlib.sha256(p.read_bytes()).hexdigest() for p in artifacts}, indent=2) + '\n')
