using System.Reflection;
using System.Reflection.Metadata.Ecma335;
using System.Reflection.Metadata;
using System.Reflection.PortableExecutable;
using System.Text.Json;
using NeoCLR.Metadata.Experimental.Model;
using AssemblyBuilder = NeoCLR.Metadata.Experimental.Model.AssemblyBuilder;
using AssemblyDefinition = NeoCLR.Metadata.Experimental.Model.AssemblyDefinition;

internal static class ExtendedNarrowIntegerChecks
{
    internal static void Run(string output)
    {
        var core = typeof(object).Assembly.GetName();
        var graph = new AssemblyBuilder(new("NarrowIntegers", new(1, 0, 0, 0)),
            new(core.Name!, core.Version!, "", Convert.ToHexString(core.GetPublicKeyToken()!)));
        graph.AddClass("Example", "Anchor");
        var main = graph.AddFunction("NarrowMain", new(PrimitiveType.Int32, []));
        var il = main.GetILGenerator();
        var failed = il.DefineLabel();
        foreach (var (kind, conversion) in new[] {
            (PrimitiveType.SByte, OpCode.Conv_I1), (PrimitiveType.Byte, OpCode.Conv_U1),
            (PrimitiveType.Int16, OpCode.Conv_I2), (PrimitiveType.UInt16, OpCode.Conv_U2) })
        {
            var narrow = graph.AddFunction("Narrow" + kind, new(kind, [PrimitiveType.Int32]));
            narrow.LoadArgument(0);
            narrow.Emit(conversion);
            narrow.Return();
            var echo = graph.AddFunction("Echo" + kind, new(kind, [kind]));
            var local = echo.DeclareLocal(kind);
            echo.LoadArgument(0);
            echo.StoreLocal(local);
            echo.LoadLocal(local);
            echo.Return();
            var argument = graph.AddFunction("Argument" + kind, new(PrimitiveType.Int32, [kind]));
            argument.LoadArgument(0);
            argument.Return();
            var store = graph.AddFunction("Store" + kind, new(PrimitiveType.Int32, [PrimitiveType.Int32]));
            var storage = store.DeclareLocal(kind);
            store.LoadArgument(0);
            store.StoreLocal(storage);
            store.LoadLocal(storage);
            store.Return();
            foreach (int value in new[] { int.MinValue, -65537, -32769, -129, -1, 0, 127, 128, 255, 256, 32767, 32768, 65535, 65536, int.MaxValue })
            {
                int expected = kind switch {
                    PrimitiveType.SByte => unchecked((sbyte)value), PrimitiveType.Byte => unchecked((byte)value),
                    PrimitiveType.Int16 => unchecked((short)value), _ => unchecked((ushort)value)
                };
                il.LoadConstant(value);
                il.Call(narrow);
                il.Call(echo);
                il.LoadConstant(expected);
                il.Emit(OpCode.Ceq);
                il.Emit(OpCode.Brfalse, failed);
                il.LoadConstant(value);
                il.Call(argument);
                il.LoadConstant(expected);
                il.Emit(OpCode.Ceq);
                il.Emit(OpCode.Brfalse, failed);
                il.LoadConstant(value);
                il.Call(store);
                il.LoadConstant(expected);
                il.Emit(OpCode.Ceq);
                il.Emit(OpCode.Brfalse, failed);
            }
        }
        il.LoadConstant(42);
        il.Return();
        il.MarkLabel(failed);
        il.LoadConstant(1);
        il.Return();
        foreach (var image in new[] { graph.Write(), graph.WriteExtendedCliAssembly() })
        {
            var assembly = Assembly.Load(image);
            var entry = assembly.ManifestModule.ResolveMethod(0x06000001)!;
            if (!Equals(entry.Invoke(null, null), 42)) throw new Exception("narrow integer CLI comparison failed");
        }
        var extended = graph.WriteExtendedCliAssembly();
        var snapshot = AssemblyDefinition.ReadExtendedCliAssembly(extended);
        foreach (var kind in new[] { PrimitiveType.SByte, PrimitiveType.Byte, PrimitiveType.Int16, PrimitiveType.UInt16 })
        {
            var echo = snapshot.MainModule.Functions.Single(m => m.Name == "Echo" + kind);
            if (!echo.TryGetSignature(out var signature) || signature!.ReturnType.Primitive != kind || signature.ParameterTypes.Single().Primitive != kind)
                throw new Exception("narrow signature lost");
        }
        using var pe = new PEReader(new MemoryStream(extended));
        var md = pe.GetMetadataReader();
        var narrowSignature = md.GetMethodDefinition(MetadataTokens.MethodDefinitionHandle(2)).Signature;
        int signatureOffset = pe.PEHeaders.MetadataStartOffset + md.GetHeapMetadataOffset(HeapIndex.Blob) + MetadataTokens.GetHeapOffset(narrowSignature) + 1;
        File.WriteAllText(Path.Combine(output, "NarrowIntegers.report.json"), JsonSerializer.Serialize(new { Signature = signatureOffset }) + "\n");
        File.WriteAllBytes(Path.Combine(output, "NarrowIntegers.dll"), extended);
    }
}
