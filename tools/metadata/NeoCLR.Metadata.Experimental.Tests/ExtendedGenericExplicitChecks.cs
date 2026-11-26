using System.Reflection;
using System.Reflection.Metadata;
using System.Reflection.Metadata.Ecma335;
using System.Reflection.PortableExecutable;
using NeoCLR.Metadata.Experimental.Model;
using AssemblyBuilder = NeoCLR.Metadata.Experimental.Model.AssemblyBuilder;
using AssemblyDefinition = NeoCLR.Metadata.Experimental.Model.AssemblyDefinition;

internal static class ExtendedGenericExplicitChecks
{
    internal static void Run(string output)
    {
        Directory.CreateDirectory(output);
        var host = typeof(object).Assembly.GetName();
        var graph = new AssemblyBuilder(new("GenericExplicit", new(1, 0, 0, 0)), new(host.Name!, host.Version!));
        var t = SignatureType.TypeParameter(0);
        var contract = graph.AddGenericInterface("Example", "Reader", ["T"]);
        var read = contract.AddInterfaceMethod("Read", new(t, []));
        var derived = graph.AddGenericInterface("Example", "Derived", ["T"]);
        derived.AddBaseInterface(contract.MakeGenericInstance(t));
        var owner = graph.AddGenericClass("Example", "Box", ["T"]);
        owner.AddInterfaceImplementation(derived.MakeGenericInstance(t));
        var field = owner.AddField("Value", t);
        var ctor = owner.AddConstructor(new MethodSignature(PrimitiveType.Void, [t]));
        ctor.LoadArgument(0);
        ctor.LoadArgument(1);
        ctor.StoreField(field);
        ctor.Return();
        var body = owner.AddInstanceMethod("Reader.Read", new(t, []), MethodVisibility.Private);
        body.AddExplicitInterfaceImplementation(contract, "Read", t);
        body.LoadArgument(0);
        body.LoadField(field);
        body.Return();
        var main = graph.AddFunction("Main", new(PrimitiveType.Int32, []));
        main.LoadConstant(42);
        main.NewObject(ctor.MakeConstructedReference([PrimitiveType.Int32]));
        main.CallVirtual(read.MakeConstructedReference([PrimitiveType.Int32]));
        main.Return();
        var count = graph.AddGenericInterface("Example", "Count", ["T"]);
        var countSlot = count.AddInterfaceMethod("get_Count", new(PrimitiveType.Int32, []));
        var both = graph.AddClass("Example", "Both");
        var bothCtor = both.AddConstructor(new MethodSignature(PrimitiveType.Void, []));
        bothCtor.Return();
        foreach (var (argument, value) in new[] { (PrimitiveType.Int32, 17), (PrimitiveType.Boolean, 25) })
        {
            both.AddInterfaceImplementation(count.MakeGenericInstance(argument));
            var implementation = both.AddInstanceMethod("Count" + value + ".get_Count", new(PrimitiveType.Int32, []), MethodVisibility.Private);
            implementation.AddExplicitInterfaceImplementation(count, "get_Count", argument);
            implementation.LoadConstant(value);
            implementation.Return();
        }
        var two = graph.AddFunction("Distinct", new(PrimitiveType.Int32, []));
        two.NewObject(bothCtor);
        two.CallVirtual(countSlot.MakeConstructedReference([PrimitiveType.Int32]));
        two.NewObject(bothCtor);
        two.CallVirtual(countSlot.MakeConstructedReference([PrimitiveType.Boolean]));
        two.Emit(OpCode.Add);
        two.Return();
        var shared = graph.AddClass("Example", "Shared");
        shared.AddInterfaceImplementation(count.MakeGenericInstance(PrimitiveType.Int32));
        shared.AddInterfaceImplementation(count.MakeGenericInstance(PrimitiveType.Boolean));
        var sharedCtor = shared.AddConstructor(new MethodSignature(PrimitiveType.Void, []));
        sharedCtor.Return();
        var sharedBody = shared.AddInstanceMethod("Count.get_Count", new(PrimitiveType.Int32, []), MethodVisibility.Private);
        sharedBody.AddExplicitInterfaceImplementation(count, "get_Count", PrimitiveType.Int32);
        sharedBody.AddExplicitInterfaceImplementation(count, "get_Count", PrimitiveType.Boolean);
        sharedBody.LoadConstant(21);
        sharedBody.Return();
        var sharedMain = graph.AddFunction("SharedMain", new(PrimitiveType.Int32, []));
        sharedMain.NewObject(sharedCtor);
        sharedMain.CallVirtual(countSlot.MakeConstructedReference([PrimitiveType.Int32]));
        sharedMain.NewObject(sharedCtor);
        sharedMain.CallVirtual(countSlot.MakeConstructedReference([PrimitiveType.Boolean]));
        sharedMain.Emit(OpCode.Add);
        sharedMain.Return();
        var unused = graph.AddFunction("Unused", new(PrimitiveType.Int32, [count.MakeGenericInstance(PrimitiveType.Int64)]));
        unused.LoadArgument(0);
        unused.CallVirtual(countSlot.MakeConstructedReference([PrimitiveType.Int64]));
        unused.Return();
        var image = graph.WriteExtendedCliAssembly();
        var snapshot = AssemblyDefinition.ReadExtendedCliAssembly(image);
        if (!snapshot.WriteExtendedCliAssembly().SequenceEqual(image) ||
            snapshot.MainModule.Types.Single(t => t.Name == "Shared").Methods.Single(m => m.Name == "Count.get_Count").ExplicitInterfaceImplementations.Count != 2)
            throw new Exception("constructed explicit mappings lost");
        var sharedMappings = snapshot.MainModule.Types.Single(t => t.Name == "Shared").Methods.Single(m => m.Name == "Count.get_Count").ExplicitInterfaceImplementations;
        if (!sharedMappings.Select(m => m.Interface.TypeArguments.Single().Primitive).SequenceEqual(new PrimitiveType?[] { PrimitiveType.Int32, PrimitiveType.Boolean }))
            throw new Exception("constructed mapping arguments lost");
        foreach (var bytes in new[] { graph.Write(), image })
            foreach (var name in new[] { "Main", "Distinct", "SharedMain" })
                if (!Equals(Assembly.Load(bytes).ManifestModule.GetMethod(name)!.Invoke(null, null), 42))
                    throw new Exception("CLR generic explicit dispatch differs");
        File.WriteAllBytes(Path.Combine(output, "GenericExplicit.dll"), image);
        using var pe = new PEReader(new MemoryStream(image));
        var md = pe.GetMetadataReader();
        int offset = pe.PEHeaders.MetadataStartOffset + md.GetTableMetadataOffset(TableIndex.MethodImpl);
        int size = md.GetTableRowSize(TableIndex.MethodImpl);
        var duplicate = image.ToArray();
        Array.Copy(image, offset, duplicate, offset + size, size);
        var foreign = image.ToArray();
        BitConverter.GetBytes((ushort)MetadataTokens.GetRowNumber(md.TypeDefinitions.Single(h => md.GetString(md.GetTypeDefinition(h).Name) == "Both"))).CopyTo(foreign, offset);
        var unusedSlot = md.MemberReferences.Single(h =>
        {
            var member = md.GetMemberReference(h);
            return md.GetString(member.Name) == "get_Count" && member.Parent.Kind == HandleKind.TypeSpecification &&
                md.GetBlobBytes(md.GetTypeSpecification((TypeSpecificationHandle)member.Parent).Signature)[^1] == 0x0a;
        });
        var bothMapping = Enumerable.Range(1, md.GetTableRowCount(TableIndex.MethodImpl)).Single(i =>
        {
            var mapping = md.GetMethodImplementation(MetadataTokens.MethodImplementationHandle(i));
            return md.GetString(md.GetTypeDefinition(mapping.Type).Name) == "Both" &&
                md.GetString(md.GetMethodDefinition((MethodDefinitionHandle)mapping.MethodBody).Name) == "Count17.get_Count";
        });
        var wrongConstruction = image.ToArray();
        BitConverter.GetBytes((ushort)((MetadataTokens.GetRowNumber(unusedSlot) << 1) | 1)).CopyTo(wrongConstruction, offset + (bothMapping - 1) * size + 4);
        foreach (var (name, bad) in new[] { ("Duplicate", duplicate), ("WrongOwner", foreign), ("WrongConstruction", wrongConstruction) })
        {
            try
            {
                AssemblyDefinition.ReadExtendedCliAssembly(bad);
                throw new Exception("accepted " + name);
            }
            catch (InvalidDataException) { }
            File.WriteAllBytes(Path.Combine(output, name + ".dll"), bad);
        }
        Console.WriteLine("PASS constructed MethodImpl, inherited contracts, multiple instantiations, shared body, snapshot and CLR controls");
    }
}
