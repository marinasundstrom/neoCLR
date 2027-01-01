//! Compile short, non-faulting I4 expressions. Every IL PC retains its ordinary
//! continuation, including branch targets in the middle of a recognized expression.
use super::Error;
use cranelift_codegen::ir::{AbiParam, InstBuilder, condcodes::IntCC, types};
use cranelift_frontend::{FunctionBuilder, FunctionBuilderContext, Switch};
use cranelift_jit::JITModule;
use cranelift_module::{FuncId, Linkage, Module as _};
use neoclr::{
    entry_tier::{ScalarBlock, ScalarInput},
    metadata::Instruction as Op,
};
use std::collections::BTreeMap;

fn input(op: &Op) -> Option<ScalarInput> {
    Some(match op {
        Op::Arg(i) => ScalarInput::Argument(*i),
        Op::Load(i) => ScalarInput::Local(*i),
        Op::Int(n) => ScalarInput::Constant(*n),
        _ => return None,
    })
}

fn comparison(op: &Op) -> Option<IntCC> {
    Some(match op {
        Op::Equal | Op::BranchEqual(_) => IntCC::Equal,
        Op::BranchNotEqual(_) => IntCC::NotEqual,
        Op::Less | Op::BranchLess(_) => IntCC::SignedLessThan,
        Op::Greater | Op::BranchGreater(_) => IntCC::SignedGreaterThan,
        Op::LessUnsigned | Op::BranchLessUnsigned(_) => IntCC::UnsignedLessThan,
        Op::GreaterUnsigned | Op::BranchGreaterUnsigned(_) => IntCC::UnsignedGreaterThan,
        _ => return None,
    })
}

struct Sequence {
    block: ScalarBlock,
    operator: Option<usize>,
    branch: Option<(usize, bool)>,
}
fn sequence(body: &[Op], start: usize, stacked: bool) -> Option<Sequence> {
    let mut pc = start;
    let left = if stacked {
        ScalarInput::Stack
    } else {
        pc += 1;
        input(body.get(start)?)?
    };
    let field = if let Some(Op::Field(index)) = body.get(pc) {
        pc += 1;
        Some(*index)
    } else {
        None
    };
    let binary = body
        .get(pc)
        .and_then(input)
        .zip(body.get(pc + 1))
        .filter(|(_, op)| {
            matches!(
                op,
                Op::Add | Op::Sub | Op::Mul | Op::BitAnd | Op::BitOr | Op::BitXor
            ) || comparison(op).is_some()
        });
    let mut operator = None;
    let mut branch = None;
    let mut right = ScalarInput::Constant(0);
    if let Some((rhs, op)) = binary {
        right = rhs;
        operator = Some(pc + 1);
        pc += 2;
        match op {
            Op::BranchEqual(t)
            | Op::BranchNotEqual(t)
            | Op::BranchLess(t)
            | Op::BranchGreater(t)
            | Op::BranchLessUnsigned(t)
            | Op::BranchGreaterUnsigned(t) => branch = Some((*t, true)),
            _ => (),
        }
    }
    if branch.is_none() {
        match body.get(pc) {
            Some(Op::BranchTrue(t)) => {
                branch = Some((*t, true));
                pc += 1;
            }
            Some(Op::BranchFalse(t)) => {
                branch = Some((*t, false));
                pc += 1;
            }
            _ => (),
        }
    }
    if pc - start < 2
        || branch.is_some_and(|(t, _)| i32::try_from(t).is_err())
        || i32::try_from(pc).is_err()
    {
        return None;
    }
    Some(Sequence {
        block: ScalarBlock {
            left,
            field,
            right,
            end: pc,
            peak_growth: usize::from(!stacked) + usize::from(binary.is_some()),
            branches: branch.is_some(),
        },
        operator,
        branch,
    })
}

