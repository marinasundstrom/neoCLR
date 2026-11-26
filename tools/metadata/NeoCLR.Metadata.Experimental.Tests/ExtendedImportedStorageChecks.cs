using NeoCLR.Metadata.Experimental.Model;
using NeoCLR.Metadata.Experimental.Introspection;

internal static class ExtendedImportedStorageChecks
{
    internal static void Run(string output)
    {
        Directory.CreateDirectory(output);
        var provider = AssemblyDefinition.ReadExtendedCliAssembly(File.ReadAllBytes("tests/fixtures/cli-imported-generics/GenericProvider.dll"));
        var core = new AssemblyIdentity("System.Runtime", new(1, 0, 0, 0));
        var graph = new AssemblyBuilder(new("ImportedStorage", new(1, 0, 0, 0)), core);
        var box = graph.ImportReference(provider.MainModule.Types.Single(t => t.Name == "Box`1"), core).MakeGenericInstance(PrimitiveType.Int32);
        var cell = graph.ImportReference(provider.MainModule.Types.Single(t => t.Name == "Cell`1"), core).MakeGenericInstance(PrimitiveType.Int32);
        var holder = graph.AddClass("Example", "Holder");
        var field = holder.AddField("Item", box, FieldVisibility.Public);
        var constructor = holder.AddConstructor(new MethodSignature(PrimitiveType.Void, [box]));
        constructor.LoadArgument(0);
        constructor.LoadArgument(1);
        constructor.StoreField(field);
        constructor.Return();
        var valueHolder = graph.AddValueType("Example", "ValueHolder");
        valueHolder.AddField("Item", cell, FieldVisibility.Public);
        valueHolder.AddField("Reference", box, FieldVisibility.Public);
        var main = graph.AddFunction("Main", new(PrimitiveType.Int32, []));
        main.LoadDefault(box);
        main.NewObject(constructor);
        main.LoadField(field);
        main.Emit(OpCode.Pop);
        main.LoadConstant(42);
        main.Return();
        var bytes = graph.WriteExtendedCliAssembly();
        var loaded = AssemblyDefinition.ReadExtendedCliAssembly(bytes);
        var context = new MetadataLoadContext([provider, loaded]);
        var fields = context.Resolve(loaded.Identity).GetTypes().SelectMany(t => t.GetFields()).ToArray();
        if (fields.Length != 3 || fields.Any(f => f.FieldType is not ConstructedTypeInfo))
            throw new Exception("imported storage lost constructed field types");
        if (!loaded.WriteExtendedCliAssembly().SequenceEqual(bytes)) throw new Exception("storage snapshot changed");
        File.WriteAllBytes(Path.Combine(output, "ImportedStorage.dll"), bytes);
        Console.WriteLine("PASS imported class/struct field signatures, value-holder layouts and snapshot round-trip");
    }
}
