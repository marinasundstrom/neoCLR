"""Count exact repeated vm::resolve requests within each immutable validation input."""
import argparse
import json
from pathlib import Path
import subprocess
import sys

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
from run import command, sha


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    for key in ('out', 'sdk', 'codegen', 'host', 'results'):
        parser.add_argument('--'+key, type=Path, required=True)
    args = parser.parse_args()
    cases = {}
    for engine in ('eager', 'lazy'):
        cmd, env = command(args, 'entry', engine, 0)
        run = subprocess.run(cmd, env=env, capture_output=True, text=True, check=True)
        assert not run.stdout
        rows = []
        for line in run.stderr.splitlines():
            if line.startswith('RESOLVE_AUDIT '):
                _, scope, *counts = line.split()
                rows.append([scope, *map(int, counts)])
        assert any(row[1] > 1000 and row[2] > row[3] for row in rows)
        cases[engine] = rows
    assert cases['eager'] == cases['lazy']
    args.results.write_text(json.dumps(dict(executable_sha256=sha(args.codegen),
        columns=['scope','input_functions','requests','distinct','with_definition','distinct_with_definition'],
        cases=cases), indent=2)+'\n')
