using System.Reflection.Metadata;
using System.Reflection.PortableExecutable;
using NeoCLR.Metadata.Experimental.Model;
using AssemblyDefinition = NeoCLR.Metadata.Experimental.Model.AssemblyDefinition;

internal static class ExtendedOwnedBoxChecks
{
    internal static void Run(string output)
    {
        Directory.CreateDirectory(output);
        var identity = new AssemblyIdentity("OwnedBoxes", new(1, 0, 0, 0));
        var graph = new AssemblyBuilder(identity, identity);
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
        var number = graph.AddValueType("System", "Int32");
        number.SetNativePrimitive(PrimitiveType.Int32);
        number.SetValueTypeBase(foundation);
        var main = graph.AddFunction("RootValue", new(PrimitiveType.Int32, []));
        main.LoadConstant(42);
        main.Emit(OpCode.Box, PrimitiveType.Int32);
        main.Emit(OpCode.UnboxAny, PrimitiveType.Int32);
        main.Return();
        var image = graph.WriteExtendedCliAssembly();
        var loaded = AssemblyDefinition.ReadExtendedCliAssembly(image);
        if (!loaded.WriteExtendedCliAssembly().SequenceEqual(image)) throw new Exception("snapshot changed");
        using var pe = new PEReader(new MemoryStream(image));
        if (pe.GetMetadataReader().AssemblyReferences.Any(h => pe.GetMetadataReader().GetString(pe.GetMetadataReader().GetAssemblyReference(h).Name) == "OwnedBoxes"))
            throw new Exception("self assembly reference emitted");
        File.WriteAllBytes(Path.Combine(output, "OwnedBoxes.dll"), image);
        Console.WriteLine("PASS source-owned Object boxing without self AssemblyRef");
    }
}
