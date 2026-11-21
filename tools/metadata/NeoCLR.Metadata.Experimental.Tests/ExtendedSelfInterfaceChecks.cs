using NeoCLR.Metadata.Experimental.Model;
using System.Reflection.Metadata;
using System.Reflection.Metadata.Ecma335;
using System.Reflection.PortableExecutable;
using AssemblyDefinition = NeoCLR.Metadata.Experimental.Model.AssemblyDefinition;

internal static class ExtendedSelfInterfaceChecks
{
    internal static void Run(string output)
    {
        Directory.CreateDirectory(output);
        var graph = new AssemblyBuilder(new("SelfInterfaces", new(1, 0, 0, 0)), new("System.Runtime", new(10, 0, 0, 0)));
        var root = graph.AddGenericInterface("Example", "Root", ["T"]);
        var slot = root.AddInterfaceMethod("Copy", new(SignatureType.TypeParameter(0), []));
        var related = graph.AddInterface("Example", "Related");
        related.AddBaseInterface(root.MakeGenericInstance(SignatureType.Self));
        var box = graph.AddClass("Example", "Box");
        box.AddInterfaceImplementation(related);
        var ctor = box.AddConstructor(new MethodSignature(PrimitiveType.Void, []));
        ctor.Return();
        var copy = box.AddInstanceMethod("Copy", new(box, []));
        copy.LoadArgument(0);
        copy.Return();
        var main = graph.AddFunction("Main", new(PrimitiveType.Int32, []));
        main.NewObject(ctor);
        main.CallVirtual(slot.MakeConstructedReference([box]));
        main.Emit(OpCode.Pop);
        main.LoadConstant(42);
        main.Return();
        var image = graph.WriteExtendedCliAssembly();
        var snapshot = AssemblyDefinition.ReadExtendedCliAssembly(image);
        if (!snapshot.WriteExtendedCliAssembly().SequenceEqual(image)) throw new Exception("Self interface snapshot changed");
        File.WriteAllBytes(Path.Combine(output, "SelfInterfaces.dll"), image);
        using var pe = new PEReader(new MemoryStream(image));
        var md = pe.GetMetadataReader();
        var offset = pe.PEHeaders.MetadataStartOffset + md.GetTableMetadataOffset(TableIndex.InterfaceImpl);
        var bad = (byte[])image.Clone();
        bad[offset] = 4; // Move Root<Self> from Related to concrete Box.
        try { AssemblyDefinition.ReadExtendedCliAssembly(bad); throw new Exception("Self on concrete interface edge admitted"); }
        catch (InvalidDataException) { }
        File.WriteAllBytes(Path.Combine(output, "InvalidOwner.dll"), bad);
        var memberOffset = pe.PEHeaders.MetadataStartOffset + md.GetTableMetadataOffset(TableIndex.MemberRef);
        var selfSpec = md.GetInterfaceImplementation(MetadataTokens.InterfaceImplementationHandle(1)).Interface;
        var badMember = (byte[])image.Clone();
        badMember[memberOffset] = checked((byte)((MetadataTokens.GetRowNumber(selfSpec) << 3) | 4));
        try { AssemblyDefinition.ReadExtendedCliAssembly(badMember); throw new Exception("Self executable member owner admitted"); }
        catch (InvalidDataException) { }
        File.WriteAllBytes(Path.Combine(output, "InvalidMemberOwner.dll"), badMember);
        Console.WriteLine("PASS Self in constructed interface inheritance and immutable snapshot");
    }
}
