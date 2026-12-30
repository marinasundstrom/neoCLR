"""Install a test-only oracle from the pre-experiment source in a disposable checkout."""
import argparse
import os
import json
from pathlib import Path
import subprocess

BASE = 'ebea1224d'
TEST = '''
#[test]
fn original_and_visitor_observe_the_same_framework_operands() {
    let paths = std::env::var_os("OPERAND_IMAGES").expect("supply native input assembly paths");
    let mut methods = 0;
    let mut operands = 0;
    let mut tokens = 0;
    for path in std::env::split_paths(&paths) {
        let m = crate::metadata_container::decode_envelope(&std::fs::read(path).unwrap()).unwrap();
        for f in &m.functions {
            let mut expected = Vec::new();
            f.original_type_uses(|ty, token| {
                expected.push((ty.clone(), token));
                Ok(ty.clone())
            }).unwrap();
            let mut index = 0;
            f.visit_type_uses(|ty, token| {
                assert_eq!((&expected[index].0,expected[index].1), (ty,token), "{} operand {index}", f.name);
                index += 1;
                tokens += usize::from(token);
                Ok(())
            }).unwrap();
            assert_eq!(index,expected.len(), "{}", f.name);
            methods += 1;
            operands += index;
        }
    }
    println!("OPERAND_AUDIT {methods} {operands} {tokens}");
}
'''

if __name__ == '__main__':
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument('checkout',type=Path)
    p.add_argument('--sdk',type=Path)
    p.add_argument('--out',type=Path)
    args = p.parse_args()
    if bool(args.sdk) != bool(args.out):
        p.error('supply --out and --sdk together to run the audit')
    file = args.checkout/'src/metadata.rs'
    orig = subprocess.check_output(['git', 'show', BASE+':src/metadata.rs'], cwd=args.checkout, text=True)
    lo = orig.index('    pub(crate) fn map_type_uses(')
    hi = orig.index('\n}',lo)
    oracle = orig[lo:hi].replace('fn map_type_uses(', 'fn original_type_uses(',1)
    if 'fn original_type_uses(' not in file.read_text():
        with file.open('a') as f:
            f.write('\n#[cfg(test)]\nimpl Function {\n'+oracle+'\n}\n'+TEST)

    if args.sdk:
        cases = ('entry','reflection','http')
        names = json.loads(Path(__file__).with_name('inputs.json').read_text())['inputs']
        paths = [(args.sdk/'lib'/name).resolve() for name in names
                 if name.endswith(('.dll','.neox')) and name not in {case+'.dll' for case in cases}]
        paths += [(args.out/c/'bin/neoclr'/(c+'.dll')).resolve() for c in cases]
        subprocess.run(['cargo','test','--release','-p','neoclr','--lib',
                        'original_and_visitor_observe_the_same_framework_operands','--','--nocapture'],
                       cwd=args.checkout, env=dict(os.environ, OPERAND_IMAGES=os.pathsep.join(map(str,paths))),
                       check=True)
