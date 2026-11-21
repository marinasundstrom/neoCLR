using System.Reflection;
using NeoCLR.Metadata.Experimental.Model;
using AssemblyBuilder = NeoCLR.Metadata.Experimental.Model.AssemblyBuilder;
using AssemblyDefinition = NeoCLR.Metadata.Experimental.Model.AssemblyDefinition;

internal static class ExtendedNestedGenericChecks
{
    internal static void Run(string output)
    {
        Directory.CreateDirectory(output);
        var core = typeof(object).Assembly.GetName();
        var graph = new AssemblyBuilder(new("NestedGenerics", new(1, 0, 0, 0)), new(core.Name!, core.Version!));
        var owner = graph.AddGenericClass("Example", "Owner", ["T"]);
        var t = SignatureType.TypeParameter(0);
        var value = owner.AddField("Value", t, FieldVisibility.Private);
        var ctor = owner.AddConstructor(new MethodSignature(PrimitiveType.Void, [t]));
        ctor.LoadArgument(0);
        ctor.LoadArgument(1);
        ctor.StoreField(value);
        ctor.Return();
        var frame = owner.AddNestedGenericClass("Frame", ["T", "U"]);
        var read = frame.AddMethod("Read", new(t, [owner.MakeGenericInstance(t)]));
        read.LoadArgument(0);
        read.LoadField(value.MakeConstructedReference(t));
        read.Return();
        frame.AddField("Other", SignatureType.TypeParameter(1), FieldVisibility.Public);
        frame.AddNestedGenericValueType("Deep", ["T", "U", "V"]);
        var main = graph.AddFunction("Main", new(PrimitiveType.Int32, []));
        main.LoadConstant(42);
        main.NewObject(ctor.MakeConstructedReference([PrimitiveType.Int32]));
        main.Call(read.MakeConstructedReference([PrimitiveType.Int32, PrimitiveType.String]));
        main.Return();
        var plain = owner.AddNestedClass("Plain");
        try
        {
            plain.AddField("Invalid", t, FieldVisibility.Public);
            throw new Exception("implicit outer scope accepted");
        }
        catch (ArgumentException)
        {
        }
        // Same leaf name/arity under a different enclosing arity remains distinct.
        var otherOwner = graph.AddGenericClass("Example", "Owner", ["T", "U"]);
        var otherFrame = otherOwner.AddNestedGenericClass("Frame", ["T", "U"]);
        var otherRead = otherFrame.AddMethod("Read", new(PrimitiveType.Int32, []));
        otherRead.LoadConstant(42);
        otherRead.Return();
        var otherMain = graph.AddFunction("OtherMain", new(PrimitiveType.Int32, []));
        otherMain.Call(otherRead.MakeConstructedReference([PrimitiveType.Int32, PrimitiveType.String]));
        otherMain.Return();
        var image = graph.WriteExtendedCliAssembly();
        var snapshot = AssemblyDefinition.ReadExtendedCliAssembly(image);
        var loadedOwner = snapshot.MainModule.Types.Single(t => t.Name == "Owner`1");
        var loadedFrame = loadedOwner.NestedTypes.Single(t => t.Name == "Frame`2");
        if (loadedFrame.GenericArity != 2 || loadedFrame.NestedTypes.Single().GenericArity != 3 || !ReferenceEquals(loadedFrame.DeclaringType, loadedOwner))
            throw new Exception("nested generic scope/ownership lost");
        if (!snapshot.WriteExtendedCliAssembly().SequenceEqual(image)) throw new Exception("nested generic snapshot changed");
        var cli = Assembly.Load(image);
        foreach (var entry in new[] { "Main", "OtherMain" })
            if ((int)cli.ManifestModule.GetMethod(entry)!.Invoke(null, null)! != 42) throw new Exception("CLR nested generic control differs");
        File.WriteAllBytes(Path.Combine(output, "NestedGenerics.dll"), image);
        Console.WriteLine("PASS nested generic scopes, private outer-field access, identity, exact snapshot and CLR controls");
    }
}
