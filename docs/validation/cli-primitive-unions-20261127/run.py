from pathlib import Path
import hashlib
import json
import os
import shutil
import subprocess

root = Path.cwd()
out = root / "target/cli-primitive-unions-20261127"
out.mkdir(parents=True, exist_ok=True)
driver = root.parent / "Raven/src/Raven.Compiler/bin/Debug/net10.0/rvnc.dll"
source = root / "samples/metadata-forwarding/primitive-unions/Consumer.rvn"
core = root / "target/cli-method-bounds-20261121/full-core/bin/neoclr/System.Runtime.dll"
native_core = root / "runtime/System.Runtime/src/System.Runtime/bin/neoclr/System.Runtime.dll"
seed = root / "target/cli-full-core-qualification-20261126/Seed.neoil"
host = root / "target/structural-value-20261114/staging-final/bundle/bin/neoclr-jit-host.dylib"
env = dict(os.environ, DOTNET_ROOT="/Users/robert/.dotnet")
results = []
artifacts = [source, driver, core, native_core, seed, host, root / "target/debug/neoclr", root / "target/debug/neoclr-codegen"]

def run(name, command, expected):
    command = [str(x) for x in command]
    p = subprocess.run(command, capture_output=True, text=True, env=env)
    text = (p.stdout + p.stderr).rstrip()
    (out / (name + ".log")).write_text(text + "\n" if text else "")
    results.append(dict(name=name, command=command, exitCode=p.returncode))
    (out / "results.json").write_text(json.dumps(results, indent=2) + "\n")
    print(name, p.returncode, flush=True)
    assert p.returncode == expected, text
    return text

for ext in ["dll", "pdb"]:
    shutil.copy2(root / ("tools/metadata/NeoCLR.Metadata.Experimental/bin/Debug/net10.0/NeoCLR.Metadata.Experimental." + ext), driver.parent)
artifacts.append(driver.parent / "NeoCLR.Metadata.Experimental.dll")
run("Host", ["/Users/robert/.dotnet/dotnet", root / "tools/metadata/NeoCLR.Metadata.Experimental.Tests/bin/Debug/net10.0/NeoCLR.Metadata.Experimental.Tests.dll", "--extended-primitive-unions"], 0)
for fmt in ["Native", "ExtendedCli"]:
    folder = out / fmt
    folder.mkdir(exist_ok=True)
    project = folder / "Consumer.rvnproj"
    template = (root / "docs/validation/cli-function-unions-20261127/Consumer.rvnproj").read_text()
    template = template.replace(str(root / "samples/metadata-forwarding/function-unions/Consumer.rvn"), str(source)).replace(">ExtendedCli<", ">" + fmt + "<")
    project.write_text(template)
    run(fmt + "Compile", ["/Users/robert/.dotnet/dotnet", driver, "neoclr", "--project", project], 0)
    app = folder / "bin/neoclr/Consumer.dll"
    artifacts.append(app)
    selected_core = native_core if fmt == "Native" else core
    for engine in ["interpreter", "jit"]:
        cmd = [root / "target/debug/neoclr", "run", app, "--module", selected_core, "--system", seed, "--object-root", selected_core, "--execution", engine]
        if engine == "jit": cmd += ["--jit-compiler", root / "target/debug/neoclr-codegen", "--jit-host", host]
        else: cmd += ["--show-result"]
        run(fmt + "-" + engine, cmd, 42)
run("DotNetCompile", ["/Users/robert/.dotnet/dotnet", driver, "--framework", "net10.0", "--output-type", "console", "-o", out / "DotNet.dll", source], 0)
raven_core = root.parent / "Raven/src/Raven.Core/bin/Debug/net10.0/Raven.Core.dll"
shutil.copy2(raven_core, out / "Raven.Core.dll")
artifacts += [raven_core, out / "DotNet.dll"]
# Retain the complete source control, including the known Raven native-integer IL gap.
full_control = run("DotNetRun", ["/Users/robert/.dotnet/dotnet", out / "DotNet.dll"], -6)
assert "BadImageFormatException" in full_control and "Test_nint" in full_control
subset = out / "DotNetSubset.rvn"
subset.write_text(source.read_text().replace("Test_nint() + Test_nuint()", "2"))
run("DotNetSubsetCompile", ["/Users/robert/.dotnet/dotnet", driver, "--framework", "net10.0", "--output-type", "console", "-o", out / "DotNetSubset.dll", subset], 0)
run("DotNetSubsetRun", ["/Users/robert/.dotnet/dotnet", out / "DotNetSubset.dll"], 42)
artifacts += [subset, out / "DotNetSubset.dll"]
(out / "hashes.json").write_text(json.dumps({str(p): hashlib.sha256(p.read_bytes()).hexdigest() for p in artifacts}, indent=2) + "\n")
