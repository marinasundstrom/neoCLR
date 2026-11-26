using System.Reflection.Metadata;
using System.Reflection.Metadata.Ecma335;
using System.Reflection.PortableExecutable;
using NeoCLR.Metadata.Experimental.Model;
using AssemblyDefinition = NeoCLR.Metadata.Experimental.Model.AssemblyDefinition;

internal static class ExtendedEnumFoundationChecks
{
    internal static void Run(string output)
    {
        Directory.CreateDirectory(output);
        var identity = new AssemblyIdentity("EnumFoundation", new(1, 0, 0, 0));
        var core = AssemblyDefinition.ReadAssembly(File.ReadAllBytes("api-docs/reference/NeoCLR.CoreProbe.dll"), false).Identity;
        var graph = new AssemblyBuilder(identity, core);
        var root = graph.AddNativeObjectRoot();
        root.AddConstructor([], MethodVisibility.Protected).Return();
        var text = root.AddNativeObjectSlot("ToString", new(PrimitiveType.String, []));
        text.Emit(OpCode.Ldstr, "root");
        text.Return();
        var equals = root.AddNativeObjectSlot("Equals", new(PrimitiveType.Boolean, [root]));
        equals.Emit(OpCode.Ldc_Bool, false);
        equals.Return();
        var hash = root.AddNativeObjectSlot("GetHashCode", new(PrimitiveType.Int32, []));
        hash.LoadConstant(7);
        hash.Return();
        var foundation = graph.AddClass("System", "ValueType", root);
        foundation.SetAbstractClass();
        var enumBase = graph.AddClass("System", "Enum", foundation);
        enumBase.SetAbstractClass();
        var choice = graph.AddEnum("Example", "Choice");
        choice.SetEnumBase(enumBase);
        choice.AddEnumMember("Answer", 42);
        var main = graph.AddFunction("RootValue", new(PrimitiveType.Int32, []));
        main.LoadConstant(42);
        main.GetILGenerator().ConvertToEnum(choice);
        main.GetILGenerator().ConvertFromEnum(choice);
        main.Return();
        var image = graph.WriteExtendedCliAssembly();
        var loaded = AssemblyDefinition.ReadExtendedCliAssembly(image);
        var loadedBase = loaded.MainModule.Types.Single(t => t.Name == "Enum");
        var loadedChoice = loaded.MainModule.Types.Single(t => t.Name == "Choice");
        if (loadedBase.IsValueType || loadedBase.IsEnum || !loadedChoice.IsValueType || !loadedChoice.IsEnum ||
            !loaded.WriteExtendedCliAssembly().SequenceEqual(image))
            throw new Exception("enum foundation classification or snapshot changed");
        if (typeof(Enum).IsValueType || typeof(Enum).IsEnum || !typeof(DayOfWeek).IsValueType || !typeof(DayOfWeek).IsEnum)
            throw new Exception("CLR enum classification differs");
        File.WriteAllBytes(Path.Combine(output, "EnumFoundation.dll"), image);
        using var pe = new PEReader(new MemoryStream(image));
        var metadata = pe.GetMetadataReader();
        int row = MetadataTokens.GetRowNumber(metadata.TypeDefinitions.Single(h => metadata.GetString(metadata.GetTypeDefinition(h).Name) == "Enum"));
        int offset = pe.PEHeaders.MetadataStartOffset + metadata.GetTableMetadataOffset(TableIndex.TypeDef) +
            (row - 1) * metadata.GetTableRowSize(TableIndex.TypeDef);
        var malformed = image.ToArray();
        BitConverter.GetBytes(0x100101u).CopyTo(malformed, offset);
        try
        {
            AssemblyDefinition.ReadExtendedCliAssembly(malformed);
            throw new Exception("accepted sealed value-shaped Enum foundation");
        }
        catch (InvalidDataException) { }
        File.WriteAllBytes(Path.Combine(output, "InvalidFoundation.dll"), malformed);
        Console.WriteLine("PASS source-owned Enum foundation and concrete enum classification");
    }
}
