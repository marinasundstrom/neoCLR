using System.Reflection.Metadata;
using System.Reflection.Metadata.Ecma335;

namespace NeoCLR.Metadata.Experimental.Model;

/// <summary>Immutable symbolic boundaries of an authored normal-exit finally region.</summary>
/// <remarks>Ends are exclusive. Writing validates the bounded execution profile; no catch or panic unwinding is enabled.</remarks>
public sealed class FinallyRegionDefinition
{
    internal FinallyRegionDefinition(BranchLabel tryStart, BranchLabel tryEnd, BranchLabel handlerStart, BranchLabel handlerEnd)
    { TryStart = tryStart; TryEnd = tryEnd; HandlerStart = handlerStart; HandlerEnd = handlerEnd; }
    /// <summary>Gets the first protected instruction label.</summary>
    public BranchLabel TryStart { get; }
    /// <summary>Gets the exclusive protected end label, at the handler start.</summary>
    public BranchLabel TryEnd { get; }
    /// <summary>Gets the first cleanup instruction label.</summary>
    public BranchLabel HandlerStart { get; }
    /// <summary>Gets the exclusive handler end label, before outside code.</summary>
    public BranchLabel HandlerEnd { get; }
}

public sealed partial class MethodBuilder
{
    // Validate a temporary CFG without rewriting authored instructions or labels.
    private List<Operation> FinallyValidationInstructions(out int handler, out int end)
    {
        handler = end = -1;
        var regions = Definition.Body.FinallyRegions;
        if (regions.Count == 0)
        {
            if (Instructions.Any(i => i.Op is "finally.leave" or "finally.end"))
                throw new InvalidDataException("leave/endfinally require an authored finally region");
            return Instructions;
        }
        if (!IsStatic || Signature.GenericParameterNames.Count != 0 || Signature.IsDependent ||
            Signature.ParameterTypes.Concat(locals.Select(l => l.SignatureType)).Append(Signature.ReturnType)
                .Any(t => t.Primitive is not (PrimitiveType.Int32 or PrimitiveType.UInt32 or PrimitiveType.Boolean or PrimitiveType.Void)))
            throw new InvalidDataException("finally requires a nongeneric static I4 method");
        var positions = LabelPositions();
        int Next(int index)
        {
            while (index < Instructions.Count && Instructions[index].Op == "label") index++;
            return index;
        }
        int Position(BranchLabel label) => positions.TryGetValue(label.Index, out var pc) ? Next(pc)
            : throw new InvalidDataException("unmarked finally boundary");
        int Target(int label) => positions.TryGetValue(label, out var pc) ? Next(pc)
            : throw new InvalidDataException("unmarked control-flow label");
        var region = regions.Single();
        handler = Position(region.HandlerStart); end = Position(region.HandlerEnd);
        if (Position(region.TryStart) != Next(0) || Position(region.TryEnd) != handler ||
            handler <= Next(0) || end <= handler || end >= Instructions.Count)
            throw new InvalidDataException("finally requires initial try, adjacent nonempty handler and outside continuation");
        int last = end - 1;
        while (last >= handler && Instructions[last].Op == "label") last--;
        if (Instructions[last].Op != "finally.end") throw new InvalidDataException("handler must end with endfinally");
        for (int pc = 0; pc < Instructions.Count; pc++)
        {
            var op = Instructions[pc];
            if (op.Op == "label") continue;
            if (op.Op is not ("constant" or "boolean" or "argument" or "local.load" or "local.store" or
                "duplicate" or "pop" or "add" or "subtract" or "multiply" or "negate" or "complement" or
                "and" or "or" or "xor" or "shift.left" or "shift.right" or "equal" or "less" or "greater" or
                "less.unordered" or "greater.unordered" or "branch" or "branch.true" or "branch.false" or
                "switch" or "finally.leave" or "finally.end" or "return"))
                throw new InvalidDataException("fault-capable or unsupported instruction in finally method");
            if (pc >= handler && pc < end)
            {
                if (pc != last && op.Op is "branch" or "branch.true" or "branch.false" or "switch" or "finally.leave" or "finally.end" or "return")
                    throw new InvalidDataException("finally cleanup must be straight-line");
                continue;
            }
            if (op.Op == "finally.end") throw new InvalidDataException("endfinally outside handler");
            if (op.Op == "finally.leave")
            {
                if (pc >= handler || Target(op.Value) < end) throw new InvalidDataException("leave must exit try");
                continue;
            }
            if (op.Op == "return")
            {
                if (pc < handler) throw new InvalidDataException("return cannot exit try; use leave");
                continue;
            }
            var targets = op.Op == "switch" ? op.Labels!.Select(Target).Append(Next(pc + 1))
                : op.Op == "branch" ? [Target(op.Value)]
                : op.Op is "branch.true" or "branch.false" ? [Target(op.Value), Next(pc + 1)]
                : new[] { Next(pc + 1) };
            foreach (int target in targets)
                if (target >= Instructions.Count || (pc < handler ? target >= handler : target < end))
                    throw new InvalidDataException("ordinary flow crosses finally boundary");
        }
        var code = Instructions.ToList();
        var cleanup = Instructions.GetRange(handler, end - handler).Where(i => i.Op != "label").ToArray();
        for (int pc = 0; pc < handler; pc++)
        {
            if (code[pc].Op != "finally.leave") continue;
            if (code.Count + cleanup.Length + 2 > 65536) throw new InvalidDataException("finally expansion budget exceeded");
            var target = code[pc].Value;
            var label = -code.Count - 1;
            code[pc] = code[pc] with { Value = label };
            code.Add(new("label", label)); code.AddRange(cleanup); code.Add(new("branch", target));
        }
        return code;
    }

    internal int WriteCliBody(MethodBodyStreamEncoder encoder, BlobBuilder code, int maxStack,
        StandaloneSignatureHandle locals, MethodBodyAttributes attributes, Func<BranchLabel, int> offset, bool referenceOnly = false)
    {
        if (referenceOnly || Definition.Body.FinallyRegions.Count == 0)
            return encoder.AddMethodBody(new InstructionEncoder(code), maxStack, locals, attributes);
        var region = Definition.Body.FinallyRegions.Single();
        int start = offset(region.TryStart), stop = offset(region.TryEnd);
        int handler = offset(region.HandlerStart), end = offset(region.HandlerEnd);
        bool small = start <= ushort.MaxValue && handler <= ushort.MaxValue && stop - start <= byte.MaxValue && end - handler <= byte.MaxValue;
        var body = encoder.AddMethodBody(code.Count, maxStack, 1, small, locals, attributes);
        new BlobWriter(body.Instructions).WriteBytes(code.ToArray());
        body.ExceptionRegions.AddFinally(start, stop - start, handler, end - handler);
        return body.Offset;
    }
}
