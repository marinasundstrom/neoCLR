//! Preserve the runtime's defined unchecked floating-to-integer conversion policy.
use cranelift_codegen::ir::{self, InstBuilder, types};
use cranelift_frontend::FunctionBuilder;
use neoclr::metadata::Instruction as Op;

pub(crate) fn supports(op: &Op) -> bool {
    matches!(
        op,
        Op::ConvertInt8
            | Op::ConvertUInt8
            | Op::ConvertInt16
            | Op::ConvertUInt16
            | Op::ConvertInt32
            | Op::ConvertUInt32
            | Op::ConvertInt64
            | Op::ConvertUInt64
            | Op::ConvertNativeInt
            | Op::ConvertNativeUInt
    )
}

pub(crate) fn emit(b: &mut FunctionBuilder<'_>, op: &Op, value: ir::Value) -> ir::Value {
    let (bits, signed) = match op {
        Op::ConvertInt8 => (8, true),
        Op::ConvertUInt8 => (8, false),
        Op::ConvertInt16 => (16, true),
        Op::ConvertUInt16 => (16, false),
        Op::ConvertInt32 => (32, true),
        Op::ConvertUInt32 => (32, false),
        Op::ConvertInt64 | Op::ConvertNativeInt => (64, true),
        Op::ConvertUInt64 | Op::ConvertNativeUInt => (64, false),
        _ => unreachable!("validated floating conversion"),
    };
    let target = if bits <= 32 { types::I32 } else { types::I64 };
    // Nontrapping Cranelift conversions truncate, saturate and map NaN to zero.
    let converted = if signed {
        b.ins().fcvt_to_sint_sat(target, value)
    } else {
        b.ins().fcvt_to_uint_sat(target, value)
    };
    if bits >= 32 {
        return converted;
    }
    let max = b
        .ins()
        .iconst(types::I32, (1i64 << (bits - u32::from(signed))) - 1);
    if signed {
        let min = b.ins().iconst(types::I32, -(1i64 << (bits - 1)));
        let bounded = b.ins().smax(converted, min);
        b.ins().smin(bounded, max)
    } else {
        b.ins().umin(converted, max)
    }
}
