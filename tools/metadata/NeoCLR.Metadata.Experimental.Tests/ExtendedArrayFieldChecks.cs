using System.Reflection;
using System.Reflection.Metadata;
using System.Reflection.Metadata.Ecma335;
using System.Reflection.PortableExecutable;
using NeoCLR.Metadata.Experimental.Model;
using AssemblyBuilder = NeoCLR.Metadata.Experimental.Model.AssemblyBuilder;
using AssemblyDefinition = NeoCLR.Metadata.Experimental.Model.AssemblyDefinition;

internal static class ExtendedArrayFieldChecks
{
    internal static void Run(string output)
    {
        Directory.CreateDirectory(output);
        var graph = new AssemblyBuilder(new("ArrayFields", new(1, 0, 0, 0)), new("System.Runtime", new(10, 0, 0, 0)));
        var owner = graph.AddClass("Example", "Buffer");
        var array = SignatureType.ArrayOf(PrimitiveType.Int32);
        var field = owner.AddField("Items", array, FieldVisibility.Public, isReadOnly: true);
        var ctor = owner.AddConstructor(new MethodSignature(PrimitiveType.Void, [array]));
        ctor.LoadArgument(0); ctor.LoadArgument(1); ctor.StoreField(field); ctor.Return();
        var main = graph.AddFunction("Example", "Main", new(PrimitiveType.Int32, []));
        var local = main.DeclareLocal(array);
        main.LoadConstant(1); main.NewArray(PrimitiveType.Int32); main.StoreLocal(local);
        main.LoadLocal(local); main.LoadConstant(0); main.LoadConstant(42); main.StoreArrayElement(PrimitiveType.Int32);
        main.LoadLocal(local); main.NewObject(ctor); main.LoadField(field);
        main.LoadConstant(0); main.LoadArrayElement(PrimitiveType.Int32); main.Return();
        var zero = graph.AddFunction("Example", "DefaultMain", new(PrimitiveType.Int32, []));
        zero.LoadConstant(1); zero.NewArray(PrimitiveType.Int32); zero.LoadConstant(0); zero.LoadArrayElement(PrimitiveType.Int32); zero.Return();
        var bounds = graph.AddFunction("Example", "BoundsMain", new(PrimitiveType.Int32, []));
        bounds.LoadConstant(0); bounds.NewArray(PrimitiveType.Int32); bounds.LoadConstant(0); bounds.LoadArrayElement(PrimitiveType.Int32); bounds.Return();
        var nullArray = graph.AddFunction("Example", "NullMain", new(PrimitiveType.Int32, []));
        nullArray.LoadDefault(array); nullArray.LoadConstant(0); nullArray.LoadArrayElement(PrimitiveType.Int32); nullArray.Return();
        var image = graph.WriteExtendedCliAssembly();
        var snapshot = AssemblyDefinition.ReadExtendedCliAssembly(image);
        if (!snapshot.WriteExtendedCliAssembly().SequenceEqual(image) || !snapshot.MainModule.Types.Single().Fields.Single().TryGetSignature(out var signature) || signature!.ArrayElement?.Primitive != PrimitiveType.Int32)
            throw new Exception("array field snapshot lost");
        var cli = Assembly.Load(image);
        foreach (var (name, result) in new[] { ("Main", 42), ("DefaultMain", 0) })
            if ((int)cli.ManifestModule.GetMethod(name)!.Invoke(null, null)! != result) throw new Exception("CLR array result differs");
        try { cli.ManifestModule.GetMethod("BoundsMain")!.Invoke(null, null); throw new Exception("CLR accepted out of bounds access"); }
        catch (TargetInvocationException error) when (error.InnerException is IndexOutOfRangeException) { }
        try { cli.ManifestModule.GetMethod("NullMain")!.Invoke(null, null); throw new Exception("CLR accepted null array access"); }
        catch (TargetInvocationException error) when (error.InnerException is NullReferenceException) { }
        File.WriteAllBytes(Path.Combine(output, "ArrayFields.dll"), image);
        using var pe = new PEReader(new MemoryStream(image));
        var md = pe.GetMetadataReader();
        var handle = md.GetFieldDefinition(md.FieldDefinitions.Single()).Signature;
        var bytes = md.GetBlobBytes(handle);
        if (!bytes.SequenceEqual(new byte[] { 6, 0x1d, 8 })) throw new Exception("expected SZARRAY field");
        int offset = pe.PEHeaders.MetadataStartOffset + md.GetHeapMetadataOffset(HeapIndex.Blob) + MetadataTokens.GetHeapOffset(handle) + 3;
        var invalid = (byte[])image.Clone(); invalid[offset] = 1;
        try { AssemblyDefinition.ReadExtendedCliAssembly(invalid); throw new Exception("accepted void array field"); }
        catch (InvalidDataException) { }
        File.WriteAllBytes(Path.Combine(output, "VoidElement.dll"), invalid);
        var method = md.MethodDefinitions.Select(md.GetMethodDefinition).Single(m => md.GetString(m.Name) == "Main");
        var body = pe.GetMethodBody(method.RelativeVirtualAddress).GetILBytes()!;
        int instruction = Array.IndexOf(body, (byte)0x8d);
        var section = pe.PEHeaders.SectionHeaders.Single(s => method.RelativeVirtualAddress >= s.VirtualAddress && method.RelativeVirtualAddress < s.VirtualAddress + s.VirtualSize);
        int raw = section.PointerToRawData + method.RelativeVirtualAddress - section.VirtualAddress;
        int header = (image[raw] & 3) == 2 ? 1 : (image[raw + 1] >> 4) * 4;
        var nilToken = (byte[])image.Clone(); Array.Clear(nilToken, raw + header + instruction + 1, 4);
        File.WriteAllBytes(Path.Combine(output, "NilElementToken.dll"), nilToken);
        Console.WriteLine("PASS array field snapshots, CLI allocation/access, defaults/bounds and exact CLR execution");
    }
}
