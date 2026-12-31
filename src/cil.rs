//! Bounded decoding of CLI instruction bytes for the static-call experiment.
//!
//! This is not a PE loader or verifier. The caller must admit the method header,
//! resolve tokens against explicit inputs, and verify signatures and stack effects.

/// Maximum code size admitted by the first experimental decoder (64 KiB).
pub const MAX_CODE_BYTES: usize = 65_536;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Instruction {
    /// Offset within the CIL code stream, excluding the method header.
    pub offset: usize,
    pub operation: Operation,
}

/// Token operands remain module-scoped CLI tokens, never runtime definition indices.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Operation {
    Nop,
    PackValue(u32),
    IsValue(u32),
    UnpackValue(u32),
    /// Standard throw opcode; execution semantics belong to the selected runtime profile.
    Throw,
    /// Normalized neoCLR literal diagnostic; not a distinct persisted opcode.
    Fail(u32),
    /// CLI ldnull; null is assignable to admitted reference types.
    LoadNull,
    LoadArgument(u16),
    /// CLI starg/starg.s, including the instance receiver slot.
    StoreArgument(u16),
    /// CLI ldarga/ldarga.s with a zero-based argument index, including an instance receiver.
    LoadArgumentAddress(u16),
    /// CLI ldloca/ldloca.s with a zero-based local index.
    LoadLocalAddress(u16),
    /// CLI ldobj (0x71), reading typed storage through a managed reference.
    LoadObject(u32),
    /// Standard CLI newarr with a module-scoped element type token.
    NewArray(u32),
    /// Standard CLI ldlen, producing an unsigned native-sized length.
    ArrayLength,
    /// Standard typed CLI ldelem.
    LoadArrayElement(u32),
    /// CLI ldelem.i4/u4 share I4 stack bits; the array supplies storage identity.
    LoadArrayInt32,
    /// CLI stelem.i4; the array supplies its storage identity.
    StoreArrayInt32,
    LoadArrayInt8,
    LoadArrayUInt8,
    StoreArrayInt8,
    LoadArrayInt16,
    LoadArrayUInt16,
    StoreArrayInt16,
    LoadArrayReference,
    StoreArrayReference,
    LoadArrayNativeInt,
    StoreArrayNativeInt,
    LoadArrayInt64,
    StoreArrayInt64,
    LoadArraySingle,
    StoreArraySingle,
    LoadArrayDouble,
    StoreArrayDouble,
    /// Standard CLI ldelema with an exact element type token.
    ArrayAddress(u32),
    /// Standard typed CLI stelem.
    StoreArrayElement(u32),
    InitializeObject(u32),
    /// CLI stobj (0x81), writing typed storage through a managed reference.
    StoreObject(u32),
    LoadLocal(u16),
    StoreLocal(u16),
    Int32(i32),
    /// CLI ldc.i8 (0x21), preserving all 64 bits.
    Int64(i64),
    ConvertFloat32,
    ConvertFloat64,
    ConvertFloatUnsigned,
    ConvertNativeInt,
    /// Standard checked integer conversion (0xb3).
    CheckedInt8,
    /// Standard checked integer conversion (0xb4).
    CheckedUInt8,
    /// Standard checked integer conversion (0xb5).
    CheckedInt16,
    /// Standard checked integer conversion (0xb6).
    CheckedUInt16,
    /// Standard checked integer conversion (0xb7).
    CheckedInt32,
    /// Standard checked integer conversion (0xb8).
    CheckedUInt32,
    /// Standard checked integer conversion (0xb9).
    CheckedInt64,
    /// Standard checked integer conversion (0xba).
    CheckedUInt64,
    /// Standard checked integer conversion (0xd4).
    CheckedNativeInt,
    /// Standard checked integer conversion (0xd5).
    CheckedNativeUInt,
    /// Standard checked integer conversion (0x82).
    CheckedInt8Unsigned,
    /// Standard checked integer conversion (0x86).
    CheckedUInt8Unsigned,
    /// Standard checked integer conversion (0x83).
    CheckedInt16Unsigned,
    /// Standard checked integer conversion (0x87).
    CheckedUInt16Unsigned,
    /// Standard checked integer conversion (0x84).
    CheckedInt32Unsigned,
    /// Standard checked integer conversion (0x88).
    CheckedUInt32Unsigned,
    /// Standard checked integer conversion (0x85).
    CheckedInt64Unsigned,
    /// Standard checked integer conversion (0x89).
    CheckedUInt64Unsigned,
    /// Standard checked integer conversion (0x8a).
    CheckedNativeIntUnsigned,
    /// Standard checked integer conversion (0x8b).
    CheckedNativeUIntUnsigned,

    ConvertNativeUInt,
    ConvertInt64,
    ConvertUInt64,
    /// CLI conv.i4 (0x69), leaving an I4 stack value.
    ConvertInt32,
    ConvertUInt32,
    /// CLI conv.i1 (0x67), truncating and sign-extending to I4.
    ConvertInt8,
    /// CLI conv.u1 (0xD2), truncating and zero-extending to I4.
    ConvertUInt8,
    /// CLI conv.i2 (0x68), truncating and sign-extending to I4.
    ConvertInt16,
    /// CLI conv.u2 (0xD1), truncating and zero-extending to I4.
    ConvertUInt16,
    /// CIL ldc.r4, preserving the encoded IEEE-754 bits.
    Float32(u32),
    /// CIL ldc.r8, preserving the encoded IEEE-754 bits.
    Float64(u64),
    /// Standard CIL add (0x58); operand typing is validated by the loader.
    Add,
    /// Standard CIL sub (0x59), preserving left-minus-right order.
    Subtract,
    /// Standard CIL mul (0x5a).
    Multiply,
    /// Checked CIL arithmetic (0xd6); signedness follows the opcode.
    AddChecked,
    /// Checked CIL arithmetic (0xd7); signedness follows the opcode.
    AddCheckedUnsigned,
    /// Checked CIL arithmetic (0xd8); signedness follows the opcode.
    MultiplyChecked,
    /// Checked CIL arithmetic (0xd9); signedness follows the opcode.
    MultiplyCheckedUnsigned,
    /// Checked CIL arithmetic (0xda); signedness follows the opcode.
    SubtractChecked,
    /// Checked CIL arithmetic (0xdb); signedness follows the opcode.
    SubtractCheckedUnsigned,
    /// Standard CIL neg (0x65), without checked overflow.
    Negate,
    /// Standard CIL and (0x5f).
    BitAnd,
    /// Standard CIL or (0x60).
    BitOr,
    /// Standard CIL xor (0x61).
    BitXor,
    /// Standard CIL not (0x66), the integer bitwise complement.
    BitNot,
    /// Standard CIL shl (0x62).
    ShiftLeft,
    /// Standard CIL shr (0x63), sign-extending right shift.
    ShiftRight,
    ShiftRightUnsigned,
    /// Standard signed CIL div (0x5b).
    Divide,
    DivideUnsigned,
    /// Standard signed CIL rem (0x5d).
    Remainder,
    RemainderUnsigned,
    /// Standard CIL ceq (0xfe01).
    Equal,
    /// Standard signed CIL clt (0xfe04).
    Less,
    /// Standard signed CIL cgt (0xfe02).
    Greater,
    /// CIL clt.un: unsigned I4 or unordered floating comparison.
    LessUnsigned,
    /// CIL cgt.un: unsigned I4 or unordered floating comparison.
    GreaterUnsigned,
    /// CIL br/br.s; operand is an absolute byte offset in this method.
    Branch(usize),
    /// CIL brtrue/brtrue.s, testing nonzero; absolute byte offset.
    BranchTrue(usize),
    /// CIL brfalse/brfalse.s, testing zero; absolute byte offset.
    BranchFalse(usize),
    /// Numeric comparison branch; target is an absolute CIL byte offset.
    BranchCompare(Comparison, usize),
    /// CLI switch targets as absolute method byte offsets; out-of-range I4 falls through.
    Switch(Vec<usize>),
    /// CLI leave/leave.s; clears the evaluation stack and exits protected scopes.
    Leave(usize),
    /// CLI endfinally; execution requires an admitted finally region.
    EndFinally,
    Dup,
    Pop,
    Call(u32),
    /// Standard ldftn method pointer, admitted only for checked callable construction.
    LoadFunction(u32),
    /// Standard ldvirtftn: resolves an instance dispatch target and checks the receiver.
    LoadVirtualFunction(u32),
    /// Atomic constrained. prefix and its call/callvirt, preserving prefix boundaries.
    ConstrainedCall {
        implementing_type: u32,
        method: u32,
        instance: bool,
    },
    /// Standard callvirt for supported nominal and structural callable targets.
    CallVirtual(u32),
    Construct(u32),
    LoadStaticField(u32),
    StoreStaticField(u32),
    LoadField(u32),
    LoadFieldAddress(u32),
    StoreField(u32),
    Return,
    LoadString(u32),
    LoadTypeToken(u32),
    /// Standard castclass; token resolution and reference admission belong to the loader.
    CastClass(u32),
    /// Standard isinst; the loader resolves the token and enforces the supported target profile.
    IsInstance(u32),
    /// Standard box with a type token.
    BoxValue(u32),
    /// Standard unbox.any with a type token.
    UnboxAny(u32),
}

