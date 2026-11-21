namespace NeoCLR.Metadata.Experimental.Model;

/// <summary>An owned physical CLI MemberRef, separate from method definitions and runtime binding.</summary>
public sealed class MemberReference
{
    private readonly byte[] signature;
    private readonly AssemblyDefinition.NativeMethodSignatureRow? nativeSignature;
    internal MemberReference(ModuleDefinition module, AssemblyDefinition.MemberReferenceRow row)
    {
        Module = module;
        MetadataToken = row.Token;
        ParentToken = row.ParentToken;
        Name = row.Name;
        Namespace = row.Namespace;
        nativeSignature = row.NativeSignature;
        signature = row.Signature;
    }
    /// <summary>Gets the consuming module snapshot.</summary>
    public ModuleDefinition Module { get; }
    /// <summary>Gets the physical MemberRef token in the consuming module.</summary>
    public uint MetadataToken { get; }
    /// <summary>Gets the physical MemberRefParent token, without resolving it.</summary>
    public uint ParentToken { get; }
    /// <summary>Gets the referenced metadata name.</summary>
    public string Name { get; }
    /// <summary>Gets the namespace of an extended global function import; empty for ordinary members.</summary>
    public string Namespace { get; }
    /// <summary>Copies the original signature blob, including unsupported signatures.</summary>
    /// <returns>New owned signature bytes.</returns>
    public byte[] GetSignature() => (byte[])signature.Clone();
    /// <summary>Resolves the static primitive/vector/no-result and unconstrained generic method subset through a nominal TypeDef or TypeRef parent.</summary>
    /// <param name="resolver">Explicit assembly resolver required by external TypeRef scopes.</param>
    /// <returns>The unique matching method in the resolved type's owned snapshot.</returns>
    /// <exception cref="InvalidDataException">Unsupported signature/parent, missing or mismatched dependency, or absent/ambiguous method.</exception>
    /// <remarks>Does not compare module-local signature tokens as cross-module identities. Field references, constrained generic/instance methods,
    /// inherited lookup, access checks, TypeSpec, ModuleRef, MethodDef-parent varargs and global MemberRefs are not resolved.
    /// Version-1 extended global imports resolve through their exact AssemblyRef, namespace, name and complete tuple signature, with public access required. Extended nominal static imports resolve through their TypeRef owner, exact dependency identity and complete supported signature; owners must be public nongeneric classes or structs. Direct reference-instance imports also match HASTHIS; value receivers, constructors and inherited lookup remain unsupported.
    /// Structural callable TypeSpec members are runtime-defined operations, not resolvable MethodDef declarations.
    /// Host resolver failures propagate. No resolution result is cached.</remarks>
    public MethodDefinition ResolveMethod(IAssemblyResolver? resolver = null)
    {
        if (ParentToken >> 24 == 0x1b) throw new InvalidDataException("structural callable members have no MethodDef declaration");
        if (nativeSignature is not null && ParentToken >> 24 == 0x23)
        {
            var reference = Module.AssemblyReferences.SingleOrDefault(r => r.MetadataToken == ParentToken)
                ?? throw new InvalidDataException("missing extended function assembly scope");
            if (resolver is null) throw new InvalidDataException("extended function import requires an explicit resolver");
            var assembly = reference.Resolve(resolver);
            var expected = nativeSignature.Materialize(Module);
            var candidates = assembly.MainModule.Functions.Where(method => method.Name == Name && method.Namespace == Namespace &&
                method.IsStatic && (method.Attributes & 7) == 6 && method.TryGetSignature(out var actual) && actual!.Matches(expected)).Take(2).ToArray();
            if (candidates.Length != 1) throw new InvalidDataException("extended function missing, inaccessible or ambiguous: " + Name);
            return candidates[0];
        }
        if (nativeSignature is not null)
        {
            var nominalOwner = Module.TypeReferences.SingleOrDefault(t => t.MetadataToken == ParentToken)?.Resolve(resolver)
                ?? throw new InvalidDataException("missing extended nominal member owner");
            if ((nominalOwner.Attributes & 7) != 1 || nominalOwner.GenericArity != 0 || (nominalOwner.Attributes & 0x20) != 0) throw new InvalidDataException("inaccessible or unsupported extended nominal owner");
            var expected = nativeSignature.Materialize(Module);
            var candidates = nominalOwner.Methods.Where(m => m.Name == Name && m.IsStatic == (signature[0] == 0) && (m.Attributes & 7) == 6 &&
                m.TryGetSignature(out var actual) && actual!.Matches(expected)).Take(2).ToArray();
            if (candidates.Length != 1) throw new InvalidDataException("extended member missing, inaccessible or ambiguous: " + Name);
            return candidates[0];
        }
        if (!MethodDefinition.TryDecodeValueSignature(signature, out var decoded,
                signature.Length > 1 && signature[0] == 0x10 && signature[1] is > 0 and <= 32 ? signature[1] : 0))
            throw new InvalidDataException("unsupported member method signature");
        TypeDefinition owner = (ParentToken >> 24) switch
        {
            0x02 => Module.GetTypeDefinition(ParentToken) ?? throw new InvalidDataException("missing member TypeDef parent"),
            0x01 => (Module.TypeReferences.FirstOrDefault(type => type.MetadataToken == ParentToken)
                ?? throw new InvalidDataException("missing member TypeRef parent")).Resolve(resolver),
            _ => throw new InvalidDataException("unsupported member method parent")
        };
        var matches = owner.Methods.Where(method => method.Name == Name &&
            (method.TryGetStaticValueSignature(out var candidate) || method.TryGetStaticGenericValueSignature(out candidate)) && candidate!.Matches(decoded!)).Take(2).ToArray();
        if (matches.Length != 1) throw new InvalidDataException("member method missing or ambiguous: " + Name);
        return matches[0];
    }
}
