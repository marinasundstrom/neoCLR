import json
from pathlib import Path
import runpy
import tarfile
import tempfile
import unittest
import zipfile

module = runpy.run_path(str(Path(__file__).with_name('refresh-native-editor.py')))
refresh = module['refresh']
sha = module['sha']


class EditorRefreshTests(unittest.TestCase):
    def setUp(self):
        temp = tempfile.TemporaryDirectory()
        self.addCleanup(temp.cleanup)
        root = Path(temp.name)
        self.bundle = root / 'original bundle'
        self.vsix = root / 'new.vsix'
        self.archive = root / 'out' / 'candidate.tar.gz'
        self.editor = self.bundle / 'editor/raven-vscode.vsix'
        self.editor.parent.mkdir(parents=True)
        self.server = self.bundle / 'sdk/tools/language-server/server.dll'
        self.server.parent.mkdir(parents=True)
        self.server.write_bytes(b'sdk')
        self.package(self.editor, '1')
        self.package(self.vsix, '2')
        metadata = self.bundle / 'provenance.json'
        metadata.write_text(json.dumps(dict(vsixSha256=sha(self.editor), sdkVersion='1')))
        self.files = {p.relative_to(self.bundle).as_posix(): sha(p) for p in (self.editor, self.server, metadata)}
        (self.bundle / 'manifest.json').write_text(json.dumps(dict(files=self.files)))

    def package(self, path, version, server=b'sdk'):
        with zipfile.ZipFile(path, 'w') as package:
            package.writestr('extension/package.json', json.dumps(dict(
                name='raven-vscode', publisher='raven', version=version)))
            package.writestr('extension/server/server.dll', server)

    def test_records_new_editor_and_preserves_input(self):
        result = refresh(self.bundle, self.vsix, 'revision', self.archive)
        self.assertEqual(result['archiveSha256'], sha(self.archive))
        for name, digest in self.files.items():
            self.assertEqual(sha(self.bundle / name), digest)
        with tarfile.open(self.archive) as archive:
            metadata = json.load(archive.extractfile('neoclr-native-poc/provenance.json'))
            self.assertEqual(metadata['editorVersion'], '2')
            self.assertEqual(metadata['sdkVersion'], '1')
            self.assertEqual(metadata['vsixSha256'], sha(self.vsix))

    def test_rejects_mismatched_server(self):
        self.package(self.vsix, '2', b'other')
        with self.assertRaisesRegex(ValueError, 'differs from SDK'):
            refresh(self.bundle, self.vsix, 'revision', self.archive)
        self.assertFalse(self.archive.exists())

    def test_rejects_tampered_input_editor(self):
        self.editor.write_bytes(b'changed')
        with self.assertRaisesRegex(ValueError, 'catalog mismatch'):
            refresh(self.bundle, self.vsix, 'revision', self.archive)
        self.assertFalse(self.archive.exists())
