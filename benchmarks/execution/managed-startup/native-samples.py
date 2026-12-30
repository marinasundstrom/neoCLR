"""Summarize on-CPU stack weights from xctrace's exported time-profile XML."""
import argparse
from collections import Counter
import json
from xml.etree import ElementTree

def summarize(path, executable):
    root = ElementTree.parse(path).getroot()
    ids = {e.attrib['id']: e for e in root.iter() if 'id' in e.attrib}
    def dereference(e):
        return ids[e.attrib['ref']] if 'ref' in e.attrib else e
    counts = Counter()
    libraries = Counter()
    for row in root.iter('row'):
        proc = dereference(row.find('process')).get('fmt','')
        if not proc.startswith(executable+' ('):
            continue
        if dereference(row.find('thread-state')).get('fmt') != 'Running':
            continue
        weight = int(dereference(row.find('weight')).text)
        stack = row.find('backtrace')
        frames = [dereference(f) for f in dereference(stack).findall('frame')] if stack is not None else []
        if not frames:
            counts['unattributed_ns'] += weight
        binaries = [dereference(f.find('binary')).get('name') if f.find('binary') is not None else '?' for f in frames]
        names = [f.get('name','') for f in frames]
        counts['running_ns'] += weight
        if 'libclrjit.dylib' in binaries:
            counts['includes_clrjit_ns'] += weight
        if any('specialization' in n for n in names):
            counts['includes_specialization_ns'] += weight
        if any('cranelift' in n for n in names):
            counts['includes_cranelift_ns'] += weight
        libraries[binaries[0] if binaries else '?'] += weight
    if not counts['running_ns']:
        raise ValueError(f'No running samples for {executable}')
    return dict(counts=counts,leaf_image_ns=libraries)
if __name__ == '__main__':
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument('xml')
    p.add_argument('process')
    args = p.parse_args()
    print(json.dumps(summarize(args.xml,args.process),indent=2))
