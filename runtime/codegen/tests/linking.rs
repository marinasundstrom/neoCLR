use neoclr::metadata::{Instruction as Op, ModuleReference, Visibility};
use std::{
    fs,
    process::{Command, Output},
    sync::atomic::{AtomicUsize, Ordering},
};
static NEXT: AtomicUsize = AtomicUsize::new(0);
struct Temp(std::path::PathBuf);
impl Temp {
    fn new() -> Self {
        let p = std::env::temp_dir().join(format!(
            "aot-link-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir(&p).unwrap();
        Self(p)
    }
}
impl Drop for Temp {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}
fn invoke(dir: &Temp, app: &[u8], libraries: &[Vec<u8>], root: &str, inspect: bool) -> Output {
    let input = dir.0.join("app.neox");
    fs::write(&input, app).unwrap();
    let mut c = Command::new(env!("CARGO_BIN_EXE_neoclr-codegen"));
    if inspect {
        c.arg("--inspect")
            .arg(input)
            .arg(root)
            .arg("--closed-world");
    } else {
        c.arg("--closed-world")
            .arg(input)
            .arg(root)
            .arg(dir.0.join("app.o"));
    }
    for (i, bytes) in libraries.iter().enumerate() {
        let p = dir.0.join(format!("lib{i}.neox"));
        fs::write(&p, bytes).unwrap();
        c.arg("--module").arg(p);
    }
    c.output().unwrap()
}
fn encode(m: &neoclr::Module) -> Vec<u8> {
    neoclr::metadata_container::write_module(m).unwrap()
}
fn modules() -> Vec<neoclr::Module> {
    neoclr::assembler::assemble_modules(&[
        ".module App\n.references (Models#r1)\n.entry Main\n.function Main() -> Int32\ncall Create()\ncall Read(Cell)\nret\n.end",
        ".module Models\n.revision r1\n.type Cell\n.field internal Stored Int32\n.end\n.function Create() -> Cell\nldc.i4 42\nnewobj Cell\nret\n.end\n.function Read(Cell value) -> Int32\nldarg value\nldfld 0\nret\n.end\n.function internal Hidden() -> Int32\nldc.i4 99\nret\n.end"
    ]).unwrap()
}
#[cfg(all(target_os = "macos", target_arch = "aarch64"))]
fn native(dir: &Temp, value: i32) {
    native_outcome(dir, 0, Some(value));
}
#[cfg(all(target_os = "macos", target_arch = "aarch64"))]
fn native_outcome(dir: &Temp, status: i32, value: Option<i32>) {
    let check_value = value
        .map(|v| format!(" || result != {v}"))
        .unwrap_or_default();
    let host = dir.0.join("host.c");
    fs::write(&host, format!("#include <stdint.h>\nextern int32_t neoclr_entry_v2(int32_t,int32_t*);\nint main(void) {{ int32_t result=-1; return neoclr_entry_v2(0,&result) != {status}{check_value}; }}\n")).unwrap();
    let exe = dir.0.join("app");
    let result = Command::new("clang")
        .args(["-arch", "arm64", "-Wall", "-Wextra", "-Werror"])
        .arg(host)
        .arg(dir.0.join("app.o"))
        .arg("-o")
        .arg(&exe)
        .output()
        .unwrap();
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    assert!(Command::new(exe).env_clear().status().unwrap().success());
    let imports = Command::new("nm")
        .arg("-u")
        .arg(dir.0.join("app.o"))
        .output()
        .unwrap();
    assert!(imports.status.success() && imports.stdout.is_empty());
}
#[test]
fn value_library_preserves_original_identities_and_matches_interpreter() {
    let m = modules();
    let runtime =
        neoclr::LoadedProgram::with_modules(&m[0], neoclr::library::system().unwrap(), &m[1..])
            .unwrap();
    assert_eq!(
        runtime.run(neoclr::Limits::default()).unwrap().value,
        neoclr::Value::Int32(42)
    );
    let dir = Temp::new();
    let inspected = invoke(&dir, &encode(&m[0]), &[encode(&m[1])], "@entry", true);
    assert!(inspected.status.success());
    assert!(!dir.0.join("app.o").exists());
    let inspection: serde_json::Value = serde_json::from_slice(&inspected.stdout).unwrap();
    assert_eq!(inspection["admission"]["accepted"], true, "{inspection}");
    let result = invoke(&dir, &encode(&m[0]), &[encode(&m[1])], "@entry", false);
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    let report: serde_json::Value = serde_json::from_slice(&result.stdout).unwrap();
    assert_eq!(report, inspection["selection"]);
    assert!(
        report["functions"]
            .as_array()
            .unwrap()
            .iter()
            .any(|f| f["definition"]["module"] == "Models")
    );
    assert_eq!(
        report["excludedFunctions"][0]["definition"]["module"],
        "Models"
    );
    #[cfg(all(target_os = "macos", target_arch = "aarch64"))]
    native(&dir, 42);
}
#[test]
fn original_scope_verification_precedes_projection() {
    for case in 0..11 {
        let mut m = modules();
        let mut root = "@entry";
        match case {
            0 => {
                m[0].references = Some(vec![ModuleReference::Exact {
                    name: "Models".into(),
                    revision: "wrong".into(),
                }])
            }
            1 => {
                m[0].functions[0].body[1] = Op::Field(0);
            }
            2 => {
                let Op::Call(mut target) = m[0].functions[0].body[0].clone() else {
                    unreachable!()
                };
                target.name = "Hidden".into();
                target.definition = None;
                m[0].functions[0].body = vec![Op::Call(target), Op::Return];
            }
            3 => m[1].types[0].visibility = Visibility::Internal,
            4 => m[1].functions[0].definition.as_mut().unwrap().index = 999,
            5 => {
                let copy = m[1].clone();
                m.push(copy);
            }
            6 => m[1].entry = "Hidden".into(),
            7 => root = "Hidden",
            8 => m[0].references = Some(vec![]),
            9 => m[0].references = Some(vec![ModuleReference::Name("Missing".into())]),
            _ => {
                if let Op::Call(target) = &mut m[0].functions[0].body[0] {
                    target.definition = Some(neoclr::metadata::MemberId {
                        module: "Models".into(),
                        revision: Some("wrong".into()),
                        index: 0,
                    });
                }
            }
        }
        let dir = Temp::new();
        let libraries: Vec<_> = m[1..].iter().map(encode).collect();
        let result = invoke(&dir, &encode(&m[0]), &libraries, root, false);
        let error = String::from_utf8_lossy(&result.stderr);
        assert!(!result.status.success(), "case {case} accepted");
        assert!(!error.contains("panicked"), "{error}");
        assert!(!dir.0.join("app.o").exists());
        if case == 1 || case == 2 || case == 3 {
            assert!(error.contains("access denied"), "case {case}: {error}");
        }
        if case == 0 {
            assert!(error.contains("revision mismatch"), "{error}");
        }
    }
}
#[test]
fn raven_library_and_application_compile_from_both_native_containers() {
    let app = include_bytes!("../../../docs/experiments/aot-library/App.pe");
    let lib = include_bytes!("../../../docs/experiments/aot-library/Values.pe");
    for envelope in [false, true] {
        let app = if envelope {
            encode(&neoclr::metadata_container::decode(app).unwrap())
        } else {
            app.to_vec()
        };
        let lib = if envelope {
            encode(&neoclr::metadata_container::decode(lib).unwrap())
        } else {
            lib.to_vec()
        };
        let dir = Temp::new();
        let result = invoke(&dir, &app, &[lib], "@entry", false);
        assert!(
            result.status.success(),
            "{}",
            String::from_utf8_lossy(&result.stderr)
        );
        #[cfg(all(target_os = "macos", target_arch = "aarch64"))]
        native(&dir, 0);
    }
}

#[test]
fn generic_library_specialization_preserves_library_identity_and_value_copies() {
    let app = include_bytes!("../../../docs/experiments/aot-library/GenericApp.pe");
    let lib = include_bytes!("../../../docs/experiments/aot-library/GenericValues.pe");
    let library = neoclr::metadata_container::decode(lib).unwrap();
    for envelope in [false, true] {
        let app = if envelope {
            encode(&neoclr::metadata_container::decode(app).unwrap())
        } else {
            app.to_vec()
        };
        let lib = if envelope {
            encode(&library)
        } else {
            lib.to_vec()
        };
        let dir = Temp::new();
        let inspect = invoke(&dir, &app, std::slice::from_ref(&lib), "@entry", true);
        assert!(inspect.status.success());
        assert!(!dir.0.join("app.o").exists());
        let inspected: serde_json::Value = serde_json::from_slice(&inspect.stdout).unwrap();
        assert_eq!(inspected["admission"]["accepted"], true, "{inspected}");
        let result = invoke(&dir, &app, &[lib], "@entry", false);
        assert!(
            result.status.success(),
            "{}",
            String::from_utf8_lossy(&result.stderr)
        );
        let report: serde_json::Value = serde_json::from_slice(&result.stdout).unwrap();
        assert_eq!(report, inspected["selection"]);
        let shapes = report["specialization"]["types"].as_array().unwrap();
        assert_eq!(shapes.len(), 1);
        assert_eq!(shapes[0]["arguments"], serde_json::json!(["Int32", "Byte"]));
        assert_eq!(shapes[0]["definition"]["module"], library.name);
        assert_eq!(
            shapes[0]["definition"]["revision"],
            library.revision.as_deref().unwrap()
        );
        #[cfg(all(target_os = "macos", target_arch = "aarch64"))]
        native(&dir, 0);
    }
}

#[test]
fn generic_library_specializes_multiple_shapes_without_weakening_access() {
    use neoclr::metadata::Type;
    for case in 0..4 {
        let mut app = neoclr::metadata_container::decode(include_bytes!(
            "../../../docs/experiments/aot-library/GenericApp.pe"
        ))
        .unwrap();
        let mut library = neoclr::metadata_container::decode(include_bytes!(
            "../../../docs/experiments/aot-library/GenericValues.pe"
        ))
        .unwrap();
        match case {
            0 | 1 => {
                let root = app
                    .functions
                    .iter_mut()
                    .find(|f| f.name == app.entry)
                    .unwrap();
                let mut shape = root
                    .locals
                    .iter()
                    .find(|t| matches!(t, Type::Constructed { .. }))
                    .unwrap()
                    .clone();
                if let Type::Constructed { arguments, .. } = &mut shape {
                    arguments[0] = if case == 0 {
                        Type::Boolean
                    } else {
                        Type::String
                    };
                }
                root.locals.push(shape);
            }
            2 => {
                let getter = library
                    .functions
                    .iter_mut()
                    .find(|f| f.returns == Type::TypeParameter(0) && f.parameters.is_empty())
                    .unwrap();
                getter.visibility = Visibility::Internal;
            }
            _ => {
                let root = app
                    .functions
                    .iter_mut()
                    .find(|f| f.name == app.entry)
                    .unwrap();
                let getter_name = &library
                    .functions
                    .iter()
                    .find(|f| f.returns == Type::TypeParameter(0) && f.parameters.is_empty())
                    .unwrap()
                    .name;
                let call = root
                    .body
                    .iter_mut()
                    .find(|op| matches!(op, Op::Call(target) if &target.name == getter_name))
                    .unwrap();
                *call = Op::Field(0);
            }
        }
        let dir = Temp::new();
        let result = invoke(&dir, &encode(&app), &[encode(&library)], "@entry", false);
        let error = String::from_utf8_lossy(&result.stderr);
        if case < 2 {
            assert!(result.status.success(), "{error}");
            let report: serde_json::Value = serde_json::from_slice(&result.stdout).unwrap();
            assert!(report["specialization"]["types"].as_array().unwrap().len() >= 2);
            continue;
        }
        assert!(!result.status.success(), "case {case} accepted");
        assert!(!error.contains("panicked"));
        assert!(!dir.0.join("app.o").exists());
        if case >= 2 {
            assert!(error.contains("access denied"), "{error}");
        }
    }
}

fn runtime_context_fixture() -> (neoclr::Module, Vec<neoclr::Module>) {
    runtime_context_fixture_with_value_name("Cell")
}

fn runtime_context_fixture_with_value_name(name: &str) -> (neoclr::Module, Vec<neoclr::Module>) {
    use neoclr::assembler::{ModuleInput, read_modules_with_object_root};
    let seed = neoclr::assemble(".module System\n.references ()\n").unwrap();
    let root = r#"
.module Core
.revision r1
.references ()
.type class abstract System.Object
.method instance virtual ToString() -> String
ldstr "root"
ret
.end
.method instance virtual Equals(System.Object other) -> Boolean
ldc.bool false
ret
.end
.method instance virtual GetHashCode() -> Int32
ldc.i4 -1
ret
.end
.end
.type Cell
.field Value Int32
.end
.function Create() -> Cell
ldc.i4 42
newobj Cell
ret
.end
"#;
    let root = root.replace("Cell", name);
    let app = ".module App\n.references (Core#r1)\n.entry Main\n.function Main() -> Int32\ncall Create()\nldfld 0\nret\n.end";
    let id = neoclr::metadata::TypeDefId {
        module: "Core".into(),
        revision: Some("r1".into()),
        index: 0,
    };
    let modules = read_modules_with_object_root(
        &[ModuleInput::Source(app), ModuleInput::Source(&root)],
        &seed,
        &id,
    )
    .unwrap();
    (seed, modules)
}
fn invoke_context(
    dir: &Temp,
    seed: &neoclr::Module,
    m: &[neoclr::Module],
    case: usize,
    inspect: bool,
) -> Output {
    let app = dir.0.join("app.neox");
    let lib = dir.0.join("core.neox");
    let system = dir.0.join("system.neox");
    fs::write(&app, encode(&m[0])).unwrap();
    fs::write(&lib, encode(&m[1])).unwrap();
    fs::write(&system, encode(seed)).unwrap();
    let mut c = Command::new(env!("CARGO_BIN_EXE_neoclr-codegen"));
    if inspect {
        c.arg("--inspect")
            .arg(&app)
            .args(["@entry", "--closed-world"]);
    } else {
        c.arg("--closed-world")
            .arg(&app)
            .arg("@entry")
            .arg(dir.0.join("app.o"));
    }
    c.arg("--module").arg(&lib);
    if case != 1 && case != 11 {
        c.arg("--system").arg(&system);
    }
    c.arg("--object-root")
        .arg(if case == 2 { &app } else { &lib });
    if case == 3 {
        c.arg("--module").arg(&lib);
    }
    if case == 4 {
        c.arg("--system").arg(&system);
    }
    if case >= 9 {
        c.arg("--compile-system");
    }
    if case == 10 {
        c.arg("--compile-system");
    }
    c.output().unwrap()
}
#[test]
fn explicit_runtime_object_context_preserves_validation_and_standalone_values() {
    let (seed, m) = runtime_context_fixture();
    let dir = Temp::new();
    let inspect = invoke_context(&dir, &seed, &m, 0, true);
    assert!(inspect.status.success());
    let inspection: serde_json::Value = serde_json::from_slice(&inspect.stdout).unwrap();
    assert_eq!(inspection["admission"]["accepted"], true, "{inspection}");
    assert!(!dir.0.join("app.o").exists());
    let result = invoke_context(&dir, &seed, &m, 0, false);
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    let report: serde_json::Value = serde_json::from_slice(&result.stdout).unwrap();
    assert_eq!(report, inspection["selection"]);
    assert_eq!(
        report["loadSet"]["runtimeContext"]["objectRoot"]["module"],
        "Core"
    );
    assert_eq!(report["loadSet"]["runtimeContext"]["explicit"], true);
    #[cfg(all(target_os = "macos", target_arch = "aarch64"))]
    native(&dir, 42);
}
#[test]
fn invalid_runtime_contexts_never_emit() {
    for case in 1..9 {
        let (mut seed, mut m) = runtime_context_fixture();
        match case {
            5 => seed.name = "NotSystem".into(),
            6 => m[1].types[0].is_abstract = false,
            7 => m[1].types[0].name = "OtherObject".into(),
            8 => {
                let method = m[1]
                    .functions
                    .iter_mut()
                    .find(|f| f.name.ends_with("GetHashCode"))
                    .unwrap();
                method.is_virtual = false;
            }
            _ => (),
        }
        let dir = Temp::new();
        let result = invoke_context(&dir, &seed, &m, case, false);
        let error = String::from_utf8_lossy(&result.stderr);
        assert!(!result.status.success(), "case {case} accepted");
        assert!(!error.contains("panicked"), "{error}");
        assert!(!dir.0.join("app.o").exists());
    }
}

#[test]
fn unused_generic_methods_are_verified_and_selected_primitive_ones_compile() {
    let (seed, mut m) = runtime_context_fixture();
    let template = neoclr::assemble(
        ".module Template\n.function Unused<T>(T value) -> T\nldarg value\nret\n.end",
    )
    .unwrap();
    let mut method = template.functions[0].clone();
    method.definition = None;
    m[1].functions.push(method);
    let dir = Temp::new();
    let result = invoke_context(&dir, &seed, &m, 0, false);
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    let report: serde_json::Value = serde_json::from_slice(&result.stdout).unwrap();
    assert!(
        report["excludedFunctions"]
            .as_array()
            .unwrap()
            .iter()
            .any(|f| f["name"] == "Unused")
    );
    m[0].functions[0].body = vec![
        Op::Int(42),
        Op::Call(neoclr::assembler::parse_function_ref("Unused<Int32>(Int32)").unwrap()),
        Op::Return,
    ];
    let dir = Temp::new();
    let result = invoke_context(&dir, &seed, &m, 0, false);
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    #[cfg(all(target_os = "macos", target_arch = "aarch64"))]
    native(&dir, 42);
}

fn interface_modules() -> Vec<neoclr::Module> {
    neoclr::assembler::assemble_modules(&[
        ".module App\n.references (Models)\n.entry Main\n.function Main() -> Int32\n.local Cell c\nldc.i4 42\nnewobj Cell\nstloc c\nldloca c\ncall instance Cell::Get()\nret\n.end",
        ".module Models\n.interface Read\n.method instance byref Get() -> Int32\n.end\n.end\n.type Cell\n.implements Read\n.field Value Int32\n.method instance byref Get() -> Int32\nldarg this\nldfld Cell::Value\nret\n.end\n.end"
    ]).unwrap()
}

#[test]
fn verified_interface_contracts_allow_direct_value_calls() {
    let m = interface_modules();
    let dir = Temp::new();
    let result = invoke(&dir, &encode(&m[0]), &[encode(&m[1])], "@entry", false);
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    let report: serde_json::Value = serde_json::from_slice(&result.stdout).unwrap();
    let relationships = report["verifiedInterfaceRelationships"].as_array().unwrap();
    assert_eq!(relationships.len(), 1);
    assert_eq!(relationships[0]["definition"]["module"], "Models");
    assert_eq!(relationships[0]["name"], "Cell");
    assert!(
        !report["types"]
            .as_array()
            .unwrap()
            .iter()
            .any(|t| t["name"] == "Read")
    );
    let inspection = invoke(&dir, &encode(&m[0]), &[encode(&m[1])], "@entry", true);
    let inspection: serde_json::Value = serde_json::from_slice(&inspection.stdout).unwrap();
    assert_eq!(inspection["selection"], report);
    #[cfg(all(target_os = "macos", target_arch = "aarch64"))]
    native(&dir, 42);
}

#[test]
fn invalid_original_interface_contracts_never_emit() {
    for case in 0..3 {
        let mut m = interface_modules();
        let contract = m[1]
            .functions
            .iter_mut()
            .find(|f| f.name == "Read.Get")
            .unwrap();
        match case {
            0 => contract.name = "Read.Missing".into(),
            1 => contract.returns = neoclr::metadata::Type::Byte,
            2 => contract.parameters.push(neoclr::metadata::Type::Int32),
            _ => unreachable!(),
        }
        let dir = Temp::new();
        let result = invoke(&dir, &encode(&m[0]), &[encode(&m[1])], "@entry", false);
        assert!(!result.status.success(), "case {case} accepted");
        assert!(!dir.0.join("app.o").exists());
    }
}

#[test]
fn selected_interface_storage_and_dead_dispatch_stay_unsupported() {
    for dispatch in [false, true] {
        let mut m = interface_modules();
        if dispatch {
            m[0].functions[0].body.push(Op::CallVirtual(
                neoclr::assembler::parse_function_ref("instance Read::Get()").unwrap(),
            ));
        } else {
            m[0].functions[0].local_names.push(Some("view".into()));
            m[0].functions[0]
                .locals
                .push(neoclr::metadata::Type::InterfaceRef(Box::new(
                    neoclr::metadata::Type::Named("Read".into()),
                )));
        }
        let dir = Temp::new();
        let result = invoke(&dir, &encode(&m[0]), &[encode(&m[1])], "@entry", false);
        assert!(!result.status.success());
        assert!(!dir.0.join("app.o").exists());
        let error = String::from_utf8_lossy(&result.stderr);
        assert!(
            error.contains(if dispatch {
                "interface dispatch requires"
            } else {
                "reference-free"
            }),
            "{error}"
        );
    }
}

#[test]
fn metadata_only_interface_arguments_do_not_consume_native_shapes() {
    let m = neoclr::assembler::assemble_modules(&[
        ".module App\n.references (Models)\n.entry Main\n.function Main() -> Int32\n.local First a\n.local Second b\nldc.i4 42\nret\n.end",
        ".module Models\n.interface Marker<T>\n.end\n.type First\n.implements Marker<Void>\n.end\n.type Second\n.implements Marker<Int32>\n.end"
    ]).unwrap();
    let dir = Temp::new();
    let result = invoke(&dir, &encode(&m[0]), &[encode(&m[1])], "@entry", false);
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    let report: serde_json::Value = serde_json::from_slice(&result.stdout).unwrap();
    let relationships = report["verifiedInterfaceRelationships"].as_array().unwrap();
    assert_eq!(relationships.len(), 2);
    assert_eq!(
        relationships[0]["interfaces"][0]["Constructed"]["arguments"][0],
        "Void"
    );
    assert_eq!(
        relationships[1]["interfaces"][0]["Constructed"]["arguments"][0],
        "Int32"
    );
    assert!(
        report["specialization"]["types"]
            .as_array()
            .unwrap()
            .is_empty()
    );
    #[cfg(all(target_os = "macos", target_arch = "aarch64"))]
    native(&dir, 42);
}

fn static_owner_modules(generic: bool) -> Vec<neoclr::Module> {
    let cell = if generic { "Cell<Int32>" } else { "Cell" };
    let definition = if generic {
        ".type Cell<T>\n.field Value T"
    } else {
        ".type Cell\n.field Value Int32"
    };
    neoclr::assembler::assemble_modules(&[
        ".module App\n.references (Models)\n.entry Main\n.function Main() -> Int32\ncall Factory::Make()\nldfld 0\nret\n.end",
        &format!(".module Models\n{definition}\n.end\n.type class abstract Factory\n.sealed\n.method static Make() -> {cell}\nldc.i4 42\nnewobj {cell}\nret\n.end\n.end")
    ]).unwrap()
}

#[test]
fn empty_static_owners_allow_direct_calls_with_and_without_specialization() {
    for generic in [false, true] {
        let m = static_owner_modules(generic);
        let program =
            neoclr::LoadedProgram::with_modules(&m[0], neoclr::library::system().unwrap(), &m[1..])
                .unwrap();
        assert_eq!(
            program.run(neoclr::Limits::default()).unwrap().value,
            neoclr::Value::Int32(42)
        );
        let dir = Temp::new();
        let result = invoke(&dir, &encode(&m[0]), &[encode(&m[1])], "@entry", false);
        assert!(
            result.status.success(),
            "{}",
            String::from_utf8_lossy(&result.stderr)
        );
        let report: serde_json::Value = serde_json::from_slice(&result.stdout).unwrap();
        assert!(
            report["types"]
                .as_array()
                .unwrap()
                .iter()
                .any(|t| t["name"] == "Factory")
        );
        #[cfg(all(target_os = "macos", target_arch = "aarch64"))]
        native(&dir, 42);
    }
}

#[test]
fn static_owners_do_not_enable_reference_values_or_bypass_access() {
    for generic in [false, true] {
        for case in 0..6 {
            let mut m = static_owner_modules(generic);
            let owner = m[1].types.iter_mut().find(|t| t.name == "Factory").unwrap();
            match case {
                0 => owner.is_sealed = false,
                1 => owner.is_abstract = false,
                2 => owner.fields.push(neoclr::metadata::Field {
                    name: "state".into(),
                    ty: neoclr::metadata::Type::Int32,
                    deferred: false,
                    visibility: Visibility::Public,
                }),
                3 => {
                    m[0].functions[0]
                        .locals
                        .push(neoclr::metadata::Type::Named("Factory".into()));
                    m[0].functions[0].local_names.push(Some("forbidden".into()));
                }
                4 => m[1].functions[0].visibility = Visibility::Private,
                5 => owner.visibility = Visibility::Internal,
                _ => unreachable!(),
            }
            let dir = Temp::new();
            let result = invoke(&dir, &encode(&m[0]), &[encode(&m[1])], "@entry", false);
            assert!(!result.status.success(), "generic={generic} case={case}");
            assert!(!dir.0.join("app.o").exists());
            let error = String::from_utf8_lossy(&result.stderr);
            assert!(!error.contains("panicked"), "{error}");
            if case >= 4 {
                assert!(error.contains("access denied"), "{error}");
            }
        }
    }
}

fn generic_method_modules() -> Vec<neoclr::Module> {
    neoclr::assembler::assemble_modules(&[
        ".module App\n.references (Helpers#r1)\n.entry Main\n.function Main() -> Int32\n.local Value item\nldc.i4 255\nvalue.pack Byte\nstloc item\nldloc item\ncall Forward<Byte>(Value)\nbrfalse fail\nldloc item\ncall Is<Int32>(Value)\nbrtrue fail\nldvoid\nvalue.pack Void\ncall Is<Void>(Value)\nbrfalse fail\nldc.bool true\nvalue.pack Boolean\ncall Is<Boolean>(Value)\nbrfalse fail\nldloc item\ncall Unpack<Byte>(Value)\nret\nfail:\nldc.i4 -1\nret\n.end",
        ".module Helpers\n.revision r1\n.function Is<T>(Value item) -> Boolean\nldarg item\nvalue.is T\nret\n.end\n.function Forward<T>(Value item) -> Boolean\nldarg item\ncall Is<T>(Value)\nret\n.end\n.function Unpack<T>(Value item) -> T\nldarg item\nvalue.unpack T\nret\n.end"
    ]).unwrap()
}

#[test]
fn primitive_generic_methods_clone_exact_shapes_and_preserve_library_identities() {
    let m = generic_method_modules();
    let program =
        neoclr::LoadedProgram::with_modules(&m[0], neoclr::library::system().unwrap(), &m[1..])
            .unwrap();
    assert_eq!(
        program.run(neoclr::Limits::default()).unwrap().value,
        neoclr::Value::Int32(255)
    );
    let dir = Temp::new();
    let inspected = invoke(&dir, &encode(&m[0]), &[encode(&m[1])], "@entry", true);
    let inspection: serde_json::Value = serde_json::from_slice(&inspected.stdout).unwrap();
    assert_eq!(inspection["admission"]["accepted"], true, "{inspection}");
    let result = invoke(&dir, &encode(&m[0]), &[encode(&m[1])], "@entry", false);
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    let report: serde_json::Value = serde_json::from_slice(&result.stdout).unwrap();
    assert_eq!(report, inspection["selection"]);
    let methods = report["specialization"]["methods"].as_array().unwrap();
    assert_eq!(methods.len(), 6); // Four Is shapes, Forward<Byte>, Unpack<Byte>.
    assert!(
        methods
            .iter()
            .all(|m| m["definition"]["module"] == "Helpers" && m["definition"]["revision"] == "r1")
    );
    let tests: Vec<_> = report["functions"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|m| m["name"] == "Is")
        .collect();
    assert_eq!(tests.len(), 4);
    assert!(
        tests.iter().all(|m| m["definition"]["index"] == 0
            && m["methodArguments"].as_array().unwrap().len() == 1)
    );
    assert_eq!(
        tests
            .iter()
            .map(|m| m["compiledName"].as_str().unwrap())
            .collect::<std::collections::HashSet<_>>()
            .len(),
        4
    );
    #[cfg(all(target_os = "macos", target_arch = "aarch64"))]
    native(&dir, 255);
}

#[test]
fn generic_method_specialization_rejects_bad_identity_access_and_shapes() {
    for case in 0..7 {
        let mut m = generic_method_modules();
        let call = m[0].functions[0]
            .body
            .iter_mut()
            .find_map(|op| {
                if let Op::Call(target) = op {
                    Some(target)
                } else {
                    None
                }
            })
            .unwrap();
        match case {
            0 => call.generic_arguments[0] = neoclr::metadata::Type::Char,
            1 => call.generic_arguments.push(neoclr::metadata::Type::Int32),
            2 => call.parameters[0] = neoclr::metadata::Type::Int32,
            3 => {
                call.definition = Some(neoclr::metadata::MemberId {
                    module: "Helpers".into(),
                    revision: Some("wrong".into()),
                    index: 1,
                })
            }
            4 => m[1].functions[1].visibility = Visibility::Private,
            5 => m[1].functions[1]
                .generic_constraints
                .push(neoclr::metadata::GenericConstraint {
                    parameter: 0,
                    // Byte satisfies ValueType; ReferenceType is the incompatible constraint.
                    kind: neoclr::metadata::ConstraintKind::ReferenceType,
                }),
            6 => {
                let recursive = neoclr::assemble(".module Recursive\n.function Is<T>(Value item) -> Boolean\nldarg item\ncall Is<T>(Value)\nret\n.end").unwrap();
                m[1].functions[0].body = recursive.functions[0].body.clone();
            }
            _ => unreachable!(),
        }
        let dir = Temp::new();
        let result = invoke(&dir, &encode(&m[0]), &[encode(&m[1])], "@entry", false);
        assert!(!result.status.success(), "accepted case {case}");
        assert!(!dir.0.join("app.o").exists());
        assert!(!String::from_utf8_lossy(&result.stderr).contains("panicked"));
    }
}

#[test]
fn explicit_system_code_compiles_managed_seed_helpers_and_reports_source_identity() {
    let (_, mut m) = runtime_context_fixture();
    let seed = neoclr::assemble(".module System\n.references ()\n.function SeedEcho<T>(T value) -> T\nldarg value\nret\n.end").unwrap();
    m[0].functions[0].body = vec![
        Op::Int(42),
        Op::Call(neoclr::assembler::parse_function_ref("SeedEcho<Int32>(Int32)").unwrap()),
        Op::Return,
    ];
    let root = neoclr::metadata::TypeDefId {
        module: "Core".into(),
        revision: Some("r1".into()),
        index: 0,
    };
    let program =
        neoclr::LoadedProgram::with_modules_and_object_root(&m[0], &seed, &m[1..], &root).unwrap();
    assert_eq!(
        program.run(neoclr::Limits::default()).unwrap().value,
        neoclr::Value::Int32(42)
    );
    let dir = Temp::new();
    let missing = invoke_context(&dir, &seed, &m, 0, false);
    assert!(!missing.status.success());
    assert!(!dir.0.join("app.o").exists());
    let inspected = invoke_context(&dir, &seed, &m, 9, true);
    let inspection: serde_json::Value = serde_json::from_slice(&inspected.stdout).unwrap();
    assert_eq!(inspection["admission"]["accepted"], true, "{inspection}");
    let emitted = invoke_context(&dir, &seed, &m, 9, false);
    assert!(
        emitted.status.success(),
        "{}",
        String::from_utf8_lossy(&emitted.stderr)
    );
    let report: serde_json::Value = serde_json::from_slice(&emitted.stdout).unwrap();
    assert_eq!(report, inspection["selection"]);
    assert_eq!(report["loadSet"]["runtimeContext"]["compileSystem"], true);
    assert_eq!(
        report["specialization"]["methods"][0]["definition"]["module"],
        "System"
    );
    assert!(
        report["loadSet"]["modules"]
            .as_array()
            .unwrap()
            .iter()
            .any(|m| m["name"] == "System")
    );
    #[cfg(all(target_os = "macos", target_arch = "aarch64"))]
    native(&dir, 42);
    for case in [10, 11] {
        let dir = Temp::new();
        let rejected = invoke_context(&dir, &seed, &m, case, false);
        assert!(!rejected.status.success());
        let expected = if case == 10 {
            "--compile-system"
        } else {
            "--system"
        };
        assert!(
            String::from_utf8_lossy(&rejected.stderr).contains(expected),
            "case {case}: {}",
            String::from_utf8_lossy(&rejected.stderr)
        );
        assert!(!dir.0.join("app.o").exists());
    }
}

#[test]
fn system_code_opt_in_does_not_enable_internal_calls_or_nonpublic_access() {
    for native_service in [false, true] {
        let (_, mut m) = runtime_context_fixture();
        let seed = neoclr::assemble(if native_service {
            ".module System\n.references ()\n.function neoCLR.Runtime.ConsoleReadByte() -> Value\n.methodimpl InternalCall\n.end"
        } else {
            ".module System\n.references ()\n.function internal Hidden() -> Int32\nldc.i4 42\nret\n.end"
        }).unwrap();
        m[0].functions[0].body = if native_service {
            vec![
                Op::Call(
                    neoclr::assembler::parse_function_ref("neoCLR.Runtime.ConsoleReadByte()")
                        .unwrap(),
                ),
                Op::UnpackValue(neoclr::metadata::Type::Byte),
                Op::Return,
            ]
        } else {
            vec![
                Op::Call(neoclr::assembler::parse_function_ref("Hidden()").unwrap()),
                Op::Return,
            ]
        };
        let dir = Temp::new();
        let rejected = invoke_context(&dir, &seed, &m, 9, false);
        let error = String::from_utf8_lossy(&rejected.stderr);
        assert!(!rejected.status.success());
        assert!(
            error.contains(if native_service {
                "unsupported value member contract"
            } else {
                "access denied"
            }),
            "{error}"
        );
        assert!(!dir.0.join("app.o").exists());
    }
}

#[test]
fn ordinary_cli_tables_and_bodies_drive_native_selection() {
    let dir = Temp::new();
    let image = include_bytes!("../../../tests/fixtures/cli-authoritative/scalar.dll");
    let inspected = invoke(&dir, image, &[], "@entry", true);
    assert!(
        inspected.status.success(),
        "{}",
        String::from_utf8_lossy(&inspected.stderr)
    );
    let inspection: serde_json::Value = serde_json::from_slice(&inspected.stdout).unwrap();
    assert_eq!(inspection["admission"]["accepted"], true, "{inspection}");
    let result = invoke(&dir, image, &[], "@entry", false);
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    #[cfg(all(target_os = "macos", target_arch = "aarch64"))]
    native(&dir, 42);
}

#[path = "../../../tests/support/cli_nominal.rs"]
mod cli_nominal_fixture;
#[test]
#[cfg(all(target_os = "macos", target_arch = "aarch64"))]
fn ordinary_cli_nominal_classes_and_structs_execute_natively() {
    let (seed, core, _) = cli_nominal_fixture::context();
    for method in ["ClassMain", "StructMain"] {
        run_cli_nominal(cli_nominal_fixture::IMAGE, &seed, &core, method);
    }
}

#[path = "../../../tests/support/cli_nominal_extended.rs"]
mod cli_nominal_extended_fixture;
#[test]
#[cfg(all(target_os = "macos", target_arch = "aarch64"))]
fn extended_cli_nominal_classes_and_structs_execute_natively() {
    for (image, namespace) in cli_nominal_extended_fixture::images() {
        let (app, seed, core, _) = cli_nominal_extended_fixture::context(image);
        for method in [
            "ClassMain",
            "StructMain",
            "ClassInstanceMain",
            "StructInstanceMain",
            "VirtualMain",
            "DerivedMain",
            "AbstractMain",
            "InterfaceMain",
            "CellInterfaceMain",
            "ReferenceFieldMain",
            "StructReferenceFieldMain",
            "ConstantMain",
        ] {
            run_cli_nominal(image, &seed, &core, &format!("{namespace}.{method}"));
        }
        let host = cli_nominal_extended_fixture::with_tuple_caller(app, namespace);
        run_cli_nominal(&encode(&host), &seed, &core, "TupleMain");
    }
}

#[test]
#[cfg(all(target_os = "macos", target_arch = "aarch64"))]
fn extended_cli_module_constants_import_natively() {
    let (_, seed, core, _) =
        cli_nominal_extended_fixture::context(cli_nominal_extended_fixture::IMAGE);
    run_cli_nominal(
        include_bytes!("../../../tests/fixtures/cli-nominal-extended/ConstantConsumer.dll"),
        &seed,
        &core,
        "ConstantImportMain",
    );
}

#[test]
#[cfg(all(target_os = "macos", target_arch = "aarch64"))]
fn extended_cli_callvirt_null_receiver_faults_natively() {
    let image = cli_nominal_extended_fixture::IMAGE;
    let (_, seed, core, _) = cli_nominal_extended_fixture::context(image);
    for method in [
        "Example.NullVirtualMain",
        "Example.NullNonvirtualMain",
        "Example.NullInterfaceMain",
    ] {
        run_cli_nominal_outcome(image, &seed, &core, method, 1, Some("NullReference"));
    }
}

#[test]
#[cfg(all(target_os = "macos", target_arch = "aarch64"))]
fn extended_cli_invalid_class_downcast_faults_natively() {
    let image = cli_nominal_extended_fixture::IMAGE;
    let (_, seed, core, _) = cli_nominal_extended_fixture::context(image);
    for method in ["Example.BadCastMain", "Example.BadInterfaceCastMain"] {
        run_cli_nominal_outcome(image, &seed, &core, method, 1, Some("InvalidCast"));
    }
}

#[cfg(all(target_os = "macos", target_arch = "aarch64"))]
fn run_cli_nominal(image: &[u8], seed: &neoclr::Module, core: &neoclr::Module, method: &str) {
    run_cli_nominal_outcome(image, seed, core, method, 42, None);
}

#[cfg(all(target_os = "macos", target_arch = "aarch64"))]
fn run_cli_nominal_outcome(
    image: &[u8],
    seed: &neoclr::Module,
    core: &neoclr::Module,
    method: &str,
    expected: i32,
    expected_fault: Option<&str>,
) {
    run_cli_nominal_with_dependencies(
        image,
        seed,
        core,
        method,
        expected,
        expected_fault,
        &[],
        &[],
        None,
    );
}

#[cfg(all(target_os = "macos", target_arch = "aarch64"))]
fn run_cli_nominal_with_dependencies(
    image: &[u8],
    seed: &neoclr::Module,
    core: &neoclr::Module,
    method: &str,
    expected: i32,
    expected_fault: Option<&str>,
    dependencies: &[&[u8]],
    bindings: &[&str],
    core_image: Option<&[u8]>,
) {
    let dir = Temp::new();
    fs::write(dir.0.join("app.dll"), image).unwrap();
    fs::write(dir.0.join("seed.neox"), encode(seed)).unwrap();
    fs::write(
        dir.0.join("core.neox"),
        core_image.map(Vec::from).unwrap_or_else(|| encode(core)),
    )
    .unwrap();
    let mut command = Command::new(env!("CARGO_BIN_EXE_neoclr-codegen"));
    command
        .arg("--closed-world")
        .arg(dir.0.join("app.dll"))
        .arg(method)
        .arg(dir.0.join("app.o"))
        .args(["--compile-system", "--reference-arena"])
        .arg("--system")
        .arg(dir.0.join("seed.neox"))
        .arg("--module")
        .arg(dir.0.join("core.neox"))
        .arg("--object-root")
        .arg(dir.0.join("core.neox"));
    for (index, dependency) in dependencies.iter().enumerate() {
        let path = dir.0.join(format!("dependency-{index}.dll"));
        fs::write(&path, dependency).unwrap();
        command.arg("--module").arg(path);
    }
    let result = command.args(bindings).output().unwrap();
    assert!(
        result.status.success(),
        "{method}: {}",
        String::from_utf8_lossy(&result.stderr)
    );
    let base = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../docs/experiments");
    let native_text = if bindings.contains(&"--bind-character-text") {
        let root = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
        let build = Command::new("cargo")
            .args(["build", "--locked", "--release", "--manifest-path"])
            .arg(root.join("tools/aot-native-text/Cargo.toml"))
            .output()
            .unwrap();
        assert!(
            build.status.success(),
            "{}",
            String::from_utf8_lossy(&build.stderr)
        );
        Some(root.join("tools/aot-native-text/target/release/libneoclr_aot_native_text.a"))
    } else {
        None
    };
    let mut linker = Command::new("clang");
    linker
        .args(["-arch", "arm64", "-std=c11", "-Wall", "-Wextra", "-Werror"])
        .arg(base.join("aot-console/text-host.c"))
        .arg(base.join("aot-console/text-arena.c"))
        .arg(base.join("aot-fault-details/render.c"))
        .arg(dir.0.join("app.o"));
    if let Some(library) = native_text {
        linker.arg(library);
    }
    if bindings.contains(&"--bind-console-write-line") {
        linker.arg(base.join("aot-scalar/console.c"));
    }
    let result = linker.arg("-o").arg(dir.0.join("app")).output().unwrap();
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    let result = Command::new(dir.0.join("app")).output().unwrap();
    if let Some(message) = expected_fault {
        assert!(
            String::from_utf8_lossy(&result.stderr).contains(message),
            "{}",
            String::from_utf8_lossy(&result.stderr)
        );
    }
    assert_eq!(
        result.status.code(),
        Some(expected),
        "{method}: {}",
        String::from_utf8_lossy(&result.stderr)
    );
}

#[path = "../../../tests/support/cli_extended.rs"]
mod cli_extended_fixture;
#[test]
fn extended_cli_namespace_tuple_imports_execute_natively() {
    let dir = Temp::new();
    let host = cli_extended_fixture::wrapper();
    let result = invoke(
        &dir,
        &encode(&host),
        &[
            cli_extended_fixture::CONSUMER.to_vec(),
            cli_extended_fixture::LIBRARY.to_vec(),
        ],
        "@entry",
        false,
    );
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    #[cfg(all(target_os = "macos", target_arch = "aarch64"))]
    native(&dir, 84);
}

fn extended_reference_host(mut host: neoclr::Module, libraries: &[&[u8]]) {
    let dir = Temp::new();
    let (seed, core, _) = cli_nominal_fixture::context();
    host.types.retain(|t| t.name != "System.Object");
    for ty in &mut host.types {
        ty.definition = None;
    }
    fs::write(dir.0.join("seed.neox"), encode(&seed)).unwrap();
    fs::write(dir.0.join("core.neox"), encode(&core)).unwrap();
    fs::write(dir.0.join("app.neox"), encode(&host)).unwrap();
    let mut command = Command::new(env!("CARGO_BIN_EXE_neoclr-codegen"));
    command
        .arg("--closed-world")
        .arg(dir.0.join("app.neox"))
        .arg("@entry")
        .arg(dir.0.join("app.o"))
        .args(["--reference-arena", "--compile-system"])
        .arg("--system")
        .arg(dir.0.join("seed.neox"))
        .arg("--module")
        .arg(dir.0.join("core.neox"))
        .arg("--object-root")
        .arg(dir.0.join("core.neox"));
    for (i, bytes) in libraries.iter().enumerate() {
        let path = dir.0.join(format!("lib{i}.dll"));
        fs::write(&path, bytes).unwrap();
        command.arg("--module").arg(path);
    }
    let result = command.output().unwrap();
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    #[cfg(all(target_os = "macos", target_arch = "aarch64"))]
    {
        let base =
            std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../docs/experiments");
        let result = Command::new("clang")
            .args(["-arch", "arm64", "-std=c11", "-Wall", "-Wextra", "-Werror"])
            .arg(base.join("aot-console/text-host.c"))
            .arg(base.join("aot-console/text-arena.c"))
            .arg(base.join("aot-fault-details/render.c"))
            .arg(dir.0.join("app.o"))
            .arg("-o")
            .arg(dir.0.join("app"))
            .output()
            .unwrap();
        assert!(
            result.status.success(),
            "{}",
            String::from_utf8_lossy(&result.stderr)
        );
        assert_eq!(
            Command::new(dir.0.join("app"))
                .output()
                .unwrap()
                .status
                .code(),
            Some(42)
        );
    }
}

#[path = "../../../tests/support/cli_union.rs"]
mod cli_union_fixture;
#[test]
fn extended_cli_scalar_union_imports_execute_natively() {
    for boolean in [false, true] {
        extended_reference_host(
            cli_union_fixture::wrapper(boolean),
            &[cli_union_fixture::CONSUMER, cli_union_fixture::LIBRARY],
        );
    }
}

#[path = "../../../tests/support/cli_intersection.rs"]
mod cli_intersection_fixture;
#[test]
fn extended_cli_interface_intersection_executes_natively() {
    extended_reference_host(
        cli_intersection_fixture::wrapper(),
        &[cli_intersection_fixture::LIBRARY],
    );
}

#[test]
fn extended_cli_typespec_tokens_execute_natively() {
    const TUPLE: &[u8] = include_bytes!("../../../tests/fixtures/cli-typespec/tuple-library.dll");
    const UNION: &[u8] = include_bytes!("../../../tests/fixtures/cli-typespec/union-library.dll");
    const INTERSECTION: &[u8] =
        include_bytes!("../../../tests/fixtures/cli-typespec/intersection-library.dll");
    let dir = Temp::new();
    let result = invoke(
        &dir,
        &encode(&cli_extended_fixture::wrapper()),
        &[cli_extended_fixture::CONSUMER.to_vec(), TUPLE.to_vec()],
        "@entry",
        false,
    );
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    #[cfg(all(target_os = "macos", target_arch = "aarch64"))]
    native(&dir, 84);
    for boolean in [false, true] {
        extended_reference_host(
            cli_union_fixture::wrapper(boolean),
            &[cli_union_fixture::CONSUMER, UNION],
        );
    }
    extended_reference_host(cli_intersection_fixture::wrapper(), &[INTERSECTION]);
}

#[path = "../../../tests/support/raven_extended_cli.rs"]
mod raven_extended_cli_fixture;
#[test]
fn raven_extended_cli_forwarders_execute_natively() {
    use raven_extended_cli_fixture as fixture;
    let dir = Temp::new();
    let result = invoke(
        &dir,
        &encode(&fixture::tuple_host()),
        &[fixture::TUPLE.to_vec(), fixture::TUPLE_LIBRARY.to_vec()],
        "@entry",
        false,
    );
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    #[cfg(all(target_os = "macos", target_arch = "aarch64"))]
    native(&dir, 84);
    for boolean in [false, true] {
        extended_reference_host(
            fixture::union_host(boolean),
            &[fixture::UNION, fixture::UNION_LIBRARY],
        );
    }
}

#[path = "../../../tests/support/cli_arrays.rs"]
mod cli_arrays_fixture;
#[test]
fn extended_cli_array_forwarders_preserve_identity_natively() {
    for jagged in [false, true] {
        for raven in [false, true] {
            let libraries = if raven {
                vec![cli_arrays_fixture::RAVEN, cli_arrays_fixture::LIBRARY]
            } else {
                vec![cli_arrays_fixture::LIBRARY]
            };
            extended_reference_host(cli_arrays_fixture::host(jagged, raven), &libraries);
        }
    }
}

#[test]
fn raven_explicit_module_tuple_forwarder_executes_natively() {
    let dir = Temp::new();
    let result = invoke(
        &dir,
        &encode(&cli_extended_fixture::wrapper()),
        &[
            include_bytes!("../../../tests/fixtures/cli-modules/TupleConsumer.dll").to_vec(),
            cli_extended_fixture::LIBRARY.to_vec(),
        ],
        "@entry",
        false,
    );
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    #[cfg(all(target_os = "macos", target_arch = "aarch64"))]
    native(&dir, 84);
}

#[path = "../../../tests/support/cli_extended_locals.rs"]
mod cli_extended_locals_fixture;
#[test]
fn raven_typed_locals_execute_natively() {
    for (answer, expected) in [(false, 84), (true, 42)] {
        let dir = Temp::new();
        let result = invoke(
            &dir,
            &encode(&cli_extended_locals_fixture::host(answer)),
            &[
                cli_extended_locals_fixture::CONSUMER.to_vec(),
                cli_extended_locals_fixture::LIBRARY.to_vec(),
            ],
            "@entry",
            false,
        );
        assert!(
            result.status.success(),
            "{}",
            String::from_utf8_lossy(&result.stderr)
        );
        #[cfg(all(target_os = "macos", target_arch = "aarch64"))]
        native(&dir, expected);
    }
}

#[path = "../../../tests/support/cli_extended_arithmetic.rs"]
mod cli_extended_arithmetic_fixture;
#[test]
fn raven_int32_arithmetic_executes_natively() {
    for (name, arguments, expected) in cli_extended_arithmetic_fixture::cases() {
        let dir = Temp::new();
        let result = invoke(
            &dir,
            &encode(&cli_extended_arithmetic_fixture::host(name, &arguments)),
            &[cli_extended_arithmetic_fixture::CONSUMER.to_vec()],
            "@entry",
            false,
        );
        assert!(
            result.status.success(),
            "{}",
            String::from_utf8_lossy(&result.stderr)
        );
        #[cfg(all(target_os = "macos", target_arch = "aarch64"))]
        native(&dir, expected);
    }
}

#[path = "../../../tests/support/cli_extended_bitwise.rs"]
mod cli_extended_bitwise_fixture;
#[test]
fn raven_bitwise_executes_natively() {
    let mut cases: Vec<_> = cli_extended_bitwise_fixture::cases()
        .into_iter()
        .map(|(name, arguments, expected)| {
            (
                cli_extended_bitwise_fixture::host(name, &arguments),
                expected,
            )
        })
        .collect();
    for left in [false, true] {
        for right in [false, true] {
            for (name, expected) in [
                ("AndBoolean", left & right),
                ("OrBoolean", left | right),
                ("XorBoolean", left ^ right),
            ] {
                cases.push((
                    cli_extended_bitwise_fixture::boolean_host(name, left, right),
                    i32::from(expected),
                ));
            }
        }
    }
    for (host, expected) in cases {
        let dir = Temp::new();
        let result = invoke(
            &dir,
            &encode(&host),
            &[cli_extended_bitwise_fixture::CONSUMER.to_vec()],
            "@entry",
            false,
        );
        assert!(
            result.status.success(),
            "{}",
            String::from_utf8_lossy(&result.stderr)
        );
        #[cfg(all(target_os = "macos", target_arch = "aarch64"))]
        native(&dir, expected);
    }
}

#[test]
fn bitwise_profile_rejects_non_integer_operands() {
    for body in ["ldstr \"text\"\nldc.i4 1\nand", "ldstr \"text\"\nnot"] {
        let module = neoclr::assemble(&format!(
            ".module InvalidBitwise\n.entry Main\n.function Main() -> Boolean\n{body}\nret\n.end"
        ))
        .unwrap();
        let dir = Temp::new();
        let result = invoke(&dir, &encode(&module), &[], "@entry", false);
        assert!(
            !result.status.success(),
            "invalid native bitwise operands admitted"
        );
    }
}

#[path = "../../../tests/support/cli_extended_shifts.rs"]
mod cli_extended_shifts_fixture;
#[test]
fn raven_shifts_execute_natively_with_both_persistence_formats() {
    for image in [
        cli_extended_shifts_fixture::CONSUMER,
        cli_extended_shifts_fixture::NATIVE,
    ] {
        for (name, arguments, expected) in cli_extended_shifts_fixture::cases() {
            let dir = Temp::new();
            let result = invoke(
                &dir,
                &encode(&cli_extended_shifts_fixture::host(image, name, &arguments)),
                &[image.to_vec()],
                "@entry",
                false,
            );
            assert!(
                result.status.success(),
                "{}",
                String::from_utf8_lossy(&result.stderr)
            );
            #[cfg(all(target_os = "macos", target_arch = "aarch64"))]
            native(&dir, expected);
        }
    }
}

#[path = "../../../tests/support/cli_extended_division.rs"]
mod cli_extended_division_fixture;
#[test]
fn raven_division_executes_natively_with_results_and_faults() {
    for image in [
        cli_extended_division_fixture::CONSUMER,
        cli_extended_division_fixture::NATIVE,
    ] {
        for (name, arguments, expected) in cli_extended_division_fixture::cases() {
            let dir = Temp::new();
            let result = invoke(
                &dir,
                &encode(&cli_extended_division_fixture::host(
                    image, name, &arguments,
                )),
                &[image.to_vec()],
                "@entry",
                false,
            );
            assert!(
                result.status.success(),
                "{}",
                String::from_utf8_lossy(&result.stderr)
            );
            #[cfg(all(target_os = "macos", target_arch = "aarch64"))]
            match expected {
                Ok(value) => native(&dir, value),
                Err(neoclr::FaultCode::DivideByZero) => native_outcome(&dir, 1, None),
                Err(neoclr::FaultCode::ArithmeticOverflow) => native_outcome(&dir, 2, None),
                Err(other) => panic!("unexpected test fault {other:?}"),
            }
        }
    }
}

#[path = "../../../tests/support/cli_extended_comparisons.rs"]
mod cli_extended_comparisons_fixture;
#[test]
fn raven_comparisons_execute_natively_with_both_formats() {
    for image in [
        cli_extended_comparisons_fixture::CONSUMER,
        cli_extended_comparisons_fixture::NATIVE,
    ] {
        for (name, arguments, expected) in cli_extended_comparisons_fixture::cases() {
            let dir = Temp::new();
            let result = invoke(
                &dir,
                &encode(&cli_extended_comparisons_fixture::host(
                    image, name, &arguments,
                )),
                &[image.to_vec()],
                "@entry",
                false,
            );
            assert!(
                result.status.success(),
                "{}",
                String::from_utf8_lossy(&result.stderr)
            );
            #[cfg(all(target_os = "macos", target_arch = "aarch64"))]
            native(&dir, i32::from(expected));
        }
    }
    for (image, expected) in cli_extended_comparisons_fixture::scalar_cases() {
        let dir = Temp::new();
        let result = invoke(&dir, &image, &[], "@entry", false);
        assert!(
            result.status.success(),
            "{}",
            String::from_utf8_lossy(&result.stderr)
        );
        #[cfg(all(target_os = "macos", target_arch = "aarch64"))]
        native(&dir, expected);
    }
}

#[path = "../../../tests/support/boolean_stack.rs"]
mod boolean_stack_fixture;
#[test]
fn cli_boolean_stack_and_storage_execute_natively() {
    for (name, source, expected) in boolean_stack_fixture::cases() {
        let module = neoclr::assemble(source).unwrap();
        let dir = Temp::new();
        let result = invoke(&dir, &encode(&module), &[], "@entry", false);
        assert!(
            result.status.success(),
            "{name}: {}",
            String::from_utf8_lossy(&result.stderr)
        );
        #[cfg(all(target_os = "macos", target_arch = "aarch64"))]
        native(&dir, expected);
    }
}

#[path = "../../../tests/support/cli_booleans.rs"]
mod cli_booleans_fixture;
#[test]
fn raven_booleans_execute_natively_in_both_formats() {
    for image in [cli_booleans_fixture::CONSUMER, cli_booleans_fixture::NATIVE] {
        for (name, arguments, expected) in cli_booleans_fixture::cases() {
            let host = cli_booleans_fixture::host(image, name, &arguments);
            let dir = Temp::new();
            let result = invoke(&dir, &encode(&host), &[image.to_vec()], "@entry", false);
            assert!(
                result.status.success(),
                "{name}: {}",
                String::from_utf8_lossy(&result.stderr)
            );
            #[cfg(all(target_os = "macos", target_arch = "aarch64"))]
            native(&dir, i32::from(expected));
        }
    }
}

#[path = "../../../tests/support/cli_branches.rs"]
mod cli_branches_fixture;
#[test]
fn raven_branches_execute_natively_in_both_formats() {
    for image in [cli_branches_fixture::CONSUMER, cli_branches_fixture::NATIVE] {
        for (name, arguments, expected) in cli_branches_fixture::cases() {
            let host = cli_branches_fixture::host(image, name, &arguments);
            let dir = Temp::new();
            let result = invoke(&dir, &encode(&host), &[image.to_vec()], "@entry", false);
            assert!(
                result.status.success(),
                "{name}: {}",
                String::from_utf8_lossy(&result.stderr)
            );
            #[cfg(all(target_os = "macos", target_arch = "aarch64"))]
            native_outcome(&dir, if expected.is_some() { 0 } else { 1 }, expected);
        }
    }
}

#[path = "../../../tests/support/cli_comparison_branches.rs"]
mod cli_comparison_branches_fixture;
#[test]
fn raven_comparison_branches_execute_natively_in_both_formats() {
    for image in [
        cli_comparison_branches_fixture::CONSUMER,
        cli_comparison_branches_fixture::NATIVE,
    ] {
        for (name, arguments, expected) in cli_comparison_branches_fixture::cases() {
            let host = cli_comparison_branches_fixture::host(image, name, &arguments);
            let dir = Temp::new();
            let result = invoke(&dir, &encode(&host), &[image.to_vec()], "@entry", false);
            assert!(
                result.status.success(),
                "{name}: {}",
                String::from_utf8_lossy(&result.stderr)
            );
            #[cfg(all(target_os = "macos", target_arch = "aarch64"))]
            native_outcome(&dir, if expected.is_some() { 0 } else { 1 }, expected);
        }
    }
}

#[path = "../../../tests/support/cli_unsigned_branches.rs"]
mod cli_unsigned_branches_fixture;
#[test]
fn raven_unsigned_branches_execute_natively_in_both_formats() {
    for image in [
        cli_unsigned_branches_fixture::CONSUMER,
        cli_unsigned_branches_fixture::NATIVE,
    ] {
        for (name, arguments, expected) in cli_unsigned_branches_fixture::cases() {
            let host = cli_unsigned_branches_fixture::host(image, name, &arguments);
            let dir = Temp::new();
            let result = invoke(&dir, &encode(&host), &[image.to_vec()], "@entry", false);
            assert!(
                result.status.success(),
                "{name}: {}",
                String::from_utf8_lossy(&result.stderr)
            );
            #[cfg(all(target_os = "macos", target_arch = "aarch64"))]
            native_outcome(&dir, if expected.is_some() { 0 } else { 1 }, expected);
        }
    }
}

#[path = "../../../tests/support/cli_floating_branches.rs"]
mod cli_floating_branches_fixture;
#[test]
fn raven_floating_branches_execute_natively_in_both_formats() {
    for image in [
        cli_floating_branches_fixture::CONSUMER,
        cli_floating_branches_fixture::NATIVE,
    ] {
        for (name, arguments, expected) in cli_floating_branches_fixture::cases() {
            let host = cli_floating_branches_fixture::host(image, name, &arguments);
            let dir = Temp::new();
            let result = invoke(&dir, &encode(&host), &[image.to_vec()], "@entry", false);
            assert!(
                result.status.success(),
                "{name}: {}",
                String::from_utf8_lossy(&result.stderr)
            );
            #[cfg(all(target_os = "macos", target_arch = "aarch64"))]
            native_outcome(&dir, if expected.is_some() { 0 } else { 1 }, expected);
        }
    }
}

#[path = "../../../tests/support/cli_reference_branches.rs"]
mod cli_reference_branches_fixture;
#[test]
fn raven_reference_branches_execute_natively_in_both_formats() {
    use neoclr::metadata::Instruction as Op;
    for image in [
        cli_reference_branches_fixture::CONSUMER,
        cli_reference_branches_fixture::NATIVE,
    ] {
        for (name, scenario, expected) in cli_reference_branches_fixture::cases() {
            let mut host = cli_reference_branches_fixture::host(image, name, scenario);
            let body = &mut host.functions[0].body;
            body.pop();
            let failure = body.len() + 5;
            body.extend([
                Op::Int(expected),
                Op::Equal,
                Op::BranchFalse(failure),
                Op::Int(42),
                Op::Return,
                Op::Int(1),
                Op::Return,
            ]);
            extended_reference_host(host, &[image]);
        }
    }
}

#[path = "../../../tests/support/cli_null_flows.rs"]
mod cli_null_flows_fixture;
#[test]
fn raven_null_flows_execute_natively_in_both_formats() {
    use neoclr::metadata::Instruction as Op;
    for image in [
        cli_null_flows_fixture::CONSUMER,
        cli_null_flows_fixture::NATIVE,
    ] {
        for (name, scenario, expected) in cli_null_flows_fixture::cases() {
            let mut host = cli_null_flows_fixture::host(image, name, scenario);
            let body = &mut host.functions[0].body;
            body.pop();
            let failure = body.len() + 5;
            body.extend([
                Op::Int(expected),
                Op::Equal,
                Op::BranchFalse(failure),
                Op::Int(42),
                Op::Return,
                Op::Int(1),
                Op::Return,
            ]);
            extended_reference_host(host, &[image]);
        }
    }
}

#[test]
fn literal_null_flows_execute_natively() {
    for (_name, code, choose, null) in cli_null_flows_fixture::raw_cases() {
        let image = cli_null_flows_fixture::raw_image(&code);
        extended_reference_host(cli_null_flows_fixture::raw_host(choose, null), &[&image]);
    }
}

#[test]
fn authored_null_defaults_execute_natively() {
    for name in ["Null", "Store", "Call", "Nested"] {
        extended_reference_host(
            cli_null_flows_fixture::authored_host(name),
            &[cli_null_flows_fixture::AUTHORED],
        );
    }
}

#[path = "../../../tests/support/cli_switch.rs"]
mod cli_switch_fixture;
#[test]
fn raven_switch_imports_execute_natively() {
    for (consumer, library) in [
        (cli_switch_fixture::CONSUMER, cli_switch_fixture::LIBRARY),
        (
            cli_switch_fixture::NATIVE_CONSUMER,
            cli_switch_fixture::NATIVE_LIBRARY,
        ),
    ] {
        for (name, input, expected) in cli_switch_fixture::cases() {
            let host = cli_switch_fixture::host(consumer, name, input);
            let dir = Temp::new();
            let result = invoke(
                &dir,
                &encode(&host),
                &[consumer.to_vec(), library.to_vec()],
                "@entry",
                false,
            );
            assert!(
                result.status.success(),
                "{name}: {}",
                String::from_utf8_lossy(&result.stderr)
            );
            #[cfg(all(target_os = "macos", target_arch = "aarch64"))]
            native_outcome(&dir, 0, Some(expected));
        }
    }
}
#[test]
fn switch_null_edges_execute_natively() {
    for (code, choose, null) in cli_switch_fixture::null_switch_cases() {
        let image = cli_null_flows_fixture::raw_image(&code);
        extended_reference_host(cli_null_flows_fixture::raw_host(choose, null), &[&image]);
    }
}

#[test]
fn authored_native_switches_execute_natively() {
    for (name, input, expected) in cli_switch_fixture::cases()
        .into_iter()
        .filter(|c| c.0 != "Combined")
    {
        let name = match name {
            "Choose" => "Select",
            "EmptyTable" => "Empty",
            _ => "Loop",
        };
        let host = cli_switch_fixture::host(cli_switch_fixture::NATIVE_LIBRARY, name, input);
        let dir = Temp::new();
        let result = invoke(
            &dir,
            &encode(&host),
            &[cli_switch_fixture::NATIVE_LIBRARY.to_vec()],
            "@entry",
            false,
        );
        assert!(
            result.status.success(),
            "{}",
            String::from_utf8_lossy(&result.stderr)
        );
        #[cfg(all(target_os = "macos", target_arch = "aarch64"))]
        native_outcome(&dir, 0, Some(expected));
    }
}

#[path = "../../../tests/support/cli_finally.rs"]
mod cli_finally_fixture;
#[test]
fn raven_finally_imports_execute_natively() {
    for (consumer, library) in [
        (cli_finally_fixture::CONSUMER, cli_finally_fixture::LIBRARY),
        (
            cli_finally_fixture::AUTHORED_CONSUMER,
            cli_finally_fixture::AUTHORED_LIBRARY,
        ),
    ] {
        for (name, input, expected) in cli_finally_fixture::cases() {
            let host = cli_finally_fixture::host(name, input);
            let dir = Temp::new();
            let result = invoke(
                &dir,
                &encode(&host),
                &[consumer.to_vec(), library.to_vec()],
                "@entry",
                false,
            );
            assert!(
                result.status.success(),
                "{name}: {}",
                String::from_utf8_lossy(&result.stderr)
            );
            #[cfg(all(target_os = "macos", target_arch = "aarch64"))]
            native_outcome(&dir, 0, Some(expected));
        }
    }
}

#[test]
#[cfg(all(target_os = "macos", target_arch = "aarch64"))]
fn extended_cli_physical_module_attributes_execute_natively() {
    let image =
        include_bytes!("../../../tests/fixtures/cli-nominal-extended/RavenModuleAttributes.dll");
    let (app, seed, core, _) = cli_nominal_extended_fixture::context(image);
    let provider = encode(&cli_nominal_extended_fixture::attribute_provider(&app));
    run_cli_nominal_with_dependencies(
        image,
        &seed,
        &core,
        "AttributeMain",
        42,
        None,
        &[&provider],
        &[],
        None,
    );
}

#[test]
#[cfg(all(target_os = "macos", target_arch = "aarch64"))]
fn extended_cli_local_attribute_construction_executes_natively() {
    for image in [
        include_bytes!("../../../tests/fixtures/cli-nominal-extended/RavenLocalAttributes.dll")
            .as_slice(),
        include_bytes!("../../../tests/fixtures/cli-nominal-extended/LocalAttributes.dll")
            .as_slice(),
    ] {
        let (_, seed, core, _) = cli_nominal_extended_fixture::context(image);
        run_cli_nominal_outcome(image, &seed, &core, "LocalAttributeMain", 42, None);
    }
}

#[test]
#[cfg(all(target_os = "macos", target_arch = "aarch64"))]
fn extended_cli_strings_execute_natively() {
    for image in [
        include_bytes!("../../../tests/fixtures/cli-nominal-extended/Strings.dll").as_slice(),
        include_bytes!("../../../tests/fixtures/cli-nominal-extended/RavenStrings.dll").as_slice(),
    ] {
        let (app, _, core, _) = cli_nominal_extended_fixture::context(image);
        let seed = cli_nominal_extended_fixture::string_seed();
        let host = encode(&cli_nominal_extended_fixture::string_consumer(&app));
        run_cli_nominal_with_dependencies(
            &host,
            &seed,
            &core,
            "Main",
            12,
            None,
            &[image],
            &["--bind-utf8-text"],
            None,
        );
    }
}

#[test]
#[cfg(all(target_os = "macos", target_arch = "aarch64"))]
fn extended_cli_source_owned_object_executes_natively() {
    for (image, namespace) in [
        (
            include_bytes!("../../../tests/fixtures/cli-nominal-extended/ObjectRoot.dll")
                .as_slice(),
            "",
        ),
        (
            include_bytes!("../../../tests/fixtures/cli-nominal-extended/RavenObjectRoot.dll")
                .as_slice(),
            "Example",
        ),
    ] {
        let (root, seed, _) = cli_nominal_extended_fixture::owned_root_context(image);
        let host = encode(&cli_nominal_extended_fixture::owned_root_consumer(
            &root, namespace,
        ));
        run_cli_nominal_with_dependencies(
            &host,
            &seed,
            &root,
            "Main",
            42,
            None,
            &[],
            &[],
            Some(image),
        );
    }
}

#[test]
#[cfg(all(target_os = "macos", target_arch = "aarch64"))]
fn extended_cli_properties_execute_natively() {
    for (image, name) in [
        (
            include_bytes!("../../../tests/fixtures/cli-nominal-extended/Properties.dll")
                .as_slice(),
            "PropertyMain",
        ),
        (
            include_bytes!("../../../tests/fixtures/cli-nominal-extended/RavenProperties.dll")
                .as_slice(),
            "Example.Properties.PropertyMain",
        ),
    ] {
        let (_, seed, core, _) = cli_nominal_extended_fixture::context(image);
        run_cli_nominal(image, &seed, &core, name);
    }
}

#[test]
#[cfg(all(target_os = "macos", target_arch = "aarch64"))]
fn extended_cli_narrow_integers_execute_natively() {
    for (image, name) in [
        (
            include_bytes!("../../../tests/fixtures/cli-nominal-extended/NarrowIntegers.dll")
                .as_slice(),
            "NarrowMain",
        ),
        (
            include_bytes!("../../../tests/fixtures/cli-nominal-extended/RavenNarrowIntegers.dll")
                .as_slice(),
            "Example.NarrowIntegers.NarrowMain",
        ),
    ] {
        let (_, seed, core, _) = cli_nominal_extended_fixture::context(image);
        run_cli_nominal(image, &seed, &core, name);
    }
}

#[test]
#[cfg(all(target_os = "macos", target_arch = "aarch64"))]
fn extended_cli_struct_storage_executes_natively() {
    for (image, name) in [
        (
            include_bytes!("../../../tests/fixtures/cli-nominal-extended/StructStorage.dll")
                .as_slice(),
            "StorageMain",
        ),
        (
            include_bytes!("../../../tests/fixtures/cli-nominal-extended/RavenStructStorage.dll")
                .as_slice(),
            "Example.StructStorage.StorageMain",
        ),
    ] {
        let (_, seed, core, _) = cli_nominal_extended_fixture::context(image);
        run_cli_nominal(image, &seed, &core, name);
    }
}

#[test]
#[cfg(all(target_os = "macos", target_arch = "aarch64"))]
fn extended_cli_primitive_storage_executes_natively() {
    let owner = include_bytes!("../../../tests/fixtures/cli-nominal-extended/PrimitiveStorage.dll");
    let reference =
        include_bytes!("../../../tests/fixtures/cli-nominal-extended/PrimitiveReference.dll");
    let (_, seed, core, _) = cli_nominal_extended_fixture::context(owner);
    run_cli_nominal_with_dependencies(
        owner,
        &seed,
        &core,
        "PrimitiveMain",
        42,
        None,
        &[reference],
        &[],
        None,
    );

    for (image, name) in [
        (
            include_bytes!("../../../tests/fixtures/cli-nominal-extended/PrimitiveStorage.dll")
                .as_slice(),
            "PrimitiveMain",
        ),
        (
            include_bytes!(
                "../../../tests/fixtures/cli-nominal-extended/RavenPrimitiveStorage.dll"
            )
            .as_slice(),
            "System.PrimitiveMain",
        ),
    ] {
        let (_, seed, core, _) = cli_nominal_extended_fixture::context(image);
        run_cli_nominal(image, &seed, &core, name);
    }
}

#[test]
#[cfg(all(target_os = "macos", target_arch = "aarch64"))]
fn extended_cli_primitive_foundation_executes_natively() {
    let image =
        include_bytes!("../../../tests/fixtures/cli-nominal-extended/PrimitiveFoundation.dll");
    let (core, seed, _) = cli_nominal_extended_fixture::owned_root_context(image);
    let mut host = cli_nominal_extended_fixture::owned_root_consumer(&core, "");
    if let neoclr::metadata::Instruction::Call(call) = &mut host.functions[0].body[0] {
        call.name = "PrimitiveMain".into();
    }
    run_cli_nominal_with_dependencies(
        &encode(&host),
        &seed,
        &core,
        "Main",
        42,
        None,
        &[],
        &[],
        Some(image),
    );
}

#[test]
#[cfg(all(target_os = "macos", target_arch = "aarch64"))]
fn extended_cli_type_attributes_preserve_native_execution() {
    for image in [
        include_bytes!("../../../tests/fixtures/cli-nominal-extended/TypeAttributes.dll")
            .as_slice(),
        include_bytes!("../../../tests/fixtures/cli-nominal-extended/RavenTypeAttributes.dll")
            .as_slice(),
    ] {
        let (_, seed, core, _) = cli_nominal_extended_fixture::context(image);
        run_cli_nominal(image, &seed, &core, "TypeAttributeMain");
        run_cli_nominal_outcome(
            image,
            &seed,
            &core,
            "TypeAttributeFailure",
            1,
            Some("DivideByZero"),
        );
    }
}

#[test]
#[cfg(all(target_os = "macos", target_arch = "aarch64"))]
fn extended_cli_enums_execute_natively() {
    for (image, name) in [
        (
            include_bytes!("../../../tests/fixtures/cli-nominal-extended/EnumStorage.dll")
                .as_slice(),
            "EnumMain",
        ),
        (
            include_bytes!("../../../tests/fixtures/cli-nominal-extended/RavenEnumStorage.dll")
                .as_slice(),
            "Example.Enums.EnumMain",
        ),
    ] {
        let (_, seed, core, _) = cli_nominal_extended_fixture::context(image);
        run_cli_nominal(image, &seed, &core, name);
    }
}

#[test]
#[cfg(all(target_os = "macos", target_arch = "aarch64"))]
fn extended_cli_enum_attributes_execute_natively() {
    for image in [
        include_bytes!("../../../tests/fixtures/cli-nominal-extended/EnumAttributes.dll")
            .as_slice(),
        include_bytes!("../../../tests/fixtures/cli-nominal-extended/RavenEnumAttributes.dll")
            .as_slice(),
    ] {
        let (_, seed, core, _) = cli_nominal_extended_fixture::context(image);
        run_cli_nominal(image, &seed, &core, "EnumAttributeMain");
    }
}

#[test]
#[cfg(all(target_os = "macos", target_arch = "aarch64"))]
fn extended_cli_grapheme_storage_executes_natively() {
    for (image, namespace) in [
        (
            include_bytes!("../../../tests/fixtures/cli-nominal-extended/GraphemeStorage.dll")
                .as_slice(),
            "",
        ),
        (
            include_bytes!("../../../tests/fixtures/cli-nominal-extended/RavenGraphemeStorage.dll")
                .as_slice(),
            "System",
        ),
    ] {
        let (app, _, core, _) = cli_nominal_extended_fixture::context(image);
        let seed = cli_nominal_extended_fixture::grapheme_seed();
        let host = cli_nominal_extended_fixture::grapheme_consumer(&app, namespace);
        run_cli_nominal_with_dependencies(
            &encode(&host),
            &seed,
            &core,
            "Main",
            42,
            None,
            &[image],
            &["--bind-character-text", "--bind-utf8-text"],
            None,
        );
    }
}

#[test]
#[cfg(all(target_os = "macos", target_arch = "aarch64"))]
fn extended_cli_nested_types_execute_natively() {
    for (image, entry) in [
        (
            include_bytes!("../../../tests/fixtures/cli-nominal-extended/NestedTypes.dll")
                .as_slice(),
            "NestedMain",
        ),
        (
            include_bytes!("../../../tests/fixtures/cli-nominal-extended/RavenNestedTypes.dll")
                .as_slice(),
            "Example.NestedMain",
        ),
    ] {
        let (_, seed, core, _) = cli_nominal_extended_fixture::context(image);
        run_cli_nominal(image, &seed, &core, entry);
    }
}

#[test]
#[cfg(all(target_os = "macos", target_arch = "aarch64"))]
fn extended_cli_value_overrides_execute_natively() {
    for (image, entry) in [
        (
            include_bytes!("../../../tests/fixtures/cli-nominal-extended/ValueOverrides.dll")
                .as_slice(),
            "OverrideMain",
        ),
        (
            include_bytes!("../../../tests/fixtures/cli-nominal-extended/RavenValueOverrides.dll")
                .as_slice(),
            "Example.OverrideMain",
        ),
    ] {
        let (_, seed, core, _) = cli_nominal_extended_fixture::context(image);
        run_cli_nominal(image, &seed, &core, entry);
    }
}

#[test]
#[cfg(all(target_os = "macos", target_arch = "aarch64"))]
fn extended_cli_carrier_storage_executes_natively() {
    for (image, entry) in [
        (
            include_bytes!("../../../tests/fixtures/cli-nominal-extended/CarrierStorage.dll")
                .as_slice(),
            "StorageMain",
        ),
        (
            include_bytes!("../../../tests/fixtures/cli-nominal-extended/RavenCarrierStorage.dll")
                .as_slice(),
            "Example.StorageMain",
        ),
    ] {
        let (_, seed, core, _) = cli_nominal_extended_fixture::context(image);
        run_cli_nominal(image, &seed, &core, entry);
    }
}

#[test]
#[cfg(all(target_os = "macos", target_arch = "aarch64"))]
fn extended_cli_scalar_fields_execute_natively() {
    for (image, entry) in [
        (
            include_bytes!("../../../tests/fixtures/cli-nominal-extended/ScalarFields.dll")
                .as_slice(),
            "ScalarMain",
        ),
        (
            include_bytes!("../../../tests/fixtures/cli-nominal-extended/RavenScalarFields.dll")
                .as_slice(),
            "Example.ScalarMain",
        ),
    ] {
        let (_, seed, core, _) = cli_nominal_extended_fixture::context(image);
        run_cli_nominal(image, &seed, &core, entry);
    }
}

#[test]
#[cfg(all(target_os = "macos", target_arch = "aarch64"))]
fn extended_cli_string_binding_executes_natively() {
    for (image, entry) in [
        (
            include_bytes!("../../../tests/fixtures/cli-nominal-extended/StringBinding.dll")
                .as_slice(),
            "StringMain",
        ),
        (
            include_bytes!("../../../tests/fixtures/cli-nominal-extended/RavenStringStorage.dll")
                .as_slice(),
            "System.StringMain",
        ),
    ] {
        let (_, seed, core, _) = cli_nominal_extended_fixture::context(image);
        run_cli_nominal(image, &seed, &core, entry);
    }
}

#[test]
#[cfg(all(target_os = "macos", target_arch = "aarch64"))]
fn extended_cli_static_imports_execute_natively() {
    for (image, dependency, entry) in [
        (
            include_bytes!("../../../tests/fixtures/cli-nominal-extended/StaticConsumer.dll")
                .as_slice(),
            include_bytes!("../../../tests/fixtures/cli-nominal-extended/StaticProvider.dll")
                .as_slice(),
            "ImportMain",
        ),
        (
            include_bytes!("../../../tests/fixtures/cli-nominal-extended/RavenStaticConsumer.dll")
                .as_slice(),
            include_bytes!("../../../tests/fixtures/cli-nominal-extended/RavenStaticProvider.dll")
                .as_slice(),
            "Consumer.ImportMain",
        ),
    ] {
        let (_, seed, core, _) = cli_nominal_extended_fixture::context(dependency);
        run_cli_nominal_with_dependencies(
            image,
            &seed,
            &core,
            entry,
            42,
            None,
            &[dependency],
            &[],
            None,
        );
    }
}

#[test]
#[cfg(all(target_os = "macos", target_arch = "aarch64"))]
fn extended_cli_core_object_executes_natively() {
    let image = include_bytes!("../../../tests/fixtures/cli-nominal-extended/RavenObject.dll");
    let (_, seed, core, _) = cli_nominal_extended_fixture::context(image);
    run_cli_nominal_with_dependencies(
        image,
        &seed,
        &core,
        "Example.ObjectMain",
        42,
        None,
        &[],
        &[],
        None,
    );
}

#[test]
#[cfg(all(target_os = "macos", target_arch = "aarch64"))]
fn extended_cli_reference_type_tests_execute_natively() {
    let image = include_bytes!("../../../tests/fixtures/cli-nominal-extended/RavenTypeTest.dll");
    let (_, seed, core, _) = cli_nominal_extended_fixture::context(image);
    run_cli_nominal_with_dependencies(
        image,
        &seed,
        &core,
        "Example.TypeTestMain",
        42,
        None,
        &[],
        &[],
        None,
    );
}

#[test]
#[cfg(all(target_os = "macos", target_arch = "aarch64"))]
fn extended_cli_imported_instance_calls_execute_natively() {
    let image =
        include_bytes!("../../../tests/fixtures/cli-nominal-extended/StringInstanceConsumer.dll");
    let dependency =
        include_bytes!("../../../tests/fixtures/cli-nominal-extended/StringBinding.dll");
    let (_, seed, core, _) = cli_nominal_extended_fixture::context(dependency);
    run_cli_nominal_with_dependencies(
        image,
        &seed,
        &core,
        "ImportMain",
        42,
        None,
        &[dependency],
        &[],
        None,
    );
}

#[test]
#[cfg(all(target_os = "macos", target_arch = "aarch64"))]
fn raven_extended_cli_imported_instance_calls_execute_natively() {
    let image =
        include_bytes!("../../../tests/fixtures/cli-nominal-extended/RavenInstanceConsumer.dll");
    let dependency =
        include_bytes!("../../../tests/fixtures/cli-nominal-extended/RavenStringStorage.dll");
    let (_, seed, core, _) = cli_nominal_extended_fixture::context(dependency);
    run_cli_nominal_with_dependencies(
        image,
        &seed,
        &core,
        "Consumer.ImportMain",
        42,
        None,
        &[dependency],
        &[],
        None,
    );
}

#[test]
#[cfg(all(target_os = "macos", target_arch = "aarch64"))]
fn extended_cli_local_value_boxes_execute_natively() {
    for (image, entry) in [
        (
            include_bytes!("../../../tests/fixtures/cli-nominal-extended/ValueBoxes.dll")
                .as_slice(),
            "BoxMain",
        ),
        (
            include_bytes!("../../../tests/fixtures/cli-nominal-extended/RavenValueBoxes.dll")
                .as_slice(),
            "Example.BoxMain",
        ),
    ] {
        let (_, seed, core, _) = cli_nominal_extended_fixture::context(image);
        run_cli_nominal_with_dependencies(image, &seed, &core, entry, 42, None, &[], &[], None);
    }
}

#[test]
#[cfg(all(target_os = "macos", target_arch = "aarch64"))]
fn imported_value_cli_set_executes_natively() {
    let consumer =
        include_bytes!("../../../tests/fixtures/cli-imported-values/ValueForward.dll").as_slice();
    let provider =
        include_bytes!("../../../tests/fixtures/cli-nominal-extended/ValueBoxes.dll").as_slice();
    let (_, seed, core, _) = cli_nominal_extended_fixture::context(provider);
    let host = cli_nominal_extended_fixture::imported_value_caller();
    run_cli_nominal_with_dependencies(
        &encode(&host),
        &seed,
        &core,
        "ImportMain",
        42,
        None,
        &[consumer, provider],
        &[],
        None,
    );
}

#[test]
#[cfg(all(target_os = "macos", target_arch = "aarch64"))]
fn authored_and_raven_imported_values_execute_natively() {
    for (consumer, provider, name) in [
        (
            include_bytes!("../../../tests/fixtures/cli-imported-values/AuthoredValueForward.dll")
                .as_slice(),
            include_bytes!("../../../tests/fixtures/cli-nominal-extended/ValueBoxes.dll")
                .as_slice(),
            "Forward",
        ),
        (
            include_bytes!("../../../tests/fixtures/cli-imported-values/RavenValueForward.dll")
                .as_slice(),
            include_bytes!("../../../tests/fixtures/cli-nominal-extended/RavenValueBoxes.dll")
                .as_slice(),
            "Consumer.Forward",
        ),
    ] {
        let (_, seed, core, _) = cli_nominal_extended_fixture::context(provider);
        let host = cli_nominal_extended_fixture::imported_value_caller_for(
            name,
            name == "Consumer.Forward",
        );
        run_cli_nominal_with_dependencies(
            &encode(&host),
            &seed,
            &core,
            "ImportMain",
            42,
            None,
            &[consumer, provider],
            &[],
            None,
        );
    }
}

#[test]
#[cfg(all(target_os = "macos", target_arch = "aarch64"))]
fn imported_struct_boxes_execute_natively() {
    for (consumer, provider, name) in [
        (
            include_bytes!("../../../tests/fixtures/cli-imported-values/ImportedBoxes.dll")
                .as_slice(),
            include_bytes!("../../../tests/fixtures/cli-nominal-extended/ValueBoxes.dll")
                .as_slice(),
            "Forward",
        ),
        (
            include_bytes!("../../../tests/fixtures/cli-imported-values/RavenImportedBoxes.dll")
                .as_slice(),
            include_bytes!("../../../tests/fixtures/cli-nominal-extended/RavenValueBoxes.dll")
                .as_slice(),
            "Consumer.Forward",
        ),
    ] {
        let (_, seed, core, _) = cli_nominal_extended_fixture::context(provider);
        let mut host = cli_nominal_extended_fixture::imported_value_caller_for(
            name,
            name == "Consumer.Forward",
        );
        let object = neoclr::metadata::Type::Scoped {
            module: core.name.clone(),
            name: "System.Object".into(),
            arguments: vec![],
        };
        let boolean = name == "Consumer.Forward";
        host.functions.extend(
            cli_nominal_extended_fixture::imported_box_probes(
                if boolean {
                    "Consumer.Matches"
                } else {
                    "ImportedProbe"
                },
                object,
                boolean,
            )
            .functions,
        );
        run_cli_nominal_with_dependencies(
            &encode(&host),
            &seed,
            &core,
            "ProbeMain",
            42,
            None,
            &[consumer, provider],
            &[],
            None,
        );
        run_cli_nominal_with_dependencies(
            &encode(&host),
            &seed,
            &core,
            "ImportMain",
            42,
            None,
            &[consumer, provider],
            &[],
            None,
        );
    }
}

#[test]
#[cfg(all(target_os = "macos", target_arch = "aarch64"))]
fn imported_grapheme_executes_natively() {
    for (consumer, provider, namespace) in [
        (
            include_bytes!("../../../tests/fixtures/cli-imported-values/ImportedGrapheme.dll")
                .as_slice(),
            include_bytes!("../../../tests/fixtures/cli-nominal-extended/GraphemeStorage.dll")
                .as_slice(),
            "",
        ),
        (
            include_bytes!("../../../tests/fixtures/cli-imported-values/RavenImportedGrapheme.dll")
                .as_slice(),
            include_bytes!("../../../tests/fixtures/cli-nominal-extended/RavenGraphemeStorage.dll")
                .as_slice(),
            "Consumer",
        ),
    ] {
        let (_, _, core, _) = cli_nominal_extended_fixture::context(provider);
        let seed = cli_nominal_extended_fixture::grapheme_seed();
        let modules = neoclr::metadata_container::decode_modules(&[consumer, provider]).unwrap();
        let host = cli_nominal_extended_fixture::imported_grapheme_consumer(&modules[0], namespace);
        run_cli_nominal_with_dependencies(
            &encode(&host),
            &seed,
            &core,
            "Main",
            42,
            None,
            &[consumer, provider],
            &["--bind-character-text", "--bind-utf8-text"],
            None,
        );
    }
}

#[test]
#[cfg(all(target_os = "macos", target_arch = "aarch64"))]
fn imported_grapheme_boxing_with_external_root_executes_natively() {
    for (consumer, namespace) in [
        (
            include_bytes!(
                "../../../tests/fixtures/cli-imported-values/RavenImportedGraphemeBoxes.dll"
            )
            .as_slice(),
            "Consumer",
        ),
        (
            include_bytes!(
                "../../../tests/fixtures/cli-imported-values/AuthoredCharacterBoxes.dll"
            )
            .as_slice(),
            "",
        ),
    ] {
        let (modules, seed, _) =
            cli_nominal_extended_fixture::imported_grapheme_boxing_context(consumer);
        let host = cli_nominal_extended_fixture::imported_grapheme_consumer(&modules[0], namespace);
        run_cli_nominal_with_dependencies(
            &encode(&host),
            &seed,
            &modules[1],
            "Main",
            42,
            None,
            &[consumer],
            &["--bind-character-text", "--bind-utf8-text"],
            Some(include_bytes!(
                "../../../tests/fixtures/cli-imported-values/BoxingCore.dll"
            )),
        );
    }
}

#[test]
#[cfg(all(target_os = "macos", target_arch = "aarch64"))]
fn raven_literal_field_imports_execute_natively() {
    let provider =
        include_bytes!("../../../tests/fixtures/cli-literal-fields/NativeLiteralFields.dll")
            .as_slice();
    let (_, seed, core, _) = cli_nominal_extended_fixture::context(provider);
    run_cli_nominal_with_dependencies(
        include_bytes!("../../../tests/fixtures/cli-literal-fields/RavenLiteralConsumer.dll"),
        &seed,
        &core,
        "Consumer.Main",
        42,
        None,
        &[provider],
        &[],
        None,
    );
}

#[test]
#[cfg(all(target_os = "macos", target_arch = "aarch64"))]
fn raven_floating_arithmetic_executes_natively() {
    let provider =
        include_bytes!("../../../tests/fixtures/cli-literal-fields/NativeLiteralFields.dll")
            .as_slice();
    let (_, seed, core, _) = cli_nominal_extended_fixture::context(provider);
    run_cli_nominal_with_dependencies(
        include_bytes!("../../../tests/fixtures/cli-floating-arithmetic/RavenArithmetic.dll"),
        &seed,
        &core,
        "Arithmetic.Main",
        42,
        None,
        &[provider],
        &[],
        None,
    );
}

#[test]
#[cfg(all(target_os = "macos", target_arch = "aarch64"))]
fn floating_arithmetic_boundaries_execute_natively() {
    for image in [
        include_bytes!("../../../tests/fixtures/cli-floating-arithmetic/ArithmeticContracts.dll")
            .as_slice(),
        include_bytes!("../../../tests/fixtures/cli-floating-arithmetic/ArithmeticContracts.neox")
            .as_slice(),
    ] {
        let (app, seed, core, _) = cli_nominal_extended_fixture::context(image);
        // The authoring fixture defines Main last; legacy persistence mangles names.
        let main = &app.functions.last().unwrap().name;
        run_cli_nominal_with_dependencies(image, &seed, &core, main, 42, None, &[], &[], None);
    }
}

#[test]
#[cfg(all(target_os = "macos", target_arch = "aarch64"))]
fn generic_declarations_execute_closed_owners_natively() {
    for image in [
        include_bytes!("../../../tests/fixtures/cli-generic-declarations/GenericDeclarations.dll")
            .as_slice(),
        include_bytes!(
            "../../../tests/fixtures/cli-generic-declarations/RavenGenericDeclarations.dll"
        )
        .as_slice(),
    ] {
        let (app, seed, core, _) = cli_nominal_extended_fixture::context(image);
        for (owner, arity) in [("Identity", 1), ("Cell", 1), ("Identity", 2)] {
            for tuple in [false, true] {
                let host = cli_nominal_extended_fixture::generic_declaration_host(
                    &app, owner, tuple, arity,
                );
                run_cli_nominal_with_dependencies(
                    &encode(&host),
                    &seed,
                    &core,
                    "Main",
                    42,
                    None,
                    &[image],
                    &[],
                    None,
                );
            }
        }
        let host = cli_nominal_extended_fixture::generic_both_arities_host(&app);
        run_cli_nominal_with_dependencies(
            &encode(&host),
            &seed,
            &core,
            "Main",
            84,
            None,
            &[image],
            &[],
            None,
        );
    }
}

#[test]
#[cfg(all(target_os = "macos", target_arch = "aarch64"))]
fn generic_struct_storage_executes_natively() {
    let image =
        include_bytes!("../../../tests/fixtures/cli-generic-declarations/GenericDeclarations.dll");
    let (app, seed, core, _) = cli_nominal_extended_fixture::context(image);
    let host = cli_nominal_extended_fixture::generic_storage_host(&app);
    run_cli_nominal_with_dependencies(
        &encode(&host),
        &seed,
        &core,
        "Main",
        42,
        None,
        &[image],
        &[],
        None,
    );
}

#[test]
#[cfg(all(target_os = "macos", target_arch = "aarch64"))]
fn generic_initobj_executes_natively() {
    for image in [
        include_bytes!(
            "../../../tests/fixtures/cli-generic-initialization/GenericInitialization.dll"
        )
        .as_slice(),
        include_bytes!(
            "../../../tests/fixtures/cli-generic-initialization/RavenGenericInitialization.dll"
        )
        .as_slice(),
    ] {
        let (app, seed, core, _) = cli_nominal_extended_fixture::context(image);
        for owner in ["Identity", "Cell"] {
            for host in [
                cli_nominal_extended_fixture::generic_initialization_host(&app, owner, false),
                cli_nominal_extended_fixture::generic_initialization_host(&app, owner, true),
                cli_nominal_extended_fixture::generic_reference_initialization_host(&app, owner),
            ] {
                run_cli_nominal_with_dependencies(
                    &encode(&host),
                    &seed,
                    &core,
                    "Main",
                    0,
                    None,
                    &[image],
                    &[],
                    None,
                );
            }
        }
    }
}

#[test]
#[cfg(all(target_os = "macos", target_arch = "aarch64"))]
fn generic_field_members_execute_natively() {
    for image in [
        include_bytes!("../../../tests/fixtures/cli-generic-fields/GenericFields.dll").as_slice(),
        include_bytes!("../../../tests/fixtures/cli-generic-fields/RavenGenericFields.dll")
            .as_slice(),
    ] {
        let (app, seed, core, _) = cli_nominal_extended_fixture::context(image);
        for (host, expected) in [
            (
                cli_nominal_extended_fixture::generic_field_host(&app, "Identity", false),
                42,
            ),
            (
                cli_nominal_extended_fixture::generic_field_host(&app, "Identity", true),
                42,
            ),
            (
                cli_nominal_extended_fixture::generic_field_host(&app, "Cell", false),
                42,
            ),
            (
                cli_nominal_extended_fixture::generic_field_host(&app, "Cell", true),
                42,
            ),
            (
                cli_nominal_extended_fixture::generic_closed_field_host(&app),
                42,
            ),
            (
                cli_nominal_extended_fixture::generic_clear_field_host(&app, "Identity", false),
                0,
            ),
            (
                cli_nominal_extended_fixture::generic_clear_field_host(&app, "Identity", true),
                0,
            ),
            (
                cli_nominal_extended_fixture::generic_clear_field_host(&app, "Cell", false),
                0,
            ),
            (
                cli_nominal_extended_fixture::generic_clear_field_host(&app, "Cell", true),
                0,
            ),
        ] {
            run_cli_nominal_with_dependencies(
                &encode(&host),
                &seed,
                &core,
                "Main",
                expected,
                None,
                &[image],
                &[],
                None,
            );
        }
    }
}

#[test]
#[cfg(all(target_os = "macos", target_arch = "aarch64"))]
fn constructed_generic_calls_execute_natively() {
    for (image, authored) in [
        (
            include_bytes!("../../../tests/fixtures/cli-generic-calls/GenericCalls.dll").as_slice(),
            true,
        ),
        (
            include_bytes!("../../../tests/fixtures/cli-generic-calls/RavenGenericCalls.dll")
                .as_slice(),
            false,
        ),
    ] {
        let (app, seed, core, _) = cli_nominal_extended_fixture::context(image);
        for name in ["ClassMain", "StructMain", "StaticMain"]
            .into_iter()
            .chain(authored.then_some("OverloadMain"))
            .chain(authored.then_some("ForwardMain"))
        {
            run_cli_nominal_outcome(image, &seed, &core, &format!("Example.{name}"), 42, None);
        }
        if authored {
            run_cli_nominal_outcome(
                image,
                &seed,
                &core,
                "Example.NullMain",
                1,
                Some("NullReference"),
            );
        } else {
            let host = cli_nominal_extended_fixture::generic_call_tuple_host(&app);
            run_cli_nominal_with_dependencies(
                &encode(&host),
                &seed,
                &core,
                "Main",
                42,
                None,
                &[image],
                &[],
                None,
            );
        }
    }
}

#[test]
#[cfg(all(target_os = "macos", target_arch = "aarch64"))]
fn nominal_initobj_executes_natively() {
    for (image, authored) in [
        (
            include_bytes!(
                "../../../tests/fixtures/cli-nominal-initialization/NominalInitialization.dll"
            )
            .as_slice(),
            true,
        ),
        (
            include_bytes!(
                "../../../tests/fixtures/cli-nominal-initialization/RavenNominalInitialization.dll"
            )
            .as_slice(),
            false,
        ),
    ] {
        let (_, seed, core, _) = cli_nominal_extended_fixture::context(image);
        for name in ["FreshMain", "ResetMain"]
            .into_iter()
            .chain(authored.then_some("ReferenceMain"))
            .chain(authored.then_some("ObjectMain"))
        {
            run_cli_nominal_outcome(image, &seed, &core, &format!("Example.{name}"), 0, None);
        }
    }
}

#[test]
#[cfg(all(target_os = "macos", target_arch = "aarch64"))]
fn memory_view_declarations_and_generic_properties_execute_natively() {
    for (image, views) in [
        (
            include_bytes!("../../../tests/fixtures/cli-memory-view-declarations/MemoryViews.dll")
                .as_slice(),
            true,
        ),
        (
            include_bytes!(
                "../../../tests/fixtures/cli-memory-view-declarations/RavenGenericProperties.dll"
            )
            .as_slice(),
            false,
        ),
    ] {
        let (_, seed, core, _) = cli_nominal_extended_fixture::context(image);
        let entries = if views {
            vec![
                ("SpanMain", 0),
                ("ReadOnlySpanMain", 0),
                ("MemoryMain", 0),
                ("ReadOnlyMemoryMain", 0),
            ]
        } else {
            vec![
                ("PropertyMain", 42),
                ("IndexerMain", 42),
                ("DefaultMain", 0),
            ]
        };
        for (name, expected) in entries {
            run_cli_nominal_outcome(
                image,
                &seed,
                &core,
                &format!("Example.{name}"),
                expected,
                None,
            );
        }
    }
}

#[test]
#[cfg(all(target_os = "macos", target_arch = "aarch64"))]
fn callable_fields_execute_natively() {
    for (image, authored) in [
        (
            include_bytes!("../../../tests/fixtures/cli-callable-fields/CallableFields.dll")
                .as_slice(),
            true,
        ),
        (
            include_bytes!("../../../tests/fixtures/cli-callable-fields/RavenCallableFields.dll")
                .as_slice(),
            false,
        ),
    ] {
        let (_, seed, core, _) = cli_nominal_extended_fixture::context(image);
        let names = if authored {
            vec!["ClassInvoke", "ClassReturn", "StructInvoke", "StructReturn"]
        } else {
            vec!["InvokeMain", "ReplaceMain", "ReturnMain"]
        };
        for name in names {
            run_cli_nominal_outcome(image, &seed, &core, &format!("Example.{name}"), 42, None);
        }
    }
}

#[test]
#[cfg(all(target_os = "macos", target_arch = "aarch64"))]
fn wide_integer_cli_operations_execute_natively() {
    for (image, entries) in [
        (
            include_bytes!("../../../tests/fixtures/cli-wide-integers/RavenWideIntegers.dll")
                .as_slice(),
            vec![
                "Example.SignedMain",
                "Example.UnsignedMain",
                "Example.ArithmeticMain",
                "Example.UnsignedArithmeticMain",
                "Example.ShiftMain",
                "Example.ConversionMain",
            ],
        ),
        (
            include_bytes!("../../../tests/fixtures/cli-wide-integers/WideIntegers.dll").as_slice(),
            vec![
                "Example.Probes.SignExtend",
                "Example.Probes.ZeroExtend",
                "Example.Probes.Shift",
            ],
        ),
    ] {
        let (_, seed, core, _) = cli_nominal_extended_fixture::context(image);
        for name in entries {
            run_cli_nominal_outcome(image, &seed, &core, name, 42, None);
        }
    }
}

#[test]
#[cfg(all(target_os = "macos", target_arch = "aarch64"))]
fn constructed_generic_field_storage_executes_natively() {
    for (image, entries) in [
        (
            include_bytes!(
                "../../../tests/fixtures/cli-constructed-storage/RavenConstructedStorage.dll"
            )
            .as_slice(),
            vec!["ClassMain", "StructMain", "ReplaceMain", "NestedMain"],
        ),
        (
            include_bytes!(
                "../../../tests/fixtures/cli-constructed-storage/ConstructedStorage.dll"
            )
            .as_slice(),
            vec!["Main"],
        ),
    ] {
        let (_, seed, core, _) = cli_nominal_extended_fixture::context(image);
        for name in entries {
            run_cli_nominal_outcome(image, &seed, &core, &format!("Example.{name}"), 42, None);
        }
    }
}

#[test]
#[cfg(all(target_os = "macos", target_arch = "aarch64"))]
fn readonly_fields_execute_natively() {
    for (image, entries) in [
        (
            include_bytes!("../../../tests/fixtures/cli-readonly-fields/RavenReadonlyFields.dll")
                .as_slice(),
            vec!["ClassMain", "StructMain", "CopyMain"],
        ),
        (
            include_bytes!("../../../tests/fixtures/cli-readonly-fields/ReadonlyFields.dll")
                .as_slice(),
            vec!["Main"],
        ),
    ] {
        let (_, seed, core, _) = cli_nominal_extended_fixture::context(image);
        for name in entries {
            run_cli_nominal_outcome(image, &seed, &core, &format!("Example.{name}"), 42, None);
        }
    }
}

#[test]
#[cfg(all(target_os = "macos", target_arch = "aarch64"))]
fn init_setters_execute_natively() {
    for (image, entries) in [
        (
            include_bytes!("../../../tests/fixtures/cli-init-setters/RavenInitSetters.dll")
                .as_slice(),
            vec!["ClassMain", "StructMain"],
        ),
        (
            include_bytes!("../../../tests/fixtures/cli-init-setters/InitSetters.dll").as_slice(),
            vec!["Main"],
        ),
    ] {
        let (_, seed, core, _) = cli_nominal_extended_fixture::context(image);
        for name in entries {
            run_cli_nominal_outcome(image, &seed, &core, &format!("Example.{name}"), 42, None);
        }
    }
}

#[test]
#[cfg(all(target_os = "macos", target_arch = "aarch64"))]
fn array_fields_execute_natively() {
    let image = include_bytes!("../../../tests/fixtures/cli-array-fields/RavenArrayFields.dll");
    let (_, seed, core, _) = cli_nominal_extended_fixture::context(image);
    for name in [
        "ClassMain",
        "StructMain",
        "ReplaceMain",
        "JaggedMain",
        "AliasMain",
    ] {
        run_cli_nominal_outcome(image, &seed, &core, &format!("Example.{name}"), 42, None);
    }
}

#[test]
#[cfg(all(target_os = "macos", target_arch = "aarch64"))]
fn array_instructions_execute_natively() {
    let image = include_bytes!("../../../tests/fixtures/cli-array-fields/ArrayFields.dll");
    let (_, seed, core, _) = cli_nominal_extended_fixture::context(image);
    run_cli_nominal_outcome(image, &seed, &core, "Example.Main", 42, None);
    run_cli_nominal_outcome(image, &seed, &core, "Example.DefaultMain", 0, None);
    run_cli_nominal_outcome(
        image,
        &seed,
        &core,
        "Example.BoundsMain",
        1,
        Some("IndexOutOfRange"),
    );
    run_cli_nominal_outcome(
        image,
        &seed,
        &core,
        "Example.NullMain",
        1,
        Some("NullReference"),
    );
}

#[test]
#[cfg(all(target_os = "macos", target_arch = "aarch64"))]
fn string_construction_executes_natively() {
    let image = include_bytes!(
        "../../../tests/fixtures/cli-string-construction/RavenStringConstruction.dll"
    );
    let (_, seed, core, _) = cli_nominal_extended_fixture::context(image);
    run_cli_nominal(image, &seed, &core, "System.StringMain");
}

#[test]
#[cfg(all(target_os = "macos", target_arch = "aarch64"))]
fn argument_stores_execute_natively() {
    for image in [
        include_bytes!("../../../tests/fixtures/cli-string-construction/ArgumentStores.dll")
            .as_slice(),
        include_bytes!("../../../tests/fixtures/cli-string-construction/ShortStore.dll").as_slice(),
    ] {
        let (_, seed, core, _) = cli_nominal_extended_fixture::context(image);
        run_cli_nominal(image, &seed, &core, "Main");
    }
}

#[test]
#[cfg(all(target_os = "macos", target_arch = "aarch64"))]
fn value_binding_executes_natively() {
    for (image, entry) in [
        (
            include_bytes!("../../../tests/fixtures/cli-value-binding/ValueBinding.dll").as_slice(),
            "Main",
        ),
        (
            include_bytes!("../../../tests/fixtures/cli-value-binding/RavenValueBinding.dll")
                .as_slice(),
            "Example.Main",
        ),
    ] {
        let (_, seed, core, _) = cli_nominal_extended_fixture::context(image);
        run_cli_nominal(image, &seed, &core, entry);
    }
}

#[test]
#[cfg(all(target_os = "macos", target_arch = "aarch64"))]
fn native_integer_cli_executes_natively() {
    for (image, entries) in [
        (
            include_bytes!("../../../tests/fixtures/cli-native-integers/NativeIntegers.dll")
                .as_slice(),
            &[
                "Example.Probes.SignExtend",
                "Example.Probes.ZeroExtend",
                "Example.Probes.Truncate",
                "Example.Probes.Add",
                "Example.Probes.Subtract",
                "Example.Probes.Multiply",
                "Example.Probes.Divide",
                "Example.Probes.Remainder",
                "Example.Probes.DivideUnsigned",
                "Example.Probes.RemainderUnsigned",
                "Example.Probes.And",
                "Example.Probes.Or",
                "Example.Probes.Xor",
                "Example.Probes.Left",
                "Example.Probes.Right",
                "Example.Probes.RightUnsigned",
                "Example.Probes.Negate",
                "Example.Probes.Complement",
                "Example.Probes.NativeBranch",
                "Example.Probes.NativeComparison",
            ][..],
        ),
        (
            include_bytes!("../../../tests/fixtures/cli-native-integers/RavenNativeIntegers.dll")
                .as_slice(),
            &[
                "Example.SignedMain",
                "Example.UnsignedMain",
                "Example.ConversionMain",
            ][..],
        ),
    ] {
        let (_, seed, core, _) = cli_nominal_extended_fixture::context(image);
        for entry in entries {
            run_cli_nominal(image, &seed, &core, entry);
        }
    }
}

#[test]
#[cfg(all(target_os = "macos", target_arch = "aarch64"))]
fn cli_static_storage_executes_natively() {
    for (image, entries) in [
        (
            include_bytes!("../../../tests/fixtures/cli-static-storage/StaticStorage.dll")
                .as_slice(),
            &["Example.State.Main", "Example.Derived.Main"][..],
        ),
        (
            include_bytes!("../../../tests/fixtures/cli-static-storage/RavenStaticStorage.dll")
                .as_slice(),
            &["Example.Main", "Example.GenericMain"][..],
        ),
    ] {
        let (_, seed, core, _) = cli_nominal_extended_fixture::static_storage_context(image);
        for entry in entries {
            run_cli_nominal(image, &seed, &core, entry);
        }
    }
}

#[test]
#[cfg(all(target_os = "macos", target_arch = "aarch64"))]
fn unit_binding_executes_natively() {
    let image = include_bytes!("../../../tests/fixtures/cli-unit-binding/UnitBinding.dll");
    let (_, seed, core, _) = cli_nominal_extended_fixture::context(image);
    for entry in ["Main", "Control"] {
        run_cli_nominal(image, &seed, &core, entry);
    }
}

#[test]
#[cfg(all(target_os = "macos", target_arch = "aarch64"))]
fn raven_unit_binding_executes_natively() {
    let image = include_bytes!("../../../tests/fixtures/cli-unit-binding/RavenUnitBinding.dll");
    let (_, seed, core, _) = cli_nominal_extended_fixture::context(image);
    run_cli_nominal(image, &seed, &core, "Example.Main");
}

#[test]
#[cfg(all(target_os = "macos", target_arch = "aarch64"))]
fn cli_category_constraints_execute_natively() {
    let image =
        include_bytes!("../../../tests/fixtures/cli-category-constraints/CategoryConstraints.dll");
    let (_, seed, core, _) = cli_nominal_extended_fixture::context(image);
    for name in [
        "ValueOnly",
        "ReferenceOnly",
        "Constructible",
        "ReferenceConstructor",
    ] {
        run_cli_nominal(image, &seed, &core, &format!("Example.{name}Main"));
    }
}

#[test]
#[cfg(all(target_os = "macos", target_arch = "aarch64"))]
fn raven_category_constraints_execute_natively() {
    let image = include_bytes!(
        "../../../tests/fixtures/cli-category-constraints/RavenCategoryConstraints.dll"
    );
    let (_, seed, core, _) = cli_nominal_extended_fixture::context(image);
    for name in [
        "ValueOnly",
        "ReferenceOnly",
        "Constructible",
        "ReferenceConstructor",
    ] {
        run_cli_nominal(image, &seed, &core, &format!("Example.{name}Main"));
    }
}

#[test]
#[cfg(all(target_os = "macos", target_arch = "aarch64"))]
fn cli_closed_hierarchies_execute_natively() {
    for (image, entry) in [
        (
            include_bytes!("../../../tests/fixtures/cli-closed-hierarchies/ClosedHierarchies.dll")
                .as_slice(),
            "Main",
        ),
        (
            include_bytes!(
                "../../../tests/fixtures/cli-closed-hierarchies/RavenClosedHierarchies.dll"
            )
            .as_slice(),
            "Example.Main",
        ),
    ] {
        let (_, seed, core, _) = cli_nominal_extended_fixture::context(image);
        run_cli_nominal(image, &seed, &core, entry);
    }
}

#[test]
#[cfg(all(target_os = "macos", target_arch = "aarch64"))]
fn cli_nested_generics_execute_natively() {
    let image = include_bytes!("../../../tests/fixtures/cli-nested-generics/NestedGenerics.dll");
    let (_, seed, core, _) = cli_nominal_extended_fixture::context(image);
    for entry in ["Main", "OtherMain"] {
        run_cli_nominal(image, &seed, &core, entry);
    }
}

#[test]
#[cfg(all(target_os = "macos", target_arch = "aarch64"))]
fn raven_nested_generics_execute_natively() {
    let image =
        include_bytes!("../../../tests/fixtures/cli-nested-generics/RavenNestedGenerics.dll");
    let (_, seed, core, _) = cli_nominal_extended_fixture::context(image);
    run_cli_nominal(image, &seed, &core, "Example.StructMain");
}

#[test]
#[cfg(all(target_os = "macos", target_arch = "aarch64"))]
fn cli_pointer_storage_executes_natively() {
    let image = include_bytes!("../../../tests/fixtures/cli-pointers/Pointers.dll");
    let (_, seed, core, _) = cli_nominal_extended_fixture::context(image);
    run_cli_nominal(image, &seed, &core, "Main");
}

#[test]
#[cfg(all(target_os = "macos", target_arch = "aarch64"))]
fn raven_pointer_storage_executes_natively() {
    let image = include_bytes!("../../../tests/fixtures/cli-pointers/RavenPointers.dll");
    let (_, seed, core, _) = cli_nominal_extended_fixture::context(image);
    run_cli_nominal(image, &seed, &core, "Example.Main");
}

#[test]
#[cfg(all(target_os = "macos", target_arch = "aarch64"))]
fn cli_type_handle_binding_executes_natively() {
    let image = include_bytes!("../../../tests/fixtures/cli-type-handle/TypeHandleBinding.dll");
    let (_, seed, core, _) = cli_nominal_extended_fixture::context(image);
    run_cli_nominal(image, &seed, &core, "Main");
}

#[test]
#[cfg(all(target_os = "macos", target_arch = "aarch64"))]
fn raven_type_handle_binding_executes_natively() {
    let image =
        include_bytes!("../../../tests/fixtures/cli-type-handle/RavenTypeHandleBinding.dll");
    let (_, seed, core, _) = cli_nominal_extended_fixture::context(image);
    run_cli_nominal(image, &seed, &core, "Example.Main");
    run_cli_nominal(image, &seed, &core, "Example.GenericMain");
}

#[test]
#[cfg(all(target_os = "macos", target_arch = "aarch64"))]
fn cli_nominal_constraints_execute_natively() {
    let image =
        include_bytes!("../../../tests/fixtures/cli-nominal-constraints/NominalConstraints.dll");
    let (_, seed, core, _) = cli_nominal_extended_fixture::context(image);
    for entry in ["ClassBoundMain", "InterfaceBoundMain"] {
        run_cli_nominal(image, &seed, &core, entry);
    }
}

#[test]
#[cfg(all(target_os = "macos", target_arch = "aarch64"))]
fn raven_nominal_constraints_execute_natively() {
    let image = include_bytes!(
        "../../../tests/fixtures/cli-nominal-constraints/RavenNominalConstraints.dll"
    );
    let (_, seed, core, _) = cli_nominal_extended_fixture::context(image);
    for entry in ["Example.ClassMain", "Example.InterfaceMain"] {
        run_cli_nominal(image, &seed, &core, entry);
    }
}

#[test]
#[cfg(all(target_os = "macos", target_arch = "aarch64"))]
fn system_namespace_types_execute_natively() {
    for (image, entries) in [
        (
            include_bytes!("../../../tests/fixtures/cli-system-namespace/SystemNamespace.dll")
                .as_slice(),
            vec![
                "System.Main",
                "System.Collections.Main",
                "System.Runtime.Main",
            ],
        ),
        (
            include_bytes!("../../../tests/fixtures/cli-system-namespace/RavenSystemNamespace.dll")
                .as_slice(),
            vec!["System.Collections.Main"],
        ),
    ] {
        let (_, seed, core, _) = cli_nominal_extended_fixture::context(image);
        for entry in entries {
            run_cli_nominal(image, &seed, &core, entry);
        }
    }
}

#[test]
#[cfg(all(target_os = "macos", target_arch = "aarch64"))]
fn cli_generic_interfaces_execute_natively() {
    let image =
        include_bytes!("../../../tests/fixtures/cli-generic-interfaces/GenericInterfaces.dll");
    let (_, seed, core, _) = cli_nominal_extended_fixture::context(image);
    for name in ["Main", "CovariantMain", "ContravariantMain"] {
        run_cli_nominal(image, &seed, &core, name);
    }
}

#[test]
#[cfg(all(target_os = "macos", target_arch = "aarch64"))]
fn cli_raven_generic_interfaces_execute_natively() {
    let image =
        include_bytes!("../../../tests/fixtures/cli-generic-interfaces/RavenGenericInterfaces.dll");
    let (_, seed, core, _) = cli_nominal_extended_fixture::context(image);
    for name in [
        "Example.Main",
        "Example.CovariantMain",
        "Example.ContravariantMain",
    ] {
        run_cli_nominal(image, &seed, &core, name);
    }
}

#[test]
#[cfg(all(target_os = "macos", target_arch = "aarch64"))]
fn cli_self_interface_edges_execute_natively() {
    for (image, name) in [
        (
            include_bytes!("../../../tests/fixtures/cli-self-interfaces/SelfInterfaces.dll")
                .as_slice(),
            "Main",
        ),
        (
            include_bytes!("../../../tests/fixtures/cli-self-interfaces/RavenSelfInterfaces.dll")
                .as_slice(),
            "Example.Main",
        ),
    ] {
        let (_, seed, core, _) = cli_nominal_extended_fixture::context(image);
        run_cli_nominal(image, &seed, &core, name);
    }
}

#[test]
#[cfg(all(target_os = "macos", target_arch = "aarch64"))]
fn cli_internal_calls_execute_natively() {
    for (image, name) in [
        (
            include_bytes!("../../../tests/fixtures/cli-internal-calls/InternalCalls.dll")
                .as_slice(),
            "NativeMain",
        ),
        (
            include_bytes!("../../../tests/fixtures/cli-internal-calls/RavenInternalCalls.dll")
                .as_slice(),
            "neoCLR.Runtime.NativeMain",
        ),
    ] {
        let (_, seed, core, _) = cli_nominal_extended_fixture::context(image);
        run_cli_nominal_with_dependencies(
            image,
            &seed,
            &core,
            name,
            42,
            None,
            &[],
            &["--bind-console-write-line"],
            None,
        );
    }
}

#[test]
#[cfg(all(target_os = "macos", target_arch = "aarch64"))]
fn cli_floating_integer_conversions_execute_natively() {
    for (image, name) in [
        (
            include_bytes!(
                "../../../tests/fixtures/cli-floating-conversions/FloatingConversions.dll"
            )
            .as_slice(),
            "Main",
        ),
        (
            include_bytes!(
                "../../../tests/fixtures/cli-floating-conversions/RavenFloatingConversions.dll"
            )
            .as_slice(),
            "Example.Main",
        ),
    ] {
        let (_, seed, core, _) = cli_nominal_extended_fixture::context(image);
        run_cli_nominal(image, &seed, &core, name);
    }
}

#[test]
#[cfg(all(target_os = "macos", target_arch = "aarch64"))]
fn cli_generic_methods_execute_natively() {
    for (image, prefix) in [
        (
            include_bytes!("../../../tests/fixtures/cli-generic-methods/GenericMethods.dll")
                .as_slice(),
            "",
        ),
        (
            include_bytes!("../../../tests/fixtures/cli-generic-methods/RavenGenericMethods.dll")
                .as_slice(),
            "Example.",
        ),
    ] {
        let (_, seed, core, _) = cli_nominal_extended_fixture::context(image);
        for name in if prefix.is_empty() {
            vec!["Main", "DoubleMain", "InstanceMain", "OverloadMain"]
        } else {
            vec!["Main", "DoubleMain", "OverloadMain"]
        } {
            run_cli_nominal(image, &seed, &core, &format!("{prefix}{name}"));
        }
    }
}

#[path = "../../../tests/support/cli_generic_methods.rs"]
mod generic_method_fixture;
#[test]
#[cfg(all(target_os = "macos", target_arch = "aarch64"))]
fn cli_generic_method_structural_arguments_execute_natively() {
    for (image, prefix) in [
        (
            include_bytes!(
                "../../../tests/fixtures/cli-generic-methods/StructuralGenericMethods.dll"
            )
            .as_slice(),
            "",
        ),
        (
            include_bytes!("../../../tests/fixtures/cli-generic-methods/RavenGenericMethods.dll")
                .as_slice(),
            "Example.",
        ),
    ] {
        let (library, seed, core, _) = cli_nominal_extended_fixture::context(image);
        let host = generic_method_fixture::tuple_caller(&library, prefix);
        run_cli_nominal_with_dependencies(
            &encode(&host),
            &seed,
            &core,
            "TupleHostMain",
            42,
            None,
            &[image],
            &[],
            None,
        );
    }
}

#[test]
#[cfg(all(target_os = "macos", target_arch = "aarch64"))]
fn cli_terminal_failures_execute_natively() {
    for (image, prefix, diagnostic) in [
        (
            include_bytes!("../../../tests/fixtures/cli-terminal-failure/TerminalFailure.dll")
                .as_slice(),
            "",
            "terminal ☃ diagnostic",
        ),
        (
            include_bytes!("../../../tests/fixtures/cli-terminal-failure/RavenTerminalFailure.dll")
                .as_slice(),
            "Example.",
            "Non-exhaustive match",
        ),
    ] {
        let (_, seed, core, _) = cli_nominal_extended_fixture::context(image);
        run_cli_nominal(image, &seed, &core, &format!("{prefix}Main"));
        for name in if prefix.is_empty() {
            vec!["Failure", "Caller"]
        } else {
            vec!["Failure"]
        } {
            run_cli_nominal_outcome(
                image,
                &seed,
                &core,
                &format!("{prefix}{name}"),
                1,
                Some(diagnostic),
            );
        }
    }
}

#[test]
#[cfg(all(target_os = "macos", target_arch = "aarch64"))]
fn cli_nullable_annotations_preserve_native_null_execution() {
    let image = include_bytes!("../../../tests/fixtures/cli-nullable/RavenNullableConsumer.dll");
    let library = include_bytes!("../../../tests/fixtures/cli-nullable/RavenNullable.dll");
    let (_, seed, core, _) = cli_nominal_extended_fixture::context(library);
    run_cli_nominal_with_dependencies(
        image,
        &seed,
        &core,
        "Example.NullableConsumer.Main",
        42,
        None,
        &[library],
        &[],
        None,
    );
}

#[test]
#[cfg(all(target_os = "macos", target_arch = "aarch64"))]
fn cli_value_operations_execute_natively() {
    for (image, prefix) in [
        (
            include_bytes!("../../../tests/fixtures/cli-value-operations/ValueOperations.dll")
                .as_slice(),
            "",
        ),
        (
            include_bytes!("../../../tests/fixtures/cli-value-operations/RavenValueOperations.dll")
                .as_slice(),
            "Example.",
        ),
    ] {
        let (library, seed, core, _) = cli_nominal_extended_fixture::context(image);
        for name in ["Main", "Match"] {
            run_cli_nominal(image, &seed, &core, &format!("{prefix}{name}"));
        }
        run_cli_nominal(
            image,
            &seed,
            &core,
            if prefix.is_empty() {
                "Different"
            } else {
                "Example.NullMain"
            },
        );
        run_cli_nominal_outcome(
            image,
            &seed,
            &core,
            &format!("{prefix}Mismatch"),
            1,
            Some("RuntimeError"),
        );
        let host = generic_method_fixture::tuple_caller(&library, prefix);
        run_cli_nominal_with_dependencies(
            &encode(&host),
            &seed,
            &core,
            "TupleHostMain",
            42,
            None,
            &[image],
            &[],
            None,
        );
    }
}

#[test]
fn cli_initialized_array_factory_executes_natively() {
    let image =
        include_bytes!("../../../tests/fixtures/cli-initialized-arrays/RavenArrayFactory.dll");
    let (_, seed, core, _) = cli_nominal_extended_fixture::context(image);
    for name in ["Main", "Bytes", "References", "Empty"] {
        run_cli_nominal(image, &seed, &core, &format!("Example.{name}"));
    }
    run_cli_nominal_outcome(image, &seed, &core, "Example.NegativeLength", 1, None);
}

#[test]
#[cfg(all(target_os = "macos", target_arch = "aarch64"))]
fn cli_static_class_selected_root_executes_natively() {
    let image = include_bytes!("../../../tests/fixtures/cli-static-roots/RavenStaticRoots.dll");
    let root_image =
        include_bytes!("../../../tests/fixtures/cli-nominal-extended/RavenObjectRoot.dll");
    let (_, seed, core, root_module, _) = cli_nominal_extended_fixture::static_root_context(image);
    run_cli_nominal_with_dependencies(
        image,
        &seed,
        &root_module,
        "Example.Main",
        42,
        None,
        &[&encode(&core)],
        &[],
        Some(root_image),
    );
}

#[test]
#[cfg(all(target_os = "macos", target_arch = "aarch64"))]
fn cli_raven_optional_arguments_execute_natively_after_import() {
    let image =
        include_bytes!("../../../tests/fixtures/cli-parameter-defaults/RavenDefaultsConsumer.dll");
    let library =
        include_bytes!("../../../tests/fixtures/cli-parameter-defaults/RavenDefaults.dll");
    let (_, seed, core, _) = cli_nominal_extended_fixture::context(library);
    for name in ["Main", "Explicit", "Nominal"] {
        run_cli_nominal_with_dependencies(
            image,
            &seed,
            &core,
            &format!("App.{name}"),
            42,
            None,
            &[library],
            &[],
            None,
        );
    }
}

#[test]
#[cfg(all(target_os = "macos", target_arch = "aarch64"))]
fn cli_out_parameters_execute_natively() {
    let image = include_bytes!("../../../tests/fixtures/cli-out/Out.dll");
    let (_, seed, core, _) = cli_nominal_extended_fixture::context(image);
    for name in ["Main", "Generic", "Boolean", "Reference"] {
        run_cli_nominal(image, &seed, &core, name);
    }
}

#[test]
#[cfg(all(target_os = "macos", target_arch = "aarch64"))]
fn cli_raven_out_parameters_execute_natively_after_import() {
    let image = include_bytes!("../../../tests/fixtures/cli-out/RavenOutConsumer.dll");
    let library = include_bytes!("../../../tests/fixtures/cli-out/RavenOut.dll");
    let (_, seed, core, _) = cli_nominal_extended_fixture::context(library);
    run_cli_nominal_with_dependencies(
        image,
        &seed,
        &core,
        "Consumer.Main",
        42,
        None,
        &[library],
        &[],
        None,
    );
    run_cli_nominal(library, &seed, &core, "Example.GenericMain");
}

#[test]
#[cfg(all(target_os = "macos", target_arch = "aarch64"))]
fn cli_array_lengths_execute_natively() {
    for (image, prefix) in [
        (
            include_bytes!("../../../tests/fixtures/cli-array-length/Lengths.dll").as_slice(),
            "",
        ),
        (
            include_bytes!("../../../tests/fixtures/cli-array-length/RavenLengths.dll").as_slice(),
            "Example.",
        ),
    ] {
        let (_, seed, core, _) = cli_nominal_extended_fixture::context(image);
        for name in ["Main", "Bytes", "References", "Jagged", "Empty"] {
            run_cli_nominal(image, &seed, &core, &format!("{prefix}{name}"));
        }
        run_cli_nominal_outcome(
            image,
            &seed,
            &core,
            &format!("{prefix}Null"),
            1,
            Some("NullReference"),
        );
    }
    let image = include_bytes!("../../../tests/fixtures/cli-array-length/LiteralNull.dll");
    let (_, seed, core, _) = cli_nominal_extended_fixture::context(image);
    run_cli_nominal_outcome(image, &seed, &core, "Main", 1, Some("NullReference"));
}

#[test]
#[cfg(all(target_os = "macos", target_arch = "aarch64"))]
fn cli_method_category_constraints_execute_natively() {
    for (image, entries) in [
        (
            include_bytes!("../../../tests/fixtures/cli-method-categories/Categories.dll")
                .as_slice(),
            vec![
                "ValueMain",
                "ReferenceMain",
                "ConstructorMain",
                "ValueConstructorMain",
            ],
        ),
        (
            include_bytes!("../../../tests/fixtures/cli-method-categories/RavenCategories.dll")
                .as_slice(),
            vec!["Example.Main", "Example.Reference", "Example.Constructor"],
        ),
    ] {
        let (_, seed, core, _) = cli_nominal_extended_fixture::context(image);
        for name in entries {
            run_cli_nominal(image, &seed, &core, name);
        }
    }
}

#[test]
#[cfg(all(target_os = "macos", target_arch = "aarch64"))]
fn cli_value_constrained_generic_boxes_execute_natively() {
    let authored = include_bytes!("../../../tests/fixtures/cli-generic-boxes/GenericBoxes.dll");
    let (_, seed, core, _) = cli_nominal_extended_fixture::context(authored);
    for name in ["Main", "Boolean", "Floating", "Scalar", "Enum"] {
        run_cli_nominal(authored, &seed, &core, name);
    }
    run_cli_nominal_outcome(authored, &seed, &core, "Mismatch", 1, None);
    let image = include_bytes!("../../../tests/fixtures/cli-generic-boxes/RavenGenericBoxes.dll");
    let root_image =
        include_bytes!("../../../tests/fixtures/cli-nominal-extended/RavenObjectRoot.dll");
    let (root_module, seed, _) = cli_nominal_extended_fixture::owned_root_context(root_image);
    for name in ["Main", "Boolean", "Floating", "Owner"] {
        run_cli_nominal_with_dependencies(
            image,
            &seed,
            &root_module,
            &format!("Example.{name}"),
            42,
            None,
            &[],
            &[],
            Some(root_image),
        );
    }
}

#[test]
#[cfg(all(target_os = "macos", target_arch = "aarch64"))]
fn cli_to_float_conversions_execute_natively() {
    for (image, names) in [
        (
            include_bytes!("../../../tests/fixtures/cli-to-float/ToFloat.dll").as_slice(),
            &[
                "Signed",
                "Wide",
                "Unsigned",
                "UnsignedWide",
                "Single",
                "Narrow",
                "Infinity",
            ][..],
        ),
        (
            include_bytes!("../../../tests/fixtures/cli-to-float/RavenToFloat.dll").as_slice(),
            &["Example.Main"][..],
        ),
    ] {
        let (_, seed, core, _) = cli_nominal_extended_fixture::context(image);
        for name in names {
            run_cli_nominal(image, &seed, &core, name);
        }
    }
}

#[test]
#[cfg(all(target_os = "macos", target_arch = "aarch64"))]
fn cli_tuple_reads_execute_natively() {
    for (image, names) in [
        (
            include_bytes!("../../../tests/fixtures/cli-tuple-read/TupleReads.dll").as_slice(),
            &["Main"][..],
        ),
        (
            include_bytes!("../../../tests/fixtures/cli-tuple-read/RavenTupleReads.dll").as_slice(),
            &["Example.Main"][..],
        ),
    ] {
        let (_, seed, core, _) = cli_nominal_extended_fixture::context(image);
        for name in names {
            run_cli_nominal(image, &seed, &core, name);
        }
    }
}

#[test]
#[cfg(all(target_os = "macos", target_arch = "aarch64"))]
fn cli_parameter_arrays_execute_natively() {
    let library_image =
        include_bytes!("../../../tests/fixtures/cli-params/RavenParameterArrays.dll");
    for (image, name, imported) in [
        (
            include_bytes!("../../../tests/fixtures/cli-params/ParameterArrays.dll").as_slice(),
            "Main",
            false,
        ),
        (
            include_bytes!("../../../tests/fixtures/cli-params/RavenIndexer.dll").as_slice(),
            "IndexerProbe.Main",
            false,
        ),
        (library_image.as_slice(), "Example.Main", false),
        (
            include_bytes!("../../../tests/fixtures/cli-params/RavenParameterArrayImport.dll")
                .as_slice(),
            "Imported.Main",
            true,
        ),
    ] {
        let (_, seed, core, _) =
            cli_nominal_extended_fixture::context(if imported { library_image } else { image });
        let dependencies: Vec<&[u8]> = if imported {
            vec![library_image]
        } else {
            vec![]
        };
        run_cli_nominal_with_dependencies(
            image,
            &seed,
            &core,
            name,
            42,
            None,
            &dependencies,
            &[],
            None,
        );
    }
}

#[test]
#[cfg(all(target_os = "macos", target_arch = "aarch64"))]
fn cli_unconstrained_generic_boxes_execute_natively() {
    let authored =
        include_bytes!("../../../tests/fixtures/cli-unconstrained-boxes/UnconstrainedBoxes.dll");
    let (_, seed, core, _) = cli_nominal_extended_fixture::context(authored);
    for name in ["Main", "Boolean", "Floating", "Scalar", "Enum"] {
        run_cli_nominal(authored, &seed, &core, name);
    }
    run_cli_nominal_outcome(authored, &seed, &core, "Mismatch", 1, None);
    let image = include_bytes!(
        "../../../tests/fixtures/cli-unconstrained-boxes/RavenUnconstrainedBoxes.dll"
    );
    let root_image =
        include_bytes!("../../../tests/fixtures/cli-nominal-extended/RavenObjectRoot.dll");
    let (root_module, seed, _) = cli_nominal_extended_fixture::owned_root_context(root_image);
    for name in ["Main", "Reference", "Null", "OwnerValue", "OwnerReference"] {
        run_cli_nominal_with_dependencies(
            image,
            &seed,
            &root_module,
            &format!("Example.{name}"),
            42,
            None,
            &[],
            &[],
            Some(root_image),
        );
    }
}

#[test]
#[cfg(all(target_os = "macos", target_arch = "aarch64"))]
fn cli_explicit_interface_methods_execute_natively() {
    for (image, names) in [
        (
            include_bytes!("../../../tests/fixtures/cli-explicit/ExplicitMethods.dll").as_slice(),
            &["Main"][..],
        ),
        (
            include_bytes!("../../../tests/fixtures/cli-explicit/RavenExplicit.dll").as_slice(),
            &["Example.Main", "Example.Other"][..],
        ),
    ] {
        let (_, seed, core, _) = cli_nominal_extended_fixture::context(image);
        for name in names {
            run_cli_nominal(image, &seed, &core, name);
        }
    }
}

#[test]
#[cfg(all(target_os = "macos", target_arch = "aarch64"))]
fn cli_bound_methods_execute_natively() {
    for (image, names) in [
        (
            include_bytes!("../../../tests/fixtures/cli-bound-methods/BoundMethods.dll").as_slice(),
            &["Generic", "Instance", "Interface", "Virtual"][..],
        ),
        (
            include_bytes!("../../../tests/fixtures/cli-bound-methods/RavenBoundMethods.dll")
                .as_slice(),
            &[
                "Example.Main",
                "Example.Generic",
                "Example.Instance",
                "Example.Interface",
                "Example.Virtual",
            ][..],
        ),
    ] {
        let (_, seed, core, _) = cli_nominal_extended_fixture::context(image);
        for name in names {
            run_cli_nominal(image, &seed, &core, name);
        }
    }
}

#[test]
#[cfg(all(target_os = "macos", target_arch = "aarch64"))]
fn cli_virtual_binding_checks_null_natively() {
    let image = include_bytes!("../../../tests/fixtures/cli-bound-methods/BoundMethods.dll");
    let (_, seed, core, _) = cli_nominal_extended_fixture::context(image);
    run_cli_nominal_outcome(image, &seed, &core, "NullBinding", 1, Some("NullReference"));
}

#[test]
#[cfg(all(target_os = "macos", target_arch = "aarch64"))]
fn cli_method_attributes_preserve_native_execution() {
    for image in [
        include_bytes!("../../../tests/fixtures/cli-method-attributes/MethodAttributes.dll")
            .as_slice(),
        include_bytes!("../../../tests/fixtures/cli-method-attributes/RavenMethodAttributes.dll")
            .as_slice(),
    ] {
        let (_, seed, core, _) = cli_nominal_extended_fixture::context(image);
        run_cli_nominal(image, &seed, &core, "Main");
    }
}

#[test]
#[cfg(all(target_os = "macos", target_arch = "aarch64"))]
fn cli_function_constraints_execute_natively() {
    for image in [
        include_bytes!("../../../tests/fixtures/cli-function-constraints/FunctionConstraints.dll")
            .as_slice(),
        include_bytes!(
            "../../../tests/fixtures/cli-function-constraints/RavenFunctionConstraints.dll"
        )
        .as_slice(),
    ] {
        let (_, seed, core, _) = cli_nominal_extended_fixture::context(image);
        run_cli_nominal(image, &seed, &core, "Main");
    }
}

#[test]
#[cfg(all(target_os = "macos", target_arch = "aarch64"))]
fn cli_constructed_value_isinst_executes_natively() {
    for (image, names) in [
        (
            include_bytes!("../../../tests/fixtures/cli-constructed-isinst/ConstructedIsinst.dll")
                .as_slice(),
            &["Main", "Null", "Mismatch"][..],
        ),
        (
            include_bytes!(
                "../../../tests/fixtures/cli-constructed-isinst/RavenConstructedIsinst.dll"
            )
            .as_slice(),
            &[
                "Example.Main",
                "Example.Null",
                "Example.Mismatch",
                "Example.Owner",
            ][..],
        ),
    ] {
        let (_, seed, core, _) = cli_nominal_extended_fixture::context(image);
        for name in names {
            run_cli_nominal(image, &seed, &core, name);
        }
    }
}

#[test]
#[cfg(all(target_os = "macos", target_arch = "aarch64"))]
fn cli_function_return_projections_execute_natively() {
    for (image, names) in [
        (
            include_bytes!("../../../tests/fixtures/cli-function-returns/FunctionReturns.dll")
                .as_slice(),
            &["Main", "Owner"][..],
        ),
        (
            include_bytes!("../../../tests/fixtures/cli-function-returns/RavenFunctionReturns.dll")
                .as_slice(),
            &["Main", "Owner", "Boolean"][..],
        ),
    ] {
        let (_, seed, core, _) = cli_nominal_extended_fixture::context(image);
        for name in names {
            run_cli_nominal(image, &seed, &core, name);
        }
    }
}

#[test]
#[cfg(all(target_os = "macos", target_arch = "aarch64"))]
fn cli_method_nominal_bounds_execute_natively() {
    for (image, names) in [
        (
            include_bytes!("../../../tests/fixtures/cli-method-bounds/MethodBounds.dll").as_slice(),
            &["Class", "Interface"][..],
        ),
        (
            include_bytes!("../../../tests/fixtures/cli-method-bounds/RavenMethodBounds.dll")
                .as_slice(),
            &["Example.Main", "Example.Interface", "Example.Value"][..],
        ),
    ] {
        let (_, seed, core, _) = cli_nominal_extended_fixture::context(image);
        for name in names {
            run_cli_nominal(image, &seed, &core, name);
        }
    }
}

#[test]
#[cfg(all(target_os = "macos", target_arch = "aarch64"))]
fn cli_array_casts_execute_natively() {
    for (image, names) in [
        (
            include_bytes!("../../../tests/fixtures/cli-array-casts/ArrayCasts.dll").as_slice(),
            &[
                "Main",
                "MainNull",
                "MainMismatch",
                "References",
                "ReferencesNull",
                "ReferencesMismatch",
                "Jagged",
                "JaggedNull",
                "JaggedMismatch",
            ][..],
        ),
        (
            include_bytes!("../../../tests/fixtures/cli-array-casts/RavenArrayCasts.dll")
                .as_slice(),
            &[
                "Example.Main",
                "Example.References",
                "Example.Jagged",
                "Example.Null",
                "Example.Mismatch",
            ][..],
        ),
    ] {
        let (_, seed, core, _) = cli_nominal_extended_fixture::context(image);
        let core = cli_nominal_extended_fixture::with_array_backing(core);
        for name in names {
            run_cli_nominal(image, &seed, &core, name);
        }
        if names[0] == "Main" {
            for name in ["MainBadCast", "ReferencesBadCast", "JaggedBadCast"] {
                run_cli_nominal_outcome(image, &seed, &core, name, 1, Some("InvalidCast"));
            }
        }
    }
}

#[test]
#[cfg(all(target_os = "macos", target_arch = "aarch64"))]
fn cli_tuple_construction_executes_natively() {
    for (image, names) in [
        (
            include_bytes!("../../../tests/fixtures/cli-tuple-construction/TupleConstruction.dll")
                .as_slice(),
            &["Main", "Nested"][..],
        ),
        (
            include_bytes!(
                "../../../tests/fixtures/cli-tuple-construction/RavenTupleConstruction.dll"
            )
            .as_slice(),
            &["Example.Main", "Example.Nested"][..],
        ),
    ] {
        let (_, seed, core, _) = cli_nominal_extended_fixture::context(image);
        for name in names {
            run_cli_nominal(image, &seed, &core, name);
        }
    }
}

#[test]
#[cfg(all(target_os = "macos", target_arch = "aarch64"))]
fn cli_generic_isinst_executes_natively() {
    for (image, names) in [
        (
            include_bytes!("../../../tests/fixtures/cli-generic-isinst/GenericIsinst.dll")
                .as_slice(),
            &["Main", "Null", "Mismatch"][..],
        ),
        (
            include_bytes!("../../../tests/fixtures/cli-generic-isinst/RavenGenericIsinst.dll")
                .as_slice(),
            &[
                "Example.Main",
                "Example.Extraction",
                "Example.Reference",
                "Example.Null",
                "Example.Mismatch",
                "Example.OwnerValue",
                "Example.OwnerReference",
            ][..],
        ),
    ] {
        let (_, seed, core, _) = cli_nominal_extended_fixture::context(image);
        let annotations = encode(&cli_nominal_extended_fixture::nullable_annotation_scope());
        for name in names {
            run_cli_nominal_with_dependencies(
                image,
                &seed,
                &core,
                name,
                42,
                None,
                &[&annotations],
                &[],
                None,
            );
        }
    }
}

#[test]
#[cfg(all(target_os = "macos", target_arch = "aarch64"))]
fn cli_nominal_type_tokens_execute_natively() {
    let image = include_bytes!("../../../tests/fixtures/cli-nominal-tokens/NominalTokens.dll");
    let (_, seed, core, _) = cli_nominal_extended_fixture::context(image);
    run_cli_nominal(image, &seed, &core, "Main");
    let image = include_bytes!("../../../tests/fixtures/cli-nominal-tokens/RavenNominalTokens.dll");
    let (_, seed, core, _) = cli_nominal_extended_fixture::context(image);
    for name in ["Main", "ClassToken", "StructToken", "ConstructedToken"] {
        run_cli_nominal(image, &seed, &core, &format!("Example.{name}"));
    }
}

#[test]
#[cfg(all(target_os = "macos", target_arch = "aarch64"))]
fn cli_projected_boxing_executes_natively() {
    for (image, prefix) in [
        (
            include_bytes!("../../../tests/fixtures/cli-projected-boxing/ProjectedBoxing.dll")
                .as_slice(),
            "",
        ),
        (
            include_bytes!("../../../tests/fixtures/cli-projected-boxing/RavenProjectedBoxing.dll")
                .as_slice(),
            "Example.",
        ),
    ] {
        let (_, seed, core, _) = cli_nominal_extended_fixture::context(image);
        for name in ["Main", "Owner", "Reference", "Null"] {
            run_cli_nominal(image, &seed, &core, &format!("{prefix}{name}"));
        }
        run_cli_nominal_outcome(
            image,
            &seed,
            &core,
            &format!("{prefix}Mismatch"),
            1,
            Some("InvalidCast"),
        );
    }
}

#[test]
#[cfg(all(target_os = "macos", target_arch = "aarch64"))]
fn cli_generic_explicit_interfaces_execute_natively() {
    for (image, prefix, names) in [
        (
            include_bytes!("../../../tests/fixtures/cli-generic-explicit/GenericExplicit.dll")
                .as_slice(),
            "",
            ["Main", "Distinct", "SharedMain"],
        ),
        (
            include_bytes!("../../../tests/fixtures/cli-generic-explicit/RavenGenericExplicit.dll")
                .as_slice(),
            "Example.",
            ["Main", "Distinct", "Boolean"],
        ),
    ] {
        let (_, seed, core, _) = cli_nominal_extended_fixture::context(image);
        for name in names {
            run_cli_nominal(image, &seed, &core, &format!("{prefix}{name}"));
        }
    }
}

#[test]
#[cfg(all(target_os = "macos", target_arch = "aarch64"))]
fn cli_local_enum_foundation_executes_natively() {
    for (image, namespace) in [
        (
            include_bytes!("../../../tests/fixtures/cli-enum-foundation/EnumFoundation.dll")
                .as_slice(),
            "",
        ),
        (
            include_bytes!("../../../tests/fixtures/cli-enum-foundation/RavenEnumFoundation.dll")
                .as_slice(),
            "Example",
        ),
    ] {
        let (root, seed, _) = cli_nominal_extended_fixture::owned_root_context(image);
        let host = encode(&cli_nominal_extended_fixture::owned_root_consumer(
            &root, namespace,
        ));
        run_cli_nominal_with_dependencies(
            &host,
            &seed,
            &root,
            "Main",
            42,
            None,
            &[],
            &[],
            Some(image),
        );
    }
}

#[test]
#[cfg(all(target_os = "macos", target_arch = "aarch64"))]
fn cli_method_scoped_constructed_owner_executes_natively() {
    for (image, prefix) in [
        (
            include_bytes!("../../../tests/fixtures/cli-method-scoped-owner/MethodScopedOwner.dll")
                .as_slice(),
            "",
        ),
        (
            include_bytes!(
                "../../../tests/fixtures/cli-method-scoped-owner/RavenMethodScopedOwner.dll"
            )
            .as_slice(),
            "Example.",
        ),
    ] {
        let (_, seed, core, _) = cli_nominal_extended_fixture::context(image);
        run_cli_nominal(image, &seed, &core, &format!("{prefix}Main"));
    }
}

#[test]
#[cfg(all(target_os = "macos", target_arch = "aarch64"))]
fn cli_source_owned_object_boxing_executes_natively() {
    for (image, namespace) in [
        (
            include_bytes!("../../../tests/fixtures/cli-owned-boxes/OwnedBoxes.dll").as_slice(),
            "",
        ),
        (
            include_bytes!("../../../tests/fixtures/cli-owned-boxes/RavenOwnedBoxes.dll")
                .as_slice(),
            "Example",
        ),
    ] {
        let (root, seed, _) = cli_nominal_extended_fixture::owned_root_context(image);
        let host = encode(&cli_nominal_extended_fixture::owned_root_consumer(
            &root, namespace,
        ));
        run_cli_nominal_with_dependencies(
            &host,
            &seed,
            &root,
            "Main",
            42,
            None,
            &[],
            &[],
            Some(image),
        );
    }
}

#[test]
#[cfg(all(target_os = "macos", target_arch = "aarch64"))]
fn cli_implicit_owned_core_bases_execute_natively() {
    for (image, namespace) in [
        (
            include_bytes!("../../../tests/fixtures/cli-owned-bases/OwnedBases.dll").as_slice(),
            "",
        ),
        (
            include_bytes!("../../../tests/fixtures/cli-owned-bases/RavenOwnedBases.dll")
                .as_slice(),
            "Example",
        ),
    ] {
        let (root, seed, _) = cli_nominal_extended_fixture::owned_root_context(image);
        let host = encode(&cli_nominal_extended_fixture::owned_root_consumer(
            &root, namespace,
        ));
        run_cli_nominal_with_dependencies(
            &host,
            &seed,
            &root,
            "Main",
            42,
            None,
            &[],
            &[],
            Some(image),
        );
    }
}

#[test]
#[cfg(all(target_os = "macos", target_arch = "aarch64"))]
fn cli_owned_string_casts_execute_natively() {
    for (image, namespace) in [
        (
            include_bytes!("../../../tests/fixtures/cli-owned-strings/OwnedStrings.dll").as_slice(),
            "",
        ),
        (
            include_bytes!("../../../tests/fixtures/cli-owned-strings/RavenOwnedStrings.dll")
                .as_slice(),
            "Example",
        ),
    ] {
        let (root, seed, _) = cli_nominal_extended_fixture::owned_root_context(image);
        for name in ["RootValue", "Null", "NoMatch", "Mismatch"] {
            let mut host = cli_nominal_extended_fixture::owned_root_consumer(&root, namespace);
            let neoclr::metadata::Instruction::Call(call) = &mut host.functions[0].body[0] else {
                panic!("missing fixture call")
            };
            call.name = if namespace.is_empty() {
                name.into()
            } else {
                format!("{namespace}.{name}")
            };
            let failure = name == "Mismatch";
            run_cli_nominal_with_dependencies(
                &encode(&host),
                &seed,
                &root,
                "Main",
                if failure { 1 } else { 42 },
                failure.then_some("InvalidCast"),
                &[],
                &[],
                Some(image),
            );
        }
    }
}

#[test]
#[cfg(all(target_os = "macos", target_arch = "aarch64"))]
fn cli_array_constructed_members_execute_natively() {
    let image = include_bytes!("../../../tests/fixtures/cli-array-members/ArrayMembers.dll");
    let (_, seed, core, _) = cli_nominal_extended_fixture::context(image);
    run_cli_nominal(image, &seed, &core, "Main");

    let image = include_bytes!("../../../tests/fixtures/cli-array-members/RavenArrayMembers.dll");
    let (root, seed, _) = cli_nominal_extended_fixture::owned_root_context(image);
    let host = encode(&cli_nominal_extended_fixture::owned_root_consumer(
        &root, "System",
    ));
    run_cli_nominal_with_dependencies(&host, &seed, &root, "Main", 42, None, &[], &[], Some(image));
}

#[path = "../../../tests/support/cli_pointer_equality.rs"]
mod pointer_equality_fixture;

#[test]
#[cfg(all(target_os = "macos", target_arch = "aarch64"))]
fn cli_pointer_equality_executes_natively() {
    for (image, prefix) in [
        (
            include_bytes!("../../../tests/fixtures/cli-pointers/Pointers.dll").as_slice(),
            "",
        ),
        (
            include_bytes!("../../../tests/fixtures/cli-pointers/RavenPointers.dll").as_slice(),
            "Example.",
        ),
    ] {
        let (library, seed, core, _) = cli_nominal_extended_fixture::context(image);
        for name in ["Equal", "BranchEqual", "BranchNotEqual"] {
            let host = encode(&pointer_equality_fixture::caller(&library, prefix, name));
            run_cli_nominal_with_dependencies(
                &host,
                &seed,
                &core,
                "PointerHostMain",
                42,
                None,
                &[image],
                &[],
                None,
            );
        }
    }
}

#[test]
#[cfg(all(target_os = "macos", target_arch = "aarch64"))]
fn imported_generic_signature_forwarding_executes_natively() {
    let provider =
        include_bytes!("../../../tests/fixtures/cli-imported-generics/GenericProvider.dll")
            .as_slice();
    let (_, seed, core, _) = cli_nominal_extended_fixture::context(provider);
    for (consumer, entry) in [
        (
            include_bytes!("../../../tests/fixtures/cli-imported-generics/GenericForward.dll")
                .as_slice(),
            "Main",
        ),
        (
            include_bytes!("../../../tests/fixtures/cli-imported-generics/RavenGenericForward.dll")
                .as_slice(),
            "GenericConsumer.Main",
        ),
    ] {
        run_cli_nominal_with_dependencies(
            consumer,
            &seed,
            &core,
            entry,
            42,
            None,
            &[provider],
            &[],
            None,
        );
    }
}

#[test]
#[cfg(all(target_os = "macos", target_arch = "aarch64"))]
fn initialized_reference_local_after_null_branch_executes_natively() {
    let image = cli_null_flows_fixture::reference_local_image(true);
    extended_reference_host(cli_null_flows_fixture::raw_host(false, true), &[&image]);
}

#[test]
#[cfg(all(target_os = "macos", target_arch = "aarch64"))]
fn imported_constructed_methods_execute_natively() {
    let provider =
        include_bytes!("../../../tests/fixtures/cli-imported-methods/ConstructedProvider.dll")
            .as_slice();
    let (_, seed, core, _) = cli_nominal_extended_fixture::context(provider);
    for (consumer, prefix) in [
        (
            include_bytes!("../../../tests/fixtures/cli-imported-methods/ConstructedConsumer.dll")
                .as_slice(),
            "",
        ),
        (
            include_bytes!(
                "../../../tests/fixtures/cli-imported-methods/RavenConstructedConsumer.dll"
            )
            .as_slice(),
            "ImportedMethods.",
        ),
    ] {
        for entry in ["Main", "InstanceMain"] {
            run_cli_nominal_with_dependencies(
                consumer,
                &seed,
                &core,
                &format!("{prefix}{entry}"),
                42,
                None,
                &[provider],
                &[],
                None,
            );
        }
    }
}

#[test]
#[cfg(all(target_os = "macos", target_arch = "aarch64"))]
fn imported_nominal_field_storage_executes_natively() {
    let provider =
        include_bytes!("../../../tests/fixtures/cli-imported-generics/GenericProvider.dll")
            .as_slice();
    let consumer =
        include_bytes!("../../../tests/fixtures/cli-imported-storage/ImportedStorage.dll")
            .as_slice();
    let (_, seed, core, _) = cli_nominal_extended_fixture::context(provider);
    run_cli_nominal_with_dependencies(
        consumer,
        &seed,
        &core,
        "Main",
        42,
        None,
        &[provider],
        &[],
        None,
    );
}

#[test]
#[cfg(all(target_os = "macos", target_arch = "aarch64"))]
fn imported_field_members_execute_natively() {
    let provider =
        include_bytes!("../../../tests/fixtures/cli-imported-fields/FieldProvider.dll").as_slice();
    for (consumer, entry) in [
        (
            include_bytes!("../../../tests/fixtures/cli-imported-fields/FieldConsumer.dll")
                .as_slice(),
            "Main",
        ),
        (
            include_bytes!("../../../tests/fixtures/cli-imported-fields/RavenFieldConsumer.dll")
                .as_slice(),
            "ImportedFields.Main",
        ),
    ] {
        let (_, seed, core, _) = cli_nominal_extended_fixture::context(provider);
        run_cli_nominal_with_dependencies(
            consumer,
            &seed,
            &core,
            entry,
            42,
            None,
            &[provider],
            &[],
            None,
        );
    }
}

#[test]
#[cfg(all(target_os = "macos", target_arch = "aarch64"))]
fn imported_value_field_reads_execute_natively() {
    let provider =
        include_bytes!("../../../tests/fixtures/cli-imported-value-fields/ValueFieldProvider.dll")
            .as_slice();
    for (consumer, entries) in [
        (
            include_bytes!(
                "../../../tests/fixtures/cli-imported-value-fields/ValueFieldConsumer.dll"
            )
            .as_slice(),
            &[
                "Main",
                "Addressed",
                "Generic",
                "ReadMethod",
                "Construct",
                "GenericConstructAndRead",
            ][..],
        ),
        (
            include_bytes!(
                "../../../tests/fixtures/cli-imported-value-fields/RavenValueFieldConsumer.dll"
            )
            .as_slice(),
            &[
                "ImportedValueFields.Main",
                "ImportedValueFields.Generic",
                "ImportedValueFields.ReadMethod",
                "ImportedValueFields.Construct",
                "ImportedValueFields.GenericConstructAndRead",
            ][..],
        ),
    ] {
        let (_, seed, core, _) = cli_nominal_extended_fixture::context(provider);
        for entry in entries {
            run_cli_nominal_with_dependencies(
                consumer,
                &seed,
                &core,
                entry,
                42,
                None,
                &[provider],
                &[],
                None,
            );
        }
    }
}

#[test]
#[cfg(all(target_os = "macos", target_arch = "aarch64"))]
fn imported_nongeneric_constructors_execute_natively() {
    let provider =
        include_bytes!("../../../tests/fixtures/cli-imported-constructors/ConstructorProvider.dll")
            .as_slice();
    for (consumer, entry) in [
        (
            include_bytes!(
                "../../../tests/fixtures/cli-imported-constructors/ConstructorConsumer.dll"
            )
            .as_slice(),
            "Main",
        ),
        (
            include_bytes!(
                "../../../tests/fixtures/cli-imported-constructors/RavenConstructorConsumer.dll"
            )
            .as_slice(),
            "ImportedConstructors.Main",
        ),
    ] {
        let (_, seed, core, _) = cli_nominal_extended_fixture::context(provider);
        run_cli_nominal_with_dependencies(
            consumer,
            &seed,
            &core,
            entry,
            42,
            None,
            &[provider],
            &[],
            None,
        );
    }
}

#[test]
#[cfg(all(target_os = "macos", target_arch = "aarch64"))]
fn raven_constructor_local_initialization_executes_natively() {
    let app =
        include_bytes!("../../../tests/fixtures/cli-constructor-locals/RavenConstructorLocals.dll")
            .as_slice();
    let (_, seed, core, _) = cli_nominal_extended_fixture::context(app);
    run_cli_nominal_with_dependencies(
        app,
        &seed,
        &core,
        "ConstructorLocals.Main",
        42,
        None,
        &[],
        &[],
        None,
    );
}

#[test]
fn selected_core_verification_does_not_reload_bundled_definitions() {
    let (seed, modules) = runtime_context_fixture_with_value_name("System.Optional.None");
    let program = neoclr::LoadedProgram::with_modules_and_object_root(
        &modules[0],
        &seed,
        &modules[1..],
        modules[1].types[0].definition.as_ref().unwrap(),
    )
    .unwrap();
    program.verify().unwrap();
    let dir = Temp::new();
    let result = invoke_context(&dir, &seed, &modules, 0, false);
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    #[cfg(all(target_os = "macos", target_arch = "aarch64"))]
    native(&dir, 42);
}

#[test]
#[cfg(all(target_os = "macos", target_arch = "aarch64"))]
fn imported_interface_dispatch_and_null_execute_natively() {
    let provider =
        include_bytes!("../../../tests/fixtures/cli-imported-interfaces/InterfaceProvider.dll")
            .as_slice();
    for (consumer, entry, expected, fault) in [
        (
            include_bytes!("../../../tests/fixtures/cli-imported-interfaces/InterfaceConsumer.dll")
                .as_slice(),
            "GenericMain",
            42,
            None,
        ),
        (
            include_bytes!("../../../tests/fixtures/cli-imported-interfaces/InterfaceConsumer.dll")
                .as_slice(),
            "GenericNull",
            1,
            Some("NullReference"),
        ),
        (
            include_bytes!(
                "../../../tests/fixtures/cli-imported-interfaces/RavenInterfaceConsumer.dll"
            )
            .as_slice(),
            "ImportedInterfaces.Generic",
            42,
            None,
        ),
        (
            include_bytes!("../../../tests/fixtures/cli-imported-interfaces/InterfaceConsumer.dll")
                .as_slice(),
            "ClassMain",
            42,
            None,
        ),
        (
            include_bytes!("../../../tests/fixtures/cli-imported-interfaces/InterfaceConsumer.dll")
                .as_slice(),
            "Main",
            42,
            None,
        ),
        (
            include_bytes!("../../../tests/fixtures/cli-imported-interfaces/InterfaceConsumer.dll")
                .as_slice(),
            "Null",
            1,
            Some("NullReference"),
        ),
        (
            include_bytes!(
                "../../../tests/fixtures/cli-imported-interfaces/RavenInterfaceConsumer.dll"
            )
            .as_slice(),
            "ImportedInterfaces.Main",
            42,
            None,
        ),
    ] {
        let (_, seed, core, _) = cli_nominal_extended_fixture::context(provider);
        run_cli_nominal_with_dependencies(
            consumer,
            &seed,
            &core,
            entry,
            expected,
            fault,
            &[provider],
            &[],
            None,
        );
    }
}

#[test]
#[cfg(all(target_os = "macos", target_arch = "aarch64"))]
fn imported_interface_relationships_execute_natively() {
    let provider = include_bytes!(
        "../../../tests/fixtures/cli-imported-interface-edges/InterfaceEdgeProvider.dll"
    )
    .as_slice();
    for (consumer, entries) in [
        (
            include_bytes!("../../../tests/fixtures/cli-imported-interface-edges/InterfaceEdgeConsumer.dll").as_slice(),
            &[
                "DirectMain", "InheritedMain", "DirectTest", "InheritedTest",
                "GenericDirectMain", "GenericInheritedMain", "GenericDirectTest", "GenericInheritedTest",
            ][..],
        ),
        (
            include_bytes!("../../../tests/fixtures/cli-imported-interface-edges/RavenInterfaceEdgeConsumer.dll").as_slice(),
            &[
                "ImportedInterfaceEdges.Main", "ImportedInterfaceEdges.Inherited",
                "ImportedInterfaceEdges.Generic", "ImportedInterfaceEdges.GenericInherited",
            ][..],
        ),
    ] {
        // The interface-only provider has no core dependency; the class fixture does.
        let (_, seed, core, _) = cli_nominal_extended_fixture::context(include_bytes!(
            "../../../tests/fixtures/cli-imported-interface-edges/NotInterfaceProvider.dll"
        ));
        for entry in entries {
            run_cli_nominal_with_dependencies(
                consumer, &seed, &core, entry, 42, None, &[provider], &[], None,
            );
        }
        if entries[0] == "DirectMain" {
            for (entry, fault) in [
                ("BadCast", "InvalidCast"),
                ("GenericBadCast", "InvalidCast"),
                ("GenericNullCast", "NullReference"),
                ("GenericMissingTest", "NullReference"),
                ("NullCast", "NullReference"),
                ("MissingTest", "NullReference"),
            ] {
                run_cli_nominal_with_dependencies(
                    consumer, &seed, &core, entry, 1, Some(fault), &[provider], &[], None,
                );
            }
        }
    }
}

#[test]
#[cfg(all(target_os = "macos", target_arch = "aarch64"))]
fn imported_nested_types_execute_natively() {
    let provider =
        include_bytes!("../../../tests/fixtures/cli-imported-nested/NestedProvider.dll").as_slice();
    let (_, seed, core, _) = cli_nominal_extended_fixture::context(provider);
    for (consumer, entries) in [
        (
            include_bytes!("../../../tests/fixtures/cli-imported-nested/NestedConsumer.dll")
                .as_slice(),
            &[
                "Main",
                "MainGenericOuter",
                "Plain",
                "PlainGenericOuter",
                "Field",
                "FieldGenericOuter",
            ][..],
        ),
        (
            include_bytes!("../../../tests/fixtures/cli-imported-nested/RavenNestedConsumer.dll")
                .as_slice(),
            &[
                "ImportedNested.Main",
                "ImportedNested.Plain",
                "ImportedNested.Field",
            ][..],
        ),
    ] {
        for entry in entries {
            run_cli_nominal_with_dependencies(
                consumer,
                &seed,
                &core,
                entry,
                42,
                None,
                &[provider],
                &[],
                None,
            );
        }
    }
}

#[test]
#[cfg(all(target_os = "macos", target_arch = "aarch64"))]
fn imported_runtime_type_handles_execute_natively() {
    let provider =
        include_bytes!("../../../tests/fixtures/cli-type-handle/TypeHandleBinding.dll").as_slice();
    let consumer =
        include_bytes!("../../../tests/fixtures/cli-type-handle/ImportedTypeHandles.dll")
            .as_slice();
    let (_, seed, core, _) = cli_nominal_extended_fixture::context(provider);
    run_cli_nominal_with_dependencies(
        consumer,
        &seed,
        &core,
        "ImportedMain",
        42,
        None,
        &[provider],
        &[],
        None,
    );
}

#[test]
#[cfg(all(target_os = "macos", target_arch = "aarch64"))]
fn ordinary_parameter_attributes_execute_natively() {
    let provider = include_bytes!(
        "../../../tests/fixtures/cli-parameter-attributes/ParameterAttributeProvider.dll"
    )
    .as_slice();
    let consumer = include_bytes!(
        "../../../tests/fixtures/cli-parameter-attributes/ParameterAttributeConsumer.dll"
    )
    .as_slice();
    let (_, seed, core, _) = cli_nominal_extended_fixture::context(provider);
    run_cli_nominal_with_dependencies(
        consumer,
        &seed,
        &core,
        "Main",
        42,
        None,
        &[provider],
        &[],
        None,
    );
}

#[test]
#[cfg(all(target_os = "macos", target_arch = "aarch64"))]
fn generic_virtual_methodspec_executes_natively() {
    let image = include_bytes!("../../../tests/fixtures/cli-generic-virtual/GenericVirtual.dll");
    let (_, seed, core, _) = cli_nominal_extended_fixture::context(image);
    for name in ["Main", "Direct"] {
        run_cli_nominal(image, &seed, &core, name);
    }
    run_cli_nominal_outcome(image, &seed, &core, "Null", 1, Some("NullReference"));
}

#[test]
#[cfg(all(target_os = "macos", target_arch = "aarch64"))]
fn imported_generic_global_calls_execute_natively() {
    let provider = include_bytes!(
        "../../../tests/fixtures/cli-imported-generic-calls/GenericCallProvider.dll"
    )
    .as_slice();
    for (consumer, entries) in [
        (
            include_bytes!(
                "../../../tests/fixtures/cli-imported-generic-calls/GenericCallConsumer.dll"
            )
            .as_slice(),
            &["Main", "Direct"][..],
        ),
        (
            include_bytes!(
                "../../../tests/fixtures/cli-imported-generic-calls/RavenGenericCalls.dll"
            )
            .as_slice(),
            &["ImportedGenericCalls.Main"][..],
        ),
    ] {
        let (_, seed, core, _) = cli_nominal_extended_fixture::context(provider);
        for name in entries {
            run_cli_nominal_with_dependencies(
                consumer,
                &seed,
                &core,
                name,
                42,
                None,
                &[provider],
                &[],
                None,
            );
        }
    }
}

#[test]
#[cfg(all(target_os = "macos", target_arch = "aarch64"))]
fn imported_generic_interface_calls_execute_natively() {
    let provider = include_bytes!(
        "../../../tests/fixtures/cli-imported-generic-interface/GenericInterfaceProvider.dll"
    )
    .as_slice();
    for (consumer, entries) in [
        (include_bytes!("../../../tests/fixtures/cli-imported-generic-interface/GenericInterfaceConsumer.dll").as_slice(), &["Main", "Direct"][..]),
        (include_bytes!("../../../tests/fixtures/cli-imported-generic-interface/RavenGenericInterface.dll").as_slice(), &["ImportedGenericInterface.Main"][..]),
    ] {
        let (_, seed, core, _) = cli_nominal_extended_fixture::context(provider);
        if entries.contains(&"Direct") {
            run_cli_nominal_with_dependencies(consumer, &seed, &core, "Null", 1, Some("NullReference"), &[provider], &[], None);
        }
        for name in entries {
            run_cli_nominal_with_dependencies(consumer, &seed, &core, name, 42, None, &[provider], &[], None);
        }
    }
}

#[test]
#[cfg(all(target_os = "macos", target_arch = "aarch64"))]
fn imported_generic_class_calls_execute_natively() {
    let provider = include_bytes!(
        "../../../tests/fixtures/cli-imported-generic-class/GenericClassProvider.dll"
    )
    .as_slice();
    for (consumer, entries) in [
        (
            include_bytes!(
                "../../../tests/fixtures/cli-imported-generic-class/GenericClassConsumer.dll"
            )
            .as_slice(),
            &["Main", "Direct", "Static", "DirectCall", "Final"][..],
        ),
        (
            include_bytes!(
                "../../../tests/fixtures/cli-imported-generic-class/RavenGenericClass.dll"
            )
            .as_slice(),
            &["ImportedGenericClass.Main"][..],
        ),
    ] {
        let (_, seed, core, _) = cli_nominal_extended_fixture::context(provider);
        if entries.contains(&"Direct") {
            run_cli_nominal_with_dependencies(
                consumer,
                &seed,
                &core,
                "Null",
                1,
                Some("NullReference"),
                &[provider],
                &[],
                None,
            );
        }
        for name in entries {
            run_cli_nominal_with_dependencies(
                consumer,
                &seed,
                &core,
                name,
                42,
                None,
                &[provider],
                &[],
                None,
            );
        }
    }
}

#[test]
#[cfg(all(target_os = "macos", target_arch = "aarch64"))]
fn constructed_generic_method_scopes_execute_natively() {
    let provider = include_bytes!(
        "../../../tests/fixtures/cli-constructed-generic-methods/ConstructedMethodProvider.dll"
    )
    .as_slice();
    for (consumer, entries) in [
        (include_bytes!("../../../tests/fixtures/cli-constructed-generic-methods/ConstructedMethodConsumer.dll").as_slice(), &["Pick", "Choose", "Echo", "Local"][..]),
        (include_bytes!("../../../tests/fixtures/cli-constructed-generic-methods/RavenConstructedMethods.dll").as_slice(), &["ConstructedGenericMethods.Main"][..]),
    ] {
        let (_, seed, core, _) = cli_nominal_extended_fixture::context(provider);
        for name in entries {
            run_cli_nominal_with_dependencies(consumer, &seed, &core, name, 42, None, &[provider], &[], None);
        }
    }
}

#[test]
#[cfg(all(target_os = "macos", target_arch = "aarch64"))]
fn constructed_generic_interface_dispatch_execute_natively() {
    let provider = include_bytes!("../../../tests/fixtures/cli-constructed-generic-interfaces/ConstructedInterfaceProvider.dll").as_slice();
    for (consumer, entries) in [
        (include_bytes!("../../../tests/fixtures/cli-constructed-generic-interfaces/ConstructedInterfaceConsumer.dll").as_slice(), &["Pick", "Choose", "Local"][..]),
        (include_bytes!("../../../tests/fixtures/cli-constructed-generic-interfaces/RavenConstructedInterfaces.dll").as_slice(), &["ConstructedGenericInterfaces.Main"][..]),
    ] {
        let (_, seed, core, _) = cli_nominal_extended_fixture::context(provider);
        if entries.contains(&"Local") {
            run_cli_nominal_with_dependencies(consumer, &seed, &core, "Null", 1, Some("NullReference"), &[provider], &[], None);
        }
        for name in entries {
            run_cli_nominal_with_dependencies(consumer, &seed, &core, name, 42, None, &[provider], &[], None);
        }
    }
}

#[test]
#[cfg(all(target_os = "macos", target_arch = "aarch64"))]
fn imported_generic_value_receivers_execute_natively() {
    let provider = include_bytes!(
        "../../../tests/fixtures/cli-generic-value-receivers/GenericValueProvider.dll"
    )
    .as_slice();
    for (consumer, entries) in [
        (
            include_bytes!(
                "../../../tests/fixtures/cli-generic-value-receivers/GenericValueConsumer.dll"
            )
            .as_slice(),
            &["Main", "Generic"][..],
        ),
        (
            include_bytes!(
                "../../../tests/fixtures/cli-generic-value-receivers/RavenGenericValues.dll"
            )
            .as_slice(),
            &["GenericValueReceivers.Main"][..],
        ),
    ] {
        let (_, seed, core, _) = cli_nominal_extended_fixture::context(provider);
        for name in entries {
            run_cli_nominal_with_dependencies(
                consumer,
                &seed,
                &core,
                name,
                42,
                None,
                &[provider],
                &[],
                None,
            );
        }
    }
}

#[test]
#[cfg(all(target_os = "macos", target_arch = "aarch64"))]
fn imported_constructed_type_tokens_execute_natively() {
    let provider = include_bytes!(
        "../../../tests/fixtures/cli-imported-constructed-tokens/ConstructedTokenProvider.dll"
    )
    .as_slice();
    let consumer = include_bytes!(
        "../../../tests/fixtures/cli-imported-constructed-tokens/ConstructedTokenConsumer.dll"
    )
    .as_slice();
    let (_, seed, core, _) = cli_nominal_extended_fixture::context(provider);
    run_cli_nominal_with_dependencies(
        consumer,
        &seed,
        &core,
        "Main",
        42,
        None,
        &[provider],
        &[],
        None,
    );
}

#[test]
#[cfg(all(target_os = "macos", target_arch = "aarch64"))]
fn imported_constructed_value_isinst_executes_natively() {
    let provider = include_bytes!(
        "../../../tests/fixtures/cli-imported-constructed-isinst/ConstructedIsinstProvider.dll"
    )
    .as_slice();
    for (consumer, entries) in [
        (include_bytes!("../../../tests/fixtures/cli-imported-constructed-isinst/ImportedConstructedIsinst.dll").as_slice(), &["Main", "Null", "Mismatch"][..]),
        (include_bytes!("../../../tests/fixtures/cli-imported-constructed-isinst/RavenImportedIsinst.dll").as_slice(), &["ImportedConstructedIsinst.Main", "ImportedConstructedIsinst.Null", "ImportedConstructedIsinst.Mismatch"][..]),
    ] {
        let (_, seed, core, _) = cli_nominal_extended_fixture::context(provider);
        for name in entries {
            run_cli_nominal_with_dependencies(consumer, &seed, &core, name, 42, None, &[provider], &[], None);
        }
    }
}

#[test]
#[cfg(all(target_os = "macos", target_arch = "aarch64"))]
fn ordinary_return_attributes_execute_natively() {
    let provider =
        include_bytes!("../../../tests/fixtures/cli-return-attributes/ReturnAttributeProvider.dll")
            .as_slice();
    let consumer =
        include_bytes!("../../../tests/fixtures/cli-return-attributes/ReturnAttributeConsumer.dll")
            .as_slice();
    let (_, seed, core, _) = cli_nominal_extended_fixture::context(provider);
    run_cli_nominal_with_dependencies(
        consumer,
        &seed,
        &core,
        "Main",
        42,
        None,
        &[provider],
        &[],
        None,
    );
}

#[test]
#[cfg(all(target_os = "macos", target_arch = "aarch64"))]
fn ordinary_field_attributes_execute_natively() {
    let provider =
        include_bytes!("../../../tests/fixtures/cli-field-attributes/FieldAttributeProvider.dll")
            .as_slice();
    let consumer =
        include_bytes!("../../../tests/fixtures/cli-field-attributes/FieldAttributeConsumer.dll")
            .as_slice();
    let (_, seed, core, _) = cli_nominal_extended_fixture::context(provider);
    run_cli_nominal_with_dependencies(
        consumer,
        &seed,
        &core,
        "Main",
        42,
        None,
        &[provider],
        &[],
        None,
    );
}

#[test]
#[cfg(all(target_os = "macos", target_arch = "aarch64"))]
fn ordinary_property_attributes_execute_natively() {
    let provider = include_bytes!(
        "../../../tests/fixtures/cli-property-attributes/PropertyAttributeProvider.dll"
    )
    .as_slice();
    let consumer = include_bytes!(
        "../../../tests/fixtures/cli-property-attributes/PropertyAttributeConsumer.dll"
    )
    .as_slice();
    let (_, seed, core, _) = cli_nominal_extended_fixture::context(provider);
    run_cli_nominal_with_dependencies(
        consumer,
        &seed,
        &core,
        "Main",
        42,
        None,
        &[provider],
        &[],
        None,
    );
}

#[test]
#[cfg(all(target_os = "macos", target_arch = "aarch64"))]
fn generic_parameter_attributes_execute_natively() {
    let provider = include_bytes!("../../../tests/fixtures/cli-generic-parameter-attributes/GenericParameterAttributeProvider.dll").as_slice();
    let consumer = include_bytes!("../../../tests/fixtures/cli-generic-parameter-attributes/GenericParameterAttributeConsumer.dll").as_slice();
    let (_, seed, core, _) = cli_nominal_extended_fixture::context(provider);
    run_cli_nominal_with_dependencies(
        consumer,
        &seed,
        &core,
        "Main",
        42,
        None,
        &[provider],
        &[],
        None,
    );
}

#[test]
#[cfg(all(target_os = "macos", target_arch = "aarch64"))]
fn type_valued_attributes_execute_natively() {
    let provider =
        include_bytes!("../../../tests/fixtures/cli-type-values/TypeValueProvider.dll").as_slice();
    let consumer =
        include_bytes!("../../../tests/fixtures/cli-type-values/TypeValueConsumer.dll").as_slice();
    let (_, seed, core, _) = cli_nominal_extended_fixture::context(provider);
    run_cli_nominal_with_dependencies(
        consumer,
        &seed,
        &core,
        "Main",
        42,
        None,
        &[provider],
        &[],
        None,
    );
}

#[test]
#[cfg(all(target_os = "macos", target_arch = "aarch64"))]
fn imported_reference_upcasts_execute_natively() {
    let provider =
        include_bytes!("../../../tests/fixtures/cli-reference-upcasts/Provider.dll").as_slice();
    let consumer =
        include_bytes!("../../../tests/fixtures/cli-reference-upcasts/Consumer.dll").as_slice();
    let (_, seed, core, _) = cli_nominal_extended_fixture::context(provider);
    run_cli_nominal_with_dependencies(
        consumer,
        &seed,
        &core,
        "Main",
        42,
        None,
        &[provider],
        &[],
        None,
    );
}

#[test]
#[cfg(all(target_os = "macos", target_arch = "aarch64"))]
fn structural_attribute_constants_execute_natively() {
    let image =
        include_bytes!("../../../tests/fixtures/cli-structural-attributes/Consumer.dll").as_slice();
    let (_, seed, core, _) = cli_nominal_extended_fixture::context(image);
    run_cli_nominal_with_dependencies(image, &seed, &core, "Main", 42, None, &[], &[], None);
}

#[test]
#[cfg(all(target_os = "macos", target_arch = "aarch64"))]
fn dependent_method_signatures_execute_natively() {
    let image =
        include_bytes!("../../../tests/fixtures/cli-dependent-signatures/Consumer.dll").as_slice();
    let (_, seed, core, _) = cli_nominal_extended_fixture::context(image);
    run_cli_nominal_with_dependencies(image, &seed, &core, "Main", 42, None, &[], &[], None);
}

#[test]
#[cfg(all(target_os = "macos", target_arch = "aarch64"))]
fn imported_unit_binding_executes_natively() {
    let provider =
        include_bytes!("../../../tests/fixtures/cli-unit-binding/UnitBinding.dll").as_slice();
    let consumer =
        include_bytes!("../../../tests/fixtures/cli-unit-binding/ImportedUnit.dll").as_slice();
    let (_, seed, core, _) = cli_nominal_extended_fixture::context(provider);
    run_cli_nominal_with_dependencies(
        consumer,
        &seed,
        &core,
        "ImportedMain",
        42,
        None,
        &[provider],
        &[],
        None,
    );
}

#[test]
#[cfg(all(target_os = "macos", target_arch = "aarch64"))]
fn internal_owners_execute_natively() {
    let provider =
        include_bytes!("../../../tests/fixtures/cli-internal-owners/InternalProvider.dll")
            .as_slice();
    let consumer =
        include_bytes!("../../../tests/fixtures/cli-internal-owners/InternalConsumer.dll")
            .as_slice();
    let (_, seed, core, _) = cli_nominal_extended_fixture::context(provider);
    run_cli_nominal_with_dependencies(
        consumer,
        &seed,
        &core,
        "Main",
        42,
        None,
        &[provider],
        &[],
        None,
    );
}

#[test]
#[cfg(all(target_os = "macos", target_arch = "aarch64"))]
fn unit_boxes_execute_natively() {
    let image = include_bytes!("../../../tests/fixtures/cli-unit-boxes/UnitBoxes.dll");
    let (_, seed, core, _) = cli_nominal_extended_fixture::context(image);
    run_cli_nominal(image, &seed, &core, "Main");
    run_cli_nominal(image, &seed, &core, "Identity");
    run_cli_nominal_outcome(image, &seed, &core, "Mismatch", 1, Some("InvalidCast"));
    run_cli_nominal_outcome(image, &seed, &core, "Null", 1, Some("NullReference"));
}

#[test]
#[cfg(all(target_os = "macos", target_arch = "aarch64"))]
fn dependent_arities_execute_natively() {
    let image = include_bytes!("../../../tests/fixtures/cli-dependent-arities/Arities.dll");
    let (_, seed, core, _) = cli_nominal_extended_fixture::context(image);
    for name in ["Arity0", "Arity2"] {
        run_cli_nominal(image, &seed, &core, name);
    }
}

#[test]
#[cfg(all(target_os = "macos", target_arch = "aarch64"))]
fn imported_init_setters_execute_natively() {
    let provider =
        include_bytes!("../../../tests/fixtures/cli-imported-init/Provider.dll").as_slice();
    let consumer =
        include_bytes!("../../../tests/fixtures/cli-imported-init/Consumer.dll").as_slice();
    let (_, seed, core, _) = cli_nominal_extended_fixture::context(provider);
    for name in ["PlainMain", "GenericMain"] {
        run_cli_nominal_with_dependencies(
            consumer,
            &seed,
            &core,
            name,
            42,
            None,
            &[provider],
            &[],
            None,
        );
    }
}

#[test]
#[cfg(all(target_os = "macos", target_arch = "aarch64"))]
fn symbol_authored_init_setters_execute_natively() {
    let provider =
        include_bytes!("../../../tests/fixtures/cli-symbol-init/Provider.dll").as_slice();
    let consumer =
        include_bytes!("../../../tests/fixtures/cli-symbol-init/SymbolConsumer.dll").as_slice();
    let (_, seed, core, _) = cli_nominal_extended_fixture::context(provider);
    for name in ["PlainMain", "GenericMain"] {
        run_cli_nominal_with_dependencies(
            consumer,
            &seed,
            &core,
            name,
            42,
            None,
            &[provider],
            &[],
            None,
        );
    }
}

#[test]
#[cfg(all(target_os = "macos", target_arch = "aarch64"))]
fn imported_enums_execute_natively() {
    let provider =
        include_bytes!("../../../tests/fixtures/cli-imported-enums/Provider.dll").as_slice();
    let consumer =
        include_bytes!("../../../tests/fixtures/cli-imported-enums/Consumer.dll").as_slice();
    let (_, seed, core, _) = cli_nominal_extended_fixture::context(provider);
    run_cli_nominal_with_dependencies(
        consumer,
        &seed,
        &core,
        "Main",
        42,
        None,
        &[provider],
        &[],
        None,
    );
}

#[test]
#[cfg(all(target_os = "macos", target_arch = "aarch64"))]
fn imported_enum_storage_executes_natively() {
    let provider =
        include_bytes!("../../../tests/fixtures/cli-imported-enum-storage/Provider.dll").as_slice();
    let consumer =
        include_bytes!("../../../tests/fixtures/cli-imported-enum-storage/Consumer.dll").as_slice();
    let (_, seed, core, _) = cli_nominal_extended_fixture::context(provider);
    run_cli_nominal_with_dependencies(
        consumer,
        &seed,
        &core,
        "Main",
        42,
        None,
        &[provider],
        &[],
        None,
    );
}

#[test]
#[cfg(all(target_os = "macos", target_arch = "aarch64"))]
fn imported_enum_boxes_execute_natively() {
    let provider =
        include_bytes!("../../../tests/fixtures/cli-imported-enum-boxes/Provider.dll").as_slice();
    let consumer =
        include_bytes!("../../../tests/fixtures/cli-imported-enum-boxes/Consumer.dll").as_slice();
    let (_, seed, core, _) = cli_nominal_extended_fixture::context(provider);
    for name in ["Main", "TypeTests"] {
        run_cli_nominal_with_dependencies(
            consumer,
            &seed,
            &core,
            name,
            42,
            None,
            &[provider],
            &[],
            None,
        );
    }
    for (name, code) in [
        ("Mismatch", "InvalidCast"),
        ("Null", "NullReference"),
        ("OtherUnbox", "InvalidCast"),
    ] {
        run_cli_nominal_with_dependencies(
            consumer,
            &seed,
            &core,
            name,
            1,
            Some(code),
            &[provider],
            &[],
            None,
        );
    }
}
#[test]
#[cfg(all(target_os = "macos", target_arch = "aarch64"))]
fn imported_enum_arrays_execute_natively() {
    let provider =
        include_bytes!("../../../tests/fixtures/cli-imported-enum-arrays/Provider.dll").as_slice();
    let consumer =
        include_bytes!("../../../tests/fixtures/cli-imported-enum-arrays/Consumer.dll").as_slice();
    let (_, seed, core, _) = cli_nominal_extended_fixture::context(provider);
    for name in ["Main"] {
        run_cli_nominal_with_dependencies(
            consumer,
            &seed,
            &core,
            name,
            42,
            None,
            &[provider],
            &[],
            None,
        );
    }
    for (name, code) in [("Bounds", "IndexOutOfRange"), ("Null", "NullReference")] {
        run_cli_nominal_with_dependencies(
            consumer,
            &seed,
            &core,
            name,
            1,
            Some(code),
            &[provider],
            &[],
            None,
        );
    }
}
#[test]
#[cfg(all(target_os = "macos", target_arch = "aarch64"))]
fn array_addresses_execute_natively() {
    let provider =
        include_bytes!("../../../tests/fixtures/cli-array-addresses/Provider.dll").as_slice();
    let consumer =
        include_bytes!("../../../tests/fixtures/cli-array-addresses/Consumer.dll").as_slice();
    let (_, seed, core, _) = cli_nominal_extended_fixture::context(provider);
    for name in ["Main", "Scalar"] {
        run_cli_nominal_with_dependencies(
            consumer,
            &seed,
            &core,
            name,
            42,
            None,
            &[provider],
            &[],
            None,
        );
    }
    for (name, code) in [("Bounds", "IndexOutOfRange"), ("Null", "NullReference")] {
        run_cli_nominal_with_dependencies(
            consumer,
            &seed,
            &core,
            name,
            1,
            Some(code),
            &[provider],
            &[],
            None,
        );
    }
}
#[test]
#[cfg(all(target_os = "macos", target_arch = "aarch64"))]
fn compact_i4_arrays_execute_natively() {
    for image in [
        include_bytes!("../../../tests/fixtures/cli-compact-arrays/Int32.dll").as_slice(),
        include_bytes!("../../../tests/fixtures/cli-compact-arrays/UInt32.dll").as_slice(),
    ] {
        let (_, seed, core, _) = cli_nominal_extended_fixture::context(image);
        run_cli_nominal_with_dependencies(image, &seed, &core, "Main", 42, None, &[], &[], None);
    }
    let provider =
        include_bytes!("../../../tests/fixtures/cli-compact-arrays/Provider.dll").as_slice();
    let consumer =
        include_bytes!("../../../tests/fixtures/cli-compact-arrays/Consumer.dll").as_slice();
    let (_, seed, core, _) = cli_nominal_extended_fixture::context(provider);
    for name in ["Main"] {
        run_cli_nominal_with_dependencies(
            consumer,
            &seed,
            &core,
            name,
            42,
            None,
            &[provider],
            &[],
            None,
        );
    }
    for (name, code) in [("Bounds", "IndexOutOfRange"), ("Null", "NullReference")] {
        run_cli_nominal_with_dependencies(
            consumer,
            &seed,
            &core,
            name,
            1,
            Some(code),
            &[provider],
            &[],
            None,
        );
    }
}

#[test]
#[cfg(all(target_os = "macos", target_arch = "aarch64"))]
fn compact_wide_arrays_execute_natively() {
    for image in [
        include_bytes!("../../../tests/fixtures/cli-wide-compact-arrays/Int64.dll").as_slice(),
        include_bytes!("../../../tests/fixtures/cli-wide-compact-arrays/UInt64.dll").as_slice(),
        include_bytes!("../../../tests/fixtures/cli-wide-compact-arrays/Single.dll").as_slice(),
        include_bytes!("../../../tests/fixtures/cli-wide-compact-arrays/Double.dll").as_slice(),
    ] {
        let (_, seed, core, _) = cli_nominal_extended_fixture::context(image);
        run_cli_nominal_with_dependencies(image, &seed, &core, "Main", 42, None, &[], &[], None);
        for (name, code) in [("Bounds", "IndexOutOfRange"), ("Null", "NullReference")] {
            run_cli_nominal_with_dependencies(
                image,
                &seed,
                &core,
                name,
                1,
                Some(code),
                &[],
                &[],
                None,
            );
        }
    }
}
#[test]
#[cfg(all(target_os = "macos", target_arch = "aarch64"))]
fn compact_narrow_arrays_execute_natively() {
    for image in [
        include_bytes!("../../../tests/fixtures/cli-narrow-compact-arrays/SByteUnsigned.dll")
            .as_slice(),
        include_bytes!("../../../tests/fixtures/cli-narrow-compact-arrays/SByteSigned.dll")
            .as_slice(),
        include_bytes!("../../../tests/fixtures/cli-narrow-compact-arrays/ByteUnsigned.dll")
            .as_slice(),
        include_bytes!("../../../tests/fixtures/cli-narrow-compact-arrays/ByteSigned.dll")
            .as_slice(),
        include_bytes!("../../../tests/fixtures/cli-narrow-compact-arrays/Int16Unsigned.dll")
            .as_slice(),
        include_bytes!("../../../tests/fixtures/cli-narrow-compact-arrays/Int16Signed.dll")
            .as_slice(),
        include_bytes!("../../../tests/fixtures/cli-narrow-compact-arrays/UInt16Unsigned.dll")
            .as_slice(),
        include_bytes!("../../../tests/fixtures/cli-narrow-compact-arrays/UInt16Signed.dll")
            .as_slice(),
    ] {
        let (_, seed, core, _) = cli_nominal_extended_fixture::context(image);
        run_cli_nominal_with_dependencies(image, &seed, &core, "Main", 42, None, &[], &[], None);
        for (name, code) in [("Bounds", "IndexOutOfRange"), ("Null", "NullReference")] {
            run_cli_nominal_with_dependencies(
                image,
                &seed,
                &core,
                name,
                1,
                Some(code),
                &[],
                &[],
                None,
            );
        }
    }
}
#[test]
#[cfg(all(target_os = "macos", target_arch = "aarch64"))]
fn compact_native_arrays_execute_natively() {
    for image in [
        include_bytes!("../../../tests/fixtures/cli-native-compact-arrays/IntPtr.dll").as_slice(),
        include_bytes!("../../../tests/fixtures/cli-native-compact-arrays/UIntPtr.dll").as_slice(),
        include_bytes!("../../../tests/fixtures/cli-native-compact-arrays/UInt32.dll").as_slice(),
    ] {
        let (_, seed, core, _) = cli_nominal_extended_fixture::context(image);
        run_cli_nominal_with_dependencies(image, &seed, &core, "Main", 42, None, &[], &[], None);
        for (name, code) in [("Bounds", "IndexOutOfRange"), ("Null", "NullReference")] {
            run_cli_nominal_with_dependencies(
                image,
                &seed,
                &core,
                name,
                1,
                Some(code),
                &[],
                &[],
                None,
            );
        }
    }
}

#[test]
#[cfg(all(target_os = "macos", target_arch = "aarch64"))]
fn compact_reference_arrays_execute_natively() {
    for image in [
        include_bytes!("../../../tests/fixtures/cli-reference-compact-arrays/Class.dll").as_slice(),
        include_bytes!("../../../tests/fixtures/cli-reference-compact-arrays/Object.dll")
            .as_slice(),
        include_bytes!("../../../tests/fixtures/cli-reference-compact-arrays/String.dll")
            .as_slice(),
        include_bytes!("../../../tests/fixtures/cli-reference-compact-arrays/Jagged.dll")
            .as_slice(),
    ] {
        let (_, seed, core, _) = cli_nominal_extended_fixture::context(image);
        run_cli_nominal_with_dependencies(image, &seed, &core, "Main", 42, None, &[], &[], None);
        for (name, code) in [("Bounds", "IndexOutOfRange"), ("Null", "NullReference")] {
            run_cli_nominal_with_dependencies(
                image,
                &seed,
                &core,
                name,
                1,
                Some(code),
                &[],
                &[],
                None,
            );
        }
    }
}

#[test]
#[cfg(all(target_os = "macos", target_arch = "aarch64"))]
fn compact_boolean_arrays_execute_natively() {
    for image in [
        include_bytes!("../../../tests/fixtures/cli-boolean-compact-arrays/BooleanSigned.dll")
            .as_slice(),
        include_bytes!("../../../tests/fixtures/cli-boolean-compact-arrays/BooleanUnsigned.dll")
            .as_slice(),
    ] {
        let (_, seed, core, _) = cli_nominal_extended_fixture::context(image);
        run_cli_nominal_with_dependencies(image, &seed, &core, "Main", 42, None, &[], &[], None);
        for (name, code) in [("Bounds", "IndexOutOfRange"), ("Null", "NullReference")] {
            run_cli_nominal_with_dependencies(
                image,
                &seed,
                &core,
                name,
                1,
                Some(code),
                &[],
                &[],
                None,
            );
        }
    }
}

#[test]
#[cfg(all(target_os = "macos", target_arch = "aarch64"))]
fn native_array_indices_execute_without_truncation() {
    for (image, address) in [
        (
            include_bytes!("../../../tests/fixtures/cli-native-indices/Int32Typed.dll").as_slice(),
            true,
        ),
        (
            include_bytes!("../../../tests/fixtures/cli-native-indices/Int32Compact.dll")
                .as_slice(),
            true,
        ),
        (
            include_bytes!("../../../tests/fixtures/cli-native-indices/StringTyped.dll").as_slice(),
            false,
        ),
        (
            include_bytes!("../../../tests/fixtures/cli-native-indices/StringCompact.dll")
                .as_slice(),
            false,
        ),
    ] {
        let (_, seed, core, _) = cli_nominal_extended_fixture::context(image);
        run_cli_nominal_with_dependencies(image, &seed, &core, "Main", 42, None, &[], &[], None);
        for operation in if address {
            vec!["Read", "Write", "Address"]
        } else {
            vec!["Read", "Write"]
        } {
            for (suffix, code) in [
                ("High", "IndexOutOfRange"),
                ("Negative", "IndexOutOfRange"),
                ("Null", "NullReference"),
                ("NegativeNull", "NullReference"),
                ("HighNull", "NullReference"),
                ("NegativeI4Null", "NullReference"),
            ] {
                run_cli_nominal_with_dependencies(
                    image,
                    &seed,
                    &core,
                    &format!("{operation}{suffix}"),
                    1,
                    Some(code),
                    &[],
                    &[],
                    None,
                );
            }
        }
    }
}

#[test]
#[cfg(all(target_os = "macos", target_arch = "aarch64"))]
fn compact_literal_null_arrays_fault_natively_without_object_scope() {
    for image in [
        include_bytes!("../../../tests/fixtures/cli-null-reference-arrays/NullArrayLoad.dll")
            .as_slice(),
        include_bytes!("../../../tests/fixtures/cli-null-reference-arrays/NullArrayStore.dll")
            .as_slice(),
        include_bytes!("../../../tests/fixtures/cli-null-reference-arrays/NullArrayReturn.dll")
            .as_slice(),
    ] {
        let (_, seed, core, _) = cli_nominal_extended_fixture::context(image);
        run_cli_nominal_with_dependencies(
            image,
            &seed,
            &core,
            "Main",
            1,
            Some("NullReference"),
            &[],
            &[],
            None,
        );
    }
}

#[test]
#[cfg(all(target_os = "macos", target_arch = "aarch64"))]
fn native_array_lengths_execute_without_truncation() {
    for image in [
        include_bytes!("../../../tests/fixtures/cli-native-lengths/Byte.dll").as_slice(),
        include_bytes!("../../../tests/fixtures/cli-native-lengths/Int32.dll").as_slice(),
        include_bytes!("../../../tests/fixtures/cli-native-lengths/String.dll").as_slice(),
        include_bytes!("../../../tests/fixtures/cli-native-lengths/Jagged.dll").as_slice(),
    ] {
        let (_, seed, core, _) = cli_nominal_extended_fixture::context(image);
        for (name, expected) in [("Main", 42), ("Zero", 0), ("FromLength", 42)] {
            run_cli_nominal_with_dependencies(
                image,
                &seed,
                &core,
                name,
                expected,
                None,
                &[],
                &[],
                None,
            );
        }
        for (name, code) in [("Negative", "RuntimeError"), ("High", "ArrayLimitExceeded")] {
            run_cli_nominal_with_dependencies(
                image,
                &seed,
                &core,
                name,
                1,
                Some(code),
                &[],
                &[],
                None,
            );
        }
    }
}

#[test]
#[cfg(all(target_os = "macos", target_arch = "aarch64"))]
fn raw_native_stack_flows_execute_natively() {
    let image = include_bytes!("../../../tests/fixtures/cli-native-stack/Consumer.dll");
    let (_, seed, core, _) = cli_nominal_extended_fixture::context(image);
    run_cli_nominal_with_dependencies(image, &seed, &core, "Main", 42, None, &[], &[], None);
}

#[test]
#[cfg(all(target_os = "macos", target_arch = "aarch64"))]
fn imported_class_bases_execute_natively() {
    let provider =
        include_bytes!("../../../tests/fixtures/cli-external-bases/Provider.dll").as_slice();
    let consumer =
        include_bytes!("../../../tests/fixtures/cli-external-bases/Consumer.dll").as_slice();
    let (_, seed, core, _) = cli_nominal_extended_fixture::context(provider);
    run_cli_nominal_with_dependencies(
        consumer,
        &seed,
        &core,
        "Main",
        42,
        None,
        &[provider],
        &[],
        None,
    );
}

#[test]
#[cfg(all(target_os = "macos", target_arch = "aarch64"))]
fn imported_abstract_class_methods_execute_natively() {
    let provider =
        include_bytes!("../../../tests/fixtures/cli-abstract-bases/Provider.dll").as_slice();
    let consumer =
        include_bytes!("../../../tests/fixtures/cli-abstract-bases/Consumer.dll").as_slice();
    let (_, seed, core, _) = cli_nominal_extended_fixture::context(provider);
    run_cli_nominal_with_dependencies(
        consumer,
        &seed,
        &core,
        "Main",
        42,
        None,
        &[provider],
        &[],
        None,
    );
    run_cli_nominal_with_dependencies(
        consumer,
        &seed,
        &core,
        "Null",
        1,
        Some("NullReference"),
        &[provider],
        &[],
        None,
    );
}

#[test]
#[cfg(all(target_os = "macos", target_arch = "aarch64"))]
fn constructed_class_bases_execute_natively() {
    let image =
        include_bytes!("../../../tests/fixtures/cli-constructed-base/Consumer.dll").as_slice();
    let (_, seed, core, _) = cli_nominal_extended_fixture::context(image);
    run_cli_nominal_with_dependencies(image, &seed, &core, "Main", 42, None, &[], &[], None);
}

#[test]
#[cfg(all(target_os = "macos", target_arch = "aarch64"))]
fn imported_constructed_class_bases_execute_natively() {
    let provider =
        include_bytes!("../../../tests/fixtures/cli-imported-constructed-base/Provider.dll")
            .as_slice();
    let consumer =
        include_bytes!("../../../tests/fixtures/cli-imported-constructed-base/Consumer.dll")
            .as_slice();
    let (_, seed, core, _) = cli_nominal_extended_fixture::context(provider);
    run_cli_nominal_with_dependencies(
        consumer,
        &seed,
        &core,
        "Main",
        42,
        None,
        &[provider],
        &[],
        None,
    );
}

#[test]
#[cfg(all(target_os = "macos", target_arch = "aarch64"))]
fn static_interface_helpers_execute_natively() {
    let provider =
        include_bytes!("../../../tests/fixtures/cli-static-interface-helper/Provider.dll")
            .as_slice();
    let consumer =
        include_bytes!("../../../tests/fixtures/cli-static-interface-helper/Consumer.dll")
            .as_slice();
    let (_, seed, core, _) = cli_nominal_extended_fixture::context(provider);
    run_cli_nominal_with_dependencies(
        consumer,
        &seed,
        &core,
        "Main",
        42,
        None,
        &[provider],
        &[],
        None,
    );
}

#[test]
#[cfg(all(target_os = "macos", target_arch = "aarch64"))]
fn extended_checked_arithmetic_executes_natively() {
    let folder = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../tests/fixtures/cli-checked-arithmetic");
    let cases: serde_json::Value = serde_json::from_str(include_str!(
        "../../../tests/fixtures/cli-checked-arithmetic/cases.json"
    ))
    .unwrap();
    for case in cases.as_array().unwrap() {
        let name = case["name"].as_str().unwrap();
        let image = fs::read(folder.join(format!("{name}.dll"))).unwrap();
        let (_, seed, core, _) = cli_nominal_extended_fixture::context(&image);
        let overflow = case["overflow"].as_bool().unwrap();
        eprintln!("checked arithmetic case: {name}");
        run_cli_nominal_outcome(
            &image,
            &seed,
            &core,
            "Main",
            if overflow { 1 } else { 42 },
            overflow.then_some("ArithmeticOverflow"),
        );
    }
}

#[cfg(all(target_os = "macos", target_arch = "aarch64"))]
fn check_extended_conversion_source(source: &str) {
    let folder = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../tests/fixtures/cli-checked-conversions");
    let cases: serde_json::Value = serde_json::from_str(include_str!(
        "../../../tests/fixtures/cli-checked-conversions/cases.json"
    ))
    .unwrap();
    let mut count = 0;
    for case in cases.as_array().unwrap() {
        let name = case["name"].as_str().unwrap();
        if !name.contains(&format!("-{source}-")) {
            continue;
        }
        count += 1;
        let image = fs::read(folder.join(format!("{name}.dll"))).unwrap();
        let (_, seed, core, _) = cli_nominal_extended_fixture::context(&image);
        let overflow = case["overflow"].as_bool().unwrap();
        eprintln!("checked conversion case: {name}");
        run_cli_nominal_outcome(
            &image,
            &seed,
            &core,
            "Main",
            if overflow { 1 } else { 42 },
            overflow.then_some("ArithmeticOverflow"),
        );
    }
    assert!(count > 0);
}

#[test]
#[cfg(all(target_os = "macos", target_arch = "aarch64"))]
fn extended_checked_conversion_int32() {
    check_extended_conversion_source("Int32");
}

#[test]
#[cfg(all(target_os = "macos", target_arch = "aarch64"))]
fn extended_checked_conversion_int64() {
    check_extended_conversion_source("Int64");
}

#[test]
#[cfg(all(target_os = "macos", target_arch = "aarch64"))]
fn extended_checked_conversion_intptr() {
    check_extended_conversion_source("IntPtr");
}

#[test]
#[cfg(all(target_os = "macos", target_arch = "aarch64"))]
fn extended_checked_conversion_uintptr() {
    check_extended_conversion_source("UIntPtr");
}

#[test]
#[cfg(all(target_os = "macos", target_arch = "aarch64"))]
fn extended_checked_conversion_single() {
    check_extended_conversion_source("Single");
}

#[test]
#[cfg(all(target_os = "macos", target_arch = "aarch64"))]
fn extended_checked_conversion_double() {
    check_extended_conversion_source("Double");
}

#[test]
#[cfg(all(target_os = "macos", target_arch = "aarch64"))]
fn extended_constrained_calls_preserve_value_mutation_and_copies() {
    for image in [
        include_bytes!("../../../tests/fixtures/cli-constrained/Authored.dll").as_slice(),
        include_bytes!("../../../tests/fixtures/cli-constrained/Convenience.dll").as_slice(),
        include_bytes!("../../../tests/fixtures/cli-constrained/Static.dll").as_slice(),
        include_bytes!("../../../tests/fixtures/cli-constrained/Self.dll").as_slice(),
    ] {
        let (_, seed, core, _) = cli_nominal_extended_fixture::context(image);
        run_cli_nominal_outcome(image, &seed, &core, "Main", 42, None);
    }
}

#[test]
#[cfg(all(target_os = "macos", target_arch = "aarch64"))]
fn extended_tuple_stores_preserve_copies_and_nested_values() {
    for image in [
        include_bytes!("../../../tests/fixtures/cli-tuple-stores/TupleStores.dll").as_slice(),
        include_bytes!("../../../tests/fixtures/cli-tuple-stores/TupleStores.neox").as_slice(),
    ] {
        let (_, seed, core, _) = cli_nominal_extended_fixture::context(include_bytes!(
            "../../../tests/fixtures/cli-tuple-stores/TupleStores.dll"
        ));
        let app = if image.starts_with(b"MZ") {
            neoclr::metadata_container::decode(image).unwrap()
        } else {
            neoclr::metadata_container::decode_envelope(image).unwrap()
        };
        assert_eq!(app.functions.len(), 2);
        for function in &app.functions {
            run_cli_nominal(image, &seed, &core, &function.name);
        }
    }
}

#[test]
#[cfg(all(target_os = "macos", target_arch = "aarch64"))]
fn extended_pointer_casts_preserve_address_values() {
    for (image, prefix) in [
        (
            include_bytes!("../../../tests/fixtures/cli-pointer-casts/PointerCasts.dll").as_slice(),
            "",
        ),
        (
            include_bytes!("../../../tests/fixtures/cli-pointer-casts/RavenPointerCasts.dll")
                .as_slice(),
            "PointerCasts.",
        ),
    ] {
        let (library, seed, core, _) = cli_nominal_extended_fixture::context(image);
        let host = encode(&pointer_equality_fixture::caller(&library, prefix, "Equal"));
        run_cli_nominal_with_dependencies(
            &host,
            &seed,
            &core,
            "PointerHostMain",
            42,
            None,
            &[image],
            &[],
            None,
        );
    }
}

#[test]
#[cfg(all(target_os = "macos", target_arch = "aarch64"))]
fn imported_nominal_method_constraints_preserve_provider_identity() {
    let provider =
        include_bytes!("../../../tests/fixtures/cli-imported-constraints/BoundProvider.dll");
    let consumer =
        include_bytes!("../../../tests/fixtures/cli-imported-constraints/BoundConsumer.dll");
    let (_, seed, core, _) = cli_nominal_extended_fixture::context(provider);
    run_cli_nominal_with_dependencies(
        consumer,
        &seed,
        &core,
        "Main",
        42,
        None,
        &[provider],
        &[],
        None,
    );
}

#[test]
#[cfg(all(target_os = "macos", target_arch = "aarch64"))]
fn multiple_nominal_method_constraints_preserve_all_requirements() {
    let image =
        include_bytes!("../../../tests/fixtures/cli-multiple-constraints/MultipleBounds.dll");
    let (_, seed, core, _) = cli_nominal_extended_fixture::context(image);
    run_cli_nominal(image, &seed, &core, "Main");
}

#[test]
#[cfg(all(target_os = "macos", target_arch = "aarch64"))]
fn structural_method_constraints_preserve_union_and_intersection_requirements() {
    for image in [
        include_bytes!("../../../tests/fixtures/cli-structural-constraints/Union.dll").as_slice(),
        include_bytes!("../../../tests/fixtures/cli-structural-constraints/Intersection.dll")
            .as_slice(),
    ] {
        let (_, seed, core, _) = cli_nominal_extended_fixture::context(image);
        run_cli_nominal(image, &seed, &core, "Main");
    }
}

#[test]
#[cfg(all(target_os = "macos", target_arch = "aarch64"))]
fn imported_structural_method_constraints_preserve_provider_identity() {
    let provider =
        include_bytes!("../../../tests/fixtures/cli-imported-structural-constraints/Provider.dll");
    let consumer =
        include_bytes!("../../../tests/fixtures/cli-imported-structural-constraints/Consumer.dll");
    let (_, seed, core, _) = cli_nominal_extended_fixture::context(provider);
    run_cli_nominal_with_dependencies(
        consumer,
        &seed,
        &core,
        "Main",
        42,
        None,
        &[provider],
        &[],
        None,
    );
}

#[test]
#[cfg(all(target_os = "macos", target_arch = "aarch64"))]
fn constructed_structural_method_constraints_preserve_provider_identity() {
    let provider = include_bytes!(
        "../../../tests/fixtures/cli-constructed-structural-constraints/Provider.dll"
    );
    let consumer = include_bytes!(
        "../../../tests/fixtures/cli-constructed-structural-constraints/Consumer.dll"
    );
    let (_, seed, core, _) = cli_nominal_extended_fixture::context(provider);
    run_cli_nominal_with_dependencies(
        consumer,
        &seed,
        &core,
        "Main",
        42,
        None,
        &[provider],
        &[],
        None,
    );
}

#[test]
#[cfg(all(target_os = "macos", target_arch = "aarch64"))]
fn mixed_structural_constraints_preserve_grouping_and_conformance() {
    let image = include_bytes!(
        "../../../tests/fixtures/cli-mixed-structural-constraints/MixedContracts.dll"
    );
    let (_, seed, core, _) = cli_nominal_extended_fixture::context(image);
    run_cli_nominal(image, &seed, &core, "Main");
}
