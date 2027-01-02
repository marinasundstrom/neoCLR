#!/usr/bin/env python3
"""Qualify managed watcher callbacks against real OS writes in native/interpreter modes."""
import argparse
import hashlib
import json
import os
from pathlib import Path
import platform
import queue
import subprocess
import sys
import threading

from suite_transcript import result_lines

ROOT = Path(__file__).resolve().parents[1]
PROJECT = ROOT / 'runtime/System.Runtime/test/FileSystemWatcherTests/FileSystemWatcherTests.rvnproj'


def execute(command, root, env, mode):
    root.mkdir(parents=True)
    (root / 'nested').mkdir()
    process = subprocess.Popen([*command, str(root)], stdout=subprocess.PIPE, stderr=subprocess.PIPE,
                               text=True, env=env, cwd=ROOT)
    messages = queue.Queue()
    errors = []
    def stdout():
        for line in process.stdout:
            messages.put(line)
        messages.put(None)
    def stderr():
        errors.append(process.stderr.read())
    reader = threading.Thread(target=stdout, daemon=True)
    error_reader = threading.Thread(target=stderr, daemon=True)
    reader.start()
    error_reader.start()
    lines = []
    phases = []
    try:
        while True:
            line = messages.get(timeout=180 if not lines else 30)
            if line is None:
                break
            lines.append(line)
            print(line, end='', flush=True)
            if line.startswith('READY '):
                phase = line.strip().split()[1]
                phases.append(phase)
                target = root / 'nested/settings.json'
                if phase == 'create':
                    (root / 'ignored.txt').write_text('ignored')
                    target.write_text('{"Value":1}')
                elif phase == 'replace':
                    temporary = root / 'nested/settings.tmp'
                    temporary.write_text('{"Value":2}')
                    temporary.replace(target)
                else:
                    target.write_text('{"Value":"' + phase + '"}')
        code = process.wait(timeout=5)
        error_reader.join(timeout=5)
        output = ''.join(lines)
        transcript = ''.join(line for line in lines if not line.startswith(('READY ', 'OBS ')))
        expected = (
            'PASS Watchers start disabled and disposal permanently closes them\n'
            'PASS Watcher setup preserves invalid and missing directory errors\n'
            'PASS Physical notifications filter descendants and respect stop restart and disposal\n'
            'Tests: 3, passed: 3, failed: 0, skipped: 0\n'
        )
        stderr = ''.join(errors)
        warning = 'warning: DAM2004: dynamic-dispatch implementation bodies are not analyzed; reflection inside them may require explicit retention\n'
        diagnostic = warning if mode == 'jit' and stderr == warning else ''
        if code != 0 or result_lines(transcript) != expected or stderr != diagnostic or phases != ['create', 'replace', 'stopped', 'restart', 'disposed']:
            raise RuntimeError(f'Watcher consumer failed ({code}): {output}\n{"".join(errors)}')
        return dict(exitCode=code, stdout=output, stderr=stderr, compilerDiagnostic=diagnostic, phases=phases)
    finally:
        if process.poll() is None:
            process.kill()
            process.wait()


