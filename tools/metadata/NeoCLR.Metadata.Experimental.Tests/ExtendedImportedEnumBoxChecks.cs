using System.Reflection;
using System.Security.Cryptography;
using NeoCLR.Metadata.Experimental.Model;
using AssemblyBuilder = NeoCLR.Metadata.Experimental.Model.AssemblyBuilder;
using AssemblyDefinition = NeoCLR.Metadata.Experimental.Model.AssemblyDefinition;

internal static class ExtendedImportedEnumBoxChecks
{
    internal static void Run(string output)
    {
        Directory.CreateDirectory(output);
        var core = new AssemblyIdentity("System.Runtime", new(1, 0, 0, 0));
        var identity = new AssemblyIdentity("EnumBoxProvider", new(1, 0, 0, 0));
        var provider = new AssemblyBuilder(identity, core);
        provider.AddEnum("Example", "Choice").AddEnumMember("Answer", 42);
        provider.AddEnum("Example", "Other").AddEnumMember("Answer", 42);
        var providerImage = provider.WriteExtendedCliAssembly();
        var app = new AssemblyBuilder(new("EnumBoxConsumer", new(1, 0, 0, 0)), core);
        var hash = Convert.ToHexString(SHA256.HashData(providerImage));
        var choice = app.CreateEnumReference(identity, core, hash, "Example", "Choice");
        var other = app.CreateEnumReference(identity, core, hash, "Example", "Other");
        var main = app.AddFunction("Main", new(PrimitiveType.Int32, []));
        main.LoadConstant(42);
        main.GetILGenerator().ConvertToEnum(choice);
        main.Emit(OpCode.Box, choice);
        main.Emit(OpCode.Isinst, choice);
        main.Emit(OpCode.UnboxAny, choice);
        main.GetILGenerator().ConvertFromEnum(choice);
        main.Return();
        var checks = app.AddFunction("TypeTests", new(PrimitiveType.Int32, []));
        var box = checks.DeclareLocal(app.CoreObjectType);
        checks.LoadConstant(-1);
        checks.GetILGenerator().ConvertToEnum(choice);
        checks.Emit(OpCode.Box, choice);
        checks.StoreLocal(box);
        checks.LoadLocal(box);
        checks.Emit(OpCode.Isinst, choice);
        checks.LoadLocal(box);
        checks.Emit(OpCode.Ceq);
        checks.LoadLocal(box);
        checks.Emit(OpCode.Isinst, other);
        checks.LoadDefault(app.CoreObjectType);
        checks.Emit(OpCode.Ceq);
        checks.Emit(OpCode.And);
        checks.LoadDefault(app.CoreObjectType);
        checks.Emit(OpCode.Isinst, choice);
        checks.LoadDefault(app.CoreObjectType);
        checks.Emit(OpCode.Ceq);
        checks.Emit(OpCode.And);
        checks.LoadConstant(42);
        checks.Emit(OpCode.Mul);
        checks.Return();
        foreach (var name in new[] { "Null", "Mismatch", "OtherUnbox" })
        {
            var method = app.AddFunction(name, new(PrimitiveType.Int32, []));
            if (name == "Null") method.LoadDefault(app.CoreObjectType);
            else if (name == "Mismatch") method.Emit(OpCode.Ldstr, "not an enum");
            else
            {
                method.LoadConstant(42);
                method.GetILGenerator().ConvertToEnum(other);
                method.Emit(OpCode.Box, other);
            }
            method.Emit(OpCode.UnboxAny, choice);
            method.GetILGenerator().ConvertFromEnum(choice);
            method.Return();
        }
        var image = app.WriteExtendedCliAssembly();
        if (!AssemblyDefinition.ReadExtendedCliAssembly(image).WriteExtendedCliAssembly().SequenceEqual(image))
            throw new Exception("imported enum boxing snapshot changed");
        var loaded = Assembly.Load(providerImage);
        System.Runtime.Loader.AssemblyLoadContext.Default.Resolving += (_, name) => name.Name == "EnumBoxProvider" ? loaded : null;
        var consumer = Assembly.Load(image);
        foreach (var name in new[] { "Main", "TypeTests" })
            if ((int)consumer.ManifestModule.GetMethod(name)!.Invoke(null, null)! != 42)
                throw new Exception("CLR imported enum boxing differs");
        foreach (var (name, error) in new[] { ("Null", typeof(NullReferenceException)), ("Mismatch", typeof(InvalidCastException)) })
        {
            try { consumer.ManifestModule.GetMethod(name)!.Invoke(null, null); throw new Exception("expected " + error.Name); }
            catch (TargetInvocationException e) when (e.InnerException?.GetType() == error) { }
        }
        // CLR permits equivalent enum underlying storage here; neoCLR currently
        // preserves its stricter nominal unboxing contract. Keep the difference explicit.
        if ((int)consumer.ManifestModule.GetMethod("OtherUnbox")!.Invoke(null, null)! != 42)
            throw new Exception("CLR cross-enum unbox control differs");
        Console.WriteLine("CLR cross-enum unbox result: 42 (neoCLR expects InvalidCast)");
        File.WriteAllBytes(Path.Combine(output, "Provider.dll"), providerImage);
        File.WriteAllBytes(Path.Combine(output, "Consumer.dll"), image);
        Console.WriteLine("PASS imported enum boxes, type tests, null/mismatch controls and snapshots");
    }
}
