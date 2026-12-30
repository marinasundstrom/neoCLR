"""Generate comparison tables from complete, independently recorded timing and diagnostic runs."""
import json
from pathlib import Path
from statistics import median
import sys
from run import CASES, POLICIES, WEB

def rows(path):
    return [json.loads(l) for l in path.read_text().splitlines()]

def table(headers):
    print('| '+' | '.join(headers)+' |')
    print('| '+' | '.join('---' for _ in headers)+' |')

def line(values):
    print('| '+' | '.join(map(str,values))+' |')

def report(timings,profiles):
    policies = [*POLICIES,'lazy','eager']
    print('# Local startup measurements\n')
    print('Elapsed seconds from process launch through verified exit (console) or first verified response (HTTP). Each cell is the median of two measured processes.\n')
    table(['Case',*policies])
    for case in CASES:
        values = [case]
        for policy in policies:
            group = [r for r in timings if r['case']==case and r['policy']==policy]
            if sorted(r['round'] for r in group) != [0,1,2]:
                raise ValueError(f'Incomplete trials for {case} {policy}')
            field = 'response_s' if case in WEB else 'elapsed_s'
            values.append(f"{median(r[field] for r in group if not r['warmup']):.3f}")
        line(values)
    print('\n## Process cost\n')
    print('Median process CPU seconds (user + system), followed by process peak RSS in MiB, through exit. Server CPU includes both requests and shutdown. Raw rows preserve both repetitions and every policy.\n')
    table(['Case','CoreCLR default','neoCLR lazy','neoCLR eager'])
    for case in CASES:
        values = [case]
        for policy in ('default','lazy','eager'):
            rs = [r for r in timings if r['case']==case and r['policy']==policy and not r['warmup']]
            cpu = median(r['user_s']+r['system_s'] for r in rs)
            rss = median(r['peak_rss_bytes'] for r in rs)/2**20
            values.append(f'{cpu:.3f} / {rss:.0f}')
        line(values)
    print('\n## Request milestones\n')
    print('Median seconds for each observed interval. The two request intervals include one local process sample taken after the preceding marker.\n')
    table(['Case','Policy','Launch to listener','Listener to first verified response','First to second verified response'])
    for case in WEB:
        for policy in ('default','no-r2r','lazy','eager'):
            rs = [r for r in timings if r['case']==case and r['policy']==policy and not r['warmup']]
            line([case, policy,
                  f"{median(r['listener_s'] for r in rs):.3f}",
                  f"{median(r['response_s']-r['listener_s'] for r in rs):.3f}",
                  f"{median(r['second_response_s']-r['response_s'] for r in rs):.3f}"])
    print('\n## Compilation work\n')
    print('Separate diagnostic launches. CoreCLR cells show JIT method-load count and KiB of generated code. neoCLR cells show managed body count, emitted KiB including helpers and trampolines, and Cranelift thread CPU seconds. Server totals include both requests.\n')
    table(['Case','CoreCLR default','CoreCLR without R2R','neoCLR lazy','neoCLR eager'])
    for case in CASES:
        values = [case]
        for policy in ('default','no-r2r','lazy','eager'):
            [r] = [r for r in profiles if r['case']==case and r['policy']==policy]
            if 'events' in r:
                values.append(f"{r['events']['emitted']:,} / {r['events']['emittedBytes']/1024:.1f}")
            else:
                g = r['total']['compiled']
                values.append(f"{g['managed']['count']:,} / {sum(i['bytes'] for i in g.values())/1024:.1f} / {sum(i['cpu_ns'] for i in g.values())*1e-9:.3f}")
        line(values)
    print('\n## Linking and first-use work\n')
    print('Seconds elapsed in the diagnostic build. Specialization is included in linking. Queue plus reply is measured handoff time. Caller wait also includes lowering, compilation, import checks and publication.\n')
    table(['Case (lazy)','Metadata load','Link and verify','Specialize','IL lowering','Publish','Handoff','Caller wait'])
    for case in CASES:
        [row] = [r for r in profiles if r['case']==case and r['policy']=='lazy']
        s=row['total']
        ph=s['phase_s']
        line([case,*[f'{x:.3f}' for x in [sum(ph['load']),sum(ph['select']),sum(ph.get('specialize',[])),
                                         s['lower_s'],s['publish_s'],s['queue_s']+s['reply_s'],s['wait_s']]]])

if __name__ == '__main__':
    folder = Path(sys.argv[1])
    report(rows(folder/'console.jsonl')+rows(folder/'web.jsonl'),rows(folder/'profiles.jsonl'))
