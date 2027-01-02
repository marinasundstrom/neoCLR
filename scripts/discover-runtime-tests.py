#!/usr/bin/env python3
"""Inspect native test metadata and generate typed Raven registration (no guest execution)."""
import argparse
import json
import os
from pathlib import Path
import subprocess
import time

ROOT = Path(__file__).resolve().parents[1]


def dependencies(artifact, bundle):
    catalog = json.loads((bundle / 'lib/bundle.json').read_text())
    paths = [bundle / 'lib' / (name + '.dll') for name in catalog['assemblyNames']]
    sidecar = artifact.with_suffix('.deps.json')
    if sidecar.exists():
        manifest = json.loads(sidecar.read_text())
        if manifest['version'] != 1:
            raise ValueError('Unsupported private dependency manifest: ' + str(sidecar))
        for dependency in manifest['dependencies']:
            name = dependency['path']
            if Path(name).name != name or name != dependency['identity'][0] + '.dll':
                raise ValueError('Invalid private dependency path: ' + name)
            paths.append(artifact.parent / name)
    return list(map(str, paths))


def discover(project, bundle, output, additional_environment=None):
    project, bundle, output = project.resolve(), bundle.resolve(), output.resolve()
    output.mkdir(parents=True, exist_ok=False)
    registry = output / 'TestRegistry.rvn'
    registry.write_text('module Neo.Testing\nfunc RegisterDiscoveredTests(suite: TestSuite) { }\n')
    env = dict(os.environ, NeoClrBundleRoot=str(bundle), NeoClrTestRegistry=str(registry))
    env.update(additional_environment or {})
    compiler = bundle / 'sdk/tools/rvnc/rvnc.dll'
    command = ['dotnet', str(compiler), 'neoclr', '--project', str(project)]
    started = time.perf_counter()
    compiled = subprocess.run(command, cwd=ROOT, env=env, capture_output=True, text=True, encoding="utf-8", timeout=300)
    timings = {'sourceCompilationSeconds': round(time.perf_counter() - started, 6)}
    (output / 'compile.stdout.log').write_text(compiled.stdout)
    (output / 'compile.stderr.log').write_text(compiled.stderr)
    if compiled.returncode:
        registry.unlink(missing_ok=True)
        raise RuntimeError('Test discovery compilation failed; see ' + str(output))
    paths = [line.removeprefix('Native build output: ') for line in compiled.stdout.splitlines()
             if line.startswith('Native build output: ')]
    if not paths or not Path(paths[-1]).is_absolute() or not Path(paths[-1]).is_file():
        registry.unlink(missing_ok=True)
        raise RuntimeError('Compiler did not report a native test assembly')
    registry.unlink()  # The inspection stub is never a usable discovery result.
    artifact = Path(paths[-1])
    command = ['dotnet', 'run', '--project', str(ROOT / 'tools/testing/NeoCLR.TestDiscovery'),
               '-p:WarningLevel=0', '--', str(artifact), str(registry), str(output / 'tests.json'),
               *dependencies(artifact, bundle)]
    started = time.perf_counter()
    discovered = subprocess.run(command, cwd=ROOT, capture_output=True, text=True, encoding="utf-8", timeout=300)
    timings['metadataDiscoveryIncludingToolBuildSeconds'] = round(time.perf_counter() - started, 6)
    (output / 'timings.json').write_text(json.dumps(timings, indent=2) + '\n')
    (output / 'discovery.stdout.log').write_text(discovered.stdout)
    (output / 'discovery.stderr.log').write_text(discovered.stderr)
    if discovered.returncode:
        registry.unlink(missing_ok=True)  # A failed discovery must never leave a runnable empty registry.
        raise RuntimeError(discovered.stderr.strip() or 'Test discovery failed')
    return registry


def verify_registration(artifact, bundle, discovery_output):
    """The final compiled artifact must rediscover the same IDs/descriptions/adapters."""
    registry = discovery_output / 'VerifiedRegistry.rvn'
    manifest = discovery_output / 'verified-tests.json'
    command = ['dotnet', 'run', '--no-build', '--project', str(ROOT / 'tools/testing/NeoCLR.TestDiscovery'),
               '--', str(artifact), str(registry), str(manifest),
               *dependencies(artifact, bundle)]
    result = subprocess.run(command, cwd=ROOT, capture_output=True, text=True, encoding='utf-8', timeout=60)
    if result.returncode:
        raise RuntimeError(result.stderr.strip() or 'Final artifact discovery failed')
    if (manifest.read_bytes() != (discovery_output / 'tests.json').read_bytes() or
            registry.read_bytes() != (discovery_output / 'TestRegistry.rvn').read_bytes()):
        raise RuntimeError('Final compilation changed the discovered test contract')


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--project', type=Path, required=True)
    parser.add_argument('--bundle', type=Path, required=True)
    parser.add_argument('--output', type=Path, required=True)
    args = parser.parse_args()
    print(discover(args.project, args.bundle, args.output))
