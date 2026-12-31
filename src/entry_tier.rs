//! Thread-scoped experimental tier. Managed values and references stay in traced VM slots.
use crate::{
    Fault, Module,
    metadata::{Function, Instruction},
};
use std::{cell::RefCell, rc::Rc};

/// One immutable, load-local call operand and the effective managed-frame ABI.
/// The payload contains no executable instructions.
pub struct BoundCall {
    pub(crate) instruction: Instruction,
    abi: Vec<u8>,
    checked: RefCell<std::rc::Weak<Function>>,
}
impl BoundCall {
    pub fn from_verified_operand(module: &Module, original: &Instruction) -> Result<Self, Fault> {
        let mut instruction = original.clone();
        let target = match &mut instruction {
            Instruction::Call(t)
            | Instruction::Construct(t)
            | Instruction::BindFunction { target: t, .. } => t,
            _ => {
                return Err(Fault::new(
                    "expected a direct call, constructor or function binding",
                ));
            }
        };
        let f = crate::vm::resolve(module, target)?;
        // Synthetic function contracts have structural identity and no producer row.
        // For ordinary methods pin the resolved producer even for a symbolic import.
        target.definition.clone_from(&f.definition);
        Ok(Self {
            instruction,
            abi: identity_for("bind", &f),
            checked: RefCell::default(),
        })
    }

    pub(crate) fn check_resolved(
        &self,
        f: &Rc<Function>,
        _caller: &Function,
        _pc: usize,
    ) -> Result<(), Fault> {
        let reuse = reuse_identities();
        // Weak pins the allocation identity, without keeping the method or its IL alive.
        if reuse && self.checked.borrow().as_ptr() == Rc::as_ptr(f) {
            return Ok(());
        }
        #[cfg(all(target_os = "macos", feature = "experimental-framework-facts"))]
        crate::identity_audit::site(Some((_caller, _pc)));
        self.check(f)?;
        if reuse {
            self.checked.replace(Rc::downgrade(f));
        }
        Ok(())
    }
    pub(crate) fn check(&self, f: &Function) -> Result<(), Fault> {
        if self.abi != identity_for("check", f) {
            return Err(Fault::new(
                "published method disagrees with admitted identity or ABI",
            ));
        }
        Ok(())
    }
}

pub fn reuse_identities() -> bool {
    static ENABLED: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ENABLED.get_or_init(|| std::env::var_os("NEOCLR_REUSE_IDENTITY").is_some())
}

pub fn identity_and_abi(f: &Function) -> Vec<u8> {
    identity_for("profile", f)
}
pub fn identity_for(_operation: &'static str, f: &Function) -> Vec<u8> {
    #[cfg(all(target_os = "macos", feature = "experimental-framework-facts"))]
    let start = crate::identity_audit::start();
    let result = serialize_identity(f);
    #[cfg(all(target_os = "macos", feature = "experimental-framework-facts"))]
    crate::identity_audit::finish(start, _operation, f, &result);
    result
}
fn serialize_identity(f: &Function) -> Vec<u8> {
    #[cfg(all(target_os = "macos", feature = "experimental-framework-facts"))]
    let _scope = crate::framework_facts::allocation_scope(1);
    serde_json::to_vec(&(
        &f.definition,
        &f.name,
        &f.owner,
        &f.generic_arguments,
        &f.parameters,
        &f.returns,
        f.instance,
        f.receiver_byref,
        f.receiver_readonly,
        &f.out_parameters,
        &f.out_when_true,
        &f.readonly_parameters,
        f.no_result,
    ))
    .expect("serializable bound signature")
}

