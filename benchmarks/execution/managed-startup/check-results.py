"""Fail on incomplete pairings, negative intervals or inconsistent diagnostic counts."""
from pathlib import Path
import sys
from run import CASES, POLICIES, WEB
from summarize import rows

def check(folder):
    timing = [*rows(folder/'console.jsonl'),*rows(folder/'web.jsonl')]
    profiles = rows(folder/'profiles.jsonl')
    policies = [*POLICIES,'lazy','eager']
    assert len(timing)==len(CASES)*len(policies)*3
    assert len(profiles)==len(CASES)*len(policies)
    for case in CASES:
        for policy in policies:
            group = [r for r in timing if r['case']==case and r['policy']==policy]
            assert [r['round'] for r in group]==[0,1,2]
            for r in group:
                assert r['warmup']==(r['round']==0)
                assert r['elapsed_s']>0 and r['user_s']>0 and r['peak_rss_bytes']>0
                if case in WEB:
                    assert 0<r['listener_s']<r['response_s']<r['second_response_s']<r['elapsed_s']
            [p] = [r for r in profiles if r['case']==case and r['policy']==policy]
            if policy in POLICIES:
                e=p['events']
                assert e['lost']==0 and sum(e['byModule'].values())==e['jitStarts']
                assert e['emittedBytes']>0 and p['counters']['allocated_bytes']>0
                if case in WEB:
                    assert len(e['phases'])==3
            else:
                r=p['total']
                assert r['compiled']['managed']['count']>0
                assert r['allocations_to_entry']['calls']>0
                assert all(i>0 for i in r['phase_s']['select'])
                if policy=='lazy':
                    assert r['requests']==r['compiled']['managed']['count']
                    assert 0<r['queue_s']+r['reply_s']<r['wait_s']
                if case in WEB:
                    assert p['managed_entry_to_listener_s']>0
    controls = rows(folder/'counter-only.jsonl')
    assert {(r['case'],r['policy']) for r in controls} == {(c,p) for c in CASES for p in ('default','no-r2r')}
    assert len(controls)==14 and all(r['counters']['jit_count']>0 for r in controls)
    native = rows(folder/'native-cpu.jsonl')
    assert len(native)==2 and {r['policy'] for r in native}=={'default','no-r2r'}
    for r in native:
        counts=r['counts']
        assert 0<counts['includes_clrjit_ns']<=counts['running_ns']==sum(r['leaf_image_ns'].values())
    print(f'{len(timing)} timing processes and {len(profiles)} diagnostic processes verified')
if __name__=='__main__':
    check(Path(sys.argv[1]))
