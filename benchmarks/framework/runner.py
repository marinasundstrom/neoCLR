#!/usr/bin/env python3
"""Run isolated Raven workers; measure guest steady state or external process and batch time."""
import argparse
import hashlib
import json
import os
import sys
from pathlib import Path
import platform
import statistics
import time

from process import Guest, RETENTION_WARNING
from configuration import resolve, MEASUREMENTS


def sha(path):
    return hashlib.sha256(Path(path).read_bytes()).hexdigest()


def sample(command, operations, timeout=120, mode=None):
    guest = Guest(command, timeout=timeout)
    try:
        _, ready = guest.line(b'NEOBENCH/1 READY')
        _, begin = guest.line(b'NEOBENCH/1 BEGIN')
        _, end = guest.line(b'NEOBENCH/1 END')
        guest.line(str(operations).encode())
        stderr = guest.finish(allowed_stderr=(b'', RETENTION_WARNING) if mode == 'jit' else (b'',))
        if len(guest.output) != 4 or end <= begin:
            raise RuntimeError('Invalid worker output or nonpositive batch duration')
        return dict(stderr=stderr.decode(), startupSeconds=ready-guest.started, warmupSeconds=begin-ready,
                    batchSeconds=end-begin, operations=operations,
                    operationsPerSecond=operations/(end-begin))
    finally:
        guest.close()


def timed_sample(command, minimum, timeout, mode):
    guest = Guest(command, timeout=timeout)
    try:
        _, ready = guest.line(b'NEOBENCH/2 READY')
        count, overhead, ticks = [int(guest.line()[0]) for _ in range(3)]
        stderr = guest.finish(allowed_stderr=(b'', RETENTION_WARNING) if mode == 'jit' else (b'',))
        if len(guest.output) != 4 or not minimum <= count <= 10000 or overhead < 0 or ticks <= 0:
            raise RuntimeError('Invalid calibrated timing sample')
        seconds = ticks / 10_000_000
        return dict(stderr=stderr.decode(), startupSeconds=ready-guest.started,
                    operations=count, elapsedTicks=ticks, overheadTicks=overhead,
                    shortBatch=ticks < 100000, batchSeconds=seconds,
                    operationsPerSecond=count/seconds, nanosecondsPerOperation=ticks*100/count)
    finally:
        guest.close()


def selected_inventory(command, mode, cases, category, trait, timeout):
    options = ['--list']
    for flag, value in [('--category', category), ('--trait', trait)]:
        if value is not None:
            options.extend([flag, value])
    guest = Guest([*command, *([] if mode == 'aot' else ['--']), *options], timeout)
    try:
        guest.line(b'NEOBENCH/1 CASES')
        selected = set()
        while True:
            line, _ = guest.line()
            if line == b'NEOBENCH/1 END':
                break
            name = line.decode('utf-8')
            if name not in cases or name in selected:
                raise ValueError('Unexpected or duplicate selector: ' + name)
            selected.add(name)
        guest.finish(allowed_stderr=(b'', RETENTION_WARNING) if mode == 'jit' else (b'',))
        if len(guest.output) != len(selected) + 2:
            raise ValueError('Unexpected inventory output')
        return selected
    finally:
        guest.close()


def write_summary(report, baseline=None):
    metric = report['primaryMetric']['name']
    unit = report['primaryMetric']['unit']
    color = (sys.stdout.isatty() and not os.getenv('NO_COLOR') and os.getenv('TERM') != 'dumb'
             and (os.name != 'nt' or os.getenv('WT_SESSION') or os.getenv('TERM')))

    def style(text, code):
        return f'\033[{code}m{text}\033[0m' if color and text else text

    heading = f'Case | Engine | Median ({unit}) | Min .. Max | Notes'
    print(style(heading + (f' | Ratio to {baseline}' if baseline else ''), '1'))
    for case, engines in report['summary'].items():
        for engine, metrics in engines.items():
            value = metrics[metric]
            median = value['median']
            notes = []
            if value['maximum'] - value['minimum'] > median * 0.20:
                notes.append('range >20% of median')
            if any(row.get('shortBatch') for row in report['samples']
                   if row['case'] == case and row['mode'] == engine):
                notes.append('batch <10 ms')
            ratio = f" | {median / engines[baseline][metric]['median']:.3f}" if baseline else ''
            measured = style(f'{median:.6g}', '36')
            note = style(', '.join(notes), '33')
            print(f"{case} | {engine} | {measured} | {value['minimum']:.6g} .. "
                  f"{value['maximum']:.6g} | {note}{ratio}")


