using System.Buffers.Binary;
using System.Reflection.Metadata;
using System.Reflection.Metadata.Ecma335;
using System.Reflection.PortableExecutable;
using System.Text.Json;
using NeoCLR.Metadata.Experimental.Model;
using AssemblyDefinition = NeoCLR.Metadata.Experimental.Model.AssemblyDefinition;

internal static class ExtendedObjectRootChecks
{
    internal static void Run(string output)
    {
        var graph = new AssemblyBuilder(new("OwnedRoot", new(1, 0, 0, 0)), new("System.Runtime", new(10, 0, 0, 0)));
        var root = graph.AddNativeObjectRoot();
        var ctor = root.AddConstructor([], MethodVisibility.Protected);
        ctor.Return();
        var text = root.AddNativeObjectSlot("ToString", new(PrimitiveType.String, []));
        text.Emit(OpCode.Ldstr, "root");
        text.Return();
        var equals = root.AddNativeObjectSlot("Equals", new(PrimitiveType.Boolean, [root]));
        equals.Emit(OpCode.Ldc_Bool, false);
        equals.Return();
        var hash = root.AddNativeObjectSlot("GetHashCode", new(PrimitiveType.Int32, []));
        hash.LoadConstant(7);
        hash.Return();
        var item = graph.AddClass("Example", "Item", root);
        var itemCtor = item.AddConstructor([]);
        itemCtor.LoadArgument(0);
        itemCtor.GetILGenerator().Call(ctor);
        itemCtor.Return();
        var overrideHash = item.AddOverride("GetHashCode", new(PrimitiveType.Int32, []));
        overrideHash.LoadConstant(42);
        overrideHash.Return();
        var main = graph.AddFunction("RootValue", new(PrimitiveType.Int32, []));
        main.NewObject(itemCtor);
        main.Emit(OpCode.Callvirt, hash);
        main.Return();
        var image = graph.WriteExtendedCliAssembly();
        var snapshot = AssemblyDefinition.ReadExtendedCliAssembly(image);
        var loaded = snapshot.MainModule.Types.Single(t => t.Name == "Object");
        if (loaded.BaseType is not null || loaded.IsNativeObjectRoot)
            throw new Exception("persisted root must be baseless without granting host admission");
        using var pe = new PEReader(new MemoryStream(image));
        var md = pe.GetMetadataReader();
        var row = md.TypeDefinitions.Select(md.GetTypeDefinition).Single(t => md.GetString(t.Name) == "Object");
        if (!row.BaseType.IsNil || md.TypeReferences.Any(h => md.GetString(md.GetTypeReference(h).Name) == "Object"))
            throw new Exception("root has a bootstrap dependency");
        var constructor = md.MethodDefinitions.Select(md.GetMethodDefinition).First(m => md.GetString(m.Name) == ".ctor");
        if (!pe.GetMethodBody(constructor.RelativeVirtualAddress).GetILBytes()!.SequenceEqual(new byte[] { 0x2a }))
            throw new Exception("root constructor must not call a bootstrap base constructor");
        int rootRow = pe.PEHeaders.MetadataStartOffset + md.GetTableMetadataOffset(TableIndex.TypeDef) + md.GetTableRowSize(TableIndex.TypeDef);
        foreach (uint flags in new uint[] { 1, 0x181, 0x80 })
        {
            var invalid = (byte[])image.Clone();
            BinaryPrimitives.WriteUInt32LittleEndian(invalid.AsSpan(rootRow), flags);
            try
            {
                AssemblyDefinition.ReadExtendedCliAssembly(invalid);
                throw new Exception("invalid root shape accepted");
            }
            catch (InvalidDataException) { }
        }
        File.WriteAllText(Path.Combine(output, "ObjectRoot.report.json"), JsonSerializer.Serialize(new { RootRow = rootRow }) + "\n");
        File.WriteAllBytes(Path.Combine(output, "ObjectRoot.dll"), image);
    }
}
