namespace NeoCLR.Metadata.Experimental.Model;

/// <summary>Supported logical instruction codes for the bounded CLI/native body writers.</summary>
/// <remarks>Numeric enum values are not serialized opcodes. This is not the complete CLI or neoIL instruction set.</remarks>
public enum OpCode
{
    /// <summary>Checks and converts a reference to a nominal reference or vector signature.</summary>
    Castclass,
    /// <summary>Pushes a Function bound through a FunctionBinding operand.</summary>
    BindFunction,
    /// <summary>Pushes an Int32 constant; requires an Int32 operand.</summary>
    Ldc_I4,
    /// <summary>Loads a declared primitive argument by zero-based index; requires an Int32 operand.</summary>
    Ldarg,
    /// <summary>Adds two matching Int32 or Int64 values.</summary>
    Add,
    /// <summary>Subtracts two matching Int32 or Int64 values.</summary>
    Sub,
    /// <summary>Multiplies two matching Int32 or Int64 values.</summary>
    Mul,
    /// <summary>Calls a typed method reference; requires a supported method operand.</summary>
    Call,
    /// <summary>Returns with the method's declared stack shape.</summary>
    Ret,
    /// <summary>Loads a declared primitive local; requires a slot index or owned local.</summary>
    Ldloc,
    /// <summary>Stores a declared primitive local; requires a slot index or owned local.</summary>
    Stloc,
    /// <summary>Compares matching numeric or pointer evaluation values for equality, pushing Int32 0 or 1.</summary>
    Ceq,
    /// <summary>Compares two matching signed Int32 or Int64 values for less-than, pushing Int32 0 or 1.</summary>
    Clt,
    /// <summary>Compares two matching signed Int32 or Int64 values for greater-than, pushing Int32 0 or 1.</summary>
    Cgt,
    /// <summary>Branches unconditionally to a BranchLabel.</summary>
    Br,
    /// <summary>Consumes an Int32 evaluation value and branches when nonzero.</summary>
    Brtrue,
    /// <summary>Consumes an Int32 evaluation value and branches when zero.</summary>
    Brfalse,
    /// <summary>Pushes Int32 0 or 1; requires a Boolean operand.</summary>
    Ldc_Bool,
    /// <summary>Discards the top evaluation-stack value.</summary>
    Pop,
    /// <summary>Pushes an Int64 constant; requires a long operand.</summary>
    Ldc_I8,
    /// <summary>Converts Int32/Int64 to signed Int64, sign-extending Int32.</summary>
    Conv_I8,
    /// <summary>Converts Int32/Int64 to Int32, retaining the low 32 bits.</summary>
    Conv_I4,
    /// <summary>Negates Int32/Int64 with wrapping signed overflow.</summary>
    Neg,
    /// <summary>Complements every bit of Int32/Int64, preserving width.</summary>
    Not,
    /// <summary>Pushes a Unicode string literal; requires a string operand.</summary>
    Ldstr,
    /// <summary>Stores into a declared argument by zero-based index; requires an Int32 operand.</summary>
    Starg,
    /// <summary>Divides matching signed Int32/Int64 values, truncating toward zero; zero and minimum/-1 fault at execution.</summary>
    Div,
    /// <summary>Computes signed Int32/Int64 remainder; zero faults at execution, and minimum/-1 follows the target runtime.</summary>
    Rem,
    /// <summary>Bitwise AND of matching Int32/Int64 evaluation operands; Boolean loads use Int32.</summary>
    And,
    /// <summary>Bitwise OR of matching Int32/Int64 evaluation operands; Boolean loads use Int32.</summary>
    Or,
    /// <summary>Bitwise XOR of matching Int32/Int64 evaluation operands; Boolean loads use Int32.</summary>
    Xor,
    /// <summary>Shifts an Int32/Int64 value left by an Int32 count.</summary>
    Shl,
    /// <summary>Arithmetically shifts an Int32/Int64 value right by an Int32 count.</summary>
    Shr,
    /// <summary>Duplicates the top evaluation-stack value, preserving object identity.</summary>
    Dup,
    /// <summary>Allocates class or value storage and invokes its constructor.</summary>
    Newobj,
    /// <summary>Loads a mutable instance field.</summary>
    Ldfld,
    /// <summary>Stores a mutable instance field.</summary>
    Stfld,
    /// <summary>Allocates a vector; requires a scalar SignatureType operand and Int32 length.</summary>
    Newarr,
    /// <summary>Loads an element; requires a scalar SignatureType operand.</summary>
    Ldelem,
    /// <summary>Stores an element; requires a scalar SignatureType operand.</summary>
    Stelem,
    /// <summary>Loads vector length as native unsigned integer; normalize with Conv_I4.</summary>
    Ldlen,
    /// <summary>Loads the managed address of an owned local for typed initialization.</summary>
    Ldloca,
    /// <summary>Initializes an addressed local to the default of its exact SignatureType.</summary>
    Initobj,
    /// <summary>Dispatches an owned nongeneric interface instance method; requires a MethodBuilder operand.</summary>
    Callvirt,
    /// <summary>Loads through an initialized owned local address or byref parameter of the exact SignatureType.</summary>
    Ldobj,
    /// <summary>Stores through an owned local address or byref parameter of the exact SignatureType; local stores establish assignment.</summary>
    Stobj,
    /// <summary>Terminates with a literal diagnostic: native UserFault, or CLI InvalidOperationException.</summary>
    Fail,
    /// <summary>Native-only checked uninitialized vector reservation; requires a SignatureType operand and Int32 length.</summary>
    ReserveArray,
    /// <summary>Truncates an integer to unsigned 8-bit, leaving an Int32 evaluation value.</summary>
    Conv_U1,
    /// <summary>Boxes a value or scoped generic parameter as the selected ObjectType.</summary>
    Box,
    /// <summary>Loads a managed address of an owned mutable instance field.</summary>
    Ldflda,
    /// <summary>Pushes a compatible reference or null for a typed runtime test.</summary>
    Isinst,
    /// <summary>Consumes a reference and pushes whether it is null (CLI ldnull/ceq).</summary>
    ReferenceIsNull,
    /// <summary>Extracts an exact boxed value or converts a reference using a storage type or generic parameter operand.</summary>
    UnboxAny,
    /// <summary>Loads the address of an ordinary by-value argument; receiver and managed-reference slots are excluded.</summary>
    Ldarga,
    /// <summary>Pushes binary32 bits; requires a float operand.</summary>
    Ldc_R4,
    /// <summary>Pushes binary64 bits; requires a double operand.</summary>
    Ldc_R8,
    /// <summary>Converts a supported numeric value to Single.</summary>
    Conv_R4,
    /// <summary>Converts a supported numeric value to Double.</summary>
    Conv_R8,
    /// <summary>Unsigned integer less-than, or floating less-than or unordered.</summary>
    Clt_Un,
    /// <summary>Unsigned integer greater-than, or floating greater-than or unordered.</summary>
    Cgt_Un,
    /// <summary>Truncates to signed 8-bit and sign-extends to Int32.</summary>
    Conv_I1,
    /// <summary>Truncates to signed 16-bit and sign-extends to Int32.</summary>
    Conv_I2,
    /// <summary>Truncates to unsigned 16-bit and zero-extends to Int32.</summary>
    Conv_U2,
    /// <summary>Retains the low 32 bits.</summary>
    Conv_U4,
    /// <summary>Converts to unsigned 64-bit, zero-extending Int32 bits.</summary>
    Conv_U8,
    /// <summary>Divides matching integers using unsigned interpretation.</summary>
    Div_Un,
    /// <summary>Computes unsigned integer remainder.</summary>
    Rem_Un,
    /// <summary>Shifts an integer right with zero fill.</summary>
    Shr_Un,
    /// <summary>Converts unsigned integer bits to Double.</summary>
    Conv_R_Un,
    /// <summary>Loads an opaque type handle from an output-owned SignatureType operand.</summary>
    Ldtoken,
    /// <summary>Converts a supported numeric value to signed native width (conv.i).</summary>
    Conv_I,
    /// <summary>Converts a supported numeric value to unsigned native width (conv.u).</summary>
    Conv_U,
    /// <summary>Reinterprets an unmanaged pointer as another supported pointer type without changing its address or ownership.</summary>
    PointerCast,
    /// <summary>Packs a typed payload into erased Value; native-only.</summary>
    ValuePack,
    /// <summary>Tests the storage tag of an erased Value; native-only, with a type operand.</summary>
    ValueIs,
    /// <summary>Extracts a matching payload from erased Value; a mismatched tag faults. Native-only.</summary>
    ValueUnpack,
    /// <summary>Loads a checked managed vector-element address; requires the exact element SignatureType.</summary>
    Ldelema,
    /// <summary>Adds matching integer values with signed overflow checking; faults if the result is out of range.</summary>
    Add_Ovf,
    /// <summary>Adds matching integer values with unsigned overflow checking; faults if the result is out of range.</summary>
    Add_Ovf_Un,
    /// <summary>Subtracts matching integer values with signed overflow checking; faults if the result is out of range.</summary>
    Sub_Ovf,
    /// <summary>Subtracts matching integer values with unsigned overflow checking; faults if the result is out of range.</summary>
    Sub_Ovf_Un,
    /// <summary>Multiplies matching integer values with signed overflow checking; faults if the result is out of range.</summary>
    Mul_Ovf,
    /// <summary>Multiplies matching integer values with unsigned overflow checking; faults if the result is out of range.</summary>
    Mul_Ovf_Un,

