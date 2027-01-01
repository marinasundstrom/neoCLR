mod app_dependencies;
mod debug_terminal;
mod disassembler;
mod jit_cli;
mod publish_cli;
use neoclr::{ExecutionOptions, StdioConsole, assemble, load};
use std::{
    env, fs,
    io::{self, Write},
    process::ExitCode,
};

const USAGE: &str = "Usage:
  neoclr [--interpreter] <assembly.dll|assembly.exe|assembly.neox> [-- <guest-argument>...]
  neoclr disassemble <metadata-input> [output]
  neoclr emit-il <source.neo> [output.neoil]
  neoclr assemble <source.neoil> <output> [--format json|neox] [--module <input>]... [--system <input>]
  neoclr publish -r <osx-arm64|linux-x64|win-x64> <executable-path> [--module <dependency>]...
  neoclr run [--interpreter] <input> [--execution interpreter|jit|closed-jit] [--jit-host <library>] [--jit-compiler <tool>] [--reflection-roots <file.json>] [System.neo.json] [--module <input>]... [--system <input>] [--gc mark-sweep] [--gc-stats] [--gc-events] [--show-result] [--instructions <positive-count>] [--array-elements <positive-count>] [--array-bytes <positive-count>] [-- <guest-argument>...]
  neoclr debug <input> [--module <input>]... [--system <input>] [-- <guest-argument>...]
  neoclr check <input> [--module <input>]... [--system <input>]
  neoclr verify <input> [--module <input>]... [--system <input>]
Object ownership (development): --object-root <module-input> selects System.Object from an explicit --module; requires --system.
Inputs: .neo is the high-level subset, .neoil is IL source, PE accepts the bounded ordinary CLI profile or legacy #Neo; standalone NEOX carries native metadata; otherwise JSON artifacts.";

enum Input {
    Text(String),
    MetadataPe(Vec<u8>),
    NativeEnvelope(Vec<u8>),
}
impl Input {
    fn text(&self) -> Result<&str, String> {
        match self {
            Self::Text(text) => Ok(text),
            Self::NativeEnvelope(_) => Err("expected source text, found native envelope".into()),
            Self::MetadataPe(_) => Err("expected source text, found metadata PE".into()),
        }
    }
    fn decode(&self) -> Result<neoclr::Module, String> {
        match self {
            Self::Text(text) => serde_json::from_str(text).map_err(|e| e.to_string()),
            Self::MetadataPe(image) => {
                neoclr::metadata_container::decode(image).map_err(|e| e.to_string())
            }
            Self::NativeEnvelope(image) => {
                neoclr::metadata_container::decode_envelope(image).map_err(|e| e.to_string())
            }
        }
    }
    fn load(&self) -> Result<neoclr::Module, neoclr::Fault> {
        match self {
            Self::Text(text) => load(text),
            Self::MetadataPe(image) => neoclr::metadata_container::load(image),
            Self::NativeEnvelope(image) => neoclr::metadata_container::load_envelope(image),
        }
    }
    fn module_input(&self, source: bool) -> Result<neoclr::assembler::ModuleInput<'_>, String> {
        if source {
            return Ok(neoclr::assembler::ModuleInput::Source(self.text()?));
        }
        Ok(match self {
            Self::Text(text) => neoclr::assembler::ModuleInput::Json(text),
            Self::MetadataPe(image) => neoclr::assembler::ModuleInput::MetadataPe(image),
            Self::NativeEnvelope(image) => neoclr::assembler::ModuleInput::NativeEnvelope(image),
        })
    }
}
fn read(path: &str) -> Result<Input, String> {
    if path.ends_with(".neoil") {
        neoclr::source::read_source(path).map(Input::Text)
    } else {
        fs::read(path).and_then(|bytes| {
            if bytes.starts_with(b"MZ") {
                Ok(Input::MetadataPe(bytes))
            } else if bytes.starts_with(b"NEOX") {
                Ok(Input::NativeEnvelope(bytes))
            } else {
                String::from_utf8(bytes)
                    .map(Input::Text)
                    .map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error))
            }
        })
    }
    .map_err(|e| format!("Cannot read {path}: {e}"))
}

