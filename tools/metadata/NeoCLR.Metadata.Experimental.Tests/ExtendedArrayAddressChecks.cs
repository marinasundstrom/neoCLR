using System.Reflection;
using System.Security.Cryptography;
using NeoCLR.Metadata.Experimental.Model;
using AssemblyBuilder = NeoCLR.Metadata.Experimental.Model.AssemblyBuilder;
using AssemblyDefinition = NeoCLR.Metadata.Experimental.Model.AssemblyDefinition;

internal static class ExtendedArrayAddressChecks
{
    internal static void RunRaven(string providerPath, string output)
    {
        var provider = AssemblyDefinition.ReadExtendedCliAssembly(File.ReadAllBytes(providerPath));
        var core = new AssemblyIdentity("System.Runtime", new(1, 0, 0, 0));
        var app = new AssemblyBuilder(new("RavenArrayAddressHarness", new(1, 0, 0, 0)), core);
        var write = app.ImportReference(provider.MainModule.Functions.Single(f => f.Name == "Write"), core);
        var main = app.AddFunction("Main", new(PrimitiveType.Int32, []));
        var array = main.DeclareLocal(SignatureType.ArrayOf(PrimitiveType.Int32));
        main.LoadConstant(1);
        main.NewArray(PrimitiveType.Int32);
        main.StoreLocal(array);
        main.LoadLocal(array);
        main.LoadConstant(0);
        main.Emit(OpCode.Ldelema, PrimitiveType.Int32);
        main.Call(write);
        main.LoadLocal(array);
        main.LoadConstant(0);
        main.LoadArrayElement(PrimitiveType.Int32);
        main.Return();
        app.EntryPoint = main;
        File.WriteAllBytes(output, app.WriteExtendedCliAssembly());
        Console.WriteLine("PASS Raven ref-provider array-address harness emission");
    }

    internal static void Run(string output)
    {
        Directory.CreateDirectory(output);
        var core = new AssemblyIdentity("System.Runtime", new(1, 0, 0, 0));
        var identity = new AssemblyIdentity("ArrayAddressProvider", new(1, 0, 0, 0));
        var provider = new AssemblyBuilder(identity, core);
        provider.AddEnum("Example", "Choice").AddEnumMember("Answer", 42);
        var providerImage = provider.WriteExtendedCliAssembly();
        var app = new AssemblyBuilder(new("ArrayAddressConsumer", new(1, 0, 0, 0)), core);
        var choice = app.CreateEnumReference(identity, core, Convert.ToHexString(SHA256.HashData(providerImage)), "Example", "Choice");
        var set = app.AddFunction("Set", new(PrimitiveType.Void, [SignatureType.ByReference(choice), PrimitiveType.Int32]));
        set.LoadArgument(0);
        set.LoadArgument(1);
        set.GetILGenerator().ConvertToEnum(choice);
        set.StoreObject(choice);
        set.Return();
        var main = app.AddFunction("Main", new(PrimitiveType.Int32, []));
        var values = main.DeclareLocal(SignatureType.ArrayOf(choice));
        main.LoadConstant(2);
        main.NewArray(choice);
        main.StoreLocal(values);
        main.LoadLocal(values);
        main.LoadConstant(0);
        main.Emit(OpCode.Ldelema, choice);
        main.LoadObject(choice);
        main.GetILGenerator().ConvertFromEnum(choice);
        main.LoadConstant(0);
        main.Emit(OpCode.Ceq);
        main.LoadLocal(values);
        main.LoadConstant(1);
        main.Emit(OpCode.Ldelema, choice);
        main.LoadConstant(-1);
        main.Call(set);
        main.LoadLocal(values);
        main.LoadConstant(1);
        main.Emit(OpCode.Ldelema, choice);
        main.LoadObject(choice);
        main.GetILGenerator().ConvertFromEnum(choice);
        main.LoadConstant(-1);
        main.Emit(OpCode.Ceq);
        main.Emit(OpCode.And);
        main.LoadConstant(42);
        main.Emit(OpCode.Mul);
        main.Return();
        foreach (var name in new[] { "Null", "Bounds" })
        {
            var method = app.AddFunction(name, new(PrimitiveType.Int32, []));
            if (name == "Null") method.LoadDefault(SignatureType.ArrayOf(choice));
            else
            {
                method.LoadConstant(0);
                method.NewArray(choice);
            }
            method.LoadConstant(0);
            method.Emit(OpCode.Ldelema, choice);
            method.LoadObject(choice);
            method.GetILGenerator().ConvertFromEnum(choice);
            method.Return();
        }
        var scalar = app.AddFunction("Scalar", new(PrimitiveType.Int32, []));
        var array = scalar.DeclareLocal(SignatureType.ArrayOf(PrimitiveType.Int32));
        scalar.LoadConstant(1);
        scalar.NewArray(PrimitiveType.Int32);
        scalar.StoreLocal(array);
        scalar.LoadLocal(array);
        scalar.LoadConstant(0);
        scalar.Emit(OpCode.Ldelema, PrimitiveType.Int32);
        scalar.LoadConstant(42);
        scalar.StoreObject(PrimitiveType.Int32);
        scalar.LoadLocal(array);
        scalar.LoadConstant(0);
        scalar.LoadArrayElement(PrimitiveType.Int32);
        scalar.Return();
        var image = app.WriteExtendedCliAssembly();
        if (!AssemblyDefinition.ReadExtendedCliAssembly(image).WriteExtendedCliAssembly().SequenceEqual(image))
            throw new Exception("enum array snapshot changed");
        var loaded = Assembly.Load(providerImage);
        System.Runtime.Loader.AssemblyLoadContext.Default.Resolving += (_, name) => name.Name == "ArrayAddressProvider" ? loaded : null;
        var consumer = Assembly.Load(image);
        foreach (var name in new[] { "Main", "Scalar" })
            if ((int)consumer.ManifestModule.GetMethod(name)!.Invoke(null, null)! != 42)
                throw new Exception("CLR array address control differs");
        foreach (var (name, error) in new[] { ("Null", typeof(NullReferenceException)), ("Bounds", typeof(IndexOutOfRangeException)) })
        {
            try { consumer.ManifestModule.GetMethod(name)!.Invoke(null, null); throw new Exception("expected " + error.Name); }
            catch (TargetInvocationException e) when (e.InnerException?.GetType() == error) { }
        }
        File.WriteAllBytes(Path.Combine(output, "Provider.dll"), providerImage);
        File.WriteAllBytes(Path.Combine(output, "Consumer.dll"), image);
        Console.WriteLine("PASS array addresses, ref writes, zero initialization, null/bounds and snapshots");
    }
}