/// CLI numeric branch predicates. Unsigned variants also include unordered floats.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Comparison {
    Equal,
    NotEqual,
    Less,
    LessOrEqual,
    Greater,
    GreaterOrEqual,
    LessUnsigned,
    LessOrEqualUnsigned,
    GreaterUnsigned,
    GreaterOrEqualUnsigned,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DecodeError {
    pub offset: usize,
    pub message: String,
}

impl std::fmt::Display for DecodeError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "IL_{:04x}: {}", self.offset, self.message)
    }
}
impl std::error::Error for DecodeError {}

/// Decode a complete code stream, rejecting unsupported bytes even after `ret`.
///
/// A successful decode establishes instruction framing and in-method branch
/// boundaries. In particular, token
/// existence, MemberRef method/field signatures, static-call eligibility, local and
/// argument bounds, maxstack, and valid returns still require metadata and verification.
pub fn decode(code: &[u8]) -> Result<Vec<Instruction>, DecodeError> {
    decode_extended(code, false)
}

pub(crate) fn decode_extended(
    code: &[u8],
    value_operations: bool,
) -> Result<Vec<Instruction>, DecodeError> {
    if code.len() > MAX_CODE_BYTES {
        return Err(DecodeError {
            offset: 0,
            message: "method exceeds 64 KiB code limit".into(),
        });
    }
    if code.is_empty() {
        return Err(DecodeError {
            offset: 0,
            message: "empty CIL code stream".into(),
        });
    }
    let mut result = Vec::new();
    let mut cursor = 0;
    while cursor < code.len() {
        let offset = cursor;
        let error = |message: &str| DecodeError {
            offset,
            message: message.into(),
        };
        let opcode = code[cursor];
        cursor += 1;
        let mut read = |size: usize| -> Result<&[u8], DecodeError> {
            let end = cursor
                .checked_add(size)
                .ok_or_else(|| error("operand size overflow"))?;
            let bytes = code
                .get(cursor..end)
                .ok_or_else(|| error("truncated operand"))?;
            cursor = end;
            Ok(bytes)
        };
        let operation = match opcode {
            0x00 => Operation::Nop,
            0x14 => Operation::LoadNull,
            0x02..=0x05 => Operation::LoadArgument(u16::from(opcode - 0x02)),
            0x06..=0x09 => Operation::LoadLocal(u16::from(opcode - 0x06)),
            0x0a..=0x0d => Operation::StoreLocal(u16::from(opcode - 0x0a)),
            0x0e => Operation::LoadArgument(u16::from(read(1)?[0])),
            0x10 => Operation::StoreArgument(u16::from(read(1)?[0])),
            0x0f => Operation::LoadArgumentAddress(u16::from(read(1)?[0])),
            0x12 => Operation::LoadLocalAddress(u16::from(read(1)?[0])),
            0x11 => Operation::LoadLocal(u16::from(read(1)?[0])),
            0x13 => Operation::StoreLocal(u16::from(read(1)?[0])),
            0x15..=0x1e => Operation::Int32(i32::from(opcode) - 0x16),
            0x1f => Operation::Int32(i32::from(read(1)?[0] as i8)),
            0x20 => Operation::Int32(i32::from_le_bytes(read(4)?.try_into().unwrap())),
            0x21 => Operation::Int64(i64::from_le_bytes(read(8)?.try_into().unwrap())),
            0x6b => Operation::ConvertFloat32,
            0x6c => Operation::ConvertFloat64,
            0x76 => Operation::ConvertFloatUnsigned,
            0xb3 => Operation::CheckedInt8,
            0xb4 => Operation::CheckedUInt8,
            0xb5 => Operation::CheckedInt16,
            0xb6 => Operation::CheckedUInt16,
            0xb7 => Operation::CheckedInt32,
            0xb8 => Operation::CheckedUInt32,
            0xb9 => Operation::CheckedInt64,
            0xba => Operation::CheckedUInt64,
            0xd4 => Operation::CheckedNativeInt,
            0xd5 => Operation::CheckedNativeUInt,
            0x82 => Operation::CheckedInt8Unsigned,
            0x86 => Operation::CheckedUInt8Unsigned,
            0x83 => Operation::CheckedInt16Unsigned,
            0x87 => Operation::CheckedUInt16Unsigned,
            0x84 => Operation::CheckedInt32Unsigned,
            0x88 => Operation::CheckedUInt32Unsigned,
            0x85 => Operation::CheckedInt64Unsigned,
            0x89 => Operation::CheckedUInt64Unsigned,
            0x8a => Operation::CheckedNativeIntUnsigned,
            0x8b => Operation::CheckedNativeUIntUnsigned,
            0xd3 => Operation::ConvertNativeInt,
            0xe0 => Operation::ConvertNativeUInt,
            0x6a => Operation::ConvertInt64,
            0x6e => Operation::ConvertUInt64,
            0x5c => Operation::DivideUnsigned,
            0x5e => Operation::RemainderUnsigned,
            0x64 => Operation::ShiftRightUnsigned,
            0x69 => Operation::ConvertInt32,
            0x6d => Operation::ConvertUInt32,
            0x67 => Operation::ConvertInt8,
            0xd2 => Operation::ConvertUInt8,
            0x68 => Operation::ConvertInt16,
            0xd1 => Operation::ConvertUInt16,
            0x8d => Operation::NewArray(u32::from_le_bytes(read(4)?.try_into().unwrap())),
            0x8e => Operation::ArrayLength,
            0x90 => Operation::LoadArrayInt8,
            0x91 => Operation::LoadArrayUInt8,
            0x92 => Operation::LoadArrayInt16,
            0x93 => Operation::LoadArrayUInt16,
            0x9c => Operation::StoreArrayInt8,
            0x9d => Operation::StoreArrayInt16,
            0x94 | 0x95 => Operation::LoadArrayInt32,
            0x9a => Operation::LoadArrayReference,
            0xa2 => Operation::StoreArrayReference,
            0x97 => Operation::LoadArrayNativeInt,
            0x9b => Operation::StoreArrayNativeInt,
            0x9e => Operation::StoreArrayInt32,
            0x96 => Operation::LoadArrayInt64,
            0x9f => Operation::StoreArrayInt64,
            0x98 => Operation::LoadArraySingle,
            0xa0 => Operation::StoreArraySingle,
            0x99 => Operation::LoadArrayDouble,
            0xa1 => Operation::StoreArrayDouble,
            0x8f => Operation::ArrayAddress(u32::from_le_bytes(read(4)?.try_into().unwrap())),
            0xa3 => Operation::LoadArrayElement(u32::from_le_bytes(read(4)?.try_into().unwrap())),
            0xa4 => Operation::StoreArrayElement(u32::from_le_bytes(read(4)?.try_into().unwrap())),
            0x71 => Operation::LoadObject(u32::from_le_bytes(read(4)?.try_into().unwrap())),
            0x81 => Operation::StoreObject(u32::from_le_bytes(read(4)?.try_into().unwrap())),
            0x22 => Operation::Float32(u32::from_le_bytes(read(4)?.try_into().unwrap())),
            0x23 => Operation::Float64(u64::from_le_bytes(read(8)?.try_into().unwrap())),
            0xdc => Operation::EndFinally,
            0xdd | 0xde => {
                let displacement = if opcode == 0xde {
                    i32::from(read(1)?[0] as i8)
                } else {
                    i32::from_le_bytes(read(4)?.try_into().unwrap())
                };
                let target = cursor as i64 + i64::from(displacement);
                if target < 0 || target >= code.len() as i64 {
                    return Err(error("leave target outside method"));
                }
                Operation::Leave(target as usize)
            }
            0x45 => {
                let count = u32::from_le_bytes(read(4)?.try_into().unwrap()) as usize;
                let size = count
                    .checked_mul(4)
                    .ok_or_else(|| error("switch table size overflow"))?;
                let table = read(size)?;
                let base = cursor as i64;
                let mut targets = Vec::with_capacity(count);
                for entry in table.chunks_exact(4) {
                    let target = base + i64::from(i32::from_le_bytes(entry.try_into().unwrap()));
                    if target < 0 || target >= code.len() as i64 {
                        return Err(error("switch target outside method"));
                    }
                    targets.push(target as usize);
                }
                Operation::Switch(targets)
            }
            0x2b..=0x44 => {
                let displacement = if opcode <= 0x37 {
                    i32::from(read(1)?[0] as i8)
                } else {
                    i32::from_le_bytes(read(4)?.try_into().unwrap())
                };
                let target = cursor as i64 + i64::from(displacement);
                if target < 0 || target >= code.len() as i64 {
                    return Err(error("branch target outside method"));
                }
                match opcode {
                    0x2b | 0x38 => Operation::Branch(target as usize),
                    0x2c | 0x39 => Operation::BranchFalse(target as usize),
                    0x2d | 0x3a => Operation::BranchTrue(target as usize),
                    op => Operation::BranchCompare(
                        match op {
                            0x2e | 0x3b => Comparison::Equal,
                            0x2f | 0x3c => Comparison::GreaterOrEqual,
                            0x30 | 0x3d => Comparison::Greater,
                            0x31 | 0x3e => Comparison::LessOrEqual,
                            0x32 | 0x3f => Comparison::Less,
                            0x33 | 0x40 => Comparison::NotEqual,
                            0x34 | 0x41 => Comparison::GreaterOrEqualUnsigned,
                            0x35 | 0x42 => Comparison::GreaterUnsigned,
                            0x36 | 0x43 => Comparison::LessOrEqualUnsigned,
                            _ => Comparison::LessUnsigned,
                        },
                        target as usize,
                    ),
                }
            }
            0x5b => Operation::Divide,
            0x5d => Operation::Remainder,
            0xd6 => Operation::AddChecked,
            0xd7 => Operation::AddCheckedUnsigned,
            0xd8 => Operation::MultiplyChecked,
            0xd9 => Operation::MultiplyCheckedUnsigned,
            0xda => Operation::SubtractChecked,
            0xdb => Operation::SubtractCheckedUnsigned,
            0x58 => Operation::Add,
            0x59 => Operation::Subtract,
            0x5a => Operation::Multiply,
            0x65 => Operation::Negate,
            0x5f => Operation::BitAnd,
            0x60 => Operation::BitOr,
            0x61 => Operation::BitXor,
            0x62 => Operation::ShiftLeft,
            0x63 => Operation::ShiftRight,
            0x66 => Operation::BitNot,
            0x25 => Operation::Dup,
            0x26 => Operation::Pop,
            opcode @ (0x74 | 0x75 | 0x8c | 0xa5) => {
                let token = u32::from_le_bytes(read(4)?.try_into().unwrap());
                if !matches!(token >> 24, 0x01 | 0x02 | 0x1b) || token & 0xffffff == 0 {
                    return Err(error("reference/value conversion requires a type token"));
                }
                match opcode {
                    0x74 => Operation::CastClass(token),
                    0x75 => Operation::IsInstance(token),
                    0x8c => Operation::BoxValue(token),
                    _ => Operation::UnboxAny(token),
                }
            }
            0xd0 => {
                let token = u32::from_le_bytes(read(4)?.try_into().unwrap());
                if !matches!(token >> 24, 0x01 | 0x02 | 0x1b) || token & 0xffffff == 0 {
                    return Err(error("ldtoken requires a non-nil type token"));
                }
                Operation::LoadTypeToken(token)
            }
            0x28 | 0x73 | 0x6f => {
                let token = u32::from_le_bytes(read(4)?.try_into().unwrap());
                if !(matches!(token >> 24, 0x06 | 0x0a) || opcode != 0x73 && token >> 24 == 0x2b)
                    || token & 0x00ff_ffff == 0
                {
                    return Err(error(
                        "call/newobj requires a supported non-nil method token",
                    ));
                }
                if opcode == 0x28 {
                    Operation::Call(token)
                } else if opcode == 0x6f {
                    Operation::CallVirtual(token)
                } else {
                    Operation::Construct(token)
                }
            }
            0x7b | 0x7c | 0x7d | 0x7e | 0x80 => {
                let token = u32::from_le_bytes(read(4)?.try_into().unwrap());
                if !matches!(token >> 24, 0x04 | 0x0a) || token & 0x00ff_ffff == 0 {
                    return Err(error(
                        "field access requires a non-nil Field or MemberRef token",
                    ));
                }
                if opcode == 0x7b {
                    Operation::LoadField(token)
                } else if opcode == 0x7c {
                    Operation::LoadFieldAddress(token)
                } else if opcode == 0x7e {
                    Operation::LoadStaticField(token)
                } else if opcode == 0x80 {
                    Operation::StoreStaticField(token)
                } else {
                    Operation::StoreField(token)
                }
            }
            0x2a => Operation::Return,
            0x72 => {
                let token = u32::from_le_bytes(read(4)?.try_into().unwrap());
                if token >> 24 != 0x70 || token & 0x00ff_ffff == 0 {
                    return Err(error("ldstr requires a nonzero user-string heap token"));
                }
                Operation::LoadString(token)
            }
            0xf0..=0xf2 if value_operations => {
                let token = u32::from_le_bytes(read(4)?.try_into().unwrap());
                if !matches!(token >> 24, 1 | 2 | 0x1b) || token & 0xffffff == 0 {
                    return Err(error("Value operation requires a non-nil type token"));
                }
                match opcode {
                    0xf0 => Operation::PackValue(token),
                    0xf1 => Operation::IsValue(token),
                    _ => Operation::UnpackValue(token),
                }
            }
            0x7a => Operation::Throw,
            0xfe => match read(1)?[0] {
                0x16 => {
                    let implementing_type = u32::from_le_bytes(read(4)?.try_into().unwrap());
                    if !matches!(implementing_type >> 24, 1 | 2 | 0x1b)
                        || implementing_type & 0xffffff == 0
                    {
                        return Err(error("constrained. requires a non-nil type token"));
                    }
                    let call = read(1)?[0];
                    if !matches!(call, 0x28 | 0x6f) {
                        return Err(error("constrained. requires adjacent call or callvirt"));
                    }
                    let method = u32::from_le_bytes(read(4)?.try_into().unwrap());
                    if !matches!(method >> 24, 6 | 10 | 0x2b) || method & 0xffffff == 0 {
                        return Err(error("constrained. requires a non-nil method token"));
                    }
                    Operation::ConstrainedCall {
                        implementing_type,
                        method,
                        instance: call == 0x6f,
                    }
                }
                0x15 => {
                    let token = u32::from_le_bytes(read(4)?.try_into().unwrap());
                    if !matches!(token >> 24, 0x01 | 0x02 | 0x1b) || token & 0xffffff == 0 {
                        return Err(error("initobj requires a non-nil type token"));
                    }
                    Operation::InitializeObject(token)
                }
                opcode @ (0x06 | 0x07) => {
                    let token = u32::from_le_bytes(read(4)?.try_into().unwrap());
                    if !matches!(token >> 24, 0x06 | 0x0a | 0x2b) || token & 0xffffff == 0 {
                        return Err(error(
                            "method pointer requires a non-nil MethodDef, MemberRef or MethodSpec",
                        ));
                    }
                    if opcode == 0x07 {
                        Operation::LoadVirtualFunction(token)
                    } else {
                        Operation::LoadFunction(token)
                    }
                }
                0x01 => Operation::Equal,
                0x04 => Operation::Less,
                0x02 => Operation::Greater,
                0x03 => Operation::GreaterUnsigned,
                0x05 => Operation::LessUnsigned,
                op @ (0x09..=0x0e) => {
                    let index = u16::from_le_bytes(read(2)?.try_into().unwrap());
                    match op {
                        0x09 => Operation::LoadArgument(index),
                        0x0a => Operation::LoadArgumentAddress(index),
                        0x0b => Operation::StoreArgument(index),
                        0x0d => Operation::LoadLocalAddress(index),
                        0x0c => Operation::LoadLocal(index),
                        _ => Operation::StoreLocal(index),
                    }
                }
                op => return Err(error(&format!("unsupported opcode 0xfe{op:02x}"))),
            },
            op => return Err(error(&format!("unsupported opcode 0x{op:02x}"))),
        };
        result.push(Instruction { offset, operation });
    }
    for instruction in &result {
        let targets: &[usize] = match &instruction.operation {
            Operation::Leave(target)
            | Operation::Branch(target)
            | Operation::BranchTrue(target)
            | Operation::BranchFalse(target)
            | Operation::BranchCompare(_, target) => std::slice::from_ref(target),
            Operation::Switch(targets) => targets,
            _ => &[],
        };
        for &target in targets {
            if result.binary_search_by_key(&target, |i| i.offset).is_err() {
                return Err(DecodeError {
                    offset: instruction.offset,
                    message: "branch target is not an instruction boundary".into(),
                });
            }
        }
    }
    Ok(result)
}

