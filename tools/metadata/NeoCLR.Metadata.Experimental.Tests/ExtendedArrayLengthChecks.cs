using System.Reflection;
using System.Reflection.Metadata;
using System.Reflection.PortableExecutable;
using NeoCLR.Metadata.Experimental.Model;
using AssemblyBuilder = NeoCLR.Metadata.Experimental.Model.AssemblyBuilder;
using AssemblyDefinition = NeoCLR.Metadata.Experimental.Model.AssemblyDefinition;

internal static class ExtendedArrayLengthChecks
{
    internal static void Run(string output)
    {
        Directory.CreateDirectory(output);
        var core = typeof(object).Assembly.GetName();
        var graph = new AssemblyBuilder(new("ArrayLengths", new(1, 0, 0, 0)), new(core.Name!, core.Version!));
        foreach (var (name, element) in new[] {
            ("Main", (SignatureType)PrimitiveType.Int32), ("Bytes", PrimitiveType.Byte),
            ("References", PrimitiveType.String), ("Jagged", SignatureType.ArrayOf(PrimitiveType.Int32)) })
        {
            var method = graph.AddFunction(name, new(PrimitiveType.Int32, []));
            method.LoadConstant(42); method.NewArray(element); method.LoadArrayLength(); method.Return();
        }
        var empty = graph.AddFunction("Empty", new(PrimitiveType.Int32, []));
        empty.LoadConstant(0); empty.NewArray(PrimitiveType.Int32); empty.LoadArrayLength(); empty.LoadConstant(42); empty.Emit(OpCode.Add); empty.Return();
        var nil = graph.AddFunction("Null", new(PrimitiveType.Int32, []));
        var vector = SignatureType.ArrayOf(PrimitiveType.Int32);
        var local = nil.DeclareLocal(vector);
        nil.LoadLocalAddress(local); nil.InitializeObject(vector); nil.LoadLocal(local); nil.LoadArrayLength(); nil.Return();
        var image = graph.WriteExtendedCliAssembly();
        if (!AssemblyDefinition.ReadExtendedCliAssembly(image).WriteExtendedCliAssembly().SequenceEqual(image))
            throw new Exception("array length snapshot changed");
        var loaded = Assembly.Load(image);
        foreach (var name in new[] { "Main", "Bytes", "References", "Jagged", "Empty" })
            if ((int)loaded.ManifestModule.GetMethod(name)!.Invoke(null, null)! != 42) throw new Exception("CLR length differs");
        try { loaded.ManifestModule.GetMethod("Null")!.Invoke(null, null); throw new Exception("null array accepted"); }
        catch (TargetInvocationException error) when (error.InnerException is NullReferenceException) { }
        File.WriteAllBytes(Path.Combine(output, "Lengths.dll"), image);
        using var pe = new PEReader(new MemoryStream(image));
        var metadata = pe.GetMetadataReader();
        var first = metadata.GetMethodDefinition(metadata.MethodDefinitions.First());
        var section = pe.PEHeaders.SectionHeaders.Single(s => first.RelativeVirtualAddress >= s.VirtualAddress && first.RelativeVirtualAddress < s.VirtualAddress + s.VirtualSize);
        int body = section.PointerToRawData + first.RelativeVirtualAddress - section.VirtualAddress;
        int code = body + ((image[body] & 3) == 2 ? 1 : (image[body + 1] >> 4) * 4);
        if (image[code] != 0x20 || image[code + 5] != 0x8d || image[code + 10] != 0x8e)
            throw new Exception("unexpected mutation layout");
        var literalNull = (byte[])image.Clone();
        Array.Clear(literalNull, code, 10); literalNull[code] = 0x14;
        File.WriteAllBytes(Path.Combine(output, "LiteralNull.dll"), literalNull);
        var scalar = (byte[])image.Clone();
        Array.Clear(scalar, code + 5, 5);
        File.WriteAllBytes(Path.Combine(output, "Scalar.dll"), scalar);
        Console.WriteLine("PASS CLI array length snapshots and CLR scalar/reference/jagged/empty/null behavior");
    }
}