pub enum Service<'a> {
    Instruction(&'a Instruction),
    Call(&'a BoundCall),
    PopCondition,
}

/// Only copied CLI I4 operands cross the native boundary. Managed storage stays traced.
#[derive(Clone, Copy)]
pub enum ScalarInput {
    Stack,
    Argument(usize),
    Local(usize),
    Constant(i32),
}
pub struct ScalarBlock {
    pub left: ScalarInput,
    pub field: Option<usize>,
    pub right: ScalarInput,
    pub end: usize,
    pub peak_growth: usize,
    pub branches: bool,
}
pub trait Body {
    fn scalar_block(&self, _pc: usize) -> Option<&ScalarBlock> {
        None
    }
    fn scalar_result(&self, _pc: usize, _left: i32, _right: i32) -> i32 {
        unreachable!()
    }

    fn step(&self, pc: usize, service: &mut dyn FnMut(Service<'_>) -> i64);
}

pub trait Tier {
    fn prepare(
        &self,
        module: &Module,
        function: &Rc<Function>,
    ) -> Result<Option<Rc<dyn Body>>, String>;
    fn materialized(&self, method: &Function, operation: &'static str);
    fn dispatch(&self, contract: &crate::metadata::FunctionRef, implementation: &Function);
}

thread_local! { static ACTIVE: RefCell<Option<Rc<dyn Tier>>> = RefCell::default(); }

pub fn scoped<T>(tier: Rc<dyn Tier>, run: impl FnOnce() -> T) -> T {
    struct Restore(Option<Rc<dyn Tier>>);
    impl Drop for Restore {
        fn drop(&mut self) {
            ACTIVE.replace(self.0.take());
        }
    }
    let _guard = Restore(ACTIVE.replace(Some(tier)));
    run()
}

pub(crate) fn prepare(
    module: &Module,
    function: &Rc<Function>,
) -> Result<Option<Rc<dyn Body>>, Fault> {
    ACTIVE.with_borrow(|t| match t {
        Some(tier) => tier.prepare(module, function).map_err(Fault::new),
        None => Ok(None),
    })
}

pub(crate) fn dispatch(contract: &crate::metadata::FunctionRef, implementation: &Function) {
    ACTIVE.with_borrow(|t| {
        if let Some(tier) = t {
            tier.dispatch(contract, implementation);
        }
    })
}

pub fn verify_closed_body(module: &Module, function: &Function) -> Result<(), Fault> {
    crate::verifier::instruction_effects(module, function).map(|_| ())
}

pub(crate) fn materialized(method: &Function, operation: &'static str) {
    if !method.body.is_empty() {
        ACTIVE.with_borrow(|t| {
            if let Some(tier) = t {
                tier.materialized(method, operation);
            }
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::metadata::{MemberId, Type};

    #[test]
    fn identical_signatures_cannot_replace_the_admitted_method() {
        let mut image = crate::assemble(".module Test\n.entry Caller\n.function Left(Int32 n) -> Int32\nldarg n\nret\n.end\n.function Right(Int32 n) -> Int32\nldarg n\nret\n.end\n.function Caller() -> Int32\nldc.i4 1\ncall Left(Int32)\nret\n.end").unwrap();
        for (index, f) in image.functions.iter_mut().enumerate() {
            f.definition = Some(MemberId {
                module: image.name.clone(),
                revision: image.revision.clone(),
                index: index as u32,
            });
        }
        let call = BoundCall::from_verified_operand(&image, &image.functions[2].body[1]).unwrap();
        assert!(call.check(&image.functions[0]).is_ok());
        assert!(call.check(&image.functions[1]).is_err());
        let target = Rc::new(image.functions[0].clone());
        let caller = &image.functions[2];
        call.check_resolved(&target, caller, 1).unwrap();
        call.check_resolved(&target, caller, 1).unwrap();
        assert!(
            call.check_resolved(&Rc::new(image.functions[1].clone()), caller, 1)
                .is_err()
        );
        let lifetime = Rc::downgrade(&target);
        drop(target);
        assert!(lifetime.upgrade().is_none());
        let mut abi = image.functions[0].clone();
        abi.out_when_true.push(0);
        assert!(call.check_resolved(&Rc::new(abi), caller, 1).is_err());
        let mut changed = image.functions[0].clone();
        changed.returns = Type::Boolean;
        assert!(call.check(&changed).is_err());
        changed = image.functions[0].clone();
        changed.generic_arguments.push(Type::Int32);
        assert!(call.check(&changed).is_err());
    }
}
