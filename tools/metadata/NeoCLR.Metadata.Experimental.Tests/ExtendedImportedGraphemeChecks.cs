using NeoCLR.Metadata.Experimental.Model;

internal static class ExtendedImportedGraphemeChecks
{
    internal static void Run(string output)
    {
        Directory.CreateDirectory(output);
        var provider = AssemblyDefinition.ReadExtendedCliAssembly(File.ReadAllBytes("tests/fixtures/cli-nominal-extended/GraphemeStorage.dll"));
        var core = new AssemblyIdentity("System.Runtime", new(10, 0, 0, 0));
        var app = new AssemblyBuilder(new("ImportedGrapheme", new(1, 0, 0, 0)), core);
        var character = app.ImportReference(provider.MainModule.Types.Single(), core);
        var copy = app.AddFunction("ImportedCopy", new(character, [character, character]));
        var local = copy.DeclareLocal(character);
        copy.LoadArgument(0); copy.StoreLocal(local);
        copy.LoadLocalAddress(local); copy.LoadArgument(1); copy.Emit(OpCode.Stobj, character);
        copy.LoadLocalAddress(local); copy.Emit(OpCode.Ldobj, character);
        copy.Emit(OpCode.Box, character); copy.Emit(OpCode.Isinst, character);
        copy.Emit(OpCode.UnboxAny, character); copy.Return();
        var bytes = app.WriteExtendedCliAssembly();
        var snapshot = AssemblyDefinition.ReadExtendedCliAssembly(bytes);
        if (!snapshot.MainModule.Methods.Single().TryGetSignature(out var signature) ||
            signature!.ReturnType.ReferencedType?.Name != "Character" || snapshot.MainModule.Types.Count != 0)
            throw new Exception("imported grapheme must retain nominal reference without a shadow definition");
        File.WriteAllBytes(Path.Combine(output, "ImportedGrapheme.dll"), bytes);
        Console.WriteLine("Imported Character signatures and operands preserve scoped nominal metadata.");
    }
}
