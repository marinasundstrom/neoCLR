"""Use the framework validation fixtures, HTTP client, milestones and negative gates."""
import collections
import hashlib
import json
import os
from pathlib import Path
import runpy
import sys

parent = Path(__file__).resolve().parents[1] / 'framework-flow'
sys.path.insert(0, str(parent))
harness = runpy.run_path(str(parent / 'qualify.py'))
work = harness['args'].work
reference = {}
measurements = []


def trial(case, mode, alloc=False, detail=False, bad=False, identity=False):
    env = {'NEOCLR_FLOW_TRIAL': 'direct', 'NEOCLR_SOURCE_ROWS': mode}
    if identity:
        env.update(NEOCLR_SOURCE_ROWS="borrow", NEOCLR_REFERENCE_IDENTITY=mode)
    if detail:
        env['NEOCLR_SOURCE_DETAIL'] = '1'
    record = harness['run'](case, mode, alloc=alloc, bad=bad, overrides=env)
    n = len(measurements)
    lines = (work / f'{n:02}-{case}-{mode}.log').read_text().splitlines()
    publications = [line for line in lines if line.startswith('ENTRY_PUBLISHED ')]
    digest = hashlib.sha256('\n'.join(publications).encode()).hexdigest()
    outcome = record.get('report'), record.get('error'), digest, record.get('constructors')
    assert reference.setdefault(case, outcome) == outcome
    if case in harness['expected_failures']:
        assert outcome[1] == harness['expected_failures'][case]['error']
    phases = collections.defaultdict(list)
    for line in lines:
        if line.startswith(('SOURCE_PHASE ', 'SOURCE_ROWS ', 'SOURCE_RESOLVE ')):
            words = line.split()
            phases[words[1]].append(words[:1] + words[2:])
    if identity and detail:
        counts = [list(map(int, line.split()[2:])) for line in lines if line.startswith("IDENTITY_COUNTS ")]
        record["identity_counts"] = [sum(row) for row in zip(*counts)]
    measurements.append(dict(record, detail=detail, publications=digest, phases=phases))
    (work / 'measurements.json').write_text(json.dumps(measurements))


if __name__ == "__main__":
    for order in [('control','borrow'), ('borrow','control'), ('control','borrow')]:
        for mode in order:
            trial('base', mode)
    if os.environ.get('SOURCE_ROWS_TIMING_ONLY') == '1':
        sys.exit(0)
    trial('base', 'audit')
    for mode in ('control','borrow'):
        trial('base', mode, alloc=True)
        trial('base', mode, alloc=True, detail=True)
    for case in ('constructor','binding','shifted','body','dependency'):
        for mode in ('control','borrow'):
            trial(case, mode)
    for case in ('typed-error','competing-errors', *harness['expected_failures']):
        for mode in ('control','borrow'):
            trial(case, mode, bad=True)
