using System.Reflection;
using System.Reflection.Metadata;
using NeoCLR.Metadata.Experimental.Model;
using AssemblyBuilder = NeoCLR.Metadata.Experimental.Model.AssemblyBuilder;
using AssemblyDefinition = NeoCLR.Metadata.Experimental.Model.AssemblyDefinition;

internal static class FinallyAuthoringChecks
{
    private static AssemblyBuilder Graph() => new(new("Cleanup", new(1, 0, 0, 0)), new("System.Runtime", new(10, 0, 0, 0)));
    private static MethodBuilder Add(AssemblyBuilder graph, string name)
    {
        var method = graph.AddFunction("Example.Cleanup", name, new(PrimitiveType.Int32, [PrimitiveType.Int32]));
        var il = method.GetILGenerator();
        var value = il.DeclareLocal(PrimitiveType.Int32);
        var start = il.DefineLabel(); var handler = il.DefineLabel(); var exit = il.DefineLabel();
        var body = method.Definition.Body;
        var view = body.FinallyRegions;
        var region = body.AddFinallyRegion(start, handler, handler, exit);
        if (view.Count != 1 || !ReferenceEquals(view[0], region) || !ReferenceEquals(region.TryStart, start))
            throw new Exception("canonical region view");
        il.MarkLabel(start);
        if (name == "Choose")
        {
            // Force a fat clause through a protected range longer than 255 bytes.
            for (int i = 0; i < 80; i++) { il.LoadConstant(i); il.Emit(OpCode.Pop); }
            var early = il.DefineLabel();
            il.LoadArgument(0); il.Emit(OpCode.Brfalse, early);
            il.LoadArgument(0); il.StoreLocal(value); il.Emit(OpCode.Leave, exit);
            il.MarkLabel(early); il.LoadConstant(7); il.StoreLocal(value); il.Emit(OpCode.Leave, exit);
        }
        else if (name == "Loop")
        {
            var condition = il.DefineLabel(); var increment = il.DefineLabel();
            il.LoadConstant(0); il.StoreLocal(value); il.Emit(OpCode.Br, condition);
            il.MarkLabel(increment); il.LoadLocal(value); il.LoadConstant(1); il.Add(); il.StoreLocal(value);
            il.MarkLabel(condition); il.LoadLocal(value); il.LoadArgument(0); il.Emit(OpCode.Clt); il.Emit(OpCode.Brtrue, increment);
            il.Emit(OpCode.Leave, exit);
        }
        else
        {
            il.LoadArgument(0); il.StoreLocal(value); il.LoadConstant(99); il.Emit(OpCode.Leave, exit);
        }
        il.MarkLabel(handler); il.LoadLocal(value); il.LoadConstant(10); il.Add(); il.StoreLocal(value); il.Emit(OpCode.Endfinally);
        il.MarkLabel(exit); il.LoadLocal(value); il.Return();
        return method;
    }
    internal static void Run(string? output = null)
    {
        var graph = Graph();
        string[] names = ["Run", "Choose", "Loop"];
        var methods = names.Select(n => Add(graph, n)).ToArray();
        var extended = graph.WriteExtendedCliAssembly();
        var read = AssemblyDefinition.ReadExtendedCliAssembly(extended);
        if (!read.WriteExtendedCliAssembly().SequenceEqual(extended) || read.MainModule.Functions.Any(m =>
            m.ExceptionRegions.Count != 1 || m.ExceptionRegions[0].Kind != ExceptionRegionKind.Finally))
            throw new Exception("authored finally snapshot");
        var clauses = read.MainModule.Functions.Select(m => m.ExceptionRegions.Single()).ToArray();
        if (clauses[0].TryLength > 255 || clauses[1].TryLength <= 255) throw new Exception("small/fat fixture ranges");
        if (!extended.SequenceEqual(graph.WriteExtendedCliAssembly())) throw new Exception("writing changed authored graph");
        Reject<InvalidDataException>(() => graph.WriteNativeAssembly());
        var facade = graph.AddClass("Example", "Cleanup");
        foreach (var target in methods)
        {
            var method = facade.AddMethod(target.Name, new(PrimitiveType.Int32, [PrimitiveType.Int32]));
            method.LoadArgument(0); method.Call(target); method.Return();
        }
        var ordinary = graph.Write();
        var clr = Assembly.Load(ordinary).GetType("Example.Cleanup")!;
        foreach (int input in new[] { -1, 0, 1, 3 })
            foreach (var name in names)
                if ((int)clr.GetMethod(name)!.Invoke(null, [input])! != ExtendedFinallyChecks.Expected(name, input))
                    throw new Exception("CLR authored cleanup");
        if (AssemblyDefinition.ReadAssembly(ordinary, false).MainModule.Functions.Any(m => m.ExceptionRegions.Count != 1))
            throw new Exception("ordinary CLI regions missing");
        InvalidBodies();
        var first = methods[0];
        var region = first.Definition.Body.FinallyRegions[0];
        Reject<ArgumentException>(() => first.Definition.Body.AddFinallyRegion(region.TryStart, region.TryEnd, region.HandlerStart, region.HandlerEnd));
        Reject<NotSupportedException>(() => ((IList<FinallyRegionDefinition>)first.Definition.Body.FinallyRegions).Clear());
        first.ClearBody();
        if (first.Definition.Body.FinallyRegions.Count != 0 || first.Locals.Count != 1) throw new Exception("clear body contract");
        Reject<ArgumentNullException>(() => first.Definition.Body.AddFinallyRegion(null!, region.TryEnd, region.HandlerStart, region.HandlerEnd));
        Reject<ArgumentException>(() => first.Definition.Body.AddFinallyRegion(methods[1].DefineLabel(), region.TryEnd, region.HandlerStart, region.HandlerEnd));
        first.LoadConstant(42); first.Return(); _ = graph.Write();
        if (output is not null)
        {
            Directory.CreateDirectory(output);
            File.WriteAllBytes(Path.Combine(output, "Cleanup.dll"), extended);
            File.WriteAllBytes(Path.Combine(output, "DotNet.dll"), ordinary);
        }
        Console.WriteLine("PASS finally authoring: small/fat clauses, CLR 12 cases, snapshots, ownership, clearing, invalid control flow and native output gate");
    }
    private static void InvalidBodies()
    {
        foreach (var kind in new[] { "missing", "outside", "branch", "ret", "stack", "fault", "unassigned", "handlerBranch", "empty", "noRegion" })
        {
            var graph = Graph(); var method = graph.AddFunction("Bad", new(PrimitiveType.Int32, []));
            var value = method.DeclareInt32Local();
            var start = method.DefineLabel(); var handler = method.DefineLabel(); var exit = method.DefineLabel();
            if (kind != "noRegion") method.Definition.Body.AddFinallyRegion(start, handler, handler, exit);
            if (kind != "missing") method.MarkLabel(start);
            if (kind != "unassigned") { method.LoadConstant(1); method.StoreLocal(value); }
            if (kind == "ret") { method.LoadConstant(1); method.Return(); }
            else method.Emit(kind == "branch" ? OpCode.Br : OpCode.Leave, exit);
            method.MarkLabel(handler);
            if (kind == "handlerBranch") method.Emit(OpCode.Br, exit);
            if (kind == "fault") { method.LoadConstant(1); method.LoadConstant(0); method.Emit(OpCode.Div); method.Emit(OpCode.Pop); }
            if (kind == "stack") method.LoadConstant(1);
            if (kind != "empty") method.Emit(OpCode.Endfinally);
            method.MarkLabel(exit);
            if (kind == "outside") method.Emit(OpCode.Endfinally);
            method.LoadLocal(value); method.Return();
            Reject<InvalidDataException>(() => graph.Write());
            Reject<InvalidDataException>(() => graph.WriteExtendedCliAssembly());
        }
    }
    private static void Reject<T>(Action action) where T : Exception
    {
        try { action(); } catch (T) { return; }
        throw new Exception("expected " + typeof(T).Name);
    }
}
