using System.Reflection;
using System.Reflection.Metadata;
using System.Reflection.Metadata.Ecma335;
using System.Reflection.PortableExecutable;
using NeoCLR.Metadata.Experimental.Model;
using AssemblyBuilder = NeoCLR.Metadata.Experimental.Model.AssemblyBuilder;
using AssemblyDefinition = NeoCLR.Metadata.Experimental.Model.AssemblyDefinition;

internal static class ExtendedGenericCallChecks
{
    internal static void Run(string output)
    {
        Directory.CreateDirectory(output);
        var graph = new AssemblyBuilder(new("GenericCalls", new(1, 0, 0, 0)), new("System.Runtime", new(10, 0, 0, 0)));
        var identity = graph.AddGenericClass("Example", "Identity", ["T"]);
        foreach (var owner in new[] { identity, graph.AddGenericValueType("Example", "Cell", ["T"]) })
        {
            var t = SignatureType.TypeParameter(0);
            var field = owner.AddField("Value", t, FieldVisibility.Public);
            var reference = field.MakeConstructedReference(t);
            var constructor = owner.AddConstructor(new MethodSignature(PrimitiveType.Void, [t]));
            constructor.LoadArgument(0); constructor.LoadArgument(1); constructor.StoreField(reference); constructor.Return();
            var get = owner.IsValueType ? owner.AddInstanceMethod("Get", new(t, [])) : owner.AddVirtualMethod("Get", new(t, []));
            get.LoadArgument(0); get.LoadField(reference); get.Return();
            var replace = owner.AddInstanceMethod("Replace", new(t, [t]));
            replace.LoadArgument(0); replace.LoadArgument(1); replace.StoreField(reference);
            replace.LoadArgument(0);
            if (owner.IsValueType) replace.Call(get.MakeConstructedReference([t]));
            else replace.CallVirtual(get.MakeConstructedReference([t]));
            replace.Return();
            var entry = graph.AddFunction("Example", owner.IsValueType ? "StructMain" : "ClassMain", new(PrimitiveType.Int32, []));
            var local = entry.DeclareLocal(owner.MakeGenericInstance(PrimitiveType.Int32));
            entry.LoadConstant(17); entry.NewObject(constructor.MakeConstructedReference([PrimitiveType.Int32])); entry.StoreLocal(local);
            if (owner.IsValueType) entry.LoadLocalAddress(local); else entry.LoadLocal(local);
            entry.LoadConstant(42); entry.Call(replace.MakeConstructedReference([PrimitiveType.Int32])); entry.Return();
            if (!owner.IsValueType)
            {
                var nil = graph.AddFunction("Example", "NullMain", new(PrimitiveType.Int32, []));
                nil.LoadDefault(owner.MakeGenericInstance(PrimitiveType.Int32));
                nil.CallVirtual(get.MakeConstructedReference([PrimitiveType.Int32])); nil.Return();
            }
        }
        var echo = identity.AddMethod("Echo", new(SignatureType.TypeParameter(0), [SignatureType.TypeParameter(0)]));
        echo.LoadArgument(0); echo.Return();
        var staticMain = graph.AddFunction("Example", "StaticMain", new(PrimitiveType.Int32, []));
        staticMain.LoadConstant(42); staticMain.Call(echo.MakeConstructedReference([PrimitiveType.Int32])); staticMain.Return();
        var formal = identity.AddMethod("Pick", new(PrimitiveType.Int32, [SignatureType.TypeParameter(0)]));
        formal.LoadConstant(17); formal.Return();
        var concrete = identity.AddMethod("Pick", new(PrimitiveType.Int32, [PrimitiveType.Int32]));
        concrete.LoadConstant(25); concrete.Return();
        var overload = graph.AddFunction("Example", "OverloadMain", new(PrimitiveType.Int32, []));
        overload.LoadConstant(0); overload.Call(formal.MakeConstructedReference([PrimitiveType.Int32]));
        overload.LoadConstant(0); overload.Call(concrete.MakeConstructedReference([PrimitiveType.Int32]));
        overload.Emit(OpCode.Add); overload.Return();
        var forward = identity.AddMethod("ForwardPick", new(PrimitiveType.Int32, [SignatureType.TypeParameter(0)]));
        forward.LoadArgument(0); forward.Call(formal.MakeConstructedReference([SignatureType.TypeParameter(0)])); forward.Return();
        var tokenMain = graph.AddFunction("Example", "ForwardMain", new(PrimitiveType.Int32, []));
        tokenMain.LoadConstant(0); tokenMain.Call(forward.MakeConstructedReference([PrimitiveType.Int32]));
        tokenMain.LoadConstant(0); tokenMain.Call(concrete.MakeConstructedReference([PrimitiveType.Int32]));
        tokenMain.Emit(OpCode.Add); tokenMain.Return();
        var image = graph.WriteExtendedCliAssembly();
        var snapshot = AssemblyDefinition.ReadExtendedCliAssembly(image);
        if (!snapshot.WriteExtendedCliAssembly().SequenceEqual(image)) throw new Exception("constructed method snapshot changed");
        var cli = Assembly.Load(image);
        foreach (var name in new[] { "ClassMain", "StructMain", "StaticMain", "OverloadMain", "ForwardMain" })
            if ((int)cli.ManifestModule.GetMethod(name)!.Invoke(null, null)! != 42) throw new Exception("CLR generic call differs: " + name);
        try { cli.ManifestModule.GetMethod("NullMain")!.Invoke(null, null); throw new Exception("CLR null callvirt accepted"); }
        catch (TargetInvocationException ex) when (ex.InnerException is NullReferenceException) { }
        // A bare MethodDef does not carry the generic owner's instantiation.
        // CLR rejects this control; the extended loader must reject it too.
        var uninstantiated = (byte[])image.Clone();
        using (var control = new PEReader(new MemoryStream(image)))
        {
            var metadata = control.GetMetadataReader();
            var target = metadata.MethodDefinitions.First(h => metadata.GetString(metadata.GetMethodDefinition(h).Name) == "Pick" &&
                metadata.GetBlobBytes(metadata.GetMethodDefinition(h).Signature).SequenceEqual(new byte[] { 0, 1, 8, 0x13, 0 }));
            var caller = metadata.MethodDefinitions.Select(metadata.GetMethodDefinition).First(m => metadata.GetString(m.Name) == "ForwardPick");
            int call = Array.IndexOf(control.GetMethodBody(caller.RelativeVirtualAddress).GetILBytes()!, (byte)0x28);
            if (call < 0) throw new Exception("expected forwarding call");
            var controlSection = control.PEHeaders.SectionHeaders.Single(s => caller.RelativeVirtualAddress >= s.VirtualAddress && caller.RelativeVirtualAddress < s.VirtualAddress + s.VirtualSize);
            int controlRaw = controlSection.PointerToRawData + caller.RelativeVirtualAddress - controlSection.VirtualAddress;
            int controlHeader = (image[controlRaw] & 3) == 2 ? 1 : (image[controlRaw + 1] >> 4) * 4;
            System.Buffers.Binary.BinaryPrimitives.WriteInt32LittleEndian(uninstantiated.AsSpan(controlRaw + controlHeader + call + 1), MetadataTokens.GetToken(target));
        }
        try { Assembly.Load(uninstantiated).ManifestModule.GetMethod("ForwardMain")!.Invoke(null, null); throw new Exception("CLR accepted uninstantiated generic owner"); }
        catch (TargetInvocationException ex) when (ex.InnerException is InvalidProgramException) { }
        File.WriteAllBytes(Path.Combine(output, "UninstantiatedOwner.dll"), uninstantiated);
        File.WriteAllBytes(Path.Combine(output, "GenericCalls.dll"), image);
        using var pe = new PEReader(new MemoryStream(image));
        var md = pe.GetMetadataReader();
        var signature = md.GetMemberReference(md.MemberReferences.First(h => md.GetString(md.GetMemberReference(h).Name) == "Echo")).Signature;
        int offset = pe.PEHeaders.MetadataStartOffset + md.GetHeapMetadataOffset(HeapIndex.Blob) + MetadataTokens.GetHeapOffset(signature);
        var bad = (byte[])image.Clone();
        // MethodDef and MemberRef share this canonical signature blob: corrupt the owner scope.
        bad[offset + 4] = 1;
        try { AssemblyDefinition.ReadExtendedCliAssembly(bad); throw new Exception("bad formal scope accepted"); }
        catch (InvalidDataException) { }
        File.WriteAllBytes(Path.Combine(output, "WrongScope.dll"), bad);
        var echoHandle = md.MemberReferences.First(h => md.GetString(md.GetMemberReference(h).Name) == "Echo");
        var getName = md.GetMemberReference(md.MemberReferences.First(h => md.GetString(md.GetMemberReference(h).Name) == "Get")).Name;
        if (md.GetTableRowSize(TableIndex.MemberRef) != 6) throw new Exception("expected small fixture indices");
        int memberOffset = pe.PEHeaders.MetadataStartOffset + md.GetTableMetadataOffset(TableIndex.MemberRef) + (MetadataTokens.GetRowNumber(echoHandle) - 1) * 6;
        var wrongMember = (byte[])image.Clone();
        System.Buffers.Binary.BinaryPrimitives.WriteUInt16LittleEndian(wrongMember.AsSpan(memberOffset + 2), checked((ushort)MetadataTokens.GetHeapOffset(getName)));
        try { AssemblyDefinition.ReadExtendedCliAssembly(wrongMember); throw new Exception("mismatched constructed member accepted"); }
        catch (InvalidDataException) { }
        File.WriteAllBytes(Path.Combine(output, "WrongMember.dll"), wrongMember);
        var main = md.MethodDefinitions.Select(md.GetMethodDefinition).First(m => md.GetString(m.Name) == "ClassMain");
        var code = pe.GetMethodBody(main.RelativeVirtualAddress).GetILBytes()!;
        int construction = Array.IndexOf(code, (byte)0x73);
        if (construction < 0) throw new Exception("expected newobj");
        var section = pe.PEHeaders.SectionHeaders.Single(s => main.RelativeVirtualAddress >= s.VirtualAddress && main.RelativeVirtualAddress < s.VirtualAddress + s.VirtualSize);
        int raw = section.PointerToRawData + main.RelativeVirtualAddress - section.VirtualAddress;
        int header = (image[raw] & 3) == 2 ? 1 : (image[raw + 1] >> 4) * 4;
        var wrongConstructor = (byte[])image.Clone();
        System.Buffers.Binary.BinaryPrimitives.WriteInt32LittleEndian(wrongConstructor.AsSpan(raw + header + construction + 1), MetadataTokens.GetToken(echoHandle));
        File.WriteAllBytes(Path.Combine(output, "WrongConstructor.dll"), wrongConstructor);
        Console.WriteLine("PASS constructed newobj/call/callvirt, open forwarding, exact overload binding, CLR comparison and null receiver");
    }
}
