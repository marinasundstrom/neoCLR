#!/usr/bin/env python3
"""Compile independent Neo.Web result consumers and rejection controls with a selected bundle."""
import argparse
import hashlib
import json
from pathlib import Path
import subprocess
import xml.etree.ElementTree as ET

parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument('--bundle', required=True, type=Path)
parser.add_argument('--compiler', type=Path, help='Stable Raven main driver with the matching neoCLR metadata library')
parser.add_argument('--output', required=True, type=Path)
args = parser.parse_args()
bundle, output = args.bundle.resolve(), args.output.resolve()
compiler = args.compiler.resolve() if args.compiler else bundle / 'sdk/tools/rvnc/rvnc.dll'
output.mkdir(parents=True, exist_ok=False)
header = '''module ResultContract
import System.*
import System.Result.*
import System.Concurrency.Tasks.*
import Neo.Web.Http.*
alias Http = Neo.Web.Http
'''
cases = {
    'patterns': (True, '''func GetItem(found: bool) -> Results<Http.Ok<int>, NotFound> {
    if found { return TypedResults.Ok(42) }
    return TypedResults.NotFound()
}
func Read(result: Results<Http.Ok<int>, NotFound>) -> int => match result {
    Http.Ok(let value) => value
    NotFound => 0
}
func Main() -> int {
    if Read(GetItem(false)) != 0 { return 1 }
    if GetItem(false).StatusCode != 404 { return 2 }
    return Read(GetItem(true))
}
'''),
    'completion': (True, '''func Outcome() -> Results<Http.Ok<int>, NotFound> => TypedResults.Ok(42)
async func Main() -> Task<int> {
    let task: TaskCompletion = Task.Run(() => Outcome())
    let source = Promise<Object?>()
    task.OnCompleted(() => {
        if task.IsCancelled { _ = source.Cancel() }
        else { _ = source.Complete(task.GetResultValue()) }
    })
    let value = await source.Task
    if value is Results<Http.Ok<int>, NotFound> response {
        return match response {
            Http.Ok(let payload) => payload
            NotFound => 0
        }
    }
    return 1
}
'''),
    'undeclared-outcome': (False, '''func Invalid() -> Results<Http.Ok<int>, NotFound> => TypedResults.BadRequest()
'''),
    'non-result-constraint': (False, '''func Invalid(value: Results<int, NotFound>) -> int => 0
'''),
    'non-exhaustive-match': (False, '''func Invalid(result: Results<Http.Ok<int>, NotFound>) -> int => match result {
    Http.Ok(let value) => value
}
'''),
}
diagnostics = {'undeclared-outcome': 'RAV1503', 'non-result-constraint': 'RAV0320',
               'non-exhaustive-match': 'RAV2100'}
report = []
(output / 'toolchain.json').write_text(json.dumps({p.name: hashlib.sha256(p.read_bytes()).hexdigest() for p in [compiler, compiler.parent / 'NeoCLR.Metadata.Experimental.dll', bundle / 'lib/Neo.Web.dll', bundle / 'lib/System.Runtime.dll']}, indent=2) + '\n')
for name, (should_compile, source) in cases.items():
    directory = output / name
    directory.mkdir()
    (directory / 'Main.rvn').write_text(header + source)
    project = ET.Element('Project', Sdk='Microsoft.NET.Sdk')
    ET.SubElement(project, 'Import', Project=str(bundle / 'lib/NeoCLR.ClassLibrary.props'))
    props = ET.SubElement(project, 'PropertyGroup')
    for key, value in {'TargetFramework': 'net10.0', 'OutputType': 'Exe' if should_compile else 'Library',
                       'AssemblyName': name, 'EnableDefaultCompileItems': 'false',
                       'RavenNeoClrRuntimeAsyncHelper': ''}.items():
        ET.SubElement(props, key).text = value
    ET.SubElement(ET.SubElement(project, 'ItemGroup'), 'Compile', Include='Main.rvn')
    path = directory / 'Consumer.rvnproj'
    ET.ElementTree(project).write(path)
    command = ['dotnet', str(compiler), 'neoclr', '--project', str(path)]
    result = subprocess.run(command, capture_output=True, text=True, timeout=180)
    (directory / 'compile.log').write_text(result.stdout + result.stderr)
    report.append(dict(name=name, command=command, exitCode=result.returncode, expectedCompilation=should_compile,
                       expectedDiagnostic=diagnostics.get(name),
                       passed=(result.returncode == 0) == should_compile and
                       (should_compile or diagnostics[name] in result.stdout + result.stderr)))
    (output / 'results.json').write_text(json.dumps(report, indent=2) + '\n')
assert all(item['passed'] for item in report), 'Unexpected compiler result; inspect compile logs'
print('Passed result construction, typed pattern and rejection controls')
