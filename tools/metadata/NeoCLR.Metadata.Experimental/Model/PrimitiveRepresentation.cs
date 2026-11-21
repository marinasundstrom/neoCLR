namespace NeoCLR.Metadata.Experimental.Model;

public sealed partial class TypeDefinition
{
    /// <summary>Gets the canonical primitive implemented by this native declaration, or null for ordinary declarations.</summary>
    /// <remarks>CLI snapshots do not imply native primitive ownership merely from a System name.</remarks>
    public PrimitiveType? NativePrimitive { get; private set; }

    /// <summary>Designates a canonical System numeric/Boolean/unit Void/RuntimeTypeHandle/erased Value or String reference declaration as native runtime-owned scalar storage.</summary>
    /// <param name="primitive">A fixed- or native-width numeric primitive, Boolean, explicitly owned unit Void, RuntimeTypeHandle, Value or String.</param>
    /// <exception cref="InvalidOperationException">The declaration is a loaded snapshot.</exception>
    /// <exception cref="ArgumentException">The identity/category/storage is incompatible or the designation conflicts.</exception>
    /// <remarks>No record fields, static constructors, nesting or generic parameters are allowed. Only String admits instance constructors. Single and Double may declare storage-free scalar constants. Numeric/Boolean bodies access scalar storage through ldobj/stobj; String bodies use the reference receiver directly. This does not authorize duplicate primitive ownership across dependencies.
    /// Native emission preserves existing Runtime representation. Extended CLI preserves supported scalar kinds, inhabited System.Void, System.Runtime.Value and fieldless String declarations through a required storage binding, including memberless references and owned String constructors. Unit Void and Value signatures use the attached nominal type rather than an implicit PrimitiveType signature. Ordinary executable CLI emission rejects this designation.</remarks>
    public void SetNativePrimitive(PrimitiveType primitive)
    {
        if (authoredFields is null) throw new InvalidOperationException("loaded primitive declarations are immutable");
        if (!IsSupportedNativePrimitive(primitive) || NativePrimitive is { } previous && previous != primitive ||
            Namespace != (primitive == PrimitiveType.Value ? "System.Runtime" : "System") || Name != primitive.ToString() || IsValueType != (primitive != PrimitiveType.String) || GenericArity != 0 || DeclaringType is not null ||
            (primitive == PrimitiveType.String ? (Attributes & 0xa0) != 0 : (Attributes & 0x1b8) != 0x108) || Fields.Any(f => !f.IsLiteral || primitive is not (PrimitiveType.Single or PrimitiveType.Double)) || Methods.Any(m => m.Name == ".cctor" || m.Name == ".ctor" && primitive != PrimitiveType.String))
            throw new ArgumentException("native primitive declaration requires its canonical System type category with no record storage or unsupported constructors", nameof(primitive));
        NativePrimitive = primitive;
    }

    /// <summary>Whether this is a memberless bootstrap declaration whose executable owner must be supplied by another module.</summary>
    public bool IsNativePrimitiveReference { get; private set; }

    /// <summary>Declares a primitive storage contract without claiming its executable implementation.</summary>
    public void SetNativePrimitiveReference(PrimitiveType primitive)
    {
        SetNativePrimitive(primitive);
        if (Fields.Count != 0 || Methods.Count != 0 || Interfaces.Count != 0 || Properties.Count != 0)
            throw new ArgumentException("primitive reference must be memberless");
        IsNativePrimitiveReference = true;
    }

    internal static bool IsSupportedNativePrimitive(PrimitiveType primitive) => primitive is PrimitiveType.Void or PrimitiveType.String or PrimitiveType.Boolean or PrimitiveType.RuntimeTypeHandle or PrimitiveType.Value || IsNumericPrimitive(primitive);

    internal static bool IsNumericPrimitive(PrimitiveType primitive) => primitive is PrimitiveType.SByte or PrimitiveType.Byte or
        PrimitiveType.Int16 or PrimitiveType.UInt16 or PrimitiveType.Int32 or PrimitiveType.UInt32 or PrimitiveType.Int64 or
        PrimitiveType.UInt64 or PrimitiveType.IntPtr or PrimitiveType.UIntPtr or PrimitiveType.Single or PrimitiveType.Double;
}

public sealed partial class TypeBuilder
{
    /// <summary>Gets the canonical primitive implemented by this native declaration.</summary>
    public PrimitiveType? NativePrimitive => Definition.NativePrimitive;
    /// <summary>Designates runtime scalar storage through the definition's validation path.</summary>
    /// <param name="primitive">The canonical primitive matching this System declaration.</param>
    /// <exception cref="ArgumentException">See TypeDefinition.SetNativePrimitive.</exception>
    public void SetNativePrimitive(PrimitiveType primitive) => Definition.SetNativePrimitive(primitive);
    /// <summary>Declares a memberless primitive bootstrap contract; execution requires a separate implementation.</summary>
    public void SetNativePrimitiveReference(PrimitiveType primitive) => Definition.SetNativePrimitiveReference(primitive);
    internal void ValidatePrimitiveRepresentation()
    {
        if (NativePrimitive is { } primitive) { Definition.SetNativePrimitive(primitive); if (Definition.IsNativePrimitiveReference) Definition.SetNativePrimitiveReference(primitive); }
        if (NativeGrapheme) Definition.SetNativeGrapheme();
    }
}
