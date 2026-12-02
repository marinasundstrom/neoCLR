from pathlib import Path
import hashlib
import json
import os
import shutil
import subprocess

root = Path.cwd()
evidence = root / 'samples/metadata-forwarding/imported-explicit-properties'
out = root / 'target/cli-imported-explicit-properties-20261202'
out.mkdir(parents=True, exist_ok=True)
driver = root.parent / 'Raven/src/Raven.Compiler/bin/Debug/net10.0/rvnc.dll'
dotnet = '/Users/robert/.dotnet/dotnet'
env = dict(os.environ, DOTNET_ROOT='/Users/robert/.dotnet')
for ext in ('dll', 'pdb'):
    shutil.copy2(root / f'tools/metadata/NeoCLR.Metadata.Experimental/bin/Debug/net10.0/NeoCLR.Metadata.Experimental.{ext}', driver.parent)
results = []
artifacts = [driver, driver.parent / 'NeoCLR.Metadata.Experimental.dll']
def run(name, args):
    p = subprocess.run([str(x) for x in args], capture_output=True, text=True, env=env)
    (out / (name + '.log')).write_text((p.stdout + p.stderr).rstrip() + '\n')
    results.append(dict(name=name, command=[str(x) for x in args], exitCode=p.returncode))
    (out / 'results.json').write_text(json.dumps(results, indent=2) + '\n')
    print(name, p.returncode, flush=True)
    return p.returncode


template = (root / 'docs/validation/cli-function-unions-20261127/Consumer.rvnproj').read_text()
old_source = str(root / 'samples/metadata-forwarding/function-unions/Consumer.rvn')
for fmt in ('Native', 'ExtendedCli'):
    provider = None
    for name in ('Provider', 'Consumer'):
        folder = out / (fmt + name)
        folder.mkdir(exist_ok=True)
        source = evidence / (name + '.rvn')
        artifacts.append(source)
        project = folder / (name + '.rvnproj')
        text = template.replace(old_source, str(source)).replace('>ExtendedCli<', '>' + fmt + '<').replace('<AssemblyName>Consumer</AssemblyName>', '<AssemblyName>' + name + '</AssemblyName>')
        if name == 'Provider':
            text = text.replace('<OutputType>Exe</OutputType>', '<OutputType>Library</OutputType>')
        else:
            text = text.replace('</ItemGroup>', '<Reference Include="Provider"><HintPath>' + str(provider) + '</HintPath></Reference></ItemGroup>')
        project.write_text(text)
        status = run(fmt + name, [dotnet, driver, 'neoclr', '--project', project])
        assert status == 0
        app = folder / 'bin/neoclr' / (name + '.dll')
        artifacts.append(app)
        if name == 'Provider':
            provider = app
            continue
        if fmt == 'ExtendedCli':
            assert run('InspectProperties', [dotnet, root / 'tools/metadata/NeoCLR.Metadata.Experimental.Tests/bin/Debug/net10.0/NeoCLR.Metadata.Experimental.Tests.dll', '--inspect-imported-explicit-properties', app]) == 0
        core = root / ('runtime/System.Runtime/src/System.Runtime/bin/neoclr/System.Runtime.dll' if fmt == 'Native' else 'target/cli-method-bounds-20261121/full-core/bin/neoclr/System.Runtime.dll')
        seed = root / 'target/cli-full-core-qualification-20261126/Seed.neoil'
        host = root / 'target/structural-value-20261114/staging-final/bundle/bin/neoclr-jit-host.dylib'
        artifacts += [core, seed, host, root / 'target/debug/neoclr', root / 'target/debug/neoclr-codegen']
        for engine in ('interpreter', 'jit'):
            args = [root / 'target/debug/neoclr', 'run', app, '--module', provider, '--module', core, '--system', seed, '--object-root', core, '--execution', engine]
            if engine == 'jit':
                args += ['--jit-compiler', root / 'target/debug/neoclr-codegen', '--jit-host', host]
            else:
                args += ['--show-result']
            assert run(fmt + '-' + engine, args) == 42
dotnet_folder = out / 'DotNet'
dotnet_folder.mkdir(exist_ok=True)
dotnet_provider = dotnet_folder / 'Provider.dll'
dotnet_consumer = dotnet_folder / 'Consumer.dll'
assert run('DotNetProvider', [dotnet, driver, '--framework', 'net10.0', '--output-type', 'classlib', '-o', dotnet_provider, evidence / 'Provider.rvn']) == 0
assert run('DotNetConsumer', [dotnet, driver, '--framework', 'net10.0', '--output-type', 'console', '--refs', dotnet_provider, '-o', dotnet_consumer, evidence / 'Consumer.rvn']) == 0
shutil.copy2(root.parent / 'Raven/src/Raven.Core/bin/Debug/net10.0/Raven.Core.dll', dotnet_folder)
assert run('DotNet-run', [dotnet, dotnet_consumer]) == 42
artifacts += [dotnet_provider, dotnet_consumer, dotnet_folder / 'Raven.Core.dll']
(out / 'hashes.json').write_text(json.dumps({str(p): hashlib.sha256(p.read_bytes()).hexdigest() for p in artifacts}, indent=2) + '\n')