    /// <summary>Converts a numeric value to SByte with overflow checking.</summary>
    Conv_Ovf_I1,
    /// <summary>Converts a numeric value to Byte with overflow checking.</summary>
    Conv_Ovf_U1,
    /// <summary>Converts a numeric value to Int16 with overflow checking.</summary>
    Conv_Ovf_I2,
    /// <summary>Converts a numeric value to UInt16 with overflow checking.</summary>
    Conv_Ovf_U2,
    /// <summary>Converts a numeric value to Int32 with overflow checking.</summary>
    Conv_Ovf_I4,
    /// <summary>Converts a numeric value to UInt32 with overflow checking.</summary>
    Conv_Ovf_U4,
    /// <summary>Converts a numeric value to Int64 with overflow checking.</summary>
    Conv_Ovf_I8,
    /// <summary>Converts a numeric value to UInt64 with overflow checking.</summary>
    Conv_Ovf_U8,
    /// <summary>Converts a numeric value to IntPtr with overflow checking.</summary>
    Conv_Ovf_I,
    /// <summary>Converts a numeric value to UIntPtr with overflow checking.</summary>
    Conv_Ovf_U,
    /// <summary>Converts a numeric value to SByte with overflow checking and unsigned integer source interpretation.</summary>
    Conv_Ovf_I1_Un,
    /// <summary>Converts a numeric value to Byte with overflow checking and unsigned integer source interpretation.</summary>
    Conv_Ovf_U1_Un,
    /// <summary>Converts a numeric value to Int16 with overflow checking and unsigned integer source interpretation.</summary>
    Conv_Ovf_I2_Un,
    /// <summary>Converts a numeric value to UInt16 with overflow checking and unsigned integer source interpretation.</summary>
    Conv_Ovf_U2_Un,
    /// <summary>Converts a numeric value to Int32 with overflow checking and unsigned integer source interpretation.</summary>
    Conv_Ovf_I4_Un,
    /// <summary>Converts a numeric value to UInt32 with overflow checking and unsigned integer source interpretation.</summary>
    Conv_Ovf_U4_Un,
    /// <summary>Converts a numeric value to Int64 with overflow checking and unsigned integer source interpretation.</summary>
    Conv_Ovf_I8_Un,
    /// <summary>Converts a numeric value to UInt64 with overflow checking and unsigned integer source interpretation.</summary>
    Conv_Ovf_U8_Un,
    /// <summary>Converts a numeric value to IntPtr with overflow checking and unsigned integer source interpretation.</summary>
    Conv_Ovf_I_Un,
    /// <summary>Converts a numeric value to UIntPtr with overflow checking and unsigned integer source interpretation.</summary>
    Conv_Ovf_U_Un,

