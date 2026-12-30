"""Count completed top-level assignability queries and replay each observed pair in the linked dispatcher."""
import argparse
from collections import Counter
import json
from pathlib import Path


def summarize(counts):
    return dict(calls=sum(counts.values()), distinct_pairs=len(counts),
                source_rows=len({s for s, t, answer in counts}),
                target_columns=len({t for s, t, answer in counts}),
                positive_calls=sum(n for (s, t, yes), n in counts.items() if yes),
                negative_calls=sum(n for (s, t, yes), n in counts.items() if not yes),
                positive_pairs=sum(yes for s, t, yes in counts),
                negative_pairs=sum(not yes for s, t, yes in counts))


def canonical(value):
    return json.dumps(value, sort_keys=True, separators=(",", ":"))


def replay(functions, entry, args, closed, metadata):
    """The generated query uses only comparisons, conditional branches and tail continuations."""
    stack = []
    code = functions[entry]["body"]
    pc = 0
    while True:
        instruction = code[pc]
        op, arg = instruction["op"], instruction.get("arg")
        pc += 1
        if op == "ldarg":
            stack.append(args[arg])
        elif op == "ldtoken":
            stack.append(closed[canonical(arg)])
        elif op == "$metadata.token":
            stack.append(metadata[arg])
        elif op == "ldc.bool":
            stack.append(arg)
        elif op == "ceq":
            right = stack.pop()
            stack.append(stack.pop() == right)
        elif op in ("brtrue", "brfalse"):
            if stack.pop() == (op == "brtrue"):
                pc = arg
        elif op == "call":
            assert stack == list(args) and code[pc]["op"] == "ret"
            stack.clear()
            code = functions[arg["definition"]["index"]]["body"]
            pc = 0
        elif op == "ret":
            assert len(stack) == 1 and isinstance(stack[0], bool)
            return stack[0]
        else:
            raise ValueError(f"Unexpected query instruction: {instruction}")


def analyze(folder):
    run = json.loads((folder / "run.json").read_text())
    stages = ("listener", "page", "quote")
    counters = {stage: Counter() for stage in stages}
    pending = Counter()
    offset = 0
    for line in (folder / "profile.log").read_bytes().splitlines(keepends=True):
        offset += len(line)
        if offset > run["quote"]:
            break
        if not line.startswith(b"PAIR "):
            continue
        source, target, answer = map(int, line.split()[1:])
        pair = (source, target)
        if answer == -1:
            pending[pair] += 1
        else:
            assert answer in (0, 1) and pending[pair] > 0
            pending[pair] -= 1
            stage = next(k for k in stages if offset <= run[k])
            counters[stage][source, target, bool(answer)] += 1
    assert not any(pending.values()), "unmatched entries (faults or incomplete queries)"
    module, report = json.loads((folder / "selected.json").read_bytes())
    closed, opened = json.loads((folder / "selected.tokens.json").read_bytes())
    closed_ids = {canonical(t):i for i,t in enumerate(closed, 1)}
    open_ids = {t:i for i,t in enumerate(opened, 1 + len(closed))}
    assert len(closed_ids) == len(closed) and len(open_ids) == len(opened)
    query, = [r for r in report["nativeBindings"] if r["name"] == "neoCLR.Runtime.ReflectionAssignable"]
    total = Counter()
    phases = {}
    for stage, counts in counters.items():
        total.update(counts)
        phases[stage] = dict(interval=summarize(counts), cumulative=summarize(total))
    assert total and len(total) == len({(s,t) for s,t,_ in total})
    for s,t,answer in total:
        assert replay(module["functions"], query["compiledIndex"], (s,t), closed_ids, open_ids) == answer
    ids = sorted({i for s,t,_ in total for i in (s,t)})
    assert all(1 <= i <= len(closed) + len(opened) for i in ids)
    return dict(run=run, intervals=phases, closed_descriptors=query["descriptorCount"],
                open_descriptors=query["openDescriptorCount"],
                observed_handles={i:closed[i-1] if 0 < i <= len(closed) else {"metadata":opened[i-1-len(closed)]}
                                  for i in ids},
                pairs=[dict(source=s,target=t,answer=a,**{k:c[s,t,a] for k,c in counters.items()})
                       for s,t,a in sorted(total)])


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("folder", type=Path)
    print(json.dumps(analyze(parser.parse_args().folder), indent=2))
