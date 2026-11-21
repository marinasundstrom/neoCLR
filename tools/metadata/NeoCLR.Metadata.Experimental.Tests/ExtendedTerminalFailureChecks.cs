using System.Reflection.Metadata;
using System.Reflection.PortableExecutable;
using NeoCLR.Metadata.Experimental.Model;
using AssemblyBuilder = NeoCLR.Metadata.Experimental.Model.AssemblyBuilder;
using AssemblyDefinition = NeoCLR.Metadata.Experimental.Model.AssemblyDefinition;

internal static class ExtendedTerminalFailureChecks
{
    internal static void Run(string output)
    {
        Directory.CreateDirectory(output);
        var core = typeof(object).Assembly.GetName();
        var graph = new AssemblyBuilder(new("TerminalFailure", new(1, 0, 0, 0)), new(core.Name!, core.Version!));
        var failure = graph.AddFunction("Failure", new(PrimitiveType.Int32, []));
        failure.Fail("terminal ☃ diagnostic");
        var main = graph.AddFunction("Main", new(PrimitiveType.Int32, []));
        main.LoadConstant(42);
        main.Return();
        var caller = graph.AddFunction("Caller", new(PrimitiveType.Int32, []));
        caller.Call(failure);
        caller.Return();
        var dirty = graph.AddFunction("Dirty", new(PrimitiveType.Int32, []));
        dirty.LoadConstant(42);
        dirty.GetILGenerator().Emit(OpCode.Pop);
        dirty.Fail("dirty stack");
        var image = graph.WriteExtendedCliAssembly();
        var loaded = AssemblyDefinition.ReadExtendedCliAssembly(image);
        if (!loaded.WriteExtendedCliAssembly().SequenceEqual(image)) throw new Exception("failure snapshot changed");
        using var pe = new PEReader(new MemoryStream(image));
        var md = pe.GetMetadataReader();
        var method = md.GetMethodDefinition(md.MethodDefinitions.First());
        var body = pe.GetMethodBody(method.RelativeVirtualAddress).GetILBytes()!;
        if (body.Length != 6 || body[0] != 0x72 || body[5] != 0x7a)
            throw new Exception("fail must persist as ldstr/throw");
        File.WriteAllBytes(Path.Combine(output, "TerminalFailure.dll"), image);
        var dirtyMethod = md.GetMethodDefinition(md.MethodDefinitions.Last());
        var dirtyBody = pe.GetMethodBody(dirtyMethod.RelativeVirtualAddress).GetILBytes()!;
        int dirtyOffset = image.AsSpan().IndexOf(dirtyBody);
        int pop = Array.IndexOf(dirtyBody, (byte)0x26);
        if (dirtyOffset < 0 || pop < 0) throw new Exception("missing dirty-stack fixture body");
        var malformed = (byte[])image.Clone();
        malformed[dirtyOffset + pop] = 0; // nop leaves the integer on the stack.
        File.WriteAllBytes(Path.Combine(output, "DirtyStack.dll"), malformed);
        var bare = (byte[])image.Clone();
        int failureOffset = image.AsSpan().IndexOf(body);
        bare[failureOffset] = 0x20; // ldc.i4 rather than a string diagnostic.
        File.WriteAllBytes(Path.Combine(output, "NonString.dll"), bare);
        Console.WriteLine("PASS terminal fail uses standard ldstr/throw and exact metadata snapshots");
    }
}
