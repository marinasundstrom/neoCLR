using NeoCLR.Metadata.Experimental;
using NeoCLR.Metadata.Experimental.Model;

internal static class AuthoredMethodBoundChecks
{
    internal static void Run()
    {
        CheckConstructedInterface();
        Check(false);
        Check(true);
        Console.WriteLine("PASS authored nominal method/function bounds: interning, copied input, conformance and malformed contracts");
    }

    private static void CheckConstructedInterface()
    {
        var core = new AssemblyIdentity("Core", new Version(1, 0, 0, 0));
        var dependency = new AssemblyIdentity("Calendar", new Version(1, 0, 0, 0));
        var app = new AssemblyBuilder(new("Reader", new Version(1, 0, 0, 0)), core);
        var hash = new string('b', 64);
        var parser = app.CreateInterfaceReference(dependency, core, hash, "Example", "Parser`1", 1);
        app.CompleteInterfaceReference(parser);
        var date = app.CreateValueTypeReference(dependency, core, hash, "Example", "Date");
        app.AddInterfaceConversion(date, parser.MakeGenericInstance(PrimitiveType.Int32));

        var value = SignatureType.MethodParameter(0);
        var error = SignatureType.MethodParameter(1);
        var reader = app.AddFunction("Read", new MethodSignature(value, [value], ["T", "E"]));
        reader.AddConstructedInterfaceConstraint(0, parser.MakeGenericInstance(error));
        reader.GetILGenerator().LoadArgument(0);
        reader.GetILGenerator().Return();

        _ = reader.MakeGenericInstance(date, PrimitiveType.Int32);
        Reject<ArgumentException>(() => reader.MakeGenericInstance(date, PrimitiveType.String));
        var closed = app.AddFunction("ReadInt", new MethodSignature(value, [value], ["T"]));
        closed.AddConstructedInterfaceConstraint(0, parser.MakeGenericInstance(PrimitiveType.Int32));
        closed.GetILGenerator().LoadArgument(0);
        closed.GetILGenerator().Return();
        _ = closed.MakeGenericInstance(date);
        var baseClass = app.CreateTypeReference(dependency, core, hash, "Example", "Base");
        var derivedClass = app.CreateTypeReference(dependency, core, hash, "Example", "Derived");
        app.AddInterfaceConversion(baseClass, parser.MakeGenericInstance(PrimitiveType.Int32));
        app.DeclareClassBase(derivedClass, baseClass);
        _ = closed.MakeGenericInstance(derivedClass);
        Reject<ArgumentException>(() => reader.MakeGenericInstance(derivedClass, PrimitiveType.String));
        var other = app.CreateValueTypeReference(dependency, core, hash, "Example", "Other");
        app.AddInterfaceConversion(other, parser.MakeGenericInstance(PrimitiveType.String));
        Reject<ArgumentException>(() => closed.MakeGenericInstance(other));

        var outcome = app.AddGenericInterface("Example", "Outcome", ["Residual", "Output"]);
        var attempt = app.AddClass("Example", "Attempt");
        attempt.AddInterfaceImplementation(outcome.MakeGenericInstance(PrimitiveType.String, PrimitiveType.Int32));
        var extractor = app.AddFunction("Extract", new MethodSignature(value, [value], ["T", "Residual", "Output"]));
        extractor.AddConstructedInterfaceConstraint(0, outcome.MakeGenericInstance(error, SignatureType.MethodParameter(2)));
        extractor.GetILGenerator().LoadArgument(0);
        extractor.GetILGenerator().Return();
        _ = extractor.MakeGenericInstance(attempt, PrimitiveType.String, PrimitiveType.Int32);
        Reject<ArgumentException>(() => extractor.MakeGenericInstance(attempt, PrimitiveType.Int32, PrimitiveType.String));

        var image = NativeModuleContainer.WriteLibraryBinary(app);
        var snapshot = AssemblyDefinition.ReadNativeAssembly(image);
        var localBound = snapshot.MainModule.Functions.Single(f => f.Name == "Extract").TypeConstraints.Single();
        if (localBound.ParameterIndex != 0 || localBound.Bound.ReferencedGenericInstance is not { } instance ||
            instance.Definition.Name != outcome.Name ||
            !instance.TypeArguments.Select(t => t.MethodParameterIndex).SequenceEqual(new int?[] { 1, 2 }))
            throw new Exception("local interface constraint lost its definition or projected parameters");
        var bound = snapshot.MainModule.Functions.Single(f => f.Name == "Read").TypeConstraints.Single();
        if (bound.ParameterIndex != 0 || bound.Bound.ReferencedGenericInstance?.TypeArguments.Single().MethodParameterIndex != 1)
            throw new Exception("constructed interface constraint lost its method parameter");
        var closedBound = snapshot.MainModule.Functions.Single(f => f.Name == "ReadInt").TypeConstraints.Single();
        if (closedBound.ParameterIndex != 0 || closedBound.Bound.ReferencedGenericInstance?.TypeArguments.Single().Primitive != PrimitiveType.Int32)
            throw new Exception("constructed interface constraint lost its concrete argument");
    }

