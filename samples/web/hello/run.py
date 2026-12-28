"""Build and serve the greeting using the SDK selected by NeoClrBundleRoot."""
import json
import os
from pathlib import Path
import subprocess

if not os.environ.get("NeoClrBundleRoot"):
    raise SystemExit("Set NeoClrBundleRoot to the path of your neoCLR SDK.")

sdk = Path(os.environ["NeoClrBundleRoot"]).resolve()
os.environ["NeoClrBundleRoot"] = str(sdk)
os.chdir(Path(__file__).resolve().parent)
manifest = json.loads((sdk / "manifest.json").read_text())
subprocess.run(["dotnet", sdk / "sdk/tools/rvnc/rvnc.dll", "neoclr",
                "--project", "WebHello.rvnproj"], check=True)

runtime = sdk / manifest["runtime"]
command = [runtime, "run", "bin/neoclr/WebHello.dll", "--execution", "interpreter", "--instructions", "2000000000",
           "--system", sdk / manifest["runtimeSeed"], "--object-root", sdk / manifest["objectRoot"]]
for module in manifest["modules"]:
    command.extend(["--module", sdk / module])
os.execv(runtime, command)
