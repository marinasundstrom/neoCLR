#!/usr/bin/env python3
"""Build a Raven HTTP project and compare standalone native/interpreter requests."""
import argparse
import hashlib
import importlib.util
import json
import os
from pathlib import Path
import platform
import shutil
import socket
import subprocess
import sys
import tarfile
import time
import urllib.request

ROOT = Path(__file__).resolve().parents[1]

def load(name, path):
    spec = importlib.util.spec_from_file_location(name, path)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module

windows_project = load('windows_project', ROOT / 'scripts/validate-windows-project.py')
http_process = load('http_json', ROOT / 'scripts/verify-native-http-json.py')
read_port = http_process.read_port

def sha(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()

def build_interpreter(run, windows):
    # Source libraries may require services newer than the bootstrap bundle's VM.
    run(['cargo', 'build', '--locked', '--release', '--bin', 'neoclr'], 'interpreter-build')
    return ROOT / ('target/release/neoclr' + ('.exe' if windows else ''))

def rebuild_libraries(run, bundle, output):
    # Preview 13 supplies the primitive bootstrap. Build the exact development
    # compiler required by source attributes and test discovery, then this checkout’s libraries.
    run([sys.executable, ROOT / 'scripts/prepare-native-development-bundle.py', '--bundle', bundle,
         '--output', output, '--build-compiler', '--compiler-revision', '8740e4306577bac46c81a811e5a7e879d8e1e6cb'], 'development-libraries', timeout=2400)
    return output / 'bundle'

def serve(command, request, fragmented, cwd, env=None):
    process = http_process.start_process(list(map(str, command)), cwd=cwd, env=env,
                               stdout=subprocess.PIPE, stderr=subprocess.PIPE, bufsize=0)
    response = b''
    try:
        port = read_port(process.stdout, timeout=30)
        if not port.isdigit() or not 0 < int(port) < 65536:
            raise ValueError('Missing valid listening port: ' + repr(port))
        with socket.create_connection(('127.0.0.1', int(port)), timeout=10) as peer:
            if fragmented:
                for at in range(0, len(request), 3):
                    peer.sendall(request[at:at + 3])
                    time.sleep(.002)
            else:
                peer.sendall(request)
            peer.shutdown(socket.SHUT_WR)
            try:
                while True:
                    part = peer.recv(4096)
                    if not part:
                        break
                    response += part
                    if len(response) > 8192:
                        raise ValueError('Oversized response')
            except ConnectionResetError:
                pass
        stdout, stderr = process.communicate(timeout=20)
        return dict(exitCode=process.returncode, stdout=stdout.decode(), stderr=stderr.decode(), responseHex=response.hex())
    finally:
        http_process.stop_process(process)

def same_outcome(native, interpreted, fault=False):
    if not fault:
        return native == interpreted
    # Execution engines have different entry frames and name rendering. Preserve
    # full traces in evidence, but compare the fault identity and wire outcome.
    normalized = []
    for result in (native, interpreted):
        lines = result['stderr'].splitlines()
        if (len(lines) < 2 or lines[0] != 'UserFault: HTTP callback fault'
                or any(not line.startswith('   at ') for line in lines[1:])):
            return False
        normalized.append(dict(result, stderr=lines[0]))
    return normalized[0] == normalized[1]


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--output', type=Path, required=True)
    parser.add_argument('--bundle', type=Path, help='Required on macOS; Windows defaults to pinned Preview 13 bundle')
    args = parser.parse_args()
    out = args.output.resolve()
    out.mkdir(parents=True, exist_ok=False)
    report = dict(passed=False, platform=platform.platform(), cases=[], commands=[])
    def run(command, name, expected=0, *, timeout=600):
        result = subprocess.run(list(map(str, command)), cwd=ROOT, capture_output=True, timeout=timeout)
        (out / (name + '.stdout.log')).write_bytes(result.stdout)
        (out / (name + '.stderr.log')).write_bytes(result.stderr)
        report['commands'].append(dict(command=result.args, exitCode=result.returncode))
        if result.returncode != expected:
            raise RuntimeError(name + ' failed; see retained logs')
        return result
    try:
        windows = platform.system() == 'Windows'
        if not windows and platform.system() != 'Darwin':
            raise ValueError('Requires macOS ARM64 or Windows x64')
        report['revision'] = run(['git', 'rev-parse', 'HEAD'], 'revision').stdout.decode().strip()
        if args.bundle:
            bundle = args.bundle.resolve()
        elif windows:
            prereq = out.parent / 'windows-project-prerequisites'
            prereq.mkdir(exist_ok=True)
            archive = prereq / windows_project.ARCHIVE
            if not archive.exists():
                urllib.request.urlretrieve(windows_project.URL, archive)
            if sha(archive) != windows_project.BUNDLE_SHA:
                raise ValueError('Bundle archive hash mismatch')
            bundle = prereq / 'neoclr-native-poc'
            if not bundle.exists():
                with tarfile.open(archive) as source:
                    source.extractall(prereq, filter='data')
            report['bundle'] = dict(url=windows_project.URL, sha256=sha(archive))
        else:
            raise ValueError('--bundle is required on macOS')
        run(['cargo', 'build', '--locked', '--manifest-path', ROOT / 'runtime/codegen/Cargo.toml'], 'aot-build')
        aot = ROOT / ('target/debug/neoclr-codegen' + ('.exe' if windows else ''))
        report['aotSha256'] = sha(aot)
        interpreter = build_interpreter(run, windows)
        report['interpreterSha256'] = sha(interpreter)
        if windows and not args.bundle:
            bundle = rebuild_libraries(run, bundle, out / 'development toolchain')
        lib = bundle / 'lib'
        catalog = json.loads((lib / 'bundle.json').read_text())
        context = ['--system', lib / catalog['runtimeSeed'],
                   *[arg for name in catalog['assemblyNames'] for arg in ('--module', lib / (name + '.dll'))],
                   '--object-root', lib / 'System.Runtime.dll']
        source = (ROOT / 'docs/experiments/http-server/Server.rvn').read_text()
        valid = b'GET /greeting HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\n\r\n'
        expected = (b'HTTP/1.1 200 OK\r\nContent-Length: 10\r\nConnection: close\r\n'
                    b'Content-Type: text/plain; charset=utf-8\r\n\r\n' + 'Café 🌍'.encode())
        cases = [('greeting', valid, False, None), ('fragmented', valid, True, None),
                 ('duplicate-length', b'GET /greeting HTTP/1.1\r\nHost: localhost\r\nContent-Length: 0\r\nContent-Length: 0\r\n\r\n', False, 'Duplicate request Content-Length'),
                 ('handler-error', valid.replace(b'/greeting', b'/other'), False, 'Unexpected request')]
        for fault in (False, True):
            name = 'fault' if fault else 'server'
            project = out / (name + ' project with spaces')
            project.mkdir()
            (project / 'App.rvnproj').write_text('<Project Sdk="Microsoft.NET.Sdk"><Import Project="$(NeoClrBundleRoot)/lib/NeoCLR.ClassLibrary.props"/><PropertyGroup><TargetFramework>net10.0</TargetFramework><OutputType>Exe</OutputType><AssemblyName>HttpShowcase</AssemblyName></PropertyGroup></Project>')
            code = source.replace('func Respond(request: HttpServerRequest) -> Task<Result<HttpServerResponse, HttpError>> {', 'func Respond(request: HttpServerRequest) -> Task<Result<HttpServerResponse, HttpError>> {\n    System.Panic("HTTP callback fault")') if fault else source
            (project / 'Main.rvn').write_text(code, encoding='utf-8')
            destination = out / (name + ' native output')
            command = [sys.executable, ROOT / 'scripts/build-native-project.py', '--profile', 'windows-http' if windows else 'http',
                       '--project', project / 'App.rvnproj', '--bundle', bundle, '--aot', aot, '--output', destination]
            run(command, name + '-build')
            build = json.loads((destination / 'build.json').read_text())
            if not build['passed']:
                raise ValueError('Build report did not pass')
            isolated = out / (name + ' executable only')
            isolated.mkdir()
            executable = isolated / ('app.exe' if windows else 'app')
            shutil.copy2(destination / executable.name, executable)
            env = {key: value for key, value in os.environ.items() if key.upper() in ('SYSTEMROOT', 'WINDIR', 'TEMP', 'TMP')}
            vm = [interpreter, 'run', destination / 'app.dll', '--execution', 'interpreter', *context, '--instructions', '100000000']
            for label, request, fragmented, error in ([('callback-fault', valid, False, None)] if fault else cases):
                row = dict(name=label, dependencies=build['dependencies'])
                report['cases'].append(row)
                row['interpreter'] = serve(vm, request, fragmented, ROOT)
                row['native'] = serve([executable], request, fragmented, isolated, env)
                if not same_outcome(row['native'], row['interpreter'], fault):
                    raise ValueError(label + ': interpreter/native mismatch')
                result = row['native']
                if fault:
                    if result['exitCode'] != 1 or 'HTTP callback fault' not in result['stderr'] or result['responseHex']:
                        raise ValueError('Missing callback fault or unexpected response')
                else:
                    stdout = 'Other work runs while HTTP accept is pending\n' + ('Served greeting; server closed\n' if error is None else 'Server error: ' + error + '\n')
                    if result != dict(exitCode=0, stdout=stdout, stderr='', responseHex=(expected if error is None else b'').hex()):
                        raise ValueError(label + ': unexpected response/output')
                row['passed'] = True
            if sorted(p.name for p in isolated.iterdir()) != [executable.name]:
                raise ValueError('Standalone directory changed')
            if not fault:
                before = sha(executable)
                run(command, 'existing-output-rejected', expected=1)
                if sha(destination / executable.name) != before:
                    raise ValueError('Existing executable changed')
                (project / 'Main.rvn').write_text('func Main( { invalid')
                failed = out / 'failed rebuild'
                run([*command[:-1], failed], 'stale-output-rejected', expected=1)
                if (failed / executable.name).exists() or list(failed.glob('app.pending*')):
                    raise ValueError('Failed rebuild published executable')
                (project / 'Main.rvn').write_text(code, encoding='utf-8')
        if sha(interpreter) != report['interpreterSha256'] or sha(aot) != report['aotSha256']:
            raise ValueError('Interpreter or AOT changed during validation')
        report.update(passed=len(report['cases']) == 5, standalone=True, existingOutputPreserved=True, staleOutputRejected=True)
    except Exception as error:
        report['error'] = str(error)
    finally:
        report['files'] = {p.relative_to(out).as_posix(): sha(p) for p in sorted(out.rglob('*')) if p.is_file()}
        (out / 'report.json').write_text(json.dumps(report, indent=2) + '\n', encoding='utf-8')
    print('Native HTTP project: ' + ('PASS' if report['passed'] else 'FAIL: ' + report['error']))
    return 0 if report['passed'] else 1

if __name__ == '__main__':
    raise SystemExit(main())
