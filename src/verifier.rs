//! Opt-in typed-stack, control-flow, and definite-local-initialization analysis.
//! This is not a memory-safety verifier.
use crate::{
    Fault, Module,
    metadata::{Function, Instruction as Op, Type},
};
use std::collections::VecDeque;

#[derive(Debug, Clone)]
pub struct FunctionVerification {
    pub definition: Option<crate::metadata::MemberId>,
    /// Index in the linked module (application functions precede library functions).
    pub function_index: usize,
    pub name: String,
    pub owner: Option<Type>,
    pub parameters: Vec<Type>,
    pub instance: bool,
    pub maximum_stack: usize,
    pub reachable_instructions: usize,
}

#[derive(Debug, Clone)]
pub struct Verification {
    /// IL functions only; native imports/InternalCall declarations have no IL body.
    pub functions: Vec<FunctionVerification>,
}

pub fn verify(module: &Module) -> Result<Verification, Fault> {
    crate::LoadedProgram::new(module)?.verify()
}

pub fn verify_with_library(module: &Module, library: &Module) -> Result<Verification, Fault> {
    crate::LoadedProgram::with_library(module, library)?.verify()
}

pub(crate) fn analyze(module: &Module) -> Result<Verification, Fault> {
    crate::runtime_lookup::with_module(module, || analyze_indexed(module))
}

fn analyze_indexed(module: &Module) -> Result<Verification, Fault> {
    let mut constructors = std::collections::HashSet::new();
    for function in &module.functions {
        for op in &function.body {
            if let Op::Construct(target) = op {
                constructors.insert(crate::vm::resolve_constructor(module, target)?.definition);
            }
        }
    }
    #[cfg(all(feature = "experimental-framework-facts", target_os = "macos"))]
    if std::env::var_os("NEOCLR_FLOW_TRIAL").is_some() {
        let added = constructors.iter().flatten().any(|id| id.module == crate::framework_facts::MODULE && id.index == 373);
        eprintln!("FLOW_CONSTRUCTORS {} {added}", constructors.len());
    }
    let mut functions = Vec::new();
    for (index, function) in module.functions.iter().enumerate() {
        if crate::function_objects::is_contract(module, function)
            || function.is_jit_declaration()
            || function.is_abstract
            || function.is_internal_call()
            || function.pinvoke.is_some()
            || crate::interfaces::is_bodyless(module, function)
        {
            continue;
        }
        #[cfg(all(feature = "experimental-framework-facts", target_os = "macos"))]
        let mut report = crate::framework_facts::flow(module, index, function, || analyze_function(module, index, function, false))?;
        #[cfg(not(all(feature = "experimental-framework-facts", target_os = "macos")))]
        let mut report = analyze_function(module, index, function, false)?;
        if function.receiver_byref && function.name.ends_with("..ctor") {
            analyze_constructor(module, function)?;
        }
        if constructors.contains(&function.definition)
            && !function.receiver_byref
            && !function
                .owner
                .as_ref()
                .is_some_and(|owner| module.is_reference_type(owner))
        {
            let construction = analyze_function(module, index, function, true)?;
            report.maximum_stack = report.maximum_stack.max(construction.maximum_stack);
        }
        functions.push(report);
    }
    Ok(Verification { functions })
}

/// Construction capabilities cannot become ordinary managed references until return.
/// Track the receiver and its direct field addresses separately from typed-stack analysis.
fn analyze_constructor(module: &Module, function: &Function) -> Result<(), Fault> {
    #[derive(Clone, PartialEq, Eq)]
    enum Origin {
        Other,
        Receiver,
        Field(usize),
    }
    #[derive(Clone, PartialEq, Eq)]
    struct Construction {
        stack: Vec<Origin>,
        fields: Vec<bool>,
        base_done: bool,
        may_chain: bool,
    }
    let owner = function.owner.as_ref().unwrap();
    let base = crate::inheritance::construction_base(module, owner)?;
    let start = base
        .as_ref()
        .map(|t| crate::inheritance::fields(module, t).map(|f| f.len()))
        .transpose()?
        .unwrap_or(0);
    let count = crate::inheritance::fields(module, owner)?.len();
    let arity = module
        .type_definition(owner)
        .unwrap()
        .generic_parameters
        .len();
    let fault = |pc, message: &str| Fault {
        code: crate::FaultCode::InvalidProgram,
        message: format!("verification: {message}"),
        function: Some(function.name.clone()),
        instruction: Some(pc),
        stack_trace: None,
    };
    let mut states = vec![None; function.body.len()];
    states[0] = Some(Construction {
        stack: vec![],
        fields: vec![false; count],
        base_done: base.is_none(),
        may_chain: false,
    });
    let mut queue = VecDeque::from([0]);
    while let Some(pc) = queue.pop_front() {
        let mut state = states[pc].clone().unwrap();
        let op = &function.body[pc];
        let (pops, pushes) = effect(module, function, op, arity.into())?;
        let inputs = state.stack.split_off(state.stack.len() - pops);
        let mut outputs = vec![Origin::Other; pushes];
        match op {
            Op::Arg(0) => outputs[0] = Origin::Receiver,
            Op::StoreArg(0)
            | Op::ArgumentAddress(0)
            | Op::Receiver {
                argument: true,
                index: 0,
                ..
            } => {
                return Err(fault(
                    pc,
                    "cannot replace or address constructor receiver binding",
                ));
            }
            Op::Dup => outputs = vec![inputs[0].clone(); 2],
            Op::Pop => (),
            Op::Field(index) | Op::FieldAddress(index)
                if inputs.first() == Some(&Origin::Receiver) =>
            {
                if !state.base_done {
                    return Err(fault(
                        pc,
                        "base constructor must complete before field access",
                    ));
                }
                if matches!(op, Op::Field(_)) {
                    if !state.fields[*index] {
                        return Err(fault(
                            pc,
                            "constructor field is not initialized on every path",
                        ));
                    }
                } else {
                    if *index < start {
                        return Err(fault(pc, "constructor can address only its own fields"));
                    }
                    outputs[0] = Origin::Field(*index);
                }
            }
            Op::SetField(index) if inputs.first() == Some(&Origin::Receiver) => {
                if !state.base_done || *index < start {
                    return Err(fault(
                        pc,
                        "constructor must complete base before writing own fields",
                    ));
                }
                if inputs[1] != Origin::Other {
                    return Err(fault(pc, "construction capability cannot be stored"));
                }
                state.fields[*index] = true;
            }
            Op::StoreObject(_) | Op::InitializeObject(_)
                if matches!(inputs.first(), Some(Origin::Field(_))) =>
            {
                if inputs.iter().skip(1).any(|v| *v != Origin::Other) {
                    return Err(fault(pc, "construction capability cannot be stored"));
                }
                let Origin::Field(index) = inputs[0] else {
                    unreachable!()
                };
                state.fields[index] = true;
            }
            Op::Call(target)
                if target.name.ends_with("..ctor")
                    && crate::vm::resolve(module, target)?.receiver_byref =>
            {
                if state.may_chain {
                    return Err(fault(pc, "constructor may chain only once"));
                }
                if inputs.first() != Some(&Origin::Receiver)
                    || inputs.iter().skip(1).any(|v| *v != Origin::Other)
                {
                    return Err(fault(
                        pc,
                        "constructor chain requires its own receiver and initialized arguments",
                    ));
                }
                state.may_chain = true;
                state.base_done = true;
                let initialized = if target.owner.as_ref() == Some(owner) {
                    count
                } else {
                    start
                };
                state.fields[..initialized].fill(true);
            }
            Op::Return if !state.base_done || state.fields.iter().any(|v| !v) => {
                return Err(fault(
                    pc,
                    "constructor must initialize its base and all own fields on every return",
                ));
            }
            _ if inputs.iter().any(|v| *v != Origin::Other) => {
                return Err(fault(
                    pc,
                    "construction capability cannot escape or be used for ordinary access",
                ));
            }
            _ => (),
        }
        state.stack.extend(outputs);
        let successors = match op {
            Op::Return | Op::Fault(_) => vec![],
            Op::Branch(target) => vec![*target],
            Op::BranchTrue(target)
            | Op::BranchFalse(target)
            | Op::BranchEqual(target)
            | Op::BranchNotEqual(target)
            | Op::BranchGreater(target)
            | Op::BranchGreaterUnsigned(target)
            | Op::BranchLess(target)
            | Op::BranchLessUnsigned(target)
            | Op::BranchGreaterEqual(target)
            | Op::BranchGreaterEqualUnsigned(target)
            | Op::BranchLessEqual(target)
            | Op::BranchLessEqualUnsigned(target) => vec![*target, pc + 1],
            Op::Switch(targets) => targets.iter().copied().chain([pc + 1]).collect(),
            _ => vec![pc + 1],
        };
        for next in successors {
            if next >= states.len() {
                continue;
            } // Ordinary verifier already checks control flow.
            let changed = if let Some(previous) = &mut states[next] {
                if previous.stack != state.stack {
                    return Err(fault(
                        next,
                        "incompatible constructor capabilities at branch merge",
                    ));
                }
                let old = previous.clone();
                previous.base_done &= state.base_done;
                previous.may_chain |= state.may_chain;
                for (a, b) in previous.fields.iter_mut().zip(&state.fields) {
                    *a &= b;
                }
                *previous != old
            } else {
                states[next] = Some(state.clone());
                true
            };
            if changed {
                queue.push_back(next);
            }
        }
    }
    Ok(())
}

