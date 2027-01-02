"""Measure scoped first-selected lookups against the captured Shipping form."""
import argparse
import csv
import json
import os
from pathlib import Path
import runpy
import shutil
import subprocess
import sys
import tempfile

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parents[1] / "framework"))
from runner import run, sha

fixture = runpy.run_path(str(HERE.parent / "retention/measure.py"))["fixture"]
METHODS = ("Descendants<T>", "QuerySelector", "Options", "DefaultSelectedOptions")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--selector-reuse", action="store_true", help="Compare string and parsed lookups, and time parsing alone")
    parser.add_argument("--execution", choices=("interpreter", "jit", "demand-jit"), default="interpreter")
    parser.add_argument("--probe", nargs=3, type=Path, metavar=("CLI", "CODEGEN", "HOST"),
                        help="Demand-capable runtime and raised-budget compiler from ../retention")
    parser.add_argument("--extra", type=int, default=1024)
    parser.add_argument("--processes", type=int, default=3)
    parser.add_argument("--allocation-control", action="store_true", help="Run the rotating allocation/GC control and emit CSV")
    parser.add_argument("--output", type=Path, help="New Neo.Benchmarking JSON report path")
    parser.add_argument("--filter", help="Exact benchmark selector")
    args = parser.parse_args()
    control = args.allocation_control or args.execution == "demand-jit"
    if control and (args.output or args.filter):
        parser.error("--output and --filter apply to framework timing")
    if not control and args.processes < 3:
        parser.error("Framework timing requires at least three processes")
    family = "selector-reuse" if args.selector_reuse else "typed-query"
    output = (args.output or Path(f"{family}-{args.execution}.json")).resolve()
    if (args.execution == "demand-jit") != bool(args.probe):
        parser.error("Use --probe with --execution demand-jit")
    methods = ("string", "parsed", "parse-only") if args.selector_reuse else METHODS
    sdk = Path(os.environ["NeoClrBundleRoot"]).resolve()
    lib = sdk / "lib"
    data = fixture(args.extra)
    writer = csv.writer(sys.stdout, lineterminator="\n")
    if control:
        writer.writerow(["options", "bytes", "process", "round", "method", "ticks_100ns", "tracked_objects"])
    with tempfile.TemporaryDirectory() as directory:
        work = Path(directory)
        guest = "SelectorReuse.rvn" if args.selector_reuse else "Main.rvn"
        shutil.copyfile((HERE / "controls" if control else HERE) / guest, work / "Main.rvn")
        shutil.copyfile(HERE / "Lookup.rvn", work / "Lookup.rvn")
        shutil.copyfile(HERE / "TypedQuery.rvnproj", work / "TypedQuery.rvnproj")
        if control:
            if args.execution == "interpreter":
                shutil.copyfile(HERE / "Counters.rvn", work / "Counters.rvn")
            else:
                (work / "Counters.rvn").write_text(
                    "import System.Runtime.*\nfunc Prepare() { GC.Collect() }\nfunc Allocations() -> long => -1L\n")
        compiler = sdk / "sdk/tools/rvnc/rvnc.dll"
        compile_command = ["dotnet", compiler] if compiler.exists() else [sdk / "bin/rvnc"]
        subprocess.run([*compile_command, "neoclr", "--project", work / "TypedQuery.rvnproj"],
                       cwd=work, stdout=sys.stderr, check=True,
                       env={**os.environ, "AllocationControl": "true" if control else "false"})
        command = [sdk / "bin/neoclr", "run", work / "bin/neoclr/TypedQuery.dll",
                   "--execution", "interpreter" if args.execution == "interpreter" else "jit", "--system", lib / "System.runtime.neox",
                   "--object-root", lib / "System.Runtime.dll"]
        for name in ("System.Runtime", "System.Data", "System.Networking", "System.Web"):
            command.extend(["--module", lib / (name + ".dll")])
        if not control:
            command.extend(["--module", work / "bin/neoclr/Neo.Benchmarking.dll"])
        if args.execution == "demand-jit":
            cli, compiler, host = (p.resolve() for p in args.probe)
            command[0] = cli
            command.extend(["--jit-compiler", compiler, "--jit-host", host, "--instructions", "2000000000"])
        elif args.execution == "jit":
            command.extend(["--jit-compiler", sdk / "bin/neoclr-codegen",
                            "--jit-host", next((sdk / "bin").glob("*neoclr-jit-host.*"))])
        else:
            command.extend(["--instructions", "2000000000", "--array-elements", "1048576",
                            "--array-bytes", "268435456"])
        (work / "form.html").write_bytes(data)
        if not control:
            listing = subprocess.check_output([*command, "--", "--list"], cwd=work, text=True).splitlines()
            selectors = ["string", "parsed", "parse-only"] if args.selector_reuse else [
                "descendants", "selector", "options", "default-selected"]
            if listing != ["NEOBENCH/1 CASES", *selectors, "NEOBENCH/1 END"]:
                raise RuntimeError("Unexpected DOM benchmark inventory")
            inputs = [p for p in (work / "bin/neoclr").glob("*.dll")]
            inputs.extend([work / "form.html", work / "Main.rvn", work / "Lookup.rvn", work / "TypedQuery.rvnproj", HERE / "measure.py"])
            inputs.extend(Path(part) for part in command if Path(part).is_file())
            manifest = work / "manifest.json"
            manifest.write_text(json.dumps(dict(schemaVersion=1, cases=selectors,
                inputs={str(p): sha(p) for p in inputs}, commands={args.execution: list(map(str, command))})))
            previous = Path.cwd()
            try:
                os.chdir(work)
                run(manifest, output, rounds=args.processes, operations=1, warmups=1,
                    selected=args.filter, measurement="steady-state")
            finally:
                os.chdir(previous)
            return
        for process in range(1, args.processes + 1):
            result = subprocess.run(command, cwd=work, text=True, stdout=subprocess.PIPE, check=True)
            rows = list(csv.reader(result.stdout.splitlines()))
            expected = [(r, (r + step) % len(METHODS)) for r in range(1, 9) for step in range(len(METHODS))]
            if args.selector_reuse:
                expected = [(r, m) for r in range(1, 9) for m in (r % 2, (r + 1) % 2, 2)]
            if [(int(r), int(m)) for r, m, _, _ in rows] != expected:
                raise RuntimeError("Incomplete benchmark output")
            for rnd, mode, ticks, objects in rows:
                writer.writerow([args.extra + 2, len(data), process, rnd, methods[int(mode)], ticks,
                                 objects if args.execution == "interpreter" else ""])
            sys.stdout.flush()


if __name__ == "__main__":
    main()
