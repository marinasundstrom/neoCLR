"""Measure scoped first-selected lookups against the captured Shipping form."""
import argparse
import csv
import os
from pathlib import Path
import runpy
import shutil
import subprocess
import sys
import tempfile

HERE = Path(__file__).resolve().parent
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
    args = parser.parse_args()
    if (args.execution == "demand-jit") != bool(args.probe):
        parser.error("Use --probe with --execution demand-jit")
    methods = ("string", "parsed", "parse-only") if args.selector_reuse else METHODS
    sdk = Path(os.environ["NeoClrBundleRoot"]).resolve()
    lib = sdk / "lib"
    data = fixture(args.extra)
    writer = csv.writer(sys.stdout, lineterminator="\n")
    writer.writerow(["options", "bytes", "process", "round", "method", "ticks_100ns", "tracked_objects"])
    with tempfile.TemporaryDirectory() as directory:
        work = Path(directory)
        for name in ("TypedQuery.rvnproj", "Main.rvn", "Counters.rvn"):
            source = "SelectorReuse.rvn" if args.selector_reuse and name == "Main.rvn" else name
            shutil.copyfile(HERE / source, work / name)
        if args.execution != "interpreter":
            # The SDK JIT binds explicit collection but lacks the cumulative object counter.
            (work / "Counters.rvn").write_text(
                "import System.Runtime.*\nfunc Prepare() { GC.Collect() }\nfunc Allocations() -> long => -1L\n")
        subprocess.run([sdk / "bin/rvnc", "neoclr", "--project", work / "TypedQuery.rvnproj"],
                       cwd=work, stdout=sys.stderr, check=True)
        command = [sdk / "bin/neoclr", "run", work / "bin/neoclr/TypedQuery.dll",
                   "--execution", "interpreter" if args.execution == "interpreter" else "jit", "--system", lib / "System.runtime.neox",
                   "--object-root", lib / "System.Runtime.dll"]
        for name in ("System.Runtime", "System.Data", "System.Networking", "System.Web"):
            command.extend(["--module", lib / (name + ".dll")])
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