    /// <summary>Consumes an I4 index and selects a label; unsigned out-of-range indices fall through.</summary>
    Switch,
    /// <summary>Exits an authored try, clearing the stack and executing its finally (CLI output only).</summary>
    Leave,
    /// <summary>Ends straight-line finally cleanup with an empty stack (CLI output only).</summary>
    Endfinally
}

public sealed partial class MethodBuilder
{
    /// <summary>Appends an operand-free arithmetic, comparison, stack or return instruction.</summary>
    /// <param name="opCode">Add, Sub, Mul, their _Ovf/_Ovf_Un checked forms, Conv_Ovf_* checked integer conversions, Div, Rem, And, Or, Xor, Shl, Shr, Ceq, Clt, Cgt, Dup, Pop, Conv_I4, Conv_I8, Conv_U1, Neg, Not, Ldlen, ReferenceIsNull, Endfinally or Ret.</param>
    /// <exception cref="ArgumentException">Unknown opcode or an opcode requiring an operand.</exception>
    /// <exception cref="InvalidDataException">Instruction limit exceeded.</exception>
    /// <remarks>Stack and return-flow validation remains deferred until writing. Rejected emission does not change the body.</remarks>
    public void Emit(OpCode opCode) => GetILGenerator().Emit(opCode);

    /// <summary>Appends an Int32 constant, argument-index or local-index instruction.</summary>
    /// <param name="opCode">Ldc_I4, Ldarg, Ldarga, Starg, Ldloc, Ldloca or Stloc.</param>
    /// <param name="operand">Signed constant, or zero-based argument/local index validated when writing.</param>
    /// <exception cref="ArgumentException">Unknown opcode or opcode incompatible with an Int32 operand.</exception>
    /// <exception cref="InvalidDataException">Instruction limit exceeded.</exception>
    public void Emit(OpCode opCode, int operand) => GetILGenerator().Emit(opCode, operand);