fn emit_il(args: &[String]) -> Result<Vec<String>, String> {
    if !(2..=3).contains(&args.len())
        || !args[1].ends_with(".neo")
        || args[1..].iter().any(|arg| arg.starts_with("--"))
    {
        return Err(format!(
            "emit-il requires one Neo source and an optional output path\n{USAGE}"
        ));
    }
    let input = read(&args[1])?;
    let source = input.text()?;
    let il = neoclr::frontend::lower_to_il_named(source, &args[1]).map_err(|e| e.to_string())?;
    // Match ordinary Neo compilation, but retain the original textual lowering.
    // Validate before writing; emission never runs the guest program.
    let module = assemble(&il).map_err(|e| e.to_string())?;
    neoclr::LoadedProgram::new(&module)
        .and_then(|program| program.verify())
        .map_err(|e| e.to_string())?;
    if let Some(output) = args.get(2) {
        let mut file = fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(output)
            .map_err(|e| format!("Cannot create {output}: {e}"))?;
        file.write_all(il.as_bytes()).map_err(|e| e.to_string())?;
        Ok(vec![format!("Emitted {} -> {output}", args[1])])
    } else {
        // main appends one newline; stdout remains reassemblable IL only.
        Ok(vec![il.strip_suffix('\n').unwrap_or(&il).to_owned()])
    }
}