pub(super) fn compile(
    module: &mut JITModule,
    serial: usize,
    body: &[Op],
) -> Result<Option<(FuncId, BTreeMap<usize, ScalarBlock>)>, Error> {
    let mut sequences = Vec::new();
    let mut pc = 0;
    while pc < body.len() {
        if let Some(seq) = sequence(body, pc, false).or_else(|| sequence(body, pc, true)) {
            let end = seq.block.end;
            sequences.push((pc, seq));
            pc = end;
        } else {
            pc += 1;
        }
    }
    if sequences.is_empty() {
        return Ok(None);
    }
    let mut ctx = module.make_context();
    for _ in 0..3 {
        ctx.func.signature.params.push(AbiParam::new(types::I32));
    }
    ctx.func.signature.returns.push(AbiParam::new(types::I32));
    let id = module.declare_function(
        &format!("scalar_{serial}"),
        Linkage::Local,
        &ctx.func.signature,
    )?;
    let mut fctx = FunctionBuilderContext::new();
    let mut b = FunctionBuilder::new(&mut ctx.func, &mut fctx);
    let entry = b.create_block();
    b.append_block_params_for_function_params(entry);
    b.switch_to_block(entry);
    let args = b.block_params(entry).to_vec();
    let default = b.create_block();
    let mut switch = Switch::new();
    let labels: Vec<_> = sequences
        .iter()
        .map(|(pc, _)| {
            let l = b.create_block();
            switch.set_entry(*pc as u128, l);
            l
        })
        .collect();
    switch.emit(&mut b, args[0], default);
    b.switch_to_block(default);
    b.ins().return_(&[args[1]]);
    let mut blocks = BTreeMap::new();
    for ((pc, seq), label) in sequences.into_iter().zip(labels) {
        b.switch_to_block(label);
        let operand = |b: &mut FunctionBuilder, src, arg| match src {
            ScalarInput::Constant(n) => b.ins().iconst(types::I32, i64::from(n)),
            _ => arg,
        };
        let left = if seq.block.field.is_some() {
            args[1]
        } else {
            operand(&mut b, seq.block.left, args[1])
        };
        let right = operand(&mut b, seq.block.right, args[2]);
        let result = match seq.operator.map(|i| &body[i]) {
            None => left,
            Some(Op::Add) => b.ins().iadd(left, right),
            Some(Op::Sub) => b.ins().isub(left, right),
            Some(Op::Mul) => b.ins().imul(left, right),
            Some(Op::BitAnd) => b.ins().band(left, right),
            Some(Op::BitOr) => b.ins().bor(left, right),
            Some(Op::BitXor) => b.ins().bxor(left, right),
            Some(op) => {
                let cmp = b.ins().icmp(comparison(op).unwrap(), left, right);
                b.ins().uextend(types::I32, cmp)
            }
        };
        let result = if let Some((target, positive)) = seq.branch {
            let taken = b.ins().iconst(types::I32, target as i64);
            let next = b.ins().iconst(types::I32, seq.block.end as i64);
            if positive {
                b.ins().select(result, taken, next)
            } else {
                b.ins().select(result, next, taken)
            }
        } else {
            result
        };
        b.ins().return_(&[result]);
        blocks.insert(pc, seq.block);
    }
    b.seal_all_blocks();
    b.finalize();
    module.define_function(id, &mut ctx)?;
    Ok(Some((id, blocks)))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn native_i4_blocks_wrap_and_branch_with_opcode_signedness() {
        let ops = [
            Op::Arg(0),
            Op::Int(1),
            Op::Add,
            Op::Load(0),
            Op::Arg(1),
            Op::LessUnsigned,
            Op::BranchFalse(12),
            Op::Int(1),
            Op::AddChecked,
        ];
        let mut module = JITModule::new(
            cranelift_jit::JITBuilder::new(cranelift_module::default_libcall_names()).unwrap(),
        );
        let (id, blocks) = compile(&mut module, 0, &ops).unwrap().unwrap();
        module.finalize_definitions().unwrap();
        let run = unsafe {
            std::mem::transmute::<*const u8, super::super::ScalarFn>(
                module.get_finalized_function(id),
            )
        };
        assert_eq!(blocks.keys().copied().collect::<Vec<_>>(), [0, 3]);
        assert_eq!(unsafe { run(0, i32::MAX, 0) }, i32::MIN);
        assert_eq!(unsafe { run(3, -1, 1) }, 12);
        assert_eq!(unsafe { run(3, 1, -1) }, 7);
    }

    #[test]
    fn managed_fuel_and_intermediate_stack_faults_match_instruction_execution() {
        use super::super::{CodeArena, EntryTier, State};
        use std::{
            cell::{Cell, RefCell},
            rc::Rc,
        };
        let image = neoclr::assemble(".module ScalarTest\n.entry Main\n.function Main() -> Int32\nldc.i4 2147483647\nldc.i4 1\nadd\nret\n.end").unwrap();
        let module = JITModule::new(
            cranelift_jit::JITBuilder::new(cranelift_module::default_libcall_names()).unwrap(),
        );
        let tier = Rc::new(EntryTier {
            observe_relationships: false,
            source_only: None,
            app: image.name.clone(),
            state: RefCell::new(State {
                trace: false,
                admissions: Vec::new(),
                code: Rc::new(CodeArena(RefCell::new(Some(module)), Cell::new(false))),
                direct_scalar: true,
                promotion_after: Some(1),
                include_nonleaf: true,
                compiled: 0,
                bodies: Default::default(),
                descriptors: Default::default(),
                dispatch: Default::default(),
                warming: Default::default(),
                materialized: Default::default(),
            }),
        });
        for (instructions, stack) in [(12, 4), (2, 4), (12, 1)] {
            let limits = neoclr::Limits {
                instructions,
                stack,
                ..Default::default()
            };
            let run = || {
                neoclr::run(&image, limits)
                    .map(|result| result.value)
                    .map_err(|e| (e.code, e.message, e.function, e.instruction))
            };
            let reference = run();
            let native = neoclr::entry_tier::scoped(tier.clone(), run);
            assert_eq!(native, reference);
            assert_eq!(native.is_ok(), instructions == 12 && stack == 4);
        }
        let fields = neoclr::assemble(".module ScalarFields\n.entry Read\n.type Pair\n.field Number Int32\n.end\n.function Read() -> Int32\n.local Pair saved\nldc.i4 41\nnewobj Pair\nstloc saved\nldloc saved\nldfld 0\nldc.i4 1\nadd\nret\n.end").unwrap();
        let value = neoclr::entry_tier::scoped(tier.clone(), || {
            neoclr::run(&fields, neoclr::Limits::default())
        })
        .unwrap()
        .value;
        assert_eq!(value, neoclr::Value::Int32(42));
        assert!(
            tier.state
                .borrow()
                .bodies
                .values()
                .flatten()
                .any(|b| b.scalar_block(0).is_some())
        );
    }

    #[test]
    fn checked_arithmetic_field_stores_and_bounds_checks_stay_at_service_boundaries() {
        for terminal in [
            Op::AddChecked,
            Op::Divide,
            Op::SetField(0),
            Op::ArrayElement(neoclr::metadata::Type::Int32),
        ] {
            let seq =
                sequence(&[Op::Arg(0), Op::Field(2), Op::Load(1), terminal], 0, false).unwrap();
            assert_eq!(seq.block.field, Some(2));
            assert_eq!(seq.block.end, 2);
            assert!(seq.operator.is_none());
        }
    }
}
