using System.Reflection.Metadata;
using System.Reflection.Metadata.Ecma335;
using System.Reflection.PortableExecutable;
using NeoCLR.Metadata.Experimental.Model;
using AssemblyBuilder = NeoCLR.Metadata.Experimental.Model.AssemblyBuilder;
using AssemblyDefinition = NeoCLR.Metadata.Experimental.Model.AssemblyDefinition;

internal static class ExtendedMemoryViewChecks
{
    internal static void Run(string output)
    {
        Directory.CreateDirectory(output);
        var graph = new AssemblyBuilder(new("ExtendedMemoryViews", new(1, 0, 0, 0)), new("System.Runtime", new(10, 0, 0, 0)));
        foreach (var kind in Enum.GetValues<MemoryViewKind>())
        {
            var view = graph.AddGenericValueType("System", kind.ToString(), ["T"]);
            view.SetMemoryView(kind);
            var t = SignatureType.TypeParameter(0);
            var getter = view.AddMethod("get_DefaultItem", new(t, []));
            getter.LoadDefault(t); getter.Return();
            view.AddProperty("DefaultItem", t, getter);
            var main = graph.AddFunction("Example", kind + "Main", new(PrimitiveType.Int32, []));
            var closed = view.MakeGenericInstance(PrimitiveType.Byte);
            if (kind is MemoryViewKind.Memory or MemoryViewKind.ReadOnlyMemory)
            {
                var factory = graph.AddFunction("Example", kind + "Default", new(closed, []));
                factory.LoadDefault(closed); factory.Return();
                main.Call(factory);
            }
            else main.LoadDefault(closed);
            main.Emit(OpCode.Pop);
            main.Call(getter.MakeConstructedReference([PrimitiveType.Byte])); main.Emit(OpCode.Conv_I4); main.Return();
        }
        graph.AddValueType("System", "Byte").SetNativePrimitive(PrimitiveType.Byte);
        var image = graph.WriteExtendedCliAssembly();
        var read = AssemblyDefinition.ReadExtendedCliAssembly(image);
        foreach (var kind in Enum.GetValues<MemoryViewKind>())
        {
            var view = read.MainModule.Types.Single(t => t.Name == kind + "`1");
            if (view.MemoryView != kind || !view.IsValueType || view.Properties.Count != 1)
                throw new Exception("memory view declaration lost");
        }
        if (!read.WriteExtendedCliAssembly().SequenceEqual(image)) throw new Exception("memory-view snapshot changed");
        File.WriteAllBytes(Path.Combine(output, "MemoryViews.dll"), image);
        // #Nex is an explicit required feature: unknown kinds/flags and duplicate
        // bindings must never silently become ordinary fieldless value types.
        int extension = image.AsSpan().IndexOf("NXMD"u8);
        if (extension < 0) throw new Exception("missing extension");
        int count = BitConverter.ToInt32(image, extension + 12);
        int bindings = extension + 16 + count * 8;
        int views = bindings + 4 + BitConverter.ToInt32(image, bindings) * 8;
        foreach (var (name, offset, value) in new[] {
            ("WrongKind", views + 8, (byte)4),
            ("WrongFlags", views + 9, (byte)1),
            ("WrongToken", views + 7, (byte)6),
            ("DuplicateKind", views + 16, (byte)0) })
        {
            var bad = (byte[])image.Clone(); bad[offset] = value;
            try { AssemblyDefinition.ReadExtendedCliAssembly(bad); throw new Exception("accepted " + name); }
            catch (InvalidDataException) { }
            File.WriteAllBytes(Path.Combine(output, name + ".dll"), bad);
        }
        var wrongShape = (byte[])image.Clone();
        wrongShape[views + 8] = 1; wrongShape[views + 16] = 0;
        try { AssemblyDefinition.ReadExtendedCliAssembly(wrongShape); throw new Exception("accepted mismatched canonical view"); }
        catch (InvalidDataException) { }
        File.WriteAllBytes(Path.Combine(output, "WrongShape.dll"), wrongShape);
        using var pe = new PEReader(new MemoryStream(image));
        var metadata = pe.GetMetadataReader();
        var signature = metadata.GetPropertyDefinition(metadata.PropertyDefinitions.First()).Signature;
        if (!metadata.GetBlobBytes(signature).SequenceEqual(new byte[] { 8, 0, 0x13, 0 }))
            throw new Exception("expected scoped property VAR signature");
        int blob = pe.PEHeaders.MetadataStartOffset + metadata.GetHeapMetadataOffset(HeapIndex.Blob) + MetadataTokens.GetHeapOffset(signature);
        var wrongScope = (byte[])image.Clone(); wrongScope[blob + 4] = 1;
        try { AssemblyDefinition.ReadExtendedCliAssembly(wrongScope); throw new Exception("accepted out-of-scope property VAR"); }
        catch (InvalidDataException) { }
        File.WriteAllBytes(Path.Combine(output, "WrongPropertyScope.dll"), wrongScope);
        Console.WriteLine("PASS memory-view bindings, generic properties, snapshot and malformed records");
    }
}