fn execute(args: &[String], exit_status: &mut i32) -> Result<Vec<String>, String> {
    let command = args.first().map(String::as_str).ok_or(USAGE)?;
    if args == ["--help"]
        || args == ["-h"]
        || (command == "run" && args.len() == 2 && matches!(args[1].as_str(), "-h" | "--help"))
    {
        return Ok(vec![USAGE.into()]);
    }
    if command == "publish" && args.len() == 2 && matches!(args[1].as_str(), "-h" | "--help") {
        return Ok(vec![publish_cli::USAGE.into()]);
    }
    if command == "disassemble" {
        return disassembler::execute(args);
    }
    if command == "emit-il" {
        return emit_il(args);
    }
    if command == "publish" {
        return publish_cli::execute(&args[1..]);
    }
    let interpreter_prefix = command == "run" && args.get(1).is_some_and(|s| s == "--interpreter");
    let input_index = if interpreter_prefix { 2 } else { 1 };
    if !matches!(command, "assemble" | "run" | "debug" | "check" | "verify") {
        return Err(USAGE.into());
    }
    let required = if command == "assemble" {
        3
    } else {
        input_index + 1
    };
    if args.len() < required
        || args[input_index..required]
            .iter()
            .any(|s| s.starts_with("--"))
    {
        return Err(USAGE.into());
    }
    let mut guest_arguments = vec![args[input_index].clone()];
    let mut paths = vec![args[input_index].as_str()];
    let mut system_path = None;
    let mut object_root_path = None;
    let mut garbage_collector = None;
    let mut gc_stats = false;
    let mut gc_events = false;
    let mut show_result = false;
    let mut execution_mode = interpreter_prefix.then_some("interpreter");
    let mut jit_host = None;
    let mut jit_compiler = None;
    let mut reflection_roots = None;
    let mut output_format = None;
    let mut instruction_limit = None;
    let mut array_element_limit = None;
    let mut array_byte_limit = None;
    let mut options = args[required..].iter();
    while let Some(option) = options.next() {
        match option.as_str() {
            "--" if matches!(command, "run" | "debug") => {
                guest_arguments.extend(options.cloned());
                break;
            }
            "--gc" if command == "run" && garbage_collector.is_none() => {
                garbage_collector = Some(
                    options
                        .next()
                        .filter(|value| !value.starts_with("--"))
                        .ok_or("Missing collector for --gc; available: mark-sweep")?
                        .parse::<neoclr::GarbageCollector>()?,
                );
            }
            "--interpreter" if command == "run" && execution_mode.is_none() => {
                execution_mode = Some("interpreter");
            }
            "--execution" if command == "run" && execution_mode.is_none() => {
                execution_mode = Some(
                    options
                        .next()
                        .filter(|value| {
                            matches!(
                                value.as_str(),
                                "interpreter" | "jit" | "closed-jit" | "demand-jit"
                            )
                        })
                        .ok_or("Expected --execution interpreter, jit or closed-jit")?
                        .as_str(),
                );
            }
            "--jit-host" if command == "run" && jit_host.is_none() => {
                jit_host = Some(
                    options
                        .next()
                        .filter(|value| !value.starts_with("--"))
                        .ok_or("Missing native helper library for --jit-host")?
                        .as_str(),
                );
            }
            "--jit-compiler" if command == "run" && jit_compiler.is_none() => {
                jit_compiler = Some(
                    options
                        .next()
                        .filter(|value| !value.starts_with("--"))
                        .ok_or("Missing compiler executable for --jit-compiler")?
                        .as_str(),
                );
            }
            "--reflection-roots" if command == "run" && reflection_roots.is_none() => {
                reflection_roots = Some(
                    options
                        .next()
                        .filter(|value| !value.starts_with("--"))
                        .ok_or("Missing retention file for --reflection-roots")?
                        .as_str(),
                );
            }
            "--format" if command == "assemble" && output_format.is_none() => {
                let format = options
                    .next()
                    .map(String::as_str)
                    .filter(|value| matches!(*value, "json" | "neox"))
                    .ok_or_else(|| format!("Expected --format json or neox\n{USAGE}"))?;
                output_format = Some(format);
            }
            "--instructions" if command == "run" && instruction_limit.is_none() => {
                let value = options.next().ok_or("Missing count for --instructions")?;
                instruction_limit = Some(
                    value
                        .bytes()
                        .all(|byte| byte.is_ascii_digit())
                        .then(|| value.parse::<usize>().ok())
                        .flatten()
                        .filter(|count| *count > 0)
                        .ok_or("Expected a positive integer count for --instructions")?,
                );
            }
            "--array-elements" if command == "run" && array_element_limit.is_none() => {
                let value = options.next().ok_or("Missing count for --array-elements")?;
                array_element_limit = Some(
                    value
                        .bytes()
                        .all(|byte| byte.is_ascii_digit())
                        .then(|| value.parse::<usize>().ok())
                        .flatten()
                        .filter(|count| *count > 0)
                        .ok_or("Expected a positive integer count for --array-elements")?,
                );
            }
            "--array-bytes" if command == "run" && array_byte_limit.is_none() => {
                let value = options.next().ok_or("Missing count for --array-bytes")?;
                array_byte_limit = Some(
                    value
                        .bytes()
                        .all(|byte| byte.is_ascii_digit())
                        .then(|| value.parse::<usize>().ok())
                        .flatten()
                        .filter(|count| *count > 0)
                        .ok_or("Expected a positive integer count for --array-bytes")?,
                );
            }
            "--show-result" if command == "run" && !show_result => show_result = true,
            "--gc-stats" if command == "run" && !gc_stats => gc_stats = true,
            "--gc-events" if command == "run" && !gc_events => gc_events = true,
            "--object-root" if object_root_path.is_none() => {
                object_root_path = Some(
                    options
                        .next()
                        .filter(|path| !path.starts_with("--"))
                        .ok_or("Missing module input for --object-root")?
                        .as_str(),
                );
            }
            "--module" | "--system" => {
                let path = options
                    .next()
                    .filter(|path| !path.starts_with("--"))
                    .ok_or_else(|| format!("Missing input for {option}\n{USAGE}"))?;
                if option == "--module" {
                    paths.push(path.as_str());
                } else if system_path.replace(path.as_str()).is_some() {
                    return Err("System input specified more than once".into());
                }
            }
            path if command == "run" && !path.starts_with('-') && system_path.is_none() => {
                system_path = Some(path);
            }
            _ => return Err(format!("Unexpected argument {option}\n{USAGE}")),
        }
    }

    let execution = execution_mode.unwrap_or("jit");
    if command == "run" && matches!(execution, "jit" | "closed-jit" | "demand-jit") {
        if gc_stats
            || gc_events
            || show_result
            || (execution == "closed-jit" && instruction_limit.is_some())
            || array_element_limit.is_some()
            || array_byte_limit.is_some()
        {
            return Err("This execution policy does not support the requested diagnostics or limits; use --interpreter for array limits and --instructions with JIT or interpreter".into());
        }
        *exit_status = jit_cli::run(
            execution != "closed-jit",
            paths[0],
            &paths[1..],
            system_path,
            object_root_path,
            jit_host,
            jit_compiler,
            reflection_roots,
            garbage_collector,
            instruction_limit,
            &guest_arguments[1..],
        )?;
        return Ok(Vec::new());
    }
    if reflection_roots.is_some() {
        return Err(
            "--reflection-roots requires JIT execution; interpreter metadata is not trimmed".into(),
        );
    }
    if jit_host.is_some() || jit_compiler.is_some() {
        return Err("--jit-host and --jit-compiler require --execution jit".into());
    }
    // A standalone artifact can still carry its own load set. An installed SDK
    // supplies the same framework references for either execution engine.
    let installed;
    if command == "run"
        && system_path.is_none()
        && object_root_path.is_none()
        && matches!(
            std::path::Path::new(paths[0])
                .extension()
                .and_then(|e| e.to_str()),
            Some("dll" | "exe" | "neox")
        )
    {
        let executable = env::current_exe().map_err(|e| e.to_string())?;
        let libraries = executable
            .parent()
            .ok_or("Cannot locate runtime installation")?
            .join("../lib");
        if libraries.join("bundle.json").is_file() {
            installed = jit_cli::load_set(&libraries, &paths[1..], None, None)?;
            paths.truncate(1);
            for module in &installed.modules {
                paths.push(module.to_str().ok_or("Non-UTF-8 library path")?);
            }
            system_path = Some(installed.system.to_str().ok_or("Non-UTF-8 seed path")?);
            object_root_path = Some(
                installed
                    .object_root
                    .to_str()
                    .ok_or("Non-UTF-8 Object library path")?,
            );
        }
    }
    let mut private_modules;
    if command == "run" {
        let bin = env::current_exe().map_err(|e| e.to_string())?;
        let libraries = bin
            .parent()
            .ok_or("Cannot locate runtime installation")?
            .join("../lib");
        private_modules = paths[1..].iter().map(std::path::PathBuf::from).collect();
        app_dependencies::extend(
            std::path::Path::new(paths[0]),
            &mut private_modules,
            &libraries,
        )?;
        paths.truncate(1);
        for module in &private_modules {
            paths.push(module.to_str().ok_or("Non-UTF-8 library path")?);
        }
    }
    let root_input_index = if let Some(root_path) = object_root_path {
        if system_path.is_none() {
            return Err("--object-root requires an explicit --system seed".into());
        }
        let selected = fs::canonicalize(root_path)
            .map_err(|e| format!("Cannot read Object root input: {e}"))?;
        let matches = paths
            .iter()
            .enumerate()
            .skip(1)
            .filter(|(_, path)| fs::canonicalize(path).is_ok_and(|path| path == selected))
            .map(|(index, _)| index)
            .collect::<Vec<_>>();
        if matches.len() != 1 {
            return Err("--object-root must identify exactly one explicit --module input, never the application".into());
        }
        Some(matches[0])
    } else {
        None
    };

    if paths[0].ends_with(".neo") && (paths.len() != 1 || system_path.is_some()) {
        return Err(
            "high-level source currently supports only bundled System and one input file".into(),
        );
    }
    let texts = paths
        .iter()
        .map(|path| read(path))
        .collect::<Result<Vec<_>, _>>()?;
    let object_root = root_input_index
        .map(|index| {
            if paths[index].ends_with(".neoil") {
                return Err("--object-root requires a compiled metadata artifact".to_owned());
            }
            let module = texts[index].decode()?;
            let roots = module
                .types
                .iter()
                .enumerate()
                .filter(|(_, ty)| ty.name == "System.Object")
                .collect::<Vec<_>>();
            if roots.len() != 1 {
                return Err(
                    "Object root artifact must contain exactly one System.Object declaration"
                        .to_owned(),
                );
            }
            Ok(neoclr::metadata::TypeDefId {
                module: module.name,
                revision: module.revision,
                index: u32::try_from(roots[0].0)
                    .map_err(|_| "Object root type index exceeds supported range".to_owned())?,
            })
        })
        .transpose()?;
    let (modules, program) = if paths.len() == 1 && system_path.is_none() {
        // Preserve standalone System assembly/analysis and existing single-input behavior.
        let module = if paths[0].ends_with(".neo") {
            neoclr::frontend::compile_named(texts[0].text()?, paths[0])
        } else if command == "assemble" || paths[0].ends_with(".neoil") {
            assemble(texts[0].text()?)
        } else {
            texts[0].load()
        }
        .map_err(|e| e.to_string())?;
        let program = neoclr::LoadedProgram::new(&module).map_err(|e| e.to_string())?;
        (vec![module], program)
    } else {
        let system = if let Some(path) = system_path {
            let text = read(path)?;
            if path.ends_with(".neoil") {
                assemble(text.text()?).map_err(|e| e.to_string())
            } else if object_root.is_some() {
                text.decode()
            } else {
                text.load().map_err(|e| e.to_string())
            }?
        } else {
            neoclr::library::system()
                .map_err(|e| e.to_string())?
                .clone()
        };
        let inputs: Vec<_> = texts
            .iter()
            .enumerate()
            .map(|(index, input)| {
                input.module_input(
                    (command == "assemble" && index == 0) || paths[index].ends_with(".neoil"),
                )
            })
            .collect::<Result<Vec<_>, _>>()?;
        let modules = if let Some(root) = &object_root {
            neoclr::assembler::read_modules_with_object_root(&inputs, &system, root)
        } else {
            neoclr::assembler::read_modules(&inputs, &system)
        }
        .map_err(|e| e.to_string())?;
        let program = if let Some(root) = &object_root {
            neoclr::LoadedProgram::with_modules_and_object_root(
                &modules[0],
                &system,
                &modules[1..],
                root,
            )
        } else {
            neoclr::LoadedProgram::with_modules(&modules[0], &system, &modules[1..])
        }
        .map_err(|e| e.to_string())?;
        (modules, program)
    };
    let module = &modules[0];
    match command {
        "debug" => debug_terminal::run(
            program,
            paths[0],
            texts[0].text().unwrap_or(""),
            guest_arguments,
        ),
        "assemble" => {
            let output = &args[2];
            let image = if output_format == Some("neox") {
                program.verify().map_err(|e| e.to_string())?;
                neoclr::metadata_container::write_module(module).map_err(|e| e.to_string())?
            } else {
                serde_json::to_vec_pretty(module).map_err(|e| e.to_string())?
            };
            // Validate everything before creating the one requested artifact; preserve no-overwrite behavior.
            let mut file = fs::OpenOptions::new()
                .write(true)
                .create_new(true)
                .open(output)
                .map_err(|e| format!("Cannot create {output}: {e}"))?;
            file.write_all(&image).map_err(|e| e.to_string())?;
            Ok(vec![format!("Assembled {} -> {output}", module.name)])
        }
        "check" => Ok(vec![format!(
            "{}: metadata valid (execution types checked at runtime)",
            module.name
        )]),
        "verify" => {
            let report = program.verify().map_err(|e| e.to_string())?;
            let maximum = report
                .functions
                .iter()
                .map(|f| f.maximum_stack)
                .max()
                .unwrap_or(0);
            Ok(vec![format!(
                "{}: typed-stack/control-flow verification passed ({} IL functions; maximum stack {maximum}; runtime value checks remain)",
                module.name,
                report.functions.len()
            )])
        }
        _ => {
            // SAFETY: CLI run treats the user-selected program and native imports as trusted code.
            let execution = unsafe {
                program.run_with_native(ExecutionOptions {
                    garbage_collector: garbage_collector.unwrap_or_default(),
                    child_processes: Some(Default::default()),
                    arguments: guest_arguments,
                    limits: neoclr::Limits {
                        array_elements: array_element_limit
                            .unwrap_or(neoclr::Limits::default().array_elements),
                        array_bytes: array_byte_limit
                            .unwrap_or(neoclr::Limits::default().array_bytes),
                        instructions: instruction_limit
                            .unwrap_or(neoclr::Limits::default().instructions),
                        ..neoclr::Limits::default()
                    },
                    console: Some(std::sync::Arc::new(StdioConsole)),
                    ..ExecutionOptions::default()
                })
            }
            .map_err(|fault| {
                if fault.stack_trace.is_none() {
                    // Preserve detailed loader/verifier diagnostics before execution.
                    return fault.to_string();
                }
                let diagnostic = fault.diagnostic().to_string();
                diagnostic
                    .strip_suffix('\n')
                    .unwrap_or(&diagnostic)
                    .to_owned()
            })?;
            if gc_stats {
                let stats = execution.heap.statistics();
                writeln!(
                    io::stderr().lock(),
                    "GC: allocated={} live={} peak={} collections={} reclaimed={}",
                    stats.allocated_objects,
                    stats.live_objects,
                    stats.peak_objects,
                    stats.collections,
                    stats.reclaimed_objects
                )
                .map_err(|error| format!("GC diagnostics output failed: {error}"))?;
            }
            if gc_events {
                for event in execution.heap.collection_events() {
                    writeln!(
                        io::stderr().lock(),
                        "GC #{} {:?}: roots={} before={} after={} reclaimed={}",
                        event.sequence,
                        event.reason,
                        event.roots,
                        event.before,
                        event.after,
                        event.reclaimed
                    )
                    .map_err(|error| format!("GC diagnostics output failed: {error}"))?;
                }
            }
            if show_result {
                writeln!(io::stderr().lock(), "=> {:?}", execution.value)
                    .map_err(|error| format!("Result diagnostics output failed: {error}"))?;
            }
            if let neoclr::Value::Int32(value) = execution.value {
                *exit_status = value;
            }
            Ok(execution.output)
        }
    }
}

fn main() -> ExitCode {
    let mut args: Vec<_> = env::args().skip(1).collect();
    let path_index = usize::from(args.first().is_some_and(|arg| arg == "--interpreter"));
    if let Some(path) = args.get(path_index).filter(|path| !path.starts_with('-')) {
        let extension = std::path::Path::new(path)
            .extension()
            .and_then(|ext| ext.to_str());
        if extension.is_some_and(|ext| {
            ["dll", "exe", "neox"]
                .iter()
                .any(|kind| ext.eq_ignore_ascii_case(kind))
        }) {
            args.insert(0, "run".into());
        }
    }
    let mut exit_status = 0;
    match execute(&args, &mut exit_status) {
        Ok(lines) => {
            let mut stdout = io::stdout().lock();
            for line in lines {
                if let Err(error) = writeln!(stdout, "{line}") {
                    eprintln!("Output failed: {error}");
                    return ExitCode::from(2);
                }
            }
            drop(stdout);
            std::process::exit(exit_status)
        }
        Err(message) => {
            eprintln!("{message}");
            ExitCode::FAILURE
        }
    }
}
