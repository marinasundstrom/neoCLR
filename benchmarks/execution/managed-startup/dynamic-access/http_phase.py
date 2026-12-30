"""Fresh HTTP load sets stopped at the analysis boundary for paired CPU comparisons."""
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
    with args.results.open('x') as out:
        print(json.dumps(dict(executable_sha256=sha(args.codegen))), file=out)
        reference = None
        for i in range(5):  # Warm-up then four alternated pairs.
            for engine in (('eager','lazy') if i % 2 == 0 else ('lazy','eager')):
                first = bool((i + (engine == 'lazy')) % 2)
                for borrow in (first, not first):
                    cmd, env = command(args, 'http', engine, 0)
                    env['DAM_STOP'] = '1'
                    env.pop('DAM_BORROW', None)
                    if borrow:
                        env['DAM_BORROW'] = '1'
                    run = subprocess.run(cmd, env=env, capture_output=True, text=True, check=True)
                    phase, = [l.split()[3:] for l in run.stderr.splitlines() if l.startswith('LINK_PHASE dam analyze ')]
                    report, = [l for l in run.stderr.splitlines() if l.startswith('DAM_RESULT ')]
                    if reference is None:
                        reference = report
                    assert report == reference
                    if i:
                        print(json.dumps(dict(round=i, engine=engine, borrow=borrow,
                                              phase=list(map(int,phase)))), file=out, flush=True)
