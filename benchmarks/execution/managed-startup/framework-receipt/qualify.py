"""Serial macOS qualification. Use the private experimental codegen and its fixture tool."""
import argparse
import filecmp
import json
import os
from pathlib import Path
import platform
import subprocess
import sys
import tempfile
import time
sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
from run import command, EXPECTED, sha


def nonminimal_map(core):
    # Same CBOR map and field count. Only the integer encoding changes.
    image = bytearray(core.read_bytes())
    assert 0xa0 <= image[32] <= 0xb7
    image[32:33] = bytes([0xb8, image[32]-0xa0])
    for offset in (12, 28):
        size = int.from_bytes(image[offset:offset+4], 'little')
        image[offset:offset+4] = (size+1).to_bytes(4, 'little')
    return image


def run(args, work):
    cache = work / "cache"
    cache.mkdir(mode=0o700)
    receipt = cache / "framework.receipt"
    core = args.sdk / "lib/System.Runtime.dll"
    changed = work / "changed.dll"
    bad_app = work / "bad-app.dll"
    original_app = args.out / "entry/bin/neoclr/entry.dll"
    for kind, src, dest in [('dependency', core, changed), ('app', original_app, bad_app)]:
        subprocess.run([args.fixture, kind, src, dest], check=True)

    def invoke(engine, case='entry', mode='direct', dependency=None, audit=None,
               app=None, error=None, remove_binding=False):
        cmd, env = command(args, case, engine, 0)
        if dependency:
            cmd = [str(dependency) if x == str(core) else x for x in cmd]
        if app:
            cmd[3] = str(app)
        if mode != 'direct':
            env['FRAMEWORK_RECEIPT_DIR'] = str(cache)
        if audit:
            audit.mkdir(exist_ok=True)
            env['FRAMEWORK_AUDIT_DIR'] = str(audit)
        if remove_binding:
            cmd.remove('--bind-file-output')
        with tempfile.TemporaryFile() as output, tempfile.TemporaryFile() as trace:
            start = time.time_ns()
            p = subprocess.Popen(cmd, stdout=output, stderr=trace, env=env)
            _, status, usage = os.wait4(p.pid, 0)
            p.returncode = os.waitstatus_to_exitcode(status)
            output.seek(0)
            trace.seek(0)
            stdout, stderr = output.read(), trace.read().decode()
        if error:
            assert p.returncode and error in stderr and 'ENTRY ' not in stderr, (case, stderr)
            return
        assert not p.returncode and stdout.decode().splitlines() == EXPECTED[case].splitlines(), (cmd, stdout, stderr)
        marks = {s.split()[0]: s.split()[1:] for s in stderr.splitlines() if s}
        entry, cpu = marks['ENTRY']
        data = dict(engine=engine, case=case, mode=mode,
                    entry_s=(int(entry)-start)*1e-9, entry_cpu_s=float(cpu),
                    exit_cpu_s=usage.ru_utime+usage.ru_stime, peak_rss_bytes=usage.ru_maxrss,
                    alloc_calls=int(marks['ALLOC'][0]), alloc_bytes=int(marks['ALLOC'][1]),
                    load_cpu_s=float(marks['LOAD'][0]), load_s=float(marks['LOAD'][1]))
        if mode != 'direct':
            result, key, decode, total, wall = marks['RECEIPT']
            assert result == mode, (result, mode)
            data.update(key_lookup_cpu_s=float(key), framework_decode_cpu_s=float(decode),
                        receipt_phase_cpu_s=float(total), receipt_phase_s=float(wall))
        return data

    audits = []
    def compare(engine, case, dep=None):
        left, right = work/'direct', work/'cached'
        invoke(engine, case, dependency=dep, audit=left)
        invoke(engine, case, 'hit', dep, right)
        hashes = {}
        for file in ('module.neox', 'report.json'):
            assert filecmp.cmp(left/file, right/file, shallow=False)
            hashes[file] = sha(left/file)
        audits.append(dict(engine=engine, case=case, changed=bool(dep), **hashes))

    samples = []
    for engine in ('eager', 'lazy'):
        receipt.unlink(missing_ok=True)
        invoke(engine)
        invoke(engine, mode='built')
        original = receipt.read_bytes()
        for round_no in range(args.repeats):
            modes = ['direct', 'empty', 'hit', 'changed']
            if round_no % 2:
                modes.reverse()
            for scenario in modes:
                dep = changed if scenario == 'changed' else None
                if scenario == 'empty':
                    receipt.unlink(missing_ok=True)
                elif scenario in ('changed', 'hit'):
                    receipt.write_bytes(original)
                sample = invoke(engine, mode={'empty':'built','changed':'built'}.get(scenario, scenario), dependency=dep)
                samples.append(dict(round=round_no+1, scenario=scenario, **sample))
        receipt.write_bytes(original)
        for case in ('entry', 'hello', 'collections', 'reflection'):
            compare(engine, case)
            assert receipt.read_bytes() == original
        invoke(engine, mode='built', dependency=changed)
        compare(engine, 'entry', changed)
        invoke(engine, mode='built')
        invoke(engine, mode='built', remove_binding=True)
        invoke(engine, mode='built')
        invoke(engine, mode='hit', app=bad_app, error='stack')
        damaged = work/'damaged.dll'
        data = bytearray(core.read_bytes())
        data[32] = 0xff
        damaged.write_bytes(data)
        invoke(engine, mode='built', dependency=damaged, error='invalid')
        assert receipt.read_bytes() == original
        damaged.write_bytes(nonminimal_map(core))
        invoke(engine, mode='built', dependency=damaged, error='nonminimal argument')
        assert receipt.read_bytes() == original
        receipt.write_bytes(b'wrong')
        invoke(engine, mode='hit', error='invalid framework receipt')
        receipt.write_bytes(b'XXXXXXXX'+original[8:])
        invoke(engine, mode='hit', error='incompatible framework receipt')
        receipt.write_bytes(original)
        print(engine, 'complete', flush=True)
    inputs = [args.codegen, args.host, core, args.sdk/'lib/System.runtime.neox', changed]
    inputs += [args.out / case / 'bin/neoclr' / (case+'.dll') for case in ('entry','hello','collections','reflection')]
    return dict(host=platform.platform(), fingerprints={p.name:sha(p) for p in inputs}, artifact_bytes=len(original),
                audits=audits, samples=samples)


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    for name in ('out', 'sdk', 'codegen', 'host', 'fixture', 'results'):
        parser.add_argument('--'+name, required=True, type=Path)
    parser.add_argument('--repeats', type=int, default=4)
    args = parser.parse_args()
    with tempfile.TemporaryDirectory() as work:
        result = run(args, Path(work))
    args.results.write_text(json.dumps(result, indent=2)+'\n')
