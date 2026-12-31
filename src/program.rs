//! Immutable resolved metadata shared by execution and analysis.
use crate::{
    Execution, ExecutionOptions, Fault, Module, TypeIdentity, Verification, metadata::Type,
};

/// A validated, linked metadata snapshot with calls bound before specialization.
///
/// Loading does not perform typed verification or execute code. Each execution owns
/// fresh frames, allocations, output, and native-library state. This Rust API is not
/// a stable native hosting ABI or a serialized artifact format. An explicitly supplied
/// host console may share external I/O state across executions.
#[derive(Debug)]
pub struct LoadedProgram {
    module: Module,
}

impl LoadedProgram {
    /// Prepare an application with bundled System, or prepare System alone for analysis.
    pub fn new(module: &Module) -> Result<Self, Fault> {
        if module.name == "System" {
            crate::vm::validate(module)?;
            let mut module = module.clone();
            module.normalize_definition_ids()?;
            let mut module = crate::scope::normalize_module(&module, &module)?;
            crate::library::bind_member_references(&mut module)?;
            Ok(Self { module })
        } else {
            Self::with_library(module, crate::library::system()?)
        }
    }

    /// Prepare an application with an explicitly supplied System artifact.
    pub fn with_library(module: &Module, library: &Module) -> Result<Self, Fault> {
        Ok(Self {
            module: crate::library::link(module, library)?,
        })
    }

    /// Prepare an explicit load set. Additional modules must have unique names and
    /// no entry points. Symbol lookup uses one shared namespace, except matching
    /// InternalCall declarations retain their module identities and local binding.
    pub fn with_modules(
        module: &Module,
        library: &Module,
        dependencies: &[Module],
    ) -> Result<Self, Fault> {
        Ok(Self {
            module: crate::library::link_modules(module, library, dependencies)?,
        })
    }

    /// Prepare a load set with a host-selected runtime Object root.
    ///
    /// `object_root` is an exact module/revision/type-row identity in System or an
    /// explicitly supplied dependency, never the application. It must identify a
    /// public, abstract, fieldless, nongeneric root class named System.Object with
    /// public concrete virtual ToString, Equals and GetHashCode slots. Duplicate
    /// roots, wrong identities and incomplete/incompatible slots fail loading.
    /// Selection is not serialized and does not mutate the input artifacts. System
    /// may depend on supplied modules in this mode; all its uses are validated.
    /// This does not perform typed verification or execute the program.
    pub fn with_modules_and_object_root(
        module: &Module,
        library: &Module,
        dependencies: &[Module],
        object_root: &crate::metadata::TypeDefId,
    ) -> Result<Self, Fault> {
        Ok(Self {
            module: crate::library::link_modules_with_object_root(
                module,
                library,
                dependencies,
                Some(object_root),
            )?,
        })
    }

    /// Analyze the already-bound metadata without executing code.
    pub fn verify(&self) -> Result<Verification, Fault> {
        crate::verifier::analyze(&self.module)
    }

