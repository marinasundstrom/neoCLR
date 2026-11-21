using System.Reflection;
using System.Reflection.Metadata;
using System.Reflection.Metadata.Ecma335;
using System.Reflection.PortableExecutable;
using NeoCLR.Metadata.Experimental.Model;
using AssemblyBuilder = NeoCLR.Metadata.Experimental.Model.AssemblyBuilder;
using AssemblyDefinition = NeoCLR.Metadata.Experimental.Model.AssemblyDefinition;

internal static class ExtendedValueBindingChecks
{
    internal static void Run(string output)
    {
        Directory.CreateDirectory(output);
        var graph = new AssemblyBuilder(new("ValueBinding", new(1, 0, 0, 0)), new("System.Runtime", new(10, 0, 0, 0)));
        var value = graph.AddValueType("System.Runtime", "Value"); value.SetNativePrimitive(PrimitiveType.Value);
        var holder = graph.AddClass("Example", "Holder");
        var field = holder.AddField("Stored", value, FieldVisibility.Public, isReadOnly: true);
        var ctor = holder.AddConstructor(new MethodSignature(PrimitiveType.Void, [value]));
        ctor.LoadArgument(0); ctor.LoadArgument(1); ctor.StoreField(field); ctor.Return();
        var echo = graph.AddFunction("Echo", new(value, [value]));
        echo.LoadArgument(0); echo.NewObject(ctor); echo.LoadField(field); echo.Return();
        var main = graph.AddFunction("Main", new(PrimitiveType.Int32, []));
        main.LoadDefault(value); main.Call(echo); main.Emit(OpCode.Pop); main.LoadConstant(42); main.Return();
        var image = graph.WriteExtendedCliAssembly();
        var snapshot = AssemblyDefinition.ReadExtendedCliAssembly(image);
        if (snapshot.MainModule.Types.Single(t => t.Name == "Value").NativePrimitive != PrimitiveType.Value || !snapshot.WriteExtendedCliAssembly().SequenceEqual(image))
            throw new Exception("Value binding lost");
        using var pe = new PEReader(new MemoryStream(image));
        var md = pe.GetMetadataReader();
        if (!md.GetBlobBytes(md.GetFieldDefinition(md.FieldDefinitions.Single()).Signature).SequenceEqual(new byte[] { 6, 0x11, 8 }))
            throw new Exception("Value field must use ordinary VALUETYPE token");
        if ((int)Assembly.Load(image).ManifestModule.GetMethod("Main")!.Invoke(null, null)! != 42)
            throw new Exception("CLR nominal default control differs");
        File.WriteAllBytes(Path.Combine(output, "ValueBinding.dll"), image);
        // The sole primitive binding is the final eight bytes of #Nex.
        int marker = -1;
        for (int i = 0; i + 8 <= image.Length; i++)
            if (image.AsSpan(i, 8).SequenceEqual(new byte[] { 2, 0, 0, 2, 0x81, 0, 0, 0 })) { marker = i; break; }
        if (marker < 0) throw new Exception("missing Value binding record");
        foreach (var (name, offset, replacement) in new[] { ("WrongKind", 4, (byte)0x80), ("WrongFlags", 5, (byte)2) })
        {
            var bad = (byte[])image.Clone(); bad[marker + offset] = replacement;
            try { AssemblyDefinition.ReadExtendedCliAssembly(bad); throw new Exception("accepted " + name); }
            catch (InvalidDataException) { }
            File.WriteAllBytes(Path.Combine(output, name + ".dll"), bad);
        }
        var missing = new AssemblyBuilder(new("Missing", new(1, 0, 0, 0)), graph.CoreLibrary);
        var unbound = missing.AddValueType("System.Runtime", "Value");
        var identity = missing.AddFunction("Echo", new(unbound, [unbound])); identity.LoadArgument(0); identity.Return();
        try { missing.WriteExtendedCliAssembly(); throw new Exception("Value accepted without explicit binding"); }
        catch (InvalidDataException) { }
        Console.WriteLine("PASS Value binding, nominal signatures/defaults, snapshot, CLR default control and invalid bindings");
    }
}
