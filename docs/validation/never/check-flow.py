"""Run each case against a built Flow.rvnproj using a neoCLR run command or an AOT executable."""

import subprocess
import sys


def main(command):
    native = command[:1] == ["--native"]
    if native:
        command = command[1:]
    if not command:
        sys.exit("usage: python3 check-flow.py [--native] command [args...]")
    cases = {
        "match-return": ["returning arm", "continued true"],
        "match-stop": ["stop"],
        "and-skip": ["left", "continued false"],
        "and-stop": ["left", "stop"],
        "or-skip": ["left", "continued true"],
        "or-stop": ["left", "stop"],
        "branch-skip": ["ordinary branch", "continued true"],
        "branch-stop": ["stop"],
    }
    arguments = command if native else [*command, "--"]
    for mode, expected in cases.items():
        result = subprocess.run([*arguments, mode], capture_output=True, text=True)
        errors = result.stderr.rstrip("\n").splitlines()
        if errors:
            errors[0] = errors[0].removeprefix("neoclr-codegen: ")
        terminal = expected[-1] == "stop"
        fault = ["UserFault: flow probe"] if terminal else []
        if (result.returncode != int(terminal) or result.stdout.splitlines() != expected
                or errors[:len(fault)] != fault
                or any(not line.startswith("   at ") for line in errors[len(fault):])
                or (errors and not terminal)):
            sys.exit(f"{mode}: exit {result.returncode}\n{result.stdout}{result.stderr}")
        print(f"{mode} passed")


if __name__ == "__main__":
    main(sys.argv[1:])
