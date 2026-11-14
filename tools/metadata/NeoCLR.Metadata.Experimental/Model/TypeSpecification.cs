namespace NeoCLR.Metadata.Experimental.Model;

/// <summary>A token-addressable structural signature from an extended CLI TypeSpec row.</summary>
/// <remarks>The token is module-local and is not runtime type identity. This is an immutable persisted view.</remarks>
public sealed class TypeSpecification
{
    internal TypeSpecification(uint token, SignatureType signature) { MetadataToken = token; Signature = signature; }
    /// <summary>Gets the original TypeSpec token (table 0x1B and one-based row).</summary>
    public uint MetadataToken { get; }
    /// <summary>Gets the structural expression, using the same identity rules as an inline signature.</summary>
    public SignatureType Signature { get; }
}

public sealed partial class ModuleDefinition
{
    private IReadOnlyList<TypeSpecification> typeSpecifications = Array.Empty<TypeSpecification>();
    /// <summary>Gets extended CLI TypeSpec views in row order.</summary>
    /// <remarks>Empty for authored graphs and other currently supported reader profiles. Rows are assigned during writing.</remarks>
    public IReadOnlyList<TypeSpecification> TypeSpecifications => typeSpecifications;
    /// <summary>Looks up an extended CLI structural signature by its module-local TypeSpec token.</summary>
    /// <param name="metadataToken">A table-0x1B token from this module.</param>
    /// <returns>The immutable specification, or null for an absent or other-table token.</returns>
    public TypeSpecification? GetTypeSpecification(uint metadataToken)
    {
        uint row = metadataToken & 0xffffff;
        if (metadataToken >> 24 != 0x1b || row == 0 || row > typeSpecifications.Count) return null;
        return typeSpecifications[(int)row - 1];
    }

    internal void SetTypeSpecifications(IReadOnlyList<AssemblyDefinition.NativeSignatureTypeRow> rows)
        => typeSpecifications = Array.AsReadOnly(rows.Select((row, i) => new TypeSpecification(0x1b000001u + (uint)i, row.Materialize(this))).ToArray());
}
