mod arrays;
#[doc(hidden)]
pub mod cli_support;
pub mod dynamic_access;
// Checked opaque memory views; native backend lowering remains separate.
mod memory_view_contract;
mod memory_view_services;
#[allow(dead_code)]
mod memory_views;
pub use memory_views::MemoryView;
pub mod assembler;
pub mod cil;
mod cli_metadata;
mod compositions;
mod constraints;
mod enums;
pub mod metadata_container;
mod native_binary;
pub mod pe;
mod runtime_lookup;
mod self_types;
mod union_metadata;
pub use assembler::assemble;
mod access;
pub mod child_process;
mod clock;
mod console;
pub mod debugger;
mod execution;
mod friend_access;
mod path;
mod time_zone_rules;
mod time_zones;
pub use console::{
    Console, ConsoleCapabilities, StdioConsole, TerminalInput, TerminalOptions, TerminalRead,
};
pub mod frontend;
pub mod function_invocation;
mod function_objects;
mod gc;
mod shared_heap;
// Internal native submission is tested before connecting guest VM safepoints.
#[allow(dead_code)]
mod task_work;
pub use function_objects::FunctionObject as Function;
mod inheritance;
mod initialization;
mod input;
mod interfaces;
mod slots;
mod variance;
pub use execution::{CancellationToken, ExecutionOptions};
pub use gc::{CollectionEvent, CollectionReason, GarbageCollector, GcStatistics, ManagedHeap};
pub use slots::SlotReference;
mod char_categories;
mod cryptography;
mod file_append;
mod file_io;
mod file_streams;
mod intrinsic_objects;
pub mod library;
mod math;
pub mod memory;
pub mod metadata;
mod native;
mod numeric_format_core;
mod numeric_parse;
mod object_identity;
mod object_root;
mod parameter_defaults;
mod program;
mod reachability;
mod references;
mod reflection;
mod reflection_arrays;
mod reflection_collections;
mod reflection_enums;
mod reflection_execution;
mod reflection_members;
mod reflection_properties;
mod reflection_source;
mod string_case_folding;
mod string_casing;
mod string_casing_data;
mod string_casing_kernel;
mod string_comparison;
mod string_normalization;
mod string_normalization_data;
mod tls;
#[doc(hidden)]
pub mod value_defaults;
pub use reachability::{FunctionImplementation, Reachability, ReachableCall, ReachableFunction};
mod scope;
mod services;
mod stack_trace;
mod static_storage;
mod string_interning;
mod string_value;
mod type_initialization;
pub use services::{MissingService, RuntimeService, ServiceUse};
#[doc(hidden)]
pub use stack_trace::diagnostic_function_name;
pub use stack_trace::{CodeLocation, StackFrame, StackTrace};
pub use string_value::StringValue;
#[cfg(feature = "experimental-entry-tier")]
#[doc(hidden)]
pub mod entry_tier;
#[cfg(all(feature = "experimental-framework-facts", target_os = "macos"))]
#[doc(hidden)]
pub mod framework_facts;
#[cfg(all(feature = "experimental-framework-facts", target_os = "macos"))]
mod identity_audit;
mod invocation;
mod invocation_budget;
mod invocation_terminal;
mod invocation_work;
mod tuple_signature;
mod type_identity;
mod type_relationships;
pub mod value;
mod vm;
mod workers;

pub use type_identity::{
    TypeDescriptor, TypeIdentity, resolve_type_identity, resolve_type_identity_with_library,
};

pub use metadata::Module;
pub use program::{LoadedFunction, LoadedProgram};
pub use value::Value;
pub use vm::{Execution, Limits, run, run_with_library, run_with_native};

mod fault_diagnostic;
pub use fault_diagnostic::FaultDiagnostic;
mod fault_code;
pub use fault_code::FaultCode;

/// A terminal runtime/loader failure. Guest code cannot catch a Fault.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Fault {
    /// Runtime-assigned classification; independent of the diagnostic message.
    pub code: FaultCode,
    pub message: String,
    pub function: Option<String>,
    pub instruction: Option<usize>,
    /// Owned execution frames; absent for loading, verification, and host input faults.
    pub stack_trace: Option<StackTrace>,
}

