using NeoCLR.Metadata.Experimental.Model;
using System.Reflection.Metadata;
using System.Reflection.Metadata.Ecma335;
using System.Buffers.Binary;
using System.Reflection.PortableExecutable;
using AssemblyDefinition = NeoCLR.Metadata.Experimental.Model.AssemblyDefinition;

internal static class ExtendedImportedNestedChecks
{
    internal static void Run(string output)
    {
        Directory.CreateDirectory(output);
        var core = new AssemblyIdentity("System.Runtime", new(1, 0, 0, 0));
        var provider = new AssemblyBuilder(new("NestedProvider", new(1, 0, 0, 0)), core);
        foreach (var genericOuter in new[] { false, true })
        {
            var outer = genericOuter ? provider.AddGenericClass("Example", "Envelope", ["T"]) : provider.AddClass("Example", "Envelope");
            var item = outer.AddNestedGenericClass("Item", ["T"]);
            var value = item.AddField("Value", SignatureType.TypeParameter(0), FieldVisibility.Public);
            var ctor = item.AddConstructor(new MethodSignature(PrimitiveType.Void, [SignatureType.TypeParameter(0)]));
            ctor.LoadArgument(0);
            ctor.LoadArgument(1);
            ctor.StoreField(value);
            ctor.Return();
            var read = item.AddInstanceMethod("Read", new(SignatureType.TypeParameter(0), []));
            read.LoadArgument(0);
            read.LoadField(value);
            read.Return();
            var plain = outer.AddNestedClass("Plain");
            var answer = plain.AddMethod("Answer", new(PrimitiveType.Int32, []));
            answer.LoadConstant(42);
            answer.Return();
        }
        var providerBytes = provider.WriteExtendedCliAssembly();
        var snapshot = AssemblyDefinition.ReadExtendedCliAssembly(providerBytes);
        var consumer = new AssemblyBuilder(new("NestedConsumer", new(1, 0, 0, 0)), core);
        foreach (var outerName in new[] { "Envelope", "Envelope`1" })
        {
            var outer = snapshot.MainModule.Types.Single(t => t.Name == outerName);
            var item = outer.NestedTypes.Single(t => t.Name == "Item`1");
            var ctor = consumer.ImportReference(item.Methods.Single(m => m.Name == ".ctor"), core).MakeConstructedReference([PrimitiveType.Int32]);
            var read = consumer.ImportReference(item.Methods.Single(m => m.Name == "Read"), core).MakeConstructedReference([PrimitiveType.Int32]);
            var suffix = outer.GenericArity == 0 ? "" : "GenericOuter";
            var main = consumer.AddFunction("Main" + suffix, new(PrimitiveType.Int32, []));
            main.LoadConstant(42);
            main.NewObject(ctor);
            main.Call(read);
            main.Return();
            var field = consumer.ImportReference(item.Fields.Single(), core).MakeConstructedReference(PrimitiveType.Int32);
            var fieldMain = consumer.AddFunction("Field" + suffix, new(PrimitiveType.Int32, []));
            fieldMain.LoadConstant(42);
            fieldMain.NewObject(ctor);
            fieldMain.LoadField(field);
            fieldMain.Return();
            var plain = outer.NestedTypes.Single(t => t.Name == "Plain");
            var answer = consumer.ImportReference(plain.Methods.Single(), core);
            var plainMain = consumer.AddFunction("Plain" + suffix, new(PrimitiveType.Int32, []));
            plainMain.Call(answer);
            plainMain.Return();
        }
        var bytes = consumer.WriteExtendedCliAssembly();
        using var pe = new PEReader(new MemoryStream(bytes));
        var metadata = pe.GetMetadataReader();
        var nested = metadata.TypeReferences.Select(metadata.GetTypeReference).Where(r => r.ResolutionScope.Kind == HandleKind.TypeReference).ToArray();
        if (nested.Length != 4 || nested.Any(r => !r.Namespace.IsNil))
            throw new Exception("nested imports must use declaring TypeRef scopes and empty namespaces");
        if (!AssemblyDefinition.ReadExtendedCliAssembly(bytes).WriteExtendedCliAssembly().SequenceEqual(bytes))
            throw new Exception("nested imported snapshot changed");
        var nestedHandle = metadata.TypeReferences.First(h => metadata.GetTypeReference(h).ResolutionScope.Kind == HandleKind.TypeReference);
        int row = MetadataTokens.GetRowNumber(nestedHandle);
        int offset = pe.PEHeaders.MetadataStartOffset + metadata.GetTableMetadataOffset(TableIndex.TypeRef)
            + (row - 1) * metadata.GetTableRowSize(TableIndex.TypeRef);
        foreach (var (name, scope) in new[] { ("CyclicScope", (row << 2) | 3), ("MissingScope", (4095 << 2) | 3) })
        {
            var invalid = (byte[])bytes.Clone();
            BinaryPrimitives.WriteUInt16LittleEndian(invalid.AsSpan(offset), (ushort)scope);
            try { AssemblyDefinition.ReadExtendedCliAssembly(invalid); throw new Exception("invalid nested reference accepted"); }
            catch (InvalidDataException) { }
            File.WriteAllBytes(Path.Combine(output, name + ".dll"), invalid);
        }
        File.WriteAllBytes(Path.Combine(output, "NestedProvider.dll"), providerBytes);
        File.WriteAllBytes(Path.Combine(output, "NestedConsumer.dll"), bytes);
        Console.WriteLine("PASS nested TypeRef scopes, distinct generic enclosing identities and snapshot");
    }
}
