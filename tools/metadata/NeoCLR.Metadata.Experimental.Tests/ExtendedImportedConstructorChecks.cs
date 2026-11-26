using NeoCLR.Metadata.Experimental.Model;
using System.Reflection.Metadata;
using System.Reflection.Metadata.Ecma335;
using System.Reflection.PortableExecutable;
using AssemblyDefinition = NeoCLR.Metadata.Experimental.Model.AssemblyDefinition;

internal static class ExtendedImportedConstructorChecks
{
    internal static void Run(string output)
    {
        Directory.CreateDirectory(output);
        var core = new AssemblyIdentity("System.Runtime", new(1, 0, 0, 0));
        var provider = new AssemblyBuilder(new("ConstructorProvider", new(1, 0, 0, 0)), core);
        var owner = provider.AddClass("Example", "Counter");
        var value = owner.AddField("Value", PrimitiveType.Int32, FieldVisibility.Public);
        var ctor = owner.AddConstructor([PrimitiveType.Int32]);
        ctor.LoadArgument(0);
        ctor.LoadArgument(1);
        ctor.StoreField(value);
        ctor.Return();
        var providerBytes = provider.WriteExtendedCliAssembly();
        var snapshot = AssemblyDefinition.ReadExtendedCliAssembly(providerBytes);
        var app = new AssemblyBuilder(new("ConstructorConsumer", new(1, 0, 0, 0)), core);
        var imported = app.ImportReference(snapshot.MainModule.Types.Single().Methods.Single(), core);
        var field = app.ImportReference(snapshot.MainModule.Types.Single().Fields.Single(), core);
        var main = app.AddFunction("Main", new(PrimitiveType.Int32, []));
        main.LoadConstant(42);
        main.NewObject(imported);
        main.LoadField(field);
        main.Return();
        var bytes = app.WriteExtendedCliAssembly();
        using var pe = new PEReader(new MemoryStream(bytes));
        var metadata = pe.GetMetadataReader();
        var member = metadata.MemberReferences.Select(metadata.GetMemberReference).Single(m => metadata.GetString(m.Name) == ".ctor");
        if (member.Parent.Kind != HandleKind.TypeReference || !metadata.GetBlobBytes(member.Signature).SequenceEqual(new byte[] { 0x20, 1, 1, 8 }))
            throw new Exception("constructor requires TypeRef owner and instance void signature");
        if (!AssemblyDefinition.ReadExtendedCliAssembly(bytes).WriteExtendedCliAssembly().SequenceEqual(bytes))
            throw new Exception("constructor snapshot changed");
        File.WriteAllBytes(Path.Combine(output, "ConstructorProvider.dll"), providerBytes);
        File.WriteAllBytes(Path.Combine(output, "ConstructorConsumer.dll"), bytes);
        int blob = pe.PEHeaders.MetadataStartOffset + metadata.GetHeapMetadataOffset(HeapIndex.Blob) + MetadataTokens.GetHeapOffset(member.Signature);
        foreach (var (name, offset, replacement) in new[] { ("StaticConstructor", 1, (byte)0), ("ReturningConstructor", 3, (byte)8) })
        {
            var malformed = (byte[])bytes.Clone();
            malformed[blob + offset] = replacement;
            try { AssemblyDefinition.ReadExtendedCliAssembly(malformed); throw new Exception("invalid constructor accepted"); }
            catch (InvalidDataException error) when (error.Message.Contains("constructor must be instance and return void")) { }
            File.WriteAllBytes(Path.Combine(output, name + ".dll"), malformed);
        }
        Console.WriteLine("PASS imported nongeneric constructor signature, MemberRef and snapshot");
    }
}
