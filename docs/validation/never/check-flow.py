"""Run each case against a built Flow.rvnproj using the supplied neoCLR run command."""

import subprocess
import sys


def main(command):
    if not command:
        sys.exit("usage: python3 check-flow.py neoclr run NeverFlow.dll [engine options]")
    cases = {
        "and-skip": ["left", "continued false"],
        "and-stop": ["left", "stop"],
        "or-skip": ["left", "continued true"],
        "or-stop": ["left", "stop"],
        "branch-skip": ["ordinary branch", "continued true"],
        "branch-stop": ["stop"],
    }
    for mode, expected in cases.items():
        result = subprocess.run([*command, "--", mode], capture_output=True, text=True)
        lines = (result.stdout + result.stderr).splitlines()
        terminal = expected[-1] == "stop"
        if terminal:
            expected = [*expected, "UserFault: flow probe"]
        trace = lines[len(expected):]
        if (result.returncode != int(terminal) or lines[:len(expected)] != expected
                or any(not line.startswith("   at ") for line in trace)
                or (trace and not terminal)):
            sys.exit(f"{mode}: exit {result.returncode}\n" + "\n".join(lines))
        print(f"{mode} passed")


if __name__ == "__main__":
    main(sys.argv[1:])
