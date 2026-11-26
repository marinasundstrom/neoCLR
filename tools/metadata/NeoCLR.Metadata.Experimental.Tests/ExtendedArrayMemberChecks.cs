using System.Reflection.Metadata;
using System.Reflection.Metadata.Ecma335;
using System.Reflection.PortableExecutable;
using System.Reflection;
using NeoCLR.Metadata.Experimental.Model;
using AssemblyDefinition = NeoCLR.Metadata.Experimental.Model.AssemblyDefinition;

internal static class ExtendedArrayMemberChecks
{
    internal static void Run(string output)
    {
        Directory.CreateDirectory(output);
        var core = typeof(object).Assembly.GetName();
        var graph = new AssemblyBuilder(new("ArrayMembers", new(1, 0, 0, 0)), new(core.Name!, core.Version!));
        var array = graph.AddGenericClass("System", "Array", ["T"]);
        var t = SignatureType.TypeParameter(0);
        array.AddField("m_value", SignatureType.ArrayOf(t), FieldVisibility.Private);
        graph.SetArrayBacking(array);
        var create = array.AddMethod("Create", new(SignatureType.ArrayOf(t), [PrimitiveType.Int32]));
        create.LoadArgument(0);
        create.GetILGenerator().NewArray(t);
        var local = create.GetILGenerator().DeclareLocal(SignatureType.ArrayOf(t));
        create.GetILGenerator().StoreLocal(local);
        create.GetILGenerator().LoadLocal(local);
        create.Return();
        var main = graph.AddFunction("Main", new(PrimitiveType.Int32, []));
        main.LoadConstant(42);
        main.Call(create.MakeConstructedReference([PrimitiveType.Int32]));
        main.GetILGenerator().LoadArrayLength();
        main.GetILGenerator().Emit(OpCode.Conv_I4);
        main.Return();
        var image = graph.WriteExtendedCliAssembly();
        var snapshot = AssemblyDefinition.ReadExtendedCliAssembly(image);
        if (!snapshot.WriteExtendedCliAssembly().SequenceEqual(image))
            throw new Exception("array member snapshot changed");
        if (!Equals(Assembly.Load(image).ManifestModule.GetMethod("Main")!.Invoke(null, null), 42))
            throw new Exception("CLR array member control differs");
        File.WriteAllBytes(Path.Combine(output, "ArrayMembers.dll"), image);
        int extension = image.AsSpan().IndexOf("NXMD"u8);
        if (System.Buffers.Binary.BinaryPrimitives.ReadUInt32LittleEndian(image.AsSpan(extension + 8)) != 16387)
            throw new Exception("unexpected array fixture features");
        using var pe = new PEReader(new MemoryStream(image));
        var md = pe.GetMetadataReader();
        int field = pe.PEHeaders.MetadataStartOffset + md.GetTableMetadataOffset(TableIndex.Field);
        foreach (var (name, offset, value) in new[] {
            ("InvalidBackingToken", extension + 16, (byte)1),
            ("MissingBackingFeature", extension + 9, (byte)0),
            ("PublicBackingStorage", field, (byte)6)
        })
        {
            var bad = (byte[])image.Clone(); bad[offset] = value;
            try { AssemblyDefinition.ReadExtendedCliAssembly(bad); throw new Exception("malformed array backing accepted"); }
            catch (InvalidDataException) { }
            File.WriteAllBytes(Path.Combine(output, name + ".dll"), bad);
        }
        Console.WriteLine("PASS generic Array member ownership, allocation and CLR control");
    }
}
