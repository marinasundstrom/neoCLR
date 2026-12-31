#![allow(dead_code)] // Each integration-test crate uses a subset of this shared fixture.
use neoclr::{Module, metadata::TypeDefId};
pub const IMAGE: &[u8] = include_bytes!("../fixtures/cli-authoritative/nominal.dll");
pub fn report() -> serde_json::Value {
    serde_json::from_str(include_str!(
        "../fixtures/cli-authoritative/nominal-report.json"
    ))
    .unwrap()
}
pub fn context() -> (Module, Module, TypeDefId) {
    let info = report();
    let name = info["CoreName"].as_str().unwrap();
    let version = info["CoreVersion"].as_str().unwrap();
    let seed = neoclr::assemble(".module System\n.references ()\n").unwrap();
    let source = format!(
        r#"
.module {name}
.revision {version}
.references ()
.type class abstract System.Object
.method instance .ctor() -> void
ret
.end
.method instance virtual ToString() -> String
ldstr "Object"
ret
.end
.method instance virtual Equals(System.Object other) -> Boolean
ldc.bool false
ret
.end
.method instance virtual GetHashCode() -> Int32
ldc.i4 0
ret
.end
.end
.type class abstract System.ValueType
.extends System.Object
.end
.type class abstract System.Enum
.extends System.ValueType
.end
.type class System.FlagsAttribute
.extends System.Object
.method instance .ctor() -> void
fault "attribute constructor must not execute"
.end
.end
.type class System.Attribute
.extends System.Object
.method instance .ctor() -> void
ldarg this
call instance System.Object::.ctor()
ret
.end
.end
.type class System.Runtime.CompilerServices.InternalsVisibleToAttribute
.extends System.Object
.method instance .ctor(String) -> void
fault "attribute constructor must not execute"
.end
.end
"#
    );
    let mut core = neoclr::assemble(&source).unwrap();
    core.assemblies.clear();
    core.assemblies.push(serde_json::from_value(serde_json::json!({"name":name,"full_name":info["CoreIdentity"],"modules":["nominal-core"],"references":[]})).unwrap());
    let root = TypeDefId {
        module: name.into(),
        revision: Some(version.into()),
        index: 0,
    };
    (seed, core, root)
}
