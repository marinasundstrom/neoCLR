using System.Reflection;
using System.Reflection.Metadata;
using System.Reflection.Metadata.Ecma335;
using System.Reflection.PortableExecutable;
using System.Text.Json;
using NeoCLR.Metadata.Experimental.Model;
using AssemblyBuilder = NeoCLR.Metadata.Experimental.Model.AssemblyBuilder;
using AssemblyDefinition = NeoCLR.Metadata.Experimental.Model.AssemblyDefinition;

internal static class ExtendedNominalChecks
{
    internal static void RunContracts()
    {
        var output = Path.Combine(Path.GetTempPath(), "neoclr-nominal-" + Guid.NewGuid().ToString("N"));
        try { Run(output); } finally { if (Directory.Exists(output)) Directory.Delete(output, true); }
    }
    internal static void Run(string output)
    {
        Directory.CreateDirectory(output);
        MethodFinalityChecks.Run();
        ExtendedObjectRootChecks.Run(output);
        ExtendedPropertyChecks.Run(output);
        ExtendedNarrowIntegerChecks.Run(output);
        ExtendedStorageChecks.Run(output);
        ExtendedPrimitiveChecks.Run(output);
        ExtendedTypeAttributeChecks.Run(output);
        ExtendedEnumChecks.Run(output);
        ExtendedGraphemeChecks.Run(output);
        ExtendedNestedChecks.Run(output);
        ExtendedValueOverrideChecks.Run(output);
        ExtendedCarrierStorageChecks.Run(output);
        ExtendedScalarFieldChecks.Run(output);
        ExtendedWideIntegerChecks.Run(output);
        ExtendedConstructedStorageChecks.Run(output);
        ExtendedReadonlyFieldChecks.Run(output);
        ExtendedInitSetterChecks.Run(output);
        ExtendedArrayFieldChecks.Run(output);
        ExtendedStringConstructionChecks.Run(output);
        ExtendedNativeIntegerChecks.Run(Path.Combine(output, "native-integers"));
        ExtendedValueBindingChecks.Run(output);
        ExtendedClosedHierarchyChecks.Run(Path.Combine(output, "closed-hierarchies"));
        ExtendedTerminalFailureChecks.Run(Path.Combine(output, "terminal-failure"));
        ExtendedValueOperationChecks.Run(Path.Combine(output, "value-operations"));
        ExtendedGenericMethodChecks.Run(Path.Combine(output, "generic-methods"));
        ExtendedFloatingConversionChecks.Run(Path.Combine(output, "floating-conversions"));
        ExtendedInternalCallChecks.Run(Path.Combine(output, "internal-calls"));
        ExtendedSelfInterfaceChecks.Run(Path.Combine(output, "self-interfaces"));
        ExtendedGenericInterfaceChecks.Run(Path.Combine(output, "generic-interfaces"));
        ExtendedSystemNamespaceChecks.Run(Path.Combine(output, "system-namespace"));
        ExtendedNominalConstraintChecks.Run(Path.Combine(output, "nominal-constraints"));
        ExtendedTypeHandleBindingChecks.Run(Path.Combine(output, "type-handle"));
        ExtendedNominalTokenChecks.Run(Path.Combine(output, "nominal-tokens"));
        ExtendedProjectedBoxingChecks.Run(Path.Combine(output, "projected-boxing"));
        ExtendedGenericExplicitChecks.Run(Path.Combine(output, "generic-explicit"));
        ExtendedImportedExplicitChecks.Run(Path.Combine(output, "imported-explicit"));
        ExtendedEnumFoundationChecks.Run(Path.Combine(output, "enum-foundation"));
        ExtendedMethodScopedOwnerChecks.Run(Path.Combine(output, "method-scoped-owner"));
        ExtendedOwnedBoxChecks.Run(Path.Combine(output, "owned-boxes"));
        ExtendedOwnedBaseChecks.Run(Path.Combine(output, "owned-bases"));
        ExtendedOwnedStringChecks.Run(Path.Combine(output, "owned-strings"));
        ExtendedPointerChecks.Run(Path.Combine(output, "pointers"));
        ExtendedNestedGenericChecks.Run(Path.Combine(output, "nested-generics"));
        ExtendedUnitBindingChecks.Run(Path.Combine(output, "unit-binding"));
        ExtendedCategoryConstraintChecks.Run(Path.Combine(output, "category-constraints"));
        ExtendedStaticStorageChecks.Run(Path.Combine(output, "static-storage"));
        ExtendedStringBindingChecks.Run(output);
        ExtendedNominalImportChecks.Run(output);
        ExtendedObjectChecks.Run(output);
        ExtendedTypeTestChecks.Run(output);
        ExtendedBoxChecks.Run(output);
        ExtendedEnumAttributeChecks.Run(output);
        var name = typeof(object).Assembly.GetName();
        var core = new AssemblyIdentity(name.Name!, name.Version!, "", Convert.ToHexString(name.GetPublicKeyToken()!));
        var moduleProbe = new AssemblyBuilder(new("PhysicalModuleProbe", new(1, 0, 0, 0)), core);
        var probeEntry = moduleProbe.AddFunction("Value", new MethodSignature(PrimitiveType.Int32, []));
        probeEntry.LoadConstant(42); probeEntry.Return();
        moduleProbe.Definition.MainModule.CustomAttributes.Add(new(moduleProbe.Definition.MainModule.ImportReference(core,
            "System.Security", "UnverifiableCodeAttribute"), []));
        foreach (var probeImage in new[] { moduleProbe.Write(), moduleProbe.WriteExtendedCliAssembly() })
        {
            var probeSnapshot = probeImage.AsSpan().IndexOf("neoCLR.CLI.1"u8) >= 0
                ? AssemblyDefinition.ReadExtendedCliAssembly(probeImage) : AssemblyDefinition.ReadAssembly(probeImage, expectedExtended: false);
            if (probeSnapshot.CustomAttributes.Count != 0 || probeSnapshot.MainModule.CustomAttributes.Single().AttributeType.Name != "UnverifiableCodeAttribute")
                throw new Exception("physical module annotation was lost or promoted");
            if (Assembly.Load(probeImage).ManifestModule.GetCustomAttributesData().Single().AttributeType != typeof(System.Security.UnverifiableCodeAttribute))
                throw new Exception("ordinary CLI module attribute reflection failed");
        }
        try { moduleProbe.WriteNativeAssembly(); throw new Exception("legacy native persistence silently lost module attributes"); }
        catch (InvalidDataException) { }
        var localCore = new AssemblyIdentity(core.Name, core.Version);
        var localAttributes = new AssemblyBuilder(new("LocalAttributes", new(1, 0, 0, 0)), localCore);
        var importedBase = localAttributes.CreateTypeReference(localCore, localCore, new string('0', 64), "System", "Attribute");
        localAttributes.DeclareFieldlessClassBase(importedBase);
        var marker = localAttributes.AddClass("Example", "LocalMarkerAttribute", importedBase);
        var markerField = marker.AddField("Number", PrimitiveType.Int32, FieldVisibility.Public);
        var markerCtor = marker.AddConstructor([PrimitiveType.Int32]);
        markerCtor.LoadArgument(0);
        markerCtor.GetILGenerator().Emit(OpCode.Call, localAttributes.CreateMethodReference(importedBase, ".ctor", new(PrimitiveType.Void, []), visibility: MethodVisibility.Protected));
        markerCtor.LoadArgument(0); markerCtor.LoadArgument(1); markerCtor.StoreField(markerField); markerCtor.Return();
        localAttributes.Definition.MainModule.CustomAttributes.Add(new(markerCtor.Definition, [new(PrimitiveType.Int32, 7)]));
        localAttributes.Definition.CustomAttributes.Add(new(markerCtor.Definition, [new(PrimitiveType.Int32, 9)]));
        var localEntry = localAttributes.AddFunction("LocalAttributeMain", new(PrimitiveType.Int32, []));
        localEntry.LoadConstant(42); localEntry.NewObject(markerCtor); localEntry.LoadField(markerField); localEntry.Return();
        foreach (var localImage in new[] { localAttributes.Write(), localAttributes.WriteExtendedCliAssembly() })
        {
            var localPe = new PEReader(new MemoryStream(localImage));
            var localMd = localPe.GetMetadataReader();
            if (localMd.MetadataVersion.StartsWith("neoCLR.CLI", StringComparison.Ordinal) &&
                localMd.CustomAttributes.Any(h => localMd.GetCustomAttribute(h).Constructor.Kind != HandleKind.MethodDefinition))
                throw new Exception("local attribute must use MethodDef constructor");
            var localAssembly = Assembly.Load(localImage);
            if (!Equals(localAssembly.ManifestModule.GetCustomAttributesData().Single().ConstructorArguments.Single().Value, 7) ||
                !Equals(localAssembly.GetCustomAttributesData().Single().ConstructorArguments.Single().Value, 9) ||
                !Equals(localAssembly.ManifestModule.ResolveMethod(0x06000001)!.Invoke(null, null), 42))
                throw new Exception("local attribute .NET comparison failed");
        }
        var localExtended = localAttributes.WriteExtendedCliAssembly();
        var localSnapshot = AssemblyDefinition.ReadExtendedCliAssembly(localExtended);
        if (!Equals(localSnapshot.MainModule.CustomAttributes.Single().GetArguments().Single().Value, 7))
            throw new Exception("local attribute data lost");
        using (var localPe = new PEReader(new MemoryStream(localExtended)))
        {
            var localMd = localPe.GetMetadataReader();
            int localRow = localPe.PEHeaders.MetadataStartOffset + localMd.GetTableMetadataOffset(TableIndex.CustomAttribute);
            foreach (var badConstructor in new ushort[] { 10, 0xfffa, 0 })
            {
                var bad = (byte[])localExtended.Clone();
                System.Buffers.Binary.BinaryPrimitives.WriteUInt16LittleEndian(bad.AsSpan(localRow + 2), badConstructor);
                try { AssemblyDefinition.ReadExtendedCliAssembly(bad); throw new Exception("invalid local attribute constructor admitted"); }
                catch (InvalidDataException) { }
            }
            File.WriteAllText(Path.Combine(output, "LocalAttributes.report.json"), JsonSerializer.Serialize(new { AttributeRows = localRow }) + "\n");
        }
        File.WriteAllBytes(Path.Combine(output, "LocalAttributes.dll"), localExtended);
        const string textValue = "Neo ☃😀\0";
        var strings = new AssemblyBuilder(new("ExtendedStrings", new(1, 0, 0, 0)), core);
        strings.AddClass("Example", "TextSource");
        var textEntry = strings.AddFunction("Text", new(PrimitiveType.String, []));
        textEntry.Emit(OpCode.Ldstr, textValue); textEntry.Return();
        var echoEntry = strings.AddFunction("Echo", new(PrimitiveType.String, [PrimitiveType.String]));
        var textLocal = echoEntry.DeclareLocal(PrimitiveType.String);
        echoEntry.LoadArgument(0); echoEntry.StoreLocal(textLocal); echoEntry.LoadLocal(textLocal); echoEntry.Return();
        var emptyEntry = strings.AddFunction("Empty", new(PrimitiveType.String, []));
        emptyEntry.Emit(OpCode.Ldstr, ""); emptyEntry.Return();
        foreach (var stringImage in new[] { strings.Write(), strings.WriteExtendedCliAssembly() })
        {
            var stringAssembly = Assembly.Load(stringImage);
            if (!Equals(stringAssembly.ManifestModule.ResolveMethod(0x06000001)!.Invoke(null, null), textValue) ||
                !Equals(stringAssembly.ManifestModule.ResolveMethod(0x06000002)!.Invoke(null, [textValue]), textValue) ||
                !Equals(stringAssembly.ManifestModule.ResolveMethod(0x06000003)!.Invoke(null, null), ""))
                throw new Exception("CLI string comparison failed");
        }
        var stringExtended = strings.WriteExtendedCliAssembly();
        if (!AssemblyDefinition.ReadExtendedCliAssembly(stringExtended).MainModule.Functions.First().TryGetSignature(out var stringSignature) ||
            stringSignature!.ReturnType.Primitive != PrimitiveType.String) throw new Exception("String signature lost");
        File.WriteAllBytes(Path.Combine(output, "Strings.dll"), stringExtended);
        using (var stringsPe = new PEReader(new MemoryStream(stringExtended)))
        {
            var stringsMd = stringsPe.GetMetadataReader();
            int userStrings = stringsPe.PEHeaders.MetadataStartOffset + stringsMd.GetHeapMetadataOffset(HeapIndex.UserString);
            var textBody = stringsPe.GetMethodBody(stringsMd.GetMethodDefinition(MetadataTokens.MethodDefinitionHandle(1)).RelativeVirtualAddress).GetILBytes()!;
            int literal = userStrings + (System.Buffers.Binary.BinaryPrimitives.ReadInt32LittleEndian(textBody.AsSpan(1, 4)) & 0xffffff);
            File.WriteAllText(Path.Combine(output, "Strings.report.json"), JsonSerializer.Serialize(new { UserStrings = userStrings, Literal = literal }) + "\n");
        }
        var graph = new AssemblyBuilder(new("ExtendedNominal", new(1, 0, 0, 0)), core);
        var cell = graph.AddClass("Example", "Cell");
        var pair = graph.AddValueType("Example", "Pair");
        foreach (var type in new[] { cell, pair })
        {
            var field = type.AddField("Number", PrimitiveType.Int32, FieldVisibility.Public);
            var constructor = type.AddConstructor([PrimitiveType.Int32]);
            constructor.LoadArgument(0); constructor.LoadArgument(1); constructor.StoreField(field); constructor.Return();
            var read = type.AddMethod("Read", new MethodSignature(PrimitiveType.Int32, [type]));
            if (type.IsValueType) read.GetILGenerator().LoadArgumentAddress(0); else read.LoadArgument(0);
            read.LoadField(field); read.Return();
            var instanceRead = type.AddInstanceMethod("ReadInstance", new(PrimitiveType.Int32, []));
            instanceRead.LoadArgument(0); instanceRead.LoadField(field); instanceRead.Return();
            var set = type.AddInstanceMethod("Set", new(PrimitiveType.Void, [PrimitiveType.Int32]));
            set.LoadArgument(0); set.LoadArgument(1); set.StoreField(field); set.Return();
            var instanceEntry = graph.AddFunction("Example", type == cell ? "ClassInstanceMain" : "StructInstanceMain", new(PrimitiveType.Int32, []));
            var local = instanceEntry.DeclareLocal(type);
            instanceEntry.LoadConstant(17); instanceEntry.NewObject(constructor); instanceEntry.StoreLocal(local);
            if (type.IsValueType) instanceEntry.GetILGenerator().LoadLocalAddress(local); else instanceEntry.LoadLocal(local);
            instanceEntry.LoadConstant(42);
            if (type.IsValueType) instanceEntry.Call(set); else instanceEntry.GetILGenerator().CallVirtual(set);
            if (type.IsValueType) instanceEntry.GetILGenerator().LoadLocalAddress(local); else instanceEntry.LoadLocal(local);
            if (type.IsValueType) instanceEntry.Call(instanceRead); else instanceEntry.GetILGenerator().CallVirtual(instanceRead);
            instanceEntry.Return();
            var entry = graph.AddFunction("Example", type == cell ? "ClassMain" : "StructMain", new(PrimitiveType.Int32, []));
            entry.LoadConstant(42); entry.NewObject(constructor); entry.Call(read); entry.Return();
        }
        var answer = cell.AddVirtualMethod("Answer", new(PrimitiveType.Int32, []));
        answer.LoadConstant(42); answer.Return();
        var virtualMain = graph.AddFunction("Example", "VirtualMain", new(PrimitiveType.Int32, []));
        virtualMain.LoadConstant(17); virtualMain.NewObject(cell.Methods.Single(m => m.IsConstructor));
        virtualMain.GetILGenerator().CallVirtual(answer); virtualMain.Return();
        var loaded = Assembly.Load(graph.Write());
        foreach (int token in new[] { 0x06000001, 0x06000002, 0x06000003, 0x06000004, 0x06000005 })
            if (!Equals(loaded.ManifestModule.ResolveMethod(token)!.Invoke(null, null), 42))
                throw new Exception("ordinary CLI comparison failed");
        var nullCall = graph.AddFunction("Example", "NullVirtualMain", new(PrimitiveType.Int32, []));
        nullCall.LoadDefault(cell); nullCall.GetILGenerator().CallVirtual(answer); nullCall.Return();
        var constant = cell.AddInstanceMethod("Constant", new(PrimitiveType.Int32, []));
        constant.LoadConstant(42); constant.Return();
        var nullNonvirtual = graph.AddFunction("Example", "NullNonvirtualMain", new(PrimitiveType.Int32, []));
        nullNonvirtual.LoadDefault(cell); nullNonvirtual.GetILGenerator().CallVirtual(constant); nullNonvirtual.Return();
        var ordinaryNull = Assembly.Load(graph.Write());
        foreach (var token in new[] { 0x06000006, 0x06000007 })
        try {
            ordinaryNull.ManifestModule.ResolveMethod(token)!.Invoke(null, null);
            throw new Exception("callvirt accepted null receiver");
        } catch (TargetInvocationException ex) when (ex.InnerException is NullReferenceException) { }
        var derived = graph.AddClass("Example", "DerivedCell", cell);
        var extra = derived.AddField("Extra", PrimitiveType.Int32, FieldVisibility.Public);
        var derivedCtor = derived.AddConstructor([PrimitiveType.Int32, PrimitiveType.Int32]);
        derivedCtor.LoadArgument(0); derivedCtor.LoadArgument(1); derivedCtor.Call(cell.Methods.Single(m => m.IsConstructor));
        derivedCtor.LoadArgument(0); derivedCtor.LoadArgument(2); derivedCtor.StoreField(extra); derivedCtor.Return();
        var derivedAnswer = derived.AddOverride("Answer", new(PrimitiveType.Int32, []));
        derivedAnswer.LoadArgument(0); derivedAnswer.LoadField(cell.MetadataFields.Single());
        derivedAnswer.LoadArgument(0); derivedAnswer.LoadField(extra); derivedAnswer.GetILGenerator().Add(); derivedAnswer.Return();
        var derivedMain = graph.AddFunction("Example", "DerivedMain", new(PrimitiveType.Int32, []));
        var view = derivedMain.DeclareLocal(cell);
        derivedMain.LoadConstant(17); derivedMain.LoadConstant(25); derivedMain.NewObject(derivedCtor); derivedMain.StoreLocal(view);
        derivedMain.LoadLocal(view); derivedMain.GetILGenerator().CastReference(derived); derivedMain.GetILGenerator().CallVirtual(answer); derivedMain.Return();
        var ordinaryDerived = Assembly.Load(graph.Write());
        if (!Equals(ordinaryDerived.ManifestModule.ResolveMethod(0x06000008)!.Invoke(null, null), 42))
            throw new Exception("ordinary derived dispatch failed");
        var badCast = graph.AddFunction("Example", "BadCastMain", new(PrimitiveType.Int32, []));
        badCast.LoadConstant(1); badCast.NewObject(cell.Methods.Single(m => m.IsConstructor));
        badCast.GetILGenerator().CastReference(derived); badCast.GetILGenerator().Emit(OpCode.Pop);
        badCast.LoadConstant(42); badCast.Return();
        try {
            Assembly.Load(graph.Write()).ManifestModule.ResolveMethod(0x06000009)!.Invoke(null, null);
            throw new Exception("invalid downcast succeeded");
        } catch (TargetInvocationException ex) when (ex.InnerException is InvalidCastException) { }
        var source = graph.AddClass("Example", "ValueSource"); source.SetAbstractClass();
        var valueField = source.AddField("Value", PrimitiveType.Int32, FieldVisibility.Public);
        var sourceCtor = source.AddConstructor([PrimitiveType.Int32]);
        sourceCtor.LoadArgument(0); sourceCtor.LoadArgument(1); sourceCtor.StoreField(valueField); sourceCtor.Return();
        var sourceRead = source.AddAbstractMethod("Read", new(PrimitiveType.Int32, []));
        var calculate = source.AddInstanceMethod("Calculate", new(PrimitiveType.Int32, []));
        calculate.LoadArgument(0); calculate.GetILGenerator().CallVirtual(sourceRead); calculate.Return();
        var intermediate = graph.AddClass("Example", "IntermediateSource", source); intermediate.SetAbstractClass();
        var intermediateCtor = intermediate.AddConstructor([PrimitiveType.Int32]);
        intermediateCtor.LoadArgument(0); intermediateCtor.LoadArgument(1); intermediateCtor.Call(sourceCtor); intermediateCtor.Return();
        intermediate.Definition.Methods.Add(new NeoCLR.Metadata.Experimental.Model.MethodDefinition("Read", 0x446, new(PrimitiveType.Int32, [])));
        var concrete = graph.AddClass("Example", "ConcreteSource", intermediate);
        var concreteCtor = concrete.AddConstructor([PrimitiveType.Int32]);
        concreteCtor.LoadArgument(0); concreteCtor.LoadArgument(1); concreteCtor.Call(intermediateCtor); concreteCtor.Return();
        var concreteRead = concrete.AddOverride("Read", new(PrimitiveType.Int32, []));
        concreteRead.LoadArgument(0); concreteRead.LoadField(valueField); concreteRead.Return();
        var abstractMain = graph.AddFunction("Example", "AbstractMain", new(PrimitiveType.Int32, []));
        abstractMain.LoadConstant(42); abstractMain.NewObject(concreteCtor); abstractMain.Call(calculate); abstractMain.Return();
        if (!Equals(Assembly.Load(graph.Write()).ManifestModule.ResolveMethod(0x0600000a)!.Invoke(null, null), 42))
            throw new Exception("ordinary abstract dispatch failed");
        NativeAssemblyDefinition.ReadAssembly(graph.WriteNativeAssembly());
        var reference = AssemblyDefinition.ReadNativeAssembly(NeoCLR.Metadata.Experimental.RuntimeAssemblyContainer.WriteLibraryBinary(graph));
        if ((reference.MainModule.Types.Single(t => t.Name == "IntermediateSource").Methods.Single(m => m.Name == "Read").Attributes & 0x540) != 0x440)
            throw new Exception("native snapshot lost abstract override flags");
        var reader = graph.AddInterface("Example", "IValueReader");
        var readContract = reader.AddInterfaceMethod("Read", new(PrimitiveType.Int32, []));
        source.AddInterfaceImplementation(reader);
        var cellReader = graph.AddInterface("Example", "ICellReader");
        var cellReadContract = cellReader.AddInterfaceMethod("ReadInstance", new(PrimitiveType.Int32, []));
        cell.AddInterfaceImplementation(cellReader);
        foreach (var (entryName, ownerCtor, contract, owner) in new[] {
            ("InterfaceMain", concreteCtor, readContract, reader),
            ("CellInterfaceMain", cell.Methods.Single(m => m.IsConstructor), cellReadContract, cellReader) })
        {
            var entry = graph.AddFunction("Example", entryName, new(PrimitiveType.Int32, []));
            var local = entry.DeclareLocal(owner);
            entry.LoadConstant(42); entry.NewObject(ownerCtor); entry.GetILGenerator().CastReference(owner); entry.StoreLocal(local);
            entry.LoadLocal(local); entry.GetILGenerator().CallVirtual(contract); entry.Return();
        }
        var ordinaryInterfaces = Assembly.Load(graph.Write());
        foreach (int token in new[] { 0x0600000b, 0x0600000c })
            if (!Equals(ordinaryInterfaces.ManifestModule.ResolveMethod(token)!.Invoke(null, null), 42))
                throw new Exception("ordinary interface dispatch failed");
        var badInterfaceCast = graph.AddFunction("Example", "BadInterfaceCastMain", new(PrimitiveType.Int32, []));
        badInterfaceCast.LoadConstant(42); badInterfaceCast.NewObject(concreteCtor); badInterfaceCast.GetILGenerator().CastReference(cellReader);
        badInterfaceCast.GetILGenerator().CallVirtual(cellReadContract); badInterfaceCast.Return();
        var nullInterface = graph.AddFunction("Example", "NullInterfaceMain", new(PrimitiveType.Int32, []));
        nullInterface.LoadDefault(reader); nullInterface.GetILGenerator().CallVirtual(readContract); nullInterface.Return();
        var ordinaryFailures = Assembly.Load(graph.Write());
        try { ordinaryFailures.ManifestModule.ResolveMethod(0x0600000d)!.Invoke(null, null); throw new Exception("invalid interface cast succeeded"); }
        catch (TargetInvocationException ex) when (ex.InnerException is InvalidCastException) { }
        try { ordinaryFailures.ManifestModule.ResolveMethod(0x0600000e)!.Invoke(null, null); throw new Exception("null interface call succeeded"); }
        catch (TargetInvocationException ex) when (ex.InnerException is NullReferenceException) { }
        var referenceBox = graph.AddClass("Example", "ReferenceBox");
        var referencePair = graph.AddValueType("Example", "ReferencePair");
        foreach (var holder in new[] { referenceBox, referencePair })
        {
            var item = holder.AddField("Item", cell, FieldVisibility.Public);
            var readerField = holder.AddField("Reader", cellReader, FieldVisibility.Public);
            var ctor = holder.AddConstructor(new MethodSignature(PrimitiveType.Void, [cell]));
            ctor.LoadArgument(0); ctor.LoadArgument(1); ctor.StoreField(item);
            ctor.LoadArgument(0); ctor.LoadArgument(1); ctor.StoreField(readerField); ctor.Return();
            var entry = graph.AddFunction("Example", holder == referenceBox ? "ReferenceFieldMain" : "StructReferenceFieldMain", new(PrimitiveType.Int32, []));
            var original = entry.DeclareLocal(cell);
            var storage = entry.DeclareLocal(holder);
            var copy = entry.DeclareLocal(holder);
            entry.LoadConstant(17); entry.NewObject(cell.Methods.Single(m => m.IsConstructor)); entry.StoreLocal(original);
            entry.LoadLocal(original); entry.NewObject(ctor); entry.StoreLocal(storage);
            entry.LoadLocal(storage); entry.StoreLocal(copy);
            // Both reference copies and value copies retain the referenced object's identity.
            entry.LoadLocal(original); entry.LoadConstant(42); entry.StoreField(cell.MetadataFields.Single(f => f.Name == "Number"));
            if (holder.IsValueType) entry.GetILGenerator().LoadLocalAddress(copy); else entry.LoadLocal(copy);
            entry.LoadDefault(cell); entry.StoreField(item);
            if (holder.IsValueType) entry.GetILGenerator().LoadLocalAddress(copy); else entry.LoadLocal(copy);
            entry.LoadLocal(original); entry.StoreField(item);
            if (holder.IsValueType) entry.GetILGenerator().LoadLocalAddress(copy); else entry.LoadLocal(copy);
            entry.LoadField(readerField); entry.GetILGenerator().CallVirtual(cellReadContract); entry.Return();
        }
        var ordinaryFields = Assembly.Load(graph.Write());
        foreach (int token in new[] { 0x0600000f, 0x06000010 })
            if (!Equals(ordinaryFields.ManifestModule.ResolveMethod(token)!.Invoke(null, null), 42))
                throw new Exception("ordinary reference field identity failed");
        var tuple = graph.CreateExperimentalTuple([cell, pair], ["Cell", "Pair"]);
        var echo = graph.AddFunction("Example", "Echo", new(tuple, [tuple]));
        echo.LoadArgument(0); echo.Return();
        var constantsOnly = new AssemblyBuilder(new("ConstantsOnly", new(1, 0, 0, 0)), core);
        constantsOnly.AddConstant(new("Example.Constants", "Answer", 42.0));
        var constantsImage = constantsOnly.WriteExtendedCliAssembly();
        if (AssemblyDefinition.ReadExtendedCliAssembly(constantsImage).MainModule.Constants.Single().Value != 42.0)
            throw new Exception("constant-only library lost value");
        if (!Equals(Assembly.Load(constantsImage).ManifestModule.GetField("Answer", BindingFlags.Public | BindingFlags.Static)!.GetRawConstantValue(), 42.0))
            throw new Exception("ordinary CLI reflection lost literal constant");
        File.WriteAllBytes(Path.Combine(output, "ConstantsOnly.dll"), constantsImage);
        graph.AddConstant(new("Example.Constants", "Answer", 42.0));
        graph.AddConstant(new("", "NegativeZero", -0.0, MethodVisibility.Internal));
        var constantMain = graph.AddFunction("Example", "ConstantMain", new(PrimitiveType.Int32, []));
        constantMain.LoadConstant(42); constantMain.Return();
        var friendAttribute = graph.Definition.MainModule.ImportReference(core, "System.Runtime.CompilerServices", "InternalsVisibleToAttribute");
        graph.AddCustomAttribute(new(friendAttribute, [new(PrimitiveType.String, "Friend")]));
        graph.Definition.MainModule.CustomAttributes.Add(new(friendAttribute, [new(PrimitiveType.String, "ModuleOnly")]));
        var internalValue = graph.AddFunction("Example", "FriendValue", new(PrimitiveType.Int32, []), MethodVisibility.Internal);
        internalValue.LoadConstant(42); internalValue.Return();
        var image = graph.WriteExtendedCliAssembly();
        var snapshot = AssemblyDefinition.ReadExtendedCliAssembly(image);
        if (!image.SequenceEqual(snapshot.WriteExtendedCliAssembly())) throw new Exception("nominal snapshot changed");
        if (!Equals(snapshot.MainModule.CustomAttributes.Single().GetArguments().Single().Value, "ModuleOnly"))
            throw new Exception("physical module attribute lost or promoted to assembly");
        var friend = snapshot.CustomAttributes.Single();
        if (friend.AttributeType.Name != "InternalsVisibleToAttribute" || !Equals(friend.GetArguments().Single().Value, "Friend"))
            throw new Exception("assembly attribute lost constructor identity or argument");
        var constantValues = snapshot.MainModule.Constants;
        if (constantValues.Count != 2 || constantValues[0].FullName != "Example.Constants.Answer" || constantValues[0].Value != 42.0 ||
            BitConverter.DoubleToInt64Bits(constantValues[1].Value) != long.MinValue || constantValues[1].Visibility != MethodVisibility.Internal)
            throw new Exception("extended module constants lost identity, bits or visibility");
        var types = snapshot.MainModule.Types.ToArray();
        if (types.Length != 10 || types[0].IsValueType || !types[1].IsValueType ||
            types[2].BaseType?.Name != "Cell" || types[0].BaseType?.Name != "Object" || types[1].BaseType?.Name != "ValueType" ||
            types.Take(3).Any(t => t.Fields.Count != 1 || t.Methods.Count != (t.Name == "Cell" ? 6 : t.Name == "Pair" ? 4 : 2))) throw new Exception("nominal declarations lost");
        if ((types.Single(t => t.Name == "Cell").Methods.Single(m => m.Name == "ReadInstance").Attributes & 0x160) != 0x160)
            throw new Exception("implicit implementation requires CLI Virtual/Final/NewSlot");
        using var pe = new PEReader(new MemoryStream(image));
        var md = pe.GetMetadataReader();
        int metadata = pe.PEHeaders.MetadataStartOffset;
        int typeRows = metadata + md.GetTableMetadataOffset(TableIndex.TypeDef);
        int extension = image.AsSpan().IndexOf("NXMD"u8);
        int constantRows = metadata + md.GetTableMetadataOffset(TableIndex.Constant);
        int constantBlob = metadata + md.GetHeapMetadataOffset(HeapIndex.Blob) + MetadataTokens.GetHeapOffset(md.GetConstant(MetadataTokens.ConstantHandle(1)).Value);
        int fieldRows = metadata + md.GetTableMetadataOffset(TableIndex.Field);
        int abstractType = typeRows + 4 * md.GetTableRowSize(TableIndex.TypeDef);
        int derivedBase = typeRows + 3 * md.GetTableRowSize(TableIndex.TypeDef) + 8;
        int methodRows = metadata + md.GetTableMetadataOffset(TableIndex.MethodDef);
        int interfaceRows = metadata + md.GetTableMetadataOffset(TableIndex.InterfaceImpl);
        var implementationHandle = md.MethodDefinitions.Single(h => md.GetString(md.GetMethodDefinition(h).Name) == "ReadInstance" && MetadataTokens.GetRowNumber(md.GetMethodDefinition(h).GetDeclaringType()) == 2);
        int implementationFlags = methodRows + (MetadataTokens.GetRowNumber(implementationHandle) - 1) * md.GetTableRowSize(TableIndex.MethodDef) + 6;
        var virtualHandle = md.MethodDefinitions.Single(h => md.GetString(md.GetMethodDefinition(h).Name) == "Answer" && MetadataTokens.GetRowNumber(md.GetMethodDefinition(h).GetDeclaringType()) == 2);
        int virtualFlags = methodRows + (MetadataTokens.GetRowNumber(virtualHandle) - 1) * md.GetTableRowSize(TableIndex.MethodDef) + 6;
        var abstractHandle = md.MethodDefinitions.Single(h => md.GetString(md.GetMethodDefinition(h).Name) == "Read" && MetadataTokens.GetRowNumber(md.GetMethodDefinition(h).GetDeclaringType()) == 5);
        int abstractMethod = methodRows + (MetadataTokens.GetRowNumber(abstractHandle) - 1) * md.GetTableRowSize(TableIndex.MethodDef);
        if (md.GetMethodDefinition(abstractHandle).RelativeVirtualAddress != 0 || (snapshot.MainModule.Types.Single(t => t.Name == "ValueSource").Attributes & 0x80) == 0)
            throw new Exception("abstract declaration lost");
        int blob = metadata + md.GetHeapMetadataOffset(HeapIndex.Blob);
        var readHandle = md.MethodDefinitions.Single(h => md.GetString(md.GetMethodDefinition(h).Name) == "Read" &&
            MetadataTokens.GetRowNumber(md.GetMethodDefinition(h).GetDeclaringType()) == 3);
        int readRva = md.GetMethodDefinition(readHandle).RelativeVirtualAddress;
        var section = pe.PEHeaders.SectionHeaders.Single(s => readRva >= s.VirtualAddress && readRva < s.VirtualAddress + s.VirtualSize);
        int readBody = section.PointerToRawData + readRva - section.VirtualAddress;
        int readCode = readBody + ((image[readBody] & 3) == 2 ? 1 : (image[readBody + 1] >> 4) * 4);
        if (!image.AsSpan(readCode, 4).SequenceEqual(new byte[] { 0xfe, 0x0a, 0, 0 })) throw new Exception("value field receiver requires ldarga");
        var referenceFieldHandle = md.FieldDefinitions.First(h => md.GetString(md.GetFieldDefinition(h).Name) == "Item");
        int referenceFieldSignature = blob + MetadataTokens.GetHeapOffset(md.GetFieldDefinition(referenceFieldHandle).Signature);
        int readSignature = blob + MetadataTokens.GetHeapOffset(md.GetMethodDefinition(readHandle).Signature);
        int attributeRows = metadata + md.GetTableMetadataOffset(TableIndex.CustomAttribute);
        var firstAttribute = md.GetCustomAttribute(md.CustomAttributes.First());
        int attributeBlob = blob + MetadataTokens.GetHeapOffset(firstAttribute.Value);
        foreach (var (position, value) in new[] { (attributeRows, (byte)0), (attributeRows + 2, (byte)10), (attributeBlob + 1, (byte)2) })
        {
            var bad = (byte[])image.Clone(); bad[position] = value;
            try { AssemblyDefinition.ReadExtendedCliAssembly(bad); throw new Exception("invalid attribute owner/constructor/blob accepted"); }
            catch (InvalidDataException) { }
        }

        foreach (var (position, value) in new[] { (extension + 8, (byte)(image[extension + 8] & 127)), (extension + 16, (byte)3), (constantRows, (byte)8), (constantRows + 2, (byte)1), (constantBlob, (byte)7), (referenceFieldSignature + 1, (byte)0), (referenceFieldSignature + 2, (byte)0x11), (referenceFieldSignature + 3, (byte)12), (interfaceRows, (byte)1), (interfaceRows + 2, (byte)8), (implementationFlags, (byte)0xa6), (abstractType, (byte)1), (abstractMethod, (byte)1), (abstractMethod + 6, (byte)6), (derivedBase, (byte)16), (derivedBase, (byte)12), (derivedBase, (byte)4), (virtualFlags, (byte)0x56), (methodRows + 6, (byte)0x86), (readSignature + 4, (byte)0x12), (fieldRows, (byte)0x16), (typeRows + 2 * md.GetTableRowSize(TableIndex.TypeDef) + 1, (byte)0) })
        {
            var bad = (byte[])image.Clone(); bad[position] = value;
            try { AssemblyDefinition.ReadExtendedCliAssembly(bad); throw new Exception("invalid nominal image accepted"); }
            catch (InvalidDataException) { }
        }
        var nonfinite = (byte[])image.Clone();
        System.Buffers.Binary.BinaryPrimitives.WriteInt64LittleEndian(nonfinite.AsSpan(constantBlob + 1, 8), BitConverter.DoubleToInt64Bits(double.NaN));
        try { AssemblyDefinition.ReadExtendedCliAssembly(nonfinite); throw new Exception("nonfinite constant accepted"); }
        catch (InvalidDataException) { }
        File.WriteAllBytes(Path.Combine(output, "Contracts.dll"), image);
        File.WriteAllText(Path.Combine(output, "report.json"), JsonSerializer.Serialize(new {
            CoreName = core.Name, CoreVersion = core.Version.ToString(), CoreIdentity = $"{core.Name}, Version={core.Version}, Culture=neutral, PublicKeyToken={core.PublicKeyToken}",
            AttributeRows = attributeRows, AttributeBlob = attributeBlob, ConstantRows = constantRows, ConstantBlob = constantBlob, ReferenceFieldSignature = referenceFieldSignature, InterfaceRows = interfaceRows, ImplementationFlags = implementationFlags, AbstractType = abstractType, AbstractMethod = abstractMethod, DerivedBase = derivedBase, VirtualFlags = virtualFlags, MethodRows = methodRows, TypeRows = typeRows, TypeRowSize = md.GetTableRowSize(TableIndex.TypeDef), FieldRows = fieldRows, ReadSignature = readSignature, ReadCode = readCode
        }) + "\n");
        Console.WriteLine("PASS class/struct ancestry, constructors, fields, instance/static/virtual methods, null checks, structural nominal components and ordinary CLI comparison");
    }
}