    private static void Check(bool function)
    {
        var core = new AssemblyIdentity("Core", new Version(1, 0, 0, 0));
        var dependency = new AssemblyIdentity("NumericLibrary", new Version(1, 0, 0, 0));
        var app = new AssemblyBuilder(new("Consumer", new Version(1, 0, 0, 0)), core);
        var hash = new string('a', 64);
        var owner = app.CreateTypeReference(dependency, core, hash, "Example", "Arithmetic");
        var bound = app.CreateInterfaceReference(dependency, core, hash, "Example", "Addition");
        app.CompleteInterfaceReference(bound);
        var value = app.CreateTypeReference(dependency, core, hash, "Example", "Value");
        app.AddInterfaceConversion(value, bound);
        var signature = new MethodSignature(SignatureType.MethodParameter(0), [SignatureType.MethodParameter(0)], ["T"]);
        var bounds = new[] { new GenericMethodTypeConstraint(0, bound) };
        ImportedMethodReference Create(string name, IReadOnlyList<GenericMethodTypeConstraint>? constraints = null) => function
            ? app.CreateFunctionReference(dependency, core, hash, "Example", name, signature, interfaceBounds: constraints)
            : app.CreateMethodReference(owner, name, signature, isStatic: true, interfaceBounds: constraints);
        var reference = Create("Identity", bounds);
        if (!ReferenceEquals(reference, Create("Identity", bounds)))
            throw new Exception("constrained reference interning");
        bounds[0] = new(0, value); // Input storage must not mutate the reference.
        _ = reference.MakeGenericInstance(value);
        Reject<ArgumentException>(() => reference.MakeGenericInstance(PrimitiveType.Int32));
        var scalar = app.CreateValueTypeReference(dependency, core, hash, "System", "Int32");
        app.SetNativePrimitive(scalar, PrimitiveType.Int32);
        Reject<ArgumentException>(() => reference.MakeGenericInstance(PrimitiveType.Int32));
        app.AddInterfaceConversion(scalar, bound);
        _ = reference.MakeGenericInstance(PrimitiveType.Int32);
        Reject<ArgumentException>(() => reference.MakeGenericInstance(PrimitiveType.Double));
        Reject<ArgumentException>(() => reference.MakeGenericInstance(owner));
        Reject<InvalidDataException>(() => Create("Identity"));
        Reject<ArgumentException>(() => Create("Invalid", bounds));
        Reject<ArgumentException>(() => Create("Invalid", [new(1, bound)]));
        Reject<ArgumentException>(() => Create("Invalid", [new(0, bound), new(0, bound)]));
        var foreign = new AssemblyBuilder(new("Foreign", new Version(1, 0, 0, 0)), core);
        var foreignBound = foreign.CreateInterfaceReference(dependency, core, hash, "Example", "Addition");
        Reject<ArgumentException>(() => Create("Invalid", [new(0, foreignBound)]));
        Reject<ArgumentException>(() => Create("Invalid", [null!]));
        Reject<ArgumentException>(() => Create("Invalid", [new(-1, bound)]));
        Reject<ArgumentException>(() => Create("Invalid", Enumerable.Range(0, 129).Select(_ => new GenericMethodTypeConstraint(0, bound)).ToArray()));
        _ = Create("Invalid", [new(0, bound)]); // Rejection must not reserve the callable name.
        _ = Create("Unconstrained");
        Reject<InvalidDataException>(() => Create("Unconstrained", [new(0, bound)]));
    }
    private static void Reject<T>(Action action) where T : Exception
    {
        try { action(); } catch (T) { return; }
        throw new Exception("Expected " + typeof(T).Name);
    }
}