#[cfg(test)]
mod initialization_tests {
    use super::*;

    #[test]
    fn initobj_requires_complete_non_nil_type_token() {
        assert!(matches!(
            decode(&[0xfe, 0x15, 1, 0, 0, 0x1b]).unwrap()[0].operation,
            Operation::InitializeObject(0x1b000001)
        ));
        for bytes in [
            &[0xfe, 0x15, 1, 0][..],
            &[0xfe, 0x15, 0, 0, 0, 0x1b],
            &[0xfe, 0x15, 1, 0, 0, 0x06],
        ] {
            assert!(decode(bytes).is_err());
        }
    }
}

#[cfg(test)]
mod wide_integer_tests {
    use super::*;
    #[test]
    fn ldc_i8_requires_eight_bytes_and_preserves_high_bits() {
        let mut bytes = vec![0x21];
        bytes.extend_from_slice(&i64::MIN.to_le_bytes());
        assert_eq!(
            decode(&bytes).unwrap()[0].operation,
            Operation::Int64(i64::MIN)
        );
        for length in 1..9 {
            assert!(decode(&bytes[..length]).is_err());
        }
        let operations: Vec<_> = decode(&[0x6a, 0x6e, 0x5c, 0x5e, 0x64])
            .unwrap()
            .into_iter()
            .map(|i| i.operation)
            .collect();
        assert_eq!(
            operations,
            vec![
                Operation::ConvertInt64,
                Operation::ConvertUInt64,
                Operation::DivideUnsigned,
                Operation::RemainderUnsigned,
                Operation::ShiftRightUnsigned
            ]
        );
    }
}

