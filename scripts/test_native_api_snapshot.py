import hashlib
import json
from pathlib import Path
import tempfile
import unittest
import zipfile

from native_api_snapshot import extract_snapshot, validate_source_links, SOURCE_LINK_CHECKS


class NativeApiSnapshot(unittest.TestCase):
    def test_reference_uses_declared_names_and_separate_operator_pages(self):
        docs = Path(__file__).resolve().parents[1] / 'api-docs'
        manifest = json.loads((docs / 'native-reference.json').read_text())
        with zipfile.ZipFile(docs / manifest['archive']) as archive:
            def page(path):
                return archive.read('site/docs/api/' + path).decode()

            self.assertIn('class Object', page('System/Object/index.html'))
            self.assertIn('struct Decimal', page('System/Decimal/index.html'))
            self.assertFalse(any(name.endswith('/method__Clone__.html') for name in archive.namelist()))
            for owner in ('System/ConsoleKeyInfo', 'System/Collections/KeyValuePair`2', 'Neo/Units/Rate`2'):
                for name, token in [('Equality', '=='), ('Inequality', '!=')]:
                    filename = 'operator_op_' + name + '.html'
                    self.assertIn(f'href="{filename}"', page(owner + '/index.html'))
                    self.assertIn(f'<h1>operator {token}</h1>', page(owner + '/' + filename))
            indexer = page('System/Collections/SequenceAccess/indexer_Item.html')
            self.assertIn('self[index: Index]', indexer)
            self.assertIn('self[range: Range]', indexer)

    def test_framework_helpers_have_member_pages_and_navigation(self):
        docs = Path(__file__).resolve().parents[1] / 'api-docs'
        manifest = json.loads((docs / 'native-reference.json').read_text())
        with zipfile.ZipFile(docs / manifest['archive']) as archive:
            navigation = archive.read('site/docs/api/api-navigation.html').decode()
            for module, member in [('Testing', 'TestSuite/method_RunId.html'),
                                   ('Benchmarking', 'BenchmarkSuite/method_Run.html')]:
                self.assertIn(f'Neo/{module}/index.html', navigation)
                self.assertIn(f'site/docs/api/Neo/{module}/{member}', archive.namelist())
                self.assertIn(f'Neo.{module}.dll', manifest['libraryArtifacts'])

    def test_native_operator_extension_has_its_declared_receiver(self):
        docs = Path(__file__).resolve().parents[1] / 'api-docs'
        manifest = json.loads((docs / 'native-reference.json').read_text())
        units = 'site/docs/api/Neo/Units/'
        with zipfile.ZipFile(docs / manifest['archive']) as archive:
            page = archive.read(units + 'MoneyRates/index.html').decode()
            self.assertIn('public extension MoneyRates for Money</code>', page)
            self.assertIn('href="../../../System/Globalization/Money/index.html">Money</a>', page)
            self.assertIn('href="operator_op_Division.html"', page)
            module = archive.read(units + 'index.html').decode()
            extensions = module.split('<h2 id="type-extensions">', 1)[1].split('</section>', 1)[0]
            self.assertIn('href="MoneyRates/index.html"', extensions)
            rate = archive.read(units + 'Rate`2/index.html').decode()
            self.assertIn('struct Rate', rate)

    def test_html_element_links_its_typed_query_extensions(self):
        docs = Path(__file__).resolve().parents[1] / 'api-docs'
        manifest = json.loads((docs / 'native-reference.json').read_text())
        dom = 'site/docs/api/System/Web/Dom/'
        with zipfile.ZipFile(docs / manifest['archive']) as archive:
            for receiver, prefix in [('HtmlElement', '../'), ('Elements/HtmlSelectElement', '../../')]:
                element = archive.read(dom + receiver + '/index.html').decode()
                for method in ('Element', 'Elements', 'Descendants'):
                    target = f'HtmlElementQueries/method_{method}.html'
                    with self.subTest(receiver=receiver, method=method):
                        self.assertIn(f'href="{prefix}{target}"', element)
                        self.assertIn(dom + target, archive.namelist())

    def test_publisher_indexes_checked_declaration_files(self):
        site = Path(__file__).resolve().parents[1] / 'website/site.json'
        repository = json.loads(site.read_text())['sourceRepository']
        root = (site.parent / repository['root']).resolve()
        inputs = [root / path for path in repository['paths']]
        for declaration in set(SOURCE_LINK_CHECKS.values()):
            with self.subTest(declaration=declaration):
                file = root / declaration
                self.assertTrue(file.is_file())
                self.assertTrue(any(path == file or path in file.parents for path in inputs))

    def fixture(self, root, extra=None):
        archive = root / 'reference.zip'
        with zipfile.ZipFile(archive, 'w') as output:
            output.writestr('site/docs/api/System/Object/index.html', 'System.Runtime.dll')
            if extra:
                output.writestr(extra, 'bad')
        manifest = root / 'reference.json'
        manifest.write_text(json.dumps(dict(format=1, archive=archive.name,
            sha256=hashlib.sha256(archive.read_bytes()).hexdigest())))
        return manifest

    def test_type_and_member_source_links_are_required(self):
        repository = dict(url='https://github.com/example/runtime', revision='main')
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary)
            for page, source in SOURCE_LINK_CHECKS.items():
                path = root / page
                path.parent.mkdir(parents=True, exist_ok=True)
                path.write_text(f'<a href="https://github.com/example/runtime/blob/main/{source}">Source</a>')
            validate_source_links(root, repository)
            member = root / 'System/Object/method_GetHashCode.html'
            pinned = dict(repository, declarationRevision='1234')
            url = 'https://github.com/example/runtime/blob/1234/' + SOURCE_LINK_CHECKS['System/Object/method_GetHashCode.html']
            member.write_text(f'<a href="{url}#L31">Source</a>')
            web = 'Neo/Web/WebApplication/'
            source_url = 'https://github.com/example/runtime/blob/1234/' + SOURCE_LINK_CHECKS[web + 'index.html']
            for filename, lines in [('index.html', [10]), ('method_MapGet.html', [20]), ('method_Map.html', [30, 40])]:
                (root / web / filename).write_text(''.join(f'<a href="{source_url}#L{line}">Source</a>' for line in lines))
            validate_source_links(root, pinned)
            (root / web / 'method_Map.html').write_text(f'<a href="{source_url}#L30">Source</a>' * 2)
            with self.assertRaisesRegex(ValueError, 'method_Map.html'):
                validate_source_links(root, pinned)
            member.write_text(f'<a href="{url}#L0">Source</a>')
            with self.assertRaisesRegex(ValueError, 'method_GetHashCode'):
                validate_source_links(root, pinned)
            for relative, declaration in SOURCE_LINK_CHECKS.items():
                (root / relative).write_text(f'<a href="https://github.com/example/runtime/blob/main/{declaration}">Source</a>')
            for content in ['No source', '<a href="https://github.com/example/runtime">Repository</a>',
                            '<a href="https://github.com/example/runtime/blob/main/wrong.rvn">Source</a>']:
                member.write_text(content)
                with self.assertRaisesRegex(ValueError, 'method_GetHashCode'):
                    validate_source_links(root, repository)

    def test_missing_source_links_preserve_previous_snapshot(self):
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary)
            destination = root / 'output'
            destination.mkdir()
            (destination / 'previous').write_text('keep')
            manifest = self.fixture(root)
            data = json.loads(manifest.read_text())
            data['sourceRepository'] = dict(url='https://github.com/example/runtime', revision='main')
            manifest.write_text(json.dumps(data))
            with self.assertRaisesRegex(ValueError, 'source link'):
                extract_snapshot(manifest, destination)
            self.assertEqual((destination / 'previous').read_text(), 'keep')

    def test_checked_archive_replaces_previous_snapshot(self):
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary)
            destination = root / 'output'
            destination.mkdir()
            (destination / 'stale').write_text('old')
            extract_snapshot(self.fixture(root), destination)
            self.assertFalse((destination / 'stale').exists())
            self.assertEqual((destination / 'site/docs/api/System/Object/index.html').read_text(), 'System.Runtime.dll')

    def test_corrupt_or_escaping_archive_preserves_previous_snapshot(self):
        for extra in (None, 'site/docs/api/../../escape'):
            with self.subTest(extra=extra), tempfile.TemporaryDirectory() as temporary:
                root = Path(temporary)
                destination = root / 'output'
                destination.mkdir()
                (destination / 'previous').write_text('keep')
                manifest = self.fixture(root, extra)
                if extra is None:
                    (root / 'reference.zip').write_bytes(b'corrupt')
                with self.assertRaises(ValueError):
                    extract_snapshot(manifest, destination)
                self.assertEqual((destination / 'previous').read_text(), 'keep')


if __name__ == '__main__':
    unittest.main()
