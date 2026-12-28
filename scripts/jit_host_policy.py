"""Explicit development JIT host policy, independent of a reused link recipe."""


def with_definition(command, name, enabled, windows):
    # Recipes may set or undefine the same macro, including as two arguments.
    result = []
    index = 0
    while index < len(command):
        arg = str(command[index])
        if arg in ('-D', '/D', '-U', '/U') and index + 1 < len(command):
            definition = str(command[index + 1])
            if definition == name or definition.startswith(name + '='):
                index += 2
                continue
        if any(arg == prefix + name or arg.startswith(prefix + name + '=')
               for prefix in ('-D', '/D', '-U', '/U')):
            index += 1
            continue
        result.append(arg)
        index += 1
    if enabled:
        result.insert(1, ('/D' if windows else '-D') + name)
    return result


def ownership_command(command, owned, windows=False):
    if owned and windows:
        raise ValueError('Owned JIT heaps are currently qualified only on macOS ARM64')
    return with_definition(command, 'NEOCLR_GC_OWNED_HEAP', owned, windows)


def collection_command(command, policy, windows=False):
    if policy is None:
        return command
    if policy not in ('paced', 'stress'):
        raise ValueError('Unknown JIT collection policy: ' + policy)
    return with_definition(command, 'NEOCLR_GC_PACED', policy == 'paced', windows)
