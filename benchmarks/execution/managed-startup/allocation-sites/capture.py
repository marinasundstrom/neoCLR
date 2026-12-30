"""Capture request-byte and call-weighted allocation stacks in fresh processes."""
import argparse
from pathlib import Path
import subprocess
import sys

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
from run import EXPECTED, command


def main(args):
    args.stacks.mkdir(exist_ok=True)
    for case, engine, offset, extra in [
        ('entry', 'eager', 73013, False),
        ('entry', 'lazy', 359227, False),
        ('entry', 'lazy', 73013, True),
        ('hello', 'lazy', 73013, False),
        ('collections', 'lazy', 73013, False),
        ('reflection', 'lazy', 73013, False),
    ]:
        name = f'{case}-{engine}' + ('-extra' if extra else '')
        cmd, env = command(args, case, engine, 0)
        if extra:
            cmd.extend(['--module', str(args.sdk/'lib/Neo.DependencyInjection.Abstractions.dll')])
        env.update(SITE_OFFSET=str(offset), SITE_OUTPUT=str(args.stacks/(name+'.stacks')))
        result = subprocess.run(cmd, env=env, capture_output=True, text=True, check=True)
        assert result.stdout.splitlines() == EXPECTED[case].splitlines(), result
        print(name, flush=True)


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    for key in ('out', 'sdk', 'codegen', 'host', 'stacks'):
        parser.add_argument('--'+key, type=Path, required=True)
    main(parser.parse_args())