impl Fault {
    pub(crate) fn with_stack_trace(mut self, trace: StackTrace) -> Self {
        if let Some(frame) = trace.frames.first() {
            self.function = Some(frame.function.name.clone());
            let CodeLocation::IlInstruction(index) = frame.location;
            self.instruction = Some(index);
        }
        self.stack_trace = Some(trace);
        self
    }

    pub(crate) fn new(message: impl Into<String>) -> Self {
        Self::coded(FaultCode::RuntimeError, message)
    }

    pub(crate) fn coded(code: FaultCode, message: impl Into<String>) -> Self {
        Self {
            code,
            message: message.into(),
            function: None,
            instruction: None,
            stack_trace: None,
        }
    }
}

impl std::fmt::Display for Fault {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Fault: {} [code={}]", self.message, self.code)?;
        if let (Some(function), Some(instruction)) = (&self.function, self.instruction) {
            write!(f, " at {function}:{instruction}")?;
        }
        if let Some(trace) = &self.stack_trace {
            write!(f, "{trace}")?;
        }
        Ok(())
    }
}

pub fn load(source: &str) -> Result<Module, Fault> {
    let module = decode_module(source)?;
    vm::validate(&module)?;
    Ok(module)
}

pub(crate) fn decode_module(source: &str) -> Result<Module, Fault> {
    let value: serde_json::Value = serde_json::from_str(source)
        .map_err(|error| Fault::new(format!("invalid module: {error}")))?;
    if !matches!(value.get("format").and_then(|v| v.as_u64()), Some(5 | 6)) {
        return Err(Fault::new(
            "unsupported module format (expected 5 or 6); reassemble source",
        ));
    }
    serde_json::from_value(value).map_err(|error| Fault::new(format!("invalid module: {error}")))
}

/// Load a JSON artifact set with bundled System. First artifact is the root;
/// remaining artifacts are dependencies. Returns validated source modules in order.
pub fn load_modules(sources: &[&str]) -> Result<Vec<Module>, Fault> {
    let inputs: Vec<_> = sources
        .iter()
        .map(|source| assembler::ModuleInput::Json(source))
        .collect();
    assembler::read_modules(&inputs, library::system()?)
}

mod numeric;

mod floating;

mod checked;

pub mod interop;

pub mod verifier;
pub use verifier::{Verification, verify, verify_with_library};

pub mod source;

pub mod metadata_origin;

mod assembly_info;

mod metadata_tokens;

// Research harness: real tracing-heap ownership without a public I/O service.
#[cfg(test)]
#[path = "../docs/experiments/external-io-progress/gc_probe.rs"]
mod external_io_gc_probe;

#[cfg(test)]
#[path = "../docs/experiments/socket-completion/vm_probe.rs"]
mod socket_vm_probe;

mod runtime_async;
mod scheduler;
mod timers;

mod socket_io;

mod name_resolution;

#[cfg(feature = "native-metadata")]
#[doc(hidden)]
pub mod native_metadata;

// Isolated branch experiment: never admits compound guest signatures in product builds.
#[cfg(test)]
#[path = "../docs/experiments/structural-compositions/runtime_probe.rs"]
mod structural_compositions_probe;

mod string_lines;

mod string_search;

mod environment_platform;

/// Materialization of boxed argument implementations for dependent function methods.
pub mod function_interop;

#[cfg(all(target_os = "macos", feature = "experimental-framework-facts"))]
mod warm_profile;

/// Cranelift host ABI supported by the on-demand execution policy.
pub fn demand_jit_host_triple() -> Option<&'static str> {
    if cfg!(all(
        target_os = "linux",
        target_arch = "x86_64",
        target_env = "gnu"
    )) {
        Some("x86_64-unknown-linux-gnu")
    } else if cfg!(all(target_os = "macos", target_arch = "aarch64")) {
        Some("aarch64-apple-darwin")
    } else if cfg!(all(
        target_os = "windows",
        target_arch = "x86_64",
        target_env = "msvc"
    )) {
        Some("x86_64-pc-windows-msvc")
    } else {
        None
    }
}