#[cfg(test)]
mod array_token_tests {
    use super::*;
    #[test]
    fn reference_array_operations_have_no_token_operand() {
        let instructions = decode(&[0x9a, 0xa2, 0x2a]).unwrap();
        assert_eq!(instructions[0].operation, Operation::LoadArrayReference);
        assert_eq!(instructions[1].operation, Operation::StoreArrayReference);
        assert_eq!(instructions[2].offset, 2);
    }

    #[test]
    fn compact_i4_array_operations_have_no_token_operand() {
        let instructions = decode(&[0x94, 0x9e, 0x2a]).unwrap();
        assert_eq!(instructions[0].operation, Operation::LoadArrayInt32);
        assert_eq!(instructions[1].operation, Operation::StoreArrayInt32);
        assert_eq!(instructions[2].offset, 2);
    }

    #[test]
    fn compact_wide_array_operations_have_no_token_operand() {
        for (opcode, expected) in [
            (0x96, Operation::LoadArrayInt64),
            (0x9f, Operation::StoreArrayInt64),
            (0x98, Operation::LoadArraySingle),
            (0xa0, Operation::StoreArraySingle),
            (0x99, Operation::LoadArrayDouble),
            (0xa1, Operation::StoreArrayDouble),
        ] {
            let instructions = decode(&[opcode, 0x2a]).unwrap();
            assert_eq!(instructions[0].operation, expected);
            assert_eq!(instructions[1].offset, 1);
        }
    }

