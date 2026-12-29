// Private profiling build, macOS. Report current resident size at the call site.
use neoclr::metadata::Type;
use std::cell::Cell;
use std::mem::{size_of, size_of_val};

pub fn rss(label: &str) {
    let output = std::process::Command::new("/bin/ps")
        .args(["-o", "rss=", "-p", &std::process::id().to_string()])
        .output()
        .unwrap();
    assert!(output.status.success());
    let kib: usize = std::str::from_utf8(&output.stdout)
        .unwrap()
        .trim()
        .parse()
        .unwrap();
    eprintln!("PROFILE_RSS {label} {kib}");
}

fn storage(elements: &Vec<Type>) -> usize {
    elements.capacity() * size_of::<Type>() + elements.iter().map(heap).sum::<usize>()
}

fn heap(ty: &Type) -> usize {
    use Type::*;
    match ty {
        Named(name) => name.capacity(),
        Constructed {
            definition,
            arguments,
        } => definition.capacity() + storage(arguments),
        Scoped {
            module,
            name,
            arguments,
        } => module.capacity() + name.capacity() + storage(arguments),
        Union(items) | Intersection(items) => storage(items),
        ByRef(t) | ReadOnlyByRef(t) | Array(t) | ArrayRef(t) | InterfaceRef(t) | Ptr(t)
        | FunctionReturn(t) => size_of::<Type>() + heap(t),
        Function(f) => {
            size_of_val(&**f)
                + storage(&f.parameters)
                + heap(&f.returns)
                + (f.out_parameters.capacity() + f.out_when_true.capacity()) * size_of::<usize>()
        }
        Tuple(t) => {
            let (types, names) = t.probe_vectors();
            storage(types)
                + names.capacity() * size_of::<Option<std::string::String>>()
                + names.iter().flatten().map(|n| n.capacity()).sum::<usize>()
        }
        Void
        | Single
        | Double
        | Int32
        | SByte
        | Byte
        | Int16
        | UInt16
        | Char
        | UInt32
        | Int64
        | UInt64
        | IntPtr
        | UIntPtr
        | Boolean
        | String
        | Value
        | RuntimeTypeHandle
        | TypeParameter(_)
        | MethodTypeParameter(_)
        | SelfType => 0,
    }
}

thread_local! { static MAX: Cell<usize> = const { Cell::new(0) }; }

pub fn inventory(constructed: &Vec<Type>, extra: Option<&Vec<Type>>) {
    let bytes = storage(constructed) + extra.map_or(0, storage);
    MAX.with(|peak| peak.set(peak.get().max(bytes)));
}

pub fn wave_end() {
    eprintln!("PROFILE_STORAGE {}", MAX.with(|peak| peak.replace(0)));
    rss("wave_end");
}
