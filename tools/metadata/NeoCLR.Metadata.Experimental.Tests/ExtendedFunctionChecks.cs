using System.Reflection.Metadata;
using System.Reflection.Metadata.Ecma335;
using System.Reflection.PortableExecutable;
using System.Text.Json;
using NeoCLR.Metadata.Experimental.Model;
using AssemblyDefinition = NeoCLR.Metadata.Experimental.Model.AssemblyDefinition;

internal static class ExtendedFunctionChecks
{
    internal static void CheckDotNet(string consumer, string library)
    {
        System.Runtime.Loader.AssemblyLoadContext.Default.LoadFromAssemblyPath(Path.GetFullPath(library));
        var assembly = System.Reflection.Assembly.Load(File.ReadAllBytes(consumer));
        var methods = assembly.GetTypes().SelectMany(t => t.GetMethods()).ToArray();
        Func<int, int> increment = value => value + 2;
        Func<Func<int, int>, Func<int, int>> nested = value => value;
        var result = (Func<int, int>)methods.Single(m => m.Name == "Forward").Invoke(null, [increment])!;
        var outer = (Func<Func<int, int>, Func<int, int>>)methods.Single(m => m.Name == "ForwardNested").Invoke(null, [nested])!;
        if (!ReferenceEquals(result, increment) || !ReferenceEquals(outer, nested) || result(40) != 42 || outer(increment)(40) != 42)
            throw new Exception("Raven .NET callable behavior");
        Console.WriteLine("PASS Raven .NET simple/nested callable identity and invocation");
    }
    internal static void RunContracts()
    {
        var output = Path.Combine(Path.GetTempPath(), "neoclr-functions-" + Guid.NewGuid().ToString("N"));
        try { Run(output); } finally { if (Directory.Exists(output)) Directory.Delete(output, true); }
    }
    internal static void Run(string output)
    {
        Directory.CreateDirectory(output);
        var graph = new AssemblyBuilder(new("Functions", new(1, 0, 0, 0)), new("System.Runtime", new(10, 0, 0, 0)));
        var shape = SignatureType.Function(new(PrimitiveType.Int32, [PrimitiveType.Int32]));
        var nested = SignatureType.Function(new(shape, [shape]));
        var action = SignatureType.Function(new(PrimitiveType.Void, []));
        foreach (var (name, type) in new[] { ("Echo", shape), ("Nested", nested), ("Action", action) })
        {
            var method = graph.AddFunction("Example.Functions", name, new(type, [type]));
            var local = method.DeclareLocal(type);
            method.GetILGenerator().LoadTypeToken(type); method.Emit(OpCode.Pop);
            method.LoadArgument(0); method.StoreLocal(local); method.LoadLocal(local); method.Return();
        }
        var image = graph.WriteExtendedCliAssembly();
        var snapshot = AssemblyDefinition.ReadExtendedCliAssembly(image);
        if (!snapshot.WriteExtendedCliAssembly().SequenceEqual(image)) throw new Exception("snapshot bytes changed");
        if (snapshot.MainModule.TypeSpecifications.Count != 3) throw new Exception("function TypeSpec rows missing");
        var context = new NeoCLR.Metadata.Experimental.Introspection.MetadataLoadContext([snapshot]);
        foreach (var method in snapshot.MainModule.Functions)
        {
            if (!method.TryGetSignature(out var sig) || sig!.ReturnType.FunctionSignature is null || sig.ParameterTypes[0] != sig.ReturnType)
                throw new Exception("function signature identity lost");
        }
        foreach (var method in context.Resolve(snapshot.Identity).GetModules().SelectMany(m => m.GetFunctions()))
            if (method.ReturnType is not NeoCLR.Metadata.Experimental.Introspection.FunctionTypeInfo f ||
                !ReferenceEquals(method.ReturnType, method.GetParameters()[0].ParameterType) ||
                f.NoResult != (method.Name == "Action")) throw new Exception("function introspection identity/no-result");
        using var pe = new PEReader(new MemoryStream(image));
        var md = pe.GetMetadataReader();
        var spec = md.GetTypeSpecification(MetadataTokens.TypeSpecificationHandle(1));
        int heap = pe.PEHeaders.MetadataStartOffset + md.GetHeapMetadataOffset(HeapIndex.Blob);
        int blob = heap + MetadataTokens.GetHeapOffset(spec.Signature);
        // This first scalar shape is a short blob with a one-byte length prefix.
        if (image[blob] != 5) throw new Exception("fixture signature length");
        int feature = image.AsSpan().IndexOf("NXMD"u8) + 8;
        foreach (var (offset, value) in new[] { (blob + 2, (byte)0x10), (blob + 3, (byte)17), (blob + 5, (byte)1), (feature, (byte)(image[feature] & ~32)) })
        {
            var malformed = (byte[])image.Clone(); malformed[offset] = value;
            try { AssemblyDefinition.ReadExtendedCliAssembly(malformed); throw new Exception("invalid function signature accepted"); }
            catch (System.IO.InvalidDataException) { }
        }
        File.WriteAllBytes(Path.Combine(output, "Functions.dll"), image);
        File.WriteAllText(Path.Combine(output, "report.json"), JsonSerializer.Serialize(new { Blob = blob, Feature = feature }) + "\n");
        // Ordinary CLI transports callable values as Func/Action; structural ldtoken
        // has no equivalent token identity there, so exclude those inspection probes.
        foreach (var target in graph.Functions) { target.ClearBody(); target.LoadArgument(0); target.Return(); }
        var facade = graph.AddClass("Example", "Functions");
        foreach (var target in graph.Functions)
        {
            var method = facade.AddMethod(target.Name, target.Signature);
            method.LoadArgument(0); method.Call(target); method.Return();
        }
        File.WriteAllBytes(Path.Combine(output, "DotNet.dll"), graph.Write());
        Console.WriteLine("PASS function signatures, nested/no-result shapes, TypeSpec, snapshots and malformed contracts");
    }
}
