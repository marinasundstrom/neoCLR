"""Replay the JIT await-runner controls, recording raw external-clock samples."""
import argparse
import itertools
import json
from pathlib import Path
import random
import sys

sys.path.insert(0, str(Path(__file__).resolve().parents[2] / "framework"))
from process import Guest, RETENTION_WARNING
from runner import sample

CASES = ("await.completed", "await.pending")


def intervals(command, order, count, trace):
    markers = [b"NEOBENCH/1 BEGIN"]
    if trace:
        markers.extend([b"ENTER", b"LOOP", b"CHECKED", b"EXIT"])
    markers.append(b"NEOBENCH/1 END")
    guest = Guest([*command, *order, *order], timeout=140)
    rows = []
    try:
        for index, arm in enumerate([*order, *order]):
            guest.line(b"NEOBENCH/1 READY")
            times = [guest.line(marker)[1] for marker in markers]
            guest.line(str(count).encode())
            row = dict(arm=arm, passIndex=index // len(order), position=index % len(order),
                       batchSeconds=times[-1] - times[0])
            if trace:
                # The guest counts the warmup but sums payload ticks only for measured operations.
                guest.line(str(count + 1).encode())
                row["payload"] = int(guest.line()[0]) / 10_000_000
                for name, start, end in zip(("entry", "startClock", "body", "stopClock", "completion"),
                                            times, times[1:]):
                    row[name] = end - start
            rows.append(row)
        guest.finish(allowed_stderr=(b"", RETENTION_WARNING))
        if len(guest.output) != len(rows) * (len(markers) + (4 if trace else 2)):
            raise ValueError("Unexpected trailing probe output")
        return rows
    finally:
        guest.close()


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--sdk", type=Path, required=True)
    parser.add_argument("--output", type=Path, required=True)
    modes = parser.add_subparsers(dest="mode", required=True)
    for name in ("ablation", "edges"):
        modes.add_parser(name).add_argument("probe", type=Path)
    for mode, names in (("replicate", ("direct", "stock")), ("confirm", ("direct", "stock", "candidate")),
                        ("verify", ("stock", "candidate"))):
        compare = modes.add_parser(mode)
        for name in names:
            compare.add_argument(name, type=Path)
    args = parser.parse_args()
    sdk = args.sdk.resolve()

    def command(assembly):
        return [sdk / "bin/neoclr", "run", assembly.resolve(), "--execution", "jit",
                "--jit-compiler", sdk / "bin/neoclr-codegen", "--instructions", "2000000000", "--"]

    # Every line is one complete, checksum-verified sample. Refuse to overwrite a run.
    with args.output.open("x") as output:
        def record(block, case, count, row):
            print(json.dumps(dict(block=block, case=case, count=count, **row)), file=output, flush=True)

        if args.mode == "replicate":
            # Use the original worker manifests' flags for the historical comparison.
            for block in range(6):
                for case in (CASES if block % 2 == 0 else CASES[::-1]):
                    for arm in (("direct", "stock") if block % 2 == 0 else ("stock", "direct")):
                        flags = (["--instructions", "2000000000"] if arm == "direct" else
                                 ["--jit-compiler", sdk / "bin/neoclr-codegen"])
                        cmd = [sdk / "bin/neoclr", "run", getattr(args, arm).resolve(), "--execution", "jit"]
                        result = sample([*cmd, *flags, "--", case, "1", "4"], 4, mode="jit")
                        record(block, case, 4, dict(arm=arm, **result))
            return

        if args.mode == "confirm":
            orders = list(itertools.permutations(("direct", "stock", "candidate")))
            random.Random(5843).shuffle(orders)
            for block, order in enumerate(orders):
                for case in (CASES if block % 2 == 0 else CASES[::-1]):
                    for arm in order:
                        result = sample([*command(getattr(args, arm)), case, "1", "4"], 4, mode="jit")
                        record(block, case, 4, dict(arm=arm, **result))
            return

        if args.mode == "verify":
            for block in range(8):
                for case in (CASES if block % 4 < 2 else CASES[::-1]):
                    for arm in (("stock", "candidate") if block % 2 == 0 else ("candidate", "stock")):
                        cmd = command(getattr(args, arm))
                        result = sample([*cmd, case, "1", "4"], 4, mode="jit")
                        record(block, case, 4, dict(arm=arm, **result))
            return

        trace = args.mode == "edges"
        arms = ("direct", "stock", "bare", "inline")
        for block in range(6 if trace else 8):
            if trace:
                order = arms[:2] if block % 2 == 0 else arms[:2][::-1]
                jobs = [(case, 4) for case in CASES]
            else:
                order = [arms[(block + col) % 4] for col in (0, 1, 3, 2)]
                jobs = [(case, n) for case in (*CASES, "Empty")
                        for n in (4, 64 if case == "Empty" else 16)]
                random.Random(5701 + block).shuffle(jobs)
            for case, count in jobs:
                cmd = [*command(args.probe), case, str(count)]
                for row in intervals(cmd, order, count, trace):
                    record(block, case, count, row)


if __name__ == "__main__":
    main()
