using System.Reflection;
using System.Reflection.Metadata;
using System.Reflection.Metadata.Ecma335;
using System.Reflection.PortableExecutable;
using NeoCLR.Metadata.Experimental.Model;
using AssemblyBuilder = NeoCLR.Metadata.Experimental.Model.AssemblyBuilder;
using AssemblyDefinition = NeoCLR.Metadata.Experimental.Model.AssemblyDefinition;

internal static class ExtendedGenericIsinstChecks
{
    internal static void Run(string output)
    {
        Directory.CreateDirectory(output);
        var core = typeof(object).Assembly.GetName();
        var graph = new AssemblyBuilder(new("GenericIsinst", new(1, 0, 0, 0)), new(core.Name!, core.Version!));
        var t = SignatureType.MethodParameter(0);
        var probe = graph.AddFunction("Probe", new(graph.CoreObjectType, [graph.CoreObjectType], ["T"]));
        probe.LoadArgument(0); probe.Emit(OpCode.Isinst, t); probe.Return();
        foreach (var name in new[] { "Main", "Mismatch", "Null" })
        {
            var il = graph.AddFunction(name, new(PrimitiveType.Int32, [])).GetILGenerator();
            var saved = il.DeclareLocal(graph.CoreObjectType);
            if (name == "Null") il.LoadDefault(graph.CoreObjectType);
            else { il.LoadConstant(42); il.Emit(OpCode.Box, PrimitiveType.Int32); }
            il.StoreLocal(saved); il.LoadLocal(saved);
            il.Call(probe.MakeGenericInstance(name == "Mismatch" ? PrimitiveType.Boolean : PrimitiveType.Int32));
            if (name == "Main") il.LoadLocal(saved);
            else il.LoadDefault(graph.CoreObjectType);
            il.Emit(OpCode.Ceq);
            var ok = il.DefineLabel(); il.Emit(OpCode.Brtrue, ok);
            il.LoadConstant(0); il.Return(); il.MarkLabel(ok); il.LoadConstant(42); il.Return();
        }
        var image = graph.WriteExtendedCliAssembly();
        if (!AssemblyDefinition.ReadExtendedCliAssembly(image).WriteExtendedCliAssembly().SequenceEqual(image))
            throw new Exception("generic isinst snapshot differs");
        foreach (var bytes in new[] { graph.Write(), image })
        {
            var assembly = Assembly.Load(bytes);
            foreach (var name in new[] { "Main", "Mismatch", "Null" })
                if (!Equals(assembly.ManifestModule.GetMethod(name)!.Invoke(null, null), 42)) throw new Exception("CLR control failed");
            var method = assembly.ManifestModule.GetMethod("Probe")!;
            var value = new object();
            if (!ReferenceEquals(value, method.MakeGenericMethod(typeof(object)).Invoke(null, [value])) ||
                method.MakeGenericMethod(typeof(string)).Invoke(null, [value]) is not null ||
                method.MakeGenericMethod(typeof(object)).Invoke(null, [null]) is not null)
                throw new Exception("CLR reference identity/null/mismatch differs");
        }
        using var pe = new PEReader(new MemoryStream(image));
        var metadata = pe.GetMetadataReader();
        var parameter = Enumerable.Range(1, metadata.GetTableRowCount(TableIndex.TypeSpec))
            .Select(row => metadata.GetTypeSpecification(MetadataTokens.TypeSpecificationHandle(row)))
            .Single(spec => metadata.GetBlobBytes(spec.Signature).SequenceEqual(new byte[] { 0x1e, 0 }));
        int offset = pe.PEHeaders.MetadataStartOffset + metadata.GetHeapMetadataOffset(HeapIndex.Blob) + MetadataTokens.GetHeapOffset(parameter.Signature);
        var invalid = image.ToArray(); invalid[offset + 2] = 1;
        File.WriteAllBytes(Path.Combine(output, "InvalidScope.dll"), invalid);
        File.WriteAllBytes(Path.Combine(output, "GenericIsinst.dll"), image);
        Console.WriteLine("PASS generic isinst snapshots, CLR boxed/reference identity, null and mismatch");
    }
}
