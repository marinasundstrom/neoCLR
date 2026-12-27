namespace NeoCLR.Metadata.Experimental.Model;

public sealed partial class TypeDefinition
{
    private readonly Lazy<SignatureType>? loadedCallableSignature;
    internal SignatureType? AuthoredCallableSignature { get; set; }
    /// <summary>The structural invocation signature owned by this nominal declaration.</summary>
    public SignatureType? CallableSignature => AuthoredCallableSignature ?? loadedCallableSignature?.Value;
}

public sealed partial class TypeBuilder
{
    /// <summary>Attaches an open function signature to this native nominal declaration.</summary>
    public void SetCallableSignature(SignatureType signature)
    {
        ArgumentNullException.ThrowIfNull(signature);
        if (!IsValueType || IsEnum || IsInterface || IsStatic || Definition.CallableSignature is not null)
            throw new InvalidOperationException("Expected an unbound nominal value declaration.");
        if (signature.FunctionSignature is null)
            throw new ArgumentException("Expected a structural function signature.", nameof(signature));
        signature.ValidateOwner(Assembly, typeArity: GenericParameterNames.Count);
        Definition.AuthoredCallableSignature = signature;
    }
}