    #[test]
    fn compact_narrow_array_operations_have_no_token_operand() {
        for (opcode, expected) in [
            (0x90, Operation::LoadArrayInt8),
            (0x91, Operation::LoadArrayUInt8),
            (0x92, Operation::LoadArrayInt16),
            (0x93, Operation::LoadArrayUInt16),
            (0x9c, Operation::StoreArrayInt8),
            (0x9d, Operation::StoreArrayInt16),
        ] {
            let instructions = decode(&[opcode, 0x2a]).unwrap();
            assert_eq!(instructions[0].operation, expected);
            assert_eq!(instructions[1].offset, 1);
        }
    }

    #[test]
    fn native_and_u4_array_operations_have_no_token_operand() {
        for (opcode, expected) in [
            (0x95, Operation::LoadArrayInt32),
            (0x97, Operation::LoadArrayNativeInt),
            (0x9b, Operation::StoreArrayNativeInt),
        ] {
            let instructions = decode(&[opcode, 0x2a]).unwrap();
            assert_eq!(instructions[0].operation, expected);
            assert_eq!(instructions[1].offset, 1);
        }
    }

    #[test]
    fn array_instructions_require_complete_token_operands() {
        for (opcode, expected) in [
            (0x8d, Operation::NewArray(0x1b000001)),
            (0x8f, Operation::ArrayAddress(0x1b000001)),
            (0xa3, Operation::LoadArrayElement(0x1b000001)),
            (0xa4, Operation::StoreArrayElement(0x1b000001)),
        ] {
            let bytes = [opcode, 1, 0, 0, 0x1b];
            assert_eq!(decode(&bytes).unwrap()[0].operation, expected);
            for length in 1..5 {
                assert!(decode(&bytes[..length]).is_err());
            }
        }
    }
}

