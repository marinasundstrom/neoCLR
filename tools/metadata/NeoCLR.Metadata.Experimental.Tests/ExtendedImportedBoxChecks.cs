using NeoCLR.Metadata.Experimental.Model;

internal static class ExtendedImportedBoxChecks
{
    internal static void Run(string output)
    {
        Directory.CreateDirectory(output);
        var providerBytes = File.ReadAllBytes("tests/fixtures/cli-nominal-extended/ValueBoxes.dll");
        var provider = AssemblyDefinition.ReadExtendedCliAssembly(providerBytes);
        var coreName = typeof(object).Assembly.GetName();
        var core = new AssemblyIdentity(coreName.Name!, coreName.Version!);
        var app = new AssemblyBuilder(new("ImportedBoxes", new(1, 0, 0, 0)), core);
        var value = app.ImportReference(provider.MainModule.Types.Single(), core);
        var forward = app.AddFunction("Forward", new(value, [value]));
        var copy = forward.DeclareLocal(value);
        forward.LoadArgument(0); forward.StoreLocal(copy);
        forward.LoadLocalAddress(copy); forward.Emit(OpCode.Ldarga, 0);
        forward.Emit(OpCode.Ldobj, value); forward.Emit(OpCode.Stobj, value);
        forward.LoadLocal(copy); forward.Emit(OpCode.Box, value);
        forward.Emit(OpCode.Isinst, value); forward.Emit(OpCode.UnboxAny, value); forward.Return();
        var probe = app.AddFunction("ImportedProbe", new(app.CoreObjectType, [app.CoreObjectType]));
        probe.LoadArgument(0); probe.Emit(OpCode.Isinst, value); probe.Return();
        var image = app.WriteExtendedCliAssembly();
        var loaded = System.Reflection.Assembly.Load(providerBytes);
        ResolveEventHandler resolve = (_, args) => new System.Reflection.AssemblyName(args.Name).FullName == loaded.FullName ? loaded : null;
        AppDomain.CurrentDomain.AssemblyResolve += resolve;
        try
        {
            var consumer = System.Reflection.Assembly.Load(image);
            var payload = Activator.CreateInstance(loaded.GetType("Example.Payload")!, new object[] { 42 });
            var returned = consumer.ManifestModule.GetMethod("Forward")!.Invoke(null, new[] { payload });
            if (!Equals(returned!.GetType().GetField("Number")!.GetValue(returned), 42)) throw new Exception("imported box roundtrip differs");
            var method = consumer.ManifestModule.GetMethod("ImportedProbe")!;
            if (!ReferenceEquals(payload, method.Invoke(null, new[] { payload })) ||
                method.Invoke(null, new object?[] { null }) is not null ||
                method.Invoke(null, new object[] { new object() }) is not null)
                throw new Exception("imported isinst identity/null/mismatch differs");
        }
        finally { AppDomain.CurrentDomain.AssemblyResolve -= resolve; }
        File.WriteAllBytes(Path.Combine(output, "ImportedBoxes.dll"), image);
        Console.WriteLine("Imported value box/isinst/unbox.any and .NET identity/null/mismatch checks passed.");
    }
}
