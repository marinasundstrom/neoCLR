//! Experimental threaded native tier. A native continuation uses the same traced
//! slots, initialization, scheduler and managed call ABI as the source execution host.
use cranelift_codegen::{
    ir::{AbiParam, InstBuilder, types},
    isa, settings,
    settings::Configurable,
};
use cranelift_frontend::{FunctionBuilder, FunctionBuilderContext, Switch};
use cranelift_jit::{JITBuilder, JITModule};
use cranelift_module::{Linkage, Module as _};
use neoclr::{
    Module,
    entry_tier::{Body, Service, Tier},
    metadata::{Function, FunctionRef, Instruction as Op},
};
use std::{
    cell::RefCell,
    collections::{HashMap, HashSet},
    rc::Rc,
};

#[path = "demand_scalar.rs"]
mod scalar;
type ScalarFn = unsafe extern "C" fn(i32, i32, i32) -> i32;
type Error = Box<dyn std::error::Error>;
type Callback = extern "C" fn(*mut Bridge<'_>, i64, i64) -> i64;
type Resume = unsafe extern "C" fn(i64, *mut Bridge<'_>, Callback);
enum Operand {
    Instruction(Op),
    Call(Rc<BoundCall>),
}
struct Bridge<'a> {
    operands: &'a [Operand],
    service: &'a mut dyn FnMut(Service<'_>) -> i64,
    panic: Option<Box<dyn std::any::Any + Send>>,
}
extern "C" fn invoke(ctx: *mut Bridge<'_>, kind: i64, arg: i64) -> i64 {
    // The JIT passes back the unique stack borrow supplied by step, synchronously.
    let ctx = unsafe { &mut *ctx };
    if ctx.panic.is_some() {
        return 0;
    }
    match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| match kind {
        0 => match &ctx.operands[arg as usize] {
            Operand::Instruction(op) => (ctx.service)(Service::Instruction(op)),
            Operand::Call(call) => (ctx.service)(Service::Call(call)),
        },
        1 => (ctx.service)(Service::PopCondition),
        2 => (ctx.service)(Service::Instruction(&Op::Branch(arg as usize))),
        3 => (ctx.service)(Service::Instruction(&Op::Arg(arg as usize))),
        4 => (ctx.service)(Service::Instruction(&Op::Int(arg as i32))),
        _ => unreachable!("invalid native service"),
    })) {
        Ok(value) => value,
        Err(panic) => {
            ctx.panic = Some(panic);
            0
        }
    }
}

struct CodeArena(RefCell<Option<JITModule>>, std::cell::Cell<bool>);
impl Drop for CodeArena {
    fn drop(&mut self) {
        if let Some(module) = self.0.get_mut().take() {
            // Every Published continuation holds an Rc to this arena.
            unsafe {
                module.free_memory();
            }
        }
    }
}