#[derive(Clone)]
struct State {
    stack: Vec<StackType>,
    initialized: Vec<bool>,
    receiver_initialized: bool,
}

fn analyze_function(
    module: &Module,
    index: usize,
    function: &Function,
    constructing: bool,
) -> Result<FunctionVerification, Fault> {
    analyze_function_recording(module, index, function, constructing, None)
}

#[derive(Clone)]
pub(crate) struct InstructionEffect {
    pub pops: usize,
    pub pushes: usize,
    pub receiver: Option<Type>,
}

/// Exact stack effects and field receiver type after typed verification.
pub(crate) fn instruction_effects(
    module: &Module,
    function: &Function,
) -> Result<Vec<Option<InstructionEffect>>, Fault> {
    let mut effects = vec![None; function.inspected_instructions().len()];
    analyze_function_recording(module, 0, function, false, Some(&mut effects))?;
    Ok(effects)
}

fn analyze_function_recording(
    module: &Module,
    index: usize,
    function: &Function,
    constructing: bool,
    mut effects: Option<&mut Vec<Option<InstructionEffect>>>,
) -> Result<FunctionVerification, Fault> {
    let fault = |pc, message: &str| Fault {
        code: crate::FaultCode::InvalidProgram,
        message: format!("verification: {message}"),
        function: Some(function.name.clone()),
        instruction: Some(pc),
        stack_trace: None,
    };
    let arity = function
        .owner
        .as_ref()
        .and_then(|t| module.type_definition(t))
        .map_or(0, |d| d.generic_parameters.len());
    let arity = crate::vm::SignatureContext {
        types: arity,
        methods: function.generic_parameters.len(),
        allow_self: false,
    };
    let mut states: Vec<Option<State>> = vec![None; function.inspected_instructions().len()];
    states[0] = Some(State {
        stack: vec![],
        initialized: vec![false; function.locals.len()],
        receiver_initialized: !constructing
            || function.owner == Some(Type::String)
            || function
                .owner
                .as_ref()
                .and_then(|owner| crate::vm::record_fields(module, owner, arity).ok())
                .is_some_and(|fields| fields.is_empty()),
    });
    let mut queue = VecDeque::from([0]);
    let mut maximum_stack = 0;
    while let Some(pc) = queue.pop_front() {
        let mut state = states[pc].clone().expect("queued state exists");
        let op = &function.inspected_instructions()[pc];
        let (pops, pushes) = effect(module, function, op, arity).map_err(|mut e| {
            e.function = Some(function.name.clone());
            e.instruction = Some(pc);
            e
        })?;
        if state.stack.len() < pops {
            return Err(fault(pc, "evaluation stack underflow"));
        }
        if matches!(op, Op::Return) && state.stack.len() != usize::from(!function.no_result) {
            return Err(fault(
                pc,
                if function.no_result {
                    "no-result ret requires an empty stack"
                } else {
                    "ret requires exactly one value"
                },
            ));
        }
        if matches!(op, Op::Load(slot) | Op::Receiver { argument: false, index: slot, .. } if !state.initialized[*slot])
        {
            return Err(fault(pc, "local is not initialized on every incoming path"));
        }
        if constructing
            && matches!(
                op,
                Op::Arg(0)
                    | Op::Return
                    | Op::Receiver {
                        argument: true,
                        index: 0,
                        ..
                    }
            )
            && !state.receiver_initialized
        {
            return Err(fault(
                pc,
                "constructor receiver is not initialized on every incoming path",
            ));
        }
        if matches!(op, Op::StoreArg(0)) {
            state.receiver_initialized = true;
        }
        if let Op::ResetLocal(slot) = op {
            state.initialized[*slot] = false;
        }
        if let Op::Store(slot) = op {
            state.initialized[*slot] = true;
        }
        let inputs = state.stack.split_off(state.stack.len() - pops);
        match (op, inputs.first()) {
            (
                Op::StoreObject(_) | Op::InitializeObject(_),
                Some(StackType::Slot {
                    local: Some(index), ..
                }),
            ) => state.initialized[*index] = true,
            (
                Op::ReferenceType
                | Op::CastClass(_)
                | Op::Field(_)
                | Op::LoadObject(_)
                | Op::FieldAddress(_)
                | Op::ArrayAddress(_)
                | Op::ArrayElement(_)
                | Op::StoreArrayElement(_)
                | Op::ArrayLength
                | Op::BorrowInterface(_)
                | Op::Store(_)
                | Op::Return,
                Some(StackType::Slot {
                    local: Some(index), ..
                }),
            ) if !state.initialized[*index] => {
                return Err(fault(pc, "referenced local is uninitialized"));
            }
            _ => (),
        }
        if constructing
            && !state.receiver_initialized
            && matches!(
                op,
                Op::LoadObject(_)
                    | Op::Field(_)
                    | Op::CastClass(_)
                    | Op::FieldAddress(_)
                    | Op::BorrowInterface(_)
                    | Op::Store(_)
            )
            && matches!(
                inputs.first(),
                Some(StackType::Slot {
                    argument: Some(0),
                    ..
                })
            )
        {
            return Err(fault(
                pc,
                "constructor receiver is not initialized on every incoming path",
            ));
        }
        if constructing
            && matches!(op, Op::StoreObject(_) | Op::InitializeObject(_))
            && matches!(
                inputs.first(),
                Some(StackType::Slot {
                    argument: Some(0),
                    ..
                })
            )
        {
            state.receiver_initialized = true;
        }
        if matches!(op, Op::ReferenceEqual) {
            for input in &inputs {
                if let StackType::Slot {
                    local: Some(index), ..
                } = input
                {
                    if !state.initialized[*index] {
                        return Err(fault(pc, "reference equality requires initialized targets"));
                    }
                }
            }
        }
        if matches!(inputs.first(), Some(StackType::Readonly(_)))
            && matches!(
                op,
                Op::StoreObject(_)
                    | Op::InitializeObject(_)
                    | Op::StoreArrayElement(_)
                    | Op::StoreIndirectInt8
                    | Op::StoreIndirectInt16
                    | Op::StoreIndirectInt32
                    | Op::StoreIndirectInt64
                    | Op::StoreIndirectNative
                    | Op::StoreIndirectFloat32
                    | Op::StoreIndirectFloat64
            )
        {
            return Err(fault(pc, "cannot write through readonly reference"));
        }
        let mut conditional_outputs = vec![];
        if let Op::Call(target)
        | Op::CallVirtual(target)
        | Op::Construct(target)
        | Op::CallSelf { target, .. } = op
        {
            let callee = crate::vm::resolve(module, target).map_err(|e| fault(pc, &e.message))?;
            let offset = inputs.len().saturating_sub(callee.parameters.len());
            for (argument, input) in inputs.iter().enumerate() {
                if matches!(input, StackType::Readonly(_))
                    && !(if argument < offset {
                        callee.receiver_readonly
                    } else {
                        callee.readonly_parameters.contains(&(argument - offset))
                            || matches!(
                                callee.parameters.get(argument - offset),
                                Some(Type::ReadOnlyByRef(_))
                            )
                    })
                {
                    return Err(fault(
                        pc,
                        "readonly reference cannot satisfy writable parameter or receiver",
                    ));
                }
                if let StackType::Slot {
                    local: Some(index), ..
                } = input
                {
                    if argument >= offset
                        && (callee.out_parameters.contains(&(argument - offset))
                            || callee.out_when_true.contains(&(argument - offset)))
                    {
                        continue;
                    }
                    if !state.initialized[*index] {
                        return Err(fault(pc, "reference argument requires initialized local"));
                    }
                }
            }
            for index in &callee.out_when_true {
                if let Some(StackType::Slot {
                    local: Some(slot), ..
                }) = inputs.get(index + offset)
                {
                    conditional_outputs.push(*slot);
                }
            }
            // Check all input preconditions before making any outputs initialized.
            for index in &callee.out_parameters {
                if let Some(StackType::Slot {
                    local: Some(slot), ..
                }) = inputs.get(index + offset)
                {
                    state.initialized[*slot] = true;
                }
            }
        }
        let mut outputs =
            typed_effect(module, function, op, &inputs, arity, state.stack.is_empty())
                .map_err(|e| fault(pc, &e.message))?;
        if !conditional_outputs.is_empty() {
            conditional_outputs.sort_unstable();
            conditional_outputs.dedup();
            outputs = vec![StackType::ConditionalOutput(conditional_outputs)];
        }
        let pushes = if matches!(op, Op::SetField(_))
            && inputs
                .first()
                .and_then(|value| exact(value).ok())
                .is_some_and(|ty| module.is_reference_type(ty))
        {
            0
        } else {
            pushes
        };
        if let Some(effects) = effects.as_mut() {
            effects[pc] = Some(InstructionEffect {
                pops,
                pushes,
                receiver: if matches!(op, Op::Field(_) | Op::SetField(_) | Op::FieldAddress(_)) {
                    inputs
                        .first()
                        .and_then(|v| exact(v).ok())
                        .map(|ty| match ty {
                            Type::ByRef(target) => target.as_ref().clone(),
                            _ => ty.clone(),
                        })
                } else {
                    None
                },
            });
        }
        debug_assert_eq!(outputs.len(), pushes);
        state.stack.extend(outputs);
        maximum_stack = maximum_stack.max(state.stack.len());
        let mut successors = Vec::new();
        match op {
            Op::Return | Op::Fault(_) => (),
            Op::Branch(target) => successors.push(*target),
            Op::BranchTrue(target)
            | Op::BranchFalse(target)
            | Op::BranchEqual(target)
            | Op::BranchNotEqual(target)
            | Op::BranchGreater(target)
            | Op::BranchGreaterUnsigned(target)
            | Op::BranchLess(target)
            | Op::BranchLessUnsigned(target)
            | Op::BranchGreaterEqual(target)
            | Op::BranchGreaterEqualUnsigned(target)
            | Op::BranchLessEqual(target)
            | Op::BranchLessEqualUnsigned(target) => {
                successors.extend([*target, pc + 1]);
            }
            Op::Switch(targets) => {
                successors.extend(targets);
                successors.push(pc + 1);
            }
            _ => successors.push(pc + 1),
        }
        for (edge, target) in successors.into_iter().enumerate() {
            let mut state = state.clone();
            match (op, edge, inputs.first()) {
                (Op::BranchTrue(_), 0, Some(StackType::ConditionalOutput(slots)))
                | (Op::BranchFalse(_), 1, Some(StackType::ConditionalOutput(slots))) => {
                    for slot in slots {
                        state.initialized[*slot] = true;
                    }
                }
                _ => (),
            }
            if target >= function.inspected_instructions().len() {
                return Err(fault(pc, "reachable fallthrough past end of function"));
            }
            if let Some(previous) = &mut states[target] {
                if previous.stack.len() != state.stack.len() {
                    return Err(fault(
                        target,
                        "incompatible stack heights at control-flow join",
                    ));
                }
                let mut changed = false;
                for (old, incoming) in previous.stack.iter_mut().zip(&state.stack) {
                    if old == incoming {
                        continue;
                    }
                    match (&*old, incoming) {
                        (StackType::Exact(Type::ByRef(a)), StackType::Readonly(Type::ByRef(b)))
                            if a == b =>
                        {
                            *old = incoming.clone();
                            changed = true;
                        }
                        (StackType::Readonly(Type::ByRef(a)), StackType::Exact(Type::ByRef(b)))
                            if a == b => {}
                        _ => {
                            return Err(fault(
                                target,
                                "incompatible stack types at control-flow join",
                            ));
                        }
                    }
                }
                if previous.receiver_initialized && !state.receiver_initialized {
                    previous.receiver_initialized = false;
                    changed = true;
                }
                for (old, incoming) in previous.initialized.iter_mut().zip(&state.initialized) {
                    if *old && !incoming {
                        *old = false;
                        changed = true;
                    }
                }
                if changed {
                    queue.push_back(target);
                }
            } else {
                states[target] = Some(state.clone());
                queue.push_back(target);
            }
        }
    }
    Ok(FunctionVerification {
        definition: function.definition.clone(),
        function_index: index,
        name: function.name.clone(),
        owner: function.owner.clone(),
        parameters: function.parameters.clone(),
        instance: function.instance,
        maximum_stack,
        reachable_instructions: states.iter().filter(|s| s.is_some()).count(),
    })
}

