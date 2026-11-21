using NeoCLR.Metadata.Experimental;
using NeoCLR.Metadata.Experimental.Model;
using NeoCLR.Metadata.Experimental.Introspection;

foreach (var grapheme in new[] { false, true })
{
    var owner = new AssemblyBuilder(new(grapheme ? "GraphemeDependency" : "ValueDependency", new(1, 0, 0, 0)), new("System.Runtime", new(10, 0, 0, 0)));
    var value = owner.AddValueType(grapheme ? "System" : "Example", grapheme ? "Character" : "Payload");
    if (grapheme) value.SetNativeGrapheme();
    else value.AddField("Number", PrimitiveType.Int32, FieldVisibility.Public);
    var snapshot = AssemblyDefinition.ReadNativeAssembly(RuntimeAssemblyContainer.WriteBinary(owner));
    var definition = snapshot.MainModule.Types.Single();
    var consumer = new AssemblyBuilder(new(grapheme ? "GraphemeConsumer" : "ValueConsumer", new(1, 0, 0, 0)), owner.CoreLibrary);
    var imported = consumer.ImportReference(definition, owner.CoreLibrary);
    if (grapheme) consumer.SetNativeGrapheme(imported);
    var forward = consumer.AddFunction("Forward", new(imported, [imported]));
    forward.LoadArgument(0); forward.Return();
    var native = AssemblyDefinition.ReadNativeAssembly(RuntimeAssemblyContainer.WriteBinary(consumer));
    var context = new MetadataLoadContext([snapshot, native]);
    var resolved = context.Resolve(native.Identity).GetModules().SelectMany(m => m.GetFunctions()).Single().ReturnType;
    var expected = context.Resolve(snapshot.Identity).GetTypes().Single();
    if (!ReferenceEquals(resolved, expected)) throw new Exception("native imported identity changed");
    Console.WriteLine($"{definition.Namespace}.{definition.Name}: native identity roundtrip succeeds; value={definition.IsValueType}; grapheme={definition.NativeGrapheme}");
    try
    {
        consumer.WriteExtendedCliAssembly();
        Console.WriteLine("Extended emission succeeds; revisit the recorded migration gap.");
    }
    catch (InvalidDataException error)
    {
        Console.WriteLine("Extended emission gap: " + error.Message);
    }
}
