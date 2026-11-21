using System.Reflection;
using System.Reflection.Metadata;
using System.Reflection.Metadata.Ecma335;
using System.Reflection.PortableExecutable;
using System.Buffers.Binary;
using System.Text.Json;
using NeoCLR.Metadata.Experimental.Model;
using AssemblyBuilder = NeoCLR.Metadata.Experimental.Model.AssemblyBuilder;
using AssemblyDefinition = NeoCLR.Metadata.Experimental.Model.AssemblyDefinition;

internal static class ExtendedEnumChecks
{
    internal static void Run(string output)
    {
        var host = typeof(object).Assembly.GetName();
        var core = new AssemblyIdentity(host.Name!, host.Version!);
        var graph = new AssemblyBuilder(new("EnumStorage", new(1, 0, 0, 0)), core);
        var choice = graph.AddEnum("Example", "Choice");
        choice.SetEnumFlags();
        choice.AddEnumMember("None", 0);
        choice.AddEnumMember("Answer", 42);
        choice.AddEnumMember("Alias", 42);
        choice.AddEnumMember("Negative", -1);
        var box = graph.AddClass("Example", "Box");
        var field = box.AddField("Value", choice, FieldVisibility.Public);
        var ctor = box.AddConstructor(new MethodSignature(PrimitiveType.Void, [choice]));
        ctor.LoadArgument(0); ctor.LoadArgument(1); ctor.StoreField(field); ctor.Return();
        var echo = graph.AddFunction("Echo", new(choice, [choice]));
        echo.LoadArgument(0); echo.Return();
        var main = graph.AddFunction("EnumMain", new(PrimitiveType.Int32, []));
        var il = main.GetILGenerator();
        var local = il.DeclareLocal(choice);
        il.LoadConstant(99); il.ConvertToEnum(choice); il.StoreLocal(local);
        il.LoadLocalAddress(local); il.LoadConstant(42); il.ConvertToEnum(choice); il.StoreObject(choice);
        il.LoadLocalAddress(local); il.LoadObject(choice); il.Call(echo);
        il.NewObject(ctor); il.LoadField(field); il.ConvertFromEnum(choice); il.Return();
        var roundTrip = graph.AddFunction("RoundTrip", new(PrimitiveType.Int32, [PrimitiveType.Int32]));
        var flow = roundTrip.GetILGenerator();
        flow.LoadArgument(0); flow.ConvertToEnum(choice); flow.Call(echo); flow.ConvertFromEnum(choice); flow.Return();
        foreach (var image in new[] { graph.Write(), graph.WriteExtendedCliAssembly() })
        {
            var reflected = Assembly.Load(image);
            var type = reflected.GetType("Example.Choice")!;
            if (!type.IsEnum || Enum.GetUnderlyingType(type) != typeof(int) || type.GetCustomAttributesData().Single().AttributeType != typeof(FlagsAttribute))
                throw new Exception("enum .NET shape differs");
            if (!Equals(reflected.ManifestModule.ResolveMethod(0x06000002)!.Invoke(null, null), 42))
                throw new Exception("enum .NET storage differs");
            foreach (int value in new[] { -1, 0, 42, 99, int.MinValue, int.MaxValue })
                if (!Equals(reflected.ManifestModule.ResolveMethod(0x06000003)!.Invoke(null, [value]), value))
                    throw new Exception("enum .NET roundtrip differs");
        }
        var extended = graph.WriteExtendedCliAssembly();
        var loaded = AssemblyDefinition.ReadExtendedCliAssembly(extended).MainModule.Types.Single(t => t.IsEnum);
        if (!loaded.IsEnum || !loaded.IsValueType || !loaded.IsFlagsEnum || loaded.Fields.Count(f => f.IsLiteral) != 4)
            throw new Exception("enum metadata facade facts lost");
        using var pe = new PEReader(new MemoryStream(extended));
        var md = pe.GetMetadataReader();
        int fields = pe.PEHeaders.MetadataStartOffset + md.GetTableMetadataOffset(TableIndex.Field);
        int constants = pe.PEHeaders.MetadataStartOffset + md.GetTableMetadataOffset(TableIndex.Constant);
        int typeRow = pe.PEHeaders.MetadataStartOffset + md.GetTableMetadataOffset(TableIndex.TypeDef) + md.GetTableRowSize(TableIndex.TypeDef);
        foreach (var (offset, value) in new[] { (fields, (ushort)6), (fields + md.GetTableRowSize(TableIndex.Field), (ushort)0x56), (constants, (ushort)13), (typeRow, (ushort)0x181), (typeRow + 8, (ushort)0) })
        {
            var invalid = (byte[])extended.Clone();
            BinaryPrimitives.WriteUInt16LittleEndian(invalid.AsSpan(offset), value);
            try { AssemblyDefinition.ReadExtendedCliAssembly(invalid); throw new Exception("invalid enum metadata accepted"); }
            catch (InvalidDataException) { }
        }
        File.WriteAllText(Path.Combine(output, "EnumStorage.report.json"), JsonSerializer.Serialize(new { Fields = fields, Constants = constants, TypeRow = typeRow, FieldSize = md.GetTableRowSize(TableIndex.Field) }) + "\n");
        File.WriteAllBytes(Path.Combine(output, "EnumStorage.dll"), extended);
    }
}