// Exhaustive: adding an instruction requires explicitly specifying its stack effect.
fn effect(
    module: &Module,
    function: &Function,
    op: &Op,
    arity: crate::vm::SignatureContext,
) -> Result<(usize, usize), Fault> {
    use Op::*;
    Result::Ok(match op {
        Unaligned(_) | Branch(_) | Fault(_) | ResetLocal(_) => (0, 0),
        Int(_)
        | Int64(_)
        | Float32 { .. }
        | Float64 { .. }
        | Bool(_)
        | String(_)
        | Void
        | Arg(_)
        | LocalAddress(_)
        | ArgumentAddress(_)
        | Receiver { .. }
        | Load(_)
        | LoadTypeToken(_)
        | LoadMetadataToken(_)
        | SizeOf(_)
        | AlignOf(_)
        | NullPointer(_) => (0, 1),
        StaticField { .. } => (0, 1),
        SetStaticField { .. } => (1, 0),
        Return => (usize::from(!function.no_result), 0),
        Pop | Store(_) | StoreArg(_) | BranchTrue(_) | BranchFalse(_) | Switch(_)
        | InitializeObject(_) => (1, 0),
        Dup => (1, 2),
        ReserveArray(_) | AllocateArray(_) | NewValueArray(_) | NewArray(_) | ArrayLength
        | ReferenceType => (1, 1),
        CreateArray(_) | ArrayElement(_) | ArrayAddress(_) => (2, 1),
        StoreArrayElement(_) => (3, 0),
        New(ty) => (crate::vm::record_fields(module, ty, arity)?.len(), 1),
        BindNativeFunction { .. } => (1, 1),
        BindFunction { target, .. } => (usize::from(target.instance), 1),
        Call(target) | CallVirtual(target) | CallSelf { target, .. } => (
            target.parameters.len() + usize::from(target.instance),
            usize::from(!crate::vm::resolve(module, target)?.no_result),
        ),
        Construct(target) => (target.parameters.len(), 1),
        IsInstance(_) | ReferenceIsNull | BoxValue(_) | UnboxAny(_) | CastClass(_)
        | BorrowInterface(_) | PackValue(_) | IsValue(_) | UnpackValue(_) => (1, 1),
        ReferenceEqual | SetField(_) | PointerAdd | BitAnd | BitOr | BitXor | ShiftLeft
        | ShiftRight | ShiftRightUnsigned | Remainder | RemainderUnsigned | Add | Sub | Mul
        | AddChecked | SubChecked | MulChecked | Divide | AddCheckedUnsigned
        | SubCheckedUnsigned | MulCheckedUnsigned | DivideUnsigned | Equal | Greater
        | GreaterUnsigned | Less | LessUnsigned => (2, 1),
        BranchEqual(_)
        | BranchNotEqual(_)
        | BranchGreater(_)
        | BranchGreaterUnsigned(_)
        | BranchLess(_)
        | BranchLessUnsigned(_)
        | BranchGreaterEqual(_)
        | BranchGreaterEqualUnsigned(_)
        | BranchLessEqual(_)
        | BranchLessEqualUnsigned(_)
        | CopyObject(_)
        | StoreObject(_)
        | StoreIndirectInt8
        | StoreIndirectInt16
        | StoreIndirectInt32
        | StoreIndirectInt64
        | StoreIndirectNative
        | StoreIndirectFloat32
        | StoreIndirectFloat64 => (2, 0),
        CopyBlock | InitializeBlock => (3, 0),
        CheckedInt8
        | CheckedUInt8
        | CheckedInt16
        | CheckedUInt16
        | CheckedInt32
        | CheckedUInt32
        | CheckedInt64
        | CheckedUInt64
        | CheckedNativeInt
        | CheckedNativeUInt
        | CheckedInt8Unsigned
        | CheckedUInt8Unsigned
        | CheckedInt16Unsigned
        | CheckedUInt16Unsigned
        | CheckedInt32Unsigned
        | CheckedUInt32Unsigned
        | CheckedInt64Unsigned
        | CheckedUInt64Unsigned
        | CheckedNativeIntUnsigned
        | CheckedNativeUIntUnsigned
        | ConvertInt8
        | ConvertUInt8
        | ConvertInt16
        | ConvertUInt16
        | ConvertUInt32
        | ConvertInt64
        | ConvertUInt64
        | ConvertNativeInt
        | ConvertNativeUInt
        | ConvertInt32
        | ConvertFloat32
        | ConvertFloat64
        | ConvertFloatUnsigned
        | CheckFinite
        | BitNot
        | Negate
        | PointerFromInt(_)
        | LoadIndirectInt8
        | LoadIndirectUInt8
        | LoadIndirectInt16
        | LoadIndirectUInt16
        | LoadIndirectUInt32
        | LoadIndirectInt32
        | LoadIndirectInt64
        | LoadIndirectNative
        | LoadIndirectFloat32
        | LoadIndirectFloat64
        | Field(_)
        | FieldAddress(_)
        | Allocate(_)
        | AllocateLocal
        | Free
        | PointerCast(_)
        | LoadObject(_)
        | HeapNew => (1, 1),
    })
}

