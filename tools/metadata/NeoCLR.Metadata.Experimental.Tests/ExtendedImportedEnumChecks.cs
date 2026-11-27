using System.Security.Cryptography;
using NeoCLR.Metadata.Experimental.Model;
using AssemblyDefinition = NeoCLR.Metadata.Experimental.Model.AssemblyDefinition;

internal static class ExtendedImportedEnumChecks
{
    internal static void Run(string output)
    {
        Directory.CreateDirectory(output);
        var core = new AssemblyIdentity("System.Runtime", new(1, 0, 0, 0));
        var identity = new AssemblyIdentity("EnumProvider", new(1, 0, 0, 0));
        var provider = new AssemblyBuilder(identity, core);
        var choice = provider.AddEnum("Example", "Choice");
        choice.AddEnumMember("Answer", 42);
        var echo = provider.AddClass("Example", "Operations").AddMethod("Echo", new(choice, [choice]));
        echo.LoadArgument(0);
        echo.Return();
        var providerImage = provider.WriteExtendedCliAssembly();
        var app = new AssemblyBuilder(new("EnumConsumer", new(1, 0, 0, 0)), core);
        var hash = Convert.ToHexString(SHA256.HashData(providerImage));
        var imported = app.CreateEnumReference(identity, core, hash, "Example", "Choice");
        var call = app.CreateMethodReference(app.CreateTypeReference(identity, core, hash, "Example", "Operations"), "Echo", new(imported, [imported]), isStatic: true);
        var roundtrip = app.AddFunction("RoundTrip", new(PrimitiveType.Int32, [PrimitiveType.Int32]));
        var local = roundtrip.DeclareLocal(imported);
        roundtrip.LoadArgument(0);
        roundtrip.GetILGenerator().ConvertToEnum(imported);
        roundtrip.StoreLocal(local);
        roundtrip.LoadLocal(local);
        roundtrip.Call(call);
        roundtrip.GetILGenerator().ConvertFromEnum(imported);
        roundtrip.Return();
        var main = app.AddFunction("Main", new(PrimitiveType.Int32, []));
        main.LoadConstant(1);
        foreach (int value in new[] { int.MinValue, -1, 0, 42, 99, int.MaxValue })
        {
            main.LoadConstant(value);
            main.Call(roundtrip);
            main.LoadConstant(value);
            main.Emit(OpCode.Ceq);
            main.Emit(OpCode.And);
        }
        main.LoadConstant(42);
        main.Emit(OpCode.Mul);
        main.Return();
        var consumerImage = app.WriteExtendedCliAssembly();
        foreach (var image in new[] { providerImage, consumerImage })
            if (!AssemblyDefinition.ReadExtendedCliAssembly(image).WriteExtendedCliAssembly().SequenceEqual(image))
                throw new Exception("imported enum snapshot changed");
        var loaded = System.Reflection.Assembly.Load(providerImage);
        System.Runtime.Loader.AssemblyLoadContext.Default.Resolving += (_, name) => name.Name == "EnumProvider" ? loaded : null;
        var consumer = System.Reflection.Assembly.Load(consumerImage);
        if ((int)consumer.ManifestModule.GetMethod("Main")!.Invoke(null, null)! != 42)
            throw new Exception("CLR imported enum boundaries differ");
        File.WriteAllBytes(Path.Combine(output, "Provider.dll"), providerImage);
        File.WriteAllBytes(Path.Combine(output, "Consumer.dll"), consumerImage);
        var wrong = new AssemblyBuilder(identity, core);
        var record = wrong.AddValueType("Example", "Choice");
        record.AddField("Value", PrimitiveType.Int32);
        var wrongEcho = wrong.AddClass("Example", "Operations").AddMethod("Echo", new(record, [record]));
        wrongEcho.LoadArgument(0);
        wrongEcho.Return();
        File.WriteAllBytes(Path.Combine(output, "WrongCategory.dll"), wrong.WriteExtendedCliAssembly());
        var decoy = new AssemblyBuilder(new("EnumDecoy", new(1, 0, 0, 0)), core);
        decoy.AddEnum("Example", "Choice").AddEnumMember("Answer", 42);
        File.WriteAllBytes(Path.Combine(output, "Decoy.dll"), decoy.WriteExtendedCliAssembly());
        Console.WriteLine("PASS imported enum snapshots and CLR storage/call/boundary controls");
    }
}
