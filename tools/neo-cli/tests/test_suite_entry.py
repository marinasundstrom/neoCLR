from concurrent.futures import ThreadPoolExecutor
from pathlib import Path
import sys
import tempfile
import unittest

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "src"))
from project import stable_suite_entry


class SuiteEntryTests(unittest.TestCase):
    def test_parallel_runs_share_complete_entry_and_changed_template_gets_new_path(self):
        with tempfile.TemporaryDirectory() as temp:
            root = Path(temp)
            content = b"first template"
            def prepare(_):
                path = stable_suite_entry(root, content)
                return path, path.read_bytes()

            with ThreadPoolExecutor(max_workers=8) as pool:
                results = list(pool.map(prepare, range(16)))
            entry = results[0][0]
            self.assertEqual(set(results), {(entry, content)})
            stamp = entry.stat().st_mtime_ns
            self.assertEqual(stable_suite_entry(root, content), entry)
            self.assertEqual(entry.stat().st_mtime_ns, stamp)
            changed = stable_suite_entry(root, b"second template")
            self.assertNotEqual(changed, entry)
            self.assertEqual(entry.read_bytes(), content)
