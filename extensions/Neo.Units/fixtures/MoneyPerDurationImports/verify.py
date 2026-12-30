"""Check which compiled Money / Duration operator an importing consumer can see."""
import argparse
import os
from pathlib import Path
import shutil
import subprocess
import tempfile

parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("sdk", type=Path, help="SDK containing the compiled Neo.Units library")
parser.add_argument("compiler", type=Path, help="path to rvnc.dll")
args = parser.parse_args()
env = dict(os.environ, NeoClrBundleRoot=str(args.sdk.resolve()))
fixture = Path(__file__).resolve().parent


def compile_project(project):
    return subprocess.run(
        ["dotnet", args.compiler.resolve(), "neoclr", "--project", project, "--no-build-references"],
        env=env, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True,
    )


with tempfile.TemporaryDirectory() as temporary:
    work = Path(temporary)
    provider = work / "provider"
    provider.mkdir()
    for name in ("AlternateRates.rvnproj", "Alternative.rvn"):
        shutil.copy(fixture / name, provider / name)
    result = compile_project(provider / "AlternateRates.rvnproj")
    if result.returncode:
        raise RuntimeError(result.stdout)

    consumer = work / "consumer"
    consumer.mkdir()
    project = consumer / "Consumer.rvnproj"
    project.write_text((provider / "AlternateRates.rvnproj").read_text()
                       .replace("<AssemblyName>AlternateRates", "<AssemblyName>Consumer")
                       .replace("  </PropertyGroup>", """  </PropertyGroup>
  <ItemGroup>
    <ProjectReference Include="../provider/AlternateRates.rvnproj" />
  </ItemGroup>"""))
    for imports, diagnostic in [
        (["Neo.Units"], None),
        (["Example.Alternative"], None),
        ([], "RAV0024"),
        (["Neo.Units", "Example.Alternative"], "RAV0121"),
        (["Example.Alternative", "Neo.Units"], "RAV0121"),
    ]:
        source = "".join(f"import {namespace}.*\n" for namespace in imports)
        source += """import System.Globalization.*
import System.Time.*

public func Probe() {
    let hourly = Money(100m, Currency.USD) / Duration.FromTicks(36000000000L)
}
"""
        (consumer / "Probe.rvn").write_text(source)
        result = compile_project(project)
        if diagnostic is None:
            if result.returncode:
                raise RuntimeError(result.stdout)
        elif not result.returncode or diagnostic not in result.stdout:
            raise RuntimeError(result.stdout)
        elif diagnostic == "RAV0121" and result.stdout.count("static func /(") < 2:
            raise RuntimeError(result.stdout)
        print(f"{', '.join(imports) or '(no provider)'}: {diagnostic or 'compiled'}", flush=True)
