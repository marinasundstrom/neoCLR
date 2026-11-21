using System.Buffers.Binary;
using System.Text.Json;
using NeoCLR.Metadata.Experimental.Model;

internal static class ExtendedGraphemeChecks
{
    internal static void Run(string output)
    {
        var graph = new AssemblyBuilder(new("GraphemeStorage", new(1, 0, 0, 0)), new("System.Runtime", new(10, 0, 0, 0)));
        var character = graph.AddValueType("System", "Character");
        character.SetNativeGrapheme();
        var read = character.AddInstanceMethod("Read", new(character, []));
        var reader = read.GetILGenerator();
        reader.LoadArgument(0);
        reader.LoadObject(character);
        reader.Return();
        var replace = character.AddInstanceMethod("Replace", new(PrimitiveType.Void, [character]));
        var writer = replace.GetILGenerator();
        writer.LoadArgument(0);
        writer.LoadArgument(1);
        writer.StoreObject(character);
        writer.Return();
        var copy = graph.AddFunction("GraphemeCopy", new(character, [character, character]));
        var il = copy.GetILGenerator();
        var local = il.DeclareLocal(character);
        il.LoadArgument(0);
        il.StoreLocal(local);
        il.LoadLocalAddress(local);
        il.LoadArgument(1);
        il.Call(replace);
        il.LoadLocalAddress(local);
        il.Call(read);
        il.Return();
        var image = graph.WriteExtendedCliAssembly();
        var loaded = AssemblyDefinition.ReadExtendedCliAssembly(image).MainModule.Types.Single();
        if (!loaded.NativeGrapheme || loaded.NativePrimitive is not null || !loaded.IsValueType || loaded.BaseType?.Name != "ValueType")
            throw new Exception("grapheme storage/ancestry lost");
        var context = new NeoCLR.Metadata.Experimental.Introspection.MetadataLoadContext([loaded.Module!.Assembly]);
        if (!context.Resolve(loaded.Module.Assembly.Identity).GetTypes().Single().NativeGrapheme)
            throw new Exception("grapheme introspection fact lost");
        int binding = image.AsSpan().IndexOf("NXMD"u8) + 20;
        foreach (uint kind in new uint[] { 3, 8, 0x180, 0x10080, 0x81 })
        {
            var invalid = (byte[])image.Clone();
            BinaryPrimitives.WriteUInt32LittleEndian(invalid.AsSpan(binding + 4), kind);
            try { AssemblyDefinition.ReadExtendedCliAssembly(invalid); throw new Exception("invalid grapheme binding accepted"); }
            catch (InvalidDataException) { }
        }
        File.WriteAllBytes(Path.Combine(output, "GraphemeStorage.dll"), image);
        File.WriteAllText(Path.Combine(output, "GraphemeStorage.report.json"), JsonSerializer.Serialize(new { Binding = binding }) + "\n");
    }
}
