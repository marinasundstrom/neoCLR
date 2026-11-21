using Mono.Cecil;

// Bootstrap-only access to existing typed host services. This is an authoring
// boundary, not a public API or a way to select arbitrary native entry points.
static partial class RuntimeServiceBindings
{
    const string ConstructionOwner = "System.Runtime.CompilerServices.NativeReflection";
    const string Owner = "System.Runtime.CompilerServices.RuntimeServices";
    static readonly string[] UnaryMath = ["Abs", "Sqrt", "Floor", "Ceiling", "Truncate", "Round", "Exp", "Log", "Log10", "Sin", "Cos", "Tan"];
    static readonly string[] BinaryMath = ["Pow", "Min", "Max"];
    static readonly (string Name, string[] Args, string Result)[] Members =
        UnaryMath.Select(n => ("Math" + n, new[] { "Double" }, "Double"))
        .Concat(BinaryMath.Select(n => ("Math" + n, new[] { "Double", "Double" }, "Double"))).Concat(new (string Name, string[] Args, string Result)[] {
            ("SocketDeadlineAfter", ["Int32"], "Int64"),
            ("SocketDeadlineExpired", ["Int64"], "Boolean"),
            ("DnsLookupUntil", ["String", "Int64", "fn<Void>"], "Value"),
            ("SocketConnectAddressesUntil", ["arrayref<String>", "Int32", "Int64", "fn<Void>"], "Value"),
            ("SocketReceiveUntil", ["Int64", "arrayref<Byte>", "Int32", "Int32", "Int64", "fn<Void>"], "Value"),
            ("SocketSendUntil", ["Int64", "arrayref<Byte>", "Int32", "Int32", "Int64", "fn<Void>"], "Value"),
            ("DnsLookup", ["String", "fn<Void>"], "Value"),
            ("DnsResult", ["Int64"], "Value"),
            ("DnsAddresses", ["Value"], "arrayref<String>"),
            ("SocketListen", ["String", "Int32", "Int32"], "Value"),
            ("SocketAccept", ["Int64", "fn<Void>"], "Value"),
            ("SocketLocalPort", ["Int64"], "Value"),
            ("SocketConnect", ["String", "Int32", "fn<Void>"], "Value"),
            ("SocketConnectAddresses", ["arrayref<String>", "Int32", "fn<Void>"], "Value"),
            ("SocketConnectResult", ["Int64"], "Value"),
            ("SocketReceive", ["Int64", "arrayref<Byte>", "Int32", "Int32", "fn<Void>"], "Value"),
            ("SocketSend", ["Int64", "arrayref<Byte>", "Int32", "Int32", "fn<Void>"], "Value"),
            ("SocketTransferResult", ["Int64"], "Value"),
            ("SocketCancel", ["Int64"], "Boolean"),
            ("DnsCancel", ["Int64"], "Boolean"),
            ("SocketClose", ["Int64"], "Value"),
            ("StorageList", ["String", "Int32"], "Value"),
            ("StorageNames", ["Value"], "arrayref<String>"),
            ("StorageKind", ["String"], "Value"),
            ("FileOpenRead", ["String"], "Value"),
            ("FileCreateNew", ["String"], "Value"),
            ("FilePosition", ["Int32"], "Value"),
            ("FileSeek", ["Int32", "Int64"], "Value"),
            ("FileReadInto", ["Int32", "arrayref<Byte>", "Int32", "Int32"], "Value"),
            ("FileWriteChunk", ["Int32", "arrayref<Byte>", "Int32", "Int32"], "Value"),
            ("FileFlush", ["Int32"], "Value"),
            ("FileClose", ["Int32"], "Value"),
            ("StartWorker", ["fn<String,String>", "String"], "Int32"),
            ("QueueWorker", ["fn<String,String>", "String"], "Int32"),
            ("JoinWorker", ["Int32"], "String"),
            ("RequestWorkerCancellation", ["Int32"], "Boolean"),
            ("JoinWorkerResult", ["Int32"], "Value"),
            ("NotifyWorker", ["Int32", "fn<Void>"], "void"),
            ("LocalDateTime", ["Int64"], "System.Time.LocalDateTime"),
            ("TimeZoneExists", ["String"], "Boolean"),
            ("TimeZoneOffset", ["String", "Int64"], "Int32"),
            ("TimeZoneMapLocal", ["String", "Int64"], "arrayref<Int64>"),
            ("TimeZoneDatabaseVersion", [], "String"),
            ("SystemTimeZoneName", [], "String"),
            ("SystemCultureName", [], "String"),
            ("GCCollectionCount", [], "Int64"),
            ("GCAllocatedObjectCount", [], "Int64"),
            ("GCHeapObjectCount", [], "Int64"),
            ("GCPeakHeapObjectCount", [], "Int64"),
            ("GCReclaimedObjectCount", [], "Int64"),
            ("GCHeapObjectLimit", [], "Int64"),
            ("GCCollect", [], "void"),
            ("GCKeepAlive", ["System.Object"], "void"),
            ("UnixTimeTicks", [], "Int64"),
            ("UnixTimeToLocal", ["Int64"], "arrayref<Int32>"),
            ("PathCombine", ["String", "String"], "String"),
            ("PathGetFileName", ["String"], "String"),
            ("WriteAllText", ["String", "String", "Int32"], "Int32"),
            ("StringEquals", ["String", "String"], "Boolean"),
            ("StringFromChars", ["arrayref<Char>"], "String"),
            ("StringGraphemeAt", ["String", "Int32"], "Char"),
            ("StringIntern", ["String"], "String"),
            ("StringJoinParts", ["arrayref<String>", "Int32", "String", "Int32"], "String"),
            ("StringReplaceOrdinal", ["String", "String", "String"], "String"),
            ("StringConcat", ["String", "String"], "String"),
            ("StringCompareOrdinalIgnoreCase", ["String", "String"], "Int32"),
            ("StringHashOrdinalIgnoreCase", ["String"], "Int32"),
            ("StringCompareOrdinal", ["String", "String"], "Int32"),
            ("StringContainsOrdinal", ["String", "String"], "Boolean"),
            ("StringStartsWithOrdinal", ["String", "String"], "Boolean"),
            ("StringEndsWithOrdinal", ["String", "String"], "Boolean"),
            ("Utf8Encode", ["String"], "arrayref<Byte>"),
            ("Utf8Decode", ["arrayref<Byte>"], "Value"),
            ("StringGraphemeCount", ["String"], "Int32"),
            ("CharFromString", ["String"], "Char"),
            ("CharText", ["Char"], "String"),
            ("StringGraphemes", ["String"], "arrayref<Char>"),
            ("StringScalars", ["String"], "arrayref<UInt32>"),
            ("StringByteCount", ["String"], "Int32"),
            ("StringSliceUtf8", ["String", "Int32", "Int32"], "Value"),
            ("ReadAllText", ["String", "Int32"], "Value"),
            ("StringToUpperInvariant", ["String"], "String"),
            ("StringToLowerInvariant", ["String"], "String"),
            ("ParseInt64", ["String"], "Value"),
            ("ParseSByte", ["String"], "Value"),
            ("ParseByte", ["String"], "Value"),
            ("ParseInt16", ["String"], "Value"),
            ("ParseUInt16", ["String"], "Value"),
            ("ParseUInt32", ["String"], "Value"),
            ("ParseUInt64", ["String"], "Value"),
            ("ParseSingle", ["String"], "Value"),
            ("ParseDouble", ["String"], "Value"),
            ("ParseBoolean", ["String"], "Value"),

            ("ParseInt32", ["String"], "Value"),
            ("ConsoleWriteBytes", ["Boolean", "arrayref<Byte>", "Int32", "Int32"], "Value"),
            ("ConsoleFlush", ["Boolean"], "Value"),
            ("ConsoleReadByte", [], "Value"),
            ("WriteLine", ["String"], "void"),
            ("EnvironmentArguments", [], "arrayref<String>"),
            ("EnvironmentCurrentDirectory", [], "Value"),
            ("EnvironmentVariable", ["String"], "Value"),
            ("Int32ToString", ["Int32"], "String"),
            ("Int64ToString", ["Int64"], "String"),
            ("UInt64ToString", ["UInt64"], "String"),
            ("CharCategory", ["UInt32"], "Int32"),
            ("IntPtrToInt64", ["IntPtr"], "Int64"),
            ("UIntPtrToUInt64", ["UIntPtr"], "UInt64"),
            ("ObjectEquals", ["System.Object", "System.Object"], "Boolean"),
            ("ObjectReferenceEquals", ["System.Object", "System.Object"], "Boolean"),
            ("ObjectIdentityHash", ["System.Object"], "Int32"),
            ("ReflectionArrayLength", ["System.Object"], "Int32"),
            ("ReflectionArrayGet", ["System.Object", "Int32"], "System.Object"),
            ("InvokeFunction", ["System.Object", "arrayref<System.Object>"], "System.Object"),
            ("InvokeFunctionCheck", ["System.Object", "arrayref<System.Object>"], "Int32"),
            ("ReflectionArrayAllocate", ["System.Introspection.TypeInfo", "Int32"], "System.Object"),
            ("ReflectionArrayCreate", ["System.Introspection.TypeInfo", "arrayref<System.Object>"], "System.Object"),
            ("ReflectionAssignable", ["System.RuntimeTypeHandle", "System.RuntimeTypeHandle"], "Boolean"),
            ("ReflectionSubclass", ["System.RuntimeTypeHandle", "System.RuntimeTypeHandle"], "Boolean"),
            ("ReflectionConstructArgs", ["System.RuntimeTypeHandle", "Int32", "System.Object", "arrayref<System.Object>"], "System.Object"),
            ("ReflectionConstructArgsCheck", ["System.RuntimeTypeHandle", "Int32", "System.Object", "arrayref<System.Object>"], "Int32"),
            ("ReflectionConstructorInvoke", ["System.RuntimeTypeHandle", "Int32", "System.Object", "arrayref<System.Object>"], "System.Object"),
            ("ReflectionConstructorInvokeCheck", ["System.RuntimeTypeHandle", "Int32", "System.Object", "arrayref<System.Object>"], "Int32"),
            ("ReflectionInvoke", ["System.RuntimeTypeHandle", "Int32", "System.Object", "arrayref<System.Object>"], "System.Object"),
            ("ReflectionInvokeCheck", ["System.RuntimeTypeHandle", "Int32", "System.Object", "arrayref<System.Object>"], "Int32"),
            ("ReflectionFieldGet", ["System.RuntimeTypeHandle", "Int32", "System.Object", "arrayref<System.Object>"], "System.Object"),
            ("ReflectionFieldGetCheck", ["System.RuntimeTypeHandle", "Int32", "System.Object", "arrayref<System.Object>"], "Int32"),
            ("ReflectionFieldSet", ["System.RuntimeTypeHandle", "Int32", "System.Object", "arrayref<System.Object>"], "System.Object"),
            ("ReflectionFieldSetCheck", ["System.RuntimeTypeHandle", "Int32", "System.Object", "arrayref<System.Object>"], "Int32"),
            ("ReflectionConstructionCheck", ["System.RuntimeTypeHandle"], "Int32"),
            ("ReflectionConstruct", ["System.RuntimeTypeHandle"], "System.Object"),
            ("ReflectionPropertyGetCheck", ["System.RuntimeTypeHandle", "Int32", "System.Object"], "Int32"),
            ("ReflectionPropertySetCheck", ["System.RuntimeTypeHandle", "Int32", "System.Object", "System.Object"], "Int32"),
            ("ReflectionPropertyGet", ["System.RuntimeTypeHandle", "Int32", "System.Object"], "System.Object"),
            ("ReflectionPropertySet", ["System.RuntimeTypeHandle", "Int32", "System.Object", "System.Object"], "void"),
            ("ObjectTypeHandle", ["System.Object"], "System.RuntimeTypeHandle"),
            ("TypeName", ["System.RuntimeTypeHandle"], "String"),
            ("TypeEquals", ["System.RuntimeTypeHandle", "System.RuntimeTypeHandle"], "Boolean"),
            ("TypeArgumentCount", ["System.RuntimeTypeHandle"], "Int32"),
            ("TypeArgument", ["System.RuntimeTypeHandle", "Int32"], "System.RuntimeTypeHandle"),
            ("TypeShape", ["System.RuntimeTypeHandle", "Int32"], "Boolean"),
            ("TypeDisplayName", ["System.RuntimeTypeHandle", "Int32"], "String"),
            ("DefaultTaskQueue", [], "System.Concurrency.Tasks.TaskQueue"),
            ("ScheduleTask", ["fn<Void>"], "void"),
            ("DrainEntryTasks", [], "void"),
            ("RegisterDefaultTaskQueue", ["System.Concurrency.Tasks.TaskQueue"], "void"),
            ("CurrentTaskQueue", [], "System.Concurrency.Tasks.TaskQueue"),
            ("ExecutingAssembly", [], "System.Introspection.AssemblyInfo"),
            ("AssemblyName", ["String"], "String"),
            ("AssemblyMetadataToken", ["String"], "Int32"),
            ("AssemblyReferences", ["String"], "arrayref<System.Introspection.AssemblyInfo>"),
            ("AssemblyModules", ["String"], "arrayref<System.Introspection.ModuleInfo>"),
            ("AssemblyTypes", ["String"], "arrayref<System.Introspection.TypeInfo>"),
            ("ModuleAssembly", ["String", "String"], "System.Introspection.AssemblyInfo"),
            ("ModuleFunctions", ["String", "String"], "arrayref<System.Introspection.MethodInfo>"),
            ("ModuleMemberCustomAttributes", ["String", "String", "Int32"], "arrayref<System.Introspection.CustomAttributeData>"),
            ("ModuleTypes", ["String", "String"], "arrayref<System.Introspection.TypeInfo>"),
            ("TypeMetadataToken", ["System.RuntimeTypeHandle"], "Int32"),
            ("TypeDeclaringType", ["System.RuntimeTypeHandle"], "System.Optional<System.Introspection.TypeInfo>"),
            ("TypeModule", ["System.RuntimeTypeHandle"], "System.Introspection.ModuleInfo"),
            ("TypeInfo", ["System.RuntimeTypeHandle"], "System.Introspection.TypeInfo"),
            ("MemberCustomAttributes", ["System.Introspection.TypeInfo", "Int32"], "arrayref<System.Introspection.CustomAttributeData>"),
            ("TypeFields", ["System.RuntimeTypeHandle", "Int32"], "arrayref<System.Introspection.FieldInfo>"),
            ("TypeMethods", ["System.RuntimeTypeHandle", "Int32"], "arrayref<System.Introspection.MethodInfo>"),
            ("TypeConstructors", ["System.RuntimeTypeHandle", "Int32"], "arrayref<System.Introspection.ConstructorInfo>"),
            ("TypeProperties", ["System.RuntimeTypeHandle", "Int32"], "arrayref<System.Introspection.PropertyInfo>"),
            ("TypeBaseType", ["System.RuntimeTypeHandle"], "System.Optional<System.Introspection.TypeInfo>"),
            ("TypeElementType", ["System.RuntimeTypeHandle"], "System.Optional<System.Introspection.TypeInfo>"),
            ("TypeInterfaces", ["System.RuntimeTypeHandle"], "arrayref<System.Introspection.TypeInfo>"),
            ("TypeTupleNames", ["System.RuntimeTypeHandle"], "arrayref<String>"),
            ("TypeTupleElements", ["System.RuntimeTypeHandle"], "arrayref<System.Introspection.TypeInfo>"),
            ("TypeConstituents", ["System.RuntimeTypeHandle"], "arrayref<System.Introspection.TypeInfo>"),
            ("TypeGenericArguments", ["System.RuntimeTypeHandle"], "arrayref<System.Introspection.TypeInfo>"),
            ("TypeEnumValues", ["System.RuntimeTypeHandle"], "arrayref<System.Object>"),
            ("TypeEnumNames", ["System.RuntimeTypeHandle"], "arrayref<String>"),
            ("TypeEnumUnderlying", ["System.RuntimeTypeHandle"], "System.Introspection.TypeInfo")
        }).ToArray();
    static string CSharp(string type) => type switch
    {
        "UInt32" => "uint",
        "Byte" => "byte",
        "Double" => "double",
        "String" => "string",
        "Int32" => "int",
        "Char" => "char",
        "Boolean" => "bool",
        "Int64" => "long",
        "Value" => "System.Runtime.Value",
        "void" => "void",
        "IntPtr" => "System.IntPtr",
        "UIntPtr" => "System.UIntPtr",
        "UInt64" => "ulong",
        "fn<String,String>" => "System.Func<string,string>",
        "fn<Void>" => "System.Func<System.PropagationUnit>",
        _ when type.StartsWith("System.") => type,
        _ when type.StartsWith("arrayref<") => CSharp(type[9..^1]) + "[]",
        _ => throw new InvalidDataException("Unsupported runtime service declaration.")
    };
    static bool IsProperty(string name) => name is "CurrentTaskQueue" or "DefaultTaskQueue";
    public static string Declarations => "\n#nullable enable annotations\nnamespace Runtime.CompilerServices { public static class RuntimeServices { "
        + string.Join(" ", Members.Select(m => IsProperty(m.Name) ? $"public static {CSharp(m.Result)} {m.Name} => default;" : $"public static {CSharp(m.Result)} {m.Name}({string.Join(',', m.Args.Select((t, i) => (m.Name.StartsWith("Reflection") && t == "arrayref<System.Object>" ? "object?[]" : CSharp(t)) + ((m.Name == "GCKeepAlive" || m.Name == "ObjectReferenceEquals" || m.Name == "ObjectEquals" && i == 1 || m.Name.StartsWith("Reflection") && t == "System.Object" && i >= 2) ? "?" : "") + " arg" + i))}) {(m.Result == "void" ? "{ }" : "=> default;")}")) + " public static System.RuntimeTypeHandle TypeHandle<T>() => default; public static bool IsValue<T>(System.Runtime.Value value) => default; public static T UnpackValue<T>(System.Runtime.Value value) => default; " + QueueDeclarations + " } public static class NativeReflection { public static int ReflectionConstructionCheck(System.RuntimeTypeHandle handle) => default; public static object ReflectionConstruct(System.RuntimeTypeHandle handle) => default; } }\n#nullable restore annotations\n";

