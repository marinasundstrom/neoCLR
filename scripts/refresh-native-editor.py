"""Repackage an extracted JIT candidate with a new editor for the same SDK."""
import argparse
import json
from pathlib import Path
import runpy
import shutil
import tempfile
import zipfile

packaging = runpy.run_path(str(Path(__file__).with_name('prepare-windows-jit-package.py')))
sha = packaging['sha']


def refresh(bundle, vsix, revision, archive):
    editor = 'editor/raven-vscode.vsix'
    manifest = json.loads((bundle / 'manifest.json').read_text(encoding='utf-8'))
    files = manifest['files']
    for name in (editor, 'provenance.json'):
        if sha(bundle / name) != files[name]:
            raise ValueError('Original catalog mismatch: ' + name)
    provenance = json.loads((bundle / 'provenance.json').read_text(encoding='utf-8'))
    if provenance['vsixSha256'] != files[editor]:
        raise ValueError('Original editor provenance mismatch')
    with zipfile.ZipFile(vsix) as package:
        identity = json.loads(package.read('extension/package.json'))
        if (identity['publisher'], identity['name']) != ('raven', 'raven-vscode'):
            raise ValueError('Expected the Raven extension')
        prefix = 'extension/server/'
        entries = [n for n in package.namelist() if n.startswith(prefix) and not n.endswith('/')]
        with zipfile.ZipFile(bundle / editor) as original:
            expected = [n for n in original.namelist() if n.startswith(prefix) and not n.endswith('/')]
        if not entries or sorted(entries) != sorted(expected):
            raise ValueError('Language server file list changed')
        for entry in entries:
            source = bundle / 'sdk/tools/language-server' / entry[len(prefix):]
            if package.read(entry) != source.read_bytes():
                raise ValueError('Language server differs from SDK: ' + entry)

    archive.parent.mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory(dir=archive.parent) as temp:
        stage = Path(temp) / 'bundle'
        shutil.copytree(bundle, stage)
        shutil.copyfile(vsix, stage / editor)
        files[editor] = sha(stage / editor)
        provenance.update(vsixSha256=files[editor], editorRevision=revision,
                          editorVersion=identity['version'], editorRefreshSha256=sha(Path(__file__)))
        (stage / 'provenance.json').write_text(json.dumps(provenance, indent=2) + '\n', encoding='utf-8')
        files['provenance.json'] = sha(stage / 'provenance.json')
        (stage / 'manifest.json').write_text(json.dumps(manifest, indent=2) + '\n', encoding='utf-8')
        result = packaging['archive_bundle'](stage, archive)
    return dict(result, editorRevision=revision, editorVersion=identity['version'], vsixSha256=files[editor])


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    for key in ('bundle', 'vsix', 'archive'):
        parser.add_argument('--' + key, type=Path, required=True)
    parser.add_argument('--revision', required=True)
    args = parser.parse_args()
    print(json.dumps(refresh(args.bundle, args.vsix, args.revision, args.archive)))
