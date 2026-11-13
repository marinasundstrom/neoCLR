#!/usr/bin/env python3
"""Overlay a freshly built System.Runtime onto a qualified bundle without modifying it."""
import argparse
import hashlib
import json
from pathlib import Path
import shutil

ROOT = Path(__file__).resolve().parents[3]
parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument('--base-bundle', type=Path, required=True)
parser.add_argument('--output', type=Path, required=True)
parser.add_argument('--build-log', type=Path, required=True)
args = parser.parse_args()
bundle = args.output.resolve()
shutil.copytree(args.base_bundle.resolve(), bundle)
lib = bundle / 'lib'
source = ROOT / 'runtime/System.Runtime/src/System.Runtime/bin/neoclr'
for suffix in ('.dll', '.xml', '.docs'):
    original = source / ('System.Runtime' + suffix)
    destination = lib / original.name
    if original.is_dir():
        shutil.rmtree(destination)
        shutil.copytree(original, destination)
    else:
        shutil.copy2(original, destination)


def sha(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


sources = {str(path.relative_to(ROOT)): sha(path)
           for path in sorted((ROOT / 'runtime/System.Runtime/src').rglob('*.rvn'))}
evidence = json.loads((lib / 'build-evidence.json').read_text())
evidence['sourceRevision'] = 'runtime-source-sha256:' + hashlib.sha256(
    json.dumps(sources, sort_keys=True).encode()).hexdigest()
evidence['guidBuild'] = dict(
    compilerSha256=sha(bundle / 'sdk/tools/rvnc/rvnc.dll'), sources=sources,
    buildLogSha256=sha(args.build_log), runtimeSha256=sha(lib / 'System.Runtime.dll'),
    note='System.Runtime rebuilt from current source; other libraries and hosts retained from base bundle.')
(lib / 'build-evidence.json').write_text(json.dumps(evidence, indent=2) + '\n')
for directory, name in ((lib, 'bundle.json'), (bundle, 'manifest.json')):
    manifest = directory / name
    data = json.loads(manifest.read_text())
    data['files'] = {str(path.relative_to(directory)): sha(path)
                     for path in directory.rglob('*') if path.is_file() and path != manifest}
    manifest.write_text(json.dumps(data, indent=2) + '\n')
print(bundle)
