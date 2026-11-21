using System.Reflection;
using System.Reflection.Metadata;
using System.Reflection.Metadata.Ecma335;
using System.Reflection.PortableExecutable;
using NeoCLR.Metadata.Experimental.Model;
using AssemblyBuilder = NeoCLR.Metadata.Experimental.Model.AssemblyBuilder;
using AssemblyDefinition = NeoCLR.Metadata.Experimental.Model.AssemblyDefinition;

internal static class ExtendedInitSetterChecks
{
    internal static void Run(string output)
    {
        Directory.CreateDirectory(output);
        var graph = new AssemblyBuilder(new("InitSetters", new(1, 0, 0, 0)), new("System.Runtime", new(10, 0, 0, 0)));
        var owner = graph.AddGenericClass("Example", "Box", ["T"]);
        var t = SignatureType.TypeParameter(0);
        var field = owner.AddField("Stored", t, FieldVisibility.Private, isReadOnly: true);
        var setter = owner.AddInstanceMethod("set_Value", new(PrimitiveType.Void, [t]));
        setter.LoadArgument(0); setter.LoadArgument(1); setter.StoreField(field.MakeConstructedReference(t)); setter.Return();
        var getter = owner.AddInstanceMethod("get_Value", new(t, []));
        getter.LoadArgument(0); getter.LoadField(field.MakeConstructedReference(t)); getter.Return();
        owner.AddProperty("Value", t, getter, setter, isInitOnly: true);
        var ctor = owner.AddConstructor(new MethodSignature(PrimitiveType.Void, [t]));
        ctor.LoadArgument(0); ctor.LoadArgument(1); ctor.Call(setter.MakeConstructedReference([t])); ctor.Return();
        var main = graph.AddFunction("Example", "Main", new(PrimitiveType.Int32, []));
        main.LoadConstant(42); main.NewObject(ctor.MakeConstructedReference([PrimitiveType.Int32]));
        main.Call(getter.MakeConstructedReference([PrimitiveType.Int32])); main.Return();
        var image = graph.WriteExtendedCliAssembly();
        var snapshot = AssemblyDefinition.ReadExtendedCliAssembly(image);
        if (!snapshot.MainModule.Types.Single().Properties.Single().IsInitOnly || !snapshot.WriteExtendedCliAssembly().SequenceEqual(image))
            throw new Exception("init property snapshot lost");
        var cli = Assembly.Load(image);
        var modifiers = cli.GetType("Example.Box`1")!.GetProperty("Value")!.SetMethod!.ReturnParameter.GetRequiredCustomModifiers();
        if (modifiers.Single().FullName != "System.Runtime.CompilerServices.IsExternalInit" ||
            (int)cli.ManifestModule.GetMethod("Main")!.Invoke(null, null)! != 42) throw new Exception("CLR init accessor differs");
        File.WriteAllBytes(Path.Combine(output, "InitSetters.dll"), image);
        using var pe = new PEReader(new MemoryStream(image));
        var md = pe.GetMetadataReader();
        var sig = md.MethodDefinitions.Select(md.GetMethodDefinition).Single(m => md.GetString(m.Name) == "set_Value").Signature;
        var blob = md.GetBlobBytes(sig);
        if (blob[2] != 0x1f) throw new Exception("missing return modreq");
        var offset = pe.PEHeaders.MetadataStartOffset + md.GetHeapMetadataOffset(HeapIndex.Blob) + MetadataTokens.GetHeapOffset(sig) + 1;
        foreach (var (name, position, value) in new[] { ("OptionalModifier", 2, (byte)0x20), ("WrongMarker", 3, (byte)5), ("NonVoid", 4, (byte)8) })
        {
            var bad = (byte[])image.Clone(); bad[offset + position] = value;
            try { AssemblyDefinition.ReadExtendedCliAssembly(bad); throw new Exception("accepted " + name); }
            catch (InvalidDataException) { }
            File.WriteAllBytes(Path.Combine(output, name + ".dll"), bad);
        }
        var member = md.MemberReferences.Single(h => md.GetString(md.GetMemberReference(h).Name) == "set_Value");
        var constructorSignature = md.MethodDefinitions.Select(md.GetMethodDefinition).Single(m => md.GetString(m.Name) == ".ctor").Signature;
        int memberOffset = pe.PEHeaders.MetadataStartOffset + md.GetTableMetadataOffset(TableIndex.MemberRef) +
            (MetadataTokens.GetRowNumber(member) - 1) * md.GetTableRowSize(TableIndex.MemberRef) + 4;
        var missing = (byte[])image.Clone();
        System.Buffers.Binary.BinaryPrimitives.WriteUInt16LittleEndian(missing.AsSpan(memberOffset), checked((ushort)MetadataTokens.GetHeapOffset(constructorSignature)));
        try { AssemblyDefinition.ReadExtendedCliAssembly(missing); throw new Exception("accepted missing constructed setter modifier"); }
        catch (InvalidDataException) { }
        File.WriteAllBytes(Path.Combine(output, "MissingMemberModifier.dll"), missing);
        Console.WriteLine("PASS init-only property/modreq snapshots, constructed setter calls, exact CLR control and malformed modifiers");
    }
}
