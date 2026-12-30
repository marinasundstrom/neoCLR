"""Cross-check backend-independent HTTP artifacts and both loopback execution engines."""
import argparse
import filecmp
import json
from pathlib import Path
import tempfile
from measure import trial, sha

if __name__ == '__main__':
    p=argparse.ArgumentParser(description=__doc__)
    for key in ('out','sdk','codegen','host','results'):
        p.add_argument('--'+key,type=Path,required=True)
    args=p.parse_args()
    with tempfile.TemporaryDirectory() as work:
        root=Path(work)
        artifacts=[]
        for engine,visit in [('lazy',True),('eager',False)]:
            folder=root/engine
            row=trial(args,'http',engine,visit,audit=folder)
            artifacts.append(folder)
            print(engine,row['policy'], 'served GET /hello/Ada',flush=True)
        hashes={}
        for name in ('bound.json','selected.json','report.json'):
            assert filecmp.cmp(artifacts[0]/name,artifacts[1]/name,shallow=False), name
            hashes[name]=sha(artifacts[0]/name)
        args.results.write_text(json.dumps(dict(hashes=hashes, response='Hello, Ada!',
            verified=['lazy/visit','eager/clone']),indent=2)+'\n')
