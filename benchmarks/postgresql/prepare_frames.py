"""Prepare the macOS frame benchmark from an SDK-built Frames.dll."""
import argparse
import hashlib
import json
from pathlib import Path
import subprocess

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[1]
CASES = ['control', 'header', 'ready', 'status', 'status-known-lengths', 'row']


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    for name in ('sdk', 'runtime', 'codegen', 'host', 'output'):
        parser.add_argument('--' + name, required=True, type=Path)
    args = parser.parse_args()
    out = args.output.resolve()
    out.mkdir(parents=True, exist_ok=False)
    lib = args.sdk.resolve() / 'lib'
    assembly = HERE / 'bin/neoclr/Frames.dll'
    host = args.host.resolve()
    runtime = args.runtime.resolve()
    codegen = args.codegen.resolve()
    dependencies = ['--system', lib / 'System.runtime.neox', '--object-root', lib / 'System.Runtime.dll']
    for module in ('System.Runtime', 'System.Data', 'System.Networking'):
        dependencies.extend(['--module', lib / (module + '.dll')])
    flags = ['--compile-system', '--reference-arena', '--native-gc', '--bind-user-fault',
             '--bind-console-write-line', '--bind-int32-to-string', '--bind-integer-text',
             '--bind-utf8-text', '--native-stack-budget', '--bind-system-culture']
    obj = out / 'frames.o'
    with (out / 'selection.json').open('w') as stream:
        subprocess.run([codegen, '--closed-world', assembly, '@entry', obj, *dependencies, *flags],
                       stdout=stream, check=True)
    subprocess.run(['cc', '-O2', '-I', ROOT / 'docs/experiments/aot-console', HERE / 'frames_entry.c',
                    obj, host, '-Wl,-rpath,' + str(host.parent), '-o', out / 'frames'], check=True)
    common = [runtime, 'run', assembly, *dependencies]
    commands = dict(interpreter=[*common, '--execution', 'interpreter', '--instructions', '1000000000'],
                    jit=[*common, '--execution', 'jit', '--jit-host', host, '--jit-compiler', codegen],
                    aot=[out / 'frames'])
    inputs = [assembly, host, runtime, codegen, out / 'frames', HERE / 'Frames.rvn', HERE / 'Frames.rvnproj',
              HERE / 'frames_entry.c', HERE.parent / 'framework/Worker.rvn',
              ROOT / 'runtime/System.Data.PostgreSql/src/System.Data.PostgreSql/System/Data/PostgreSql/Wire.rvn',
              *(path for path in dependencies if isinstance(path, Path))]
    manifest = dict(schemaVersion=1, cases=CASES,
                    commands={mode: list(map(str, command)) for mode, command in commands.items()},
                    inputs={str(path): hashlib.sha256(path.read_bytes()).hexdigest() for path in inputs})
    (out / 'manifest.json').write_text(json.dumps(manifest, indent=2) + '\n')


if __name__ == '__main__':
    main()
