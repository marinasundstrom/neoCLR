using NeoCLR.Metadata.Experimental.Model;

internal static class ExtendedFunctionCastChecks
{
    internal static void Run(string output, string? corePath = null)
    {
        Directory.CreateDirectory(output);
        var host = typeof(object).Assembly.GetName();
        var source = corePath is null ? null : AssemblyDefinition.ReadAssembly(File.ReadAllBytes(corePath));
        var core = source?.Identity ?? new AssemblyIdentity(host.Name!, host.Version!);
        foreach (var scenario in new[] { "Cast", "Test", "Mismatch", "NullCast", "NullTest", "FailedCast" })
        {
            var graph = new AssemblyBuilder(new("Function" + scenario, new(1, 0, 0, 0)), core);
            SignatureType objectType = graph.CoreObjectType;
            if (source is not null)
            {
                var root = graph.ImportReference(source.MainModule.Types.Single(t => t.Namespace == "System" && t.Name == "Object"), core);
                graph.SetNativeObjectRoot(root);
                var slots = new List<ImportedMethodReference>();
                foreach (var slot in new[] {
                    ("ToString", new MethodSignature(PrimitiveType.String, [])),
                    ("Equals", new MethodSignature(PrimitiveType.Boolean, [root])),
                    ("GetHashCode", new MethodSignature(PrimitiveType.Int32, [])) })
                    slots.Add(graph.CreateObjectSlotReference(slot.Item1, slot.Item2));
                graph.CompleteClassBaseReference(root, slots, 0);
                objectType = root;
            }
            var shape = SignatureType.Function(new(PrimitiveType.Int32, []));
            var wrong = SignatureType.Function(new(PrimitiveType.Int32, [PrimitiveType.Int32]));
            var answer = graph.AddFunction("Answer", new(PrimitiveType.Int32, []));
            answer.LoadConstant(42); answer.Return();
            var main = graph.AddFunction("Main", new(PrimitiveType.Int32, []));
            if (scenario.StartsWith("Null")) main.LoadDefault(objectType);
            else { main.BindFunction(shape, answer); main.CastReference(objectType); }
            var target = scenario is "Mismatch" or "FailedCast" ? wrong : shape;
            main.Emit(scenario is "Test" or "Mismatch" or "NullTest" ? OpCode.Isinst : OpCode.Castclass, target);
            if (scenario is "Cast" or "Test") main.InvokeFunction(shape);
            else
            {
                main.Emit(OpCode.ReferenceIsNull);
                main.LoadConstant(42); main.Emit(OpCode.Mul);
            }
            main.Return(); graph.EntryPoint = main;
            File.WriteAllBytes(Path.Combine(output, scenario + ".neox"), NeoCLR.Metadata.Experimental.NativeModuleContainer.WriteBinary(graph.WriteNativeAssembly()));
            var image = graph.WriteExtendedCliAssembly();
            var snapshot = AssemblyDefinition.ReadExtendedCliAssembly(image);
            if (!snapshot.WriteExtendedCliAssembly().SequenceEqual(image)) throw new Exception("function cast snapshot differs");
            File.WriteAllBytes(Path.Combine(output, scenario + ".dll"), image);
        }
        Console.WriteLine("PASS function cast/test authoring and exact snapshots");
    }
}
