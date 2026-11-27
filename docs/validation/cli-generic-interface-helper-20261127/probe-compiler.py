from pathlib import Path
import hashlib
import json
import os
import subprocess

root = Path.cwd()
evidence = root / 'docs/validation/cli-generic-interface-helper-20261127'
out = root / 'target/cli-generic-interface-helper-20261127'
out.mkdir(parents=True, exist_ok=True)
driver = root.parent / 'Raven/src/Raven.Compiler/bin/Debug/net10.0/rvnc.dll'
template = (evidence / 'Provider.rvnproj').read_text()
results = []
for mode in ('Native', 'ExtendedCli'):
    project = out / (mode + '.rvnproj')
    project.write_text(template.replace('ExtendedCli', mode))
    command = ['/Users/robert/.dotnet/dotnet', str(driver), 'neoclr', '--project', str(project)]
    result = subprocess.run(command, capture_output=True, text=True,
                            env=dict(os.environ, DOTNET_ROOT='/Users/robert/.dotnet'))
    output = result.stdout + result.stderr
    (out / (mode + '.log')).write_text(output.rstrip() + '\n')
    results.append(dict(mode=mode, command=command, exitCode=result.returncode))
    print(mode, result.returncode, flush=True)
    assert result.returncode == 1 and 'NEOMETA001' in output
(out / 'compiler-results.json').write_text(json.dumps(results, indent=2) + '\n')
(out / 'compiler-hashes.json').write_text(json.dumps({str(driver): hashlib.sha256(driver.read_bytes()).hexdigest()}, indent=2) + '\n')
