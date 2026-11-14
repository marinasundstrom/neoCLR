using System.Reflection.Metadata;
using System.Reflection.Metadata.Ecma335;

namespace NeoCLR.Metadata.Experimental.Model;

/// <summary>Immutable CLI exception-clause metadata; inspection does not authorize execution.</summary>
/// <remarks>Offsets and lengths are code-byte ranges, not instruction indices. Catch/filter/fault
/// metadata can be preserved without enabling guest exceptions. Authored symbolic regions use MethodBodyDefinition.FinallyRegions; loaded clause editing is not exposed.</remarks>
public sealed class CliExceptionRegion
{
    private CliExceptionRegion(ExceptionRegion value)
    {
        Kind = value.Kind;
        TryOffset = value.TryOffset; TryLength = value.TryLength;
        HandlerOffset = value.HandlerOffset; HandlerLength = value.HandlerLength;
        CatchTypeToken = value.Kind == ExceptionRegionKind.Catch ? (uint)MetadataTokens.GetToken(value.CatchType) : 0;
        FilterOffset = value.Kind == ExceptionRegionKind.Filter ? value.FilterOffset : null;
    }
    /// <summary>Gets the standard CLI Catch, Filter, Finally or Fault clause kind.</summary>
    public ExceptionRegionKind Kind { get; }
    /// <summary>Gets the first protected code-byte offset.</summary>
    public int TryOffset { get; }
    /// <summary>Gets the nonzero protected code-byte length.</summary>
    public int TryLength { get; }
    /// <summary>Gets the first handler code-byte offset.</summary>
    public int HandlerOffset { get; }
    /// <summary>Gets the nonzero handler code-byte length.</summary>
    public int HandlerLength { get; }
    /// <summary>Gets the scoped TypeDef/TypeRef/TypeSpec catch token, or zero for other clauses.</summary>
    public uint CatchTypeToken { get; }
    /// <summary>Gets the filter code-byte offset, or null for other clauses.</summary>
    public int? FilterOffset { get; }

    internal static IReadOnlyList<CliExceptionRegion> Read(MethodBodyBlock body)
    {
        if (body.ExceptionRegions.Length > 64) throw new InvalidDataException("EH clause limit exceeded");
        int size = body.GetILBytes()!.Length;
        bool Range(int offset, int length) => offset >= 0 && length > 0 && (long)offset + length <= size;
        var result = new List<CliExceptionRegion>();
        foreach (var row in body.ExceptionRegions) {
            if (!Range(row.TryOffset, row.TryLength) || !Range(row.HandlerOffset, row.HandlerLength))
                throw new InvalidDataException("EH region outside method code");
            var region = new CliExceptionRegion(row);
            if (row.Kind switch {
                ExceptionRegionKind.Catch => region.CatchTypeToken >> 24 is not (1 or 2 or 0x1b) || (region.CatchTypeToken & 0xffffff) == 0,
                ExceptionRegionKind.Filter => region.FilterOffset < 0 || region.FilterOffset >= size,
                ExceptionRegionKind.Finally or ExceptionRegionKind.Fault => false,
                _ => true,
            }) throw new InvalidDataException("invalid EH clause kind or payload");
            result.Add(region);
        }
        return result.AsReadOnly();
    }
}
