#!/usr/bin/env python3
"""Build one RavenDoc site from Markdown, reference metadata and tested samples."""
import argparse
from datetime import date
import hashlib
from html import escape, unescape
from html.parser import HTMLParser
from pathlib import Path
import posixpath
import shutil
import json
import re
import subprocess
import sys
from textwrap import dedent
from zipfile import ZIP_DEFLATED, ZipFile
from urllib.parse import urljoin, urlsplit, urlunsplit, unquote
from native_api_snapshot import extract_snapshot

ROOT = Path(__file__).resolve().parent.parent
SOURCE = ROOT / 'website'
OUTPUT = ROOT / 'target/website'
NATIVE_PREVIEW = ROOT / 'target/native-api-preview.json'
NATIVE_SNAPSHOT = ROOT / 'api-docs/native-reference.json'


def blog_pages(folder):
    """Use each post's filename, heading and opening paragraph for its listings."""
    posts = []
    for path in sorted(folder.glob('*.md'), reverse=True):
        if path.name == 'index.md':
            continue
        if not re.fullmatch(r'\d{4}-\d{2}-\d{2}-[a-z0-9]+(?:-[a-z0-9]+)*', path.stem):
            raise ValueError(f'Expected a dated blog filename: {path}')
        published = date.fromisoformat(path.name[:10])
        heading, separator, body = path.read_text().partition('\n\n')
        if not heading.startswith('# ') or not separator or not body.strip():
            raise ValueError(f'Expected a blog title and introductory paragraph: {path}')
        title = escape(heading[2:].strip())
        summary = escape(' '.join(body.split('\n\n', 1)[0].split()))
        timestamp = f'<time datetime="{published}">{published:%B} {published.day}, {published.year}</time>'
        posts.append((path, title, summary, timestamp))
    if not posts:
        raise ValueError('The blog needs a published post for the homepage announcement')
    return posts


def legacy_api_content(content):
    """Adapt native sidecar IDs only for the temporary CLI reference render."""
    for name in ('System.Environment', 'System.Storage.FileText',
                 'System.Storage.Metadata', 'System.Runtime.InteropServices.NativeMemory'):
        content = content.replace('uid: N:' + name + '\n', 'uid: T:' + name + '\n')
    # The pinned CLI renderer keys named generic parameters by definition
    # arity, unlike native Function IDs and expanded CLI XML documentation IDs.
    return content.replace('uid: M:System.Web.Http.HttpServer.Serve(Function',
                           'uid: M:System.Web.Http.HttpServer.Serve(System.Func`2')


def excerpt(path, start, end, include_end=True):
    text = (ROOT / path).read_text(encoding='utf-8')
    first = text.index(start)
    last = text.index(end, first) + (len(end) if include_end else 0)
    return dedent(text[first:last]).rstrip()


class PageCheck(HTMLParser):
    def __init__(self):
        super().__init__()
        self.ids = set()
        self.links = []
        self.stack = []

    def handle_starttag(self, tag, attrs):
        if tag not in {'area', 'base', 'br', 'col', 'embed', 'hr', 'img', 'input', 'link', 'meta', 'param', 'source', 'track', 'wbr'}:
            self.stack.append(tag)
        attrs = dict(attrs)
        if 'id' in attrs:
            if attrs['id'] in self.ids:
                raise ValueError('Duplicate anchor: ' + attrs['id'])
            self.ids.add(attrs['id'])
        for attr in ('href', 'src'):
            if attr in attrs:
                self.links.append(attrs[attr])

    def handle_startendtag(self, tag, attrs):
        self.handle_starttag(tag, attrs)
        if self.stack and self.stack[-1] == tag:
            self.stack.pop()

    def handle_endtag(self, tag):
        if not self.stack or self.stack.pop() != tag:
            raise ValueError('Mismatched closing HTML tag: ' + tag)

    def check(self, path, pages, page_paths=None):
        # URLs are case-sensitive even when the local filesystem is not.
        if page_paths is None:
            page_paths = {str(page) for page in pages}
        if self.stack:
            raise ValueError('Unclosed HTML tags: ' + ', '.join(self.stack))
        for link in self.links:
            url = urlsplit(link)
            if url.scheme or url.netloc:
                continue
            target = (path.parent / unquote(url.path)).resolve() if url.path else path
            if target.is_dir():
                target /= 'index.html'
            if (not target.is_relative_to(OUTPUT.resolve()) or not target.is_file()
                    or (target.suffix.lower() == '.html' and str(target) not in page_paths)):
                raise ValueError(f'Missing local asset in {path.name}: {link}')
            if url.fragment and target in pages and unquote(url.fragment) not in pages[target].ids:
                raise ValueError(f'Missing anchor in {path.name}: {link}')


def write_equality_sample(downloads):
    """Keep the original project's bridge-specific build and verifier in the repository."""
    source = ROOT / 'docs/experiments/object-equality'
    with ZipFile(downloads / 'object-equality.zip', 'w', compression=ZIP_DEFLATED) as archive:
        for name in ('raven.toml', 'Main.rvn', 'expected.txt'):
            archive.write(source / name, 'object-equality/' + name)


def render(page, samples, html=False):
    for token, source in samples.items():
        marker = '{{' + token + '}}'
        if marker in page:
            value = excerpt(*source)
            page = page.replace(marker, escape(value) if html else value)
    if '{{' in page:
        raise ValueError('Unexpanded website placeholder')
    return page


def repository_links(markdown, repository):
    """Keep links to source files and validation records out of the site tree."""
    def source(match):
        path = match[1]
        if '..' in Path(path).parts or not (ROOT / path).is_file():
            return match[0]
        return f"({repository['url']}/blob/{repository['revision']}/{path}{match[2] or ''})"

    return re.sub(r'(?<=\])\((?:\.\./)+((?:docs|samples|tests|tools)/[^)#?\s]+)([#?][^)]*)?\)',
                  source, markdown)


def make_reference_links_relative(*, refresh_snapshot_navigation=False):
    # DocFX treats links into the surrounding site as external root-relative URLs.
    # Relativize HTML and the client-side navigation data for Pages project paths.
    def relative(value, page):
        url = urlsplit(value)
        if url.scheme or url.netloc or not url.path.startswith('/'):
            return value
        # Older native snapshots refer to these contributor notes. Keep the
        # symbol links usable until the next snapshot picks up the new sidecars.
        if url.path in {'/docs/async-builders.html', '/docs/reference-support.html'}:
            article = Path(url.path).stem
            return urlunsplit(('https', 'github.com', f'/marinasundstrom/neoCLR/blob/main/api-docs/{article}.md',
                               url.query, url.fragment))
        parent = page.relative_to(OUTPUT).parent.as_posix()
        path = posixpath.relpath(url.path.lstrip('/') or '.', parent)
        if url.path.endswith('/'):
            path += '/'
        return urlunsplit(('', '', path, url.query, url.fragment))

    attribute = re.compile(r'\b(href|src)=("|\')(/[^"\']*)\2')
    if refresh_snapshot_navigation:
        # The native snapshot ships its own page headers. Take the rendered menu
        # from the surrounding site so dropdowns and future changes carry over.
        menu = re.compile(r'<nav class="site-navigation"[^>]*>.*?</nav>', re.S)
        homepage_menu = menu.search((OUTPUT / 'index.html').read_text())[0]
        root_menu = re.sub(r'href="([^"]+)"',
                           lambda m: 'href="' + urljoin('/', m[1]) + '"', homepage_menu)
    for page in OUTPUT.rglob('*.html'):
        def replace_attribute(match):
            value = relative(unescape(match.group(3)), page)
            return f'{match.group(1)}={match.group(2)}{escape(value, quote=True)}{match.group(2)}'

        html = page.read_text(encoding='utf-8')
        if refresh_snapshot_navigation and page.is_relative_to(OUTPUT / 'docs/api'):
            html = menu.sub(lambda _: root_menu, html, count=1)
        # Both RavenDoc passes use a text-only footer. Add the project links
        # before relativizing so nested API pages also work on GitHub Pages.
        if '<footer>' in html and 'class="project-footer-links"' not in html:
            html = html.replace('</footer>', ' · <span class="project-footer-links">'
                                '<a href="/about/">About neoCLR</a> · '
                                '<a href="/proposals/">Project direction</a> · '
                                '<a href="https://github.com/marinasundstrom/neoCLR/blob/main/LICENSE">MIT license</a></span></footer>')
        html = re.sub(r'<[^>]+>', lambda tag: attribute.sub(replace_attribute, tag.group(0)), html)
        page.write_text(html, encoding='utf-8')

    for page in (OUTPUT / 'docs').rglob('toc.json'):
        def visit(value):
            if isinstance(value, dict):
                for key, child in value.items():
                    if key in {'href', 'topicHref', 'tocHref'} and isinstance(child, str):
                        value[key] = relative(child, page)
                    else:
                        visit(child)
            elif isinstance(value, list):
                for child in value:
                    visit(child)
        toc = json.loads(page.read_text(encoding='utf-8'))
        visit(toc)
        page.write_text(json.dumps(toc), encoding='utf-8')


