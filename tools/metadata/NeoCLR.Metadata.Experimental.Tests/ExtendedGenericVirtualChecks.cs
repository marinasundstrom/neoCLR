using System.Reflection;
using System.Reflection.Metadata;
using System.Reflection.Metadata.Ecma335;
using System.Reflection.PortableExecutable;
using NeoCLR.Metadata.Experimental.Model;
using AssemblyBuilder = NeoCLR.Metadata.Experimental.Model.AssemblyBuilder;
using AssemblyDefinition = NeoCLR.Metadata.Experimental.Model.AssemblyDefinition;

internal static class ExtendedGenericVirtualChecks
{
    internal static void Run(string output)
    {
        Directory.CreateDirectory(output);
        var host = typeof(object).Assembly.GetName();
        var graph = new AssemblyBuilder(new("GenericVirtual", new(1, 0, 0, 0)), new(host.Name!, host.Version!));
        var contract = graph.AddInterface("Example", "Echo");
        var state = SignatureType.MethodParameter(0);
        var signature = new MethodSignature(state, [state], ["T"]);
        var apply = contract.AddInterfaceMethod("Apply", signature);
        var owner = graph.AddClass("Example", "Identity");
        owner.AddInterfaceImplementation(contract);
        var constructor = owner.AddConstructor([]); constructor.Return();
        var body = owner.AddInstanceMethod("Apply", signature);
        body.LoadArgument(1); body.Return();
        var forward = graph.AddFunction("Forward", new(state, [contract, state], ["T"]));
        forward.LoadArgument(0); forward.LoadArgument(1);
        forward.Emit(OpCode.Callvirt, apply.MakeGenericInstance(state)); forward.Return();
        var main = graph.AddFunction("Main", new(PrimitiveType.Int32, []));
        main.NewObject(constructor); main.LoadConstant(42);
        main.Call(forward.MakeGenericInstance(PrimitiveType.Int32)); main.Return();
        var direct = graph.AddFunction("Direct", new(PrimitiveType.Int32, []));
        direct.NewObject(constructor); direct.LoadConstant(42);
        direct.Emit(OpCode.Callvirt, apply.MakeGenericInstance(PrimitiveType.Int32)); direct.Return();
        var nullReceiver = graph.AddFunction("Null", new(PrimitiveType.Int32, []));
        nullReceiver.LoadDefault(contract); nullReceiver.LoadConstant(42);
        nullReceiver.Emit(OpCode.Callvirt, apply.MakeGenericInstance(PrimitiveType.Int32)); nullReceiver.Return();
        var image = graph.WriteExtendedCliAssembly();
        if (!AssemblyDefinition.ReadExtendedCliAssembly(image).WriteExtendedCliAssembly().SequenceEqual(image))
            throw new Exception("generic virtual snapshot changed");
        using var pe = new PEReader(new MemoryStream(image));
        var md = pe.GetMetadataReader();
        var row = md.MethodDefinitions.Single(h => md.GetString(md.GetMethodDefinition(h).Name) == "Forward");
        var code = pe.GetMethodBody(md.GetMethodDefinition(row).RelativeVirtualAddress).GetILBytes()!;
        int call = Array.IndexOf(code, (byte)0x6f);
        if (call < 0 || BitConverter.ToUInt32(code, call + 1) >> 24 != 0x2b)
            throw new Exception("generic virtual call must use callvirt MethodSpec");
        var openSpec = md.GetMethodSpecification(MetadataTokens.MethodSpecificationHandle((int)(BitConverter.ToUInt32(code, call + 1) & 0xffffff)));
        if (!md.GetBlobBytes(openSpec.Signature).SequenceEqual(new byte[] { 0x0a, 1, 0x1e, 0 }))
            throw new Exception("forwarded instantiation must preserve caller MVAR");
        var clr = Assembly.Load(image);
        foreach (var name in new[] { "Main", "Direct" })
            if (!Equals(clr.ManifestModule.GetMethod(name)!.Invoke(null, null), 42)) throw new Exception("CLR dispatch differs");
        try { clr.ManifestModule.GetMethod("Null")!.Invoke(null, null); throw new Exception("null receiver accepted"); }
        catch (TargetInvocationException e) when (e.InnerException is NullReferenceException) { }
        File.WriteAllBytes(Path.Combine(output, "GenericVirtual.dll"), image);
        var directRow = md.GetMethodDefinition(md.MethodDefinitions.Single(h => md.GetString(md.GetMethodDefinition(h).Name) == "Direct"));
        var directBody = pe.GetMethodBody(directRow.RelativeVirtualAddress);
        var directCode = directBody.GetILBytes()!;
        int directCall = Array.IndexOf(directCode, (byte)0x6f);
        var staticSpec = Enumerable.Range(1, md.GetTableRowCount(TableIndex.MethodSpec))
            .Select(MetadataTokens.MethodSpecificationHandle).Single(h => md.GetMethodSpecification(h).Method == row);
        var section = pe.PEHeaders.SectionHeaders.Single(s => directRow.RelativeVirtualAddress >= s.VirtualAddress && directRow.RelativeVirtualAddress < s.VirtualAddress + s.VirtualSize);
        int bodyOffset = section.PointerToRawData + directRow.RelativeVirtualAddress - section.VirtualAddress;
        int header = (image[bodyOffset] & 3) == 2 ? 1 : (image[bodyOffset + 1] >> 4) * 4;
        var invalid = image.ToArray();
        BitConverter.GetBytes(MetadataTokens.GetToken(staticSpec)).CopyTo(invalid, bodyOffset + header + directCall + 1);
        File.WriteAllBytes(Path.Combine(output, "StaticCallvirt.dll"), invalid);
        Console.WriteLine("PASS callvirt MethodSpec, open forwarding, snapshot and CLR dispatch/null controls");
    }
}
