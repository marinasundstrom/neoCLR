"""Run the Process suite and forwarding sample against a development bundle."""
import argparse
import os
from pathlib import Path
import subprocess
import sys
import tempfile

ROOT = Path(__file__).resolve().parents[3]
parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("--bundle", type=Path, required=True)
parser.add_argument("--compiler", type=Path, required=True, help="Raven rvnc.dll")
parser.add_argument("--runtime", type=Path, required=True)
parser.add_argument("--jit-host", type=Path, required=True)
parser.add_argument("--jit-compiler", type=Path, required=True)
parser.add_argument("--jit-mode", choices=("jit", "closed-jit"), default="jit",
                    help="JIT engine with a child-process host binding")
args = parser.parse_args()
bundle = args.bundle.resolve()
lib = bundle / "lib"
projects = [
    ROOT / "samples/process/ProcessDemo.rvnproj",
    Path(__file__).parent / "ProcessTests/ProcessTests.rvnproj",
]
env = dict(os.environ, NeoClrBundleRoot=str(bundle))
for project in projects:
    subprocess.run(["dotnet", args.compiler, "neoclr", "--project", project], env=env, check=True)

def execute(project, mode, arguments, stdin=""):
    assembly = project.parent / "bin/neoclr" / (project.stem + ".dll")
    command = [args.runtime, "run", assembly, "--execution", mode,
               "--system", lib / "System.runtime.neox", "--object-root", lib / "System.Runtime.dll",
               "--module", lib / "System.Runtime.dll", "--module", lib / "System.Diagnostics.Process.dll"]
    if project == projects[1]:
        command.extend(["--module", assembly.parent / "Neo.Testing.dll"])
    if mode != "interpreter":
        command.extend(["--jit-host", args.jit_host, "--jit-compiler", args.jit_compiler])
    else:
        command.extend(["--instructions", "100000000"])
    return subprocess.run([*command, "--", *arguments], input=stdin, capture_output=True,
                          text=True, timeout=400)

with tempfile.TemporaryDirectory() as temporary:
    for mode in ("interpreter", args.jit_mode):
        script = ("import sys; print(repr(sys.argv[1:])); print(input()); "
                  "print('child stderr', file=sys.stderr); sys.exit(7)")
        demo = execute(projects[0], mode, [sys.executable, "-c", script, "hello world", "", "雪"],
                       stdin="child stdin\n")
        if (demo.returncode != 7 or "['hello world', '', '雪']" not in demo.stdout
                or "child stdin" not in demo.stdout or "child stderr" not in demo.stderr):
            sys.exit(f"{mode} forwarding failed: {demo}")
        if os.name == "posix":
            import signal
            signaled = execute(projects[0], mode, [sys.executable, "-c",
                               "import os, signal; os.kill(os.getpid(), signal.SIGTERM)"])
            if signaled.returncode != 1 or f"signal {int(signal.SIGTERM)}" not in signaled.stdout:
                sys.exit(f"{mode} signal reporting failed: {signaled}")
        suite = execute(projects[1], mode, [sys.executable, str(Path(temporary).resolve())])
        if suite.returncode != 0 or "Tests: 3, passed: 3, failed: 0, skipped: 0" not in suite.stdout:
            sys.exit(f"{mode} lifecycle checks failed: {suite}")
        print(f"{mode}: inherited streams, argv, exit status and lifecycle passed", flush=True)
