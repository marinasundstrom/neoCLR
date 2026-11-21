using System.Reflection;
using System.Reflection.Metadata;
using System.Reflection.PortableExecutable;
using System.Text.Json;
using NeoCLR.Metadata.Experimental.Model;
using AssemblyDefinition = NeoCLR.Metadata.Experimental.Model.AssemblyDefinition;
using AssemblyBuilder = NeoCLR.Metadata.Experimental.Model.AssemblyBuilder;

internal static class ExtendedBoundMethodChecks
{
    internal static void Run(string output)
    {
        Directory.CreateDirectory(output);
        var host = typeof(object).Assembly.GetName();
        var graph = new AssemblyBuilder(new("BoundMethods", new(1, 0, 0, 0)), new(host.Name!, host.Version!));
        var t = SignatureType.MethodParameter(0);
        var echo = graph.AddFunction("Echo", new(t, [t], ["T"]));
        echo.LoadArgument(0); echo.Return();
        var box = graph.AddGenericClass("Example", "Box", ["T"]);
        var field = box.AddField("Value", SignatureType.TypeParameter(0));
        var ctor = box.AddConstructor(new MethodSignature(PrimitiveType.Void, [SignatureType.TypeParameter(0)]));
        var il = ctor.GetILGenerator();
        il.LoadArgument(0); il.LoadArgument(1); il.StoreField(field); il.Return();
        var read = box.AddInstanceMethod("Read", new(SignatureType.TypeParameter(0), []));
        il = read.GetILGenerator(); il.LoadArgument(0); il.LoadField(field); il.Return();
        var shape = SignatureType.Function(new(PrimitiveType.Int32, [PrimitiveType.Int32]));
        var generic = graph.AddFunction("Generic", new(PrimitiveType.Int32, []));
        il = generic.GetILGenerator();
        il.BindFunction(shape, echo.MakeGenericInstance(PrimitiveType.Int32));
        il.LoadConstant(42); il.InvokeFunction(shape); il.Return();
        var noArgs = SignatureType.Function(new(PrimitiveType.Int32, []));
        var instance = graph.AddFunction("Instance", new(PrimitiveType.Int32, []));
        il = instance.GetILGenerator();
        il.LoadConstant(42); il.NewObject(ctor.MakeConstructedReference([PrimitiveType.Int32]));
        il.BindFunction(noArgs, read.MakeConstructedReference([PrimitiveType.Int32]));
        il.InvokeFunction(noArgs); il.Return();
        var contract = graph.AddInterface("Example", "Reader");
        var contractRead = contract.AddInterfaceMethod("Read", new(PrimitiveType.Int32, []));
        var reader = graph.AddClass("Example", "ReaderImpl");
        reader.AddInterfaceImplementation(contract);
        var readerCtor = reader.AddConstructor(Array.Empty<PrimitiveType>());
        readerCtor.Return();
        var readerRead = reader.AddInstanceMethod("Read", new(PrimitiveType.Int32, []));
        readerRead.LoadConstant(42); readerRead.Return();
        var interfaceMain = graph.AddFunction("Interface", new(PrimitiveType.Int32, []));
        il = interfaceMain.GetILGenerator();
        il.NewObject(readerCtor); il.CastReference(contract); il.BindFunction(noArgs, contractRead);
        il.InvokeFunction(noArgs); il.Return();
        var virtualRead = reader.AddVirtualMethod("VirtualRead", new(PrimitiveType.Int32, []));
        virtualRead.LoadConstant(42); virtualRead.Return();
        var virtualMain = graph.AddFunction("Virtual", new(PrimitiveType.Int32, []));
        il = virtualMain.GetILGenerator();
        il.LoadConstant(0); il.Emit(OpCode.Pop); // Space for branch-entry mutations.
        il.NewObject(readerCtor); il.BindFunction(noArgs, virtualRead); il.InvokeFunction(noArgs); il.Return();
        var nullMain = graph.AddFunction("NullBinding", new(PrimitiveType.Int32, []));
        nullMain.LoadDefault(contract);
        nullMain.BindFunction(noArgs, contractRead); nullMain.Emit(OpCode.Pop);
        nullMain.LoadConstant(42); nullMain.Return();
        var image = graph.WriteExtendedCliAssembly();
        if (!AssemblyDefinition.ReadExtendedCliAssembly(image).WriteExtendedCliAssembly().SequenceEqual(image))
            throw new Exception("bound method snapshot changed");
        var clr = Assembly.Load(graph.Write());
        foreach (var name in new[] { "Generic", "Instance", "Interface", "Virtual" })
            if ((int)clr.ManifestModule.GetMethod(name)!.Invoke(null, null)! != 42)
                throw new Exception("CLR binding control differs");
        try
        {
            clr.ManifestModule.GetMethod("NullBinding")!.Invoke(null, null);
            throw new Exception("null ldvirtftn receiver accepted");
        }
        catch (TargetInvocationException error) when (error.InnerException is NullReferenceException) { }
        File.WriteAllBytes(Path.Combine(output, "BoundMethods.dll"), image);
        using var pe = new PEReader(new MemoryStream(image));
        var md = pe.GetMetadataReader();
        var method = md.GetMethodDefinition(md.MethodDefinitions.Single(h => md.GetString(md.GetMethodDefinition(h).Name) == "Virtual"));
        var section = pe.PEHeaders.SectionHeaders.Single(s => method.RelativeVirtualAddress >= s.VirtualAddress && method.RelativeVirtualAddress < s.VirtualAddress + s.VirtualSize);
        var header = section.PointerToRawData + method.RelativeVirtualAddress - section.VirtualAddress;
        var code = header + ((image[header] & 3) == 2 ? 1 : (image[header + 1] >> 4) * 4);
        var bytes = pe.GetMethodBody(method.RelativeVirtualAddress).GetILBytes()!;
        var bind = code + bytes.AsSpan().IndexOf(new byte[] { 0x25, 0xfe, 7 });
        if (bind < code) throw new Exception("missing ldvirtftn binding");
        File.WriteAllText(Path.Combine(output, "report.json"), JsonSerializer.Serialize(new { Code = code, Bind = bind }) + "\n");
        Console.WriteLine("PASS generic/static/instance/virtual bindings, snapshot, CLR dispatch and null controls");
    }
}
