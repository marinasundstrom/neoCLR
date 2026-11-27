using NeoCLR.Metadata.Experimental.Model;

internal static class AuthoredArrayReferenceChecks
{
    internal static void Run()
    {
        var core = new AssemblyIdentity("Core", new(1, 0, 0, 0));
        var dependency = new AssemblyIdentity("Library", new(1, 0, 0, 0));
        var output = new AssemblyBuilder(new("Consumer", new(1, 0, 0, 0)), core);
        var hash = new string('a', 64);
        var type = SignatureType.ArrayOf(SignatureType.ArrayOf(PrimitiveType.Int32));
        var signature = new MethodSignature(type, [type]);
        var call = output.CreateFunctionReference(dependency, core, hash, "Example.Arrays", "Echo", signature);
        if (!ReferenceEquals(call, output.CreateFunctionReference(dependency, core, hash, "Example.Arrays", "Echo", signature)))
            throw new Exception("jagged reference interning lost");
        var forward = output.AddFunction("Forward", signature);
        forward.LoadArgument(0); forward.Call(call); forward.Return();
        foreach (var image in new[] { output.WriteExtendedCliAssembly(), NeoCLR.Metadata.Experimental.RuntimeAssemblyContainer.WriteBinary(output) })
        {
            var snapshot = AssemblyDefinition.ReadNativeAssembly(image);
            if (!snapshot.MainModule.Functions.Single().TryGetSignature(out var actual) || actual!.ReturnType != type || actual.ParameterTypes[0] != type)
                throw new Exception("jagged authored reference round-trip lost");
        }
        var methodArray = SignatureType.ArrayOf(SignatureType.ArrayOf(SignatureType.MethodParameter(0)));
        _ = output.CreateFunctionReference(dependency, core, hash, "Example.Arrays", "Generic", new MethodSignature(methodArray, [methodArray], ["T"]));
        Reject<ArgumentException>(() => output.CreateFunctionReference(dependency, core, hash, "Example.Arrays", "WrongScope", new MethodSignature(methodArray, [])));
        var foreign = new AssemblyBuilder(new("Foreign", new(1, 0, 0, 0)), core);
        var nominal = foreign.CreateTypeReference(dependency, core, hash, "Example", "Item");
        Reject<ArgumentException>(() => output.CreateFunctionReference(dependency, core, hash, "Example.Arrays", "Foreign",
            new MethodSignature(SignatureType.ArrayOf(SignatureType.ArrayOf(nominal)), [])));
        var owner = output.CreateTypeReference(dependency, core, hash, "Example", "Echoer");
        var methodSignature = new MethodSignature(methodArray, [methodArray], ["T"]);
        var method = output.CreateMethodReference(owner, "Echo", methodSignature, isStatic: true);
        if (!ReferenceEquals(method, output.CreateMethodReference(owner, "Echo", methodSignature, isStatic: true)))
            throw new Exception("jagged method reference interning lost");
        var methodForward = output.AddFunction("ForwardMethod", signature);
        methodForward.LoadArgument(0); methodForward.Call(method.MakeGenericInstance(PrimitiveType.Int32)); methodForward.Return();
        Reject<ArgumentException>(() => output.CreateMethodReference(owner, "WrongScope", new MethodSignature(methodArray, []), isStatic: true));
        Reject<ArgumentException>(() => output.CreateMethodReference(owner, "Foreign", new MethodSignature(SignatureType.ArrayOf(SignatureType.ArrayOf(nominal)), []), isStatic: true));
        _ = output.WriteNativeAssembly();
        var methodImage = output.WriteExtendedCliAssembly();
        if (!AssemblyDefinition.ReadExtendedCliAssembly(methodImage).WriteExtendedCliAssembly().SequenceEqual(methodImage))
            throw new Exception("jagged method signature snapshot lost");
        var holder = output.CreateTypeReference(dependency, core, hash, "Example", "Holder`1", 1);
        var fieldType = SignatureType.ArrayOf(SignatureType.ArrayOf(SignatureType.TypeParameter(0)));
        var field = output.CreateFieldReference(holder, "Values", fieldType, 0);
        if (!ReferenceEquals(field, output.CreateFieldReference(holder, "Values", fieldType, 0)))
            throw new Exception("jagged field reference interning lost");
        var closedField = field.MakeConstructedReference(PrimitiveType.Int32);
        var readField = output.AddFunction("ReadField", new MethodSignature(type, [holder.MakeGenericInstance(PrimitiveType.Int32)]));
        readField.LoadArgument(0); readField.LoadField(closedField); readField.Return();
        Reject<ArgumentException>(() => output.CreateFieldReference(owner, "OutOfScope", fieldType, 0));
        Reject<ArgumentException>(() => output.CreateFieldReference(holder, "MethodScope", methodArray, 1));
        Reject<ArgumentException>(() => output.CreateFieldReference(holder, "Foreign", SignatureType.ArrayOf(SignatureType.ArrayOf(nominal)), 1));
        _ = output.WriteNativeAssembly();
        var fieldImage = output.WriteExtendedCliAssembly();
        if (!AssemblyDefinition.ReadExtendedCliAssembly(fieldImage).WriteExtendedCliAssembly().SequenceEqual(fieldImage))
            throw new Exception("jagged field signature snapshot lost");
        Reject<ArgumentException>(() => SignatureType.ArrayOf(PrimitiveType.Void));
        Console.WriteLine("PASS authored jagged references, interning, native/extended round-trip and nested scope/ownership checks");
    }
    private static void Reject<T>(Action action) where T : Exception
    {
        try { action(); } catch (T) { return; }
        throw new Exception("expected " + typeof(T).Name);
    }
}