struct Published {
    scalar: Option<(
        ScalarFn,
        std::collections::BTreeMap<usize, neoclr::entry_tier::ScalarBlock>,
    )>,
    resume: Resume,
    operands: Vec<Operand>,
    _code: Rc<CodeArena>,
}
impl Body for Published {
    fn scalar_block(&self, pc: usize) -> Option<&neoclr::entry_tier::ScalarBlock> {
        self.scalar.as_ref()?.1.get(&pc)
    }
    fn scalar_result(&self, pc: usize, a: i32, b: i32) -> i32 {
        // The arena owns this finalized pure function with three I4 parameters.
        unsafe { (self.scalar.as_ref().unwrap().0)(pc as i32, a, b) }
    }
    fn step(&self, pc: usize, service: &mut dyn FnMut(Service<'_>) -> i64) {
        let mut ctx = Bridge {
            operands: &self.operands,
            service,
            panic: None,
        };
        // Finalized code is owned by _code. PC has passed the frame's bounds check.
        unsafe {
            (self.resume)(pc as i64, &mut ctx, invoke);
        }
        if self._code.1.replace(false) {
            eprintln!("MANAGED_ENTRY first native continuation returned");
        }
        if let Some(panic) = ctx.panic {
            std::panic::resume_unwind(panic);
        }
    }
}

/// One admission belongs to an exact immutable resolved function in this load.
type FrameAdmission = (std::rc::Weak<Function>, Option<Rc<dyn Body>>);
struct State {
    trace: bool,
    admissions: Vec<Option<FrameAdmission>>,
    code: Rc<CodeArena>,
    bodies: HashMap<Vec<u8>, Option<Rc<dyn Body>>>,
    descriptors: HashMap<Vec<u8>, Rc<BoundCall>>,
    dispatch: HashSet<(FunctionRef, Vec<u8>)>,
    compiled: usize,
    direct_scalar: bool,
    promotion_after: Option<usize>,
    include_nonleaf: bool,
    warming: HashMap<Vec<u8>, usize>,
    materialized: HashSet<Vec<u8>>,
}
impl State {
    fn admission_slot(&mut self, f: &Rc<Function>) -> &mut Option<FrameAdmission> {
        if self.admissions.is_empty() {
            self.admissions.resize_with(1024, || None);
        }
        let address = Rc::as_ptr(f) as usize;
        let slot = ((address >> 4) ^ (address >> 14)) & 1023;
        &mut self.admissions[slot]
    }
    fn snapshot(&self) {
        if !self.trace {
            return;
        }
        eprintln!(
            "ENTRY_COUNTS {} {} {} {} {}",
            self.descriptors.len(),
            self.bodies.len(),
            self.dispatch.len(),
            self.compiled,
            self.materialized.len()
        );
    }
    fn publish(&mut self, f: &Function) -> Result<Rc<dyn Body>, Error> {
        let mut arena = self.code.0.borrow_mut();
        let module = arena.as_mut().expect("live JIT arena");
        let ptr = module.target_config().pointer_type();
        let mut ctx = module.make_context();
        for ty in [types::I64, ptr, ptr] {
            ctx.func.signature.params.push(AbiParam::new(ty));
        }
        let id = module.declare_function(
            &format!("admitted_{}", self.compiled),
            Linkage::Local,
            &ctx.func.signature,
        )?;
        let mut fbctx = FunctionBuilderContext::new();
        let mut b = FunctionBuilder::new(&mut ctx.func, &mut fbctx);
        let entry = b.create_block();
        b.append_block_params_for_function_params(entry);
        b.switch_to_block(entry);
        let args = b.block_params(entry).to_vec();
        let mut sig = module.make_signature();
        for ty in [ptr, types::I64, types::I64] {
            sig.params.push(AbiParam::new(ty));
        }
        sig.returns.push(AbiParam::new(types::I64));
        let sig = b.import_signature(sig);
        let service = |b: &mut FunctionBuilder, kind, value| {
            let kind = b.ins().iconst(types::I64, kind);
            let value = b.ins().iconst(types::I64, value);
            let call = b.ins().call_indirect(sig, args[2], &[args[1], kind, value]);
            b.inst_results(call)[0]
        };
        let mut switch = Switch::new();
        let blocks: Vec<_> = (0..f.body.len())
            .map(|pc| {
                let block = b.create_block();
                switch.set_entry(pc as u128, block);
                block
            })
            .collect();
        let done = b.create_block();
        switch.emit(&mut b, args[0], done);
        let mut operands = Vec::new();
        for (op, block) in f.body.iter().zip(blocks) {
            b.switch_to_block(block);
            match op {
                Op::BranchTrue(to) | Op::BranchFalse(to) => {
                    let condition = service(&mut b, 1, 0);
                    let taken = b.create_block();
                    let (yes, no) = if matches!(op, Op::BranchTrue(_)) {
                        (taken, done)
                    } else {
                        (done, taken)
                    };
                    b.ins().brif(condition, yes, &[], no, &[]);
                    b.switch_to_block(taken);
                    service(&mut b, 2, *to as i64);
                }
                Op::Arg(slot) => {
                    service(&mut b, 3, *slot as i64);
                }
                Op::Int(n) => {
                    service(&mut b, 4, i64::from(*n));
                }
                op => {
                    // Preserve the complete bound operand, including producer row,
                    // closed owner, method arguments and function shape at bind sites.
                    let operand = match op {
                        Op::Call(_) | Op::BindFunction { .. } | Op::Construct(_) => {
                            let key = serde_json::to_vec(op)?;
                            Operand::Call(
                                self.descriptors
                                    .get(&key)
                                    .expect("admitted operand")
                                    .clone(),
                            )
                        }
                        _ => Operand::Instruction(op.clone()),
                    };
                    service(&mut b, 0, operands.len() as i64);
                    operands.push(operand);
                }
            }
            b.ins().jump(done, &[]);
        }
        b.switch_to_block(done);
        b.ins().return_(&[]);
        b.seal_all_blocks();
        b.finalize();
        // Diagnostic only. Excludes verification and ordinary continuation IR building.
        static PROFILE_EMISSION: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
        let emission_start = PROFILE_EMISSION
            .get_or_init(|| std::env::var_os("NEOCLR_QUALIFY").is_some())
            .then(std::time::Instant::now);
        module.define_function(id, &mut ctx)?;
        let scalar = if self.direct_scalar {
            scalar::compile(module, self.compiled, &f.body)?
        } else {
            None
        };
        module.finalize_definitions()?;
        if let Some(start) = emission_start {
            eprintln!("NATIVE_EMISSION_NS {}", start.elapsed().as_nanos());
        }
        let scalar = scalar.map(|(id, blocks)| {
            (
                unsafe {
                    std::mem::transmute::<*const u8, ScalarFn>(module.get_finalized_function(id))
                },
                blocks,
            )
        });
        let resume =
            unsafe { std::mem::transmute::<*const u8, Resume>(module.get_finalized_function(id)) };
        self.compiled += 1;
        if std::env::var_os("NEOCLR_PUBLICATION_COUNTS").is_some() {
            eprintln!("DEMAND_COMPILED {}", self.compiled);
        }
        Ok(Rc::new(Published {
            scalar,
            resume,
            operands,
            _code: self.code.clone(),
        }))
    }
}

// A closed managed leaf needs no new call, dispatch or exception ABI. Keep
// its operands in traced slots and use the ordinary checked instruction services.
fn admits_framework_body(f: &Function, include_nonleaf: bool) -> bool {
    if f.definition.is_none() || f.body.is_empty() || f.is_internal_call() || f.pinvoke.is_some() {
        return false;
    }
    include_nonleaf
        || f.body.iter().all(|op| {
            matches!(
                op,
                Op::Arg(_)
                    | Op::Int(_)
                    | Op::Load(_)
                    | Op::Store(_)
                    | Op::Return
                    | Op::Field(_)
                    | Op::SetField(_)
                    | Op::ArrayLength
                    | Op::Equal
                    | Op::Less
                    | Op::Greater
                    | Op::Add
                    | Op::Branch(_)
                    | Op::BranchTrue(_)
                    | Op::BranchFalse(_)
            )
        })
}

struct EntryTier {
    observe_relationships: bool,
    source_only: Option<String>,
    app: String,
    state: RefCell<State>,
}
use neoclr::entry_tier::{BoundCall, identity_for};
impl Tier for EntryTier {
    fn prepare(&self, module: &Module, f: &Rc<Function>) -> Result<Option<Rc<dyn Body>>, String> {
        let app = f
            .definition
            .as_ref()
            .is_some_and(|id| id.module == self.app);
        // A framework method stays in the source tier unless promotion is enabled.
        // No publication key is needed to make that decision.
        if !app && !self.observe_relationships && self.state.borrow().promotion_after.is_none() {
            return Ok(None);
        }
        let reuse = neoclr::entry_tier::reuse_identities();
        if reuse {
            if let Some((weak, body)) = self.state.borrow_mut().admission_slot(f) {
                if weak.as_ptr() == Rc::as_ptr(f) {
                    return Ok(body.clone());
                }
            }
        }
        let key = identity_for("prepare", f);
        if reuse && self.observe_relationships {
            let mut s = self.state.borrow_mut();
            if !s.materialized.contains(&key) {
                s.materialized.insert(key.clone());
                s.snapshot();
            }
        } else {
            self.materialized(f, "prepare-materialized");
        }
        let publish = {
            let mut state = self.state.borrow_mut();
            if let Some(remaining) = state.warming.get_mut(&key) {
                *remaining -= 1;
                if *remaining != 0 {
                    return Ok(None);
                }
                state.warming.remove(&key);
                true
            } else if let Some(body) = state.bodies.get(&key).cloned() {
                if reuse {
                    *state.admission_slot(f) = Some((Rc::downgrade(f), body.clone()));
                }
                return Ok(body);
            } else if app {
                let name = f
                    .origin
                    .as_ref()
                    .map_or(f.name.as_str(), |o| o.name.as_str());
                !f.body.is_empty()
                    && !self
                        .source_only
                        .as_deref()
                        .is_some_and(|s| s == "*" || s == name)
            } else if let Some(after) = state
                .promotion_after
                .filter(|_| admits_framework_body(f, state.include_nonleaf))
            {
                if after > 1 {
                    state.warming.insert(key.clone(), after - 1);
                }
                after == 1
            } else {
                false
            }
        };
        let body = if publish {
            let started = std::time::Instant::now();
            neoclr::entry_tier::verify_closed_body(module, f).map_err(|e| e.to_string())?;
            for op in &f.body {
                if matches!(op, Op::Call(_) | Op::BindFunction { .. } | Op::Construct(_)) {
                    let key = serde_json::to_vec(op).map_err(|e| e.to_string())?;
                    if !self.state.borrow().descriptors.contains_key(&key) {
                        let call = BoundCall::from_verified_operand(module, op)
                            .map_err(|e| e.to_string())?;
                        self.state
                            .borrow_mut()
                            .descriptors
                            .insert(key, Rc::new(call));
                    }
                }
            }
            let body = self
                .state
                .borrow_mut()
                .publish(f)
                .map_err(|e| e.to_string())?;
            if self.state.borrow().trace && !app {
                eprintln!(
                    "FRAMEWORK_PUBLICATION {} {} {}",
                    started.elapsed().as_nanos(),
                    f.body.len(),
                    std::str::from_utf8(&key).expect("JSON method identity")
                );
            } else if self.state.borrow().trace {
                eprintln!(
                    "ENTRY_PUBLISHED {} {} {:?}",
                    f.definition.as_ref().unwrap().index,
                    f.origin
                        .as_ref()
                        .map_or(f.name.as_str(), |o| o.name.as_str()),
                    f.generic_arguments
                );
            }
            Some(body)
        } else {
            None
        };
        let mut state = self.state.borrow_mut();
        // Countdown entries must keep observing calls until publication.
        if reuse && !state.warming.contains_key(&key) {
            *state.admission_slot(f) = Some((Rc::downgrade(f), body.clone()));
        }
        state.bodies.insert(key, body.clone());
        state.snapshot();
        Ok(body)
    }
    fn materialized(&self, method: &Function, operation: &'static str) {
        if !self.observe_relationships {
            return;
        }
        let mut state = self.state.borrow_mut();
        if state.materialized.insert(identity_for(operation, method)) {
            state.snapshot();
        }
    }
    fn dispatch(&self, contract: &FunctionRef, implementation: &Function) {
        if !self.observe_relationships {
            return;
        }
        let mut state = self.state.borrow_mut();
        if state
            .dispatch
            .insert((contract.clone(), identity_for("dispatch", implementation)))
        {
            state.snapshot();
        }
    }
}

fn execution_limit(name: &str, default: usize) -> Result<usize, Error> {
    match std::env::var(name) {
        Ok(value) => Ok(value.parse::<std::num::NonZeroUsize>()?.get()),
        Err(std::env::VarError::NotPresent) => Ok(default),
        Err(error) => Err(error.into()),
    }
}

pub(super) fn run(
    app: &Module,
    dependencies: &[Module],
    root: &str,
    context: Option<&super::linking::RuntimeContext>,
    argv: &[std::ffi::CString],
    trace: bool,
    trusted_imports: bool,
) -> Result<i32, Error> {
    if root != app.entry {
        return Err("demand entry requires the declared application entry".into());
    }
    let (program, _, _) = super::linking::verified_inputs(app, dependencies, root, context)?;
    let triple = neoclr::demand_jit_host_triple().ok_or("Unsupported demand JIT host")?;
    let mut settings = super::backend_settings();
    settings.set("is_pic", "false")?;
    settings.set("use_colocated_libcalls", "false")?;
    let isa = isa::lookup(triple.parse().expect("fixed host triple"))?
        .finish(settings::Flags::new(settings))?;
    let code = JITModule::new(JITBuilder::with_isa(
        isa,
        cranelift_module::default_libcall_names(),
    ));
    let tier = Rc::new(EntryTier {
        observe_relationships: trace || std::env::var_os("NEOCLR_IDENTITY_AUDIT").is_some(),
        source_only: std::env::var("NEO_UI_PROFILE_SOURCE").ok(),
        app: app.name.clone(),
        state: RefCell::new(State {
            trace,
            admissions: Vec::new(),
            code: Rc::new(CodeArena(
                RefCell::new(Some(code)),
                std::cell::Cell::new(
                    trace || std::env::var_os("NEOCLR_PUBLICATION_COUNTS").is_some(),
                ),
            )),
            descriptors: HashMap::new(),
            bodies: HashMap::new(),
            dispatch: HashSet::new(),
            compiled: 0,
            direct_scalar: std::env::var_os("NEOCLR_DIRECT_SCALAR").is_some(),
            promotion_after: std::env::var("NEOCLR_WARM_PROMOTE")
                .ok()
                .map(|s| s.parse::<std::num::NonZeroUsize>())
                .transpose()?
                .map(|n| n.get()),
            include_nonleaf: std::env::var_os("NEOCLR_WARM_NONLEAF").is_some(),
            warming: HashMap::new(),
            materialized: HashSet::new(),
        }),
    });
    let defaults = neoclr::Limits::default();
    // An ordinary managed array stores one VM Value per element, including Byte.
    // Permit a full budget of flat slots on this host while bounding nested payloads.
    let array_bytes = defaults
        .array_bytes
        .max(defaults.array_elements * size_of::<neoclr::Value>());
    let options = neoclr::ExecutionOptions {
        arguments: argv
            .iter()
            .map(|s| s.to_str().map(str::to_owned))
            .collect::<Result<_, _>>()?,
        limits: neoclr::Limits {
            instructions: execution_limit("NEOCLR_JIT_INSTRUCTION_LIMIT", 100_000_000)?,
            array_elements: execution_limit("NEOCLR_JIT_ARRAY_ELEMENTS", defaults.array_elements)?,
            array_bytes: execution_limit("NEOCLR_JIT_ARRAY_BYTES", array_bytes)?,
            ..defaults
        },
        console: Some(std::sync::Arc::new(neoclr::StdioConsole)),
        ..Default::default()
    };
    let execution = neoclr::entry_tier::scoped(tier, || {
        if trusted_imports {
            // SAFETY: only the unsafe driver entry enables native imports.
            unsafe { program.run_with_native(options) }
        } else {
            program.run(options)
        }
    })
    .map_err(|e| e.diagnostic().to_string())?;
    match execution.value {
        neoclr::Value::Int32(status) => Ok(status),
        neoclr::Value::Void => Ok(0),
        _ => Err("unexpected entry result".into()),
    }
}