    /// Consuming diagnostic on a private, already verified snapshot. The stripped
    /// module never enters execution. Keep each subject separate from its row.
    #[doc(hidden)]
    pub fn audit_jit_entry_declarations(
        mut self,
        app_methods: usize,
        log_literal: &str,
    ) -> Result<serde_json::Value, Fault> {
        use crate::metadata::{Function, Instruction as Op};
        use serde_json::json;
        let module = &mut self.module;
        let effects = |m: &Module, f: &Function| {
            crate::verifier::instruction_effects(m, f).map(|rows| {
                rows.into_iter()
                    .map(|r| r.map(|e| (e.pops, e.pushes, e.receiver)))
                    .collect::<Vec<_>>()
            })
        };
        let subjects = module.with_metadata_lookups(|m| {
            m.functions
                .iter()
                .take(app_methods)
                .filter(|f| {
                    f.name == m.entry
                        || f.origin.as_ref().is_some_and(|o| o.name == "Main")
                        || f.body
                            .iter()
                            .any(|op| matches!(op, Op::String(text) if text == log_literal))
                })
                .map(|f| Ok((f.clone(), effects(m, f)?)))
                .collect::<Result<Vec<_>, Fault>>()
        })?;
        let source_instructions: usize = module.functions.iter().map(|f| f.body.len()).sum();
        for f in &mut module.functions {
            f.body = Vec::new();
        }
        let labels: std::collections::HashMap<_, _> = module
            .functions
            .iter()
            .filter_map(|f| Some((f.definition.as_ref()?, f.origin.as_ref()?.name.as_str())))
            .collect();
        let rows = module.with_metadata_lookups(|m| subjects.iter().map(|(f, expected)| {
            let actual = effects(m, f)?;
            if &actual != expected {
                return Err(Fault::new("declaration-only verification changed an instruction effect"));
            }
            let calls = f.body.iter().enumerate().filter_map(|(pc, op)| {
                let (kind, target) = match op {
                    Op::Call(t) => ("direct", t), Op::Construct(t) => ("construct", t),
                    Op::CallVirtual(t) => ("virtual", t), Op::CallSelf {target: t,..} => ("self", t),
                    Op::BindFunction {target: t,..} => ("bind", t), _ => return None,
                };
                Some(json!({"pc":pc,"kind":kind,"name":target.name,"display":target.definition.as_ref().and_then(|id| labels.get(id)),
                    "definition":target.definition,
                    "generic_arguments":target.generic_arguments,"owner":target.owner}))
            }).collect::<Vec<_>>();
            Ok(json!({"entry": f.name == m.entry, "name": f.name, "origin": f.origin,
                "instructions": f.body.len(), "first_log_literal_pc": f.body.iter().position(|op| matches!(op, Op::String(text) if text == log_literal)), "reachable_effects": actual.iter().flatten().count(),
                "calls": calls}))
        }).collect::<Result<Vec<_>, Fault>>())?;
        if !rows.iter().any(|f| f["entry"] == true) {
            return Err(Fault::new("missing managed entry in declaration audit"));
        }
        Ok(
            json!({"method_rows":module.functions.len(),"type_rows":module.types.len(),
            "source_instructions_removed":source_instructions,"callee_instructions":0,"subjects":rows}),
        )
    }

    /// Resolve a closed signature in this snapshot, without relinking.
    pub fn resolve_type_identity(&self, ty: &Type) -> Result<TypeIdentity, Fault> {
        crate::type_identity::resolve(&self.module, ty)
    }

    /// Describe a type without granting construction, invocation, or mutation rights.
    pub fn describe_type(&self, ty: &Type) -> Result<crate::type_identity::TypeDescriptor, Fault> {
        crate::type_identity::describe_host(&self.module, ty)
    }

    /// Resolve a closed type in this snapshot and calculate its explicit target layout.
    pub fn layout_of(
        &self,
        ty: &Type,
        target: crate::memory::TargetLayout,
    ) -> Result<crate::memory::Layout, Fault> {
        let ty = crate::scope::normalize_type(&self.module, ty)?;
        crate::vm::check_type(&ty, &self.module)?;
        crate::references::check_type(&self.module, &self.module, &ty)?;
        crate::memory::layout_for(&self.module, &ty, target)
    }

    /// Build a conservative closed call graph from explicit roots without executing code.
    /// The limit counts distinct definition/closed-owner instantiations, including imports.
    pub fn analyze_reachability(
        &self,
        roots: &[crate::metadata::FunctionRef],
        max_functions: usize,
    ) -> Result<crate::Reachability, Fault> {
        crate::reachability::analyze(&self.module, roots, max_functions)
    }

