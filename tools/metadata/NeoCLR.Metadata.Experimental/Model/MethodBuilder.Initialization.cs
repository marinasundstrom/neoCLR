namespace NeoCLR.Metadata.Experimental.Model;

public sealed partial class MethodBuilder
{
    /// <summary>Loads an owned local address, including an as-yet uninitialized local.</summary>
    /// <param name="local">Local belonging to this method.</param>
    /// <exception cref="ArgumentException">Foreign local.</exception>
    /// <exception cref="ArgumentNullException">Null local.</exception>
    /// <exception cref="InvalidDataException">Instruction limit exceeded.</exception>
    public void LoadLocalAddress(LocalDefinition local) => GetILGenerator().LoadLocalAddress(local);

    /// <summary>Initializes storage through an exact managed reference; validates on write.</summary>
    /// <param name="type">Non-Void supported signature type in the current generic scope.</param>
    /// <remarks>Extended CLI persistence admits local nominal, supported imported nominal, type-parameter, closed structural and local constructed nominal operands.
    /// Nominal operands use TypeDef/TypeRef tokens; structural and constructed operands use TypeSpec.
    /// Bare generic definitions and unsupported imported primitive/enum storage reject.
    /// Fresh local initialization requires an adjacent LoadLocalAddress/InitializeObject pair.
    /// Other persistence profiles retain their existing operand support.</remarks>
    /// <exception cref="ArgumentNullException">Null type.</exception>
    /// <exception cref="ArgumentException">Void, foreign owner or out-of-scope parameter.</exception>
    /// <exception cref="InvalidDataException">Instruction limit exceeded or invalid stack on write.</exception>
    public void InitializeObject(SignatureType type) => GetILGenerator().InitializeObject(type);

    /// <summary>Pushes a default value using a fresh scratch local and typed initialization.</summary>
    /// <param name="type">Supported non-Void value type, including scoped method parameters.</param>
    /// <remarks>Uses one local and three instructions. ClearBody retains the scratch local.</remarks>
    /// <exception cref="ArgumentNullException">Null type.</exception>
    /// <exception cref="ArgumentException">Void, foreign owner or out-of-scope parameter.</exception>
    /// <exception cref="InvalidDataException">Local or instruction limit exceeded.</exception>
    public void LoadDefault(SignatureType type) => GetILGenerator().LoadDefault(type);
}
