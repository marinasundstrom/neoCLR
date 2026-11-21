using System.Reflection;
using System.Reflection.Metadata;
using System.Reflection.Metadata.Ecma335;
using System.Reflection.PortableExecutable;
using NeoCLR.Metadata.Experimental.Model;
using AssemblyBuilder = NeoCLR.Metadata.Experimental.Model.AssemblyBuilder;
using AssemblyDefinition = NeoCLR.Metadata.Experimental.Model.AssemblyDefinition;

internal static class ExtendedCallableFieldChecks
{
    internal static void Run(string output)
    {
        Directory.CreateDirectory(output);
        var graph = new AssemblyBuilder(new("CallableFields", new(1, 0, 0, 0)), new("System.Runtime", new(10, 0, 0, 0)));
        var increment = graph.AddFunction("Example", "Increment", new(PrimitiveType.Int32, [PrimitiveType.Int32]));
        increment.LoadArgument(0); increment.LoadConstant(2); increment.Add(); increment.Return();
        var closedShape = SignatureType.Function(new(PrimitiveType.Int32, [PrimitiveType.Int32]));
        var entries = new List<MethodBuilder>();
        foreach (var owner in new[] { graph.AddGenericClass("Example", "Box", ["T"]), graph.AddGenericValueType("Example", "Cell", ["T"]) })
        {
            var t = SignatureType.TypeParameter(0);
            var shape = SignatureType.Function(new(t, [t]));
            var field = owner.AddField("Callback", shape, FieldVisibility.Public);
            var formal = field.MakeConstructedReference(t);
            var constructor = owner.AddConstructor(new MethodSignature(PrimitiveType.Void, [shape]));
            constructor.LoadArgument(0); constructor.LoadArgument(1); constructor.StoreField(formal); constructor.Return();
            var invoke = owner.AddInstanceMethod("Invoke", new(t, [t]));
            invoke.LoadArgument(0); invoke.LoadField(formal); invoke.LoadArgument(1); invoke.InvokeFunction(shape); invoke.Return();
            var get = owner.AddInstanceMethod("Get", new(shape, []));
            get.LoadArgument(0); get.LoadField(formal); get.Return();
            foreach (var returned in new[] { false, true })
            {
                var main = graph.AddFunction("Example", (owner.IsValueType ? "Struct" : "Class") + (returned ? "Return" : "Invoke"), new(PrimitiveType.Int32, []));
                entries.Add(main);
                var local = main.DeclareLocal(owner.MakeGenericInstance(PrimitiveType.Int32));
                main.BindFunction(closedShape, increment); main.NewObject(constructor.MakeConstructedReference([PrimitiveType.Int32])); main.StoreLocal(local);
                if (owner.IsValueType) main.LoadLocalAddress(local); else main.LoadLocal(local);
                if (returned) main.Call(get.MakeConstructedReference([PrimitiveType.Int32]));
                main.LoadConstant(40);
                if (returned) main.InvokeFunction(closedShape); else main.Call(invoke.MakeConstructedReference([PrimitiveType.Int32]));
                main.Return();
            }
        }
        var image = graph.WriteExtendedCliAssembly();
        var snapshot = AssemblyDefinition.ReadExtendedCliAssembly(image);
        if (!snapshot.WriteExtendedCliAssembly().SequenceEqual(image)) throw new Exception("callable field snapshot changed");
        foreach (var field in snapshot.MainModule.Types.SelectMany(t => t.Fields))
            if (!field.TryGetSignature(out var signature) || signature!.FunctionSignature is not { } function ||
                function.ReturnType.TypeParameterIndex != 0 || function.ParameterTypes.Single().TypeParameterIndex != 0)
                throw new Exception("callable field signature lost");
        File.WriteAllBytes(Path.Combine(output, "CallableFields.dll"), image);
        var facade = graph.AddClass("Example", "Probes");
        foreach (var entry in entries)
        {
            var proxy = facade.AddMethod(entry.Name, entry.Signature); proxy.Call(entry); proxy.Return();
        }
        var cli = Assembly.Load(graph.Write());
        foreach (var entry in entries)
            if ((int)cli.GetType("Example.Probes")!.GetMethod(entry.Name)!.Invoke(null, null)! != 42)
                throw new Exception("CLR callable field behavior differs");
        using var pe = new PEReader(new MemoryStream(image));
        var md = pe.GetMetadataReader();
        var signatureHandle = md.GetFieldDefinition(md.FieldDefinitions.First()).Signature;
        var bytes = md.GetBlobBytes(signatureHandle);
        if (!bytes.SequenceEqual(new byte[] { 6, 0x53, 0, 1, 0x13, 0, 0x13, 0 })) throw new Exception("expected formal callable FIELD");
        int blob = pe.PEHeaders.MetadataStartOffset + md.GetHeapMetadataOffset(HeapIndex.Blob) + MetadataTokens.GetHeapOffset(signatureHandle);
        foreach (var (name, offset, value) in new[] { ("WrongFieldScope", blob + 6, (byte)1), ("WrongConvention", blob + 3, (byte)0x10) })
        {
            var bad = (byte[])image.Clone(); bad[offset] = value;
            try { AssemblyDefinition.ReadExtendedCliAssembly(bad); throw new Exception("accepted " + name); }
            catch (InvalidDataException) { }
            File.WriteAllBytes(Path.Combine(output, name + ".dll"), bad);
        }
        var openInvoke = md.MemberReferences.First(h =>
            md.GetString(md.GetMemberReference(h).Name) == "Invoke" &&
            md.GetBlobBytes(md.GetMemberReference(h).Signature).SequenceEqual(new byte[] { 0x20, 1, 0x13, 0, 0x13, 0 }));
        var caller = md.MethodDefinitions.Select(md.GetMethodDefinition).Single(m => md.GetString(m.Name) == "ClassReturn");
        var il = pe.GetMethodBody(caller.RelativeVirtualAddress).GetILBytes()!;
        int callvirt = Array.LastIndexOf(il, (byte)0x6f);
        if (callvirt < 0) throw new Exception("missing closed callable invocation");
        var section = pe.PEHeaders.SectionHeaders.Single(s => caller.RelativeVirtualAddress >= s.VirtualAddress && caller.RelativeVirtualAddress < s.VirtualAddress + s.VirtualSize);
        int raw = section.PointerToRawData + caller.RelativeVirtualAddress - section.VirtualAddress;
        int header = (image[raw] & 3) == 2 ? 1 : (image[raw + 1] >> 4) * 4;
        var wrongCaller = (byte[])image.Clone();
        System.Buffers.Binary.BinaryPrimitives.WriteInt32LittleEndian(wrongCaller.AsSpan(raw + header + callvirt + 1), MetadataTokens.GetToken(openInvoke));
        File.WriteAllBytes(Path.Combine(output, "WrongCallerScope.dll"), wrongCaller);
        Console.WriteLine("PASS generic class/struct callable fields, exact snapshot, malformed signatures and ordinary CLR execution");
    }
}
