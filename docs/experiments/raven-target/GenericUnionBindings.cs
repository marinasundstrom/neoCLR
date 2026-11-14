using Mono.Cecil;
using System.Text;

// Per-import closed shapes. Generic metadata is shared; only used adapters are emitted.
static class GenericUnionBindings
{
    sealed record Shape(string Kind, string[] Args, string Name);
    static readonly Dictionary<string, Shape> Shapes = new();
    static readonly Dictionary<string, (string Name, string Body)> Helpers = new();
    public static Func<GenericParameter, string>? ParameterMap { get; set; }
    public static void Reset() { Shapes.Clear(); Helpers.Clear(); ParameterMap = null; }
    static string Register(string kind, params string[] args)
    {
        var name = "System." + kind + (args.Length == 0 ? "" : "<" + string.Join(',', args) + ">");
        Shapes.TryAdd(name, new(kind, args, name));
        if (kind == "Result") { Register("Result.Ok", args[0]); Register("Result.Failure", args[1]); }
        if (kind == "Concurrency.Tasks.TaskOutcome") { Register("Concurrency.Tasks.TaskOutcome.Completed", args[0]); Register("Concurrency.Tasks.TaskOutcome.Cancelled"); }
        if (kind == "Optional") { Register("Optional.Some", args[0]); Register("Optional.None"); }
        return name;
    }
    static int MappingDepth;
    public static string? Type(TypeReference type)
    {
        if (++MappingDepth > 32) { MappingDepth--; throw new InvalidDataException("API type nesting limit exceeded."); }
        try { return Map(type, 0); } finally { MappingDepth--; }
    }
    static string? Map(TypeReference type, int depth)
    {
        if (type is GenericParameter parameter) return ParameterMap?.Invoke(parameter);
        // CLI ELEMENT_TYPE_OBJECT can carry Cecil's host-core scope even when
        // nested in a target generic signature. Match the ordinary import path.
        if (type.FullName == "System.Object" && (type.MetadataType == MetadataType.Object
            || RuntimeSignatures.IsCore(type.Scope))) return "System.Object";
        if (depth > 24) throw new InvalidDataException("Union payload nesting limit exceeded.");
        if (TupleBindings.Type(type) is { } tuple) return tuple;
        if (type is GenericInstanceType g && RuntimeSignatures.IsCore(type.Scope) && type.IsValueType)
        {
            var kind = g.ElementType.FullName switch {
                "System.Result`2" => "Result", "System.Optional`1" => "Optional",
                "System.Result/Ok`1" => "Result.Ok", "System.Result/Failure`1" => "Result.Failure",
                "System.Concurrency.Tasks.TaskOutcome`1" => "Concurrency.Tasks.TaskOutcome",
                "System.Concurrency.Tasks.TaskOutcome/Completed`1" => "Concurrency.Tasks.TaskOutcome.Completed",
                "System.Optional/Some`1" => "Optional.Some", _ => null
            };
            if (kind is null || g.GenericArguments.Count != (kind == "Result" ? 2 : 1)) return null;
            var args = g.GenericArguments.Select(t => Map(t, depth + 1)).ToArray();
            return args.All(t => t is not null) ? Register(kind, args.Select(t => t!).ToArray()) : null;
        }
        if (type.FullName == "System.Optional/None" && type.IsValueType && RuntimeSignatures.IsCore(type.Scope)) return Register("Optional.None");
        if (type.FullName == "System.Concurrency.Tasks.TaskOutcome/Cancelled" && type.IsValueType && RuntimeSignatures.IsCore(type.Scope)) return Register("Concurrency.Tasks.TaskOutcome.Cancelled");
        if (type.FullName == "System.Runtime.Value" && type.IsValueType && RuntimeSignatures.IsCore(type.Scope)) return "Value";
        if (type.FullName == "System.Void" && type.IsValueType && RuntimeSignatures.IsCore(type.Scope)) return "Void";
        return GlobalizationBindings.Type(type) ?? ComparerBindings.Type(type) ?? JsonBindings.Type(type) ?? HttpBindings.Type(type) ?? HashCodeBindings.Type(type) ?? EnumBindings.Type(type) ?? ApplicationTypes.Type(type) ?? StringBuilderBindings.Type(type) ?? ReaderBindings.Type(type) ?? FileSystemBindings.Type(type) ?? StorageItemBindings.Type(type) ?? IPAddressBindings.Type(type) ?? UriBindings.Type(type) ?? PathBindings.Type(type) ?? StreamBindings.Type(type) ?? SocketBindings.Type(type) ?? CancellationBindings.Type(type) ?? WorkerBindings.Type(type) ?? TaskBindings.Type(type) ?? AsyncBindings.Type(type) ?? ReflectionBindings.Type(type) ?? CollectionBindings.Type(type) ?? InterfaceBindings.Type(type) ?? FunctionBindings.Type(type) ?? NativeMemoryBindings.Type(type) ?? ManagedArrayBindings.Type(type) ?? CalendarBindings.Type(type) ?? ErrorBindings.Type(type) ?? PrimitiveBindings.Type(type) ?? type.MetadataType switch {
            MetadataType.Int32 => "Int32", MetadataType.Double => "Double", MetadataType.Boolean => "Boolean", MetadataType.String => "String", _ => null
        };
    }
    public static bool IsType(string type) => Shapes.ContainsKey(type);
    public static bool RequiresInitialization(string type) => false;
    static ResultBindings.Binding Helper(Shape shape, string method, string[] args, string result, bool instance, bool byref, bool construct = false, bool output = false, bool conditionalOutput = true)
    {
        var inputs = instance ? new[] { shape.Name + "&" }.Concat(args).ToArray() : args;
        var key = shape.Name + ":" + method + "(" + string.Join(',', args) + ")" + (construct ? "new" : "call");
        if (!Helpers.TryGetValue(key, out var helper))
        {
            var name = "RuntimeUnion" + Helpers.Count;
            var declaration = inputs.Select((t, i) => (output && i == 1 ? conditionalOutput ? "out(true) " : "out " : "") + t + " arg" + i);
            var body = new StringBuilder($".function {name}({string.Join(',', declaration)}) -> {result}\n");
            if (instance) { body.AppendLine("ldarg arg0"); if (!byref) body.AppendLine("ldobj " + shape.Name); }
            for (var i = instance ? 1 : 0; i < inputs.Length; i++) body.AppendLine("ldarg arg" + i);
            if (method == "set_Value") body.AppendLine("stfld " + shape.Name + "::Value\npop");
            else body.AppendLine((construct ? "newobj instance " : instance ? "call instance " : "call ") + shape.Name + "::" + method + "(" + string.Join(',', args) + ")");
            body.AppendLine("ret\n.end");
            helper = (name, body.ToString()); Helpers.Add(key, helper);
        }
        return new(helper.Name, inputs, result, output ? 1 : -1, ConditionalOutput: conditionalOutput);
    }
    public static ResultBindings.Binding? Construct(MethodReference reference, MethodDefinition definition)
    {
        var owner = Type(reference.DeclaringType);
        if (owner is null || !Shapes.TryGetValue(owner, out var shape)) return null;
        var (args, result) = RuntimeSignatures.Match(reference, definition, Type, allowOpenMethodParameters: ParameterMap is not null);
        var allowed = shape.Kind switch {
            "Result" => new[] { Register("Result.Ok", shape.Args[0]), Register("Result.Failure", shape.Args[1]) },
            "Optional" => new[] { Register("Optional.Some", shape.Args[0]), Register("Optional.None") },
            "Concurrency.Tasks.TaskOutcome" => new[] { Register("Concurrency.Tasks.TaskOutcome.Completed", shape.Args[0]), Register("Concurrency.Tasks.TaskOutcome.Cancelled") },
            "Optional.None" or "Concurrency.Tasks.TaskOutcome.Cancelled" => Array.Empty<string>(), _ => new[] { shape.Args[0] }
        };
        if (result != "void" || (shape.Kind is "Optional.None" or "Concurrency.Tasks.TaskOutcome.Cancelled" ? args.Length != 0 : args.Length != 1 || !allowed.Contains(args[0])))
            throw new InvalidDataException("Unsupported union constructor.");
        return Helper(shape, ".ctor", args, owner, false, false, construct: true);
    }
    public static ResultBindings.Binding? Bind(MethodReference reference, MethodDefinition definition)
    {
        var owner = Type(reference.DeclaringType);
        if (owner is null || !Shapes.TryGetValue(owner, out var shape)) return null;
        var (args, result) = RuntimeSignatures.Match(reference, definition, Type, allowOpenMethodParameters: ParameterMap is not null);
        var name = reference.Name;
        if (definition.IsVirtual && !definition.IsFinal && reference.Name != "ToString") throw new InvalidDataException("Unexpected union virtual method.");
        if (shape.Kind is "Result.Ok" or "Result.Failure" or "Optional.Some" or "Concurrency.Tasks.TaskOutcome.Completed")
        {
            if (reference.HasThis && name == "Deconstruct" && result == "void"
                && args.SequenceEqual(new[] { shape.Args[0] + "&" }) && definition.Parameters[0].IsOut)
            {
                var key = owner + ":Deconstruct";
                if (!Helpers.TryGetValue(key, out var helper))
                {
                    var helperName = "RuntimeUnion" + Helpers.Count;
                    var body = $".function {helperName}({owner}& receiver,out {shape.Args[0]}& value) -> void\nldarg value\nldarg receiver\ncall instance {owner}::get_Value()\nstobj {shape.Args[0]}\nret\n.end\n";
                    helper = (helperName, body);
                    Helpers.Add(key, helper);
                }
                return new(helper.Name, [owner + "&", shape.Args[0] + "&"], "void", 1);
            }
            if (reference.HasThis && name == "set_Value" && args.SequenceEqual(new[] { shape.Args[0] }) && result == "void")
                return Helper(shape, name, args, result, true, true);
            if (reference.HasThis && name == "get_Value" && args.Length == 0 && result == shape.Args[0])
                return Helper(shape, name, args, result, true, true);
        }
        if (shape.Kind is "Result" or "Optional" or "Concurrency.Tasks.TaskOutcome")
        {
            var payload = shape.Args[0]; var residual = shape.Kind == "Result" ? shape.Args[1] : "Void";
            var first = Register(shape.Kind == "Result" ? "Result.Ok" : shape.Kind == "Optional" ? "Optional.Some" : "Concurrency.Tasks.TaskOutcome.Completed", payload);
            var second = shape.Kind == "Result" ? Register("Result.Failure", residual) : Register(shape.Kind == "Optional" ? "Optional.None" : "Concurrency.Tasks.TaskOutcome.Cancelled");
            if (!reference.HasThis && result == owner && args.Length == 1
                && (shape.Kind != "Concurrency.Tasks.TaskOutcome" && name == "FromResidual" && args[0] == residual
                    || shape.Kind == "Result" && (name == "Ok" && args[0] == payload || name == "Failure" && args[0] == residual)))
                return Helper(shape, name, args, result, false, false);
            if (reference.HasThis && args.Length == 0)
            {
                if ((name == "get_Value" && result == "System.Object" || name == "get_HasValue" && result == "Boolean"
                        || name == "ToString" && result == "String"))
                    return Helper(shape, name, args, result, true, true);

            }
            if (reference.HasThis && result == "Boolean" && args.Length == 1 && definition.Parameters[0].IsOut)
            {
                if (name == "TryGetValue" && (args[0] == first + "&" || args[0] == second + "&"))
                    return Helper(shape, "TryGetValue", args, result, true, true, output: true);
                if (shape.Kind != "Concurrency.Tasks.TaskOutcome" && (name == "TryGetOutput" && args[0] == payload + "&" || name == "TryGetResidual" && args[0] == residual + "&"))
                    return Helper(shape, name, args, result, true, true, output: true, conditionalOutput: false);
            }
        }
        throw new InvalidDataException("Unsupported union member: " + reference.FullName);
    }
    public static string Adapters => string.Concat(Helpers.Values.Select(h => h.Body));
}
