"""Compile and run the installed Echo sample on a Windows x64 host."""
import os
from pathlib import Path
import platform
import shutil
import subprocess
import sys
import tempfile

if sys.platform != "win32" or platform.machine().lower() not in ("amd64", "x86_64"):
    sys.exit("Windows x64 is required")
archive = Path(sys.argv[1]).resolve()
with tempfile.TemporaryDirectory(prefix="jit sdk ") as tmp:
    work = Path(tmp)
    subprocess.run(["tar", "-xzf", archive], cwd=work, check=True)
    sdk = work / "neoclr-win-x64"
    env = {k: v for k, v in os.environ.items() if not k.upper().startswith("NEOCLR")}
    env["NeoClrBundleRoot"] = str(sdk)
    env["PATH"] = str(sdk / "bin") + os.pathsep + env["PATH"]
    if (sdk / "sdk/frameworks").is_dir():
        subprocess.run([sys.executable, sdk / "sdk/frameworks/verify-framework-sdk.py", sdk], check=True)
    source = work / "Echo project"
    shutil.copytree(sdk / "samples/cli-arguments", source)
    subprocess.run([sdk / "sdk/bin/rvnc.cmd", "neoclr", "--project", source / "Echo.rvnproj",
                    "--no-build-references"], check=True, env=env, cwd=work, timeout=180)
    shutil.copy2(source / "bin/neoclr/Echo.dll", work)
    shutil.rmtree(source)
    arguments = ["two words", "", "café", "--interpreter", "--", "--gc"]
    expected = "".join(s + "\n" for s in arguments).encode("utf-8")
    for policy, trace in (([], False), (["--interpreter"], False), ([], True)):
        if trace:
            env["NEOCLR_DEMAND_TRACE"] = "1"
        result = subprocess.run([sdk / "bin/neoclr.exe", "run", *policy, "Echo.dll", "--", *arguments],
                                cwd=work, env=env, capture_output=True, timeout=240)
        if result.returncode or result.stdout != expected:
            sys.exit(f"Echo failed ({result.returncode}): {result.stdout!r} {result.stderr!r}")
        if trace:
            if b"MANAGED_ENTRY first native continuation returned" not in result.stderr:
                sys.exit("Expected native entry trace: " + repr(result.stderr))
        elif result.stderr:
            sys.exit("Unexpected stderr: " + repr(result.stderr))
    print("Default Windows x64 JIT preserved all six arguments and executed a native continuation.")