// A loaded open parameter may normalize to a different runtime stack type (Byte
// becomes Int32, for example). Keep it distinct from a raw stored !n value.
#[derive(Debug, Clone, PartialEq, Eq)]
enum StackType {
    ConditionalOutput(Vec<usize>),
    Slot {
        ty: Type,
        local: Option<usize>,
        argument: Option<usize>,
    },
    Exact(Type),
    Readonly(Type),
    NormalizedParameter(u16),
    NormalizedMethodParameter(u16),
}

fn loaded(ty: &Type) -> StackType {
    use Type::*;
    match ty {
        TypeParameter(index) => StackType::NormalizedParameter(*index),
        MethodTypeParameter(index) => StackType::NormalizedMethodParameter(*index),
        Boolean | SByte | Byte | Int16 | UInt16 | UInt32 => StackType::Exact(Int32),
        UInt64 => StackType::Exact(Int64),
        Single => StackType::Exact(Double),
        ReadOnlyByRef(target) => StackType::Readonly(ByRef(target.clone())),
        other => StackType::Exact(other.clone()),
    }
}

fn stored(module: &Module, value: &StackType, target: &Type) -> Result<(), Fault> {
    if matches!(value, StackType::Readonly(_)) && matches!(target, Type::ByRef(_)) {
        return Err(Fault::coded(
            crate::FaultCode::InvalidProgram,
            "readonly reference cannot satisfy writable storage contract",
        ));
    }
    if let Type::ReadOnlyByRef(inner) = target {
        if exact(value).is_ok_and(|ty| ty == &Type::ByRef(inner.clone())) {
            return Ok(());
        }
    }
    if exact(value).is_ok_and(|ty| {
        ty == target
            || module.reference_assignable(ty, target)
            || loaded(target) == StackType::Exact(ty.clone())
    }) || *value == loaded(target)
    {
        Ok(())
    } else {
        Err(Fault::coded(
            crate::FaultCode::InvalidProgram,
            format!("expected storage {target:?}, got {value:?}"),
        ))
    }
}