def run(manifest, output, rounds=None, warmups=None, operations=None, selected=None,
        config_path=None, measurement=None, modes=None, timeout=None, baseline=None, category=None, trait=None):
    started = time.monotonic()
    if output.exists():
        raise ValueError('Use a new output file')
    config = json.loads(manifest.read_text())
    if config.get('schemaVersion') != 1 or not isinstance(config.get('commands'), dict):
        raise ValueError('Expected version 1 manifest with mode commands')
    external = None
    if config_path:
        external = json.loads(config_path.read_text())
        if not isinstance(external, dict) or external.get('schemaVersion') != 1:
            raise ValueError('Expected version 1 benchmark configuration')
        external = {key:value for key,value in external.items() if key != 'schemaVersion'}
    overrides = {key:value for key,value in dict(rounds=rounds, warmups=warmups,
        operations=operations, measurement=measurement, modes=modes, timeout=timeout).items() if value is not None}
    effective, origins = resolve(config.get('benchmarkConfig'), external, overrides, config['commands'])
    rounds, warmups, operations = (effective[k] for k in ['rounds', 'warmups', 'operations'])
    modes = effective['modes']
    if baseline is not None and baseline not in modes:
        raise ValueError('Baseline must be one of the selected engines')
    for mode in modes:
        command = config['commands'].get(mode)
        if not isinstance(command, list) or not command or any(not isinstance(part,str) or not part for part in command):
            raise ValueError('Missing or invalid command for selected mode: '+mode)
    metric, unit, description = MEASUREMENTS[effective['measurement']]
    cases = config['cases'] if selected is None else [selected]
    if not cases or len(set(cases)) != len(cases) or any(c not in config['cases'] for c in cases):
        raise ValueError('Unknown or duplicate benchmark case')
    inputs = dict(config['inputs'])
    for path in [manifest.resolve(), Path(__file__).resolve(), Path(__file__).with_name('process.py').resolve(),
                 Path(__file__).with_name('configuration.py').resolve(), *([config_path.resolve()] if config_path else [])]:
        inputs[str(path)] = sha(path)
    def check_inputs():
        for path, expected in inputs.items():
            if sha(path) != expected:
                raise ValueError('Benchmark input changed: '+path)
    check_inputs()
    if category is not None or trait is not None:
        if category == '' or trait is not None and not all(trait.partition('=')):
            raise ValueError('Expected a nonempty category or a trait in key=value form')
        inventory = selected_inventory(config['commands'][modes[0]], modes[0], set(config['cases']),
                                       category, trait, effective['timeout'])
        cases = [case for case in cases if case in inventory]
        if not cases:
            raise ValueError('No benchmarks matched the selection')
    report = dict(schemaVersion=2, passed=False, platform=platform.platform(),
                  measurement=description, effectiveConfiguration=effective, configurationOrigins=origins,
                  primaryMetric=dict(name=metric, unit=unit), selectedCases=cases, category=category, trait=trait,
                  rounds=rounds, warmupsPerProcess=warmups, operationsPerProcess=operations,
                  inputs=inputs, commands=config['commands'], samples=[], summary={})
    try:
        for index in range(rounds):
            for case in cases:
                for mode in modes[index % len(modes):] + modes[:index % len(modes)]:
                    command = [*config['commands'][mode], *([] if mode == 'aot' else ['--']),
                               case, str(warmups), str(operations)]
                    if effective['measurement'] == 'steady-state':
                        command.append('--timed')
                    report["currentJob"] = dict(case=case, mode=mode, round=index, command=command)
                    measure = timed_sample if effective['measurement'] == 'steady-state' else sample
                    value = measure(command, operations, timeout=effective['timeout'], mode=mode)
                    value.update(case=case, mode=mode, round=index)
                    report['samples'].append(value)
                    print(f'{case} {mode} round {index}: {value[metric]:.6f} {unit}', flush=True)
        for case in cases:
            report['summary'][case] = {}
            for mode in modes:
                rows = [x for x in report['samples'] if x['case']==case and x['mode']==mode]
                report['summary'][case][mode] = {
                    key: dict(median=statistics.median(values), minimum=min(values), maximum=max(values))
                    for key in dict.fromkeys(['startupSeconds', 'batchSeconds', 'operationsPerSecond', metric])
                    for values in [[row[key] for row in rows]]}
        check_inputs()
        report.pop('currentJob', None)
        report['baselineEngine'] = baseline
        write_summary(report, baseline)
        report['passed'] = True
    except Exception as error:
        report['error'] = str(error)
        raise
    finally:
        report['durationSeconds'] = time.monotonic() - started
        print(f"Finished in: {report['durationSeconds']:.3f} s")
        output.parent.mkdir(parents=True, exist_ok=True)
        output.write_text(json.dumps(report, indent=2)+'\n')
    return report


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--manifest', type=Path, required=True)
    parser.add_argument('--output', type=Path, required=True)
    parser.add_argument('--config', type=Path, help='Version 1 JSON configuration; overrides manifest defaults')
    parser.add_argument('--measurement', choices=tuple(MEASUREMENTS))
    parser.add_argument('--mode', action='append', help='Execution mode; repeat to select multiple modes')
    parser.add_argument('--timeout', type=float, help='Seconds per output/exit wait')
    parser.add_argument('--category', help='Exact category shared by matching benchmark rows')
    parser.add_argument('--trait', help='Exact key=value trait shared by matching benchmark rows')
    parser.add_argument('--baseline', help='Selected engine used as the denominator for median ratios')
    parser.add_argument('--rounds', type=int)
    parser.add_argument('--warmups', type=int)
    parser.add_argument('--operations', type=int)
    parser.add_argument('--filter', help='Exact registered case name')
    args = parser.parse_args()
    run(args.manifest, args.output, args.rounds, args.warmups, args.operations, args.filter,
        args.config, args.measurement, args.mode, args.timeout, args.baseline, args.category, args.trait)
