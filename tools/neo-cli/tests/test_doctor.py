import contextlib
import hashlib
import io
import json
from pathlib import Path
import sys
import tempfile
import unittest
from unittest.mock import patch

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "src"))
import doctor


class DoctorTests(unittest.TestCase):
    def setUp(self):
        temporary = tempfile.TemporaryDirectory()
        self.addCleanup(temporary.cleanup)
        self.root = Path(temporary.name)
        for name in (
            "sdk/VERSION", "sdk/sdk/Raven.Core.dll", "sdk/sdk/build/Raven.Language.targets",
            "lib/NeoCLR.ClassLibrary.props", "lib/System.Runtime.dll", "lib/System.runtime.neox",
            "sdk/tools/rvnc/rvnc.dll", "sdk/tools/rvnc/Raven.CodeAnalysis.dll",
            "sdk/tools/rvnc/Raven.CodeAnalysis.NeoClr.dll", "sdk/tools/rvnc/NeoCLR.Metadata.Experimental.dll",
        ):
            path = self.root / name
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_bytes(b"fixture")
        (self.root / "lib/bundle.json").write_text(json.dumps({"assemblyNames": ["System.Runtime"]}))
        (self.root / "manifest.json").write_text(json.dumps({
            "files": {"sdk/tools/rvnc/rvnc.dll": hashlib.sha256(b"fixture").hexdigest()}
        }))

    def diagnose(self, status, *messages):
        output = io.StringIO()
        with contextlib.redirect_stdout(output):
            self.assertEqual(status, doctor.doctor(self.root))
        for message in messages:
            self.assertIn(message, output.getvalue())

    @patch("doctor.probe", return_value="1.0")
    def test_selected_tools_and_modified_compiler(self, probe):
        self.diagnose(0, "0 failed, 0 warnings")
        self.assertEqual(probe.call_args.args, ("dotnet", self.root / "sdk/tools/rvnc/rvnc.dll", "--version"))
        (self.root / "sdk/tools/rvnc/rvnc.dll").write_bytes(b"rebuilt")
        self.diagnose(0, "rvnc.dll differs", "1 warning")

    @patch("doctor.probe", side_effect=OSError("cannot launch"))
    def test_collects_independent_failures(self, probe):
        (self.root / "lib/System.Runtime.dll").unlink()
        (self.root / "manifest.json").write_text("{")
        self.diagnose(1, "cannot launch", "System.Runtime.dll", "FAIL  Release manifest", "5 failed")

    @patch("doctor.probe", return_value="1.0")
    def test_incomplete_sdk(self, probe):
        (self.root / "sdk/tools/rvnc/Raven.CodeAnalysis.NeoClr.dll").unlink()
        (self.root / "lib/bundle.json").write_text("null")
        self.diagnose(1, "Raven.CodeAnalysis.NeoClr.dll", "assemblyNames", "2 failed")

    @patch("doctor.probe", return_value="1.0")
    def test_flat_sdk_checks_its_own_catalog_hash(self, probe):
        (self.root / "manifest.json").unlink()
        catalog = self.root / "lib/bundle.json"
        kit = self.root / "native-build-kit.json"
        kit.write_text(json.dumps({
            "layout": "flat-sdk",
            "files": {"lib/bundle.json": hashlib.sha256(catalog.read_bytes()).hexdigest()}
        }))
        self.diagnose(0, "native-build-kit.json", "0 warnings")
        catalog.write_text(catalog.read_text() + "\n")
        self.diagnose(0, "lib/bundle.json differs from native-build-kit.json")
        (self.root / "manifest.json").write_text("{}")
        self.diagnose(1, "invalid manifest.json files")
