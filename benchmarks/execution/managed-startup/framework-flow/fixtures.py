"""Generate offline edits of the frozen NEOX fixtures. Requires cbor2."""
import copy
from pathlib import Path
import shutil
import cbor2


def rewrite(path, original, changed):
    raw = path.read_bytes()
    old, new = map(cbor2.dumps, (original, changed))
    assert raw.startswith(b'NEOX') and raw.count(old) == 1
    data = bytearray(raw.replace(old, new))
    data[12:16] = len(data).to_bytes(4, 'little')
    data[28:32] = (len(data) - 32).to_bytes(4, 'little')
    path.write_bytes(data)


def make(suite, sdk, out):
    image = suite / 'http/bin/neoclr/http.dll'
    data = cbor2.loads(image.read_bytes()[32:])
    methods = {f.get('origin', {}).get('name'): f for f in data['functions']}
    unused = methods['Unvisited']
    lib = sdk / 'lib/System.Runtime.dll'
    runtime = cbor2.loads(lib.read_bytes()[32:])
    ctor = runtime['functions'][373]
    assert ctor['parameters'] == ['Int32'] and ctor['name'].endswith('..ctor')
    for scenario in ('body', 'constructor', 'binding', 'typed-error', 'competing-errors'):
        dest = out / scenario / 'http/bin/neoclr'
        dest.mkdir(parents=True)
        for file in image.parent.iterdir():
            shutil.copyfile(file, dest / file.name)
        changed = copy.deepcopy(unused)
        body = changed['body']
        if scenario == 'body':
            body[1]['arg'] = 19
        elif scenario == 'constructor':
            body[:0] = [{'op': 'ldc.i4', 'arg': 4},
                        {'op': 'newobj.ctor', 'arg': {k: ctor[k] for k in ('name','owner','instance','parameters')}},
                        {'op': 'pop'}]
        elif scenario == 'binding':
            body[2]['arg'] = True
            body[3]['arg']['name'] = methods['Pick']['name']
        else:
            body[:] = [{'op':'ldc.i4','arg':42}, {'op':'ret'}]
            if scenario == 'competing-errors':
                bad = copy.deepcopy(methods['Pick'])
                bad['body'][0]['arg'] = 7
                rewrite(dest / image.name, methods['Pick'], bad)
        rewrite(dest / image.name, unused, changed)
    # Insert a body after the application rows. Framework combined indices move,
    # while every framework producer row and every existing application row survives.
    shifted=out/'shifted/http/bin/neoclr'
    shutil.copytree(image.parent,shifted)
    fs=data['functions']
    added={'name':'UnusedFlowIndexProbe','owner':None,'parameters':[],'returns':'Int32',
           'body':[{'op':'ldc.i4','arg':9},{'op':'ret'}]}
    rewrite(shifted/image.name,fs,fs+[added])
    new_lib = out / 'sdk/lib'
    new_lib.mkdir(parents=True)
    for f in (sdk/'lib').iterdir():
        if f == lib:
            shutil.copyfile(lib, new_lib/lib.name)
        else:
            (new_lib/f.name).symlink_to(f.resolve())
    original = runtime['functions'][2931]
    changed = copy.deepcopy(original)
    changed['parameter_names'][0] = 'leftOperand'
    rewrite(new_lib/lib.name, original, changed)