def check_reference_links():
    # DocFX validates its own content graph. Also check links from generated HTML
    # into the surrounding website, including root-relative overview links.
    class ReferenceLinks(HTMLParser):
        def handle_starttag(self, tag, attrs):
            for name, value in attrs:
                if name not in ('href', 'src') or not value:
                    continue
                url = urlsplit(value)
                if url.scheme or url.netloc or not url.path:
                    continue
                path = unquote(url.path)
                target = ((OUTPUT / path.lstrip('/')) if path.startswith('/')
                          else self.page.parent / path).resolve()
                if target.is_dir():
                    target /= 'index.html'
                if not target.is_relative_to(OUTPUT.resolve()) or not target.is_file():
                    raise ValueError(f'Missing API reference link in {self.page.name}: {value}')

    for page in OUTPUT.rglob('*.html'):
        parser = ReferenceLinks()
        parser.page = page
        parser.feed(page.read_text(encoding='utf-8'))


def register_manual_api_routes():
    """Keep documented renderer limitations visible, rather than excluding types."""
    path = OUTPUT / 'xref-map.json'
    xrefs = json.loads(path.read_text())
    for name, entry in json.loads((ROOT / 'api-docs/manual-types.json').read_text()).items():
        target = entry['output']
        if not entry['reason'] or not (OUTPUT / target).is_file():
            raise ValueError('Missing manual API entry or reason: ' + name)
        previous = xrefs.get('T:' + name)
        if previous and previous != target and not (OUTPUT / previous).is_file():
            # Namespace promotion leaves a registered container route without a page.
            # Preserve already-rendered links to it with a checked redirect.
            alias = OUTPUT / previous
            alias.parent.mkdir(parents=True, exist_ok=True)
            relative = posixpath.relpath(target, posixpath.dirname(previous))
            alias.write_text('<!doctype html><html lang="en"><head><meta charset="utf-8">'
                             '<title>Public type reference</title></head><body>'
                             f'<p><a href="{escape(relative)}">{escape(name)}</a></p>'
                             '<script>location.replace(' + json.dumps(relative) + ');</script></body></html>')
        xrefs['T:' + name] = target
        for uid, anchor in entry['members'].items():
            xrefs[uid] = target + ('#' + anchor if anchor else '')
    path.write_text(json.dumps(xrefs, indent=2) + '\n')


def register_native_indexer_routes(audit):
    """CoreProbe omits the extension indexer. Both overloads share a native page."""
    target = 'docs/api/System/Collections/SequenceAccess/indexer_Item.html'
    if not (audit / 'site' / target).is_file():
        raise ValueError('Missing native SequenceAccess indexer: ' + target)
    path = OUTPUT / 'xref-map.json'
    xrefs = json.loads(path.read_text())
    xrefs['P:System.Collections.SequenceAccess.Item'] = target
    xrefs['M:System.Collections.SequenceAccess.get_Item'] = target
    path.write_text(json.dumps(xrefs, indent=2) + '\n')


def register_manual_member_routes():
    path = OUTPUT / 'xref-map.json'
    xrefs = json.loads(path.read_text())
    for uid, entry in json.loads((ROOT / 'api-docs/manual-members.json').read_text()).items():
        target = entry['output']
        if not entry.get('reason') or not (OUTPUT / target.split('#', 1)[0]).is_file():
            raise ValueError('Missing manual member entry or reason: ' + uid)
        parser = PageCheck()
        parser.feed((OUTPUT / target.split('#', 1)[0]).read_text())
        if '#' in target and target.split('#', 1)[1] not in parser.ids:
            raise ValueError('Missing manual member anchor: ' + uid)
        xrefs[uid] = target
    path.write_text(json.dumps(xrefs, indent=2) + '\n')


def check_api_coverage():
    import xml.etree.ElementTree as ET
    xrefs = {uid.replace('+', '.').replace('..ctor', '.#ctor'): path
             for uid, path in json.loads((OUTPUT / 'xref-map.json').read_text()).items()}
    types = json.loads((ROOT / 'api-docs/types.json').read_text())
    exclusions = json.loads((ROOT / 'api-docs/exclusions.json').read_text())
    comments = {node.attrib['name']: node for node in
                ET.parse(ROOT / 'api-docs/NeoCLR.CoreProbe.xml').findall('./members/member')}
    for name in types:
        uid = 'T:' + name
        if uid in exclusions:
            continue
        if uid not in xrefs or not (OUTPUT / xrefs[uid].split('#', 1)[0]).is_file():
            raise ValueError('Missing public type reference: ' + uid)
        page = OUTPUT / xrefs[uid].split('#', 1)[0]
        if uid not in comments or 'member-summary--empty' in page.read_text():
            print('API descriptions still needed: ' + name, flush=True)
    for uid, node in comments.items():
        normalized = re.sub(r'``[0-9]+', '', uid.split('(', 1)[0])
        selected = uid.startswith('T:') and uid[2:] in types or (
            uid[:2] in ('M:', 'P:', 'F:') and any(normalized[2:].startswith(name + '.') for name in types if 'T:' + name not in exclusions))
        if not selected or normalized in exclusions:
            continue
        if normalized not in xrefs:
            raise ValueError('Documented API missing from generated reference: ' + uid)
        summary = node.find('summary')
        if summary is None or not ''.join(summary.itertext()).strip():
            print('API summary still needed: ' + uid, flush=True)


def write_legacy_routes():
    xrefs = {uid.replace('+', '.').replace('..ctor', '.#ctor'): path
             for uid, path in json.loads((OUTPUT / 'xref-map.json').read_text()).items()}
    # The former CLI type moved to System.Runtime in the native library.
    # Its migration guide exists in both the standalone and overlaid site.
    if (OUTPUT / 'docs/value.html').is_file():
        xrefs.setdefault('T:System.Value', 'docs/value.html')
    routes = json.loads((ROOT / 'api-docs/legacy-routes.json').read_text())
    for name, route in routes.items():
        if route['uid'] not in xrefs:
            raise ValueError('Missing legacy API target: ' + route['uid'])
        target = posixpath.relpath(xrefs[route['uid']], 'docs/api')
        anchors = {anchor: posixpath.relpath(xrefs[uid], 'docs/api')
                   for anchor, uid in route['anchors'].items() if uid in xrefs}
        body = ''.join(f'<p id="{escape(anchor)}"><a href="{escape(href)}">Member reference</a></p>'
                       for anchor, href in anchors.items())
        (OUTPUT / 'docs/api' / name).write_text(
            '<!doctype html><html lang="en"><head><meta charset="utf-8">'
            '<meta name="viewport" content="width=device-width, initial-scale=1">'
            '<title>API reference moved · neoCLR</title></head><body>'
            f'<h1>API reference moved</h1><p><a href="{escape(target)}">Open the RavenDoc reference</a></p>'
            + body + '<script>const routes=' + json.dumps(anchors) + ';'
            + 'location.replace(routes[decodeURIComponent(location.hash.slice(1))] || '
            + json.dumps(target) + ');</script></body></html>')


