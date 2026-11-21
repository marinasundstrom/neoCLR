using System.Reflection;
using NeoCLR.Metadata.Experimental.Model;
using AssemblyBuilder = NeoCLR.Metadata.Experimental.Model.AssemblyBuilder;
internal static class ExtendedBoxChecks
{
    internal static void Run(string output)
    {
        var host = typeof(object).Assembly.GetName();
        var graph = new AssemblyBuilder(new("ValueBoxes", new(1, 0, 0, 0)), new(host.Name!, host.Version!));
        var payload = graph.AddValueType("Example", "Payload");
        var number = payload.AddField("Number", PrimitiveType.Int32, FieldVisibility.Public);
        var ctor = payload.AddConstructor([PrimitiveType.Int32]);
        ctor.LoadArgument(0); ctor.LoadArgument(1); ctor.StoreField(number); ctor.Return();
        var main = graph.AddFunction("BoxMain", new(PrimitiveType.Int32, []));
        var boxed = main.DeclareLocal(graph.CoreObjectType);
        var copy = main.DeclareLocal(payload);
        main.LoadConstant(42); main.NewObject(ctor); main.Emit(OpCode.Box, payload); main.StoreLocal(boxed);
        main.LoadLocal(boxed); main.Emit(OpCode.Isinst, payload); main.Emit(OpCode.UnboxAny, payload); main.StoreLocal(copy);
        main.LoadLocalAddress(copy); main.LoadConstant(99); main.StoreField(number);
        main.LoadLocal(boxed); main.Emit(OpCode.UnboxAny, payload); main.LoadField(number); main.Return();
        var probe = graph.AddFunction("Probe", new(graph.CoreObjectType, [graph.CoreObjectType]));
        probe.LoadArgument(0); probe.Emit(OpCode.Isinst, payload); probe.Return();
        var image = graph.WriteExtendedCliAssembly();
        foreach (var bytes in new[] { graph.Write(), image })
        {
            var assembly = Assembly.Load(bytes);
            if (!Equals(assembly.ManifestModule.GetMethod("BoxMain")!.Invoke(null, null), 42))
                throw new Exception("boxing/unbox.any copy semantics differ");
            var boxedValue = Activator.CreateInstance(assembly.GetType("Example.Payload")!, [42]);
            var test = assembly.ManifestModule.GetMethod("Probe")!;
            if (!ReferenceEquals(boxedValue, test.Invoke(null, [boxedValue])) ||
                test.Invoke(null, [new object()]) is not null || test.Invoke(null, [null]) is not null)
                throw new Exception("value isinst must retain box identity or return null");
        }
        File.WriteAllBytes(Path.Combine(output, "ValueBoxes.dll"), image);
    }
}
