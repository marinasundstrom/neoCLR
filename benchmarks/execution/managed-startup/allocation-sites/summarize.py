"""Resolve sampled allocator stacks from the corresponding Mach-O release binary."""
import argparse
from bisect import bisect_right
from collections import Counter
from functools import lru_cache
import hashlib
import json
from pathlib import Path
import re
import subprocess


class Symbols:
    def __init__(self, path):
        nm = subprocess.check_output(['xcrun', 'llvm-nm', '-n', '--demangle', path], text=True)
        self.starts, self.names = [], []
        for line in nm.splitlines():
            match = re.match(r'^([0-9a-f]+) [tT] (.+)$', line)
            if match:
                self.starts.append(int(match[1], 16))
                self.names.append(match[2])
        self.base = self.starts[self.names.index('__mh_execute_header')]

    @lru_cache(maxsize=None)
    def lookup(self, pc):
        index = bisect_right(self.starts, pc) - 1
        if index < 0 or pc > self.starts[-1]:
            return ('outside executable', 0)
        return self.names[index], pc-self.starts[index]


def stacks(path, symbols):
    with path.open() as stream:
        calls, size, call_interval, byte_interval, load, selected, excluded = map(int, next(stream).split())
        for line in stream:
            c, b, *frames = line.split()
            # Return addresses point immediately after the allocating call.
            callers = [symbols.lookup(int(pc, 16)-1-load+symbols.base) for pc in frames[1:]]
            yield int(c)*call_interval, int(b)*byte_interval, callers


def domain(name):
    return name.startswith(('neoclr::', 'neoclr_codegen::')) and 'allocation_sites' not in name


def rank(counts, unit, limit):
    return [[key, value] for key, value in counts[unit].most_common(limit)]


def analyze(path, symbols):
    with path.open() as source:
        calls, size, call_interval, byte_interval, _, selected, excluded = map(int, next(source).split())
    sites = [Counter(), Counter()]
    operations = [Counter(), Counter()]
    resolution = [Counter(), Counter()]
    resolution_clients = [Counter(), Counter()]
    for call_weight, byte_weight, frames in stacks(path, symbols):
        caller, offset = next(((f,o) for f,o in frames if domain(f)), ('unresolved', 0))
        site = f'{caller}+0x{offset:x}'
        names = [name for name, _ in frames]
        operation = classify(caller)
        if caller == 'neoclr::vm::resolve':
            i = names.index(caller)
            inner = names[:i]
            if any('Vec<neoclr::metadata::Instruction> as core::clone::Clone' in n for n in inner):
                work = 'clone instruction vector'
            elif any('metadata::Function as core::clone::Clone' in n for n in inner):
                work = 'other function clone'
            elif any('substitute' in n for n in inner):
                work = 'type substitution'
            else:
                work = 'other resolution'
            client = next((n for n in names[i+1:] if domain(n)), 'unresolved')
            for j, weight in enumerate((call_weight, byte_weight)):
                resolution[j][work] += weight
                resolution_clients[j][client] += weight
        for i, weight in enumerate((call_weight, byte_weight)):
            operations[i][operation] += weight
            sites[i][site] += weight
    assert abs(sum(operations[0].values()) - calls) < call_interval
    assert abs(sum(operations[1].values()) - size) < byte_interval
    return dict(calls=calls, requested_bytes=size, selected_functions=selected,
                excluded_functions=excluded, operations_by_estimated_bytes=rank(operations, 1, None),
                operations_by_estimated_calls=rank(operations, 0, None),
                resolver_by_estimated_bytes=rank(resolution, 1, None),
                resolver_clients_by_estimated_bytes=rank(resolution_clients, 1, 15),
                sites_by_estimated_bytes=rank(sites, 1, 25), sites_by_estimated_calls=rank(sites, 0, 25))


def classify(name):
    if name.startswith('neoclr::vm::resolve'):
        return 'Method resolution'
    families = [
        ('neoclr::scope::', 'Scope normalization'),
        ('neoclr_codegen::linking::', 'Native link and report'),
        ('neoclr::constraints::', 'Constraint checking'),
        ('neoclr::compositions::', 'Structural composition checks'),
        ('neoclr::verifier::', 'Typed body verification'),
        ('neoclr_codegen::selection::', 'Selection'),
        ('neoclr_codegen::specialization::', 'Specialization'),
        ('neoclr::native_binary::', 'Native image decoding and checks'),
        ('neoclr_codegen::read_module', 'Module reading'),
        ('neoclr::library::', 'Original module linking'),
        ('neoclr::vm::', 'Other VM validation and analysis'),
        ('neoclr::inheritance::', 'Inherited member lookup'),
        ('neoclr::runtime_lookup::', 'Lookup index construction and scope'),
    ]
    return next((label for prefix, label in families if name.startswith(prefix)), 'Other')



if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    for key in ('codegen', 'stacks', 'results'):
        parser.add_argument('--'+key, type=Path, required=True)
    args = parser.parse_args()
    symbols = Symbols(args.codegen)
    results = {p.stem: analyze(p, symbols) for p in sorted(args.stacks.glob('*.stacks'))}
    args.results.write_text(json.dumps(dict(executable_sha256=hashlib.sha256(args.codegen.read_bytes()).hexdigest(),
                                            profiles=results), indent=2)+'\n')