    /// <summary>Appends an exact signed Int64 constant.</summary>
    /// <param name="opCode">Ldc_I8; other opcodes reject.</param>
    /// <param name="operand">Constant value, including Int64 extrema.</param>
    /// <exception cref="ArgumentException">Incorrect opcode.</exception>
    /// <exception cref="InvalidDataException">Instruction limit exceeded.</exception>
    public void Emit(OpCode opCode, long operand) => GetILGenerator().Emit(opCode, operand);

    /// <summary>Appends a string literal or terminal failure shared by CLI and native emission.</summary>
    /// <param name="opCode">Ldstr or Fail; other opcodes reject.</param>
    /// <param name="operand">Non-null valid Unicode text, at most 64 KiB in UTF-8; empty text is supported.</param>
    /// <exception cref="ArgumentNullException">Operand is null.</exception>
    /// <exception cref="ArgumentException">Incorrect opcode, invalid Unicode or oversized literal.</exception>
    /// <exception cref="InvalidDataException">Instruction limit exceeded.</exception>
    /// <remarks>Rejects unpaired UTF-16 surrogates instead of substituting replacement characters.</remarks>
    public void Emit(OpCode opCode, string operand) => GetILGenerator().Emit(opCode, operand);

    /// <summary>Terminates the invocation with a literal message. Requires an empty stack; no normal return or output assignment follows.</summary>
    /// <param name="message">Valid Unicode diagnostic, at most 64 KiB UTF-8.</param>
    /// <exception cref="ArgumentNullException">Message is null.</exception>
    /// <exception cref="ArgumentException">Message contains invalid Unicode or exceeds the UTF-8 size limit.</exception>
    /// <exception cref="InvalidDataException">Instruction limit exceeded; body-flow errors are reported when writing.</exception>
    /// <remarks>Native execution produces UserFault without guest exception handling. CLI execution throws InvalidOperationException, which CLR callers can catch.</remarks>
    public void Fail(string message) => GetILGenerator().Fail(message);

    /// <summary>Appends a call or allocation using a local or external builder method.</summary>
    /// <param name="opCode">Call, Callvirt or Newobj; Callvirt currently requires an owned interface method.</param>
    /// <param name="operand">Method with a supported signature; external identity/core contracts are checked when writing.</param>
    /// <exception cref="ArgumentNullException">Operand is null.</exception>
    /// <exception cref="ArgumentException">Wrong opcode or constructor usage.</exception>
    /// <exception cref="InvalidDataException">Instruction limit exceeded.</exception>
    public void Emit(OpCode opCode, MethodBuilder operand) => GetILGenerator().Emit(opCode, operand);

