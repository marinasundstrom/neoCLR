"""Summarize two receivers-N.json files from the shipping specialization probe."""
import argparse
import json
from collections import Counter
from pathlib import Path


def summarize(path, type_ids):
    raw = json.loads(path.read_bytes())
    # Pass-local IDs only encode encounter order. Join on complete type values.
    ids = []
    for value in raw["types"]:
        key = json.dumps(value, sort_keys=True, separators=(",", ":"))
        ids.append(type_ids.setdefault(key, len(type_ids)))
    assert len(set(ids)) == len(ids)
    sets = [tuple(ids[i] for i in members) for members in raw["sets"]]
    builds = raw["builds"]
    by_set = Counter(sets[i] for _, i, _ in builds)
    assert len(by_set) == len(sets)
    transitions = Counter()
    for previous, current in zip(builds, builds[1:]):
        old, new = sets[previous[1]], sets[current[1]]
        if old == new:
            transitions["unchanged"] += 1
        elif len(new) > len(old) and new[:len(old)] == old:
            transitions["appended"] += 1
        else:
            transitions["other"] += 1
    counts = {"negative": Counter(), "positive": Counter()}
    for (receiver, target), answers in raw["pairs"]:
        for sign, n in zip(("negative", "positive"), answers):
            if n:
                counts[sign][ids[receiver], ids[target]] += n
    summary = {
        "builds": len(builds),
        "waves_with_builds": len({wave for wave, _, _ in builds}),
        "distinct_ordered_sets": len(sets),
        "repeated_builds": len(builds) - len(sets),
        "successive_builds": dict(transitions),
        "per_mode": {},
        "checks": {},
        "pairs_with_both_answers": len(counts["negative"].keys() & counts["positive"].keys()),
    }
    # Revisiting a mode in the same wave can yield a different inventory.
    # This measures opportunities for reuse and catches unsafe wave-only keys.
    previous_by_bucket = {}
    changed_in_bucket = 0
    for wave, set_id, display in builds:
        bucket = (wave, display)
        if bucket in previous_by_bucket and previous_by_bucket[bucket] != set_id:
            changed_in_bucket += 1
        previous_by_bucket[bucket] = set_id
    summary["wave_mode_buckets"] = len(previous_by_bucket)
    summary["changed_since_last_build_in_same_wave_and_mode"] = changed_in_bucket
    for display, name in ((True, "object_display"), (False, "extended")):
        events = [i for _, i, mode in builds if mode == display]
        summary["per_mode"][name] = {"builds": len(events), "distinct": len(set(events))}
    for sign, counter in counts.items():
        total = sum(counter.values())
        summary["checks"][sign] = {"total": total, "distinct_pairs": len(counter),
                                   "repeats": total - len(counter)}
    return summary, by_set, counts


def compare(first, second):
    shared = first.keys() & second.keys()
    return {"shared_distinct": len(shared), "first_only": len(first) - len(shared),
            "second_only": len(second) - len(shared),
            "second_requests_seen_in_first": sum(second[key] for key in shared)}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("passes", nargs=2, type=Path)
    args = parser.parse_args()
    types = {}
    a, first_sets, first_answers = summarize(args.passes[0], types)
    b, next_sets, next_answers = summarize(args.passes[1], types)
    across = {"ordered_sets": compare(first_sets, next_sets)}
    # Sorting retains multiplicity and isolates the effect of receiver order.
    memberships = {tuple(sorted(inventory)) for inventory in first_sets}
    across["second_distinct_sets_matching_first_ignoring_order"] = sum(
        tuple(sorted(inventory)) in memberships for inventory in next_sets
    )
    for sign in first_answers:
        across[sign] = compare(first_answers[sign], next_answers[sign])
    across["pairs_observed_with_opposite_answers"] = len(
        (first_answers["positive"].keys() & next_answers["negative"].keys())
        | (first_answers["negative"].keys() & next_answers["positive"].keys())
    )
    print(json.dumps({"passes": [a, b], "across_passes": across}, indent=2))


if __name__ == "__main__":
    main()
