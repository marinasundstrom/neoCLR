using System.Reflection.Metadata;
using System.Reflection.Metadata.Ecma335;
using System.Reflection.PortableExecutable;
using System.Text.Json;
using NeoCLR.Metadata.Experimental.Model;
using AssemblyDefinition = NeoCLR.Metadata.Experimental.Model.AssemblyDefinition;

internal static class ExtendedCallbackChecks
{
    internal static void CheckDotNet(string consumer, string library)
    {
        System.Runtime.Loader.AssemblyLoadContext.Default.LoadFromAssemblyPath(Path.GetFullPath(library));
        var assembly = System.Reflection.Assembly.Load(File.ReadAllBytes(consumer));
        var methods = assembly.GetTypes().SelectMany(t => t.GetMethods()).ToArray();
        foreach (var name in new[] { "Run", "RunNested" })
            if (!Equals(methods.Single(m => m.Name == name).Invoke(null, null), 42))
                throw new Exception("Raven callback result: " + name);
        Console.WriteLine("PASS Raven .NET local/imported binding and nested invocation");
    }
    internal static void RunContracts()
    {
        var output = Path.Combine(Path.GetTempPath(), "neoclr-callbacks-" + Guid.NewGuid().ToString("N"));
        try { Run(output); } finally { if (Directory.Exists(output)) Directory.Delete(output, true); }
    }
    internal static void Run(string output)
    {
        Directory.CreateDirectory(output);
        var graph = new AssemblyBuilder(new("CallbackContracts", new(1, 0, 0, 0)), new("System.Runtime", new(10, 0, 0, 0)));
        var shape = SignatureType.Function(new(PrimitiveType.Int32, [PrimitiveType.Int32]));
        var action = SignatureType.Function(new(PrimitiveType.Void, []));
        var increment = graph.AddFunction("Example", "Increment", new(PrimitiveType.Int32, [PrimitiveType.Int32]));
        increment.LoadArgument(0); increment.LoadConstant(2); increment.Add(); increment.Return();
        var wrong = graph.AddFunction("Example", "Wrong", new(PrimitiveType.Int32, []));
        wrong.LoadConstant(1); wrong.Return();
        var noResult = graph.AddFunction("Example", "NoResult", new(PrimitiveType.Void, []));
        noResult.Return();
        var run = graph.AddFunction("Example", "Run", new(PrimitiveType.Int32, []));
        var local = run.DeclareLocal(shape);
        run.LoadConstant(0); run.Emit(OpCode.Pop); // reserved mutation space for branch-entry rejection
        run.BindFunction(action, noResult); run.InvokeFunction(action);
        run.BindFunction(shape, increment); run.StoreLocal(local); run.LoadLocal(local); run.LoadConstant(40); run.InvokeFunction(shape); run.Return();
        var image = graph.WriteExtendedCliAssembly();
        var snapshot = AssemblyDefinition.ReadExtendedCliAssembly(image);
        if (!snapshot.WriteExtendedCliAssembly().SequenceEqual(image)) throw new Exception("callback snapshot changed");
        var members = snapshot.MainModule.MemberReferences;
        if (members.Count != 4 || members.Any(m => m.ParentToken >> 24 != 0x1b)) throw new Exception("callback MemberRef ownership");
        foreach (var member in members)
        {
            try { member.ResolveMethod(); throw new Exception("runtime callable member resolved as MethodDef"); }
            catch (InvalidDataException) { }
        }
        using var pe = new PEReader(new MemoryStream(image));
        var md = pe.GetMetadataReader();
        var method = md.GetMethodDefinition(MetadataTokens.MethodDefinitionHandle(4));
        var section = pe.PEHeaders.SectionHeaders.Single(s => method.RelativeVirtualAddress >= s.VirtualAddress && method.RelativeVirtualAddress < s.VirtualAddress + s.VirtualSize);
        var header = section.PointerToRawData + method.RelativeVirtualAddress - section.VirtualAddress;
        var code = header + ((image[header] & 3) == 2 ? 1 : (image[header + 1] >> 4) * 4);
        var il = pe.GetMethodBody(method.RelativeVirtualAddress).GetILBytes()!;
        var bind = code + il.AsSpan().IndexOf(new byte[] { 0x14, 0xfe, 6 });
        var invoke = bind + 12;
        if (image[invoke] != 0x6f) throw new Exception("expected callvirt encoding");
        var ctor = md.GetMemberReference(MetadataTokens.MemberReferenceHandle(1));
        var signature = pe.PEHeaders.MetadataStartOffset + md.GetHeapMetadataOffset(HeapIndex.Blob) + MetadataTokens.GetHeapOffset(ctor.Signature);
        var invokeMember = md.GetMemberReference(MetadataTokens.MemberReferenceHandle(2));
        var invokeSignature = pe.PEHeaders.MetadataStartOffset + md.GetHeapMetadataOffset(HeapIndex.Blob) + MetadataTokens.GetHeapOffset(invokeMember.Signature);
        foreach (var (position, value) in new[] { (signature + 1, (byte)0), (invokeSignature + 3, (byte)8) })
        {
            var malformed = (byte[])image.Clone(); malformed[position] = value;
            try { AssemblyDefinition.ReadExtendedCliAssembly(malformed); throw new Exception("bad callable signature accepted"); }
            catch (InvalidDataException) { }
        }
        if ((image[header] & 3) != 3) throw new Exception("expected fat header for maxstack mutation");
        File.WriteAllBytes(Path.Combine(output, "Contracts.dll"), image);
        File.WriteAllText(Path.Combine(output, "report.json"), JsonSerializer.Serialize(new { Code = code, Bind = bind, Invoke = invoke, Signature = signature, MaxStack = header + 2, InvokeSignature = invokeSignature }) + "\n");
        var facade = graph.AddClass("Example", "Callbacks");
        var entry = facade.AddMethod("Run", new(PrimitiveType.Int32, []));
        entry.Call(run); entry.Return();
        var ordinary = System.Reflection.Assembly.Load(graph.Write());
        if (!Equals(ordinary.GetTypes().SelectMany(t => t.GetMethods()).Single(m => m.Name == "Run").Invoke(null, null), 42)) throw new Exception("ordinary CLI callback behavior");
        Console.WriteLine("PASS callback authoring, TypeSpec MemberRefs, no-result invocation, snapshot and ordinary CLI execution");
    }
}