    /// <summary>Appends a call to an owned imported read-only method reference.</summary>
    /// <param name="opCode">Newobj for a constructor; otherwise Call, or Callvirt when RequiresVirtualDispatch is true.</param>
    /// <param name="operand">Reference imported by this output assembly builder.</param>
    /// <exception cref="ArgumentNullException">Operand is null.</exception>
    /// <exception cref="ArgumentException">Wrong dispatch opcode, an uninstantiated generic definition, or a reference from another builder.</exception>
    /// <exception cref="InvalidDataException">Instruction limit exceeded.</exception>
    public void Emit(OpCode opCode, ImportedMethodReference operand) => GetILGenerator().Emit(opCode, operand);

    /// <summary>Appends a native-only call to a loaded static Int32 System declaration.</summary>
    /// <param name="opCode">Call.</param>
    /// <param name="operand">Owned native System function with an admitted Int32 signature.</param>
    /// <exception cref="ArgumentNullException">Operand is null.</exception>
    /// <exception cref="ArgumentException">Opcode is not Call.</exception>
    /// <exception cref="InvalidDataException">Unsupported module/signature or instruction limit exceeded.</exception>
    /// <remarks>Same matching-System runtime requirement as Call(NativeFunctionDefinition). Ordinary CLI output rejects this instruction.</remarks>
    public void Emit(OpCode opCode, NativeFunctionDefinition operand) => GetILGenerator().Emit(opCode, operand);

    /// <summary>Pushes Int32 0 or 1 from a Boolean constant.</summary>
    /// <param name="opCode">Ldc_Bool.</param>
    /// <param name="operand">The Boolean value.</param>
    /// <exception cref="ArgumentException">Incorrect opcode.</exception>
    /// <exception cref="InvalidDataException">Instruction limit exceeded.</exception>
    public void Emit(OpCode opCode, bool operand) => GetILGenerator().Emit(opCode, operand);

    /// <summary>Appends a field load/store using an owned output-field handle.</summary>
    /// <param name="opCode">Ldfld, Stfld or Ldflda.</param>
    /// <param name="operand">An instance field declared in this output assembly.</param>
    /// <exception cref="ArgumentNullException">Field is null.</exception>
    /// <exception cref="ArgumentException">Wrong opcode, foreign field or generic definition field outside its declaring type.</exception>
    /// <exception cref="InvalidDataException">Instruction limit exceeded.</exception>
    public void Emit(OpCode opCode, FieldBuilder operand) => GetILGenerator().Emit(opCode, operand);
    /// <summary>Duplicates the top stack value.</summary>
    /// <exception cref="InvalidDataException">Instruction limit exceeded; stack validity is checked on write.</exception>
    public void Duplicate() => GetILGenerator().Duplicate();
    /// <summary>Allocates an object and invokes its constructor, consuming the declared arguments.</summary>
    /// <param name="constructor">Class or value constructor.</param>
    /// <exception cref="ArgumentException">Not a constructor.</exception>
    /// <exception cref="ArgumentNullException">Constructor is null.</exception>
    /// <exception cref="InvalidDataException">Instruction limit exceeded.</exception>
    public void NewObject(MethodBuilder constructor) => GetILGenerator().NewObject(constructor);
    /// <summary>Consumes a receiver and loads its field value.</summary>
    /// <param name="field">Owned instance field.</param>
    /// <exception cref="ArgumentException">Foreign field.</exception>
    /// <exception cref="ArgumentNullException">Field is null.</exception>
    /// <exception cref="InvalidDataException">Instruction limit exceeded.</exception>
    public void LoadField(FieldBuilder field) => GetILGenerator().LoadField(field);
    /// <summary>Consumes a receiver followed by a value and stores the field.</summary>
    /// <param name="field">Owned instance field.</param>
    /// <exception cref="ArgumentException">Foreign field.</exception>
    /// <exception cref="ArgumentNullException">Field is null.</exception>
    /// <exception cref="InvalidDataException">Instruction limit exceeded.</exception>
    public void StoreField(FieldBuilder field) => GetILGenerator().StoreField(field);



}
