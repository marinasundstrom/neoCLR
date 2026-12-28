"""Compile flat JSON catalogues into a packaged, read-only Neo.Localization.Localizer."""
import argparse
import json
from pathlib import Path

root = Path(__file__).resolve().parent
output = root / 'src/Neo.Units/Neo/Units/LengthCatalogues.generated.rvn'
parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument('--check', action='store_true')
args = parser.parse_args()
lines = ['// Generated from Neo.Units/resources by generate-catalogues.py.',
         'module Neo.Units', '', 'import Neo.Localization.*', 'import System.*',
         'import System.Globalization.*', 'import System.Optional.*', '',
         'internal class LengthCatalogues : Localizer {',
         '    init(culture: Culture) { Culture = culture }',
         '    val Culture: Culture', '',
         '    val self[key: string]: string {',
         '        get {', '            if Find(key) is Some(let value) { return value }',
         '            return key', '        }', '    }', '']
branches = []
for path in sorted((root / 'resources').glob('*.json')):
    tag = path.stem
    method = 'Find' + tag.title().replace('-', '')
    lines.append(f'    private static func {method}(key: string) -> Optional<string> {{')
    for key, pattern in json.loads(path.read_text()).items():
        if not isinstance(pattern, str) or pattern.count('{0}') > 1:
            raise ValueError(f'{path}: invalid length pattern for {key}')
        literal = json.dumps(pattern, ensure_ascii=False).replace('$', '\\$')
        lines.append(f'        if key == {json.dumps(key)} {{ return Some({literal}) }}')
    lines += ['        return None', '    }', '']
    if tag != 'invariant':
        selector = 'Culture.Name' if '-' in tag else 'Culture.Language.Code'
        branches.append(f'        if {selector} == "{tag}" {{ return {method}(key) }}')
lines += ['    func Find(key: string) -> Optional<string> {',
          *sorted(branches, key=lambda line: 'Culture.Language' in line),
          '        return FindInvariant(key)', '    }', '}']
source = '\n'.join(lines) + '\n'
if args.check:
    if output.read_text() != source:
        raise SystemExit('Run generate-catalogues.py to refresh the packaged resources.')
else:
    output.write_text(source)
