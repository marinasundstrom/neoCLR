using System.Reflection.Metadata;
using System.Reflection.Metadata.Ecma335;
using System.Reflection.PortableExecutable;
using NeoCLR.Metadata.Experimental.Model;
using AssemblyDefinition = NeoCLR.Metadata.Experimental.Model.AssemblyDefinition;

internal static class ExtendedImportedSignatureChecks
{
    private sealed class Resolver(AssemblyDefinition assembly) : IAssemblyResolver
    {
        public AssemblyDefinition? Resolve(AssemblyIdentity identity) => assembly.Identity.Equals(identity) ? assembly : null;
    }

    internal static void Run(string output)
    {
        Directory.CreateDirectory(output);
        var provider = AssemblyDefinition.ReadExtendedCliAssembly(File.ReadAllBytes("tests/fixtures/cli-nominal-extended/ValueBoxes.dll"));
        var host = typeof(object).Assembly.GetName();
        var core = new AssemblyIdentity(host.Name!, host.Version!);
        var app = new AssemblyBuilder(new("ValueForward", new(1, 0, 0, 0)), core);
        var imported = app.ImportReference(provider.MainModule.Types.Single(t => t.Name == "Payload"), core);
        var forward = app.AddFunction("Forward", new(imported, [imported]));
        forward.LoadArgument(0); forward.Return();
        var bytes = app.WriteExtendedCliAssembly();
        var snapshot = AssemblyDefinition.ReadExtendedCliAssembly(bytes);
        var method = snapshot.MainModule.Methods.Single();
        if (!method.TryGetSignature(out var signature)) throw new Exception("missing imported signature");
        var reference = signature!.ReturnType.ReferencedType!;
        if (!ReferenceEquals(reference.Resolve(new Resolver(provider)), provider.MainModule.Types.Single()))
            throw new Exception("imported signature lost provider identity");
        var wrong = new AssemblyBuilder(provider.Identity, core);
        wrong.AddClass("Example", "Payload");
        var wrongSnapshot = AssemblyDefinition.ReadExtendedCliAssembly(wrong.WriteExtendedCliAssembly());
        try { reference.Resolve(new Resolver(wrongSnapshot)); throw new Exception("category mismatch accepted"); }
        catch (InvalidDataException) { }
        using var pe = new PEReader(new MemoryStream(bytes));
        var md = pe.GetMetadataReader();
        var raw = md.GetBlobBytes(md.GetMethodDefinition(md.MethodDefinitions.Single()).Signature);
        if (!raw.SequenceEqual(new byte[] { 0, 1, 0x11, 5, 0x11, 5 })) throw new Exception("expected ordinary scoped VALUETYPE signature");
        int offset = pe.PEHeaders.MetadataStartOffset + md.GetHeapMetadataOffset(HeapIndex.Blob) +
            MetadataTokens.GetHeapOffset(md.GetMethodDefinition(md.MethodDefinitions.Single()).Signature) + 1;
        var inconsistent = (byte[])bytes.Clone();
        inconsistent[offset + 4] = 0x12;
        try { AssemblyDefinition.ReadExtendedCliAssembly(inconsistent); throw new Exception("conflicting signature tags accepted"); }
        catch (InvalidDataException) { }
        var classApp = new AssemblyBuilder(new("ClassForward", new(1, 0, 0, 0)), core);
        var classReference = classApp.ImportReference(wrongSnapshot.MainModule.Types.Single(), core);
        var classForward = classApp.AddFunction("Forward", new(classReference, [classReference]));
        classForward.LoadArgument(0); classForward.Return();
        var classSnapshot = AssemblyDefinition.ReadExtendedCliAssembly(classApp.WriteExtendedCliAssembly());
        if (!classSnapshot.MainModule.Methods.Single().TryGetSignature(out var classSignature) ||
            classSignature!.ReturnType.ReferencedType!.Resolve(new Resolver(wrongSnapshot)).IsValueType)
            throw new Exception("reference-class import lost its category");
        if (!snapshot.WriteExtendedCliAssembly().SequenceEqual(bytes)) throw new Exception("extended snapshot changed bytes");
        var loadedProvider = System.Reflection.Assembly.Load(File.ReadAllBytes("tests/fixtures/cli-nominal-extended/ValueBoxes.dll"));
        ResolveEventHandler resolve = (_, args) => new System.Reflection.AssemblyName(args.Name).FullName == loadedProvider.FullName ? loadedProvider : null;
        AppDomain.CurrentDomain.AssemblyResolve += resolve;
        try
        {
            var payload = Activator.CreateInstance(loadedProvider.GetType("Example.Payload")!, new object[] { 42 });
            var returned = System.Reflection.Assembly.Load(bytes).ManifestModule.GetMethod("Forward")!.Invoke(null, new[] { payload });
            if (!Equals(returned!.GetType().GetField("Number")!.GetValue(returned), 42))
                throw new Exception("ordinary .NET imported struct forwarding differs");
        }
        finally { AppDomain.CurrentDomain.AssemblyResolve -= resolve; }
        File.WriteAllBytes(Path.Combine(output, "AuthoredValueForward.dll"), bytes);
        Console.WriteLine("Imported nominal signature authoring, scope, resolution and category checks passed.");
    }
}