    /// Resolve a closed IL function with validated owned inputs.
    /// The returned handle borrows this immutable program and needs no entry point.
    pub fn resolve_function(
        &self,
        target: &crate::metadata::FunctionRef,
    ) -> Result<LoadedFunction<'_>, Fault> {
        let mut target = target.clone();
        if let Some(owner) = &mut target.owner {
            *owner = crate::scope::normalize_type(&self.module, owner)?;
            crate::vm::check_type(owner, &self.module)?;
        }
        for parameter in target
            .parameters
            .iter_mut()
            .chain(&mut target.generic_arguments)
        {
            *parameter = crate::scope::normalize_type(&self.module, parameter)?;
            crate::vm::check_type(parameter, &self.module)?;
        }
        crate::references::check_call(&self.module, &self.module, &target)?;
        let function = crate::vm::resolve(&self.module, &target)?;
        crate::access::check_call(&self.module, None, &function)?;
        crate::access::check_signature(&self.module, None, &function)?;
        if function.is_abstract
            || function.is_internal_call()
            || function.pinvoke.is_some()
            || crate::interfaces::is_contract(&self.module, &function)
            || crate::function_objects::is_contract(&self.module, &function)
        {
            return Err(Fault::new(
                "host invocation currently requires an IL function; use an IL wrapper for native declarations",
            ));
        }
        let inputs = crate::input::resolve(&self.module, &function.argument_types())?;
        let definition = function
            .definition
            .clone()
            .ok_or_else(|| Fault::new("missing resolved function identity"))?;
        Ok(LoadedFunction {
            program: self,
            function,
            definition,
            inputs,
        })
    }

    /// Execute the entry point with fresh state and native imports disabled.
    pub fn run(&self, options: impl Into<ExecutionOptions>) -> Result<Execution, Fault> {
        self.check_entry()?;
        crate::vm::interpret(&self.module, options.into(), None)
    }

    /// Execute the entry point with fresh state and native imports enabled.
    ///
    /// # Safety
    /// Every executed native declaration must match its exported C ABI signature.
    /// Native code and library initializers/destructors must uphold pointer validity,
    /// allocation lifetimes, and Rust's memory safety requirements. Guest metadata
    /// alone cannot establish these guarantees. The caller must trust the code.
    /// Call-scoped callbacks must finish on the calling thread before native return;
    /// native code must not retain, free or return their entry pointers. Returned
    /// native callables and their state must remain valid while wrappers live.
    pub unsafe fn run_with_native(
        &self,
        options: impl Into<ExecutionOptions>,
    ) -> Result<Execution, Fault> {
        self.check_entry()?;
        crate::vm::interpret(
            &self.module,
            options.into(),
            Some(crate::interop::NativeLibraries::default()),
        )
    }

    fn check_entry(&self) -> Result<(), Fault> {
        if self.module.entry.is_empty() {
            return Err(Fault::new(
                "cannot execute a library without an entry point",
            ));
        }
        Ok(())
    }
}

/// A resolved IL function belonging to one immutable program snapshot.
#[derive(Debug)]
pub struct LoadedFunction<'program> {
    program: &'program LoadedProgram,
    function: crate::metadata::Function,
    definition: crate::metadata::MemberId,
    inputs: Vec<crate::input::Input>,
}

