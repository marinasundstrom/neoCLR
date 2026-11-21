using System.Buffers.Binary;
using System.Reflection;
using System.Reflection.Metadata;
using System.Reflection.Metadata.Ecma335;
using System.Reflection.PortableExecutable;
using System.Text.Json;
using NeoCLR.Metadata.Experimental.Model;
using AssemblyBuilder = NeoCLR.Metadata.Experimental.Model.AssemblyBuilder;
using AssemblyDefinition = NeoCLR.Metadata.Experimental.Model.AssemblyDefinition;

internal static class ExtendedValueOverrideChecks
{
    internal static void Run(string output)
    {
        var host = typeof(object).Assembly.GetName();
        var graph = new AssemblyBuilder(new("ValueOverrides", new(1, 0, 0, 0)), new(host.Name!, host.Version!));
        var value = graph.AddValueType("Example", "Value");
        var number = value.AddField("Number", PrimitiveType.Int32, FieldVisibility.Public);
        var ctor = value.AddConstructor([PrimitiveType.Int32]);
        ctor.LoadArgument(0);
        ctor.LoadArgument(1);
        ctor.StoreField(number);
        ctor.Return();
        var hash = value.AddOverride("GetHashCode", new(PrimitiveType.Int32, []));
        hash.LoadArgument(0);
        hash.LoadField(number);
        hash.Return();
        var text = value.AddOverride("ToString", new(PrimitiveType.String, []));
        text.Emit(OpCode.Ldstr, "value override");
        text.Return();
        var main = graph.AddFunction("OverrideMain", new(PrimitiveType.Int32, []));
        var local = main.DeclareLocal(value);
        main.LoadConstant(42);
        main.NewObject(ctor);
        main.StoreLocal(local);
        main.LoadLocalAddress(local);
        main.Call(text);
        main.Emit(OpCode.Pop);
        main.LoadLocalAddress(local);
        main.Call(hash);
        main.Return();
        foreach (var image in new[] { graph.Write(), graph.WriteExtendedCliAssembly() })
        {
            var assembly = Assembly.Load(image);
            var type = assembly.GetType("Example.Value")!;
            var method = type.GetMethod("GetHashCode")!;
            if (!method.IsVirtual || method.GetBaseDefinition().DeclaringType != typeof(object))
                throw new Exception(".NET override slot differs");
            if (!Equals(type.GetMethod("ToString")!.Invoke(Activator.CreateInstance(type), null), "value override"))
                throw new Exception(".NET text override differs");
            if (!Equals(assembly.ManifestModule.ResolveMethod(0x06000001)!.Invoke(null, null), 42))
                throw new Exception("direct value override differs");
        }
        var bytes = graph.WriteExtendedCliAssembly();
        var snapshot = AssemblyDefinition.ReadExtendedCliAssembly(bytes);
        var loaded = snapshot.MainModule.Types.Single(t => t.Name == "Value").Methods.Single(m => m.Name == "GetHashCode");
        if ((loaded.Attributes & 0x140) != 0x40) throw new Exception("override flags lost");
        using var pe = new PEReader(new MemoryStream(bytes));
        var md = pe.GetMetadataReader();
        var handle = md.MethodDefinitions.Single(h => md.GetString(md.GetMethodDefinition(h).Name) == "GetHashCode");
        int flags = pe.PEHeaders.MetadataStartOffset + md.GetTableMetadataOffset(TableIndex.MethodDef) +
            (MetadataTokens.GetRowNumber(handle) - 1) * md.GetTableRowSize(TableIndex.MethodDef) + 6;
        foreach (ushort invalidFlags in new ushort[] { 0x146, 0x546, 0x446 })
        {
            var invalid = (byte[])bytes.Clone();
            BinaryPrimitives.WriteUInt16LittleEndian(invalid.AsSpan(flags), invalidFlags);
            try { AssemblyDefinition.ReadExtendedCliAssembly(invalid); throw new Exception("invalid value slot accepted"); }
            catch (InvalidDataException) { }
        }
        File.WriteAllBytes(Path.Combine(output, "ValueOverrides.dll"), bytes);
        File.WriteAllText(Path.Combine(output, "ValueOverrides.report.json"), JsonSerializer.Serialize(new { Flags = flags }) + "\n");
    }
}