fn exact(value: &StackType) -> Result<&Type, Fault> {
    match value {
        StackType::Exact(ty) | StackType::Readonly(ty) | StackType::Slot { ty, .. } => Ok(ty),
        StackType::ConditionalOutput(_) => Ok(&Type::Int32),
        _ => Err(Fault::coded(
            crate::FaultCode::InvalidProgram,
            "operation requires a concrete stack type; open parameter normalization is unresolved",
        )),
    }
}

fn address(value: &StackType) -> Result<&Type, Fault> {
    match exact(value)? {
        Type::Ptr(t) | Type::ByRef(t) => Ok(t),
        _ => Err(Fault::coded(
            crate::FaultCode::InvalidProgram,
            "expected pointer or managed slot reference",
        )),
    }
}

fn pointer(value: &StackType) -> Result<&Type, Fault> {
    match exact(value)? {
        Type::Ptr(ty) => Ok(ty),
        _ => Err(Fault::coded(
            crate::FaultCode::InvalidProgram,
            "expected native pointer",
        )),
    }
}

fn integer(ty: &Type) -> bool {
    matches!(ty, Type::Int32 | Type::Int64 | Type::IntPtr | Type::UIntPtr)
}
fn count(ty: &Type) -> bool {
    matches!(ty, Type::Int32 | Type::IntPtr | Type::UIntPtr)
}
fn numeric(ty: &Type) -> bool {
    integer(ty) || *ty == Type::Double
}
fn require(condition: bool, message: &str) -> Result<(), Fault> {
    if condition {
        Ok(())
    } else {
        Err(Fault::coded(crate::FaultCode::InvalidProgram, message))
    }
}

