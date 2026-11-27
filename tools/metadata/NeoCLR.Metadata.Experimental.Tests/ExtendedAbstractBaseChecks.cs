using System.Reflection;
using System.Runtime.Loader;
using NeoCLR.Metadata.Experimental.Model;
using AssemblyBuilder = NeoCLR.Metadata.Experimental.Model.AssemblyBuilder;
using AssemblyDefinition = NeoCLR.Metadata.Experimental.Model.AssemblyDefinition;

internal static class ExtendedAbstractBaseChecks
{
    internal static void Run(string output, bool generic = false)
    {
        var core = new AssemblyIdentity("System.Runtime", new(1, 0, 0, 0));
        var provider = new AssemblyBuilder(new("AbstractBaseProvider", new(1, 0, 0, 0)), core);
        var valueType = generic ? SignatureType.TypeParameter(0) : (SignatureType)PrimitiveType.Int32;
        var parent = generic ? provider.AddGenericClass("Example", "Base", ["T"]) : provider.AddClass("Example", "Base");
        parent.SetAbstractClass();
        parent.AddConstructor([]).Return();
        parent.AddAbstractMethod("Read", new(valueType, []));
        var library = provider.WriteExtendedCliAssembly();
        var source = AssemblyDefinition.ReadExtendedCliAssembly(library);
        var app = new AssemblyBuilder(new("AbstractBaseConsumer", new(1, 0, 0, 0)), core);
        var imported = app.ImportReference(source.MainModule.Types.Single(), core);
        var read = app.ImportReference(source.MainModule.Methods.Single(m => m.Name == "Read"), core);
        var authoredRead = app.CreateMethodReference(imported, "Read", new(valueType, []), isVirtual: true, isAbstract: true);
        if (authoredRead.IsInterfaceMethod || !authoredRead.RequiresVirtualDispatch)
            throw new Exception("symbol-authored abstract slot category differs");
        if (read.IsInterfaceMethod) throw new Exception("abstract class method misclassified as interface method");
        var ctor = app.ImportReference(source.MainModule.Methods.Single(m => m.Name == ".ctor"), core);
        app.CompleteClassBaseReference(imported, [read], 0);
        var derived = generic
            ? app.AddClass("Example", "Derived", imported.MakeGenericInstance(PrimitiveType.Int32))
            : app.AddClass("Example", "Derived", imported);
        var derivedCtor = derived.AddConstructor([]);
        derivedCtor.LoadArgument(0);
        if (generic) derivedCtor.Call(ctor.MakeConstructedReference([PrimitiveType.Int32]));
        else derivedCtor.Call(ctor);
        derivedCtor.Return();
        var implementation = derived.AddOverride("Read", new(PrimitiveType.Int32, []));
        implementation.LoadConstant(42); implementation.Return();
        var main = app.AddFunction("Main", new(PrimitiveType.Int32, []));
        main.NewObject(derivedCtor);
        if (generic) main.CallVirtual(read.MakeConstructedReference([PrimitiveType.Int32]));
        else main.CallVirtual(read);
        main.Return();
        var nullCall = app.AddFunction("Null", new(PrimitiveType.Int32, []));
        nullCall.GetILGenerator().LoadDefault(generic ? imported.MakeGenericInstance(PrimitiveType.Int32) : imported);
        if (generic) nullCall.CallVirtual(read.MakeConstructedReference([PrimitiveType.Int32]));
        else nullCall.CallVirtual(read);
        nullCall.Return();
        try
        {
            if (generic) main.Call(read.MakeConstructedReference([PrimitiveType.Int32]));
            else main.Call(read);
            throw new Exception("direct abstract call admitted");
        }
        catch (ArgumentException) { }
        if (generic) app.EntryPoint = main;
        var image = app.WriteExtendedCliAssembly();
        foreach (var bytes in new[] { library, image })
            if (!AssemblyDefinition.ReadExtendedCliAssembly(bytes).WriteExtendedCliAssembly().SequenceEqual(bytes))
                throw new Exception("abstract base snapshot differs");
        var context = new AssemblyLoadContext("extended-abstract-base", true);
        try
        {
            context.LoadFromStream(new MemoryStream(library));
            var loaded = context.LoadFromStream(new MemoryStream(image));
            if ((int)loaded.ManifestModule.GetMethod("Main")!.Invoke(null, null)! != 42)
                throw new Exception("CLR abstract dispatch differs");
            try { loaded.ManifestModule.GetMethod("Null")!.Invoke(null, null); throw new Exception("CLR null call succeeded"); }
            catch (TargetInvocationException e) when (e.InnerException is NullReferenceException) { }
        }
        finally { context.Unload(); }
        Directory.CreateDirectory(output);
        File.WriteAllBytes(Path.Combine(output, "Provider.dll"), library);
        File.WriteAllBytes(Path.Combine(output, "Consumer.dll"), image);
        if (generic)
        {
            app.EntryPoint = nullCall;
            File.WriteAllBytes(Path.Combine(output, "Null.dll"), app.WriteExtendedCliAssembly());
        }
        Console.WriteLine("PASS imported abstract dispatch, null receiver, direct-call rejection and snapshots");
    }
}
