using Mono.Cecil;
using System.Text.Json;

static class SignatureProbe
{
    public static void Write(string output, bool entryOnly = false)
    {
        output = Path.GetFullPath(output);
        if (Directory.Exists(output)) throw new IOException("Output directory must not exist.");
        Directory.CreateDirectory(output);
        var corePath = Path.Combine(output, CoreDeclarations.Identity + ".dll");
        CoreDeclarations.Write(corePath, unionProbe: true, collectionProbe: true);
        using var core = AssemblyDefinition.ReadAssembly(corePath);
        var module = core.MainModule;
        var result = module.GetType("System.Result`2");
        var owner = new GenericInstanceType(result);
        owner.GenericArguments.Add(module.TypeSystem.String);
        owner.GenericArguments.Add(module.GetType(FileBindings.ReadError));
        var checks = new List<string>();
        void Check(string name, bool success)
        {
            if (!success) throw new Exception("Signature check failed: " + name);
            checks.Add(name);
        }
        void Reject(string name, Action action)
        {
            try { action(); }
            catch (InvalidDataException) { checks.Add(name); return; }
            throw new Exception("Malformed signature accepted: " + name);
        }
        var entryOwner = new TypeDefinition("Probe", "Entry", TypeAttributes.Public, module.TypeSystem.Object);
        var entry = new MethodDefinition("Main", MethodAttributes.Public | MethodAttributes.Static, module.TypeSystem.Void);
        entryOwner.Methods.Add(entry);
        Check("Parameterless entry", !EntryPointBindings.HasArguments(entry, false));
        entry.Parameters.Add(new ParameterDefinition(new ArrayType(module.TypeSystem.String)));
        Check("String vector entry", EntryPointBindings.HasArguments(entry, true));
        Reject("Entry arguments outside collection profile", () => EntryPointBindings.HasArguments(entry, false));
        foreach (var invalidType in new TypeReference[] {
            module.TypeSystem.String, new ArrayType(module.TypeSystem.Int32),
            new ArrayType(module.TypeSystem.String, 2),
            new ByReferenceType(new ArrayType(module.TypeSystem.String)) })
        {
            entry.Parameters[0].ParameterType = invalidType;
            Reject("Entry argument type " + invalidType.FullName, () => EntryPointBindings.HasArguments(entry, true));
        }
        entry.Parameters[0].ParameterType = new ArrayType(module.TypeSystem.String);
        entry.Parameters.Add(new ParameterDefinition(module.TypeSystem.Int32));
        Reject("Multiple entry arguments", () => EntryPointBindings.HasArguments(entry, true));
        entry.Parameters.RemoveAt(1);
        entry.IsStatic = false;
        Reject("Instance entry", () => EntryPointBindings.HasArguments(entry, true));
        entry.IsStatic = true;
        entry.ReturnType = module.TypeSystem.Int32;
        Check("Integer entry", EntryPointBindings.HasArguments(entry, true));
        entry.ReturnType = module.TypeSystem.Boolean;
        Reject("Boolean entry", () => EntryPointBindings.HasArguments(entry, true));
        GenericInstanceType EntryGeneric(string name, params TypeReference[] arguments) {
            var type = new GenericInstanceType(module.GetType(name));
            foreach (var argument in arguments) type.GenericArguments.Add(argument);
            return type;
        }
        foreach (var entryResult in new TypeReference[] {
            EntryGeneric("System.Result`2", module.TypeSystem.Int32, module.TypeSystem.String),
            EntryGeneric("System.Concurrency.Tasks.Task`1", module.TypeSystem.Int32),
            EntryGeneric("System.Concurrency.Tasks.Task`1", EntryGeneric("System.Result`2", module.TypeSystem.Int32, module.TypeSystem.String)) }) {
            entry.ReturnType = entryResult;
            Check("Entry return " + entryResult.FullName, EntryPointBindings.HasArguments(entry, true));
            Reject("Entry return outside collection profile " + entryResult.FullName, () => EntryPointBindings.HasArguments(entry, false));
        }
        foreach (var invalidResult in new TypeReference[] {
            EntryGeneric("System.Result`2", module.TypeSystem.String, module.TypeSystem.String),
            EntryGeneric("System.Concurrency.Tasks.Task`1", module.TypeSystem.String),
            EntryGeneric("System.Concurrency.Tasks.Task`1", EntryGeneric("System.Concurrency.Tasks.Task`1", module.TypeSystem.Int32)),
            new ByReferenceType(module.TypeSystem.Int32) }) {
            entry.ReturnType = invalidResult;
            Reject("Invalid entry return " + invalidResult.FullName, () => EntryPointBindings.HasArguments(entry, true));
        }
        entry.ReturnType = module.TypeSystem.Void;
        entry.GenericParameters.Add(new GenericParameter("T", entry));
        Reject("Generic entry", () => EntryPointBindings.HasArguments(entry, true));
        if (entryOnly) {
            File.WriteAllText(Path.Combine(output, "entry-signatures.json"), JsonSerializer.Serialize(checks, new JsonSerializerOptions { WriteIndented = true }));
            return;
        }
        var cancellationToken = module.GetType(CancellationBindings.Token);
        Check("Cancellation token source-reference layout", CancellationBindings.IsTokenLayout(cancellationToken));
        cancellationToken.Fields[0].FieldType = module.TypeSystem.Int32;
        Reject("Cancellation token scalar layout", () => CancellationBindings.IsTokenLayout(cancellationToken));
        cancellationToken.Fields[0].FieldType = module.GetType(CancellationBindings.Source);
        foreach (var cancellationName in CancellationBindings.Names)
            foreach (var member in module.GetType(cancellationName).Methods)
            {
                Check("Cancellation library member " + member.FullName,
                    CancellationBindings.Bind(member, member, member.IsConstructor, true) is not null);
                if (member.IsAssembly)
                    Reject("Cancellation application helper access " + member.FullName,
                        () => CancellationBindings.Bind(member, member, member.IsConstructor, false));
            }
        var cancel = module.GetType(CancellationBindings.Source).Methods.Single(m => m.Name == "Cancel");
        cancel.Attributes |= MethodAttributes.Static;
        Reject("Cancellation static request mismatch", () => CancellationBindings.Bind(cancel, cancel, false, false));
        cancel.Attributes &= ~MethodAttributes.Static;
        foreach (var name in new[] { "op_Equality", "op_Inequality" })
        {
            var method = module.GetType("System.String").Methods.Single(m => m.Name == name);
            var binding = StringBindings.Bind(method, method, false);
            Check("String operator " + name, method.IsPublic && method.IsStatic && method.IsSpecialName
                && binding is { Result: "Boolean" } && binding.Arguments.SequenceEqual(new[] { "String", "String" }));
        }
        Check("Opaque Value metadata identity", GenericUnionBindings.Type(module.GetType("System.Runtime.Value")) == "Value");
        Check("Unsigned byte array load", ManagedArrayBindings.Type(new ArrayType(module.TypeSystem.Byte)) == "arrayref<Byte>");
        Reject("Array signedness mismatch", () => ManagedArrayBindings.CheckElement(Mono.Cecil.Cil.Code.Ldelem_I1, "Byte", null));
        Reject("Array token mismatch", () => ManagedArrayBindings.CheckElement(Mono.Cecil.Cil.Code.Stelem_Any, "Int32", "Double"));
        InterfaceBindings.Validate(module);
        foreach (var contractName in new[]{"EquatableTo", "ComparableTo", "ConvertibleInto", "Closable"}) {
            var contract = module.GetType("System." + contractName + "`1");
            var closed = new GenericInstanceType(contract); closed.GenericArguments.Add(module.TypeSystem.Int32);
            var member = contract.Methods.Single();
            Check(contractName + " closed interface signature", InterfaceBindings.Bind(Reference(member, closed), member) is not null);
            var mismatch = Reference(member, closed); mismatch.ReturnType = module.TypeSystem.String;
            Reject(contractName + " mismatched result", () => InterfaceBindings.Bind(mismatch, member));
        }
        var clone = module.GetType("System.Clonable");
        Check("Clonable native Self signature", clone.GenericParameters.Count == 0
            && clone.Methods.Single().ReturnType.FullName == "System.Runtime.CompilerServices.Self");
        Reject("Clonable erased receiver call", () => InterfaceBindings.Bind(clone.Methods.Single(), clone.Methods.Single()));
        clone.Methods.Single().ReturnType = module.TypeSystem.Object;
        Reject("Clonable erased result", () => InterfaceBindings.Validate(module));
        clone.Methods.Single().ReturnType = module.GetType("System.Runtime.CompilerServices.Self");
        var comparableParameter = module.GetType("System.ComparableTo`1").GenericParameters[0];
        comparableParameter.Attributes = GenericParameterAttributes.Covariant;
        Reject("ComparableTo invariance", () => InterfaceBindings.Validate(module));
        comparableParameter.Attributes = GenericParameterAttributes.NonVariant;
        NativeMemoryBindings.Validate(module);
        var native = module.GetType(NativeMemoryBindings.Owner);
        var allocate = native.Methods.Single(m => m.Name == "Alloc" && m.Parameters.Count == 1);
        Check("Native allocation signature", NativeMemoryBindings.Bind(allocate, allocate)?.Result == "Void*");
        var invalidAllocation = new MethodReference("Alloc", module.TypeSystem.Int32, native);
        invalidAllocation.Parameters.Add(new ParameterDefinition(module.TypeSystem.UIntPtr));
        Reject("Native allocation return mismatch", () => NativeMemoryBindings.Bind(invalidAllocation, allocate));
        EnumBindings.Validate(module);
        var flagsField = module.GetType(EnumBindings.Flags).Fields.Single(f => f.Name == "value__");
        flagsField.FieldType = module.TypeSystem.Int64;
        Reject("BindingFlags underlying type mismatch", () => EnumBindings.Validate(module));
        flagsField.FieldType = module.TypeSystem.Int32;
        EnumBindings.Validate(module, EnumBindings.TaskState);
        var state = module.GetType(EnumBindings.TaskState);
        Check("TaskState is a normal enum", state.IsEnum && state.CustomAttributes.Count == 0);
        var cancelled = state.Fields.Single(f => f.Name == "Cancelled");
        cancelled.Constant = 99;
        Reject("TaskState literal contract mismatch", () => EnumBindings.Validate(module, EnumBindings.TaskState));
        cancelled.Constant = 2;
        EnumBindings.Validate(module, EnumBindings.EntryKind);
        var entryKind = module.GetType(EnumBindings.EntryKind);
        foreach (var helper in module.GetType("System.Enum").Methods.Where(m => m.IsStatic))
        {
            if (!helper.HasGenericParameters)
            {
                Check("Enum TypeInfo overload " + helper.Name, EnumHelpersBindings.Bind(helper, helper) is not null);
                continue;
            }
            var call = new GenericInstanceMethod(helper);
            call.GenericArguments.Add(entryKind);
            Check("Enum generic overload " + helper.Name, EnumHelpersBindings.Bind(call, helper) is not null);
            var attributes = helper.GenericParameters[0].Attributes;
            helper.GenericParameters[0].Attributes = GenericParameterAttributes.NonVariant;
            Reject("Enum missing value constraint " + helper.Name, () => EnumHelpersBindings.Bind(call, helper));
            helper.GenericParameters[0].Attributes = attributes;
            call.GenericArguments[0] = module.TypeSystem.Int32;
            Reject("Enum non-enum argument " + helper.Name, () => EnumHelpersBindings.Bind(call, helper));
        }
        EnumHelpersBindings.Reset();

        Check("EntryKind is a non-flags enum", entryKind.IsEnum && !entryKind.HasNestedTypes && entryKind.CustomAttributes.Count == 0);
        var directoryKind = entryKind.Fields.Single(f => f.Name == "Directory");
        directoryKind.Constant = 99;
        Reject("EntryKind literal contract mismatch", () => EnumBindings.Validate(module, EnumBindings.EntryKind));
        directoryKind.Constant = 2;
        var outcome = new GenericInstanceType(module.GetType("System.Concurrency.Tasks.TaskOutcome`1"));
        outcome.GenericArguments.Add(module.TypeSystem.String);
        Check("TaskOutcome is an ordinary union payload", GenericUnionBindings.Type(outcome) == "System.Concurrency.Tasks.TaskOutcome<String>");
        Check("TaskOutcome implements UnionValue without Result propagation",
            outcome.Resolve().Interfaces.Select(i => i.InterfaceType.FullName).SequenceEqual(new[] { StandardUnionLibrary.ProtocolName }));
        var task = new GenericInstanceType(module.GetType("System.Concurrency.Tasks.Task`1"));
        task.GenericArguments.Add(module.TypeSystem.String);
        var getOutcome = task.Resolve().Methods.Single(m => m.Name == "get_Outcome");
        Check("Task exposes optional terminal outcome", TaskBindings.Bind(Reference(getOutcome, task), getOutcome, false, false)?.Result == "System.Optional<System.Concurrency.Tasks.TaskOutcome<String>>");
        var wrongOutcome = Reference(getOutcome, task);
        wrongOutcome.ReturnType = module.TypeSystem.String;
        Reject("Task outcome signature mismatch", () => TaskBindings.Bind(wrongOutcome, getOutcome, false, false));
        ReflectionBindings.Validate(module);
        Check("Old reflection descriptor namespace is absent", module.GetType("System.Reflection.TypeInfo") is null);
        var fieldsMethod = module.GetType("System.Introspection.TypeInfo").Methods.Single(m => m.Name == "GetFields" && m.Parameters.Count == 0);
        Check("Reflection returns descriptor sequence", ReflectionBindings.Bind(fieldsMethod, fieldsMethod)?.Result == "System.Collections.Sequence<System.Introspection.FieldInfo>");
        foreach (var info in ReflectionBindings.ReferenceTypes.Where(n => n.StartsWith("System.Introspection.")))
            Check(info + " has no array-returning methods", !module.GetType(info).Methods.Any(m => m.ReturnType is ArrayType));
        var fieldsReference = Reference(fieldsMethod, fieldsMethod.DeclaringType);
        fieldsReference.ReturnType = module.TypeSystem.Int32;
        Reject("Reflection return mismatch", () => ReflectionBindings.Bind(fieldsReference, fieldsMethod));
        var descriptorType = module.GetType("System.Introspection.FieldInfo");
        var descriptorBase = descriptorType.BaseType;
        descriptorType.BaseType = module.TypeSystem.Object;
        Reject("Reflection hierarchy mismatch", () => ReflectionBindings.Validate(module));
        descriptorType.BaseType = descriptorBase;
        var arrayDefinition = module.GetType("System.Array`1");
        var arrayOwner = new GenericInstanceType(arrayDefinition);
        arrayOwner.GenericArguments.Add(module.TypeSystem.Int32);
        arrayDefinition.GenericParameters[0].Attributes = GenericParameterAttributes.Covariant;
        var forEach = arrayDefinition.Methods.Single(m => m.Name == "ForEach");
        var forEachCall = Reference(forEach, arrayOwner);
        Reject("Mutable Array<T> remains invariant", () => ArrayCallbackBindings.Bind(forEachCall, forEach));
        arrayDefinition.GenericParameters[0].Attributes = GenericParameterAttributes.NonVariant;
        Check("Closed Array<T>.ForEach instance", ArrayCallbackBindings.Bind(forEachCall, forEach)?.Name == "System.Array<Int32>::ForEach");
        forEachCall.HasThis = false;
        Reject("Array<T>.ForEach requires receiver", () => ArrayCallbackBindings.Bind(forEachCall, forEach));
        forEachCall.HasThis = true;
        var empty = arrayDefinition.Methods.Single(m => m.Name == "get_Empty");
        var emptyCall = Reference(empty, arrayOwner);
        Check("Array<T>.Empty result", ArrayCallbackBindings.Bind(emptyCall, empty)?.Result == "arrayref<Int32>");
        emptyCall.ReturnType = module.TypeSystem.Int32;
        Reject("Array<T>.Empty return mismatch", () => ArrayCallbackBindings.Bind(emptyCall, empty));
        arrayOwner.GenericArguments[0] = new PointerType(module.TypeSystem.Int32);
        Reject("Array<T> unsupported element", () => ArrayCallbackBindings.Bind(forEachCall, forEach));
        var ok = module.GetType("System.Result").NestedTypes.Single(t => t.Name == "Ok`1");
        var writableCase = new GenericInstanceType(ok); writableCase.GenericArguments.Add(module.TypeSystem.Int32);
        Check("Standard union case payload is read-only", !ok.Methods.Any(m => m.Name == "set_Value"));
        var getter = ok.Methods.Single(m => m.Name == "get_Value");
        Check("Case payload getter preserves value receiver", GenericUnionBindings.Bind(Reference(getter, writableCase), getter)?.Result == "Int32");
        var nested = new GenericInstanceType(ok);
        nested.GenericArguments.Add(new ArrayType(result.GenericParameters[0]));
        var shape = new ByReferenceType(nested);
        var before = shape.FullName;
        Check("Recursive type argument under vector and byref", RuntimeSignatures.Close(shape, owner).FullName
            == "System.Result/Ok`1<System.String[]>&");
        Check("Input signature remains unchanged", shape.FullName == before);
        var caller = new TypeDefinition("Test", "Caller`2", TypeAttributes.Class);
        caller.GenericParameters.Add(new GenericParameter("A", caller));
        caller.GenericParameters.Add(new GenericParameter("B", caller));
        var nestedCaller = new GenericInstanceType(module.GetType("System.Collections.Iterable`1"));
        nestedCaller.GenericArguments.Add(caller.GenericParameters[1]);
        var nestedOwner = new GenericInstanceType(result);
        nestedOwner.GenericArguments.Add(caller.GenericParameters[0]);
        nestedOwner.GenericArguments.Add(nestedCaller);
        Check("Nested caller parameters are substituted simultaneously",
            ReferenceEquals(RuntimeSignatures.Close(result.GenericParameters[1], nestedOwner,
                allowOpenMethodParameters: true), nestedCaller));
        Reject("Open nested caller still requires library admission", () =>
            RuntimeSignatures.Close(result.GenericParameters[1], nestedOwner));

        var extraction = result.Methods.Single(m => m.Name == "TryGetResidual");
        var reference = Reference(extraction, owner);
        var matched = RuntimeSignatures.Match(reference, extraction, ResultBindings.Type);
        Check("Closed residual parameter", matched.Args.SequenceEqual(new[] { FileBindings.ReadError + "&" }) && matched.Result == "Boolean");
        reference.ReturnType = module.TypeSystem.Int32;
        Reject("Return mismatch", () => RuntimeSignatures.Match(reference, extraction, ResultBindings.Type));
        reference = Reference(extraction, owner);
        reference.Parameters[0].ParameterType = new ByReferenceType(module.TypeSystem.String);
        Reject("Parameter mismatch", () => RuntimeSignatures.Match(reference, extraction, ResultBindings.Type));
        reference = Reference(extraction, owner);
        reference.HasThis = false;
        Reject("Receiver mismatch", () => RuntimeSignatures.Match(reference, extraction, ResultBindings.Type));
        var shortOwner = new GenericInstanceType(result);
        shortOwner.GenericArguments.Add(module.TypeSystem.String);
        Reject("Owner arity mismatch", () => RuntimeSignatures.Match(Reference(extraction, shortOwner), extraction, ResultBindings.Type));
        Reject("Out of range generic index", () => RuntimeSignatures.Close(result.GenericParameters[1], shortOwner));
        var openMethod = new MethodReference("Open", module.TypeSystem.Void, result);
        var methodParameter = new GenericParameter("M", openMethod);
        openMethod.GenericParameters.Add(methodParameter);
        Reject("Open method parameter", () => RuntimeSignatures.Close(methodParameter, owner));
        Reject("Pointer requires separate admission", () => RuntimeSignatures.Close(new PointerType(module.TypeSystem.Int32), owner));
        Reject("Multidimensional array requires separate admission", () => RuntimeSignatures.Close(new ArrayType(module.TypeSystem.Int32, 2), owner));
        Reject("Modifier requires explicit semantics", () => RuntimeSignatures.Close(new RequiredModifierType(module.TypeSystem.Int32, module.TypeSystem.String), owner));
        Reject("Nested managed reference", () => RuntimeSignatures.Close(new ByReferenceType(new ByReferenceType(module.TypeSystem.Int32)), owner));
        TypeReference deep = module.TypeSystem.Int32;
        for (var n = 0; n < 34; n++) deep = new ArrayType(deep);
        Reject("Nesting limit", () => RuntimeSignatures.Close(deep, owner));
        Check("CLI VOID return has no result", RuntimeSignatures.Map(module.TypeSystem.Void, _ => null, returns: true) == "void");
        var namedVoid = new TypeReference("System", "Void", module, module, true);
        Check("Named Void storage is a type", RuntimeSignatures.Map(namedVoid, _ => null) == "Void");
        Check("Named Void value return is a type", RuntimeSignatures.Map(namedVoid, _ => null, returns: true) == "Void");
        var voidOwner = new GenericInstanceType(result);
        voidOwner.GenericArguments.Add(namedVoid);
        voidOwner.GenericArguments.Add(module.GetType(FileBindings.WriteError));
        Check("Generic Void result remains a carrier", RuntimeSignatures.Map(voidOwner, ResultBindings.Type, returns: true)
            == "System.Result<Void,System.Storage.FileWriteError>");
        var stringType = module.GetType("System.String");
        var join = stringType.Methods.Single(m => m.Name == "Join");
        Check("String.Join separator and array", StringBindings.Bind(Reference(join, stringType), join, false)?.Arguments.SequenceEqual(new[] { "String", "arrayref<String>" }) == true);
        var malformedJoin = Reference(join, stringType);
        malformedJoin.Parameters[1].ParameterType = new ArrayType(module.TypeSystem.Int32);
        Reject("String.Join rejects another element type", () => StringBindings.Bind(malformedJoin, join, false));
        var builder = module.GetType(StringBuilderBindings.Name);
        var append = builder.Methods.Single(m => m.Name == "Append");
        Check("StringBuilder fluent return", StringBuilderBindings.Bind(Reference(append, builder), append, false)?.Result == StringBuilderBindings.Name);
        var malformedAppend = Reference(append, builder);
        malformedAppend.ReturnType = module.TypeSystem.String;
        Reject("StringBuilder rejects changed return", () => StringBuilderBindings.Bind(malformedAppend, append, false));
        var stringConstructor = stringType.Methods.Single(StringBindings.IsSequenceConstructor);
        Check("String converts to Sequence", InterfaceBindings.Convert("String", "System.Collections.Sequence<Char>") == "castclass System.Collections.Sequence<Char>\n");
        Check("String converts to Collection", InterfaceBindings.Converts("String", "System.Collections.Collection<Char>"));
        Check("String assignment needs no interface cast", !InterfaceBindings.Converts("String", "String"));
        Check("String Sequence constructor", StringBindings.Construct(Reference(stringConstructor, stringType), stringConstructor) == "System.Collections.Sequence<Char>");
        var badConstructor = Reference(stringConstructor, stringType);
        badConstructor.Parameters[0].ParameterType = module.TypeSystem.Int32;
        Reject("String constructor wrong element contract", () => StringBindings.Construct(badConstructor, stringConstructor));
        badConstructor = Reference(stringConstructor, stringType);
        badConstructor.HasThis = false;
        Reject("String constructor static receiver", () => StringBindings.Construct(badConstructor, stringConstructor));
        var explicitCount = stringType.Methods.Single(OpaqueLibrary.MatchesStringCount);
        Check("String Count is interface-only", !stringType.Properties.Any(p => p.Name == "Count") && explicitCount.IsPrivate);
        explicitCount.IsPrivate = false;
        explicitCount.IsPublic = true;
        Check("String Count rejects a public mapping", !OpaqueLibrary.MatchesStringCount(explicitCount));
        explicitCount.IsPublic = false;
        explicitCount.IsPrivate = true;
        foreach (var (methodName, expectedNames) in new[] {
            ("Intern", new[]{"text"}), ("Concat", new[]{"left", "right"}),
            ("CompareOrdinal", new[]{"left", "right"}), ("Equals", new[]{"other"}),
            ("ContainsOrdinal", new[]{"substring"}), ("StartsWithOrdinal", new[]{"prefix"}),
            ("EndsWithOrdinal", new[]{"suffix"}), ("SliceUtf8", new[]{"byteStart", "byteLength"}) }) {
            var method = stringType.Methods.Single(m => m.Name == methodName && (methodName != "Concat" || m.Parameters[0].ParameterType.MetadataType == MetadataType.String));
            Check("String " + methodName + " meaningful parameter names", method.Parameters.Select(p => p.Name).SequenceEqual(expectedNames));
        }
        Check("String constructor characters parameter", stringConstructor.Parameters.Single().Name == "characters");
        var intern = stringType.Methods.Single(m => m.Name == "Intern");
        Check("String Intern static contract", StringBindings.Bind(Reference(intern, stringType), intern, false)?.Result == "String");
        Reject("String Intern rejects static callvirt", () => StringBindings.Bind(Reference(intern, stringType), intern, true));
        var badIntern = Reference(intern, stringType);
        badIntern.Parameters[0].ParameterType = module.TypeSystem.Int32;
        Reject("String Intern rejects wrong operand", () => StringBindings.Bind(badIntern, intern, false));
        var concat = stringType.Methods.Single(m => m.Name == "Concat" && m.Parameters[0].ParameterType.MetadataType == MetadataType.String);
        var objectConcat = stringType.Methods.Single(m => m.Name == "Concat" && m.Parameters[0].ParameterType.MetadataType == MetadataType.Object);
        Check("Object Concat static contract", StringBindings.Bind(Reference(objectConcat, stringType), objectConcat, false)?.Arguments.SequenceEqual(new[] { "System.Object", "System.Object" }) == true);
        Reject("Static String callvirt", () => StringBindings.Bind(Reference(concat, stringType), concat, true));
        var wrongStringArgument = Reference(concat, stringType);
        wrongStringArgument.Parameters[0].ParameterType = module.TypeSystem.Int32;
        Reject("String argument mismatch", () => StringBindings.Bind(wrongStringArgument, concat, false));
        Check("String IsEmpty property", stringType.Properties.Any(p => p.Name == "IsEmpty" && p.GetMethod.Name == "get_IsEmpty"));
        var utf8Type = module.GetType(Utf8Bindings.Owner);
        foreach (var method in utf8Type.Methods.Where(m => m.Name is "Encode" or "Decode"))
        {
            Check("Utf8 " + method.Name, Utf8Bindings.Bind(Reference(method, utf8Type), method)?.Name == Utf8Bindings.Owner + "::" + method.Name);
            var wrong = Reference(method, utf8Type);
            wrong.Parameters[0].ParameterType = module.TypeSystem.Int32;
            Reject("Utf8 invalid " + method.Name + " argument", () => Utf8Bindings.Bind(wrong, method));
            wrong = Reference(method, utf8Type);
            wrong.HasThis = true;
            Reject("Utf8 instance " + method.Name, () => Utf8Bindings.Bind(wrong, method));
        }
        var addressType = module.GetType(IPAddressBindings.Root);
        var parseAddress = addressType.Methods.Single(m => m.Name == "Parse");
        Check("IPAddress parse mapping", IPAddressBindings.Bind(Reference(parseAddress, addressType), parseAddress)?.Name == IPAddressBindings.Root + "::Parse");
        var invalidAddressCall = Reference(parseAddress, addressType);
        invalidAddressCall.Parameters[0].ParameterType = module.TypeSystem.Int32;
        Reject("IPAddress argument mismatch", () => IPAddressBindings.Bind(invalidAddressCall, parseAddress));
        var closedMarker = addressType.CustomAttributes.Single(a => a.AttributeType.FullName.EndsWith("ClosedHierarchyAttribute"));
        addressType.CustomAttributes.Remove(closedMarker);
        Reject("IPAddress requires closed family", () => IPAddressBindings.Validate(addressType));
        addressType.CustomAttributes.Add(closedMarker);
        using (var externalAddressModule = ModuleDefinition.CreateModule("ExternalAddresses", ModuleKind.Dll)) {
            externalAddressModule.Types.Add(new TypeDefinition("", "ForgedAddress", TypeAttributes.Public | TypeAttributes.Class,
                externalAddressModule.ImportReference(addressType)));
            Reject("External IPAddress inheritance", () => IPAddressBindings.RejectExternalBranches([externalAddressModule]));
        }
        ErrorBindings.Reset(module);
        var jsonRoot = module.GetType(JsonBindings.Root);
        foreach (var name in JsonBindings.Names) {
            var jsonType = module.GetType(name);
            JsonBindings.Validate(jsonType);
            foreach (var member in jsonType.Methods.Where(m => m.IsPublic)) {
                if (JsonBindings.IsProvider(jsonType))
                    Reject("JSON helpers remain internal " + member.FullName, () => JsonBindings.Bind(member, member, member.IsConstructor, false));
                else if (member.HasGenericParameters) {
                    var call = new GenericInstanceMethod(member);
                    call.GenericArguments.Add(module.TypeSystem.String);
                    Check("JSON generic member " + member.FullName, JsonBindings.Bind(call, member, false, false) is not null);
                    var resultType = member.ReturnType;
                    member.ReturnType = module.TypeSystem.Object;
                    Reject("JSON generic result contract " + member.FullName, () => JsonBindings.Bind(call, member, false, false));
                    member.ReturnType = resultType;
                    var parameterAttributes = member.GenericParameters[0].Attributes;
                    member.GenericParameters[0].Attributes = GenericParameterAttributes.ReferenceTypeConstraint;
                    Reject("JSON generic constraints " + member.FullName, () => JsonBindings.Bind(call, member, false, false));
                    member.GenericParameters[0].Attributes = parameterAttributes;
                    call.GenericArguments.Add(module.TypeSystem.Int32);
                    Reject("JSON generic arity " + member.FullName, () => JsonBindings.Bind(call, member, false, false));
                } else
                    Check("JSON public member " + member.FullName, JsonBindings.Bind(member, member, member.IsConstructor, false) is not null);
            }
        }
        foreach (var leaf in JsonBindings.Leaves) {
            Check("JSON leaf upcast " + leaf, JsonBindings.Assignable(leaf, JsonBindings.Root));
            Check("JSON root cannot downcast implicitly " + leaf, !JsonBindings.Assignable(JsonBindings.Root, leaf));
        }
        Check("JSON mutation is kind-specific", !jsonRoot.Methods.Any(m => m.Name is "Add" or "Field" or "Item"));
        using (var externalJson = ModuleDefinition.CreateModule("ExternalJson", ModuleKind.Dll)) {
            externalJson.Types.Add(new TypeDefinition("", "ForgedJson", TypeAttributes.Public | TypeAttributes.Class,
                externalJson.ImportReference(jsonRoot)));
            Reject("External JSON branches", () => JsonBindings.RejectExternalBranches([externalJson]));
        }
        var jsonMarker = jsonRoot.CustomAttributes.Single(a => a.AttributeType.FullName.EndsWith("ClosedHierarchyAttribute"));
        jsonRoot.CustomAttributes.Remove(jsonMarker);
        Reject("JSON requires closed family", () => JsonBindings.Validate(jsonRoot));
        jsonRoot.CustomAttributes.Add(jsonMarker);
        var jsonRead = module.GetType(JsonBindings.Prefix + "JsonSerializer").Methods.Single(m => m.Name == "DeserializeNode" && !m.HasGenericParameters && m.Parameters.Count == 1 && m.Parameters[0].ParameterType.MetadataType == MetadataType.String);
        var invalidJsonRead = Reference(jsonRead, jsonRead.DeclaringType);
        invalidJsonRead.Parameters[0].ParameterType = module.TypeSystem.Int32;
        Reject("JSON rejects forged deserialize signature", () => JsonBindings.Bind(invalidJsonRead, jsonRead, false, false));
        var objectRead = module.GetType(JsonBindings.Prefix + "JsonSerializer").Methods.Single(m => m.Name == "Deserialize" && m.Parameters.Count == 2 && m.Parameters[0].ParameterType.MetadataType == MetadataType.String);
        var invalidObjectRead = Reference(objectRead, objectRead.DeclaringType);
        invalidObjectRead.Parameters[1].ParameterType = module.TypeSystem.Object;
        Reject("JSON mapping requires TypeInfo", () => JsonBindings.Bind(invalidObjectRead, objectRead, false, false));
        var pathType = module.GetType("System.Storage.Path");
        var combine = pathType.Methods.Single(m => m.Name == "Combine");
        var pathCall = Reference(combine, pathType);
        Check("Path static mapping", PathBindings.Bind(pathCall, combine)?.Name == "System.Storage.Path::Combine");
        pathCall.Parameters[0].ParameterType = module.TypeSystem.Int32;
        Reject("Path argument mismatch", () => PathBindings.Bind(pathCall, combine));
        pathCall = Reference(combine, pathType);
        pathCall.HasThis = true;
        Reject("Path receiver mismatch", () => PathBindings.Bind(pathCall, combine));
        var integerType = module.GetType("System.Int32");
        var divide = integerType.Methods.Single(m => m.Name == "Divide");
        var divisionCall = Reference(divide, integerType);
        Check("Division Result mapping", Int32Bindings.Bind(divisionCall, divide)?.Result == "System.Result<Int32,System.IntegerDivisionError>");
        divisionCall.ReturnType = module.TypeSystem.Int32;
        Reject("Division return mismatch", () => Int32Bindings.Bind(divisionCall, divide));
        divisionCall = Reference(divide, integerType);
        divisionCall.Parameters[1].ParameterType = module.TypeSystem.String;
        Reject("Division argument mismatch", () => Int32Bindings.Bind(divisionCall, divide));
        var compare = integerType.Methods.Single(m => m.Name == "CompareTo");
        var compareCall = Reference(compare, integerType);
        Check("Int32 managed receiver mapping", Int32Bindings.Bind(compareCall, compare)?.Arguments.SequenceEqual(new[] { "Int32&", "Int32" }) == true);
        compareCall.HasThis = false;
        Reject("Int32 instance receiver mismatch", () => Int32Bindings.Bind(compareCall, compare));
        var math = module.Types.Single(t => t.Namespace == "System.Math" && NamespaceFunctions.IsContainer(t));
        var sqrt = math.Methods.Single(m => m.Name == "Sqrt");
        var sqrtCall = Reference(sqrt, math);
        Check("Double Math mapping", DoubleBindings.Bind(sqrtCall, sqrt)?.Result == "Double");
        sqrtCall.Parameters[0].ParameterType = module.TypeSystem.Int32;
        Reject("Double Math argument mismatch", () => DoubleBindings.Bind(sqrtCall, sqrt));
        var doubleType = module.GetType("System.Double");
        var doubleCompare = doubleType.Methods.Single(m => m.Name == "CompareTo");
        Check("Double receiver mapping", DoubleBindings.Bind(Reference(doubleCompare, doubleType), doubleCompare)?.Arguments.SequenceEqual(new[] { "Double&", "Double" }) == true);
        Check("Char retains its own stack category", PrimitiveBindings.Stack("Byte") == "Int32" && PrimitiveBindings.Stack("Char") == "Char");
        Check("Unsigned and Single stack normalization", PrimitiveBindings.Stack("UInt64") == "Int64" && PrimitiveBindings.Stack("Single") == "Double");
        var charType = module.GetType("System.Char");
        var factory = charType.Methods.Single(m => m.Name == "FromString");
        var factoryCall = Reference(factory, charType);
        Check("Char factory returns grapheme storage", PrimitiveBindings.Bind(factoryCall, factory)?.Result == "Char");
        factoryCall.Parameters[0].ParameterType = module.TypeSystem.Int32;
        Reject("Char factory does not accept integers", () => PrimitiveBindings.Bind(factoryCall, factory));
        var dateType = module.GetType("System.Time.Date");
        var createDate = dateType.Methods.Single(m => m.Name == "Create");
        Check("Date factory Result mapping", CalendarBindings.Bind(Reference(createDate, dateType), createDate)?.Result == CalendarBindings.DateResult);
        var timeType = module.GetType("System.Time.TimeOfDay");
        var fromTicks = timeType.Methods.Single(m => m.Name == "FromTicks");
        var ticksCall = Reference(fromTicks, timeType);
        Check("Time ticks stay Int64", CalendarBindings.Bind(ticksCall, fromTicks)?.Arguments.SequenceEqual(new[] { "Int64" }) == true);
        ticksCall.Parameters[0].ParameterType = module.TypeSystem.Int32;
        Reject("Time ticks reject Int32 signature", () => CalendarBindings.Bind(ticksCall, fromTicks));
        var readError = module.GetType("System.Storage.FileReadError");
        var notFound = readError.NestedTypes.Single(t => t.Name == "NotFound");
        var notFoundConstructor = notFound.Methods.Single(m => m.IsConstructor);
        Check("Error case constructor mapping", ErrorBindings.Construct(Reference(notFoundConstructor, notFound), notFoundConstructor)?.Result == "System.Storage.FileReadError.NotFound");
        Check("Empty errors differ from union carriers", ErrorBindings.IsEmpty("System.Time.InvalidDateError") && !ErrorBindings.IsEmpty("System.NumberParseError"));
        ErrorBindings.Reset(module);
        foreach (var httpOwner in new[] { "System.Web.Http.HttpClient", "System.Web.Http.HttpClientRequest" })
            foreach (var get in module.GetType(httpOwner).Methods.Where(m => m.Name == "Get"))
                Check("HTTP address overload " + get.FullName,
                    HttpBindings.Bind(get, get, false, false) is not null);
        foreach (var httpOwner in new[] { "HttpClient", "HttpHandler", "HttpSocketHandler" })
            foreach (var method in module.GetType(HttpBindings.Prefix + httpOwner).Methods.Where(m => m.Name is "Send" or "GetString" or "Post" or "Put" or "Patch" or "Delete" or "Head")) {
                Check("HTTP token/text contract " + method.FullName, HttpBindings.Bind(method, method, false, false) is not null);
                if (method.Parameters.LastOrDefault()?.ParameterType.FullName == CancellationBindings.Token) {
                    var parameter = method.Parameters[^1];
                    var originalType = parameter.ParameterType;
                    parameter.ParameterType = module.TypeSystem.Int32;
                    Reject("HTTP rejects non-token signature", () => HttpBindings.Bind(method, method, false, false));
                    parameter.ParameterType = originalType;
                }
            }
        var memoryType = module.GetType("System.IO.MemoryStream");
        foreach (var member in memoryType.Methods.Where(m => m.IsPublic))
            Check("Memory stream member " + member.FullName, StreamBindings.Bind(member, member, member.IsConstructor, false) is not null);
        foreach (var capability in new[] { "InputStream", "OutputStream", "SeekableStream" }) {
            Check("Memory stream capability " + capability, StreamBindings.Assignable(memoryType.FullName, "System.IO." + capability));
            Check("Capability does not imply memory stream " + capability, !StreamBindings.Assignable("System.IO." + capability, memoryType.FullName));
        }
        var memorySeek = memoryType.Methods.Single(m => m.Name == "Seek");
        var memoryPositionType = memorySeek.Parameters[0].ParameterType;
        memorySeek.Parameters[0].ParameterType = module.TypeSystem.Int32;
        Reject("Memory seek requires Int64", () => StreamBindings.Bind(memorySeek, memorySeek, false, false));
        memorySeek.Parameters[0].ParameterType = memoryPositionType;
        foreach (var httpOwner in new[] { "HttpServer", "HttpContext", "HttpServerResponse" })
            foreach (var member in module.GetType(HttpBindings.Prefix + httpOwner).Methods.Where(m => m.IsPublic && !m.IsConstructor))
                Check("HTTP lifecycle member " + member.FullName, HttpBindings.Bind(member, member, false, false) is not null);
        Check("Context is disposable", InterfaceBindings.Converts(HttpBindings.Prefix + "HttpContext", CollectionBindings.Disposable));
        Check("Disposable does not imply context", !InterfaceBindings.Converts(CollectionBindings.Disposable, HttpBindings.Prefix + "HttpContext"));
        foreach (var hiddenOwner in new[] { "HttpContext", "HttpServer" })
            foreach (var member in module.GetType(HttpBindings.Prefix + hiddenOwner).Methods.Where(m => m.IsAssembly))
                Reject("HTTP lifecycle internals are private to the library " + member.FullName, () => HttpBindings.Bind(member, member, member.IsConstructor, false));
        var requestType = module.GetType("System.Web.Http.HttpClientRequest");
        foreach (var post in requestType.Methods.Where(m => m.Name is "Post" or "Put" or "Patch" or "Delete" or "Head")) {
            Check("HTTP request factory " + post.FullName, HttpBindings.Bind(post, post, false, false) is not null);
        }
        foreach (var headerOwner in new[] { "HttpClientRequest", "HttpClientResponse", "HttpServerRequest", "HttpServerResponse" }) {
            var lookup = module.GetType(HttpBindings.Prefix + headerOwner).Methods.Single(m => m.Name == "GetHeaderValues");
            Check("HTTP header lookup " + headerOwner, HttpBindings.Bind(lookup, lookup, false, false)?.Result == "System.Collections.Sequence<String>");
        }
        var findValues = module.GetType(HttpBindings.Prefix + "HttpHeader").Methods.Single(m => m.Name == "FindValues");
        Reject("Header lookup helper is internal", () => HttpBindings.Bind(findValues, findValues, false, false));
        Check("Header lookup helper available to library", HttpBindings.Bind(findValues, findValues, false, true) is not null);
        var withHeader = requestType.Methods.Single(m => m.Name == "WithHeader");
        Check("Request header construction", HttpBindings.Bind(withHeader, withHeader, false, false)?.Result == "System.Result<System.Web.Http.HttpClientRequest,System.Web.Http.HttpError>");
        var requestContent = requestType.Methods.Single(m => m.Name == "get_Content");
        Check("Request content contract", HttpBindings.Bind(requestContent, requestContent, false, false)?.Result == "System.Web.Http.HttpContent");
        foreach (var member in new[] { requestType.Methods.Single(m => m.Name == "Encode"),
            module.GetType("System.Web.Http.HttpContent").Methods.Single(m => m.Name == "get_MediaType") }) {
            Check("HTTP helper remains internal " + member.Name, member.IsAssembly);
            Reject("HTTP helper is not a consumer capability " + member.Name, () => HttpBindings.Bind(member, member, false, false));
            Check("HTTP helper available to library " + member.Name, HttpBindings.Bind(member, member, false, true) is not null);
        }
        var baseSetter = module.GetType("System.Web.Http.HttpClient").Methods.Single(m => m.Name == "set_BaseUri");
        Check("HTTP optional string base setter", HttpBindings.Bind(baseSetter, baseSetter, false, false)
            is { Arguments: ["System.Web.Http.HttpClient", "System.Optional<String>"], Result: "void" });
        var baseArgument = baseSetter.Parameters[0].ParameterType;
        baseSetter.Parameters[0].ParameterType = module.TypeSystem.String;
        Reject("HTTP base setter rejects plain string signature", () => HttpBindings.Bind(baseSetter, baseSetter, false, false));
        baseSetter.Parameters[0].ParameterType = baseArgument;
        var defaultsType = module.GetType("System.Web.Http.HttpClient");
        var defaultsGetter = defaultsType.Methods.Single(m => m.Name == "get_DefaultRequestHeaders");
        var defaultsSetter = defaultsType.Methods.Single(m => m.Name == "set_DefaultRequestHeaders");
        Check("HTTP default headers getter", HttpBindings.Bind(defaultsGetter, defaultsGetter, false, false)?.Result == "System.Collections.Sequence<System.Web.Http.HttpHeader>");
        Check("HTTP default headers setter", HttpBindings.Bind(defaultsSetter, defaultsSetter, false, false) is not null);
        var defaultsArgument = defaultsSetter.Parameters[0].ParameterType;
        defaultsSetter.Parameters[0].ParameterType = module.TypeSystem.String;
        Reject("HTTP default headers reject forged setter", () => HttpBindings.Bind(defaultsSetter, defaultsSetter, false, false));
        defaultsSetter.Parameters[0].ParameterType = defaultsArgument;
        foreach (var helper in new[] { requestType.Methods.Single(m => m.Name == "WithDefaults"),
            module.GetType(HttpBindings.Prefix + "HttpClientResponse").Methods.Single(m => m.Name == "Associate") }) {
            Check("HTTP association helper remains internal " + helper.Name, helper.IsAssembly);
            Reject("HTTP association helper excludes consumers " + helper.Name, () => HttpBindings.Bind(helper, helper, false, false));
            Check("HTTP association helper binds in library " + helper.Name, HttpBindings.Bind(helper, helper, false, true) is not null);
        }
        Check("HTTP content is disposable", InterfaceBindings.Converts(HttpBindings.Prefix + "HttpContent", CollectionBindings.Disposable));
        Check("Disposable does not imply HTTP content", !InterfaceBindings.Converts(CollectionBindings.Disposable, HttpBindings.Prefix + "HttpContent"));
        var contentType = module.GetType(HttpBindings.Prefix + "HttpContent");
        foreach (var name in new[] { "FromStream", "get_IsBuffered", "get_Length", "TryGetBytes", "Dispose" }) {
            var method = contentType.Methods.Single(m => m.Name == name);
            Check("HTTP stream content public signature " + name, HttpBindings.Bind(method, method, false, false) is not null);
        }
        foreach (var name in new[] { "BeginUpload", "ReadUpload" }) {
            var method = contentType.Methods.Single(m => m.Name == name);
            Check("HTTP upload helper remains internal " + name, method.IsAssembly);
            Reject("HTTP upload helper rejects consumers " + name, () => HttpBindings.Bind(method, method, false, false));
            Check("HTTP upload helper binds in library " + name, HttpBindings.Bind(method, method, false, true) is not null);
        }
        var fromStream = contentType.Methods.Single(m => m.Name == "FromStream");
        var streamArgument = fromStream.Parameters[0].ParameterType;
        fromStream.Parameters[0].ParameterType = module.TypeSystem.String;
        Reject("HTTP upload rejects forged stream source", () => HttpBindings.Bind(fromStream, fromStream, false, false));
        fromStream.Parameters[0].ParameterType = streamArgument;
        EnumBindings.Validate(module, EnumBindings.HttpStatusCode);
        var statusEnum = module.GetType(EnumBindings.HttpStatusCode);
        Check("HTTP status is a non-flags CLI enum", statusEnum.IsEnum && statusEnum.CustomAttributes.Count == 0);
        var statusNotFound = statusEnum.Fields.Single(f => f.Name == "NotFound");
        statusNotFound.Constant = 405;
        Reject("HTTP status rejects changed constants", () => EnumBindings.Validate(module, EnumBindings.HttpStatusCode));
        statusNotFound.Constant = 404;
        var successStatus = module.GetType("System.Web.Http.HttpClientResponse").Methods.Single(m => m.Name == "get_IsSuccessStatusCode");
        Check("HTTP success status property", HttpBindings.Bind(successStatus, successStatus, false, false)?.Result == "Boolean");
        var httpError = module.GetType("System.Web.Http.HttpError");
        var statusCase = httpError.NestedTypes.Single(t => t.Name == "UnsuccessfulStatus");
        var statusCtor = statusCase.Methods.Single(m => m.IsConstructor);
        var statusCall = Reference(statusCtor, statusCase);
        Check("HTTP status error preserves enum payload", ErrorBindings.Construct(statusCall, statusCtor)
            is { Result: "System.Web.Http.HttpError.UnsuccessfulStatus", Arguments: ["System.Web.Http.HttpStatusCode"] });
        statusCall.Parameters[0].ParameterType = module.TypeSystem.Int32;
        Reject("HTTP status error rejects former integer payload", () => ErrorBindings.Construct(statusCall, statusCtor));
        statusCall.Parameters[0].ParameterType = module.GetType(EnumBindings.EntryKind);
        Reject("HTTP status error rejects unrelated enum payload", () => ErrorBindings.Construct(statusCall, statusCtor));
        statusCall.Parameters[0].ParameterType = module.TypeSystem.String;
        Reject("HTTP status error rejects text payload", () => ErrorBindings.Construct(statusCall, statusCtor));
        var transportCase = httpError.NestedTypes.Single(t => t.Name == "Transport");
        var transportCtor = transportCase.Methods.Single(m => m.IsConstructor);
        var transportCall = Reference(transportCtor, transportCase);
        Check("HTTP error preserves socket payload", ErrorBindings.Construct(transportCall, transportCtor)
            is { Result: "System.Web.Http.HttpError.Transport", Arguments: ["System.Networking.Sockets.SocketError"] });
        transportCall.Parameters[0].ParameterType = module.GetType("System.Networking.DnsError");
        Reject("HTTP error rejects changed payload type", () => ErrorBindings.Construct(transportCall, transportCtor));
        var privateFormatter = httpError.Methods.Single(m => m.IsPrivate && m.IsStatic);
        Reject("HTTP union formatter remains private", () => ErrorBindings.Bind(Reference(privateFormatter, httpError), privateFormatter));
        var extractTransport = httpError.Methods.Single(m => m.Name == "TryGetValue"
            && m.Parameters[0].ParameterType.GetElementType().FullName == transportCase.FullName);
        var extractCall = Reference(extractTransport, httpError);
        Check("HTTP payload extraction is conditional", ErrorBindings.Bind(extractCall, extractTransport)?.OutArgument == 1);
        extractCall.ReturnType = module.TypeSystem.Int32;
        Reject("HTTP extraction rejects forged result", () => ErrorBindings.Bind(extractCall, extractTransport));

        var checkedGetter = readError.Methods.Single(m => m.Name == "TryGetValue"
            && m.Parameters[0].ParameterType.GetElementType().FullName == notFound.FullName);
        var getterReference = Reference(checkedGetter, readError);
        getterReference.ReturnType = module.TypeSystem.Int32;
        Reject("Error getter signature mismatch", () => ErrorBindings.Bind(getterReference, checkedGetter));
        var environment = module.GetType("System.Environment");
        var arguments = environment.Methods.Single(m => m.Name == "GetCommandLineArgs");
        Check("Environment returns a managed string vector", ProcessBindings.Bind(Reference(arguments, environment), arguments)?.Result == "arrayref<String>");
        var variable = environment.Methods.Single(m => m.Name == "GetEnvironmentVariable");
        var variableCall = Reference(variable, environment);
        Check("Environment closes nested Result/Optional", ProcessBindings.Bind(variableCall, variable)?.Result == "System.Result<System.Optional<String>,System.EnvironmentError>");
        variableCall.Parameters[0].ParameterType = module.TypeSystem.Int32;
        Reject("Environment name signature mismatch", () => ProcessBindings.Bind(variableCall, variable));
        var console = module.GetType("System.Console");
        var objectWriteLine = console.Methods.Single(m => m.Name == "WriteLine" && m.Parameters.Count == 1
            && m.Parameters[0].ParameterType.MetadataType == MetadataType.Object);
        Check("Console object fallback", ProcessBindings.Bind(Reference(objectWriteLine, console), objectWriteLine)?.Arguments.SequenceEqual(new[] { "System.Object" }) == true);
        var readByte = console.Methods.Single(m => m.Name == "ReadByte");
        Check("Console retains Byte payload", ProcessBindings.Bind(Reference(readByte, console), readByte)?.Result == "System.Result<System.Optional<Byte>,System.ConsoleReadError>");
        Check("Process vectors exclude multidimensional arrays", ProcessBindings.ArrayType(new ArrayType(module.TypeSystem.String, 2)) is null);
        var arrayListDefinition = module.GetType("System.Collections.ArrayList`1");
        var stringList = new GenericInstanceType(arrayListDefinition);
        stringList.GenericArguments.Add(module.TypeSystem.String);
        var copy = arrayListDefinition.Methods.Single(m => m.Name == "Copy");
        Check("Collection Copy preserves closed owner", CollectionBindings.Bind(Reference(copy, stringList), copy, true)?.Result == "System.Collections.ArrayList<String>");
        var addString = Reference(arrayListDefinition.Methods.Single(m => m.Name == "Add"), stringList);
        Check("Collection Add closes String element", CollectionBindings.Bind(addString, arrayListDefinition.Methods.Single(m => m.Name == "Add"), true)?.Arguments.Last() == "String");
        Check("Collection generic arguments are invariant", !CollectionBindings.Assignable("System.Collections.ArrayList<String>", CollectionBindings.List));
        foreach (var name in new[] { "Find", "FindLast", "FindIndex", "FindLastIndex", "FindAll", "Exists", "TrueForAll" }) {
            var search = arrayListDefinition.Methods.Single(m => m.Name == name);
            var searchReference = Reference(search, stringList);
            var expected = name switch {
                "Find" or "FindLast" => "System.Optional<String>",
                "FindIndex" or "FindLastIndex" => "System.Optional<Int32>",
                "FindAll" => "System.Collections.ArrayList<String>", _ => "Boolean"
            };
            Check(name + " preserves filter outcome", CollectionBindings.Bind(searchReference, search, true)?.Result == expected);
            searchReference.ReturnType = module.TypeSystem.Int32;
            Reject(name + " rejects an old or forged result", () => CollectionBindings.Bind(searchReference, search, true));
        }
        var enumerable = module.GetType("System.Linq.Operators");
        Check("Query metadata exposes only conventional filter/projection names",
            enumerable.Methods.Any(m => m.Name == "Filter") && enumerable.Methods.Any(m => m.Name == "Map")
            && !enumerable.Methods.Any(m => m.Name is "Where" or "Select"));
        foreach (var (name, retired) in new[] { ("Filter", "Where"), ("Map", "Select") }) {
            var operation = enumerable.Methods.Single(m => m.Name == name);
            var operationReference = Reference(operation, enumerable);
            operationReference.CallingConvention = MethodCallingConvention.Generic;
            var call = new GenericInstanceMethod(operationReference);
            call.GenericArguments.Add(module.TypeSystem.String);
            if (name == "Map") call.GenericArguments.Add(module.TypeSystem.Int32);
            var binding = QueryBindings.Bind(call, operation, false);
            Check(name + " binds its renamed generic library method", binding is not null
                && binding.Name.StartsWith("System.Linq.Operators::" + name + "<", StringComparison.Ordinal)
                && binding.Result == (name == "Map" ? "System.Collections.Iterable<Int32>" : "System.Collections.Iterable<String>"));
            operationReference.Name = retired;
            Reject(retired + " rejects a stale method reference", () => QueryBindings.Bind(call, operation, false));
        }
        foreach (var name in new[] { "First", "Last", "Single" })
        foreach (var count in new[] { 1, 2 }) {
            var terminal = enumerable.Methods.Single(m => m.Name == name && m.Parameters.Count == count);
            var terminalReference = Reference(terminal, enumerable);
            terminalReference.CallingConvention = MethodCallingConvention.Generic;
            var call = new GenericInstanceMethod(terminalReference);
            call.GenericArguments.Add(module.TypeSystem.String);
            var expected = name == "Single" ? "System.Result<String,System.Linq.SingleError>" : "System.Optional<String>";
            Check(name + " arity " + count + " closes terminal outcome", QueryBindings.Bind(call, terminal, false)?.Result == expected);
            Reject(name + " arity " + count + " rejects virtual call", () => QueryBindings.Bind(call, terminal, true));
            if (count == 2) {
                var predicateType = call.Parameters[1].ParameterType;
                call.Parameters[1].ParameterType = module.TypeSystem.Int32;
                Reject(name + " rejects non-predicate argument", () => QueryBindings.Bind(call, terminal, false));
                call.Parameters[1].ParameterType = predicateType;
            }
            call.ReturnType = module.TypeSystem.String;
            Reject(name + " arity " + count + " rejects payload-only result", () => QueryBindings.Bind(call, terminal, false));
        }
        foreach (var operation in enumerable.Methods.Where(m => m.Name is "Any" or "All" or "Count" or "Fold" or "Take" or "Skip" or "Concat" or "FlatMap")) {
            var basicReference = Reference(operation, enumerable);
            basicReference.CallingConvention = MethodCallingConvention.Generic;
            var call = new GenericInstanceMethod(basicReference);
            call.GenericArguments.Add(module.TypeSystem.Int32);
            if (operation.GenericParameters.Count == 2) call.GenericArguments.Add(module.TypeSystem.String);
            var expected = operation.Name switch {
                "Any" or "All" => "Boolean", "Count" => "Int32", "Fold" => "String",
                "FlatMap" => "System.Collections.Iterable<String>", _ => "System.Collections.Iterable<Int32>"
            };
            var label = operation.Name + " with " + operation.Parameters.Count + " arguments";
            Check(label + " binds closed result", QueryBindings.Bind(call, operation, false)?.Result == expected);
            Reject(label + " rejects virtual call", () => QueryBindings.Bind(call, operation, true));
            call.Parameters[0].ParameterType = module.TypeSystem.Int32;
            Reject(label + " rejects forged receiver", () => QueryBindings.Bind(call, operation, false));
        }
        using (var extensionImage = AssemblyDefinition.ReadAssembly(corePath)) {
            var original = enumerable.Methods.First(m => m.Name == "Filter");
            var implementation = extensionImage.MainModule.GetType("System.Linq.Operators").Methods.First(m => m.Name == "Filter");
            LibraryImplementation.CheckExtensionContract(implementation, original);
            Check("Library extension metadata agrees", true);
            implementation.CustomAttributes.Clear();
            Reject("Unmarked static implementation cannot satisfy an extension contract", () =>
                LibraryImplementation.CheckExtensionContract(implementation, original));
        }
        foreach (var ownerName in new[] { "OptionalOperators", "OptionalNestedOperators", "ResultOperators", "Concurrency.Tasks.TaskOperators", "Concurrency.Tasks.TaskResultOperators" }) {
            var operatorType = module.GetType("System." + ownerName);
            var index = 0;
            foreach (var operation in operatorType.Methods) {
                var operatorReference = Reference(operation, operatorType);
                operatorReference.CallingConvention = MethodCallingConvention.Generic;
                var call = new GenericInstanceMethod(operatorReference);
                var operatorTypeArguments = new[] { module.TypeSystem.Int32, module.TypeSystem.String, module.TypeSystem.Boolean };
                for (var i = 0; i < operation.GenericParameters.Count; i++) call.GenericArguments.Add(operatorTypeArguments[i]);
                var expected = (ownerName, operation.Name) switch {
                    ("Concurrency.Tasks.TaskResultOperators", "MapResult") => "System.Concurrency.Tasks.Task<System.Result<Boolean,String>>",
                    ("Concurrency.Tasks.TaskOperators", "Map" or "Then") => "System.Concurrency.Tasks.Task<String>",
                    ("OptionalOperators", "Map" or "Then") => "System.Optional<String>",
                    ("OptionalOperators", "Match") => "String",
                    ("OptionalOperators", "ThenResult" or "MapResult") => "System.Result<String,Boolean>",
                    ("OptionalOperators", "OkOr") => "System.Result<Int32,String>",
                    (_, "UnwrapOr" or "UnwrapOrElse") => "Int32",
                    (_, "ToIterable") => "System.Collections.Iterable<Int32>",
                    ("ResultOperators", "Map" or "Then") => "System.Result<Boolean,String>",
                    ("ResultOperators", "MapError") => "System.Result<Int32,Boolean>",
                    ("ResultOperators", "Match") => "Boolean",
                    ("ResultOperators", _) => "System.Result<Int32,String>",
                    _ => "System.Optional<Int32>"
                };
                var label = ownerName + "." + operation.Name + " overload " + index++;
                Check(label + " binds closed outcome", OutcomeOperatorBindings.Bind(call, operation, false)?.Result == expected);
                Reject(label + " rejects virtual call", () => OutcomeOperatorBindings.Bind(call, operation, true));
                call.Parameters[0].ParameterType = module.TypeSystem.Int32;
                Reject(label + " rejects wrong receiver", () => OutcomeOperatorBindings.Bind(call, operation, false));
            }
        }
        MapBindings.Validate(module);
        var mapDefinition = module.GetType("System.Collections.Map`2");
        var closedMap = new GenericInstanceType(mapDefinition);
        closedMap.GenericArguments.Add(module.TypeSystem.Int32);
        closedMap.GenericArguments.Add(module.TypeSystem.String);
        var mapFind = mapDefinition.Methods.Single(m => m.Name == "Find");
        Check("Map Find closes Optional payload", MapBindings.Bind(Reference(mapFind, closedMap), mapFind, true)?.Result == "System.Optional<String>");
        var wrongMapFind = Reference(mapFind, closedMap);
        wrongMapFind.ReturnType = module.TypeSystem.String;
        Reject("Map Find result mismatch", () => MapBindings.Bind(wrongMapFind, mapFind, true));
        Reject("Map instance requires virtual call", () => MapBindings.Bind(Reference(mapFind, closedMap), mapFind, false));
        mapDefinition.GenericParameters[1].Attributes = GenericParameterAttributes.Covariant;
        Reject("Map variance remains provisional", () => MapBindings.Validate(module));
        mapDefinition.GenericParameters[1].Attributes = GenericParameterAttributes.NonVariant;
        var boolean = module.GetType("System.Boolean");
        var booleanCompare = boolean.Methods.Single(m => m.Name == "CompareTo");
        var booleanCall = Reference(booleanCompare, boolean);
        Check("Boolean metadata stays exact", BooleanBindings.Bind(booleanCall, booleanCompare)?.Arguments.SequenceEqual(new[] { "Boolean&", "Boolean" }) == true);
        booleanCall.Parameters[0].ParameterType = module.TypeSystem.Int32;
        Reject("Boolean is not Int32 in metadata", () => BooleanBindings.Bind(booleanCall, booleanCompare));
        var func = module.GetType("System.Func`1");
        var voidFunc = new GenericInstanceType(func);
        voidFunc.GenericArguments.Add(new TypeReference("System", "Void", module, module, true));
        var invoke = func.Methods.Single(m => m.Name == "Invoke");
        var voidInvoke = Reference(invoke, voidFunc);
        Check("Generic Void return stays a value signature", RuntimeSignatures.Match(voidInvoke, invoke, GenericUnionBindings.Type).Result == "Void");
        Check("Generic completion delegate preserves inhabited unit", FunctionBindings.Bind(voidInvoke, invoke, true)?.Result == "Void");
        Reject("Delegate requires virtual invocation", () => FunctionBindings.Bind(voidInvoke, invoke, false));
        var taskDefinition = module.GetType("System.Concurrency.Tasks.Task`1");
        var taskInt = new GenericInstanceType(taskDefinition);
        taskInt.GenericArguments.Add(module.TypeSystem.Int32);
        var getResult = taskDefinition.Methods.Single(m => m.Name == "GetResult");
        Check("Task closes ordinary payload", TaskBindings.Bind(Reference(getResult, taskInt), getResult, false, false)?.Result == "Int32");
        var taskUnit = new GenericInstanceType(taskDefinition);
        taskUnit.GenericArguments.Add(new TypeReference("System", "Void", module, module, true));
        Check("Task unit stays a value", TaskBindings.Bind(Reference(getResult, taskUnit), getResult, false, false)?.Result == "Void");
        var wrongResult = Reference(getResult, taskInt);
        wrongResult.ReturnType = module.TypeSystem.String;
        Reject("Task rejects forged payload", () => TaskBindings.Bind(wrongResult, getResult, false, false));
        var taskConstructor = taskDefinition.Methods.Single(m => m.IsConstructor);
        Reject("Task constructor is not a consumer capability", () => TaskBindings.Bind(Reference(taskConstructor, taskInt), taskConstructor, true, false));
        var constructorAttributes = taskConstructor.Attributes;
        taskConstructor.IsPublic = true;
        Reject("Task rejects forged public constructor", () => TaskBindings.Bind(Reference(taskConstructor, taskInt), taskConstructor, true, true));
        taskConstructor.Attributes = constructorAttributes;
        var taskAttributes = taskDefinition.Attributes;
        taskDefinition.IsSealed = false;
        Reject("Task reference contract remains sealed", () => TaskBindings.Bind(Reference(getResult, taskInt), getResult, false, false));
        taskDefinition.Attributes = taskAttributes;
        var text = JsonSerializer.Serialize(checks, new JsonSerializerOptions { WriteIndented = true });
        File.WriteAllText(Path.Combine(output, "signature-checks.json"), text);
        Console.WriteLine(text);
    }

    static MethodReference Reference(MethodDefinition definition, TypeReference owner)
    {
        var reference = new MethodReference(definition.Name, definition.ReturnType, owner) { HasThis = definition.HasThis };
        foreach (var parameter in definition.Parameters) reference.Parameters.Add(new ParameterDefinition(parameter.ParameterType));
        return reference;
    }
}
