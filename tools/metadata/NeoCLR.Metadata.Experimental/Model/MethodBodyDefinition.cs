namespace NeoCLR.Metadata.Experimental.Model;

/// <summary>The canonical authored storage for a method's instructions, locals, labels and finally regions.</summary>
/// <remarks>Use MethodBuilder.ForDefinition for typed/raw emission. Arbitrary instruction editing and loaded body decoding remain pending.</remarks>
public sealed class MethodBodyDefinition
{
    internal MethodBodyDefinition(MethodDefinition method)
    {
        Method = method;
        Locals = LocalStorage.AsReadOnly();
        Labels = LabelStorage.AsReadOnly();
        FinallyRegions = finallyRegions.AsReadOnly();
    }
    private readonly List<FinallyRegionDefinition> finallyRegions = [];
    /// <summary>Gets a live read-only view of authored finally regions (currently at most one).</summary>
    public IReadOnlyList<FinallyRegionDefinition> FinallyRegions { get; }
    /// <summary>Adds one normal-exit finally region using labels owned by this body.</summary>
    /// <param name="tryStart">First protected instruction.</param>
    /// <param name="tryEnd">Exclusive protected end, at handler start.</param>
    /// <param name="handlerStart">First cleanup instruction.</param>
    /// <param name="handlerEnd">Exclusive cleanup end, before outside continuation.</param>
    /// <returns>The immutable symbolic region.</returns>
    /// <exception cref="ArgumentNullException">A boundary is null.</exception>
    /// <exception cref="ArgumentException">A label is foreign or a region already exists.</exception>
    /// <remarks>Labels may be marked later. CLI writers validate initial try, straight-line I4 cleanup,
    /// leave exits and endfinally. Native-format output is unsupported. No guest exceptions or panic unwinding.</remarks>
    public FinallyRegionDefinition AddFinallyRegion(BranchLabel tryStart, BranchLabel tryEnd, BranchLabel handlerStart, BranchLabel handlerEnd)
    {
        foreach (var label in new[] { tryStart, tryEnd, handlerStart, handlerEnd })
        {
            ArgumentNullException.ThrowIfNull(label);
            if (!ReferenceEquals(label.Method.Definition, Method)) throw new ArgumentException("foreign finally boundary");
        }
        if (finallyRegions.Count != 0) throw new ArgumentException("only one finally region is supported");
        var region = new FinallyRegionDefinition(tryStart, tryEnd, handlerStart, handlerEnd);
        finallyRegions.Add(region);
        return region;
    }
    internal List<MethodBuilder.Operation> Instructions { get; } = [];
    internal List<LocalDefinition> LocalStorage { get; } = [];
    internal List<BranchLabel> LabelStorage { get; } = [];
    /// <summary>Gets the exact authored method owning this body.</summary>
    public MethodDefinition Method { get; }
    /// <summary>Gets a live read-only view of declared local slots.</summary>
    public IReadOnlyList<LocalDefinition> Locals { get; }
    /// <summary>Gets a live read-only view of allocated symbolic branch labels.</summary>
    public IReadOnlyList<BranchLabel> Labels { get; }
    /// <summary>Removes instructions, finally regions and label marks while preserving local declarations and label handles.</summary>
    /// <remarks>Preserved labels must be marked again before use. Subsequent writing revalidates the body.</remarks>
    public void ClearInstructions() { Instructions.Clear(); finallyRegions.Clear(); }
}

public sealed partial class MethodDefinition
{
    private MethodBodyDefinition? authoredBody;
    /// <summary>Gets the canonical authored body shared by emission helpers.</summary>
    /// <exception cref="NotSupportedException">This is a loaded snapshot; body materialization is pending.</exception>
    /// <remarks>Abstract contracts and internal calls may expose an empty body, but writing rejects instructions or locals on them. Internal calls also reject labels.</remarks>
    public MethodBodyDefinition Body => AuthoredSignature is null
        ? throw new NotSupportedException("loaded method bodies are not materialized yet")
        : authoredBody ??= new MethodBodyDefinition(this);
}
