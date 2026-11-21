using System.Reflection;
using System.Reflection.Metadata;
using System.Reflection.Metadata.Ecma335;
using System.Reflection.PortableExecutable;
using NeoCLR.Metadata.Experimental.Model;
using AssemblyBuilder = NeoCLR.Metadata.Experimental.Model.AssemblyBuilder;
using AssemblyDefinition = NeoCLR.Metadata.Experimental.Model.AssemblyDefinition;

internal static class ExtendedOutParameterChecks
{
    internal static void Run(string output)
    {
        Directory.CreateDirectory(output);
        var host = typeof(object).Assembly.GetName();
        var graph = new AssemblyBuilder(new("ExtendedOut", new(1, 0, 0, 0)), new(host.Name!, host.Version!));
        var byref = SignatureType.ByReference(PrimitiveType.Int32);
        var fill = graph.AddFunction("Fill", new(PrimitiveType.Void, [byref], outParameters: [0]));
        fill.LoadArgument(0); fill.LoadConstant(42); fill.StoreObject(PrimitiveType.Int32); fill.Return();
        var forward = graph.AddFunction("Forward", fill.Signature);
        forward.LoadArgument(0); forward.Call(fill); forward.Return();
        var read = graph.AddFunction("Read", new(PrimitiveType.Int32, [byref]));
        read.LoadArgument(0); read.LoadObject(PrimitiveType.Int32); read.Return();
        var main = graph.AddFunction("Main", new(PrimitiveType.Int32, []));
        var local = main.DeclareLocal(PrimitiveType.Int32);
        main.LoadLocalAddress(local); main.Call(forward); main.LoadLocalAddress(local); main.Call(read); main.Return();
        var t = SignatureType.MethodParameter(0);
        var copy = graph.AddFunction("Copy", new(PrimitiveType.Void, [SignatureType.ByReference(t), t], ["T"], [0]));
        copy.LoadArgument(0); copy.LoadArgument(1); copy.StoreObject(t); copy.Return();
        foreach (var (name, type) in new[] { ("Generic", PrimitiveType.Int32), ("Boolean", PrimitiveType.Boolean), ("Reference", PrimitiveType.String) })
        {
            var run = graph.AddFunction(name, new(PrimitiveType.Int32, []));
            var value = run.DeclareLocal(type);
            run.LoadLocalAddress(value);
            if (type == PrimitiveType.String) run.Emit(OpCode.Ldstr, "hello");
            else if (type == PrimitiveType.Boolean) run.Emit(OpCode.Ldc_Bool, true);
            else run.LoadConstant(42);
            run.Call(copy.MakeGenericInstance(type));
            run.LoadLocal(value);
            if (type != PrimitiveType.Int32)
            {
                var assigned = run.DefineLabel();
                if (type == PrimitiveType.String) run.Emit(OpCode.ReferenceIsNull);
                run.Emit(type == PrimitiveType.String ? OpCode.Brfalse : OpCode.Brtrue, assigned);
                run.LoadConstant(0); run.Return();
                run.MarkLabel(assigned); run.LoadConstant(42);
            }
            run.Return();
        }
        var image = graph.WriteExtendedCliAssembly();
        var snapshot = AssemblyDefinition.ReadExtendedCliAssembly(image);
        if (!snapshot.WriteExtendedCliAssembly().SequenceEqual(image) ||
            !snapshot.MainModule.Functions.Single(m => m.Name == "Fill").TryGetSignature(out var fillSignature) ||
            !fillSignature!.OutParameters.SequenceEqual([0]) ||
            !snapshot.MainModule.Functions.Single(m => m.Name == "Read").TryGetSignature(out var readSignature) ||
            readSignature!.OutParameters.Count != 0)
            throw new Exception("ref/out snapshot lost");
        var clr = Assembly.Load(image);
        foreach (var name in new[] { "Main", "Generic", "Boolean", "Reference" })
            if ((int)clr.ManifestModule.GetMethod(name)!.Invoke(null, null)! != 42) throw new Exception("CLR out control differs");
        if (!clr.ManifestModule.GetMethod("Fill")!.GetParameters()[0].IsOut || clr.ManifestModule.GetMethod("Read")!.GetParameters()[0].IsOut)
            throw new Exception("CLR ref/out distinction lost");
        File.WriteAllBytes(Path.Combine(output, "Out.dll"), image);
        using var pe = new PEReader(new MemoryStream(image));
        var md = pe.GetMetadataReader();
        var firstParam = md.GetMethodDefinition(md.MethodDefinitions.Single(h => md.GetString(md.GetMethodDefinition(h).Name) == "Fill")).GetParameters().Single();
        int parameterOffset = pe.PEHeaders.MetadataStartOffset + md.GetTableMetadataOffset(TableIndex.Param) +
            (MetadataTokens.GetRowNumber(firstParam) - 1) * md.GetTableRowSize(TableIndex.Param);
        var returnOut = (byte[])image.Clone(); returnOut[parameterOffset + 2] = 0;
        try { AssemblyDefinition.ReadExtendedCliAssembly(returnOut); throw new Exception("return out accepted"); }
        catch (InvalidDataException) { }
        File.WriteAllBytes(Path.Combine(output, "ReturnOut.dll"), returnOut);
        var forwardParam = md.GetMethodDefinition(md.MethodDefinitions.Single(h => md.GetString(md.GetMethodDefinition(h).Name) == "Forward")).GetParameters().Single();
        int forwardOffset = pe.PEHeaders.MetadataStartOffset + md.GetTableMetadataOffset(TableIndex.Param) +
            (MetadataTokens.GetRowNumber(forwardParam) - 1) * md.GetTableRowSize(TableIndex.Param);
        var refInput = (byte[])image.Clone(); refInput[forwardOffset] = 0;
        _ = AssemblyDefinition.ReadExtendedCliAssembly(refInput);
        File.WriteAllBytes(Path.Combine(output, "RefInput.dll"), refInput);
        fill.ClearBody(); fill.Return();
        try { graph.WriteExtendedCliAssembly(); throw new Exception("unassigned out accepted"); }
        catch (InvalidDataException) { }
        Console.WriteLine("PASS extended ref/out signatures, generic stores, CLR execution, snapshots and malformed/out-assignment rejection");
    }
}
