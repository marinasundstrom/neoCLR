"""Measure one selected Shipping option in fresh demand-driven JIT processes."""
import argparse
import csv
from concurrent.futures import ThreadPoolExecutor
from html.parser import HTMLParser
from pathlib import Path
import re
import subprocess
import sys
import tempfile


HERE = Path(__file__).resolve().parent
MODES = ("library", "library-detached", "facade", "detached")


class PriceOptions(HTMLParser):
    def __init__(self):
        super().__init__()
        self.in_select = False
        self.count = 0
        self.selected = []

    def handle_starttag(self, tag, attrs):
        attributes = dict(attrs)
        if tag == "select":
            self.in_select = attributes.get("id") == "priceUnit"
        if tag == "option" and self.in_select:
            self.count += 1
            if "selected" in attributes:
                self.selected.append(attributes.get("value"))

    def handle_endtag(self, tag):
        if tag == "select":
            self.in_select = False


def fixture(extra):
    source = (HERE.parent / "shipping.html").read_bytes()
    marker = b'<option value="lb" selected>pound</option>'
    assert source.count(marker) == 1
    options = "".join(f'<option value="x{i:04}">Unit {i:04}</option>' for i in range(extra))
    source = source.replace(marker, options.encode() + marker)
    check = PriceOptions()
    check.feed(source.decode())
    assert check.count == extra + 2 and check.selected == ["lb"]
    assert len(source) <= 65536
    return source


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    for name in ("cli", "compiler", "host", "lib"):
        parser.add_argument("--" + name, type=Path, required=True)
    parser.add_argument("--assembly", type=Path, default=HERE / "bin/neoclr/Retention.dll",
                        help="Retention assembly compiled against the selected libraries")
    parser.add_argument("--sizes", nargs="+", type=int, default=[0, 256, 1024])
    parser.add_argument("--modes", nargs="+", choices=(*MODES, "eager"), default=MODES)
    parser.add_argument("--repeats", type=int, default=2)
    args = parser.parse_args()
    lib = args.lib.resolve()
    command = [args.cli.resolve(), "run", args.assembly.resolve(),
               "--execution", "jit", "--jit-compiler", args.compiler.resolve(),
               "--jit-host", args.host.resolve(), "--instructions", "2000000000",
               "--system", lib / "System.runtime.neox", "--object-root", lib / "System.Runtime.dll"]
    for module in ("Runtime", "Data", "Networking", "Web"):
        command.extend(["--module", lib / f"System.{module}.dll"])
    output = csv.writer(sys.stdout, lineterminator="\n")
    output.writerow(["price_options", "form_bytes", "mode", "run", "released_objects", "released_bytes"])
    with tempfile.TemporaryDirectory() as work:
        for extra in args.sizes:
            source = fixture(extra)
            (Path(work) / "form.html").write_bytes(source)
            def measure(mode):
                # Preserve the original CLI spelling for the public parser workload.
                guest_mode = "library" if mode == "eager" else mode
                proc = subprocess.run([*command, "--", guest_mode], cwd=work, text=True,
                                      capture_output=True, timeout=600)
                sweeps = re.findall(r"^retention-sweep (\d+) (\d+)$", proc.stderr, re.M)
                if proc.returncode or len(sweeps) != 3 or sweeps[-1] != ("0", "0"):
                    raise RuntimeError(f"{extra=} {mode=} {proc.returncode=}\n{proc.stderr[-4000:]}")
                objects, size = map(int, sweeps[1])
                assert objects > 0 and size > 0
                return mode, objects, size

            with ThreadPoolExecutor(max_workers=len(MODES)) as pool:
                for run in range(1, args.repeats + 1):
                    for mode, objects, size in pool.map(measure, args.modes):
                        output.writerow([extra + 2, len(source), mode, run, objects, size])
                        sys.stdout.flush()


if __name__ == "__main__":
    main()
