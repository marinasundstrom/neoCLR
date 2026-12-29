"""Measure incremental tracked allocations for the frame worker on macOS."""
import argparse
import json
from pathlib import Path
import re
import subprocess

from prepare_frames import HERE, ROOT


def diagnostic_host(link, out):
    # Instrument the collector in a private host, using its original build flags.
    gc = ROOT / 'runtime/native/gc'
    source = (gc / 'native-gc.c').read_text()
    increment = 'gc_state.statistics.allocations++;'
    if source.count(increment) != 2:
        raise ValueError('Check the ordinary and allocation-dispatch accounting paths')
    counters = '''
#include <stdio.h>
static _Thread_local uint64_t frame_counts[7], frame_bytes[7];
__attribute__((destructor)) static void report_frame_allocations(void) {
    for (unsigned kind = 1; kind < 7; ++kind)
        fprintf(stderr, "ALLOC %u %llu %llu\\n", kind,
                (unsigned long long)frame_counts[kind], (unsigned long long)frame_bytes[kind]);
}
'''
    collector = out / 'frame-gc.c'
    collector.write_text(source.replace('#include "native-gc.h"', '#include "native-gc.h"\n' + counters)
                         .replace(increment, increment + ' frame_counts[kind]++; frame_bytes[kind] += bytes;'))
    host = out / 'frame-host.dylib'
    command = []
    replaced = set()
    for arg in link:
        name = Path(arg).name
        if name == 'app.o' or arg == '-Wl,-dead_strip':
            continue
        if name == 'http-host.c':
            arg = ROOT / 'docs/experiments/jit-managed/host.c'
            replaced.add(name)
        if name == 'native-gc.c':
            arg = collector
            replaced.add(name)
        command.append(arg)
    if replaced != {'http-host.c', 'native-gc.c'}:
        raise ValueError('Expected a macOS native HTTP host link command')
    command[1:1] = ['-dynamiclib', '-I', gc]
    command[command.index('-o') + 1] = host
    subprocess.run(command, check=True)
    return host


def measure(command, mode, case, count):
    args = [*command, *([] if mode == 'aot' else ['--']), case, '32', str(count)]
    result = subprocess.run(args, capture_output=True, text=True, timeout=120, check=True)
    if result.stdout.splitlines() != ['NEOBENCH/1 READY', 'NEOBENCH/1 BEGIN', 'NEOBENCH/1 END', str(count)]:
        raise ValueError(f'Unexpected benchmark result for {mode} {case}')
    if mode == 'interpreter':
        return [int(re.search(r'GC: allocated=(\d+)', result.stderr)[1])]
    rows = re.findall(r'^ALLOC (\d+) (\d+) (\d+)$', result.stderr, re.M)
    if [int(kind) for kind, _, _ in rows] != list(range(1, 7)):
        raise ValueError('Missing native collector counters')
    return [int(value) for _, objects, size in rows for value in (objects, size)]


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--build', type=Path, required=True, help='Directory produced by prepare_frames.py')
    parser.add_argument('--native-link', type=Path, required=True, help='JSON argv array of the matching HTTP AOT host link')
    parser.add_argument('--output', type=Path, required=True)
    args = parser.parse_args()
    out = args.output.resolve()
    out.mkdir(parents=True, exist_ok=False)
    host = diagnostic_host(json.loads(args.native_link.read_text()), out)
    subprocess.run(['cc', '-O2', '-I', ROOT / 'docs/experiments/aot-console', HERE / 'frames_entry.c',
                    args.build / 'frames.o', host, '-o', out / 'frames'], check=True)
    manifest = json.loads((args.build / 'manifest.json').read_text())
    commands = manifest['commands']
    commands['aot'] = [out / 'frames']
    jit = commands['jit']
    jit[jit.index('--jit-host') + 1] = host
    commands['interpreter'].append('--gc-stats')
    counts = [128, 384, 640]
    report = dict(operations=counts, nativeKinds=['text', 'object', 'bytes', 'strings', 'records', 'intern'],
                  samples={})
    for mode, command in commands.items():
        samples = report['samples'][mode] = {}
        for case in manifest['cases']:
            totals = [measure(command, mode, case, count) for count in counts]
            deltas = []
            for index in range(1, len(counts)):
                extra_operations = counts[index] - counts[index - 1]
                counters = zip(totals[index - 1], totals[index])
                deltas.append([(after - before) / extra_operations for before, after in counters])
            if deltas[0] != deltas[1]:
                raise ValueError(f'Allocation deltas differ for {mode} {case}: {totals}')
            samples[case] = dict(totals=totals, perOperation=deltas[0])
            print(mode, case, deltas[0], flush=True)
    (out / 'allocations.json').write_text(json.dumps(report, indent=2) + '\n')


if __name__ == '__main__':
    main()