def selected_native_preview(audit=None):
    # A local audit selection may predate the committed API by months. Ordinary
    # builds must be reproducible; use an alternate audit only when requested.
    if audit is not None:
        audit = Path(audit).resolve()
        if not (audit / 'site/docs/api').is_dir():
            raise ValueError(f'Selected native API audit is missing: {audit}')
        return audit
    if NATIVE_SNAPSHOT.exists():
        return extract_snapshot(NATIVE_SNAPSHOT, ROOT / 'target/native-api-publication')
    return None


REFERENCE_FAMILIES = {
    'standard-library': 'Standard library',
    'neo-framework': 'Neo framework',
    'macros': 'Macros',
    'other-libraries': 'Other libraries',
}
FRAMEWORK_GUIDES = {
    'testing.html': 'Test discovery and execution',
    'benchmarking.html': 'Benchmark measurements',
}
STRUCTURAL_REFERENCES = {'structural-types', 'arrays', 'functions', 'tuples', 'unions',
                         'intersections', 'memory-views'}


def reference_family(path):
    """Choose the owner of an existing public route, including flat legacy type pages."""
    name = path.parts[0]
    if name in REFERENCE_FAMILIES:
        return name
    if name in FRAMEWORK_GUIDES:
        return 'neo-framework'
    if path.stem in STRUCTURAL_REFERENCES:
        return 'standard-library'
    if name == 'signals.html':
        return 'neo-framework'
    if name == 'api' and len(path.parts) > 1:
        root = path.parts[1].split('.')[0]
        if root == 'System':
            return 'standard-library'
        if root == 'Neo':
            return 'neo-framework'
        if path.parts[1] != 'index.html':
            return 'other-libraries'
    return None


def top_level_navigation_items(panel):
    """Keep each RavenDoc module and its complete nested symbol tree together."""
    depth = 0
    for tag in re.finditer(r'<li\b[^>]*>|</li>', panel):
        if tag[0] == '</li>':
            depth -= 1
            if depth == 0:
                yield panel[start:tag.end()]
        else:
            if depth == 0:
                start = tag.start()
            depth += 1


def share_api_navigation(site):
    """Serve a scoped symbol tree and an offline index for each reference family."""
    docs = site / 'docs'
    shared = docs / 'api/api-navigation.html'
    panel = re.compile(r'<nav\b[^>]*class="api-navigation-panel"[^>]*>.*?</nav>', re.S)
    native = panel.search(shared.read_text())
    if not native:
        raise ValueError('Final API navigation panel is missing')

    def link(href, title):
        return f'<li><a href="{escape(href, quote=True)}"><span>{escape(title)}</span></a></li>'

    trees = {key: [] for key in REFERENCE_FAMILIES}
    indexes = {key: [] for key in REFERENCE_FAMILIES}
    for item in top_level_navigation_items(native[0]):
        href = unescape(re.search(r'<a\b[^>]*href="([^"]+)"', item)[1])
        title = re.search(r'(?:summary|a)\b[^>]*title="([^"]+)"', item)
        route = Path(posixpath.normpath(posixpath.join('api', href)))
        family = reference_family(route)
        if family:
            trees[family].append(item)
            indexes[family].append((href, unescape(title[1]) if title else route.stem))

    for name, title in FRAMEWORK_GUIDES.items():
        indexes['neo-framework'].append(('../' + name, title))
        trees['neo-framework'].append(link('../' + name, title))
    macro_article = docs / 'macros/index.html'
    if macro_article.exists():
        for anchor, title in re.findall(r'<h2 id="([^"]+)">([^<]+)</h2>', macro_article.read_text()):
            if anchor == 'api-browser-heading':
                continue
            href = '../macros/index.html#' + anchor
            indexes['macros'].append((href, unescape(title)))
            trees['macros'].append(link(href, unescape(title)))

    directories = [(f'../{key}/index.html', title) for key, title in REFERENCE_FAMILIES.items()]
    indexes[None] = directories
    trees[None] = [link(*entry) for entry in directories]
    menus = {}
    for family, items in trees.items():
        home = [('../index.html', 'API reference')]
        if family:
            home.append((f'../{family}/index.html', REFERENCE_FAMILIES[family]))
        listing = ''.join(link(*entry) for entry in home) + ''.join(items)
        html = (f'<nav class="api-navigation-panel" aria-label="API reference"><ul>{listing}</ul>'
                '<p id="navigation-empty" hidden>No matching pages.</p></nav>')
        asset = shared.with_name(f'navigation-{family or "overview"}.html')
        asset.write_text(html)
        menus[family] = (asset, hashlib.sha256(html.encode()).hexdigest()[:16], home + indexes[family])

    assets = {shared} | {asset for asset, _, _ in menus.values()}
    count = 0
    for page in site.rglob('*.html'):
        if page in assets:
            continue
        original = page.read_text()
        if page.parent == docs and page.name in FRAMEWORK_GUIDES:
            original = original.replace('class="api-navigation-panel documentation-navigation"', 'class="api-navigation-panel"').replace('<h2 id="api-browser-heading">Guides</h2>', '<h2 id="api-browser-heading">API Browser</h2>')
        if not panel.search(original):
            continue
        family = reference_family(page.relative_to(docs)) if page.is_relative_to(docs) else None
        asset, version, entries = menus[family]
        fallback = []
        for href, title in entries:
            path, separator, fragment = href.partition('#')
            relative = posixpath.relpath(shared.parent / path, page.parent)
            fallback.append(link(relative + separator + fragment, title))
        source = posixpath.relpath(asset, page.parent) + '?v=' + version
        replacement = (f'<nav data-navigation-src="{escape(source, quote=True)}" '
                       f'class="api-navigation-panel" aria-label="API reference"><ul>{"".join(fallback)}</ul></nav>')
        updated = panel.sub(lambda _: replacement, original)
        updated = updated.replace('<h2 id="api-browser-heading">API Browser</h2>',
                                  f'<h2 id="api-browser-heading">{REFERENCE_FAMILIES.get(family, "API reference")}</h2>')
        page.write_text(updated)
        count += 1
    return count


def remove_snapshot_release_notices(site):
    """Remove banners embedded in previously generated API snapshots."""
    banner = re.compile(r'<div class="release-notice"[^>]*>.*?</div>', re.S)
    for path in site.rglob('*.html'):
        content = path.read_text()
        updated = banner.sub('', content)
        if updated != content:
            path.write_text(updated)


def check_xref_targets(site):
    """Check the final public routes, including IDs never linked from HTML."""
    targets = json.loads((site / 'xref-map.json').read_text())
    pages = {path.relative_to(site).as_posix() for path in site.rglob('*.html')}
    anchors = {}
    missing = []
    for uid, target in targets.items():
        page, _, fragment = target.partition('#')
        if page in pages and fragment and page not in anchors:
            parser = PageCheck()
            parser.feed((site / page).read_text())
            anchors[page] = parser.ids
        if page not in pages or (fragment and fragment not in anchors[page]):
            missing.append(f'{uid} -> {target}')
    if missing:
        raise ValueError(f'{len(missing)} missing cross-reference targets: ' + ', '.join(missing[:10]))


def publish_site(staging, destination, audit):
    # Finish the selected reference before exposing any pages to the local server.
    if audit is not None:
        subprocess.run([sys.executable, str(ROOT / 'docs/experiments/native-library-documentation-audit/preview.py'),
                        str(audit), '--site', str(staging)], check=True)
    check_xref_targets(staging)
    shutil.rmtree(destination, ignore_errors=True)
    staging.rename(destination)


