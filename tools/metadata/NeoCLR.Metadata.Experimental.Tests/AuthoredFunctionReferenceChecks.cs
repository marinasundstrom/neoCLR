using NeoCLR.Metadata.Experimental.Model;

internal static class AuthoredFunctionReferenceChecks
{
    private static void CheckCallableFields()
    {
        var core = new AssemblyIdentity("Core", new Version(1, 0, 0, 0));
        var dependency = new AssemblyIdentity("Library", new Version(1, 0, 0, 0));
        var app = new AssemblyBuilder(new("CallableFields", new Version(1, 0, 0, 0)), core);
        var owner = app.CreateTypeReference(dependency, core, new string('a', 64), "Example", "Holder`1", 1);
        var callback = SignatureType.Function(new MethodSignature(SignatureType.TypeParameter(0), [SignatureType.TypeParameter(0)]));
        var field = app.CreateFieldReference(owner, "Callback", callback, 0);
        if (!ReferenceEquals(field, app.CreateFieldReference(owner, "Callback", callback, 0)))
            throw new Exception("callable field interning lost");
        var closed = field.MakeConstructedReference(PrimitiveType.Int32);
        if (closed.FieldType.FunctionSignature!.ReturnType != PrimitiveType.Int32 ||
            closed.FieldType.FunctionSignature.ParameterTypes.Single() != PrimitiveType.Int32)
            throw new Exception("callable field owner substitution lost");
        var read = app.AddFunction("Read", new MethodSignature(closed.FieldType, [owner.MakeGenericInstance(PrimitiveType.Int32)]));
        read.LoadArgument(0);
        read.LoadField(closed);
        read.Return();
        var noResult = SignatureType.Function(new MethodSignature(PrimitiveType.Void, []));
        _ = app.CreateFieldReference(owner, "Action", noResult, 1);
        Reject<ArgumentException>(() => app.CreateFieldReference(owner, "BadScope",
            SignatureType.Function(new MethodSignature(SignatureType.TypeParameter(1), [])), 2));
        Reject<ArgumentException>(() => app.CreateFieldReference(owner, "MethodScope",
            SignatureType.Function(new MethodSignature(SignatureType.MethodParameter(0), [])), 2));
        var foreign = new AssemblyBuilder(new("Foreign", new Version(1, 0, 0, 0)), core);
        var foreignType = foreign.CreateTypeReference(dependency, core, new string('a', 64), "Example", "Payload");
        Reject<ArgumentException>(() => app.CreateFieldReference(owner, "Foreign",
            SignatureType.Function(new MethodSignature(foreignType, [])), 2));
        var image = app.WriteExtendedCliAssembly();
        if (!AssemblyDefinition.ReadExtendedCliAssembly(image).WriteExtendedCliAssembly().SequenceEqual(image))
            throw new Exception("callable field snapshot lost");
        _ = app.WriteNativeAssembly();
    }

    private static void CheckPointerFields()
    {
        var core = new AssemblyIdentity("Core", new(1, 0, 0, 0));
        var dependency = new AssemblyIdentity("Library", new(1, 0, 0, 0));
        var app = new AssemblyBuilder(new("PointerFields", new(1, 0, 0, 0)), core);
        var owner = app.CreateValueTypeReference(dependency, core, new string('a', 64), "Example", "Cell`1", 1);
        var pointer = SignatureType.PointerTo(SignatureType.TypeParameter(0));
        var field = app.CreateFieldReference(owner, "Pointer", pointer, 0);
        if (!ReferenceEquals(field, app.CreateFieldReference(owner, "Pointer", pointer, 0)))
            throw new Exception("pointer field interning lost");
        var closed = field.MakeConstructedReference(PrimitiveType.Int32);
        if (closed.FieldType != SignatureType.PointerTo(PrimitiveType.Int32))
            throw new Exception("pointer field owner substitution lost");
        Reject<ArgumentException>(() => field.MakeConstructedReference(PrimitiveType.String));
        Reject<ArgumentException>(() => app.CreateFieldReference(owner, "WrongScope", SignatureType.PointerTo(SignatureType.TypeParameter(1)), 1));
        var read = app.AddFunction("Read", new MethodSignature(closed.FieldType, [owner.MakeGenericInstance(PrimitiveType.Int32)]));
        read.LoadArgument(0); read.LoadField(closed); read.Return();
        var raw = app.CreateFieldReference(owner, "Raw", SignatureType.PointerTo(PrimitiveType.Void), 1);
        var nested = app.CreateFieldReference(owner, "Nested", SignatureType.PointerTo(SignatureType.PointerTo(PrimitiveType.Int32)), 2);
        if (raw.FieldType.PointerElement != PrimitiveType.Void || nested.FieldType.PointerElement!.PointerElement != PrimitiveType.Int32)
            throw new Exception("pointer field target lost");
        var image = app.WriteExtendedCliAssembly();
        if (!AssemblyDefinition.ReadExtendedCliAssembly(image).WriteExtendedCliAssembly().SequenceEqual(image))
            throw new Exception("pointer field snapshot lost");
        _ = app.WriteNativeAssembly();
    }

