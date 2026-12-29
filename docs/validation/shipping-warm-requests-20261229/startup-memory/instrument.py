"""Install measurement hooks in a private checkout of either measured revision."""
import argparse
from pathlib import Path
import shutil

parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("tree", type=Path)
parser.add_argument("mode", choices=["before", "after", "timing"])
args = parser.parse_args()
src = args.tree / "runtime/codegen/src"
here = Path(__file__).parent

def edit(path, old, new):
    s = path.read_text()
    assert s.count(old) == 1, (path, old)
    path.write_text(s.replace(old, new))

def register(name):
    shutil.copyfile(here / (name + ".rs"), src / (name + ".rs"))
    with (src / "lib.rs").open("a") as f:
        f.write(f"\nmod {name};\n")

spec = src / "specialization.rs"
start = "    input.with_metadata_lookups(|input| {\n        expand_validated(input, conformance, root, host_roots, processed_methods)\n    })"
if args.mode == "timing":
    register("answers")
    edit(spec, start, "    crate::answers::begin();\n    let result = " + start.strip()
         + ";\n    crate::answers::finish();\n    result")
    sig = "pub(super) fn implements_interface(input: &neoclr::Module, concrete: &Type, target: &Type) -> bool {"
    edit(src / "selection.rs", sig, sig + """
    crate::answers::measure(concrete, target, || original_answer(input, concrete, target))
}

fn original_answer(input: &neoclr::Module, concrete: &Type, target: &Type) -> bool {""")
else:
    register("probe")
    edit(args.tree / "src/tuple_signature.rs", "impl TupleSignature {", """impl TupleSignature {
    pub fn probe_vectors(&self) -> (&Vec<Type>, &Vec<Option<String>>) {
        (&self.elements, &self.names)
    }""")
    edit(spec, start, '    crate::probe::rss("pass_start");\n    let result = ' + start.strip()
         + ';\n    crate::probe::rss("pass_end");\n    result')
    if args.mode == "before":
        edit(spec, "        for contract in contracts {", "        crate::probe::inventory(&constructed, None);\n        for contract in contracts {")
        edit(spec, "            for owner in &receivers {", "            crate::probe::inventory(&constructed, Some(&receivers));\n            for owner in &receivers {")
    else:
        for anchor in ["        let mut receivers = WaveReceivers::new(constructed);", "        self.scanned_shapes = shapes.len();"]:
            obj = "receivers" if "WaveReceivers" in anchor else "self"
            edit(spec, anchor, anchor + f"\n        crate::probe::inventory(&{obj}.ordered, None);")
    edit(spec, "        if pending.is_empty() {", "        crate::probe::wave_end();\n        if pending.is_empty() {")
    edit(src / "linking.rs", "    Ok((selected, report))", '    crate::probe::rss("link_complete");\n    Ok((selected, report))')