    public static ResultBindings.Binding? Bind(MethodReference reference, MethodDefinition definition)
    {
        if (reference.DeclaringType.FullName == ConstructionOwner)
        {
            if (reference.Name is not ("ReflectionConstruct" or "ReflectionConstructionCheck"))
                throw new InvalidDataException("Unsupported native construction facade operation.");
        }
        else if (reference.DeclaringType.FullName != Owner) return null;
        if (reference.Name == "TypeHandle")
        {
            if (!RuntimeSignatures.IsCore(reference.DeclaringType.Scope) || reference.HasThis || !definition.IsPublic || !definition.IsStatic || definition.IsVirtual || definition.ExplicitThis
                || definition.CallingConvention != MethodCallingConvention.Generic || definition.GenericParameters.Count != 1
                || definition.GenericParameters[0].HasConstraints || definition.GenericParameters[0].Attributes != GenericParameterAttributes.NonVariant
                || definition.Parameters.Count != 0 || definition.ReturnType.FullName != "System.RuntimeTypeHandle" || !RuntimeSignatures.IsCore(definition.ReturnType.Scope)
                || reference is not GenericInstanceMethod generic || generic.GenericArguments.Count != 1)
                throw new InvalidDataException("Unsupported type-token service.");
            return new("", [], "System.RuntimeTypeHandle", Instruction: "ldtoken " + RuntimeSignatures.Map(generic.GenericArguments[0], GenericUnionBindings.Type));
        }
        if (reference.Name is "GetDefaultTaskQueue" or "GetCurrentTaskQueue" or "RegisterTaskQueue")
        {
            bool register = reference.Name == "RegisterTaskQueue";
            if (!RuntimeSignatures.IsCore(reference.DeclaringType.Scope) || reference.HasThis || !definition.IsPublic || !definition.IsStatic || definition.IsVirtual
                || reference is not GenericInstanceMethod generic || generic.GenericArguments.Count != 1 || definition.GenericParameters.Count != 1
                || definition.GenericParameters[0].HasConstraints || definition.GenericParameters[0].Attributes != GenericParameterAttributes.NonVariant
                || definition.Parameters.Count != (register ? 1 : 0)
                || (register ? definition.ReturnType.MetadataType != MetadataType.Void || definition.Parameters[0].ParameterType is not GenericParameter { Position: 0 }
                    : definition.ReturnType is not GenericParameter { Position: 0 }))
                throw new InvalidDataException("Unsupported generic queue service.");
            var element = RuntimeSignatures.Map(generic.GenericArguments[0], GenericUnionBindings.Type);
            if (element != "System.Concurrency.Tasks.TaskQueue") throw new InvalidDataException("Unsupported legacy queue identity.");
            return new("", register ? [element] : [], register ? "void" : element,
                Instruction: $"call neoCLR.Runtime.{reference.Name}<{element}>({(register ? element : "")})" + (register ? "\npop" : ""));
        }
        if (reference.Name is "IsValue" or "UnpackValue")
            return BindValue(reference, definition);
        if (!RuntimeSignatures.IsCore(reference.DeclaringType.Scope) || reference.HasThis
            || !definition.IsPublic || !definition.IsStatic || definition.IsVirtual
            || definition.HasGenericParameters || reference is GenericInstanceMethod)
            throw new InvalidDataException("Unsupported runtime service call.");
        var (args, result) = RuntimeSignatures.Match(reference, definition,
            t => t.FullName == "System.Object" && (t.MetadataType == MetadataType.Object || RuntimeSignatures.IsCore(t.Scope) || ApplicationTypes.IsLibrary(t)) ? "System.Object" : t is ArrayType { IsVector: true, ElementType.MetadataType: MetadataType.Int32 } ? "arrayref<Int32>"
                : ManagedArrayBindings.Type(t) ?? ReflectionBindings.Type(t) ?? ProcessBindings.ArrayType(t) ?? GenericUnionBindings.Type(t));
        if (!Members.Any(m => (IsProperty(m.Name) ? "get_" + m.Name : m.Name) == reference.Name && m.Args.SequenceEqual(args) && m.Result == result))
            throw new InvalidDataException("Unsupported runtime service signature: " + reference.FullName);
        if (reference.Name == "StringEquals")
            return new("", args, result, Instruction: "ceq");
        if (reference.Name is "GCCollect" or "GCKeepAlive")
            return new("", args, result, Instruction: $"call neoCLR.Runtime.{reference.Name}({string.Join(',', args)})");
        if (reference.Name == "NotifyWorker")
            return new("", args, result, Instruction: "call neoCLR.Runtime.NotifyWorker(Int32,fn<Void>)");
        if (reference.Name == "ScheduleTask")
            return new("", args, result, Instruction: "call neoCLR.Runtime.ScheduleTask(fn<Void>)\npop");
        if (reference.Name == "RegisterDefaultTaskQueue")
            return new("", args, result, Instruction: "call neoCLR.Runtime.RegisterDefaultTaskQueue(System.Concurrency.Tasks.TaskQueue)\npop");
        if (reference.Name == "ReflectionPropertySet")
            return new("", args, result, Instruction: "call neoCLR.Runtime.ReflectionPropertySet(System.RuntimeTypeHandle,Int32,System.Object,System.Object)\npop");
        if (reference.Name == "WriteLine")
            return new("", args, result, Instruction: "call neoCLR.Runtime.WriteLine(String)\npop");
        if (reference.Name is "IntPtrToInt64" or "UIntPtrToUInt64")
            return new("", args, result, Instruction: reference.Name == "IntPtrToInt64" ? "conv.i8" : "conv.u8");
        if (reference.Name == "LocalDateTime")
            return new("System.Time.LocalDateTime::FromUnixTimeTicks", args, result);
        if (reference.Name == "TypeInfo")
            return new("System.Introspection.RuntimeTypeInfo::FromHandle", args, result);
        if (result.StartsWith("arrayref<"))
        {
            var element = result[9..^1];
            var name = "RuntimeService" + reference.Name;
            var parameters = string.Join(",", args.Select((t, i) => t + " arg" + i));
            var loads = string.Join("\n", args.Select((_, i) => "ldarg arg" + i));
            var signature = string.Join(",", args);
            Helpers[name] = $".function {name}({parameters}) -> {result}\n.local {element}[] source\n.local {result} destination\n.local Int32 index\n{loads}\ncall neoCLR.Runtime.{reference.Name}({signature})\nstloc source\nldloc source\nldlen\nconv.i4\nnewarr {element}\nstloc destination\nldc.i4 0\nstloc index\nbr Test\nCopy:\nldloc destination\nldloc index\nldloc source\nldloc index\nldelem {element}\nstelem {element}\nldloc index\nldc.i4 1\nadd\nstloc index\nTest:\nldloc index\nldloc source\nldlen\nconv.i4\nblt Copy\nldloc destination\nret\n.end\n";
            return new(name, args, result);
        }
        var serviceName = reference.Name.StartsWith("get_", StringComparison.Ordinal) ? reference.Name[4..] : reference.Name;
        if (IsProperty(serviceName) && !definition.IsGetter)
            throw new InvalidDataException("Runtime context lookup must be a property getter.");
        return new("neoCLR.Runtime." + serviceName, args, result);
    }
    static ResultBindings.Binding BindValue(MethodReference reference, MethodDefinition definition)
    {
        if (!RuntimeSignatures.IsCore(reference.DeclaringType.Scope) || reference.HasThis
            || reference is not GenericInstanceMethod method || method.GenericArguments.Count != 1
            || !definition.IsStatic || definition.IsVirtual || definition.GenericParameters.Count != 1
            || definition.GenericParameters[0].HasConstraints
            || definition.GenericParameters[0].Attributes != GenericParameterAttributes.NonVariant
            || definition.Parameters.Count != 1 || definition.Parameters[0].ParameterType.FullName != "System.Runtime.Value"
            || !RuntimeSignatures.IsCore(definition.Parameters[0].ParameterType.Scope)
            || (reference.Name == "IsValue" ? definition.ReturnType.MetadataType != MetadataType.Boolean
                : definition.ReturnType is not GenericParameter parameter || parameter.Owner != definition || parameter.Position != 0))
            throw new InvalidDataException("Unsupported erased native value intrinsic.");
        var element = RuntimeSignatures.Map(method.GenericArguments[0], GenericUnionBindings.Type);
        if (element is not ("String" or "Char" or "SByte" or "Byte" or "Int16" or "UInt16" or "Int32" or "UInt32" or "Int64" or "UInt64" or "Single" or "Double" or "Boolean" or "Void"))
            throw new InvalidDataException("Unsupported erased native payload type.");
        var shape = RuntimeSignatures.Match(reference, definition, GenericUnionBindings.Type);
        if (!shape.Args.SequenceEqual(new[] { "Value" })
            || shape.Result != (reference.Name == "IsValue" ? "Boolean" : element))
            throw new InvalidDataException("Invalid erased native value signature.");
        return new("", shape.Args, shape.Result,
            Instruction: (reference.Name == "IsValue" ? "value.is " : "value.unpack ") + element);
    }
    static readonly Dictionary<string, string> Helpers = new();
    public static void Reset() => Helpers.Clear();
    public static string Adapters => string.Join("\n", Helpers.Values);
}