#[cfg(test)]
mod argument_store_tests {
    use super::*;
    #[test]
    fn starg_decodes_both_index_widths_and_rejects_truncation() {
        assert_eq!(
            decode(&[0x10, 7]).unwrap()[0].operation,
            Operation::StoreArgument(7)
        );
        assert_eq!(
            decode(&[0xfe, 0x0b, 0, 1]).unwrap()[0].operation,
            Operation::StoreArgument(256)
        );
        for bytes in [&[0x10][..], &[0xfe, 0x0b], &[0xfe, 0x0b, 1]] {
            assert!(decode(bytes).is_err());
        }
    }
}

#[cfg(test)]
mod generic_call_tests {
    use super::*;

    #[test]
    fn method_specs_are_call_and_function_pointer_operands_but_not_constructors() {
        for opcode in [0x28, 0x6f] {
            assert!(decode(&[opcode, 1, 0, 0, 0x2b]).is_ok());
            assert!(decode(&[opcode, 0, 0, 0, 0x2b]).is_err());
        }
        assert!(decode(&[0x73, 1, 0, 0, 0x2b]).is_err());
        assert!(decode(&[0xfe, 0x06, 1, 0, 0, 0x2b]).is_ok());
        assert!(decode(&[0xfe, 0x06, 0, 0, 0, 0x2b]).is_err());
        for table in [0x06, 0x0a, 0x2b] {
            assert_eq!(
                decode(&[0xfe, 0x07, 1, 0, 0, table]).unwrap()[0].operation,
                Operation::LoadVirtualFunction((u32::from(table) << 24) | 1)
            );
            assert!(decode(&[0xfe, 0x07, 0, 0, 0, table]).is_err());
        }
        assert!(decode(&[0xfe, 0x07, 1, 0, 0, 0x04]).is_err());
        assert!(decode(&[0xfe, 0x07, 1]).is_err());
    }
}

#[cfg(test)]
mod value_operation_tests {
    use super::*;
    #[test]
    fn value_opcodes_require_explicit_profile_and_complete_type_tokens() {
        for opcode in [0xf0, 0xf1, 0xf2] {
            let code = [opcode, 1, 0, 0, 0x1b];
            assert!(decode(&code).is_err());
            assert!(decode_extended(&code, true).is_ok());
            for bad in [
                vec![opcode, 1],
                vec![opcode, 0, 0, 0, 0x1b],
                vec![opcode, 1, 0, 0, 6],
            ] {
                assert!(decode_extended(&bad, true).is_err());
            }
        }
    }
}
