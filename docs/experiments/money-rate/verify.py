"""Build the providers separately and check scoped operator discovery in a consuming assembly."""
import argparse
from pathlib import Path
import os
import shutil
import subprocess
import tempfile

root = Path(__file__).resolve().parent
parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument('bundle', type=Path)
parser.add_argument('compiler', type=Path, help='experimental rvnc.dll')
args = parser.parse_args()
bundle = args.bundle.resolve()
compiler = args.compiler.resolve()
env = dict(os.environ, NeoClrBundleRoot=str(bundle))


def build(project):
    result = subprocess.run(['dotnet', compiler, 'neoclr', '--project', project, '--no-build-references'],
                            env=env, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True)
    return result.returncode, result.stdout


with tempfile.TemporaryDirectory(prefix='money-rate-') as tmp:
    work = Path(tmp)
    providers = []
    for folder, name in [('billing', 'BillingRates'), ('alternate', 'AlternateRates')]:
        shutil.copytree(root / folder, work / folder, ignore=shutil.ignore_patterns('bin', 'obj'))
        status, output = build(work / folder / (name + '.rvnproj'))
        if status:
            raise RuntimeError(output)
        providers.append(work / folder / 'bin/neoclr' / (name + '.dll'))

    project = (root / 'app/RateDemo.rvnproj').read_text().replace(
        '</ItemGroup>', '  <ProjectReference Include="../alternate/AlternateRates.rvnproj" />\n  </ItemGroup>')
    example = (root / 'app/Main.rvn').read_text()
    probe = '''import System.*
import System.Globalization.*
import System.Time.*

func Main() {
    let rate = Money(100m, Currency.USD) / Duration.FromTicks(1L)
    Console.WriteLine("selected alternate")
}
'''
    billing = 'import Example.Billing.*\n'
    alternate = 'import Example.Alternative.*\n'
    cases = [('billing-only', example, '150 USD', None),
             ('alternate-only', alternate + probe, 'selected alternate', None),
             ('neither', probe, None, 'RAV0024'),
             ('billing-first', billing + alternate + probe, None, 'RAV0121'),
             ('alternate-first', alternate + billing + probe, None, 'RAV0121')]
    for name, source, expected, diagnostic in cases:
        app = work / name
        app.mkdir()
        (app / 'Main.rvn').write_text(source)
        path = app / 'RateDemo.rvnproj'
        path.write_text(project)
        status, output = build(path)
        if diagnostic:
            if not status or diagnostic.lower() not in output.lower() or (diagnostic == "RAV0121" and output.count("static func /(") < 2):
                raise RuntimeError(f'{name}: unexpected compiler outcome\n{output}')
            print(name, next(line for line in output.splitlines() if diagnostic.lower() in line.lower()), flush=True)
            continue
        if status:
            raise RuntimeError(output)
        core = bundle / 'lib/System.Runtime.dll'
        for engine in ['interpreter', 'jit']:
            command = [bundle / 'bin/neoclr', 'run', app / 'bin/neoclr/RateDemo.dll', '--execution', engine,
                       '--module', core, '--system', bundle / 'lib/System.runtime.neox', '--object-root', core]
            if engine == 'interpreter':
                command += ['--instructions', '100000000']
            for library in providers:
                command += ['--module', library]
            result = subprocess.run(command, capture_output=True, text=True)
            if result.returncode or result.stdout.strip() != expected:
                raise RuntimeError(f'{name} {engine}: {result.stdout} {result.stderr}')
            print(name, engine, result.stdout.strip(), flush=True)
