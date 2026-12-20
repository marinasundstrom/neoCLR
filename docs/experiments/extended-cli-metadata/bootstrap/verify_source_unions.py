"""Compile unchanged union library sources, then execute a reference-only consumer.

Build the compiler and generate a primitive storage core with the documented
reference-storage-core command first. No source/seed union projections are used.
"""
import argparse
import hashlib
import json
from pathlib import Path
import subprocess

ROOT = Path(__file__).resolve().parents[4]
HERE = Path(__file__).resolve().parent


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument('--compiler', type=Path, required=True)
    parser.add_argument('--runtime', type=Path, required=True)
    parser.add_argument('--core', type=Path, required=True)
    parser.add_argument('--output', type=Path, required=True)
    parser.add_argument('--collections', action='store_true', help='Verify separately compiled ArrayList including callback import')
    parser.add_argument('--hashmap', action='store_true', help='Verify cumulative HashMap and comparer source library')
    parser.add_argument('--extensions', action='store_true', help='Also verify a separate generic extension library and consumer')
    parser.add_argument('--queries', action='store_true', help='Compile unchanged full query sources and execute an independent consumer')
    parser.add_argument('--arrays', action='store_true', help='Execute source Array<T> backing and query iteration over native vectors')
    parser.add_argument('--application', action='store_true', help='Run unchanged application-order-collections against the separately built native library')
    parser.add_argument('--comparers', action='store_true', help='Build unchanged StringComparer and run comparer plus broad application acceptance; requires comparer-storage core')
    parser.add_argument('--calendar-foundation', action='store_true', help='Build unchanged Duration and comparison contracts with native value-collection acceptance')
    parser.add_argument('--calendar', action='store_true', help='Build unchanged Date/calendar/globalization sources and execute native consumers')
    parser.add_argument('--clock', action='store_true', help='Build source-owned Instant and clock contracts and run clock consumers')
    parser.add_argument('--offsets', action='store_true', help='Build source-owned TimeOffset and test fixed-offset boundaries')
    args = parser.parse_args()
    args.clock = args.clock or args.offsets
    args.calendar = args.calendar or args.clock
    args.calendar_foundation = args.calendar_foundation or args.calendar
    args.comparers = args.comparers or args.calendar_foundation
    args.application = args.application or args.comparers
    args.arrays = args.arrays or args.application
    args.queries = args.queries or args.arrays
    args.hashmap = args.hashmap or args.extensions or args.queries
    args.collections = args.collections or args.hashmap
    output = args.output.resolve()
    output.mkdir(parents=True, exist_ok=False)
    compiler, runtime, core = (str(p.resolve()) for p in (args.compiler, args.runtime, args.core))
    commands = []

    def run(command, expected=0, stdout=None):
        result = subprocess.run(command, cwd=ROOT, capture_output=True, text=True, timeout=120)
        commands.append(dict(command=command, exitCode=result.returncode, stdout=result.stdout, stderr=result.stderr))
        if result.returncode != expected or stdout is not None and result.stdout != stdout:
            raise RuntimeError(json.dumps(commands[-1], indent=2))
        return result

    manifest = HERE / ('offset-ownership.json' if args.offsets else 'clock-ownership.json' if args.clock else 'calendar-ownership.json' if args.calendar else 'calendar-foundation-ownership.json' if args.calendar_foundation else 'comparer-ownership.json' if args.comparers else 'array-ownership.json' if args.arrays else 'query-ownership.json' if args.queries else 'hashmap-ownership.json' if args.hashmap else 'arraylist-ownership.json' if args.collections else 'union-ownership.json')
    consumer_source = HERE / ('array-consumer.rvn' if args.arrays else 'query-consumer.rvn' if args.queries else 'hashmap-consumer.rvn' if args.hashmap else 'arraylist-consumer.rvn' if args.collections else 'union-consumer.rvn')
    seed_source = HERE / ('comparer-seed.neoil' if args.comparers else 'collection-seed.neoil' if args.collections else 'union-seed.neoil')
    sources = json.loads(manifest.read_text())['libraries'][0]['sources']
    seed = output / 'System.neox'
    library = output / 'NeoCLR.Collections.dll'
    consumer = output / 'Consumer.dll'
    run([runtime, 'assemble', str(seed_source), str(seed), '--format', 'neox'])
    common = ['dotnet', compiler, 'neoclr', '--core-reference', core, '--runtime-seed', str(seed),
              '--bootstrap-ownership', str(manifest), '--bootstrap-intrinsics']
    run(common + ['--library', '-o', str(library)] + sources)
    consumer_command = common + ['--reference', str(library), '-o', str(consumer), str(consumer_source)]
    run(consumer_command)
    run([runtime, 'verify', str(consumer), '--module', str(library), '--system', str(seed)])
    run([runtime, 'run', str(consumer), '--module', str(library), '--system', str(seed)], 42,
        '' if args.collections else 'Optional.Some(40)\nResult.Failure(7)\n')
    if args.collections:
        invalid_source = output / 'NegativeCapacity.rvn'
        invalid_source.write_text('func Main() -> int {\n    let values = System.Collections.ArrayList<int>(-1)\n    return 42\n}\n')
        invalid = output / 'invalid' / 'NegativeCapacity.dll'
        invalid.parent.mkdir()
        run(common + ['--reference', str(library), '-o', str(invalid), str(invalid_source)])
        failure = run([runtime, 'run', str(invalid), '--module', str(library), '--system', str(seed)], 1)
        if 'ArrayList capacity must be non-negative' not in failure.stderr:
            raise RuntimeError('Terminal failure adapter did not preserve the capacity error')
    application_paths = []
    if args.application:
        override_source = HERE / 'override-consumer.rvn'
        override_app = output / 'Override.dll'
        run(common + ['--reference', str(library), '-o', str(override_app), str(override_source)])
        run([runtime, 'verify', str(override_app), '--module', str(library), '--system', str(seed)])
        run([runtime, 'run', str(override_app), '--module', str(library), '--system', str(seed)], 0, 'Multiple\n42\n')
        application_source = ROOT / 'docs/experiments/raven-target/samples/application-order-collections.rvn'
        expected = application_source.with_suffix('.expected.txt')
        application = output / 'Application.dll'
        run(common + ['--reference', str(library), '-o', str(application), str(application_source)])
        run([runtime, 'verify', str(application), '--module', str(library), '--system', str(seed)])
        run([runtime, 'run', str(application), '--module', str(library), '--system', str(seed)], 0, expected.read_text())
        application_paths = [application_source, expected, application, override_source, override_app]
    sample_paths = []
    if args.arrays:
        samples = [
            (HERE / 'array-interface-count-consumer.rvn', 42, ''),
            (HERE / 'nested-array-callback-consumer.rvn', 42, ''),
            (HERE / 'instance-callback-consumer.rvn', 42, ''),
            (HERE / 'captured-reference-consumer.rvn', 42, ''),
            (HERE / 'primitive-capture-consumer.rvn', 42, ''),
            (HERE / 'query-lifetime-consumer.rvn', 42, ''),
            (HERE / 'range-consumer.rvn', 42, ''),
            (HERE / 'discard-propagation-consumer.rvn', 42, ''),
            (HERE / 'nested-propagation-consumer.rvn', 42, ''),
            (HERE / 'terminal-pattern-consumer.rvn', 42, ''),
            (ROOT / 'docs/experiments/raven-target/samples/library-list-filters.rvn', 0,
             '7\n7\n1\n3\nAbsent\nExists\nNot all positive\n3\n7\n42\n7\n7\nAbsent\nAbsent\nAbsent\n0\nAll empty elements satisfy the predicate\n5\n7\n99\n1\n2\n'),
            (ROOT / 'docs/experiments/raven-target/samples/library-array-callbacks.rvn', 0, '7\n42\nFirst\nSecond\n'),
            (ROOT / 'docs/experiments/raven-target/samples/library-option.rvn', 0, '42\nProduct not found\n'),
            (ROOT / 'docs/experiments/raven-target/samples/library-option-propagation.rvn', 0, 'Value found\n42\nAbsent\n'),
            (ROOT / 'docs/experiments/raven-target/samples/library-collection-capabilities.rvn', 0,
             '2\n42\n2\n2\n7\n2\n9\n2\n3\n11\n'),
        ]
        if args.comparers:
            samples.append((HERE / 'string-comparer-consumer.rvn', 42, ''))
            samples.append((HERE / 'value-result-consumer.rvn', 42, ''))
            samples.append((ROOT / 'docs/experiments/raven-target/samples/library-comparers.rvn', 0, 'Comparer contract passed\n'))
            samples.append((ROOT / 'docs/experiments/raven-target/samples/library-integers.rvn', 0,
                            '42\n1\nEqual\n-2147483648\n-1\nDifferent\n2147483647\n1\nDifferent\n0\n0\nEqual\n'))
        if args.calendar_foundation:
            samples.append((HERE / 'duration-consumer.rvn', 42, ''))
            samples.append((HERE / 'duration-contract-consumer.rvn', 42, ''))
            samples.append((HERE / 'calendar-services-consumer.rvn', 42, ''))
        for name in ['library-query-basics', 'library-query-names']:
            source = ROOT / 'docs/experiments/raven-target/samples' / (name + '.rvn')
            expected = source.with_suffix('.expected.txt')
            samples.append((source, 0, expected.read_text()))
            sample_paths.append(expected)
        for source, exit_code, expected_stdout in samples:
            app = output / (source.stem + '.dll')
            run(common + ['--reference', str(library), '-o', str(app), str(source)])
            run([runtime, 'verify', str(app), '--module', str(library), '--system', str(seed)])
            run([runtime, 'run', str(app), '--module', str(library), '--system', str(seed)],
                exit_code, expected_stdout)
            sample_paths.extend([source, app])
        terminal_source = HERE / 'terminal-pattern-fault.rvn'
        terminal_app = output / 'TerminalPatternFault.dll'
        run(common + ['--reference', str(library), '-o', str(terminal_app), str(terminal_source)])
        run([runtime, 'verify', str(terminal_app), '--module', str(library), '--system', str(seed)])
        fault = run([runtime, 'run', str(terminal_app), '--module', str(library), '--system', str(seed)], 1, '')
        if 'Preserved dynamic failure message' not in fault.stderr or 'unexpectedly returned' in fault.stderr:
            raise RuntimeError('Terminal call did not preserve its dynamic runtime fault')
        sample_paths.extend([terminal_source, terminal_app])
        if args.calendar:
            for source, expected, stdout in [
                (HERE / 'date-format-consumer.rvn', 42, ''),
                (ROOT / 'docs/experiments/raven-target/samples/library-date-formatting.rvn', 0,
                 '2023-09-16\nא׳ תשרי ה׳תשפ״ד 12:34:56.0000000\n5784-01-01T12:34:56.0000000\n'),
                (ROOT / 'docs/experiments/raven-target/samples/library-generic-collections.rvn', 0, 'Changed\nSecond\n0\n0\n1\n2\n1\n')]:
                app = output / (source.stem + '.dll')
                run(common + ['--reference', str(library), '-o', str(app), str(source)])
                run([runtime, 'verify', str(app), '--module', str(library), '--system', str(seed)])
                run([runtime, 'run', str(app), '--module', str(library), '--system', str(seed)], expected, stdout)
                sample_paths.extend([source, app])
            globalization_source = ROOT / 'docs/experiments/raven-target/samples/library-globalization.rvn'
            globalization_app = output / 'Globalization.dll'
            run(common + ['--reference', str(library), '-o', str(globalization_app), str(globalization_source)])
            run([runtime, 'verify', str(globalization_app), '--module', str(library), '--system', str(seed)])
            result = run([runtime, 'run', str(globalization_app), '--module', str(library),
                          '--system', str(seed), '--instructions', '1000000'])
            lines = result.stdout.splitlines()
            if (len(lines) != 7 or lines[:4] != [
                    '2024-02-29', '2024-02-29T12:34:56.1234567',
                    'א׳ תשרי ה׳תשפ״ד 12:34:56.1234567', '5784-01-01T12:34:56.1234567']
                    or not lines[4].startswith('System preference: ')
                    or not lines[5].startswith('Selected culture: ')
                    or lines[6] != 'Calendar and culture formatting checks passed' or result.stderr):
                raise RuntimeError('Globalization contract output mismatch: ' + result.stdout + result.stderr)
            sample_paths.extend([globalization_source, globalization_app])
        if args.offsets:
            offset_source = HERE / 'offset-consumer.rvn'
            offset_app = output / 'Offsets.dll'
            run(common + ['--reference', str(library), '-o', str(offset_app), str(offset_source)])
            run([runtime, 'verify', str(offset_app), '--module', str(library), '--system', str(seed)])
            run([runtime, 'run', str(offset_app), '--module', str(library), '--system', str(seed)], 42, '')
            sample_paths.extend([offset_source, offset_app])
        if args.clock:
            instant_source = HERE / 'instant-clock-consumer.rvn'
            instant_app = output / 'InstantClock.dll'
            run(common + ['--reference', str(library), '-o', str(instant_app), str(instant_source)])
            run([runtime, 'verify', str(instant_app), '--module', str(library), '--system', str(seed)])
            run([runtime, 'run', str(instant_app), '--module', str(library), '--system', str(seed)], 42, '')
            clock_source = ROOT / 'docs/experiments/raven-target/samples/library-clock.rvn'
            clock_app = output / 'Clock.dll'
            run(common + ['--reference', str(library), '-o', str(clock_app), str(clock_source)])
            run([runtime, 'verify', str(clock_app), '--module', str(library), '--system', str(seed)])
            result = run([runtime, 'run', str(clock_app), '--module', str(library), '--system', str(seed)])
            parts = result.stdout.splitlines()
            if len(parts) != 6 or not all(part.isdecimal() for part in parts) or result.stderr:
                raise RuntimeError('Clock sample output mismatch: ' + result.stdout + result.stderr)
            for value, (low, high) in zip(map(int, parts), [(1, 9999), (1, 12), (1, 31), (0, 23), (0, 59), (0, 59)]):
                if not low <= value <= high:
                    raise RuntimeError('Clock component outside valid range')
            sample_paths.extend([instant_source, instant_app, clock_source, clock_app])
        if args.calendar_foundation:
            character_source = HERE / 'character-library.rvn'
            character_consumer = HERE / 'character-consumer.rvn'
            character_library = output / 'CharacterContracts.dll'
            character_app = output / 'Characters.dll'
            run(common + ['--library', '--reference', str(library), '-o', str(character_library), str(character_source)])
            run(common + ['--reference', str(library), '--reference', str(character_library), '-o', str(character_app), str(character_consumer)])
            for command, expected in [('verify', 0), ('run', 42)]:
                run([runtime, command, str(character_app), '--module', str(library), '--module', str(character_library), '--system', str(seed)], expected)
            array_receiver_source = HERE / 'character-array-receiver-unsupported.rvn'
            array_receiver_app = output / 'UnsupportedCharacterArrayReceiver.dll'
            failure = run(common + ['--reference', str(library), '--reference', str(character_library), '-o', str(array_receiver_app), str(array_receiver_source)], 1)
            if array_receiver_app.exists() or 'value receiver requires addressable storage' not in failure.stderr:
                raise RuntimeError('Unsupported array element address did not reject before publication')
            sample_paths.extend([character_source, character_consumer, character_library, character_app, array_receiver_source])
            range_source = HERE / 'calendar-services-out-of-range.rvn'
            range_app = output / 'CalendarOutOfRange.dll'
            run(common + ['--reference', str(library), '-o', str(range_app), str(range_source)])
            run([runtime, 'verify', str(range_app), '--module', str(library), '--system', str(seed)])
            fault = run([runtime, 'run', str(range_app), '--module', str(library), '--system', str(seed)], 1, '')
            if 'system local time is outside the supported Date/Time range' not in fault.stderr:
                raise RuntimeError('Calendar service did not preserve the runtime range fault')
            sample_paths.extend([range_source, range_app])
            # Ordinary .NET control for the same unchanged source foundation. The
            # broader native collection gate does not imply full .NET library parity.
            dotnet_output = output / 'dotnet-duration'
            dotnet_output.mkdir()
            duration_sources = [ROOT / ('runtime/System.Runtime/src/System.Runtime/System/' + name + '.rvn')
                                for name in ['ComparableTo', 'EquatableTo', 'Duration']]
            duration_library = dotnet_output / 'NeoCLR.Duration.dll'
            duration_app = dotnet_output / 'Consumer.dll'
            duration_source = HERE / 'duration-contract-consumer.rvn'
            dotnet_common = ['dotnet', compiler, '--framework', 'net10.0', '--emit-core-types-only']
            run(dotnet_common + ['--output-type', 'classlib', '-o', str(duration_library)] +
                [str(p) for p in duration_sources])
            run(dotnet_common + ['--refs', str(duration_library), '-o', str(duration_app), str(duration_source)])
            config = duration_app.with_suffix('.runtimeconfig.json')
            config.write_text(json.dumps({'runtimeOptions': {'tfm': 'net10.0', 'framework': {
                'name': 'Microsoft.NETCore.App', 'version': '10.0.0'}}}) + '\n')
            run(['dotnet', str(duration_app)], 42, '')
            sample_paths.extend(duration_sources + [duration_source, duration_library, duration_app, config])
        mutable_source = output / 'MutableCapture.rvn'
        mutable_source.write_text('class Cell {}\nfunc Main() -> int {\n    var cell = Cell()\n    let callback: () -> object = () => cell\n    cell = Cell()\n    return 42\n}\n')
        mutable_output = output / 'MutableCapture.dll'
        failure = run(common + ['--reference', str(library), '-o', str(mutable_output), str(mutable_source)], 1)
        if mutable_output.exists() or 'closure capture requires an immutable reference or supported primitive local' not in failure.stderr:
            raise RuntimeError('Mutable capture did not reject before publication')
        sample_paths.append(mutable_source)
        mutable_scalar_source = output / 'MutableScalarCapture.rvn'
        mutable_scalar_source.write_text('func Main() -> int {\n    var value = 1\n    let callback: () -> int = () => value\n    value = 2\n    return callback()\n}\n')
        mutable_scalar_output = output / 'MutableScalarCapture.dll'
        failure = run(common + ['--reference', str(library), '-o', str(mutable_scalar_output), str(mutable_scalar_source)], 1)
        if mutable_scalar_output.exists() or 'closure capture requires an immutable reference or supported primitive local' not in failure.stderr:
            raise RuntimeError('Mutable scalar capture did not reject before publication')
        sample_paths.append(mutable_scalar_source)
    query_paths = []
    if args.queries:
        bad_cast_source = output / 'BadCast.rvn'
        bad_cast_source.write_text('func Extract<T>(value: object) -> T => (T)value\nfunc Main() -> int {\n    let boxed: object = "wrong"\n    return Extract<int>(boxed)\n}\n')
        bad_cast = output / 'BadCast.dll'
        run(common + ['--reference', str(library), '-o', str(bad_cast), str(bad_cast_source)])
        failure = run([runtime, 'run', str(bad_cast), '--module', str(library), '--system', str(seed)], 1)
        if 'unbox.any requires the exact boxed value type' not in failure.stderr:
            raise RuntimeError('Incorrect unboxing did not preserve exact-type failure')
        query_paths = [bad_cast_source, bad_cast]
    extension_paths = []
    if args.extensions:
        extension_source = HERE / 'extension-library.rvn'
        extension_consumer_source = HERE / 'extension-consumer.rvn'
        extension_library = output / 'Query.dll'
        extension_consumer = output / 'QueryConsumer.dll'
        run(common + ['--library', '--reference', str(library), '-o', str(extension_library), str(extension_source)])
        run(common + ['--reference', str(library), '--reference', str(extension_library),
                      '-o', str(extension_consumer), str(extension_consumer_source)])
        modules = ['--module', str(library), '--module', str(extension_library), '--system', str(seed)]
        run([runtime, 'verify', str(extension_consumer)] + modules)
        run([runtime, 'run', str(extension_consumer)] + modules, 42, '')
        unsupported_source = output / 'UnsupportedExtension.rvn'
        unsupported_source.write_text('public extension Unsupported for int { val Value: int => self }\n')
        unsupported_output = output / 'UnsupportedExtension.dll'
        failure = run(common + ['--library', '--reference', str(library), '-o', str(unsupported_output), str(unsupported_source)], 1)
        if unsupported_output.exists() or 'implemented instance extension methods' not in failure.stderr:
            raise RuntimeError('Unsupported extension property did not reject before publication')
        extension_paths = [extension_source, extension_consumer_source, extension_library, extension_consumer, unsupported_source]
    rejected = output / 'MissingLibrary.dll'
    run(common + ['-o', str(rejected), str(consumer_source)], 1)
    if rejected.exists():
        raise RuntimeError('Missing source-library dependency published output')
    bad_source = output / 'DuplicateSeed.neoil'
    bad_source.write_text((HERE / 'union-seed.neoil').read_text() + '\n.type System.Optional<T>\n.end\n')
    bad_seed = output / 'DuplicateSeed.neox'
    run([runtime, 'assemble', str(bad_source), str(bad_seed), '--format', 'neox'])
    bad_args = common.copy()
    bad_args[bad_args.index('--runtime-seed') + 1] = str(bad_seed)
    failure = run(bad_args + ['--library', '-o', str(rejected)] + sources, 1)
    if rejected.exists() or 'duplicates a source-owned declaration' not in failure.stderr:
        raise RuntimeError('Duplicate seed ownership was not rejected before output')
    compiler_payloads = [Path(compiler).parent / name for name in
                         ['Raven.CodeAnalysis.dll', 'Raven.CodeAnalysis.NeoClr.dll', 'NeoCLR.Metadata.Experimental.dll']]
    paths = [Path(__file__).resolve(), Path(compiler), Path(runtime), Path(core), seed, library, manifest,
             HERE / 'union-seed.neoil', seed_source, consumer_source] + [consumer] + ([invalid_source, invalid] if args.collections else []) + [ROOT / p for p in sources] + extension_paths + query_paths + application_paths + sample_paths + compiler_payloads
    revisions = {}
    for name, directory in [('runtime', ROOT), ('compiler', Path(compiler).parent)]:
        revisions[name] = subprocess.check_output(
            ['git', '-C', str(directory), 'rev-parse', 'HEAD'], text=True).strip()
    evidence = dict(revisions=revisions, scope=('48 source files including unchanged TimeOffset compile into a separate native library; fixed-offset round trips, signed ticks and civil range boundaries execute alongside clock/calendar/application acceptance. Paired Duration remains the .NET control; full dual-target gate is open.' if args.offsets else '47 source files, including source-owned Instant/Clock/SystemClock, compile into a separately consumed native library. Clock interface dispatch, elapsed arithmetic/overflow, calendar/globalization and broad application execute; paired Duration remains the .NET control. Full dual-target library gate is open.' if args.clock else 'Unchanged Date/calendar/globalization sources compile into a separately consumed native library; leap-day formatting/arithmetic, Hebrew formatting, globalization (explicit 1000000-instruction budget), generic collections and the broad native application execute. Paired Duration remains the .NET control; full dual-target library gate is open.' if args.calendar else 'Unchanged Duration and comparison contracts compile into separately consumed libraries on both targets; the same value-contract consumer exits 42 on each. Native ArrayList<Duration> and the broad application also execute. Date and the full dual-target library gate remain open.' if args.calendar_foundation else 'Unchanged application-order-collections compiles against a separate native source-library artifact and executes with exact output and exit 0. Full dual-target gate remains open.' if args.application else 'Native vectors dispatch through explicitly selected source Array<T> backing and independently compiled query/iterator methods; full dual-target gate remains open.' if args.arrays else 'Unchanged query library separately imports and executes OfType, Filter, Map, ToArrayList and Single with value unboxing and shared reference identity. Broad array extension lookup remains open.' if args.queries else 'Native generic extension library and separate consumer execute alongside the HashMap gate. Full query library remains blocked by object-to-generic conversion in OfType.' if args.extensions else 'HashMap separate native import: collisions, growth, replacement, missing keys, callback policies, interface dispatch and shared object identity execute. Full dual-target gate remains open.' if args.hashmap else 'ArrayList separate native import, callbacks, mutation, copying and iteration execute. Full dual-target library/application gate remains open.' if args.collections else 'Native unchanged Option/Result plus iteration contracts; separate native import and execution. Not the full dual-target class-library gate.'),
                    commands=commands, artifacts=[dict(path=str(p), sha256=hashlib.sha256(p.read_bytes()).hexdigest()) for p in paths])
    (output / 'validation.json').write_text(json.dumps(evidence, indent=2) + '\n')
    print('PASS native Date/calendar, generic collections, broad application and paired Duration acceptance' if args.calendar else 'PASS dual-target Duration foundation and native collection/application acceptance' if args.calendar_foundation else 'PASS unchanged application-order-collections with a separately compiled native library' if args.application else 'PASS separately compiled nominal Array<T> backing and vector query consumer' if args.arrays else 'PASS separately compiled unchanged native query library' if args.queries else 'PASS separately compiled native generic extension library and HashMap' if args.extensions else 'PASS separately compiled native HashMap and comparers' if args.hashmap else 'PASS separately compiled native ArrayList with callback import' if args.collections else 'PASS unchanged source Option/Result native library and separate consumer')


if __name__ == '__main__':
    main()