def public_api_articles(guide_toc, reference_toc):
    """Select authored API pages from the two menus and required symbol routes."""
    root = ROOT / 'api-docs'
    articles = {}
    for toc in (guide_toc, reference_toc):
        for name in re.findall(r'^\s*href: docs/([\w.-]+\.md)(?:#[^\s]+)?$', toc, re.M):
            articles[Path('docs', name).with_suffix('.html')] = root / name
    # Some types have no generated page. Keep their reference available by
    # symbol even when the type is not an application guide.
    for entry in json.loads((root / 'manual-types.json').read_text()).values():
        destination = Path(entry['output'])
        source = root / entry['source']
        if articles.setdefault(destination, source) != source:
            raise ValueError(f'Conflicting API articles for {destination}')
    return [(source, destination) for destination, source in sorted(articles.items())]


def main():
    global OUTPUT
    publish_destination = OUTPUT
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--native-audit', type=Path, help='Explicitly preview an uncommitted native API audit')
    args = parser.parse_args()
    audit = selected_native_preview(args.native_audit)
    subprocess.run([sys.executable, str(ROOT / 'scripts/build-api-docs.py'), '--check'], check=True)
    OUTPUT = publish_destination.with_name(publish_destination.name + '-next')
    if OUTPUT.exists():
        shutil.rmtree(OUTPUT)
    OUTPUT.mkdir(parents=True)
    for name in ('custom.css', 'mark.svg', 'favicon.svg', 'architecture.svg',
                 'runtime-layers.svg', 'metadata-format.svg', 'gc-allocation-cpu.svg',
                 'lazy-jit-load-curves.svg', 'lazy-jit-cold-traffic.svg'):
        shutil.copyfile(SOURCE / name, OUTPUT / name)
    raven = 'docs/experiments/raven-target/samples/'
    samples = {
        'MONEY_PER_DURATION': ('samples/money-per-duration/Main.rvn', '    let rate =', '\n}', False),
        'RECORD_READING': ('docs/validation/record-copies-20261226/BaseLibrary/Reading.rvn', 'public open record', '\n', False),
        'RECORD_MEASURED': ('docs/validation/record-copies-20261226/DerivedApp/Measured.rvn', 'public record', '\n', False),
        'RECORD_MOVE': ('docs/validation/record-copies-20261226/Main.rvn', 'func Move(', '\n\n', False),
        'RECORD_MOVE_CALL': ('docs/validation/record-copies-20261226/Main.rvn', '    let original = Measured(', '\n    if Object.ReferenceEquals', False),
        'POST_LIST_TEMPLATE': ('samples/web/html/Main.rvn', '            template! {', '\n            }', True),
        'FIELD_NOTES_INDEX': ('samples/web/html/pages/index.md', '---', '## Recent posts', True),
        'SHIPPING_INVALID_WEIGHT_TEST': ('samples/web/shipping/test/QuoteHandlerTests.rvn', 'async func `The quote handler rejects zero weight', '\n}', True),
        'SHIPPING_TEST_FACTORY': ('samples/web/shipping/test/QuoteIntegrationTests.rvn', 'func ShippingFactory(', '\n}', True),
        'SHIPPING_RENDERED_FORM_TEST': ('samples/web/shipping/test/QuoteIntegrationTests.rvn', 'async func SubmitForm(', '\n}', True),
        'NEO_WEB_HELLO_PROGRAM': ('samples/web/hello/Main.rvn', 'import System.*', '\n}', True),
        'NEO_WEB_TYPED_ITEM': ('samples/web/src/WebDemo.Logic/Endpoints.rvn', 'public func Item(', '\n}', True),
        'NEO_WEB_MAPPED_ITEM': ('samples/web/src/WebDemo.Logic/ResultMapping.rvn', 'public func MappedItem(', '\n}', True),
        'NEO_WEB_MAPPER_REGISTRATIONS': ('samples/web/src/WebDemo/Main.rvn', '    _ = builder.Services.AddKeyedSingleton<HttpResultMapper>', '\n    builder.Services.AddSingleton<XmlHttpInputFormatter>', False),
        'NEO_WEB_VERSIONED_ITEMS': ('samples/web/src/WebDemo/Main.rvn', 'func MapVersionedItems(', '\n}', True),
        'NEO_WEB_UNION_CONTRACTS': ('samples/web/src/WebDemo/Main.rvn', '    builder.Services.ConfigureHttpJsonOptions(', '\n    })!', True),
        'NEO_WEB_OPENAPI_ROUTES': ('samples/web/src/WebDemo/Main.rvn', '    _ = app.MapOpenApi()?', '    app.Use(LogRequest)', False),
        'NEO_WEB_SERVER_SETTINGS': ('samples/web/appsettings.toml', '[Server]', 'Backlog = 128', True),
        'NEO_WEB_PORT_OVERRIDE': ('samples/web/src/WebDemo/Main.rvn', '    if arguments.Length > 0 && !listEndpoints && !openApi', '\n    }', True),
        'NEO_WEB_WAIT_FOR_ABORT': ('samples/web/src/WebDemo.Logic/Endpoints.rvn', 'public async func WaitForAbort(', '\n}', True),
        'NEO_WEB_CACHE_ENDPOINTS': ('samples/web/src/WebDemo/Main.rvn', '    app.MapGet("/cached", Computed)?', '    app.MapGet("/cache-stats", CacheStatistics)?', True),
        'NEO_WEB_VISIT': ('samples/web/src/WebDemo.Logic/Endpoints.rvn', 'public func Visit(', '\n}', True),
        'NEO_WEB_MIDDLEWARE': ('samples/web/src/WebDemo/Main.rvn', '    app.Use(LogRequest)?', '    app.UseMiddleware<DemoResponseCacheMiddleware>()?', True),
        'NEO_WEB_CREATE_GREETING': ('samples/web/src/WebDemo.Logic/Endpoints.rvn', 'public func CreateGreeting(', '\n}', True),
        'NEO_WEB_XML_FORMATTERS': ('samples/web/src/WebDemo/Main.rvn', '    builder.Services.AddSingleton<XmlHttpInputFormatter>', '    let Ok(app) = builder.Build()', False),
        'NEO_WEB_GREETING': ('samples/web/src/WebDemo.Logic/Endpoints.rvn', 'public func Greeting(', '\n}', True),
        'NATIVE_NUMBER_C': ('docs/experiments/native-pointers/imports/numbers.c', 'int32_t *get_number', '    return *address;\n}', True),
        'NATIVE_NUMBER_IMPORTS': ('docs/experiments/native-pointers/imports/Main.rvn', 'import System.*', '\nunsafe func Main', False),
        'NATIVE_NUMBER_MAIN': ('docs/experiments/native-pointers/imports/Main.rvn', 'unsafe func Main', '\n}', True),
        'NATIVE_NUMBER_RUN': ('docs/experiments/native-pointers/imports/README.md', 'cc -dynamiclib', '\n```', False),
        'NATIVE_EXPORT_CONSUMER': ('tools/native/samples/native-interop/consumer.c', '#include "app.h"', '\n}', True),
        'NATIVE_CALLBACK_IMPORT': ('runtime/System.Runtime/test/NativeCallbackTests/Imports.rvn', 'import System.Runtime.InteropServices.*', '\n\n[NativeImport("native-callback-fixture", EntryPoint: "native_callback_twice")]', False),
        'NATIVE_CALLBACK_FUNCTION': ('runtime/System.Runtime/test/NativeCallbackTests/Tests.rvn', 'func AddOne', '\n\n[Test]\nunsafe func `Native callbacks preserve', False),
        'NEOIL_TOUR': ('samples/neoil-tour/main.neoil', '.module ILTour', '\n.end', True),
        'NEOIL_FUNCTION': ('samples/neoil-tour/main.neoil', '.function Main', '\n.end', True),
        'NEOIL_VOID': ('samples/neoil-tour/main.neoil', '.function Identity', '\n.function Main', False),
        'LOGGING_INTRO_SAMPLE': ('samples/extensions/src/LoggingIntro/Examples/Extensions/Introductions/Logging/Main.rvn', 'func Main()', '\n}', True),
        'LOGGING_STRUCTURED_SAMPLE': ('samples/structured-logging/Main.rvn', '    logger.LogStructured(LogLevel.Information, EventId(42', 'D2}]")', True),
        'DI_GREETING_SAMPLE': ('docs/experiments/dependency-injection/sample/Greeting.rvn', 'public func CreateGreeting(', '\n}', True),
        'LOCALIZED_GREETING_SAMPLE': ('samples/extensions/src/ExtensionsDemo/Examples/Extensions/GreetingService.rvn', '    func Greet()', '\n    }', True),
        'OPTIONS_RELOAD_SAMPLE': ('samples/extensions/src/OptionsIntro/Examples/Extensions/Introductions/Options/Main.rvn', '    configuration["App:Greeting"] =', '    configuration.Reload()', True),
        'CONFIGURATION_PRECEDENCE_SAMPLE': ('samples/extensions/src/ConfigurationIntro/Examples/Extensions/Introductions/Configuration/Main.rvn', 'func Main()', '\n}', True),
        'SQL_PERSON_MODEL': ('docs/experiments/postgresql-people/Main.rvn', 'public class Person', '\n}', True),
        'SQL_POSITIONAL_PEOPLE': ('docs/experiments/postgresql-people/Main.rvn', '    let positional', '\n\n    let parameters', False),
        'SQL_NAMED_PEOPLE': ('docs/experiments/postgresql-people/Main.rvn', '    let parameters', '\n    return Ok', False),
        'FUNCTION_OPERATIONS': ('docs/experiments/function-types/Callbacks.rvn', 'public func AddOne', '\npublic func Forward', False),
        'FUNCTION_BINDINGS': ('docs/experiments/function-types/Callbacks.rvn', '    let first:', '\n    let repeated:', False),
        'ATTRIBUTE_ROUTE_DECLARATION': ('docs/experiments/attribute-introspection/Routes.rvn', 'public union CatalogRoutes {', '\n}', True),
        'ATTRIBUTE_ROUTE_READING': ('docs/experiments/attribute-introspection/Routes.rvn', 'func ReadRouteDeclarations()', '\n}', True),
        'COMPARER_MAP_SAMPLE': (raven + 'library-comparers.rvn', '    let files = HashMap<string, int>(StringComparer.Ordinal)', '\n    files.Set', False),
        'JSON_DOM_SAMPLE': ('docs/experiments/json-dom/Sample.rvn', 'func AddAcknowledgement(', '\n}', True),
        'HTTP_CONTEXT_SAMPLE': ('docs/experiments/http-context/Sample.rvn', 'async func ReplyToNext(', '\n}', True),
        'HTTP_VERB_SAMPLE': ('docs/experiments/http-verbs/Sample.rvn', 'async func ReplaceText(', '\n}', True),
        'HTTP_POST_SAMPLE': ('docs/experiments/http-post/Sample.rvn', 'async func PostText(', '\n}', True),
        'HTTP_SERVE_CONTEXT_SAMPLE': ('docs/experiments/http-context-serve/Sample.rvn', 'async func Handle(', '\n}', True),
        'HTTP_MAPPED_CLIENT_SAMPLE': ('docs/experiments/json-object-mapping/HttpClient.rvn', 'class ReportClient {', '\n}', True),
        'HTTP_NESTED_READ_SAMPLE': ('docs/experiments/json-object-mapping/NestedHttpApplication.rvn', 'func Acknowledge(', '\n}', True),
        'HTTP_CLIENT_OVERVIEW_SAMPLE': ('docs/experiments/http-client/Overview.rvn', 'class GreetingClient {', '\n}', True),
        'NATIVE_HTTP_ENTRY_SAMPLE': ('docs/experiments/http-context-serve/Sample.rvn', 'async func Main()', '\n}', True),
        'HTTP_CLIENT_MAIN_SAMPLE': ('docs/experiments/http-client/Overview.rvn', 'async func Main()', '\n}', True),
        'HTTP_CLIENT_SAMPLE': ('docs/experiments/http-client/Main.rvn', 'async func ReadGreeting(', '\n}', True),
        'SOCKET_SERVER_SAMPLE': ('docs/experiments/socket-echo/Server.rvn', 'async func Serve(', '\n}', True),
        'DNS_RESOLVE_SAMPLE': ('docs/experiments/socket-client/Main.rvn', 'async func ResolveHost()', '\n}', True),
        'OBJECT_DISPLAY_SAMPLE': ('docs/experiments/object-display/Main.rvn', 'open class Plain', '\nfunc Main()', False),
        'ERROR_CONTEXT_PROPAGATION_SAMPLE': ('runtime/System.Runtime/test/ErrorContextTests/NeoClr/RuntimeTests/Tests.rvn', 'func Propagate()', '\n}', True),
        'ERROR_CONTEXT_DEBUG_SAMPLE': ('runtime/System.Runtime/test/ErrorContextTests/NeoClr/RuntimeTests/Tests.rvn', '[Conditional("DEBUG")]', '\n}', True),
        'KNOWN_ERROR_PROPAGATION_SAMPLE': ('docs/experiments/adhoc-error-unions/Config.rvn', 'public func ParseConfig(', '\n}', True),
        'WEB_ERROR_BOUNDARY_SAMPLE': ('docs/experiments/endpoint-errors/Consumer.rvn', 'func Configure(', '\n}', True),
        'XML_CONSTRUCTION_ERROR_MATCH': ('docs/validation/xml-construction-errors/Main.rvn', 'func Describe(', '\n}', True),
        'XML_CONTACT_PHONE_EXPRESSION': ('samples/xml-elements/Main.rvn', '            XmlElement.Create("Phone", [', '            ])?,', True),
        'ADHOC_ERROR_UNION_SAMPLE': ('docs/experiments/adhoc-error-unions/Config.rvn', 'public func LoadConfig(', '\n}', True),
        'CONSOLE_CTRL_C': ('docs/experiments/console-read-key/CtrlC.rvn', 'func Main()', '\n}', True),
        'CONSOLE_PROPAGATION_SAMPLE': ('docs/experiments/console-streams/Propagation.rvn', 'func ReadInput()', '\nfunc Main()', False),
        'CONSOLE_IF_LET_SAMPLE': ('docs/experiments/console-streams/IfLet.rvn', 'func ReadInput()', '\nfunc Main()', False),
        'STORAGE_POC_SAMPLE': ('docs/experiments/storage-poc/Main.rvn', 'async func Main()', '\n}', True),
        'STRUCT_DEFAULT_DECLARATION': ('docs/experiments/struct-defaults/Program.rvn', 'struct Plain {', 'struct Empty {}', False),
        'STRUCT_DEFAULT_USAGE': ('docs/experiments/struct-defaults/Program.rvn', '    let first = Plain(42, 4294967297L)', '    let another: Object = second', True),
        'MEMORY_WINDOW_SAMPLE': ('docs/experiments/native-spans/Main.rvn', '    let data: byte[] = [10b, 20b, 30b, 40b]', '    tail[0] = 99b', True),
        'ARRAY_TOUR': (raven + 'library-array-tour.rvn', 'import System.*', '\n}', True),
        'TASK_AWAIT_SAMPLE': (raven + 'library-async-default-queue.rvn', 'func Describe', '\n    return ()\n}', True),
        'TASK_RUN_SAMPLE': ('docs/experiments/task-run/UnitAwait.rvn', 'import System.*', '\n}', True),
        'TASK_WORKER_SAMPLE': (raven + 'library-async-default-queue.rvn', 'import System.*', '\n    return ()\n}', True),
        'TASK_PROMISE_SAMPLE': (raven + 'library-task-producer.rvn', 'import System.*', '\n    await printing\n}', True),
        'TASK_PROPAGATION_SAMPLE': (raven + 'library-task-propagation.rvn', 'async func Read', '\n}\n', True),
        'TASK_RESULT_SAMPLE': (raven + 'library-task-result.rvn', 'import System.*', '\n    await printing\n}', True),
        'TASK_CANCELLATION_SAMPLE': (raven + 'library-async-cancellation.rvn', 'import System.*', '\n    promise.Cancel()\n}', True),
        'PARCEL_COUNT_BENCHMARK': ('samples/cli/parcel-count/benchmark/CartonBenchmarks.rvn', 'import Neo.Benchmarking.*', '\n}', True),
        'PARCEL_COUNT_FIRST_TEST': ('samples/cli/parcel-count/test/CartonTests.rvn', 'import System.*', 'Assert.Equal(0, Cartons.Required(0))', True),
        'PARCEL_COUNT_MANIFEST': ('samples/cli/parcel-count/raven.toml', '[project]', 'sources = ["src/*.rvn"]', True),
        'SHIPPING_MANIFEST': ('samples/shipping-manifest/raven.toml', '[project]', 'optimize = true', True),
        'SHIPPING_PROGRAM': ('samples/shipping-manifest/Main.rvn', 'import System.*', '\n}', True),
        'PROJECT_SAMPLE': ('docs/experiments/raven-target/msbuild/Demo.rvnproj', '<Project', '</Project>', True),
        'CLOCK_SAMPLE': (raven + 'library-instants.rvn', 'func ShowCurrentTime', '\n}', True),
        'INTROSPECTION_SAMPLE': (raven + 'library-introspection-tour.rvn', '    let assembly', '    for module', False),
        'UNION_SAMPLE': (raven + 'library-query-terminals.rvn', 'func PrintOptional', '\nfunc OnlyPositive', False),
        'CALLBACK_CHECK': ('docs/experiments/boolean-callbacks/Main.rvn', 'func CheckStatus', '\n', False),
        'CALLBACK_DECLARATIONS': ('docs/experiments/boolean-callbacks/Main.rvn', 'class Calls', '\n}', True),
        'CALLBACK_USE': ('docs/experiments/boolean-callbacks/Main.rvn', '    let calls = Calls()', '\n    if !ok', False),
        'PENDING_OUTCOMES': ('docs/experiments/pending-read/expected.txt', 'Cancellation acknowledged:', 'Hi copied once', True),
        'OBJECT_KEYS': ('docs/experiments/object-equality/Main.rvn', '    let first = Key(42)', '\n    Check(!Object.ReferenceEquals(first', False),
        'OBJECT_OUTCOMES': ('docs/experiments/object-equality/expected.txt', 'Equal keys remain', 'Equal keys supply equal hashes', True),
        'MEMORY_RESULTS': ('docs/experiments/storage-provider/expected.txt', 'Memory', 'Hello, värld!', True),
        'DISK_RESULTS': ('docs/experiments/storage-provider/expected.txt', 'Disk', 'Hello, värld!', True),
        'STORAGE_ROOTS': ('docs/experiments/storage-provider/Main.rvn', '    let root = RequirePath("/")', '    let temporary = RequireDirectory(memory, root)', True),
        'FILE_OUTPUT': ('docs/experiments/storage-poc/expected.txt', 'Created message.txt', 'Existing file: AlreadyExists', True),
        'DATETIME_UNION_SAMPLE': (raven + 'library-time-zones.rvn', 'func Describe(', '\n}', True),
        'TIME_ZONE_SAMPLE': (raven + 'library-time-zones.rvn', 'func Main()', '\n}', True),
        'MONEY_DISPLAY_SAMPLE': ('samples/formatting/Main.rvn', '    let price = Money(', '\n\n    let india', False),
        'DATE_FORMAT_SAMPLE': (raven + 'library-date-formatting.rvn', 'func Main()', '\n}', True),
        'DATE_SAMPLE': (raven + 'library-calendar.rvn', '    CheckDate(Date.Create(day: 29', '    CheckDate(Date.FromDayNumber(-1))', True),
        'RAVEN_SAMPLE': (raven + 'library-propagation.rvn', 'func Normalize', '\n}', True),
        'IL_SAMPLE': ('examples/preview/result-void.neoil', '.function Complete', '.end', True),
        'COLLECTION_SAMPLE': (raven + 'library-collection-capabilities.rvn', 'func Read', '\nfunc Main', False),
        'FILE_SAMPLE': (raven + 'library-files.rvn', 'func Load', '\n}', True),
        'TEXT_SAMPLE': (raven + 'library-string-slices.rvn', 'func Extract', '\n}', True),
        'OUTCOME_OPERATORS_SAMPLE': (raven + 'library-outcome-operators.rvn', 'import System.*', '\n}', True),
        'QUERY_BASICS_SAMPLE': (raven + 'library-query-basics.rvn', 'import System.Collections.*', '\n    }\n}', True),
        'QUERY_NAMES_SAMPLE': (raven + 'library-query-names.rvn', 'import System.Linq.*', '\n}', True),
        'QUERY_SAMPLE': (raven + 'library-query-terminals.rvn', 'func OnlyPositive', '\n}', True),
    }
    samples.update({
        'GRAPHEME_COUNTS': (raven + 'library-grapheme-strings.rvn', '    let text =', '    ShowCharacters(text)', False),
        'GRAPHEME_ITERATION': (raven + 'library-grapheme-strings.rvn', 'func ShowCharacters', '\n}', True),
        'UTF8_ROUNDTRIP': (raven + 'library-utf8.rvn', 'func RoundTrip', '\n}', True),
    })
    samples.update({
        'NATIVE_ROUTING_SAMPLE': ('docs/experiments/aot-console/route-pattern.rvn', 'func Main()', '\n}', True),
        'GC_SAMPLE': ('docs/experiments/runtime-gc/Main.rvn', '    let retained =', '    Check(GC.PeakHeapObjectCount', False),
        'UNION_CONSTRUCTION_SAMPLE': ('docs/experiments/union-construction/Main.rvn', '    func Create(id:', '\n    }', True),
        'REFLECTION_CONSTRUCTION_SAMPLE': ('docs/experiments/reflection-members/Main.rvn', '    let model =', '    let _ = Field', False),
        'REFLECTION_FIELD_SAMPLE': ('docs/experiments/reflection-members/Main.rvn', '    let _ = Field', '    Check(Field', False),
    })
    tour = raven + 'library-introspection-tour.rvn'
    samples.update({
        'TOUR_ACQUISITION': (tour, '    let widget:', '\n    let assembly', False),
        'METADATA_TOUR_METHODS': (tour, '    let methods: Sequence<MethodInfo>', '\n    let flags', False),
        'TOUR_DISCOVERY': (tour, '    let assembly', '\n    if let Some(token) = description.MetadataToken', False),
        'TOUR_TOKENS': (tour, '    if let Some(token) = description.MetadataToken', '\n    let methods:', False),
        'TOUR_SEQUENCES': (tour, '    let methods:', '\n    let flags', False),
        'TOUR_MATCH': (tour, 'func MemberKind', '\n}', True),
        'TOUR_MEMBERS': (tour, '    let flags', '\n}', False),
    })
    # The full expected output is shared with the saved-project execution check.
    output_text = (ROOT / (raven + 'library-introspection-tour.expected.txt')).read_text().rstrip()
    array_output = (ROOT / (raven + 'library-array-tour.expected.txt')).read_text().rstrip()
    downloads = OUTPUT / 'samples'
    downloads.mkdir()
    for sample, screenshot in (('skia', 'afterglow-window.png'), ('neo-ui', 'canvas-controls.png'),
                               ('neo-ui', 'day-night-cycle.gif')):
        shutil.copyfile(ROOT / 'samples' / sample / screenshot, downloads / screenshot)
    shutil.copyfile(ROOT / "docs/experiments/reflection-members/Main.rvn", downloads / "reflection-members.rvn")
    shutil.copyfile(ROOT / "docs/experiments/runtime-gc/Main.rvn", downloads / "runtime-gc.rvn")
    shutil.copyfile(ROOT / "docs/experiments/task-run/Main.rvn", downloads / "task-run.rvn")
    shutil.copyfile(ROOT / "docs/experiments/task-run/UnitAwait.rvn", downloads / "task-run-await.rvn")
    for name in ('library-time-zones.rvn', 'library-date-formatting.rvn', 'library-comparers.rvn', 'library-array-tour.rvn', 'library-array-tour.expected.txt', 'library-task-propagation.rvn', 'library-task-result.rvn', 'library-async-default-queue.rvn', 'library-task-producer.rvn', 'library-async-cancellation.rvn', 'library-outcome-operators.rvn', 'library-outcome-operators.expected.txt', 'library-query-basics.rvn', 'library-query-basics.expected.txt', 'library-query-names.rvn', 'library-query-names.expected.txt', 'library-introspection-tour.rvn', 'library-introspection-tour.expected.txt', 'library-utf8.rvn', 'library-utf8.expected.txt', 'library-instants.rvn', 'library-propagation.rvn', 'library-collection-capabilities.rvn', 'library-files.rvn', 'library-grapheme-strings.rvn', 'library-grapheme-strings.expected.txt'):
        source_sample = ROOT / raven / name
        shutil.copyfile(source_sample, downloads / name)
    post_downloads = downloads / 'http-post'
    post_downloads.mkdir()
    for name in ('Sample.rvn', 'SampleChecks.rvn', 'Client.rvn', 'Server.rvn', 'HttpPost.rvnproj', 'Reference.cs', 'README.md', 'verify.py'):
        shutil.copyfile(ROOT / 'docs/experiments/http-post' / name, post_downloads / name)
    shutil.make_archive(str(downloads / 'http-post'), 'zip', post_downloads)
    web_downloads = downloads / 'neo-web'
    shutil.copytree(ROOT / 'samples/web', web_downloads, ignore=shutil.ignore_patterns('bin', 'obj'), dirs_exist_ok=True)
    shutil.make_archive(str(downloads / 'neo-web'), 'zip', web_downloads)
    # Keep shipping runtime templates in the runnable ZIP only.
    for template in (web_downloads / 'shipping').rglob('*.html'):
        template.unlink()
    http_downloads = downloads / 'http-client'
    http_downloads.mkdir()
    for name in ('Main.rvn', 'Overview.rvn', 'Handlers.rvn', 'HttpClient.rvnproj', 'Reference.cs', 'README.md', 'verify.py'):
        shutil.copyfile(ROOT / 'docs/experiments/http-client' / name, http_downloads / name)
    shutil.make_archive(str(downloads / 'http-client'), 'zip', http_downloads)
    context_downloads = downloads / 'http-context-serve'
    context_downloads.mkdir()
    for name in ('Sample.rvn', 'Sample.rvnproj', 'README.md'):
        shutil.copyfile(ROOT / 'docs/experiments/http-context-serve' / name, context_downloads / name)
    shutil.make_archive(str(downloads / 'http-context-serve'), 'zip', context_downloads)
    # Keep the existing download URL pointed at the canonical context example.
    shutil.make_archive(str(downloads / 'http-server'), 'zip', context_downloads)
    json_downloads = downloads / 'http-json'
    for directory, names in (
        ('json-object-mapping', ('Mapping.rvn', 'Main.rvn', 'Public.rvn', 'JsonObjectMapping.rvnproj', 'verify.py', 'HttpApplication.rvn', 'NestedHttpApplication.rvn', 'HttpClient.rvn', 'HttpServer.rvn', 'README.md', 'cost.md', 'cost-results.json')),
        ('union-construction', ('Main.rvn', 'Routes.rvn', 'Construction.rvnproj', 'README.md', 'verify.py', 'validation.json')),
        ('attribute-introspection', ('Main.rvn', 'Routes.rvn', 'Attributes.rvnproj', 'README.md', 'verify.py')),
        ('runtime-route-mapper', ('Mapper.rvn', 'Routes.rvn', 'Main.rvn', 'Server.rvn', 'Client.rvn', 'Mapper.rvnproj', 'Server.rvnproj', 'Client.rvnproj', 'verify.py', 'README.md', 'validation.json')),
        ('route-union-mapper', ('Attributes.rvn', 'Routes.rvn', 'Main.rvn', 'Server.rvn', 'Client.rvn', 'Generator.cs', 'Generator.csproj', 'verify.py', 'README.md')),
        ('http-routing', ('Direct.rvn', 'Routes.rvn', 'Main.rvn', 'Routing.rvnproj', 'Server.rvn', 'Client.rvn', 'Server.rvnproj', 'Client.rvnproj', 'verify.py', 'README.md')),
        ('http-json', ('Client.rvn', 'Server.rvn', 'Application.rvn', 'Client.rvnproj', 'Server.rvnproj', 'README.md', 'limitations.md', 'verify.py')),
    ):
        destination = json_downloads / directory
        destination.mkdir(parents=True, exist_ok=True)
        for name in names:
            shutil.copyfile(ROOT / 'docs/experiments' / directory / name, destination / name)
    shutil.make_archive(str(downloads / 'http-json'), 'zip', json_downloads)


    sql_downloads = downloads / 'postgresql-people'
    sql_downloads.mkdir()
    for name in ('Main.rvn', 'run.py', 'README.md'):
        shutil.copyfile(ROOT / 'docs/experiments/postgresql-people' / name, sql_downloads / name)
    shutil.make_archive(str(downloads / 'postgresql-people'), 'zip', sql_downloads)

    socket_downloads = downloads / 'socket-client'
    socket_downloads.mkdir()
    for name in ('Main.rvn', 'SocketClient.rvnproj', 'README.md', 'verify.py'):
        shutil.copyfile(ROOT / 'docs/experiments/socket-client' / name, socket_downloads / name)
    shutil.make_archive(str(downloads / 'socket-client'), 'zip', socket_downloads)
    echo_downloads = downloads / 'socket-echo'
    echo_downloads.mkdir()
    for name in ('Server.rvn', 'Server.rvnproj', 'README.md', 'verify.py'):
        shutil.copyfile(ROOT / 'docs/experiments/socket-echo' / name, echo_downloads / name)
    shutil.copyfile(ROOT / 'docs/experiments/socket-client/Main.rvn', echo_downloads / 'Client.rvn')
    (echo_downloads / 'Client.rvnproj').write_text((ROOT / 'docs/experiments/socket-client/SocketClient.rvnproj').read_text().replace('Main.rvn', 'Client.rvn'))
    shutil.make_archive(str(downloads / 'socket-echo'), 'zip', echo_downloads)

    shutil.copyfile(ROOT / 'examples/fault_trace.neoil', downloads / 'fault_trace.neoil')
    poc_downloads = downloads / 'storage-poc'
    poc_downloads.mkdir()
    for name in ('Main.rvn', 'StoragePoc.rvnproj', 'expected.txt'):
        shutil.copyfile(ROOT / 'docs/experiments/storage-poc' / name, poc_downloads / name)
    host_pending_sources = OUTPUT / '_host-pending-source' / 'host-pending-read'
    host_pending_sources.mkdir(parents=True)
    for name in ('Copy.rvn', 'Main.rvn', 'DelayedCopy.rvnproj', 'expected.txt', 'README.md'):
        shutil.copyfile(ROOT / 'docs/experiments/host-pending-read' / name, host_pending_sources / name)
    shutil.make_archive(str(downloads / 'host-pending-read'), 'zip', host_pending_sources.parent)
    shutil.rmtree(host_pending_sources.parent)
    console_sources = OUTPUT / '_console-source' / 'console-streams'
    console_sources.mkdir(parents=True)
    for name in ('Main.rvn', 'Contracts.rvn', 'Propagation.rvn', 'IfLet.rvn', 'ConsoleStreams.rvnproj', 'verify.py', 'README.md'):
        shutil.copyfile(ROOT / 'docs/experiments/console-streams' / name, console_sources / name)
    shutil.make_archive(str(downloads / 'console-streams'), 'zip', console_sources.parent)
    shutil.rmtree(console_sources.parent)
    object_sources = OUTPUT / '_object-source' / 'object-display'
    object_sources.mkdir(parents=True)
    for name in ('Main.rvn', 'Abstract.rvn', 'ObjectDisplay.rvnproj', 'expected.txt', 'verify.py', 'README.md'):
        shutil.copyfile(ROOT / 'docs/experiments/object-display' / name, object_sources / name)
    shutil.make_archive(str(downloads / 'object-display'), 'zip', object_sources.parent)
    write_equality_sample(downloads)
    shutil.rmtree(object_sources.parent)
    record_sources = OUTPUT / '_records-source' / 'records'
    record_sources.mkdir(parents=True)
    for name in ('Main.rvn', 'Records.rvnproj', 'expected.txt', 'Nested.rvn', 'Nested.rvnproj', 'nested-expected.txt', 'Defaults.rvn', 'Defaults.rvnproj', 'defaults-expected.txt', 'verify.py', 'README.md'):
        shutil.copyfile(ROOT / 'docs/experiments/records' / name, record_sources / name)
    shutil.make_archive(str(downloads / 'records'), 'zip', record_sources.parent)
    shutil.rmtree(record_sources.parent)
    cancel_sources = OUTPUT / '_worker-cancel-source' / 'worker-task-cancellation'
    cancel_sources.mkdir(parents=True)
    for name in ('Workers.rvn', 'Copy.rvn', 'Main.rvn', 'DelayedCopy.rvnproj', 'Fault.rvn', 'Forbidden.rvn', 'Affinity.rvn', 'affinity.expected.txt', 'expected.txt', 'README.md'):
        shutil.copyfile(ROOT / 'docs/experiments/worker-task-cancellation' / name, cancel_sources / name)
    shutil.make_archive(str(downloads / 'worker-task-cancellation'), 'zip', cancel_sources.parent)
    shutil.rmtree(cancel_sources.parent)
    staging = ROOT / 'target/website-content'
    shutil.rmtree(staging, ignore_errors=True)
    staging.mkdir(parents=True)
    config = json.loads((SOURCE / 'site.json').read_text())
    if config.get('sourceRepository'):
        config['sourceRepository']['root'] = str((SOURCE / config['sourceRepository'].get('root', '.')).resolve())
    publisher_output = ROOT / 'target/website-rendered'
    config['apiInputs'] = [str((ROOT / path).resolve()) for path in config['apiInputs']]
    # The legacy reference represents four function-only modules as static types.
    # Native snapshots consume the original N: IDs; adapt only this bridge pass.
    legacy_content = staging / 'legacy-api-content'
    legacy_content.mkdir()
    for source in (SOURCE / 'api-content').glob('*.md'):
        (legacy_content / source.name).write_text(legacy_api_content(source.read_text()))
    config.update(output=str(publisher_output),
                  apiContent=str(legacy_content),
                  types=None,  # Generate every public type, regardless of comment availability.
                  excludedMembers=list(json.loads((ROOT / 'api-docs/exclusions.json').read_text())), pages=[])
    sources = [(source, source.relative_to(SOURCE / 'content').with_suffix('.html'))
               for source in sorted((SOURCE / 'content').rglob('*')) if source.suffix in ('.md', '.html')]
    guide_outputs = []
    guide_toc = (SOURCE / 'guides-toc.yml').read_text()
    sources += public_api_articles(guide_toc, (SOURCE / 'toc.yml').read_text())
    guide_paths = {Path(path) for path in re.findall(r'^\s*href: (.+)$', guide_toc, re.M)}
    posts = blog_pages(SOURCE / 'content/blog')
    latest, title, summary, timestamp = posts[0]
    announcement = (f'<p class="landing-eyebrow">From the blog · {timestamp}</p>'
                    f'<h2 id="platform-title"><a href="blog/{latest.stem}.html">{title}</a></h2>'
                    f'<p>{summary}</p><a href="blog/">All posts →</a>')
    archive = '\n\n'.join(f'<article>{stamp}<h2><a href="{path.stem}.html">{name}</a></h2><p>{intro}</p></article>'
                          for path, name, intro, stamp in posts)
    dates = {path: stamp for path, _, _, stamp in posts}
    for source, relative in sources:
        template = source.read_text().replace('{{TOUR_OUTPUT}}', output_text).replace('{{ARRAY_OUTPUT}}', array_output)
        if source in dates:
            heading, body = template.split('\n\n', 1)
            template = f'{heading}\n\n{dates[source]}\n\n{body}'
        template = template.replace('{{LATEST_BLOG_POST}}', announcement).replace('{{BLOG_ARCHIVE}}', archive)
        markdown = render(template, samples, html=source.suffix == '.html')
        if source.suffix == '.md' and config.get('sourceRepository'):
            markdown = repository_links(markdown, config['sourceRepository'])
        # Conceptual Markdown links keep their existing published .html routes.
        markdown = re.sub(r'(?<=\])\(([^):]+)\.md([#?][^)]*)?\)',
                          lambda m: '(' + m[1] + '.html' + (m[2] or '') + ')', markdown)
        title = re.search(r'^# (.+)$', markdown, re.M)
        source_relative = relative.with_suffix(source.suffix)
        is_guide = source_relative in guide_paths or relative.parts[0] in ('features', 'cases', 'guides')
        staged = staging / ('guide-content' if is_guide else '') / source_relative
        if is_guide:
            guide_outputs.append(relative)
        staged.parent.mkdir(parents=True, exist_ok=True)
        staged.write_text(markdown)
        config['pages'].append(dict(source=str(staged), output=str(relative), title=title[1].replace('*', '') if title else None))
    (staging / 'guide-content/toc.yml').write_text(guide_toc)
    shutil.copyfile(SOURCE / 'toc.yml', staging / 'toc.yml')
    manifest = staging / 'site.json'
    manifest.write_text(json.dumps(config))
    subprocess.run([sys.executable, str(ROOT / 'scripts/ravendoc.py'), '--site', str(manifest)], check=True)
    shutil.copytree(publisher_output, OUTPUT, dirs_exist_ok=True)
    for relative in guide_outputs:
        page = (OUTPUT / relative).read_text()
        navigation = re.search(r'<nav[^>]*class="[^"]*documentation-navigation[^"]*"[^>]*>.*?</nav>', page, re.S)
        if ('<h2 id="api-browser-heading">Guides</h2>' not in page or
                navigation is None or 'aria-current="page"' not in navigation[0]):
            raise ValueError('Guide sidebar or current-page entry missing: ' + str(relative))
    register_manual_api_routes()
    register_manual_member_routes()
    if audit is not None:
        register_native_indexer_routes(audit)
    check_api_coverage()
    write_legacy_routes()
    # All site links must work at the domain root and under a Pages project prefix.
    make_reference_links_relative()
    config['output'] = str(OUTPUT)
    manifest.write_text(json.dumps(config))
    subprocess.run([sys.executable, str(ROOT / 'scripts/ravendoc.py'), '--finalize-site', str(manifest)], check=True)
    pages = {}
    for path in OUTPUT.rglob('*.html'):
        page = path.read_text()
        check = PageCheck()
        try:
            check.feed(page)
        except ValueError as error:
            raise ValueError(f"{path}: {error}") from error
        pages[path.resolve()] = check
    page_paths = {str(path) for path in pages}
    # Native-only types can be link targets before the legacy staging pass knows
    # them. preview.py validates all links in the complete overlay before publish.
    if audit is None:
        for path, check in pages.items():
            check.check(path, pages, page_paths)
    (OUTPUT / '.nojekyll').touch()
    publish_site(OUTPUT, publish_destination, audit)
    OUTPUT = publish_destination
    print(f'Built and checked {sum(1 for _ in OUTPUT.rglob("*.html"))} RavenDoc pages:', OUTPUT)


if __name__ == '__main__':
    main()
