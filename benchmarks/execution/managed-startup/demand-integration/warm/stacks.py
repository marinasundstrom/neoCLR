"""Exclusive main-thread stack samples from the macOS sample call tree."""
import collections
import json
import re
import sys

# Allocate a sample to its innermost recognizable operation.
RULES = (
    ("blocked/wait", r"semaphore_wait|__psynch_cvwait|__ulock_wait|kevent|mach_msg|__semwait|__poll|nanosleep"),
    ("external I/O service", r"socket_io|socket_native|file_io|__recv|__send|tcp_io"),
    ("allocator", r"libsystem_malloc|__rust_(alloc|dealloc|realloc)|alloc::alloc"),
    ("generic materialization", r"substitut|map_type_uses|instantiate_function|instantiate_method|specialize"),
    ("reflection", r"reflection_|reflection[0-9]|introspection"),
    ("dispatch", r"interfaces[0-9]|virtual_dispatch|class_virtual"),
    ("method resolution", r"resolve_candidates|resolve_view|vm[0-9]+resolve|CallTargets|validate_callee"),
    ("tier/identity", r"entry_tier|demand_entry(?!3run)|identity_and_abi"),
    ("array limit accounting", r"frame_array_usage|array_usage|check_arrays"),
    ("instruction services", r"interpret_instructions_with_dispatchs[0-9a-z_]+"),
    ("VM execution", r"interpret_instructions|drive_instructions"),
)


def summarize(path):
    stack = []
    totals = collections.Counter()
    inside = False

    def close():
        count, name, category, children, depth = stack.pop()
        assert 0 <= children <= count, (name, children, count)
        totals[category] += count - children

    for line in open(path):
        match = re.match(r"^[ +!:|]*(\d+) (\S.*)", line)
        if not match:
            continue
        name = match[2].strip()
        if name.startswith("Thread_"):
            if inside:
                break
            inside = "com.apple.main-thread" in name
        if not inside:
            continue
        count, depth = int(match[1]), match.start(1)
        while stack and stack[-1][4] >= depth:
            close()
        category = stack[-1][2] if stack else "unclassified"
        if stack:
            stack[-1][3] += count
        category = next((key for key, pattern in RULES if re.search(pattern, name)), category)
        stack.append([count, name, category, 0, depth])
    while stack:
        close()
    return dict(totals)


if __name__ == "__main__":
    print(json.dumps({path: summarize(path) for path in sys.argv[1:]}, indent=2))