    internal static void Run()
    {
        CheckNestedFunctions();
        CheckCallableFields();
        CheckPointerFields();
        var core = new AssemblyIdentity("Core", new Version(1, 0, 0, 0));
        var dependency = new AssemblyIdentity("Library", new Version(1, 0, 0, 0));
        var app = new AssemblyBuilder(new("App", new Version(1, 0, 0, 0)), core);
        var hash = new string('a', 64);
        var signature = new MethodSignature(PrimitiveType.Int32, [PrimitiveType.Int32]);
        var reference = app.CreateFunctionReference(dependency, core, hash, "Example", "Identity", signature);
        if (!ReferenceEquals(reference, app.CreateFunctionReference(dependency, core, hash.ToUpperInvariant(), "Example", "Identity", signature)))
            throw new Exception("reference interning");
        var box = app.CreateTypeReference(dependency, core, hash, "Example", "Box`1", 1);
        if (!ReferenceEquals(box, app.CreateTypeReference(dependency, core, hash.ToUpperInvariant(), "Example", "Box`1", 1)))
            throw new Exception("type reference interning");
        var arguments = new SignatureType[] { PrimitiveType.Int32 };
        var constructed = box.MakeGenericInstance(arguments);
        arguments[0] = PrimitiveType.Boolean;
        if (constructed.TypeArguments[0] != PrimitiveType.Int32) throw new Exception("copied type arguments");
        Reject<InvalidDataException>(() => app.CreateTypeReference(dependency, core, new string('b', 64), "Example", "Box`1", 1));
        Reject<InvalidDataException>(() => app.CreateTypeReference(dependency, core, hash, "Example", "Box", 1));
        Reject<InvalidDataException>(() => app.CreateTypeReference(dependency, new("OtherCore", new Version(1, 0, 0, 0)), hash, "Example", "Item"));
        Reject<InvalidDataException>(() => app.CreateTypeReference(app.Identity, core, hash, "Example", "Item"));
        var tupleApp = new AssemblyBuilder(new("TupleApp", new Version(1, 0, 0, 0)), core);
        var tupleBox = tupleApp.CreateTypeReference(dependency, core, hash, "Example", "Box`1", 1);
        var range = tupleApp.CreateValueTypeReference(dependency, core, hash, "Example", "Range");
        var tuple = tupleApp.CreateExperimentalTuple([PrimitiveType.Int32, PrimitiveType.Int32], ["Offset", "Length"]);
        var tupleMethod = tupleApp.CreateMethodReference(range, "Bounds", new MethodSignature(tuple, [PrimitiveType.Int32]));
        if (tupleMethod.Signature.ReturnType != tuple ||
            !tupleMethod.Signature.ReturnType.Tuple!.ElementNames.SequenceEqual(new[] { "Offset", "Length" }))
            throw new Exception("imported value method lost structural tuple shape or names");
        var tupleFunctionSignature = new MethodSignature(tuple, [tuple, SignatureType.MethodParameter(0)], ["T"]);
        var tupleFunction = tupleApp.CreateFunctionReference(dependency, core, hash, "Example", "EchoTuple", tupleFunctionSignature);
        if (!ReferenceEquals(tupleFunction, tupleApp.CreateFunctionReference(dependency, core, hash, "Example", "EchoTuple", tupleFunctionSignature)))
            throw new Exception("tuple function reference interning");
        var forwardTuple = tupleApp.AddFunction("ForwardTuple", new MethodSignature(tuple, [tuple]));
        forwardTuple.LoadArgument(0); forwardTuple.LoadConstant(0);
        forwardTuple.Call(tupleFunction.MakeGenericInstance(PrimitiveType.Int32)); forwardTuple.Return();
        _ = tupleApp.WriteNativeAssembly();
        var tupleImage = tupleApp.WriteExtendedCliAssembly();
        if (!AssemblyDefinition.ReadExtendedCliAssembly(tupleImage).WriteExtendedCliAssembly().SequenceEqual(tupleImage))
            throw new Exception("authored tuple function snapshot lost");
        var tupleProvider = new AssemblyBuilder(new("TupleProvider", new(1, 0, 0, 0)), core);
        var pair = tupleProvider.CreateExperimentalTuple([PrimitiveType.Int32, PrimitiveType.Int32], ["left", "right"]);
        var echoTuple = tupleProvider.AddFunction("Echo", new MethodSignature(pair, [pair, SignatureType.MethodParameter(0)], ["T"]));
        echoTuple.LoadArgument(0); echoTuple.Return();
        foreach (var providerSnapshot in new[] {
            AssemblyDefinition.ReadExtendedCliAssembly(tupleProvider.WriteExtendedCliAssembly()),
            AssemblyDefinition.ReadNativeAssembly(NeoCLR.Metadata.Experimental.NativeModuleContainer.WriteBinary(tupleProvider.WriteNativeAssembly())) })
        {
            var caller = new AssemblyBuilder(new("TupleCaller", new(1, 0, 0, 0)), core);
            var importedTuple = caller.ImportExperimentalTupleReference(providerSnapshot.MainModule.Functions.Single(), core);
            if (importedTuple.Signature.GenericParameterNames.Count != 1 ||
                !importedTuple.Signature.ReturnType.Tuple!.ElementNames.SequenceEqual(new[] { "left", "right" }))
                throw new Exception("generic tuple import lost scope or names");
            var closedCall = importedTuple.MakeGenericInstance(PrimitiveType.Int32);
            var forward = caller.AddFunction("Forward", closedCall.Signature);
            forward.LoadArgument(0); forward.LoadArgument(1); forward.Call(closedCall); forward.Return();
            var importedImage = caller.WriteExtendedCliAssembly();
            if (!AssemblyDefinition.ReadExtendedCliAssembly(importedImage).WriteExtendedCliAssembly().SequenceEqual(importedImage))
                throw new Exception("generic tuple import snapshot lost");
            Reject<InvalidDataException>(() => caller.ImportReference(providerSnapshot.MainModule.Functions.Single(), core));
        }
        Reject<ArgumentException>(() => app.CreateFieldReference(box, "UnadmittedTuple", tuple, 0));
        var tupleHolder = tupleApp.CreateTypeReference(dependency, core, hash, "Example", "TupleHolder");
        var tupleField = tupleApp.CreateFieldReference(tupleHolder, "Bounds", tuple, 0);
        if (!ReferenceEquals(tupleField, tupleApp.CreateFieldReference(tupleHolder, "Bounds", tuple, 0)))
            throw new Exception("tuple field interning lost");
        var tupleRead = tupleApp.AddFunction("ReadTupleField", new MethodSignature(tuple, [tupleHolder]));
        tupleRead.LoadArgument(0); tupleRead.LoadField(tupleField); tupleRead.Return();
        var tupleFieldImage = tupleApp.WriteExtendedCliAssembly();
        if (!AssemblyDefinition.ReadExtendedCliAssembly(tupleFieldImage).WriteExtendedCliAssembly().SequenceEqual(tupleFieldImage))
            throw new Exception("tuple field snapshot lost");
        _ = tupleApp.WriteNativeAssembly();
        var tupleResult = tupleBox.MakeGenericInstance(tuple);
        var wrappedTupleMethod = tupleApp.CreateMethodReference(range, "TryBounds", new MethodSignature(tupleResult, []));
        if (wrappedTupleMethod.Signature.ReturnType.ImportedType!.TypeArguments[0] != tuple)
            throw new Exception("imported method lost nested structural tuple");
        Reject<InvalidDataException>(() => tupleApp.Write());
        var getterSignature = new MethodSignature(SignatureType.TypeParameter(0), []);
        var getter = app.CreateMethodReference(box, "Get", getterSignature);
        if (!ReferenceEquals(getter, app.CreateMethodReference(box, "Get", getterSignature))) throw new Exception("method interning");
        Reject<InvalidDataException>(() => app.CreateMethodReference(box, "Get", new MethodSignature(PrimitiveType.Boolean, [])));
        Reject<ArgumentException>(() => app.CreateMethodReference(box, ".ctor", new MethodSignature(PrimitiveType.Int32, [])));
        Reject<ArgumentException>(() => app.CreateMethodReference(constructed, "Get", getterSignature));
        Reject<ArgumentException>(() => app.CreateMethodReference(box, "Bad", new MethodSignature(SignatureType.TypeParameter(1), [])));
        var genericSignature = new MethodSignature(SignatureType.MethodParameter(0),
            [SignatureType.TypeParameter(0), SignatureType.MethodParameter(0)], ["U"]);
        var genericInstance = app.CreateMethodReference(box, "GenericInstance", genericSignature);
        if (genericInstance.IsStatic || genericInstance.RequiresVirtualDispatch ||
            !ReferenceEquals(genericInstance, app.CreateMethodReference(box, "GenericInstance", genericSignature)))
            throw new Exception("generic instance reference kind or interning");
        var closedInstance = genericInstance.MakeConstructedReference([PrimitiveType.Int32], [PrimitiveType.Boolean]);
        if (closedInstance.Signature.ReturnType != PrimitiveType.Boolean ||
            !closedInstance.Signature.ParameterTypes.SequenceEqual(new SignatureType[] { PrimitiveType.Int32, PrimitiveType.Boolean }))
            throw new Exception("generic owner and method substitution");
        var genericForward = app.AddFunction("ForwardGenericInstance", new MethodSignature(PrimitiveType.Boolean,
            [constructed, PrimitiveType.Int32, PrimitiveType.Boolean]));
        genericForward.LoadArgument(0); genericForward.LoadArgument(1); genericForward.LoadArgument(2);
        genericForward.Call(closedInstance); genericForward.Return();
        Reject<ArgumentException>(() => genericInstance.MakeConstructedReference([PrimitiveType.Int32]));
        Reject<ArgumentException>(() => genericInstance.MakeConstructedReference([], [PrimitiveType.Boolean]));
        Reject<ArgumentException>(() => app.CreateMethodReference(box, "GenericVirtual", genericSignature, isVirtual: true));
        SignatureType nominal = constructed;
        var nominalCall = app.CreateFunctionReference(dependency, core, hash, "Example", "EchoBox", new MethodSignature(nominal, [nominal]));
        var forwarding = app.AddFunction("ForwardBox", new MethodSignature(nominal, [nominal]));
        forwarding.LoadArgument(0); forwarding.Call(nominalCall); forwarding.Return();
        if (nominalCall.Signature.ReturnType != nominal) throw new Exception("nominal signature identity");
        SignatureType open = box.MakeGenericInstance(SignatureType.MethodParameter(0));
        var vectors = SignatureType.ArrayOf(open);
        SignatureType wrongScope = box.MakeGenericInstance(SignatureType.MethodParameter(1));
        Reject<ArgumentException>(() => app.CreateFunctionReference(dependency, core, hash, "Example", "WrongScope",
            new MethodSignature(SignatureType.ArrayOf(wrongScope), [], ["T"])));
        _ = app.CreateFunctionReference(dependency, core, hash, "Example", "EchoBoxes", new MethodSignature(vectors, [vectors], ["T"]));
        var foreign = new AssemblyBuilder(new("Foreign", new Version(1, 0, 0, 0)), core);
        SignatureType foreignType = foreign.CreateTypeReference(dependency, core, hash, "Example", "Item");
        Reject<ArgumentException>(() => app.CreateFunctionReference(dependency, core, hash, "Example", "Foreign", new MethodSignature(foreignType, [])));
        var valueContract = app.CreateValueTypeReference(dependency, core, hash, "Example", "Result`1", 1);
        SignatureType valueResult = valueContract.MakeGenericInstance(PrimitiveType.Int32);
        var valueCall = app.CreateFunctionReference(dependency, core, hash, "Example", "EchoValue", new MethodSignature(valueResult, [valueResult]));
        var valueForward = app.AddFunction("ForwardValue", new MethodSignature(valueResult, [valueResult]));
        var valueIl = valueForward.GetILGenerator();
        valueIl.LoadArgument(0); valueIl.Call(valueCall); valueIl.Return();
        var nativeRead = AssemblyDefinition.ReadNativeAssembly(NeoCLR.Metadata.Experimental.RuntimeAssemblyContainer.WriteBinary(app));
        var readForward = nativeRead.MainModule.Functions.Single(f => f.Name == "ForwardValue");
        if (!readForward.TryGetSignature(out var valueSignature) || valueSignature!.ReturnType.ReferencedGenericInstance is not { Definition.Namespace: "Example", Definition.Name: "Result`1", TypeArguments: [var argument] } || argument.Primitive != PrimitiveType.Int32 || !valueSignature.ReturnType.Equals(valueSignature.ParameterTypes[0]))
            throw new Exception("external constructed value function signature roundtrip");
        Reject<ArgumentException>(() => app.CreateFunctionReference(dependency, core, hash, "Example", "WrongValueScope",
            new MethodSignature(valueContract.MakeGenericInstance(SignatureType.MethodParameter(1)), [], ["T"])));
        var item = app.CreateTypeReference(dependency, core, hash, "Example", "Item");
        var valueField = app.CreateFieldReference(item, "Value", PrimitiveType.Int32, 2);
        if (!ReferenceEquals(valueField, app.CreateFieldReference(item, "Value", PrimitiveType.Int32, 2))) throw new Exception("field interning");
        Reject<InvalidDataException>(() => app.CreateFieldReference(item, "Other", PrimitiveType.Int32, 2));
        Reject<InvalidDataException>(() => app.CreateFieldReference(item, "Value", PrimitiveType.Int32, 3));
        Reject<InvalidDataException>(() => app.CreateFieldReference(item, "Value", PrimitiveType.Int32, 2, true));
        Reject<ArgumentException>(() => app.CreateFieldReference(item, "Bad", PrimitiveType.Int32, -1));
        var genericField = app.CreateFieldReference(box, "Value", SignatureType.TypeParameter(0), 0);
        Reject<ArgumentException>(() => genericField.MakeConstructedReference());
        Reject<ArgumentException>(() => genericField.MakeConstructedReference(foreignType));
        Reject<ArgumentException>(() => app.CreateFieldReference(box, "Bad", SignatureType.TypeParameter(1), 1));
        var fieldReader = app.AddFunction("ReadBox", new MethodSignature(PrimitiveType.Int32, [nominal]));
        Reject<ArgumentException>(() => fieldReader.LoadField(genericField));
        Reject<ArgumentException>(() => fieldReader.LoadField(genericField.MakeConstructedReference(SignatureType.MethodParameter(0))));
        fieldReader.LoadArgument(0); fieldReader.LoadField(genericField.MakeConstructedReference(PrimitiveType.Int32)); fieldReader.Return();
        var nominalField = app.CreateFieldReference(item, "Box", nominal, 4);
        var vectorField = app.CreateFieldReference(item, "Boxes", SignatureType.ArrayOf(nominal), 5);
        if (nominalField.FieldType != nominal || vectorField.FieldType.ArrayElement != nominal) throw new Exception("closed field signature");
        Reject<ArgumentException>(() => app.CreateFieldReference(item, "Open", open, 6));
        Reject<ArgumentException>(() => app.CreateFieldReference(item, "Definition", box, 6));
        Reject<ArgumentException>(() => app.CreateFieldReference(item, "Foreign", foreignType, 6));
        Reject<ArgumentException>(() => app.CreateFieldReference(item, "Parameter", SignatureType.TypeParameter(0), 6));
        var read = app.AddFunction("Read", new MethodSignature(PrimitiveType.Int32, [item]));
        read.LoadArgument(0); read.LoadField(valueField); read.Return();
        var contract = app.CreateInterfaceReference(dependency, core, hash, "Example", "IValue");
        var derived = app.CreateInterfaceReference(dependency, core, hash, "Example", "IDerived");
        app.AddInterfaceConversion(derived, contract);
        app.AddInterfaceConversion(item, derived);
        app.AddInterfaceConversion(item, derived); // Idempotent.
        var valueOwner = app.CreateValueTypeReference(dependency, core, hash, "Example", "ValueOwner");
        var importedValueField = app.CreateFieldReference(valueOwner, "Number", PrimitiveType.Int32, 0);
        var valueReader = app.AddFunction("ReadValue", new MethodSignature(PrimitiveType.Int32, [valueOwner]));
        valueReader.LoadArgument(0); valueReader.LoadField(importedValueField); valueReader.Return();
        var borrowedReader = app.AddFunction("ReadBorrowedValue", new MethodSignature(PrimitiveType.Int32, [SignatureType.ByReference(valueOwner)]));
        borrowedReader.LoadArgument(0); borrowedReader.LoadField(importedValueField); borrowedReader.Return();
        var genericValueField = app.CreateFieldReference(valueContract, "Item", SignatureType.TypeParameter(0), 0);
        var genericValueReader = app.AddFunction("ReadGenericValue", new MethodSignature(PrimitiveType.Int32, [SignatureType.ByReference(valueResult)]));
        genericValueReader.LoadArgument(0); genericValueReader.LoadField(genericValueField.MakeConstructedReference(PrimitiveType.Int32)); genericValueReader.Return();
        var localReader = app.AddFunction("ReadLocalValue", new MethodSignature(PrimitiveType.Int32, [valueOwner]));
        var localIl = localReader.GetILGenerator();
        var valueLocal = localIl.DeclareLocal(valueOwner);
        localIl.LoadArgument(0); localIl.StoreLocal(valueLocal); localIl.LoadLocalAddress(valueLocal); localIl.LoadField(importedValueField); localIl.Return();
        var displaySignature = new MethodSignature(PrimitiveType.String, []);
        var display = app.CreateMethodReference(valueOwner, "ToString", displaySignature, isOverride: true);
        if (!display.RequiresManagedReceiver || display.RequiresVirtualDispatch ||
            !ReferenceEquals(display, app.CreateMethodReference(valueOwner, "ToString", displaySignature, isOverride: true)))
            throw new Exception("authored value override contract");
        Reject<InvalidDataException>(() => app.CreateMethodReference(valueOwner, "ToString", displaySignature));
        if (!app.CreateMethodReference(item, "ToString", displaySignature, isOverride: true).RequiresVirtualDispatch) throw new Exception("class override must dispatch virtually");
        Reject<ArgumentException>(() => app.CreateMethodReference(valueOwner, "ToString", displaySignature, isStatic: true, isOverride: true));
        Reject<ArgumentException>(() => app.CreateMethodReference(valueOwner, "Other", displaySignature, isOverride: true));
        var show = app.AddFunction("Show", new MethodSignature(PrimitiveType.String, [SignatureType.ByReference(valueOwner)]));
        var showIl = show.GetILGenerator(); showIl.LoadArgument(0); showIl.Call(display); showIl.Return();
        app.AddInterfaceConversion(valueOwner, derived);
        app.AddInterfaceConversion(valueOwner, derived); // Value implementation edges are also idempotent.
        Reject<ArgumentException>(() => app.AddInterfaceConversion(contract, valueOwner));
        Reject<ArgumentException>(() => app.AddInterfaceConversion(foreignType.ImportedType!, derived));
        Reject<ArgumentException>(() => app.AddInterfaceConversion(contract, derived));
        Reject<ArgumentException>(() => app.AddInterfaceConversion(contract, item));
        Reject<InvalidDataException>(() => app.CreateTypeReference(dependency, core, hash, "Example", "IValue"));
        var valueMethod = app.CreateMethodReference(contract, "Get", new MethodSignature(PrimitiveType.Int32, []));
        if (!valueMethod.RequiresVirtualDispatch || !valueMethod.IsInterfaceMethod) throw new Exception("interface dispatch flags");
        var conversion = app.AddFunction("AsValue", new MethodSignature(contract, [item]));
        conversion.LoadArgument(0); conversion.Return();
        var dispatch = app.AddFunction("Dispatch", new MethodSignature(PrimitiveType.Int32, [derived]));
        dispatch.LoadArgument(0); dispatch.CallVirtual(valueMethod); dispatch.Return();
        var main = app.AddFunction("Main"); app.EntryPoint = main;
        main.LoadConstant(42); main.Call(reference); main.Return();
        _ = app.WriteNativeAssembly();
        var invalidValueWriter = app.AddFunction("InvalidValueWrite", new MethodSignature(PrimitiveType.Void, [SignatureType.ByReference(valueOwner)]));
        invalidValueWriter.LoadArgument(0); invalidValueWriter.LoadConstant(1); invalidValueWriter.StoreField(importedValueField); invalidValueWriter.Return();
        Reject<InvalidDataException>(() => app.WriteNativeAssembly());
        invalidValueWriter.ClearBody(); invalidValueWriter.Fail("unsupported store fixture");
        var wrongValueReader = app.AddFunction("WrongValueRead", new MethodSignature(PrimitiveType.Int32, [item]));
        wrongValueReader.LoadArgument(0); wrongValueReader.LoadField(importedValueField); wrongValueReader.Return();
        Reject<InvalidDataException>(() => app.WriteNativeAssembly());
        wrongValueReader.ClearBody(); wrongValueReader.Fail("wrong receiver fixture");
        var uninitializedReader = app.AddFunction("UninitializedValueRead", new MethodSignature(PrimitiveType.Int32, []));
        var uninitializedIl = uninitializedReader.GetILGenerator();
        uninitializedIl.LoadLocalAddress(uninitializedIl.DeclareLocal(valueOwner)); uninitializedIl.LoadField(importedValueField); uninitializedIl.Return();
        Reject<InvalidDataException>(() => app.WriteNativeAssembly());
        uninitializedReader.ClearBody(); uninitializedReader.Fail("uninitialized receiver fixture");
        var fieldLibrary = new AssemblyBuilder(new("FieldLibrary", new Version(1, 0, 0, 0)), core);
        var record = fieldLibrary.AddValueType("Example", "Record");
        record.AddField("Number", PrimitiveType.Int32, FieldVisibility.Public);
        var fieldSnapshot = AssemblyDefinition.ReadNativeAssembly(NeoCLR.Metadata.Experimental.RuntimeAssemblyContainer.WriteBinary(fieldLibrary));
        var snapshotField = app.ImportReference(fieldSnapshot.MainModule.Types.Single(t => t.Name == "Record").Fields.Single(), core);
        var snapshotReader = app.AddFunction("ReadSnapshotValue", new MethodSignature(PrimitiveType.Int32, [snapshotField.DeclaringType]));
        snapshotReader.LoadArgument(0); snapshotReader.LoadField(snapshotField); snapshotReader.Return();
        _ = app.WriteNativeAssembly();
        var unboxed = app.AddFunction("InvalidUnboxedConversion", new MethodSignature(contract, [valueOwner]));
        unboxed.LoadArgument(0); unboxed.Return();
        try { app.WriteNativeAssembly(); throw new Exception("unboxed value-to-interface accepted"); }
        catch (InvalidDataException error) when (error.Message.Contains("value-to-interface conversion requires explicit boxing")) { }
        unboxed.ClearBody(); unboxed.Fail("non-returning contract fixture");
        Reject<InvalidDataException>(() => app.CreateFunctionReference(dependency, core, new string('b', 64), "Example", "Identity", signature));
        Reject<InvalidDataException>(() => app.CreateFunctionReference(dependency, core, hash, "Example", "Identity", new MethodSignature(PrimitiveType.Boolean, [PrimitiveType.Int32])));
        Reject<ArgumentException>(() => app.CreateFunctionReference(dependency, core, "bad", "Example", "Identity", signature));
        Reject<InvalidDataException>(() => app.CreateFunctionReference(dependency, new("Wrong", new Version(1, 0, 0, 0)), hash, "Example", "Identity", signature));
        Reject<InvalidDataException>(() => app.CreateFunctionReference(app.Identity, core, hash, "Example", "Identity", signature));
        Reject<ArgumentException>(() => app.CreateFunctionReference(dependency, core, hash, "Example", "Broken", new MethodSignature(SignatureType.MethodParameter(0), [])));
        var readonlyField = app.CreateFieldReference(item, "ReadOnly", PrimitiveType.Int32, 3, true);
        var write = app.AddFunction("WriteReadOnly", new MethodSignature(PrimitiveType.Void, [item, PrimitiveType.Int32]));
        write.LoadArgument(0); write.LoadArgument(1); write.StoreField(readonlyField); write.Return();
        Reject<InvalidDataException>(() => app.WriteNativeAssembly());
    }
    private static void CheckNestedFunctions()
    {
        var core = new AssemblyIdentity("Core", new(1, 0, 0, 0));
        var dependency = new AssemblyIdentity("NestedProvider", new(1, 0, 0, 0));
        var hash = new string('a', 64);
        foreach (var valueType in new[] { false, true })
        {
            var app = new AssemblyBuilder(new("NestedConsumer" + valueType, new(1, 0, 0, 0)), core);
            var outer = app.CreateTypeReference(dependency, core, hash, "Example", "Envelope");
            var nested = app.CreateNestedTypeReference(outer, "Item`1", 1, valueType);
            var open = nested.MakeGenericInstance(SignatureType.MethodParameter(0));
            var signature = new MethodSignature(open, [open], ["T"]);
            var reference = app.CreateFunctionReference(dependency, core, hash, "Example", "Echo", signature);
            if (!ReferenceEquals(reference, app.CreateFunctionReference(dependency, core, hash, "Example", "Echo", signature)))
                throw new Exception("nested function reference interning lost");
            var closed = reference.MakeGenericInstance(PrimitiveType.Int32);
            var forward = app.AddFunction("Forward", closed.Signature);
            forward.LoadArgument(0); forward.Call(closed); forward.Return();
            Reject<ArgumentException>(() => app.CreateFunctionReference(dependency, core, hash, "Example", "Unscoped", new(open, [open])));
            var foreign = new AssemblyBuilder(new("Foreign", new(1, 0, 0, 0)), core);
            Reject<ArgumentException>(() => foreign.CreateFunctionReference(dependency, core, hash, "Example", "Foreign", signature));
            _ = app.WriteNativeAssembly();
            var image = app.WriteExtendedCliAssembly();
            var snapshot = AssemblyDefinition.ReadExtendedCliAssembly(image);
            if (!snapshot.WriteExtendedCliAssembly().SequenceEqual(image) ||
                !snapshot.MainModule.Functions.Single().TryGetSignature(out var retained) ||
                retained!.ReturnType.ReferencedGenericInstance?.Definition is not { } nestedReference ||
                nestedReference.Module.TypeReferences.SingleOrDefault(t => t.MetadataToken == nestedReference.ResolutionScopeToken)?.Name != "Envelope")
                throw new Exception("nested function signature identity lost");
        }
    }
    private static void Reject<T>(Action action) where T : Exception
    {
        try { action(); } catch (T) { return; }
        throw new Exception("expected " + typeof(T).Name);
    }
}
