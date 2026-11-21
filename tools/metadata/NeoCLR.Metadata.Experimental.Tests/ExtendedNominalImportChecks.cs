using System.Reflection;
using System.Reflection.Metadata;
using System.Reflection.Metadata.Ecma335;
using System.Reflection.PortableExecutable;
using NeoCLR.Metadata.Experimental.Model;
using AssemblyBuilder = NeoCLR.Metadata.Experimental.Model.AssemblyBuilder;
using AssemblyDefinition = NeoCLR.Metadata.Experimental.Model.AssemblyDefinition;

internal static class ExtendedNominalImportChecks
{
    private sealed class Resolver(AssemblyDefinition library) : IAssemblyResolver
    { public AssemblyDefinition? Resolve(AssemblyIdentity identity) => library.Identity.Equals(identity) ? library : null; }

    internal static void Run(string output)
    {
        var host = typeof(object).Assembly.GetName();
        var core = new AssemblyIdentity(host.Name!, host.Version!);
        var provider = new AssemblyBuilder(new("StaticProvider", new(1, 0, 0, 0)), core);
        foreach (var owner in new[] { provider.AddClass("Example", "Math"), provider.AddValueType("Example", "Other") })
        {
            var sum = owner.AddMethod("Add", new(PrimitiveType.Int32, [PrimitiveType.Int32, PrimitiveType.Int32]));
            sum.LoadArgument(0); sum.LoadArgument(1); sum.Emit(OpCode.Add); sum.Return();
        }
        var libraryBytes = provider.WriteExtendedCliAssembly();
        var library = AssemblyDefinition.ReadExtendedCliAssembly(libraryBytes);
        AssemblyBuilder Consumer(AssemblyDefinition dependency)
        {
            var app = new AssemblyBuilder(new("StaticConsumer", new(1, 0, 0, 0)), core);
            app.AddClass("Example", "Anchor");
            var main = app.AddFunction("ImportMain", new(PrimitiveType.Int32, []));
            foreach (var (name, left, right) in new[] { ("Math", 20, 21), ("Other", 0, 1) })
            {
                var target = dependency.MainModule.Types.Single(t => t.Name == name).Methods.Single(m => m.Name == "Add");
                var imported = app.ImportReference(target, core);
                main.LoadConstant(left); main.LoadConstant(right); main.Call(imported);
            }
            main.Emit(OpCode.Add); main.Return();
            return app;
        }
        var app = Consumer(library);
        var ordinary = Consumer(AssemblyDefinition.ReadAssembly(provider.Write(), expectedExtended: false)).Write();
        var bytes = app.WriteExtendedCliAssembly();
        var snapshot = AssemblyDefinition.ReadExtendedCliAssembly(bytes);
        foreach (var member in snapshot.MainModule.MemberReferences)
        {
            if (member.ParentToken >> 24 != 1 || member.ResolveMethod(new Resolver(library)).Name != "Add")
                throw new Exception("nominal member ownership/resolution lost");
            try { member.ResolveMethod(); throw new Exception("missing resolver accepted"); }
            catch (InvalidDataException) { }
        }
        using (var pe = new PEReader(new MemoryStream(bytes)))
        {
            var md = pe.GetMetadataReader();
            var signature = md.GetMemberReference(md.MemberReferences.First()).Signature;
            int resultOffset = pe.PEHeaders.MetadataStartOffset + md.GetHeapMetadataOffset(HeapIndex.Blob) + MetadataTokens.GetHeapOffset(signature) + 3;
            var invalid = (byte[])bytes.Clone(); invalid[resultOffset] = 2; // Boolean instead of Int32.
            var wrong = AssemblyDefinition.ReadExtendedCliAssembly(invalid).MainModule.MemberReferences.First();
            try { wrong.ResolveMethod(new Resolver(library)); throw new Exception("mismatched return signature accepted"); }
            catch (InvalidDataException) { }
        }
        var loadedLibrary = Assembly.Load(libraryBytes);
        ResolveEventHandler resolve = (_, args) => new AssemblyName(args.Name).Name == "StaticProvider" ? loadedLibrary : null;
        AppDomain.CurrentDomain.AssemblyResolve += resolve;
        try
        {
            foreach (var image in new[] { ordinary, bytes })
                if (!Equals(Assembly.Load(image).ManifestModule.ResolveMethod(0x06000001)!.Invoke(null, null), 42))
                    throw new Exception("ordinary CLI static import comparison differs");
        }
        finally { AppDomain.CurrentDomain.AssemblyResolve -= resolve; }
        File.WriteAllBytes(Path.Combine(output, "StaticProvider.dll"), libraryBytes);
        File.WriteAllBytes(Path.Combine(output, "StaticConsumer.dll"), bytes);
    }
}
