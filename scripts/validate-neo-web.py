#!/usr/bin/env python3
"""Build Neo.Web against a verified bundle and run its framework HTTP consumer and reference app."""
import socket
import time
import argparse
import hashlib
import json
import os
from pathlib import Path
import queue
import shutil
import subprocess
import sys
import threading
import urllib.request
import urllib.error
import xml.etree.ElementTree as ET

ROOT = Path(__file__).resolve().parents[1]


def sha(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--bundle', required=True, type=Path)
    parser.add_argument('--output', required=True, type=Path)
    parser.add_argument('--codegen', type=Path, help='Source-matched code generator override for the development hosting graph')
    parser.add_argument('--mode', choices=['native', 'interpreter', 'jit', 'closed-jit'], action='append')
    parser.add_argument('--component', choices=['tests', 'sample', 'sample-tests'], action='append', help='Run only changed consumers; default runs all')
    args = parser.parse_args()
    original, out = args.bundle.resolve(), args.output.resolve()
    out.mkdir(parents=True, exist_ok=False)
    report = dict(passed=False, sources={str(p.relative_to(ROOT)): sha(p) for parent in
                  [ROOT / 'extensions/Neo.Web', ROOT / 'samples/web'] for p in parent.rglob('*')
                  if (p.suffix in ('.rvn', '.rvnproj', '.json') or p.name.endswith('.retention.json')) and not {'bin', 'obj'}.intersection(p.parts)}, commands=[], cases=[])
    manifest = json.loads((original / 'manifest.json').read_text())
    for relative, digest in manifest['files'].items():
        if sha(original / relative) != digest:
            raise ValueError('Bundle hash mismatch: ' + relative)
    bundle = out / 'bundle'
    shutil.copytree(original, bundle)
    lib = bundle / 'lib'
    compiler = bundle / 'sdk/tools/rvnc/rvnc.dll'
    runtime = bundle / 'bin' / ('neoclr.exe' if os.name == 'nt' else 'neoclr')
    codegen = bundle / 'bin' / ('neoclr-codegen.exe' if os.name == 'nt' else 'neoclr-codegen')
    if args.codegen:
        shutil.copy2(args.codegen.resolve(), codegen)
    report['codegenSha256'] = sha(codegen)
    report['originalManifestSha256'] = sha(original / 'manifest.json')
    report['compilerSha256'] = sha(compiler)
    env = dict(os.environ, NeoClrBundleRoot=str(bundle))

    def run(command, name, timeout=600, require_success=True):
        result = subprocess.run(list(map(str, command)), cwd=ROOT, env=env,
                                capture_output=True, text=True, timeout=timeout)
        (out / (name + '.log')).write_text(result.stdout + result.stderr)
        report['commands'].append(dict(name=name, command=list(map(str, command)), exitCode=result.returncode))
        if result.returncode and require_success:
            raise RuntimeError(name + ': ' + (result.stdout + result.stderr)[-10000:])
        return result

    try:
        project = ET.Element('Project', Sdk='Microsoft.NET.Sdk')
        ET.SubElement(project, 'Import', Project=str(lib / 'NeoCLR.ClassLibrary.props'))
        props = ET.SubElement(project, 'PropertyGroup')
        for key, value in dict(TargetFramework='net10.0', OutputType='Library', AssemblyName='Neo.Web',
                               EnableDefaultCompileItems='false', RavenNeoClrRuntimeAsyncHelper='').items():
            ET.SubElement(props, key).text = value
        items = ET.SubElement(project, 'ItemGroup')
        ET.SubElement(items, 'Reference', Remove='Neo.Web')
        ET.SubElement(items, 'Compile', Include=str(ROOT / 'extensions/Neo.Web/src/Neo.Web/Neo/**/*.rvn'))
        ET.indent(project)
        project_file = out / 'Neo.Web.rvnproj'
        ET.ElementTree(project).write(project_file, encoding='unicode')
        run(['dotnet', compiler, 'neoclr', '--project', project_file], 'library')
        built = out / 'bin/neoclr'
        for name in ('Neo.Web.dll', 'Neo.Web.xml', 'Neo.Web.docs'):
            path = built / name
            if path.is_dir():
                shutil.copytree(path, lib / name, dirs_exist_ok=True)
            else:
                shutil.copy2(path, lib / name)
        evidence_path = lib / 'build-evidence.json'
        evidence = json.loads(evidence_path.read_text())
        evidence['neoWebConfiguration'] = dict(sources=report['sources'], compilerSha256=sha(compiler))
        evidence['sourceRevision'] = 'web-configuration-sha256:' + hashlib.sha256(
            json.dumps(report['sources'], sort_keys=True).encode()).hexdigest()
        evidence_path.write_text(json.dumps(evidence, indent=2) + '\n')
        catalog = json.loads((lib / 'bundle.json').read_text())
        if 'Neo.Web' not in catalog['assemblyNames']:
            catalog['assemblyNames'].append('Neo.Web')
        catalog['documentation']['Neo.Web'] = dict(xml='Neo.Web.xml', markdown='Neo.Web.docs')
        props_path = lib / 'NeoCLR.ClassLibrary.props'
        tree = ET.parse(props_path)
        group = ET.SubElement(tree.getroot(), 'ItemGroup')
        if not any(r.get('Include') == 'Neo.Web' for r in tree.getroot().iter('Reference')):
            ref = ET.SubElement(group, 'Reference', Include='Neo.Web')
            ET.SubElement(ref, 'HintPath').text = '$(MSBuildThisFileDirectory)Neo.Web.dll'
        tree.write(props_path, encoding='unicode')
        for p in [evidence_path, lib / 'Neo.Web.dll', lib / 'Neo.Web.xml', props_path, *(lib / 'Neo.Web.docs').rglob('*')]:
            if p.is_file():
                catalog['files'][p.relative_to(lib).as_posix()] = sha(p)
        (lib / 'bundle.json').write_text(json.dumps(catalog, indent=2) + '\n')
        if 'lib/Neo.Web.dll' not in manifest['modules']:
            manifest['modules'].append('lib/Neo.Web.dll')
        manifest['files'] = {p.relative_to(bundle).as_posix(): sha(p) for p in bundle.rglob('*')
                             if p.is_file() and p != bundle / 'manifest.json'}
        (bundle / 'manifest.json').write_text(json.dumps(manifest, indent=2) + '\n')
        for name, project in [('tests', 'extensions/Neo.Web/test/Neo.Web.Tests/Neo.Web.Tests.rvnproj'),
                              ('sample', 'samples/web/src/WebDemo/WebDemo.rvnproj'),
                              ('sample-tests', 'samples/web/test/WebDemo.Tests/WebDemo.Tests.rvnproj')]:
            if args.component and name not in args.component:
                continue
            run([sys.executable, ROOT / 'scripts/build-native-project.py', '--profile',
                 'windows-http' if os.name == 'nt' else 'http', '--bundle', bundle, '--project', ROOT / project,
                 '--aot', codegen, '--command-timeout', '600', '--output', out / name], name + '-build')
            for mode in args.mode or ['native']:
                if mode == 'native':
                    command = [str(out / name / ('app.exe' if os.name == 'nt' else 'app'))]
                else:
                    command = [str(runtime), 'run', str(out / name / 'app.dll'), '--execution', mode,
                               '--system', str(lib / 'System.runtime.neox'), '--object-root', str(lib / 'System.Runtime.dll'),
                               ]
                    if mode == 'interpreter':
                        command += ['--instructions', '100000000']
                    if mode in ('jit', 'closed-jit'):
                        command += ['--jit-compiler', str(codegen), '--jit-host', str(bundle / 'bin' / ('neoclr-jit-host.dll' if os.name == 'nt' else 'neoclr-jit-host.dylib'))]
                    retention = out / name / 'app.reflection.json'
                    if mode == 'closed-jit' and retention.exists():
                        command += ['--reflection-roots', str(retention)]
                    for module in manifest['modules']:
                        command += ['--module', str(bundle / module)]
                    build = json.loads((out / name / 'build.json').read_text())
                    for dependency in build.get('projectModules', []):
                        command += ['--module', dependency]
                    command += ['--']
                if name in ('tests', 'sample-tests'):
                    result = run(command, name + '-' + mode, timeout=600, require_success=False)
                    expected = 27 if name == 'tests' else 4
                    passed = result.returncode == 0 and f'Tests: {expected}, passed: {expected}, failed: 0, skipped: 0' in result.stdout
                    report['cases'].append(dict(name=name, mode=mode, passed=passed, stdout=result.stdout, stderr=result.stderr))
                else:
                    if mode == 'native':
                        check_openapi(json.loads(run(command + ['--openapi'], 'sample-openapi').stdout))
                        listing = run(command + ['--list-endpoints'], 'sample-endpoints')
                        routes = listing.stdout.splitlines()
                        expected_routes = {'GET /teams/{team}/items/{id} 200', 'GET /hello/{name} 200',
                                           'GET /items/{id} 200 400 404', 'POST /greetings 201',
                                           'GET /number ?', '* /echo/{value}'}
                        expected_routes.update({'GET /api/{apiVersion}/items/{id} version=1 200 400 404',
                                                'GET /api/{apiVersion}/items/{id} version=2 200 name=ReadItemV2',
                                                'POST /api/{apiVersion}/items/{id} version=2 200'})
                        if not expected_routes.issubset(routes) or any(line.startswith('LISTENING ') for line in routes):
                            raise RuntimeError('Unexpected endpoint listing')
                    try:
                        case = sample(command + ['0', '120' if mode == 'interpreter' else '180'], env, mode, out)
                        case['passed'] = True
                    except Exception as error:
                        case = dict(name=name, mode=mode, passed=False, error=str(error))
                    report['cases'].append(case)
        report['passed'] = all(case['passed'] for case in report['cases'])
        if not report['passed']:
            raise RuntimeError('One or more execution checks failed; see results.json and mode logs')
    finally:
        (out / 'results.json').write_text(json.dumps(report, indent=2) + '\n')


def check_openapi(document):
    paths = document['paths']
    item = paths['/api/2/items/{id}']
    read = item['get']
    body = paths['/greetings']['post']['requestBody']['content']
    component = {'$ref': '#/components/schemas/GreetingInput'}
    echo = paths['/greetings/echo']['post']
    outcome = paths['/outcomes/echo']['post']
    outcome_schema = document['components']['schemas']['OutcomeMessage']['properties']
    if (set(outcome['requestBody']['content']) != {'application/json'}
            or set(outcome['responses']['200']['content']) != {'application/json'}
            or outcome_schema['Outcome'] != {'anyOf': [{'type': 'integer', 'format': 'int32'}, {'type': 'string'}]}
            or outcome_schema['Note'] != {'anyOf': [{'type': 'string'}, {'type': 'null'}]}):
        raise RuntimeError('Unexpected JSON union alternatives or media types')
    if not (
        document['openapi'] == '3.1.1' and document['info'] == {'title': 'WebDemo', 'version': '1.0'}
        and '/openapi/v1.json' not in paths and '/echo/{value}' not in paths
        and set(item) == {'get', 'post'} and read['operationId'] == 'ReadItemV2'
        and read['summary'] == 'Read an item' and read['tags'] == ['Items']
        and read['parameters'] == [{'name': 'id', 'in': 'path', 'required': True,
                                    'schema': {'type': 'integer', 'format': 'int32'}}]
        and [p['name'] for p in paths['/search']['get']['parameters']] == ['q', 'page']
        and set(body) == {'application/json', 'application/xml'}
        and all(media['schema'] == component for media in body.values())
        and all(media['schema'] == component for media in echo['requestBody']['content'].values())
        and all(media['schema'] == component for media in echo['responses']['200']['content'].values())
        and document['components']['schemas']['GreetingInput'] == {
            'type': 'object', 'properties': {'Name': {'type': 'string'}}}
        and set(paths['/items/{id}']['get']['responses']) == {'200', '400', '404'}
        and 'default' in paths['/number']['get']['responses']
    ):
        raise RuntimeError('Unexpected WebDemo OpenAPI document')


def check_openapi_endpoint(url):
    with urllib.request.urlopen(url + '/openapi/v1.json', timeout=60) as response:
        if response.status != 200 or response.headers.get_content_type() != 'application/json':
            raise RuntimeError('Unexpected OpenAPI response')
        document = json.load(response)
        check_openapi(document)
    with urllib.request.urlopen(url + '/openapi/items-v2.json', timeout=60) as response:
        selected = json.load(response)
    expected = dict(document['paths'])
    del expected['/api/1/items/{id}']
    if selected['components'] != document['components'] or selected['paths'] != expected or selected['info'] != {'title': 'WebDemo', 'version': '2'}:
        raise RuntimeError('Unexpected version 2 OpenAPI document')
    echo = urllib.request.Request(url + '/greetings/echo', data=b'{"Name":"Ada"}',
                                headers={'Content-Type': 'application/json', 'Accept': 'application/json'})
    with urllib.request.urlopen(echo, timeout=60) as response:
        if response.status != 200 or json.load(response) != {'Name': 'Ada'}:
            raise RuntimeError('Greeting echo did not round-trip its documented payload')
    for payload in [{'Outcome': 42, 'Note': None}, {'Outcome': 'missing', 'Note': 'retry'}]:
        request = urllib.request.Request(url + '/outcomes/echo', data=json.dumps(payload).encode(),
                                         headers={'Content-Type': 'application/json', 'Accept': 'application/json'})
        with urllib.request.urlopen(request, timeout=60) as response:
            if response.status != 200 or json.load(response) != payload:
                raise RuntimeError('JSON union body failed to round-trip')
    return document


def sample(command, env, mode, out):
    working = out / ('sample-' + mode + '-working')
    working.mkdir()
    for path in (ROOT / 'samples/web').glob('appsettings*.json'):
        shutil.copy2(path, working / path.name)
    env = dict(env, DOTNET_ENVIRONMENT='Development', Greeting='Hello',
               Logging__File__Path='http-sample.log')
    process = subprocess.Popen(command, cwd=working, env=env, stdout=subprocess.PIPE, stderr=subprocess.PIPE, text=True)
    lines, errors, messages = [], [], queue.Queue()
    def read_output():
        for line in process.stdout:
            lines.append(line)
            messages.put(line)
        messages.put(None)
    threading.Thread(target=read_output, daemon=True).start()
    thread = threading.Thread(target=lambda: errors.append(process.stderr.read()), daemon=True)
    thread.start()
    responses = []
    try:
        while True:
            line = messages.get(timeout=600)
            if line is None:
                raise RuntimeError('Sample exited before listening: ' + ''.join(lines + errors))
            if line.startswith('LISTENING '):
                url = line.strip().split(' ', 1)[1]
                break
        check_openapi_endpoint(url)
        cases = [('GET', '/', 200, 'Hello, neoCLR!'),
                ('GET', '/api/1/items/42', 200, 'The answer'),
                ('GET', '/api/%32/items/42', 200, 'Version 2 item 42'),
                ('POST', '/api/2/items/42', 200, 'Version 2 item 42'),
                ('POST', '/api/1/items/42', 405, 'Method not allowed'),
                ('GET', '/api/3/items/nope', 404, 'No endpoint matched'),
                ('GET', '/teams/Blue%20Sky/items/42', 200, 'Blue Sky item 42'),
                ('GET', '/teams/Blue/items/nope', 400, 'Bad request'),
                ('POST', '/teams/Blue/items/42', 405, 'Method not allowed'),
                ('GET', '/hello/Ada', 200, 'Hello, Ada!'),
                ('GET', '/hello/current', 200, 'The current visitor is neoCLR'),
                ('POST', '/visits', 201, 'Visit 1'), ('POST', '/visits', 201, 'Visit 2'),
                ('GET', '/items/42', 200, 'The answer'), ('GET', '/items/7', 404, ''), ('GET', '/items/-1', 400, ''),
                ('GET', '/items/nope', 400, 'Bad request'),
                ('GET', '/download', 200, 'A domain object became a download'),
                ('GET', '/mapped-items/42', 200, 'The answer'), ('GET', '/mapped-items/7', 404, ''),
                ('GET', '/mapped-items/-1', 400, ''), ('POST', '/mapped-payload', 201, 'Created payload'),
                ('GET', '/echo/hello', 200, 'GET:hello'), ('POST', '/echo/hello', 200, 'POST:hello'),
                ('GET', '/missing/path', 404, 'No endpoint matched')]
        cases = [(*case, None, {}) for case in cases]
        cases += [
            ('GET', '/number', 200, '42', None, {}),
            ('GET', '/number', 200, '<int>42</int>', None, {'Accept': 'application/xml'}),
            ('GET', '/number', 200, '<int>42</int>', None, {'Accept': 'application/json;q=0, */*;q=1'}),
            ('GET', '/items/42', 200, '<string>The answer</string>', None, {'Accept': 'application/xml'}),
            ('GET', '/number', 406, 'Not acceptable', None, {'Accept': 'image/png'}),
            ('GET', '/number', 400, 'Bad request', None, {'Accept': 'application/json;q=2'}),
            ('GET', '/search?q=Ada+Lovelace&page=2', 200, 'Hello, Ada Lovelace! Page 2', None, {}),
            ('GET', '/search?Q=%C3%85sa&page=3', 200, 'Hello, Åsa! Page 3', None, {}),
            ('GET', '/search?q=Ada', 400, 'Bad request', None, {}),
            ('GET', '/search?q=Ada&page=bad', 400, 'Bad request', None, {}),
            ('GET', '/search?q=Ada&page=1&page=2', 400, 'Bad request', None, {}),
            ('GET', '/search?q=%FF&page=1', 400, 'Bad request', None, {}),
            ('POST', '/greetings', 201, 'Hello, Grace!', b'{"Name":"Grace"}', {'Content-Type': 'application/json'}),
            ('POST', '/greetings', 201, 'Hello, Ada!', b'{"name":"Ada","unused":42}', {'Content-Type': 'application/vnd.demo+json; charset=utf-8'}),
            ('POST', '/greetings', 400, 'Bad request', b'{', {'Content-Type': 'application/json'}),
            ('POST', '/greetings', 415, 'Unsupported media type', b'Grace', {'Content-Type': 'text/plain'}),
            ('POST', '/greetings', 201, 'Hello, Å & Ada!', '<GreetingInput><Name>Å &amp; Ada</Name></GreetingInput>'.encode(), {'Content-Type': 'application/xml; charset=UTF-8'}),
            ('POST', '/greetings', 201, '"Hello, Ada!"', b'<GreetingInput><Name>Ada</Name></GreetingInput>', {'Content-Type': 'application/vnd.demo+xml', 'Accept': 'application/json'}),
            ('POST', '/greetings', 201, '<string>Hello, Ada!</string>', b'{"name":"Ada"}', {'Content-Type': 'application/json', 'Accept': 'application/xml'}),
            ('POST', '/greetings', 400, 'Bad request', b'<GreetingInput></GreetingInput>', {'Content-Type': 'application/xml'}),
            ('POST', '/body-text', 200, 'A & B', b'<string>A &amp; B</string>', {'Content-Type': 'application/xml'}),
            ('POST', '/body-text', 415, 'Unsupported media type', b'<string>A</string>', {'Content-Type': 'application/xml; charset=utf-16'}),
            ('POST', '/body-text', 400, 'Bad request', b'<string>\xff</string>', {'Content-Type': 'application/xml'}),
            ('POST', '/body-text', 400, 'Bad request', b'<string>' + b'x' * 1024 + b'</string>', {'Content-Type': 'application/xml'}),
            ('POST', '/body-text', 400, 'Bad request', b'"not XML"', {'Content-Type': 'application/xml'}),
            ('POST', '/json-text', 200, 'plain value', b'"plain value"', {'Content-Type': 'application/json'}),
            ('POST', '/body-text', 400, 'Bad request', b'42', {'Content-Type': 'application/json'}),
        ]
        computed = 0
        for index in range(5000):
            computed = (computed * 17 + index) % 1009
        cached_body = 'Computed ' + str(computed)
        cases += [
            ('GET', '/cached', 200, cached_body, None, {}),
            ('GET', '/cached', 200, cached_body, None, {}),
            ('GET', '/cache-stats', 200, 'hits=1;misses=1;executions=1', None, {}),
            ('GET', '/uncached', 200, cached_body, None, {}),
            ('GET', '/cached', 200, cached_body, None, {'Cache-Control': 'no-cache'}),
            ('GET', '/cache-stats', 200, 'hits=1;misses=1;executions=3', None, {}),
            ('GET', '/cached', 200, json.dumps(cached_body), None, {'Accept': 'application/json'}),
            ('GET', '/cached', 406, 'Not acceptable', None, {'Accept': 'image/png'}),
        ]
        for method, path, status, body, data, headers in cases:
            try:
                response = urllib.request.urlopen(urllib.request.Request(url + path, method=method, data=data, headers=headers), timeout=60)
            except urllib.error.HTTPError as error:
                response = error
            with response:
                actual = response.read().decode('utf-8')
                if response.status != status or actual != body:
                    raise RuntimeError('Reference app response mismatch: ' + actual)
                if path == '/api/1/items/42' and status == 405 and response.headers.get('Allow') != 'GET':
                    raise RuntimeError('Allow must contain only methods available in version 1')
                if path == '/download' and response.headers.get('Content-Disposition') != 'attachment; filename=note.txt':
                    raise RuntimeError('Domain object mapper did not set download header')
                if path == '/number' and status == 200:
                    expected_type = 'application/xml; charset=utf-8' if actual.startswith('<') else 'application/json; charset=utf-8'
                    if response.headers.get('Content-Type') != expected_type or response.headers.get('Vary') != 'Accept':
                        raise RuntimeError('Negotiated response metadata mismatch')
                responses.append(dict(method=method, path=path, status=status, body=actual))
        def wait_message(expected):
            deadline = time.monotonic() + 10
            while True:
                line = messages.get(timeout=max(0.01, deadline - time.monotonic()))
                if line is None or time.monotonic() >= deadline:
                    raise RuntimeError('Missing sample cancellation marker: ' + expected)
                if line.strip() == expected:
                    return
        address = urllib.parse.urlsplit(url)
        with socket.create_connection((address.hostname, address.port), timeout=10) as peer:
            peer.sendall(b'GET /wait-for-abort HTTP/1.1\r\nHost: localhost\r\n\r\n')
            wait_message('WAITING FOR REQUEST ABORT')
        wait_message('REQUEST ABORT OBSERVED')
        responses.append(dict(method='GET', path='/wait-for-abort', outcome='client disconnect observed'))
        code = process.wait(timeout=180)
        thread.join(timeout=5)
        if code or 'STOPPED\n' not in lines:
            raise RuntimeError('Reference app did not stop cleanly: ' + ''.join(lines + errors))
        log = working / 'http-sample.log'
        text = log.read_text(encoding='utf-8')
        if 'Recorded visit ' not in text or 'debug: WebDemo[0] Sample application starting' not in text:
            raise RuntimeError('Configured file logger did not capture visit entries')
        if (working / 'web-demo.log').exists() or (working / 'web-demo.development.log').exists():
            raise RuntimeError('Environment file-path override was ignored')
        return dict(name='sample', mode=mode, exitCode=code, stdout=''.join(lines), stderr=''.join(errors), responses=responses,
                    configuredFile=log.name, fileLog=text)
    finally:
        if process.poll() is None:
            process.kill()
            process.wait()
        (out / ('sample-' + mode + '.log')).write_text(''.join(lines + errors))


if __name__ == '__main__':
    main()
