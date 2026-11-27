from pathlib import Path
import hashlib
import json
import os
import re
import subprocess

root = Path.cwd()
evidence = root / 'docs/validation/cli-operation-audit-20261127'
out = root / 'target/cli-operation-audit-20261127'
out.mkdir(parents=True, exist_ok=True)
native_path = root / 'tools/metadata/NeoCLR.Metadata.Experimental/Model/NativeAssemblyWriter.cs'
extended_path = root / 'tools/metadata/NeoCLR.Metadata.Experimental/Model/ExtendedCliWriter.cs'
native = native_path.read_text()
native = native[native.index('object Instruction('):native.index('IEnumerable<object> NativeInstructions')]
operations = set()
for line in native.splitlines():
    if '=>' in line and line.lstrip().startswith('"'):
        operations.update(re.findall(r'"([\w.]+)"', line.split('=>')[0].split(' when ')[0]))
cases = set(re.findall(r'case "([\w.]+)"', extended_path.read_text()))
(out / 'inventory.json').write_text(json.dumps(dict(nativeOperationCount=len(operations),
    missingDirectExtendedCases=sorted(operations-cases)), indent=2) + '\n')
driver = root.parent / 'Raven/src/Raven.Compiler/bin/Debug/net10.0/rvnc.dll'
core = root / 'target/cli-method-bounds-20261121/full-core/bin/neoclr/System.Runtime.dll'
native_core = root / 'runtime/System.Runtime/src/System.Runtime/bin/neoclr/System.Runtime.dll'
seed = root / 'target/cli-full-core-qualification-20261126/Seed.neoil'
host = root / 'target/structural-value-20261114/staging-final/bundle/bin/neoclr-jit-host.dylib'
results = []
def run(name, command, expected):
    command = [str(x) for x in command]
    result = subprocess.run(command, capture_output=True, text=True,
                            env=dict(os.environ, DOTNET_ROOT='/Users/robert/.dotnet'))
    output = result.stdout + result.stderr
    (out / (name + '.log')).write_text(output.rstrip() + ('\n' if output else ''))
    results.append(dict(name=name, command=command, exitCode=result.returncode))
    (out / 'results.json').write_text(json.dumps(results, indent=2) + '\n')
    print(name, result.returncode, flush=True)
    assert result.returncode == expected, output
    return output
for mode in ('Native', 'ExtendedCli'):
    folder = out / mode
    folder.mkdir(exist_ok=True)
    project = folder / 'Checked.rvnproj'
    project_text = (evidence / 'Checked.rvnproj').read_text().replace('ExtendedCli', mode)
    if mode == 'Native': project_text = project_text.replace(str(core), str(native_core))
    project.write_text(project_text)
    log = run(mode, ['/Users/robert/.dotnet/dotnet', driver, 'neoclr', '--project', project], 0 if mode == 'Native' else 1)
    if mode == 'ExtendedCli':
        assert 'add.checked' in log and 'NEOMETA003' in log
app = out / 'Native/bin/neoclr/CheckedProbe.dll'
for engine in ('interpreter', 'jit'):
    command = [root / 'target/debug/neoclr', 'run', app, '--module', native_core,
               '--system', seed, '--object-root', native_core, '--execution', engine]
    if engine == 'interpreter': command += ['--show-result']
    else: command += ['--jit-compiler', root / 'target/debug/neoclr-codegen', '--jit-host', host]
    run(engine, command, 42)
artifacts = [native_path, extended_path, driver, core, native_core, seed, host, app,
             root / 'target/debug/neoclr', root / 'target/debug/neoclr-codegen']
(out / 'hashes.json').write_text(json.dumps({str(p): hashlib.sha256(p.read_bytes()).hexdigest() for p in artifacts}, indent=2) + '\n')