def ownership_command(command, harness, output):
    command = command.copy()
    # The HTTP profile uses http-host.c as entry on both platforms. Windows
    # keeps windows-console-host.c for its console adapter (its main is disabled).
    entry_host = 'http-host.c'
    replaced = 0
    for index, argument in enumerate(command):
        if Path(argument).name == entry_host:
            command[index] = str(harness)
            replaced += 1
        elif argument.startswith('/Fe:'):
            command[index] = '/Fe:' + str(output)
        elif index and command[index - 1] == '-o':
            command[index] = str(output)
    if replaced != 1:
        raise ValueError('Expected exactly one ownership harness entry host')
    return command


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--bundle', type=Path, required=True)
    parser.add_argument('--output', type=Path, required=True)
    parser.add_argument('--runtime', type=Path, default=ROOT / 'target/debug' / ('neoclr.exe' if os.name == 'nt' else 'neoclr'))
    parser.add_argument('--aot', type=Path, default=ROOT / 'target/debug' / ('neoclr-codegen.exe' if os.name == 'nt' else 'neoclr-codegen'))
    args = parser.parse_args()
    out, bundle = args.output.resolve(), args.bundle.resolve()
    out.mkdir(parents=True, exist_ok=False)
    env = dict(os.environ)
    report = dict(passed=False, platform=platform.platform(), cases={},
                  provider='notify 8.2.0, statically linked runtime adapter',
                  sources={str(p.relative_to(ROOT)): hashlib.sha256(p.read_bytes()).hexdigest()
                           for p in [*PROJECT.parent.rglob('*.rvn'), PROJECT,
                                     ROOT / 'runtime/System.Runtime/src/System.Runtime/System/IO/FileSystemWatcher.rvn',
                                     ROOT / 'runtime/System.Runtime/src/System.Runtime/System/IO/FileSystemNotification.rvn']})
    report['frameworkSources'] = {str(p.relative_to(ROOT)): hashlib.sha256(p.read_bytes()).hexdigest()
        for p in (ROOT / 'tools/testing/Neo.Testing/Neo/Testing').glob('*.rvn')}
    report['validatorSha256'] = hashlib.sha256(Path(__file__).read_bytes()).hexdigest()
    report['runtimeSha256'] = hashlib.sha256(args.runtime.resolve().read_bytes()).hexdigest()
    report['aotSha256'] = hashlib.sha256(args.aot.resolve().read_bytes()).hexdigest()
    report['bundleManifestSha256'] = hashlib.sha256((bundle / 'manifest.json').read_bytes()).hexdigest()
    jit_host = bundle / 'bin' / ('neoclr-jit-host.dll' if os.name == 'nt' else 'neoclr-jit-host.dylib')
    report['jitHostSha256'] = hashlib.sha256(jit_host.read_bytes()).hexdigest()
    try:
        build = out / 'native'
        result = subprocess.run([sys.executable, str(ROOT / 'scripts/build-native-project.py'),
                                 '--profile', 'windows-http' if os.name == 'nt' else 'http',
                                 '--project', str(PROJECT), '--bundle', str(bundle),
                                 '--aot', str(args.aot.resolve()), '--output', str(build)],
                                capture_output=True, text=True, cwd=ROOT, timeout=600)
        (out / 'build.log').write_text(result.stdout + result.stderr)
        if result.returncode:
            raise RuntimeError('Build failed; see ' + str(out / 'build.log') + '\n' + (result.stdout + result.stderr)[-12000:])
        receipt = json.loads((build / 'build.json').read_text())
        command = next(item['command'] for item in receipt['commands']
                       if item['phase'] == 'host-compile-link')[:]
        ownership = out / ('ownership.exe' if os.name == 'nt' else 'ownership')
        harness = PROJECT.parent / 'native-ownership.c'
        command = ownership_command(command, harness, ownership)
        compiled = subprocess.run(command, capture_output=True, text=True, cwd=ROOT, timeout=120)
        (out / 'ownership-build.log').write_text(compiled.stdout + compiled.stderr)
        if compiled.returncode:
            raise RuntimeError('Native ownership harness build failed')
        owned = subprocess.run([str(ownership), str(out)], capture_output=True, text=True, timeout=30)
        report['cases']['ownership'] = dict(exitCode=owned.returncode, stdout=owned.stdout, stderr=owned.stderr)
        if owned.returncode:
            raise RuntimeError('Native watcher ownership/teardown failed')
        native = [str(build / ('app.exe' if os.name == 'nt' else 'app'))]
        report['cases']['native'] = execute(native, out / 'native-files', env, 'native')
        lib = bundle / 'lib'
        interpreter = [str(args.runtime.resolve()), 'run', str(build / 'app.dll'), '--execution', 'interpreter', '--system', str(lib / 'System.runtime.neox'),
                       '--object-root', str(lib / 'System.Runtime.dll'), '--instructions', '100000000']
        for name in ('System.Runtime', 'System.Data', 'System.Networking', 'System.Web'):
            interpreter += ['--module', str(lib / (name + '.dll'))]
        report['cases']['interpreter'] = execute([*interpreter, '--'], out / 'interpreter-files', env, 'interpreter')
        jit = interpreter[:]
        jit[jit.index('--execution') + 1] = 'jit'
        limit = jit.index('--instructions')
        del jit[limit:limit + 2]
        jit += ['--jit-host', str(jit_host), '--jit-compiler', str(args.aot.resolve()), '--']
        report['cases']['jit'] = execute(jit, out / 'jit-files', env, 'jit')
        report['passed'] = True
    finally:
        (out / 'results.json').write_text(json.dumps(report, indent=2) + '\n')


if __name__ == '__main__':
    main()
