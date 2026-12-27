namespace NeoCLR.Metadata.Experimental.Model;

/// <summary>A native interface member and the type parameter carrying its execution witness.</summary>
public sealed record AssociatedTypeDeclaration(string Name, int Parameter);

public sealed partial class TypeDefinition
{
    /// <summary>Gets the sole associated member of a unary contract, if present.</summary>
    public AssociatedTypeDeclaration? AssociatedType => AssociatedTypes.Count == 1 ? AssociatedTypes[0] : null;
    /// <summary>Gets the associated declarations in execution slot order.</summary>
    public IReadOnlyList<AssociatedTypeDeclaration> AssociatedTypes { get; internal set; } = [];
}

public sealed partial class TypeBuilder
{
    /// <summary>Declares a named associated type backed by the next invariant interface parameter.</summary>
    public void DefineAssociatedType(string name)
    {
        if (string.IsNullOrWhiteSpace(name) || name.Any(char.IsControl) ||
            System.Text.Encoding.UTF8.GetByteCount(name) > 1024)
            throw new ArgumentException("Invalid associated type name.", nameof(name));
        if (!IsInterface || GenericParameterNames.Count is < 1 or > 2 || Definition.AssociatedTypes.Count >= GenericParameterNames.Count || Definition.AssociatedTypes.Any(member => member.Name == name))
            throw new InvalidOperationException("Expected an unused invariant interface witness slot and a unique member name.");
        Definition.AssociatedTypes = [.. Definition.AssociatedTypes, new(name, Definition.AssociatedTypes.Count)];
    }
}
