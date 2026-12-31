"""Aggregate source phase counters. Keep timing and instrumented allocations separate."""
import argparse
import collections
import json
import hashlib
from pathlib import Path


def summarize(run, module=None):
    total = collections.defaultdict(lambda: [0]*5)
    sources = {}
    for source, rows in run['phases'].items():
        if module and source != module:
            continue
        for tag, *columns in rows:
            if tag == 'SOURCE_ROWS':
                sources[source] = [*map(int, columns[:2]), columns[2] == 'true']
                continue
            phase, *counters = columns
            if tag == 'SOURCE_RESOLVE':
                phase = ['resolve_named','resolve_call','mapped_function_clone'][int(phase)]
            for i, n in enumerate(counters):
                total[phase][i] += int(n)
    return dict(total), sources


if __name__ == '__main__':
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument('--work',type=Path,required=True)
    p.add_argument('--output',type=Path,required=True)
    p.add_argument('--timing-work',type=Path,help='Independent serial timing repeat with matching binaries')
    args = p.parse_args()
    runs = json.loads((args.work/'measurements.json').read_text())
    output = {'fingerprints':json.loads((args.work/'fingerprints.json').read_text()),
              'phase_columns':['elapsed_ns','cpu_ns','allocation_calls','requested_bytes','net_live_requested_bytes'],
              'resolver_columns':['calls','elapsed_ns','cpu_ns','allocation_calls','requested_bytes'],
              'runs':[]}
    if any('identity_counts' in r for r in runs):
        output['identity_count_columns'] = ['borrowed', 'materialized', 'failed', 'function_mapper_clones']
    framework = 'NeoMetadata_FA566E42DA73C41D0ED223A539A12D10E8367B0894994E7B5C2FF433E6686E17'
    changed = list(args.work.glob('*/http/bin/neoclr/http.dll')) + [args.work/'sdk/lib/System.Runtime.dll']
    output['variant_sha256'] = {str(p.relative_to(args.work)):hashlib.sha256(p.read_bytes()).hexdigest() for p in sorted(changed)}
    history = json.loads((Path(__file__).resolve().parents[1]/'framework-flow/results.json').read_text())
    historical = {r['case']:r for r in history['runs'] if r['mode']=='direct'}
    for run in runs:
        old = historical[run['case']]
        assert old.get('report')==run.get('report') and old.get('error')==run.get('error')
        assert old['publication_digest']==run['publications']
        total, rows = summarize(run)
        framework_total, _ = summarize(run, framework)
        item = {k:v for k,v in run.items() if k not in ('phases','facts','witness','eligible_analysis')}
        if total:
            item['total'] = total
            item['framework'] = framework_total
        if run['mode']=='audit' and 'identity_count_columns' not in output:
            output['audit_rows'] = rows
        if run['alloc'] and not run['detail']:
            item['max_source_bytes_at_release'] = max((-summarize(run, m)[0]['release'][-1] for m in rows), default=0)
        output['runs'].append(item)
    if args.timing_work:
        assert output['fingerprints']==json.loads((args.timing_work/'fingerprints.json').read_text())
        output['timing_repeat']=[]
        baseline=next(r for r in output['runs'] if r['case']=='base')
        for r in json.loads((args.timing_work/'measurements.json').read_text()):
            assert r['report']==baseline['report'] and r['publications']==baseline['publications']
            total, _ = summarize(r)
            output['timing_repeat'].append(dict(mode=r['mode'],stages=r['stages'],total=total,cost=r['cost']))
    args.output.write_text(json.dumps(output,indent=2)+'\n')
