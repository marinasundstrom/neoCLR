using System.Reflection;
using System.Security.Cryptography;
using NeoCLR.Metadata.Experimental.Model;
using AssemblyBuilder = NeoCLR.Metadata.Experimental.Model.AssemblyBuilder;
using AssemblyDefinition = NeoCLR.Metadata.Experimental.Model.AssemblyDefinition;

internal static class ExtendedImportedEnumArrayChecks
{
    internal static void Run(string output)
    {
        Directory.CreateDirectory(output);
        var core = new AssemblyIdentity("System.Runtime", new(1, 0, 0, 0));
        var identity = new AssemblyIdentity("EnumArrayProvider", new(1, 0, 0, 0));
        var provider = new AssemblyBuilder(identity, core);
        provider.AddEnum("Example", "Choice").AddEnumMember("Answer", 42);
        var providerImage = provider.WriteExtendedCliAssembly();
        var app = new AssemblyBuilder(new("EnumArrayConsumer", new(1, 0, 0, 0)), core);
        var choice = app.CreateEnumReference(identity, core, Convert.ToHexString(SHA256.HashData(providerImage)), "Example", "Choice");
        var main = app.AddFunction("Main", new(PrimitiveType.Int32, []));
        var values = main.DeclareLocal(SignatureType.ArrayOf(choice));
        main.LoadConstant(2);
        main.NewArray(choice);
        main.StoreLocal(values);
        main.LoadLocal(values);
        main.LoadConstant(0);
        main.LoadArrayElement(choice);
        main.GetILGenerator().ConvertFromEnum(choice);
        main.LoadConstant(0);
        main.Emit(OpCode.Ceq);
        main.LoadLocal(values);
        main.LoadConstant(1);
        main.LoadConstant(-1);
        main.GetILGenerator().ConvertToEnum(choice);
        main.StoreArrayElement(choice);
        main.LoadLocal(values);
        main.LoadConstant(1);
        main.LoadArrayElement(choice);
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
            method.LoadArrayElement(choice);
            method.GetILGenerator().ConvertFromEnum(choice);
            method.Return();
        }
        var image = app.WriteExtendedCliAssembly();
        if (!AssemblyDefinition.ReadExtendedCliAssembly(image).WriteExtendedCliAssembly().SequenceEqual(image))
            throw new Exception("enum array snapshot changed");
        var loaded = Assembly.Load(providerImage);
        System.Runtime.Loader.AssemblyLoadContext.Default.Resolving += (_, name) => name.Name == "EnumArrayProvider" ? loaded : null;
        var consumer = Assembly.Load(image);
        if ((int)consumer.ManifestModule.GetMethod("Main")!.Invoke(null, null)! != 42)
            throw new Exception("CLR enum array control differs");
        foreach (var (name, error) in new[] { ("Null", typeof(NullReferenceException)), ("Bounds", typeof(IndexOutOfRangeException)) })
        {
            try { consumer.ManifestModule.GetMethod(name)!.Invoke(null, null); throw new Exception("expected " + error.Name); }
            catch (TargetInvocationException e) when (e.InnerException?.GetType() == error) { }
        }
        File.WriteAllBytes(Path.Combine(output, "Provider.dll"), providerImage);
        File.WriteAllBytes(Path.Combine(output, "Consumer.dll"), image);
        Console.WriteLine("PASS imported enum array zero initialization, typed reads/writes and snapshots");
    }
}
