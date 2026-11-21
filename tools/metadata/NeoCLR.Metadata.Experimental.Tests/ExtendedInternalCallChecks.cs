using System.Reflection;
using System.Reflection.Metadata;
using System.Reflection.Metadata.Ecma335;
using System.Reflection.PortableExecutable;
using NeoCLR.Metadata.Experimental.Model;
using AssemblyBuilder = NeoCLR.Metadata.Experimental.Model.AssemblyBuilder;
using AssemblyDefinition = NeoCLR.Metadata.Experimental.Model.AssemblyDefinition;

internal static class ExtendedInternalCallChecks
{
    internal static void Run(string output)
    {
        Directory.CreateDirectory(output);
        var graph = new AssemblyBuilder(new("InternalCalls", new(1, 0, 0, 0)), new("System.Runtime", new(10, 0, 0, 0)));
        var abs = graph.AddFunction("neoCLR.Runtime", "MathAbs", new(PrimitiveType.Double, [PrimitiveType.Double]));
        abs.SetInternalCall();
        var main = graph.AddFunction("Main", new(PrimitiveType.Int32, []));
        main.GetILGenerator().LoadConstant(-42.0);
        main.Call(abs);
        var il = main.GetILGenerator();
        var failed = il.DefineLabel();
        il.LoadConstant(42.0);
        il.Emit(OpCode.Ceq);
        il.Emit(OpCode.Brfalse, failed);
        il.LoadConstant(42);
        il.Emit(OpCode.Ret);
        il.MarkLabel(failed);
        il.LoadConstant(0);
        il.Emit(OpCode.Ret);
        var write = graph.AddFunction("neoCLR.Runtime", "WriteLine", new(PrimitiveType.Void, [PrimitiveType.String]));
        write.SetInternalCall();
        var native = graph.AddFunction("NativeMain", new(PrimitiveType.Int32, []));
        native.GetILGenerator().Emit(OpCode.Ldstr, "internal-call");
        native.Call(write);
        native.LoadConstant(42);
        native.Return();
        var image = graph.WriteExtendedCliAssembly();
        var snapshot = AssemblyDefinition.ReadExtendedCliAssembly(image);
        if (!snapshot.WriteExtendedCliAssembly().SequenceEqual(image)) throw new Exception("internal-call snapshot changed");
        if (snapshot.MainModule.Functions.Single(f => f.Name == "MathAbs").ImplementationAttributes != 0x1000)
            throw new Exception("internal-call flag lost");
        using var pe = new PEReader(new MemoryStream(image));
        var md = pe.GetMetadataReader();
        var declaration = md.GetMethodDefinition(MetadataTokens.MethodDefinitionHandle(1));
        if (declaration.ImplAttributes != MethodImplAttributes.InternalCall || declaration.RelativeVirtualAddress != 0)
            throw new Exception("CLI internal-call declaration differs");
        var offset = pe.PEHeaders.MetadataStartOffset + md.GetTableMetadataOffset(TableIndex.MethodDef);
        foreach (var (name, position, value) in new[] { ("Body", 0, (byte)1), ("UnsupportedFlag", 4, (byte)1), ("Instance", 6, (byte)6) })
        {
            var bad = (byte[])image.Clone();
            bad[offset + position] = value;
            try { AssemblyDefinition.ReadExtendedCliAssembly(bad); throw new Exception("invalid internal call accepted: " + name); }
            catch (InvalidDataException) { }
            File.WriteAllBytes(Path.Combine(output, name + ".dll"), bad);
        }
        var unknown = (byte[])image.Clone();
        var serviceName = unknown.AsSpan().IndexOf("MathAbs"u8);
        "MathBad"u8.CopyTo(unknown.AsSpan(serviceName, 7));
        _ = AssemblyDefinition.ReadExtendedCliAssembly(unknown); // Binding belongs to runtime validation.
        File.WriteAllBytes(Path.Combine(output, "UnknownService.dll"), unknown);
        File.WriteAllBytes(Path.Combine(output, "InternalCalls.dll"), image);
        Console.WriteLine("PASS standard InternalCall flags, bodyless declarations, immutable snapshots and malformed declarations");
    }
}