impl LoadedFunction<'_> {
    pub fn definition(&self) -> &crate::metadata::MemberId {
        &self.definition
    }
    /// The explicit copied receiver type, or None for static functions.
    pub fn receiver_type(&self) -> Option<&Type> {
        if self.function.instance {
            self.function.owner.as_ref()
        } else {
            None
        }
    }

    /// Declared parameters, excluding the instance receiver.
    pub fn parameters(&self) -> &[Type] {
        &self.function.parameters
    }
    /// Whether guest calls produce an evaluation-stack value.
    pub fn has_return_value(&self) -> bool {
        !self.function.no_result
    }

    pub fn returns(&self) -> &Type {
        &self.function.returns
    }

    /// Invoke with validated owned storage values and fresh guest state.
    pub fn invoke(
        &self,
        arguments: Vec<crate::Value>,
        options: impl Into<ExecutionOptions>,
    ) -> Result<Execution, Fault> {
        let arguments = self.import_arguments(None, arguments)?;
        crate::vm::interpret_function(
            &self.program.module,
            self.function.clone(),
            arguments,
            options.into(),
            None,
        )
    }

    /// Invoke with fresh state and native imports enabled.
    ///
    /// # Safety
    /// Native declarations must match their exported C ABI signatures. Native code
    /// and library initializers/destructors must uphold pointer validity, allocation
    /// lifetimes, and Rust's memory safety requirements. The caller must trust the code.
    /// The call-scoped callback and returned-callable lifetime requirements of
    /// [`LoadedProgram::run_with_native`] also apply.
    pub unsafe fn invoke_with_native(
        &self,
        arguments: Vec<crate::Value>,
        options: impl Into<ExecutionOptions>,
    ) -> Result<Execution, Fault> {
        let arguments = self.import_arguments(None, arguments)?;
        crate::vm::interpret_function(
            &self.program.module,
            self.function.clone(),
            arguments,
            options.into(),
            Some(crate::interop::NativeLibraries::default()),
        )
    }

    /// Invoke an instance method with an owned receiver snapshot and fresh state.
    /// Changes to `this` do not update a value retained by the caller.
    pub fn invoke_instance(
        &self,
        receiver: crate::Value,
        arguments: Vec<crate::Value>,
        options: impl Into<ExecutionOptions>,
    ) -> Result<Execution, Fault> {
        let arguments = self.import_arguments(Some(receiver), arguments)?;
        crate::vm::interpret_function(
            &self.program.module,
            self.function.clone(),
            arguments,
            options.into(),
            None,
        )
    }

    /// Invoke an instance method with an owned receiver and native imports enabled.
    ///
    /// # Safety
    /// Native declarations must match their exported C ABI signatures. Native code
    /// and library initializers/destructors must uphold pointer validity, allocation
    /// lifetimes, and Rust's memory safety requirements. The caller must trust the code.
    /// The call-scoped callback and returned-callable lifetime requirements of
    /// [`LoadedProgram::run_with_native`] also apply.
    pub unsafe fn invoke_instance_with_native(
        &self,
        receiver: crate::Value,
        arguments: Vec<crate::Value>,
        options: impl Into<ExecutionOptions>,
    ) -> Result<Execution, Fault> {
        let arguments = self.import_arguments(Some(receiver), arguments)?;
        crate::vm::interpret_function(
            &self.program.module,
            self.function.clone(),
            arguments,
            options.into(),
            Some(crate::interop::NativeLibraries::default()),
        )
    }

    fn import_arguments(
        &self,
        receiver: Option<crate::Value>,
        arguments: Vec<crate::Value>,
    ) -> Result<Vec<crate::Value>, Fault> {
        let fault = |message| Fault {
            code: crate::FaultCode::RuntimeError,
            message,
            function: Some(self.function.name.clone()),
            instruction: None,
            stack_trace: None,
        };
        if receiver.is_some() != self.function.instance {
            return Err(fault(if self.function.instance {
                "instance invocation requires an explicit receiver".into()
            } else {
                "static invocation does not accept a receiver".into()
            }));
        }
        if arguments.len() != self.function.parameters.len() {
            return Err(fault(format!(
                "invocation expected {} arguments, got {}",
                self.function.parameters.len(),
                arguments.len()
            )));
        }
        let mut schemas = self.inputs.iter();
        let mut imported = Vec::with_capacity(self.inputs.len());
        if let Some(receiver) = receiver {
            let schema = schemas
                .next()
                .ok_or_else(|| fault("missing receiver schema".into()))?;
            imported.push(
                schema
                    .import(&self.program.module, receiver)
                    .map_err(|error| fault(format!("invocation receiver: {}", error.message)))?,
            );
        }
        for (index, (value, schema)) in arguments.into_iter().zip(schemas).enumerate() {
            imported.push(
                schema
                    .import(&self.program.module, value)
                    .map_err(|error| {
                        fault(format!("invocation argument {index}: {}", error.message))
                    })?,
            );
        }
        Ok(imported)
    }
}
