namespace NeoCLR.Metadata.Experimental.Model;

/// <summary>An immutable instantiation of an imported generic method.</summary>
public sealed class ImportedGenericMethodReference
{
    internal ImportedGenericMethodReference(ImportedMethodReference definition, GenericMethodInstance target)
    { Definition = definition; Target = target; }
    internal GenericMethodInstance Target { get; }
    /// <summary>Gets the immutable imported definition and consuming owner.</summary>
    public ImportedMethodReference Definition { get; }
    /// <summary>Gets copied consumer-scoped arguments in generic parameter order.</summary>
    public IReadOnlyList<SignatureType> TypeArguments => Target.TypeArguments;
    /// <summary>Gets the substituted parameter/result signature.</summary>
    public MethodSignature Signature => Target.Signature;
}

public sealed partial class ImportedMethodReference
{
    /// <summary>Instantiates an imported method with consumer-scoped arguments, checking explicitly imported type bounds.</summary>
    /// <param name="typeArguments">Exactly one non-Void type per method parameter; copied. Caller-scoped parameters are checked on emission.</param>
    /// <returns>An immutable reference owned by the same consumer.</returns>
    /// <exception cref="ArgumentNullException">Argument array is null.</exception>
    /// <exception cref="ArgumentException">Wrong arity, nongeneric definition, foreign argument or nested-vector substitution.</exception>
    public ImportedGenericMethodReference MakeGenericInstance(params SignatureType[] typeArguments)
    {
        ArgumentNullException.ThrowIfNull(typeArguments);
        if (Target.DeclaringType?.GenericParameterNames.Count > 0 || Target.Signature.GenericParameterNames.Count == 0 || typeArguments.Length != Target.Signature.GenericParameterNames.Count ||
            typeArguments.Any(t => t is null || t.Primitive == PrimitiveType.Void))
            throw new ArgumentException("generic type arguments must match the imported definition", nameof(typeArguments));
        // Arguments belong to the consumer, not the private dependency definition graph.
        foreach (var type in typeArguments) type.ValidateOwner(Owner, 32, 32);
        Target.ValidateMethodArguments(typeArguments, deferOpen: true);
        return new(this, new GenericMethodInstance(Target, (SignatureType[])typeArguments.Clone()));
    }
}

public sealed partial class MethodBuilder
{
    /// <summary>Appends a call to an instantiated imported generic method.</summary>
    /// <param name="method">An instantiation owned by this output.</param>
    /// <exception cref="ArgumentNullException">Reference is null.</exception>
    /// <exception cref="ArgumentException">Reference belongs to another output or arguments exceed caller generic scope.</exception>
    /// <exception cref="InvalidDataException">Instruction limit exceeded; stack validation occurs on write.</exception>
    public void Call(ImportedGenericMethodReference method) => GetILGenerator().Call(method);
    /// <summary>Appends a generic imported call using the raw typed operand API.</summary>
    /// <param name="opCode">Call for static or direct concrete calls; Callvirt for reference receivers, required for virtual imports.</param>
    /// <param name="operand">An instantiation owned by this output.</param>
    /// <exception cref="ArgumentNullException">Reference is null.</exception>
    /// <exception cref="ArgumentException">Wrong opcode, consuming owner or caller generic scope.</exception>
    /// <exception cref="InvalidDataException">Instruction limit exceeded.</exception>
    public void Emit(OpCode opCode, ImportedGenericMethodReference operand) => GetILGenerator().Emit(opCode, operand);
}