fn typed_effect(
    module: &Module,
    function: &Function,
    op: &Op,
    values: &[StackType],
    arity: crate::vm::SignatureContext,
    rest_empty: bool,
) -> Result<Vec<StackType>, Fault> {
    use Op::*;
    use StackType::Exact as E;
    use Type as T;
    let one = |ty| Result::Ok(vec![E(ty)]);
    let field = |owner: &Type, index: usize| -> Result<Type, crate::Fault> {
        crate::access::check_field(module, function, owner, index)?;
        crate::vm::record_fields(module, owner, arity)?
            .get(index)
            .map(|f| f.ty.clone())
            .ok_or_else(|| {
                crate::Fault::coded(crate::FaultCode::InvalidProgram, "field index out of range")
            })
    };
    match op {
        ReserveArray(ty) | AllocateArray(ty) | NewValueArray(ty) | NewArray(ty)
        | CreateArray(ty) => {
            require(
                count(exact(&values[0])?),
                "array length requires Int32 or native integer",
            )?;
            if matches!(op, CreateArray(_)) {
                stored(module, &values[1], ty)?;
            }
            let array = T::Array(Box::new(ty.clone()));
            one(if matches!(op, NewArray(_) | ReserveArray(_)) {
                T::ArrayRef(Box::new(ty.clone()))
            } else if matches!(op, NewValueArray(_) | AllocateArray(_)) {
                T::ByRef(Box::new(array))
            } else {
                array
            })
        }
        ArrayLength | ArrayElement(_) | StoreArrayElement(_) | ArrayAddress(_) => {
            let owner = exact(&values[0])?;
            let target = if let T::ByRef(t) = owner {
                t.as_ref()
            } else {
                owner
            };
            require(
                !matches!(target, T::ArrayRef(_)) || matches!(owner, T::ArrayRef(_)),
                "array reference slot must be loaded before array access",
            )?;
            let (T::Array(element) | T::ArrayRef(element)) = target else {
                return Err(crate::Fault::coded(
                    crate::FaultCode::InvalidProgram,
                    "array operation requires array",
                ));
            };
            if matches!(op, ArrayLength) {
                return one(T::UIntPtr);
            }
            require(
                count(exact(&values[1])?),
                "array index requires Int32 or native integer",
            )?;
            let operand = match op {
                ArrayElement(t) | StoreArrayElement(t) | ArrayAddress(t) => t,
                _ => unreachable!(),
            };
            require(element.as_ref() == operand, "array element type mismatch")?;
            if matches!(op, ArrayElement(_)) {
                return Ok(vec![loaded(element)]);
            }
            require(
                matches!(owner, T::ByRef(_) | T::ArrayRef(_)),
                "array mutation/address requires managed array reference",
            )?;
            if matches!(op, StoreArrayElement(_)) {
                stored(module, &values[2], element)?;
                return Ok(vec![]);
            }
            Ok(vec![match &values[0] {
                StackType::Slot {
                    local, argument, ..
                } => StackType::Slot {
                    ty: T::ByRef(element.clone()),
                    local: *local,
                    argument: *argument,
                },
                StackType::Readonly(_) => StackType::Readonly(T::ByRef(element.clone())),
                _ => E(T::ByRef(element.clone())),
            }])
        }
        Unaligned(_) | Branch(_) | Fault(_) | Pop | ResetLocal(_) => Result::Ok(vec![]),
        Int(_) | SizeOf(_) | AlignOf(_) => one(T::Int32),
        Int64(_) => one(T::Int64),
        Float32 { .. } | Float64 { .. } => one(T::Double),
        Bool(_) => one(T::Int32),
        String(_) => one(T::String),
        Void => one(T::Void),
        Receiver {
            argument,
            index,
            readonly_value,
        } => {
            let ty = if *argument {
                function.argument_types()[*index].clone()
            } else {
                function.locals[*index].clone()
            };
            match ty {
                T::ByRef(_) | T::ReadOnlyByRef(_) => Ok(vec![loaded(&ty)]),
                // Open T may be a value or reference. The view proof uses its
                // nominal bound; concrete access capabilities are checked at runtime.
                T::TypeParameter(_) | T::MethodTypeParameter(_) => one(T::ByRef(Box::new(ty))),
                _ if *readonly_value => Ok(vec![StackType::Readonly(T::ByRef(Box::new(ty)))]),
                _ => one(T::ByRef(Box::new(ty))),
            }
        }
        LocalAddress(index) => Result::Ok(vec![StackType::Slot {
            ty: T::ByRef(Box::new(function.locals[*index].clone())),
            local: Some(*index),
            argument: None,
        }]),
        ArgumentAddress(index) => Result::Ok(vec![StackType::Slot {
            ty: T::ByRef(Box::new(function.argument_types()[*index].clone())),
            local: None,
            argument: Some(*index),
        }]),
        Arg(index) => Ok(vec![loaded(&function.argument_types()[*index])]),
        Load(index) => Result::Ok(vec![loaded(&function.locals[*index])]),
        Store(index) => {
            stored(module, &values[0], &function.locals[*index])?;
            Result::Ok(vec![])
        }
        StoreArg(index) => {
            stored(module, &values[0], &function.argument_types()[*index])?;
            Result::Ok(vec![])
        }
        Return if function.no_result => Ok(vec![]),
        Return => {
            require(
                !matches!(&values[0], StackType::Slot { .. }),
                "cannot return a managed reference to the current frame",
            )?;
            stored(module, &values[0], &function.returns)?;
            Result::Ok(vec![])
        }
        Dup => Result::Ok(vec![values[0].clone(), values[0].clone()]),
        BoxValue(target) => {
            stored(module, &values[0], target)?;
            one(Type::Named("System.Object".into()))
        }
        UnboxAny(target) => {
            require(
                module.is_object_reference_type(exact(&values[0])?),
                "unbox.any requires an object reference",
            )?;
            Result::Ok(vec![loaded(target)])
        }
        IsInstance(target) => {
            if !module.is_object_reference_type(target) {
                require(
                    module.is_object_reference_type(exact(&values[0])?),
                    "isinst requires an object reference",
                )?;
                return one(Type::from_name("System.Object"));
            }
            require(
                module.is_object_reference_type(exact(&values[0])?)
                    && module.is_object_reference_type(target),
                "isinst requires object-reference types",
            )?;
            // A failed type test returns null; it does not create a widened array view.
            one(target.clone())
        }
        ReferenceIsNull => {
            require(
                module.is_object_reference_type(exact(&values[0])?),
                "ref.isnull requires an object reference",
            )?;
            one(Type::Int32)
        }
        CastClass(target) => {
            crate::arrays::check_cast(exact(&values[0])?, target)?;
            if module.is_object_reference_type(exact(&values[0])?) {
                require(
                    module.is_object_reference_type(target),
                    "castclass requires an object-reference target",
                )?;
                return one(target.clone());
            }
            let T::ByRef(source) = exact(&values[0])? else {
                return Err(crate::Fault::coded(
                    crate::FaultCode::InvalidProgram,
                    "castclass requires a managed record reference",
                ));
            };
            if !crate::constraints::permits_view(module, function, source, target, false) {
                crate::inheritance::require_base(module, source, target)?;
            }
            if matches!(values[0], StackType::Readonly(_)) {
                Ok(vec![StackType::Readonly(T::ByRef(Box::new(
                    target.clone(),
                )))])
            } else {
                one(T::ByRef(Box::new(target.clone())))
            }
        }
        BorrowInterface(interface) => match exact(&values[0])? {
            T::ByRef(concrete) => {
                if !crate::constraints::permits_view(module, function, concrete, interface, true) {
                    crate::interfaces::ensure_implementation(module, concrete, interface)?;
                }
                if matches!(values[0], StackType::Readonly(_)) {
                    Ok(vec![StackType::Readonly(T::ByRef(Box::new(
                        interface.clone(),
                    )))])
                } else {
                    one(T::ByRef(Box::new(interface.clone())))
                }
            }
            T::Ptr(concrete) | T::InterfaceRef(concrete) => {
                if !crate::constraints::permits_view(module, function, concrete, interface, true) {
                    crate::interfaces::ensure_implementation(module, concrete, interface)?;
                }
                one(T::InterfaceRef(Box::new(interface.clone())))
            }
            _ => Err(crate::Fault::coded(
                crate::FaultCode::InvalidProgram,
                "interface.borrow requires a typed pointer or managed slot reference",
            )),
        },
        BindNativeFunction { function_type, abi } => {
            crate::interop::indirect_contract(module, function_type, abi)?;
            if !matches!(exact(&values[0])?, T::Ptr(_)) {
                return Err(crate::Fault::new(
                    "native Function binding requires a pointer",
                ));
            }
            one(function_type.clone())
        }
        BindFunction {
            function_type,
            target,
        } => {
            let callee =
                crate::function_objects::validate_binding(module, function, function_type, target)?;
            if callee.instance {
                let owner = callee.owner.as_ref().unwrap();
                stored(
                    module,
                    &values[0],
                    &if !callee.receiver_byref && module.is_object_reference_type(owner) {
                        owner.clone()
                    } else if callee.receiver_readonly {
                        T::ReadOnlyByRef(Box::new(owner.clone()))
                    } else {
                        T::ByRef(Box::new(owner.clone()))
                    },
                )?;
            }
            one(function_type.clone())
        }
        CallSelf {
            self_type,
            target,
            borrowed,
        } => {
            let callee =
                crate::self_types::signature(module, function, self_type, target, *borrowed)?;
            for (value, ty) in values.iter().zip(callee.argument_types()) {
                stored(module, value, &ty)?;
            }
            Ok(if callee.no_result {
                vec![]
            } else {
                vec![loaded(&callee.returns)]
            })
        }
        CallVirtual(target) => {
            let callee = crate::vm::resolve(module, target)?;
            if crate::function_objects::is_contract(module, &callee) {
                for (value, ty) in values.iter().zip(callee.argument_types()) {
                    stored(module, value, &ty)?;
                }
                return Ok(if callee.no_result {
                    vec![]
                } else {
                    vec![loaded(&callee.returns)]
                });
            }
            let interface = callee.owner.clone().ok_or_else(|| {
                crate::Fault::coded(
                    crate::FaultCode::InvalidProgram,
                    "interface call requires owner",
                )
            })?;
            match exact(&values[0])? {
                T::String
                    if interface == T::String && callee.instance && !callee.receiver_byref => {}
                actual
                    if callee.instance
                        && !callee.receiver_byref
                        && module.is_reference_type(&interface)
                        && (actual == &interface
                            || module.reference_assignable(actual, &interface)) => {}
                actual
                    if module.is_object_reference_type(actual)
                        && crate::interfaces::is_contract(module, &callee)
                        && !callee.receiver_byref =>
                {
                    if crate::compositions::is_compound(actual) {
                        require(
                            module.reference_assignable(actual, &interface),
                            "compound receiver requires narrowing before interface dispatch",
                        )?;
                    } else {
                        crate::interfaces::ensure_reference_implementation(
                            module, actual, &interface,
                        )?;
                    }
                }
                T::ByRef(actual)
                    if **actual == interface && !module.is_reference_type(&interface) => {}
                T::InterfaceRef(actual) if **actual == interface && !callee.receiver_byref => (),
                _ => {
                    return Err(crate::Fault::coded(
                        crate::FaultCode::InvalidProgram,
                        "interface view or receiver mode mismatch",
                    ));
                }
            }
            for (value, ty) in values[1..].iter().zip(&callee.argument_types()[1..]) {
                stored(module, value, ty)?;
            }
            Result::Ok(if callee.no_result {
                vec![]
            } else {
                vec![loaded(&callee.returns)]
            })
        }
        Call(target) => {
            let callee = crate::vm::resolve(module, target)?;
            for (index, (value, ty)) in values.iter().zip(callee.argument_types()).enumerate() {
                if index == 0 && callee.receiver_byref && callee.name.ends_with("..ctor") {
                    require(
                        function.receiver_byref && function.name.ends_with("..ctor"),
                        "constructor chaining requires a managed constructor",
                    )?;
                    let T::ByRef(actual) = exact(value)? else {
                        return Err(crate::Fault::coded(
                            crate::FaultCode::InvalidProgram,
                            "constructor requires managed receiver",
                        ));
                    };
                    require(
                        function.owner.as_ref() == Some(actual.as_ref()),
                        "constructor must use its own receiver type",
                    )?;
                    let owner = callee.owner.as_ref().unwrap();
                    require(
                        function.owner.as_ref() == Some(owner)
                            || crate::inheritance::base(module, function.owner.as_ref().unwrap())?
                                .as_ref()
                                == Some(owner),
                        "constructor chain must target this type or direct base",
                    )?;
                } else {
                    stored(module, value, &ty)?;
                }
            }
            Result::Ok(if callee.no_result {
                vec![]
            } else {
                vec![loaded(&callee.returns)]
            })
        }
        LoadTypeToken(_) => one(Type::RuntimeTypeHandle),
        LoadMetadataToken(index) => {
            crate::type_identity::retained_descriptor(module, *index)?;
            one(Type::RuntimeTypeHandle)
        }
        ReferenceEqual => {
            for value in values {
                require(
                    matches!(exact(value)?, Type::ByRef(_))
                        || module.is_object_reference_type(exact(value)?),
                    "ref.eq requires managed references",
                )?;
            }
            one(Type::Int32)
        }
        ReferenceType => {
            require(
                matches!(exact(&values[0])?, Type::ByRef(_)),
                "ref.type requires a managed reference",
            )?;
            one(Type::RuntimeTypeHandle)
        }
        PackValue(ty) => {
            stored(module, &values[0], ty)?;
            one(Type::Value)
        }
        IsValue(_) => {
            stored(module, &values[0], &Type::Value)?;
            one(Type::Int32)
        }
        UnpackValue(ty) => {
            stored(module, &values[0], &Type::Value)?;
            Result::Ok(vec![loaded(ty)])
        }
        Construct(target) => {
            let callee = crate::vm::resolve_constructor(module, target)?;
            for (value, ty) in values.iter().zip(&callee.parameters) {
                stored(module, value, ty)?;
            }
            one(callee.owner.ok_or_else(|| {
                crate::Fault::coded(
                    crate::FaultCode::InvalidProgram,
                    "missing constructor owner",
                )
            })?)
        }
        New(ty) => {
            for (value, field) in values
                .iter()
                .zip(crate::vm::record_fields(module, ty, arity)?)
            {
                stored(module, value, &field.ty)?;
            }
            one(ty.clone())
        }
        StaticField { owner, index } => {
            let field = crate::access::static_field(module, function, owner, *index, false)?;
            Ok(vec![loaded(&field.ty)])
        }
        SetStaticField { owner, index } => {
            let field = crate::access::static_field(module, function, owner, *index, true)?;
            stored(module, &values[0], &field.ty)?;
            Ok(vec![])
        }
        Field(index) => {
            let owner = exact(&values[0])?;
            let owner = if let T::ByRef(target) = owner {
                target.as_ref()
            } else {
                owner
            };
            Result::Ok(vec![loaded(&field(owner, *index)?)])
        }
        SetField(index) => {
            let owner = exact(&values[0])?;
            let owner = if let T::ByRef(target) = owner {
                target.as_ref()
            } else {
                owner
            };
            crate::access::check_field_store(module, function, owner, *index)?;
            if module.is_reference_type(exact(&values[0])?) {
                stored(module, &values[1], &field(exact(&values[0])?, *index)?)?;
                return Ok(vec![]);
            }
            if let T::ByRef(owner) = exact(&values[0])? {
                require(
                    !matches!(values[0], StackType::Readonly(_)),
                    "cannot write through readonly reference",
                )?;
                stored(module, &values[1], &field(owner, *index)?)?;
                one(T::Void)
            } else {
                stored(module, &values[1], &field(exact(&values[0])?, *index)?)?;
                Result::Ok(vec![values[0].clone()])
            }
        }
        FieldAddress(index) => match exact(&values[0])? {
            owner if module.is_reference_type(owner) => {
                let field_type = field(owner, *index)?;
                if crate::compositions::contains(&field_type) {
                    return Err(crate::Fault::new(
                        "compound field addresses are not supported",
                    ));
                }
                let ty = T::ByRef(Box::new(field_type));
                if crate::access::field_is_readonly(module, function, owner, *index)? {
                    Ok(vec![StackType::Readonly(ty)])
                } else {
                    one(ty)
                }
            }
            T::ByRef(owner) => {
                let field_type = field(owner, *index)?;
                if crate::compositions::contains(&field_type) {
                    return Err(crate::Fault::new(
                        "compound field addresses are not supported",
                    ));
                }
                let ty = T::ByRef(Box::new(field_type));
                if matches!(values[0], StackType::Readonly(_))
                    || crate::access::field_is_readonly(module, function, owner, *index)?
                {
                    Ok(vec![StackType::Readonly(ty)])
                } else if let StackType::Slot { local, .. } = &values[0] {
                    Ok(vec![StackType::Slot {
                        ty,
                        local: *local,
                        argument: None,
                    }])
                } else {
                    one(ty)
                }
            }
            _ => one(T::Ptr(Box::new(field(pointer(&values[0])?, *index)?))),
        },
        NullPointer(ty) => one(T::Ptr(Box::new(ty.clone()))),
        PointerCast(ty) => {
            pointer(&values[0])?;
            one(T::Ptr(Box::new(ty.clone())))
        }
        PointerFromInt(ty) => {
            require(
                matches!(exact(&values[0])?, T::IntPtr | T::UIntPtr),
                "ptr.fromint requires native integer",
            )?;
            one(T::Ptr(Box::new(ty.clone())))
        }
        PointerAdd => {
            pointer(&values[0])?;
            require(
                matches!(exact(&values[1])?, T::Int32 | T::IntPtr),
                "pointer offset requires Int32 or IntPtr",
            )?;
            Result::Ok(vec![values[0].clone()])
        }
        Allocate(ty) => {
            require(
                count(exact(&values[0])?),
                "allocation count requires Int32 or native integer",
            )?;
            one(T::Ptr(Box::new(ty.clone())))
        }
        AllocateLocal => {
            require(
                rest_empty,
                "localloc requires only its size on the evaluation stack",
            )?;
            require(
                count(exact(&values[0])?),
                "localloc requires Int32 or native integer",
            )?;
            one(T::Ptr(Box::new(T::Byte)))
        }
        Free => {
            pointer(&values[0])?;
            one(T::Void)
        }
        LoadObject(ty) => {
            require(
                address(&values[0])? == ty,
                "memory load pointer type mismatch",
            )?;
            Result::Ok(vec![loaded(ty)])
        }
        StoreObject(ty) => {
            require(
                address(&values[0])? == ty,
                "memory store pointer type mismatch",
            )?;
            stored(module, &values[1], ty)?;
            Result::Ok(vec![])
        }
        InitializeObject(ty) => {
            require(
                address(&values[0])? == ty,
                "memory operation pointer type mismatch",
            )?;
            if crate::vm::check_type(ty, module).is_ok() {
                if matches!(exact(&values[0])?, T::ByRef(_)) {
                    crate::initialization::default_value(module, ty)?;
                } else {
                    crate::memory::layout(module, ty)?;
                }
            }
            Result::Ok(vec![])
        }
        CopyObject(ty) => {
            for value in values {
                require(
                    pointer(value)? == ty,
                    "memory operation pointer type mismatch",
                )?;
            }
            Result::Ok(vec![])
        }
        CopyBlock | InitializeBlock => {
            pointer(&values[0])?;
            if matches!(op, CopyBlock) {
                pointer(&values[1])?;
            } else {
                require(
                    exact(&values[1])? == &T::Int32,
                    "initblk fill requires Int32",
                )?;
            }
            require(
                count(exact(&values[2])?),
                "block size requires Int32 or native integer",
            )?;
            Result::Ok(vec![])
        }
        LoadIndirectInt8 | LoadIndirectUInt8 | LoadIndirectInt16 | LoadIndirectUInt16
        | LoadIndirectUInt32 | LoadIndirectInt32 | LoadIndirectInt64 | LoadIndirectNative
        | LoadIndirectFloat32 | LoadIndirectFloat64 => {
            let ty = crate::numeric::indirect_type(op, pointer(&values[0])?)?;
            Result::Ok(vec![loaded(&ty)])
        }
        StoreIndirectInt8 | StoreIndirectInt16 | StoreIndirectInt32 | StoreIndirectInt64
        | StoreIndirectNative | StoreIndirectFloat32 | StoreIndirectFloat64 => {
            let ty = pointer(&values[0])?;
            crate::numeric::indirect_type(op, ty)?;
            stored(module, &values[1], ty)?;
            Result::Ok(vec![])
        }
        HeapNew => {
            require(
                !matches!(exact(&values[0])?, T::ByRef(_)),
                "managed reference cannot escape into heap storage",
            )?;
            one(T::ByRef(Box::new(exact(&values[0])?.clone())))
        }
        Equal | BranchEqual(_) | BranchNotEqual(_) => {
            require(
                values[0] == values[1],
                "equality requires matching stack types",
            )?;
            if matches!(op, Equal) {
                one(T::Int32)
            } else {
                Result::Ok(vec![])
            }
        }
        BranchTrue(_) | BranchFalse(_) => {
            require(
                matches!(
                    exact(&values[0])?,
                    T::Int32
                        | T::Int64
                        | T::IntPtr
                        | T::UIntPtr
                        | T::Ptr(_)
                        | T::ByRef(_)
                ),
                "invalid branch condition type",
            )?;
            Result::Ok(vec![])
        }
        Switch(_) => {
            require(exact(&values[0])? == &T::Int32, "switch requires Int32")?;
            Result::Ok(vec![])
        }
        BitNot | Negate => {
            let ty = exact(&values[0])?;
            require(
                integer(ty) || (matches!(op, Negate) && *ty == T::Double),
                "invalid unary operand type",
            )?;
            one(ty.clone())
        }
        ShiftLeft | ShiftRight | ShiftRightUnsigned => {
            require(
                integer(exact(&values[0])?) && count(exact(&values[1])?),
                "invalid shift operand types",
            )?;
            Result::Ok(vec![values[0].clone()])
        }
        Add
        | Sub
        | Mul
        | Divide
        | Remainder
        | Greater
        | GreaterUnsigned
        | Less
        | LessUnsigned
        | BranchGreater(_)
        | BranchGreaterUnsigned(_)
        | BranchLess(_)
        | BranchLessUnsigned(_)
        | BranchGreaterEqual(_)
        | BranchGreaterEqualUnsigned(_)
        | BranchLessEqual(_)
        | BranchLessEqualUnsigned(_)
        | BitAnd
        | BitOr
        | BitXor
        | RemainderUnsigned
        | DivideUnsigned
        | AddChecked
        | SubChecked
        | MulChecked
        | AddCheckedUnsigned
        | SubCheckedUnsigned
        | MulCheckedUnsigned => {
            let ty = exact(&values[0])?;
            let floating = matches!(
                op,
                Add | Sub
                    | Mul
                    | Divide
                    | Remainder
                    | Greater
                    | GreaterUnsigned
                    | Less
                    | LessUnsigned
                    | BranchGreater(_)
                    | BranchGreaterUnsigned(_)
                    | BranchLess(_)
                    | BranchLessUnsigned(_)
                    | BranchGreaterEqual(_)
                    | BranchGreaterEqualUnsigned(_)
                    | BranchLessEqual(_)
                    | BranchLessEqualUnsigned(_)
            );
            require(
                values[0] == values[1] && (integer(ty) || (floating && *ty == T::Double)),
                "invalid binary operand types",
            )?;
            if matches!(
                op,
                BranchGreater(_)
                    | BranchGreaterUnsigned(_)
                    | BranchLess(_)
                    | BranchLessUnsigned(_)
                    | BranchGreaterEqual(_)
                    | BranchGreaterEqualUnsigned(_)
                    | BranchLessEqual(_)
                    | BranchLessEqualUnsigned(_)
            ) {
                Result::Ok(vec![])
            } else if matches!(op, Greater | GreaterUnsigned | Less | LessUnsigned) {
                one(T::Int32)
            } else {
                one(ty.clone())
            }
        }
        CheckFinite => {
            require(
                exact(&values[0])? == &T::Double,
                "ckfinite requires floating-point value",
            )?;
            one(T::Double)
        }
        ConvertFloat32 | ConvertFloat64 | ConvertFloatUnsigned => {
            let ty = exact(&values[0])?;
            require(
                integer(ty) || (!matches!(op, ConvertFloatUnsigned) && *ty == T::Double),
                "invalid floating-point conversion source",
            )?;
            one(T::Double)
        }
        ConvertInt8
        | ConvertUInt8
        | ConvertInt16
        | ConvertUInt16
        | ConvertInt32
        | ConvertUInt32
        | ConvertInt64
        | ConvertUInt64
        | ConvertNativeInt
        | ConvertNativeUInt
        | CheckedInt8
        | CheckedUInt8
        | CheckedInt16
        | CheckedUInt16
        | CheckedInt32
        | CheckedUInt32
        | CheckedInt64
        | CheckedUInt64
        | CheckedNativeInt
        | CheckedNativeUInt
        | CheckedInt8Unsigned
        | CheckedUInt8Unsigned
        | CheckedInt16Unsigned
        | CheckedUInt16Unsigned
        | CheckedInt32Unsigned
        | CheckedUInt32Unsigned
        | CheckedInt64Unsigned
        | CheckedUInt64Unsigned
        | CheckedNativeIntUnsigned
        | CheckedNativeUIntUnsigned => {
            let ty = exact(&values[0])?;
            require(
                numeric(ty)
                    || (matches!(op, ConvertInt32)
                        && module
                            .type_definition(ty)
                            .is_some_and(|definition| definition.enum_info.is_some()))
                    || (matches!(op, ConvertNativeInt | ConvertNativeUInt)
                        && matches!(ty, T::Ptr(_))),
                "invalid integer conversion source",
            )?;
            one(match op {
                ConvertInt64
                | ConvertUInt64
                | CheckedInt64
                | CheckedUInt64
                | CheckedInt64Unsigned
                | CheckedUInt64Unsigned => T::Int64,
                ConvertNativeInt | CheckedNativeInt | CheckedNativeIntUnsigned => T::IntPtr,
                ConvertNativeUInt | CheckedNativeUInt | CheckedNativeUIntUnsigned => T::UIntPtr,
                _ => T::Int32,
            })
        }
    }
}
