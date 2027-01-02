import contextlib
import io
import json
from pathlib import Path
import sys
import tempfile
import unittest

from runner import run, sample, sha

GOOD = "import time; print('NEOBENCH/1 READY', flush=True); print('NEOBENCH/1 BEGIN', flush=True); time.sleep(.02); print('NEOBENCH/1 END'); print('2')"


class RunnerTests(unittest.TestCase):
    def test_valid_batch_accounts_for_operations(self):
        result = sample([sys.executable, '-c', GOOD], 2)
        self.assertEqual(result['operations'], 2)
        self.assertGreater(result['batchSeconds'], 0)
        self.assertAlmostEqual(result['operationsPerSecond'] * result['batchSeconds'], 2)

    def test_rejects_protocol_failures(self):
        for source in [GOOD.replace("print('2')", "print('3')"),
                       GOOD + "; print('extra')", GOOD + '; raise SystemExit(1)',
                       GOOD + "; import sys; sys.stderr.write('failure')",
                       GOOD.replace('NEOBENCH/1 BEGIN', 'NEOBENCH/1 END')]:
            with self.subTest(source=source), self.assertRaises(RuntimeError):
                sample([sys.executable, '-c', source], 2)

    def test_selected_calibrated_samples_and_baseline(self):
        worker = """import sys
if '--list' in sys.argv:
    assert sys.argv[-4:] == ['--category', 'cpu', '--trait', 'size=small']
    print('NEOBENCH/1 CASES')
    print('sum(100)')
    print('NEOBENCH/1 END')
else:
    assert sys.argv[-4:] == ['sum(100)', '2', '8', '--timed']
    print('NEOBENCH/2 READY')
    print(16)
    print(100)
    print(80000)
"""
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            path = root / 'worker.py'
            path.write_text(worker)
            manifest = root / 'manifest.json'
            commands = {mode: [sys.executable, str(path)] for mode in ('jit', 'aot')}
            manifest.write_text(json.dumps(dict(schemaVersion=1, commands=commands,
                                                inputs={str(path): sha(path)}, cases=['sum(100)', 'sum(1000)'])))
            console = io.StringIO()
            with contextlib.redirect_stdout(console):
                report = run(manifest, root / 'results.json', category='cpu', trait='size=small',
                             measurement='steady-state', baseline='jit')
            duration = json.loads((root / 'results.json').read_text())['durationSeconds']
            self.assertGreaterEqual(duration, 0)
            self.assertIn(f'Finished in: {duration:.3f} s', console.getvalue())
            self.assertEqual(report['selectedCases'], ['sum(100)'])
            self.assertEqual(len(report['samples']), 6)
            self.assertTrue(all(row['operations'] == 16 and row['overheadTicks'] == 100
                                and row['shortBatch'] for row in report['samples']))
            self.assertEqual(report['summary']['sum(100)']['jit']['nanosecondsPerOperation']['median'], 500000)
            self.assertIn('batch <10 ms | 1.000', console.getvalue())
            with self.assertRaisesRegex(ValueError, 'No benchmarks matched'):
                run(manifest, root / 'empty.json', selected='sum(1000)', category='cpu', trait='size=small')

    def test_timeout_terminates_worker(self):
        with self.assertRaises(TimeoutError):
            sample([sys.executable, '-c', 'import time; time.sleep(30)'], 2, timeout=.1)

    def test_manifest_filter_accounting_and_input_changes(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            worker = root/'worker.py'
            worker.write_text(GOOD)
            manifest = root/'manifest.json'
            manifest.write_text(json.dumps(dict(schemaVersion=1,
                commands={m:[sys.executable,str(worker)] for m in ['interpreter','jit','aot']},
                inputs={str(worker):sha(worker)}, cases=['one','two'])))
            output = root/'result.json'
            with contextlib.redirect_stdout(io.StringIO()):
                result = run(manifest, output, 3, 0, 2, 'two')
            self.assertTrue(result['passed'])
            self.assertEqual(len(result['samples']), 9)
            self.assertEqual(set(x['case'] for x in result['samples']), {'two'})
            self.assertEqual(result['samples'][3]['mode'], 'jit')
            with self.assertRaises(ValueError):
                run(manifest, root/'unknown.json', 3, 0, 2, 'missing')
            with self.assertRaises(ValueError):
                run(manifest, output, 3, 0, 2)
            worker.write_text(GOOD+'\n# changed')
            with self.assertRaisesRegex(ValueError, 'input changed'):
                run(manifest, root/'changed.json', 3, 0, 2)


if __name__ == '__main__':
    unittest.main()
