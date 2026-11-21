using System.Reflection;
using System.Reflection.Metadata;
using System.Reflection.Metadata.Ecma335;
using System.Reflection.PortableExecutable;
using NeoCLR.Metadata.Experimental.Model;
using AssemblyBuilder = NeoCLR.Metadata.Experimental.Model.AssemblyBuilder;
using AssemblyDefinition = NeoCLR.Metadata.Experimental.Model.AssemblyDefinition;

internal static class ExtendedGenericFieldChecks
{
    internal static void Run(string output)
    {
        Directory.CreateDirectory(output);
        var graph = new AssemblyBuilder(new("GenericFields", new(1, 0, 0, 0)), new("System.Runtime", new(10, 0, 0, 0)));
        var identity = graph.AddGenericClass("Example", "Identity", ["T"]);
        foreach (var owner in new[] { identity, graph.AddGenericValueType("Example", "Cell", ["T"]) })
        {
            var t = SignatureType.TypeParameter(0);
            var field = owner.AddField("Value", t, FieldVisibility.Public);
            var reference = field.MakeConstructedReference(t);
            var constructor = owner.AddConstructor(new MethodSignature(PrimitiveType.Void, [t]));
            constructor.LoadArgument(0);
            constructor.LoadArgument(1);
            constructor.StoreField(reference);
            constructor.Return();
            var get = owner.AddInstanceMethod("Get", new(t, []));
            get.LoadArgument(0);
            get.LoadField(reference);
            get.Return();
            var replace = owner.AddInstanceMethod("Replace", new(t, [t]));
            replace.LoadArgument(0);
            replace.LoadArgument(1);
            replace.StoreField(reference);
            replace.LoadArgument(0);
            replace.LoadField(reference);
            replace.Return();
            var clear = owner.AddInstanceMethod("Clear", new(t, []));
            clear.LoadArgument(0);
            clear.GetILGenerator().LoadFieldAddress(reference);
            clear.InitializeObject(t);
            clear.LoadArgument(0);
            clear.LoadField(reference);
            clear.Return();
        }
        var closedOwner = identity.MakeGenericInstance(PrimitiveType.Int32);
        var readClosed = graph.AddClass("Example", "Probes").AddMethod("ReadClosed", new(PrimitiveType.Int32, [closedOwner]));
        readClosed.LoadArgument(0);
        readClosed.LoadField(identity.Fields.Single().MakeConstructedReference(PrimitiveType.Int32));
        readClosed.Return();
        var image = graph.WriteExtendedCliAssembly();
        var snapshot = AssemblyDefinition.ReadExtendedCliAssembly(image);
        var open = snapshot.MainModule.TypeSpecifications.First().Signature.ReferencedGenericInstance;
        if (open?.Definition.Name != "Identity`1" || open.TypeArguments.Single().TypeParameterIndex != 0)
            throw new Exception("constructed TypeSpec facade lost definition or formal argument");
        var closed = snapshot.MainModule.Types.Single(t => t.Name == "Probes").Methods.Single(m => m.Name == "ReadClosed");
        if (!closed.TryGetSignature(out var closedSignature) || closedSignature!.ParameterTypes.Single().ReferencedGenericInstance?.TypeArguments.Single().Primitive != PrimitiveType.Int32)
            throw new Exception("concrete constructed method signature lost");
        if (!snapshot.WriteExtendedCliAssembly().SequenceEqual(image)) throw new Exception("snapshot changed generic field metadata");
        var cli = Assembly.Load(image);
        foreach (var name in new[] { "Identity", "Cell" })
        {
            var type = cli.GetType("Example." + name + "`1")!.MakeGenericType(typeof(int));
            var value = Activator.CreateInstance(type, [17])!;
            if ((int)type.GetMethod("Get")!.Invoke(value, null)! != 17 ||
                (int)type.GetMethod("Replace")!.Invoke(value, [42])! != 42 ||
                (int)type.GetField("Value")!.GetValue(value)! != 42)
                throw new Exception("CLR generic field contract differs");
            if (name == "Identity" && (int)cli.GetType("Example.Probes")!.GetMethod("ReadClosed")!.Invoke(null, [value])! != 42)
                throw new Exception("CLR closed field reference differs");
            if ((int)type.GetMethod("Clear")!.Invoke(value, null)! != 0 || (int)type.GetField("Value")!.GetValue(value)! != 0)
                throw new Exception("CLR field address initialization differs");
        }
        using var pe = new PEReader(new MemoryStream(image));
        var md = pe.GetMetadataReader();
        if (md.MemberReferences.Count(h => md.GetBlobBytes(md.GetMemberReference(h).Signature)[0] == 6) != 3) throw new Exception("expected deduplicated constructed field members");
        File.WriteAllBytes(Path.Combine(output, "GenericFields.dll"), image);
        var spec = md.GetTypeSpecification(MetadataTokens.TypeSpecificationHandle(1)).Signature;
        var bytes = md.GetBlobBytes(spec);
        if (!bytes.SequenceEqual(new byte[] { 0x15, 0x12, 8, 1, 0x13, 0 })) throw new Exception("expected standard open GENERICINST");
        int offset = pe.PEHeaders.MetadataStartOffset + md.GetHeapMetadataOffset(HeapIndex.Blob) + MetadataTokens.GetHeapOffset(spec) + 1;
        foreach (var (name, position, value) in new[] { ("WrongCategory", 1, (byte)0x11), ("WrongArity", 3, (byte)0), ("WrongScope", 5, (byte)1) })
        {
            var bad = (byte[])image.Clone();
            bad[offset + position] = value;
            if (name != "WrongScope")
            {
                try { AssemblyDefinition.ReadExtendedCliAssembly(bad); throw new Exception("malformed GENERICINST admitted"); }
                catch (InvalidDataException) { }
            }
            File.WriteAllBytes(Path.Combine(output, name + ".dll"), bad);
        }
        var getter = md.MethodDefinitions.Select(md.GetMethodDefinition).First(m => md.GetString(m.Name) == "Get");
        var body = pe.GetMethodBody(getter.RelativeVirtualAddress);
        var code = body.GetILBytes()!;
        int access = Array.IndexOf(code, (byte)0x7b);
        if (access < 0) throw new Exception("expected ldfld");
        var section = pe.PEHeaders.SectionHeaders.Single(s => getter.RelativeVirtualAddress >= s.VirtualAddress && getter.RelativeVirtualAddress < s.VirtualAddress + s.VirtualSize);
        int raw = section.PointerToRawData + getter.RelativeVirtualAddress - section.VirtualAddress;
        int header = (image[raw] & 3) == 2 ? 1 : (image[raw + 1] >> 4) * 4;
        var invalidCall = (byte[])image.Clone();
        invalidCall[raw + header + access] = 0x28;
        File.WriteAllBytes(Path.Combine(output, "FieldAsMethod.dll"), invalidCall);
        var invalidInitialization = identity.Methods.Single(m => m.Name == "Clear");
        invalidInitialization.ClearBody();
        invalidInitialization.LoadArgument(0);
        invalidInitialization.GetILGenerator().LoadFieldAddress(identity.Fields.Single().MakeConstructedReference(SignatureType.TypeParameter(0)));
        invalidInitialization.InitializeObject(PrimitiveType.Int32);
        invalidInitialization.LoadArgument(0);
        invalidInitialization.LoadField(identity.Fields.Single().MakeConstructedReference(SignatureType.TypeParameter(0)));
        invalidInitialization.Return();
        try { graph.WriteExtendedCliAssembly(); throw new Exception("mismatched addressed field initobj accepted"); }
        catch (InvalidDataException) { }
        try { graph.Write(); throw new Exception("ordinary CLI accepted mismatched addressed field initobj"); }
        catch (InvalidDataException) { }
        Console.WriteLine("PASS GENERICINST field MemberRefs, exact snapshot, CLR field read/write comparison and malformed owner checks");
    }
}
