using System.Reflection.Metadata;
using System.Reflection.Metadata.Ecma335;
using System.Reflection.PortableExecutable;
using System.Runtime.Loader;
using NeoCLR.Metadata.Experimental.Model;
using AssemblyDefinition = NeoCLR.Metadata.Experimental.Model.AssemblyDefinition;

internal static class ExtendedStaticInterfaceHelperChecks
{
    internal static void Run(string output, bool generic = false, bool property = false)
    {
        var core = new AssemblyIdentity("System.Runtime", new(1, 0, 0, 0));
        var provider = new AssemblyBuilder(new("InterfaceHelperProvider", new(1, 0, 0, 0)), core);
        var t = generic ? SignatureType.TypeParameter(0) : (SignatureType)PrimitiveType.Int32;
        var contract = generic ? provider.AddGenericInterface("Example", "Reader", ["T"]) : provider.AddInterface("Example", "Reader");
        contract.AddInterfaceMethod("Read", new(PrimitiveType.Int32, []));
        var helperName = property ? "get_Answer" : "Answer";
        var helper = contract.AddMethod(helperName, new(t, generic ? [t] : []));
        if (generic) helper.LoadArgument(0);
        else helper.LoadConstant(42);
        helper.Return();
        if (property) contract.AddProperty("Answer", PrimitiveType.Int32, helper);
        var implementation = provider.AddClass("Example", "ReaderImplementation");
        if (generic) implementation.AddInterfaceImplementation(contract.MakeGenericInstance(PrimitiveType.Int32));
        else implementation.AddInterfaceImplementation(contract);
        var read = implementation.AddInstanceMethod("Read", new(PrimitiveType.Int32, []));
        read.LoadConstant(7);
        read.Return();
        if (generic)
        {
            var native = NeoCLR.Metadata.Experimental.RuntimeAssemblyContainer.WriteBinary(provider.WriteNativeAssembly(), core);
            var nativeSource = AssemblyDefinition.ReadNativeAssembly(native);
            if (nativeSource.MainModule.Methods.Single(m => m.Name == helperName).IsStatic != true)
                throw new Exception("native helper lost static identity");
        }
        var library = provider.WriteExtendedCliAssembly();
        var source = AssemblyDefinition.ReadExtendedCliAssembly(library);
        var app = new AssemblyBuilder(new("InterfaceHelperConsumer", new(1, 0, 0, 0)), core);
        var reference = app.ImportReference(source.MainModule.Methods.Single(m => m.Name == helperName), core);
        if (!reference.IsStatic || reference.RequiresVirtualDispatch)
            throw new Exception("static helper acquired virtual dispatch");
        var main = app.AddFunction("Main", new(PrimitiveType.Int32, []));
        if (generic)
        {
            main.LoadConstant(42);
            main.Call(reference.MakeConstructedReference([PrimitiveType.Int32]));
        }
        else main.Call(reference);
        main.Return();
        app.EntryPoint = main;
        var image = app.WriteExtendedCliAssembly();
        foreach (var bytes in new[] { library, image })
            if (!AssemblyDefinition.ReadExtendedCliAssembly(bytes).WriteExtendedCliAssembly().SequenceEqual(bytes))
                throw new Exception("static helper snapshot differs");
        var context = new AssemblyLoadContext("extended-static-helper", true);
        try
        {
            var loadedProvider = context.LoadFromStream(new MemoryStream(library));
            if (property && (int)loadedProvider.GetType("Example.Reader")!.GetProperty("Answer")!.GetValue(null)! != 42)
                throw new Exception("CLR static property differs");
            var loaded = context.LoadFromStream(new MemoryStream(image));
            if ((int)loaded.EntryPoint!.Invoke(null, null)! != 42)
                throw new Exception("CLR static helper result differs");
        }
        finally { context.Unload(); }
        using var pe = new PEReader(new MemoryStream(library));
        var md = pe.GetMetadataReader();
        var row = md.MethodDefinitions.Single(h => md.GetString(md.GetMethodDefinition(h).Name) == helperName);
        var invalid = library.ToArray();
        int flags = pe.PEHeaders.MetadataStartOffset + md.GetTableMetadataOffset(TableIndex.MethodDef)
            + (MetadataTokens.GetRowNumber(row) - 1) * md.GetTableRowSize(TableIndex.MethodDef) + 6;
        invalid[flags] &= 0xef; // Instance interface bodies remain outside the native contract.
        try { AssemblyDefinition.ReadExtendedCliAssembly(invalid); throw new Exception("instance helper admitted"); }
        catch (InvalidDataException) { }
        Directory.CreateDirectory(output);
        File.WriteAllBytes(Path.Combine(output, "Provider.dll"), library);
        File.WriteAllBytes(Path.Combine(output, "Consumer.dll"), image);
        File.WriteAllBytes(Path.Combine(output, "InvalidProvider.dll"), invalid);
        Console.WriteLine("PASS static interface helper import, CLR execution, snapshots and instance-body rejection");
    }
}
