//! Bounded normal-exit finally lowering; this is not guest exception dispatch.
use super::{invalid, pe};
use crate::{Fault, cil, metadata::Type};

pub(super) fn expand(
    body: &pe::MethodBody<'_>,
    mut code: Vec<cil::Instruction>,
    signature: impl Iterator<Item = Type>,
) -> Result<Vec<cil::Instruction>, Fault> {
    use cil::Operation as Op;
    if body.exception_regions.is_empty() {
        if code
            .iter()
            .any(|i| matches!(i.operation, Op::Leave(_) | Op::EndFinally))
        {
            return Err(invalid(
                "leave/endfinally require an admitted finally region",
            ));
        }
        return Ok(code);
    }
    if body.exception_regions.len() != 1
        || body.exception_regions[0].kind != pe::ExceptionKind::Finally
    {
        return Err(invalid(
            "only one nonnested finally region is executable; catch/filter/fault remain unsupported",
        ));
    }
    if signature
        .into_iter()
        .any(|t| !matches!(t, Type::Int32 | Type::UInt32 | Type::Boolean | Type::Void))
    {
        return Err(invalid("finally execution requires I4 storage signatures"));
    }
    let region = &body.exception_regions[0];
    let handler_end = region.handler_offset + region.handler_length;
    if region.try_offset != 0 || region.try_length != region.handler_offset {
        return Err(invalid(
            "finally profile requires an initial try followed by its handler",
        ));
    }
    let boundary = |offset| code.binary_search_by_key(&offset, |i| i.offset).ok();
    let handler = boundary(region.handler_offset)
        .ok_or_else(|| invalid("handler is not an instruction boundary"))?;
    let end = boundary(handler_end)
        .ok_or_else(|| invalid("handler end must precede an outside instruction"))?;
    if !matches!(code[end - 1].operation, Op::EndFinally) {
        return Err(invalid("finally handler must end with endfinally"));
    }
    // Fault-capable instructions are rejected, not silently given normal-only
    // cleanup semantics. Panic/call unwinding is a distinct, unimplemented contract.
    for (pc, instruction) in code.iter().enumerate() {
        let allowed = matches!(
            instruction.operation,
            Op::Nop
                | Op::Int32(_)
                | Op::LoadArgument(_)
                | Op::LoadLocal(_)
                | Op::StoreLocal(_)
                | Op::Dup
                | Op::Pop
                | Op::Add
                | Op::Subtract
                | Op::Multiply
                | Op::Negate
                | Op::BitAnd
                | Op::BitOr
                | Op::BitXor
                | Op::BitNot
                | Op::ShiftLeft
                | Op::ShiftRight
                | Op::Equal
                | Op::Less
                | Op::Greater
                | Op::LessUnsigned
                | Op::GreaterUnsigned
                | Op::Branch(_)
                | Op::BranchTrue(_)
                | Op::BranchFalse(_)
                | Op::BranchCompare(_, _)
                | Op::Switch(_)
                | Op::Leave(_)
                | Op::EndFinally
                | Op::Return
        );
        if !allowed {
            return Err(invalid(
                "fault-capable or unsupported instruction in finally method",
            ));
        }
        if (handler..end).contains(&pc) {
            if pc == end - 1 {
                continue;
            }
            if matches!(
                instruction.operation,
                Op::Branch(_)
                    | Op::BranchTrue(_)
                    | Op::BranchFalse(_)
                    | Op::BranchCompare(_, _)
                    | Op::Switch(_)
                    | Op::Leave(_)
                    | Op::EndFinally
                    | Op::Return
            ) {
                return Err(invalid("finally handler must be straight-line cleanup"));
            }
            continue;
        }
        if matches!(instruction.operation, Op::EndFinally) {
            return Err(invalid("endfinally outside handler"));
        }
        let in_try = pc < handler;
        if let Op::Leave(target) = instruction.operation {
            if !in_try || target < handler_end {
                return Err(invalid("leave must exit the protected region"));
            }
            continue;
        }
        if matches!(instruction.operation, Op::Return) {
            if in_try {
                return Err(invalid("ret cannot exit a protected region; use leave"));
            }
            continue;
        }
        let next = code
            .get(pc + 1)
            .map(|i| i.offset)
            .unwrap_or(body.code.len());
        let targets: Vec<_> = match &instruction.operation {
            Op::Branch(target) => vec![*target],
            Op::BranchTrue(target) | Op::BranchFalse(target) | Op::BranchCompare(_, target) => {
                vec![*target, next]
            }
            Op::Switch(targets) => targets.iter().copied().chain([next]).collect(),
            _ => vec![next],
        };
        for target in targets {
            if (in_try && target >= region.handler_offset) || (!in_try && target < handler_end) {
                return Err(invalid(
                    "ordinary control flow crosses a protected-region boundary",
                ));
            }
        }
    }
    let cleanup = code[handler..end].to_vec();
    let original_count = code.len();
    for pc in 0..handler {
        if let Op::Leave(target) = code[pc].operation {
            if code.len() + cleanup.len() + 1 > 65_536 {
                return Err(invalid("finally expansion budget exceeded"));
            }
            // Synthetic byte offsets are private to lowering and never persisted.
            let start = body.code.len() + code.len() - original_count;
            code[pc].operation = Op::Leave(start);
            for instruction in &cleanup {
                let offset = body.code.len() + code.len() - original_count;
                code.push(cil::Instruction {
                    offset,
                    operation: instruction.operation.clone(),
                });
            }
            let offset = body.code.len() + code.len() - original_count;
            code.push(cil::Instruction {
                offset,
                operation: Op::Branch(target),
            });
        }
    }
    Ok(code)
}
