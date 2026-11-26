using System.Reflection.Metadata;
using System.Reflection.PortableExecutable;
using NeoCLR.Metadata.Experimental.Model;
using AssemblyDefinition = NeoCLR.Metadata.Experimental.Model.AssemblyDefinition;

internal static class ExtendedOwnedStringChecks
{
    internal static void Run(string output)
    {
        Directory.CreateDirectory(output);
        var identity = new AssemblyIdentity("OwnedStrings", new(1, 0, 0, 0));
        var graph = new AssemblyBuilder(identity, identity);
        var root = graph.AddNativeObjectRoot();
        root.AddConstructor([], MethodVisibility.Protected).Return();
        var text = root.AddNativeObjectSlot("ToString", new(PrimitiveType.String, []));
        text.Emit(OpCode.Ldstr, "root");
        text.Return();
        var equals = root.AddNativeObjectSlot("Equals", new(PrimitiveType.Boolean, [root]));
        equals.Emit(OpCode.Ldc_Bool, false);
        equals.Return();
        var hash = root.AddNativeObjectSlot("GetHashCode", new(PrimitiveType.Int32, []));
        hash.LoadConstant(7);
        hash.Return();
        var textType = graph.AddClass("System", "String", root);
        textType.SetNativePrimitive(PrimitiveType.String);
        var marker = graph.AddClass("System.Runtime.CompilerServices", "NullableAttribute", root);
        foreach (SignatureType parameter in new SignatureType[] { PrimitiveType.Byte, SignatureType.ArrayOf(PrimitiveType.Byte) })
        {
            var markerCtor = marker.AddConstructor(new MethodSignature(PrimitiveType.Void, [parameter]));
            markerCtor.LoadArgument(0);
            markerCtor.GetILGenerator().Call(root.Methods.Single(m => m.IsConstructor));
            markerCtor.Return();
        }
        var paramsMarker = graph.AddClass("System", "ParamArrayAttribute", root);
        var paramsCtor = paramsMarker.AddConstructor([]);
        paramsCtor.LoadArgument(0);
        paramsCtor.GetILGenerator().Call(root.Methods.Single(m => m.IsConstructor));
        paramsCtor.Return();
        var paramsFunction = graph.AddFunction("Count", new MethodSignature(PrimitiveType.Int32, [SignatureType.ArrayOf(PrimitiveType.Int32)]));
        paramsFunction.SetParameterArray(0);
        paramsFunction.LoadConstant(42);
        paramsFunction.Return();
        var cast = graph.AddFunction("Cast", new(PrimitiveType.String, [root]));
        cast.SetNullableAnnotation(0, new([2], true));
        cast.SetNullableAnnotation(-1, new([2], false));
        cast.LoadArgument(0);
        cast.Emit(OpCode.Castclass, PrimitiveType.String);
        cast.Return();
        var test = graph.AddFunction("Test", new(PrimitiveType.String, [root]));
        test.LoadArgument(0);
        test.Emit(OpCode.Isinst, PrimitiveType.String);
        test.Return();
        var item = graph.AddClass("Example", "Item", root);
        var ctor = item.AddConstructor([]);
        ctor.LoadArgument(0);
        ctor.GetILGenerator().Call(root.Methods.Single(m => m.IsConstructor));
        ctor.Return();
        foreach (var name in new[] { "RootValue", "Null", "NoMatch", "Mismatch" })
        {
            var main = graph.AddFunction(name, new(PrimitiveType.Int32, []));
            var il = main.GetILGenerator();
            if (name == "RootValue")
            {
                main.Emit(OpCode.Ldstr, "value");
                main.Emit(OpCode.Castclass, root);
            }
            else if (name == "Null") main.LoadDefault(root);
            else main.NewObject(ctor);
            if (name == "RootValue")
            {
                main.Call(test);
                main.Emit(OpCode.Castclass, root);
            }
            main.Call(name == "NoMatch" ? test : cast);
            il.IsNull();
            var failed = il.DefineLabel();
            il.Emit(name == "RootValue" ? OpCode.Brtrue : OpCode.Brfalse, failed);
            il.LoadConstant(42);
            il.Return();
            il.MarkLabel(failed);
            il.LoadConstant(0);
            il.Return();
        }
        var image = graph.WriteExtendedCliAssembly();
        var loaded = AssemblyDefinition.ReadExtendedCliAssembly(image);
        var loadedCast = loaded.MainModule.Functions.Single(m => m.Name == "Cast");
        if (!loadedCast.NullableAnnotations[0].IsUniform || loadedCast.NullableAnnotations[-1].IsUniform ||
            loadedCast.NullableAnnotations.Values.Any(a => !a.Flags.SequenceEqual(new byte[] { 2 })) ||
            loaded.MainModule.Functions.Single(m => m.Name == "Count").ParameterArrayIndex != 0)
            throw new Exception("owned parameter markers lost");
        if (!loaded.WriteExtendedCliAssembly().SequenceEqual(image)) throw new Exception("snapshot changed");
        using var pe = new PEReader(new MemoryStream(image));
        if (pe.GetMetadataReader().AssemblyReferences.Count != 0)
            throw new Exception("owned String cast acquired external scope");
        File.WriteAllBytes(Path.Combine(output, "OwnedStrings.dll"), image);
        Console.WriteLine("PASS owned String cast/test tokens and exact snapshot without AssemblyRefs");
    }
}
