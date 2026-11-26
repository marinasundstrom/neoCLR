using NeoCLR.Metadata.Experimental.Model;
using System.Reflection.Metadata;
using System.Reflection.Metadata.Ecma335;
using System.Buffers.Binary;
using System.Reflection.PortableExecutable;
using AssemblyDefinition = NeoCLR.Metadata.Experimental.Model.AssemblyDefinition;

internal static class ExtendedImportedFieldChecks
{
    internal static void Run(string output)
    {
        Directory.CreateDirectory(output);
        var core = new AssemblyIdentity("System.Runtime", new(1, 0, 0, 0));
        var provider = new AssemblyBuilder(new("FieldProvider", new(1, 0, 0, 0)), core);
        var holder = provider.AddGenericClass("Example", "Holder", ["T"]);
        holder.AddField("Padding", PrimitiveType.Int32, FieldVisibility.Private);
        holder.AddField("Item", SignatureType.TypeParameter(0), FieldVisibility.Public);
        holder.AddField("Locked", PrimitiveType.Int32, FieldVisibility.Public, isReadOnly: true);
        var ctor = holder.AddConstructor(new MethodSignature(PrimitiveType.Void, []));
        ctor.Return();
        var globals = provider.AddClass("Example", "Globals");
        holder.AddField("Link", globals, FieldVisibility.Public);
        globals.AddField("Value", PrimitiveType.Int32, FieldVisibility.Public, isStatic: true);
        var providerBytes = provider.WriteExtendedCliAssembly();
        var snapshot = AssemblyDefinition.ReadExtendedCliAssembly(providerBytes);
        var app = new AssemblyBuilder(new("FieldConsumer", new(1, 0, 0, 0)), core);
        var importedHolder = snapshot.MainModule.Types.Single(t => t.Name == "Holder`1");
        var field = app.ImportReference(importedHolder.Fields.Single(f => f.Name == "Item"), core).MakeConstructedReference(PrimitiveType.Int32);
        var constructor = app.ImportReference(importedHolder.Methods.Single(m => m.Name == ".ctor"), core).MakeConstructedReference([PrimitiveType.Int32]);
        var global = app.ImportReference(snapshot.MainModule.Types.Single(t => t.Name == "Globals").Fields.Single(), core);
        var link = app.ImportReference(importedHolder.Fields.Single(f => f.Name == "Link"), core).MakeConstructedReference(PrimitiveType.Int32);
        var main = app.AddFunction("Main", new(PrimitiveType.Int32, []));
        main.NewObject(constructor);
        main.Emit(OpCode.Dup);
        main.LoadField(link);
        main.Emit(OpCode.Pop);
        main.Emit(OpCode.Dup);
        main.LoadConstant(42);
        main.StoreField(field);
        main.LoadField(field);
        main.StoreField(global);
        main.LoadField(global);
        main.Return();
        var bytes = app.WriteExtendedCliAssembly();
        using var pe = new PEReader(new MemoryStream(bytes));
        var metadata = pe.GetMetadataReader();
        var member = metadata.MemberReferences.Select(metadata.GetMemberReference).Single(m => metadata.GetString(m.Name) == "Item");
        if (member.Parent.Kind != HandleKind.TypeSpecification || !metadata.GetBlobBytes(member.Signature).SequenceEqual(new byte[] { 6, 0x13, 0 }))
            throw new Exception("generic field must retain open VAR signature and TypeSpec parent");
        var loaded = AssemblyDefinition.ReadExtendedCliAssembly(bytes);
        if (!loaded.WriteExtendedCliAssembly().SequenceEqual(bytes)) throw new Exception("field import snapshot changed");
        File.WriteAllBytes(Path.Combine(output, "FieldProvider.dll"), providerBytes);
        File.WriteAllBytes(Path.Combine(output, "FieldConsumer.dll"), bytes);
        using var providerPe = new PEReader(new MemoryStream(providerBytes));
        var providerMetadata = providerPe.GetMetadataReader();
        int fieldTable = providerPe.PEHeaders.MetadataStartOffset + providerMetadata.GetTableMetadataOffset(TableIndex.Field);
        int rowSize = providerMetadata.GetTableRowSize(TableIndex.Field);
        var inaccessible = (byte[])providerBytes.Clone();
        BinaryPrimitives.WriteUInt16LittleEndian(inaccessible.AsSpan(fieldTable + rowSize), 1);
        File.WriteAllBytes(Path.Combine(output, "PrivateProvider.dll"), inaccessible);
        var staticMismatch = (byte[])providerBytes.Clone();
        BinaryPrimitives.WriteUInt16LittleEndian(staticMismatch.AsSpan(fieldTable + rowSize), 0x16);
        File.WriteAllBytes(Path.Combine(output, "StaticProvider.dll"), staticMismatch);
        var readOnly = (byte[])providerBytes.Clone();
        BinaryPrimitives.WriteUInt16LittleEndian(readOnly.AsSpan(fieldTable + rowSize), 0x26);
        File.WriteAllBytes(Path.Combine(output, "ReadonlyProvider.dll"), readOnly);
        var mismatch = (byte[])providerBytes.Clone();
        // Small test heaps use two-byte string/blob indexes. Copy Padding's Int32 signature to Item.
        if (rowSize != 6) throw new Exception("unexpected test field row width");
        providerBytes.AsSpan(fieldTable + 4, 2).CopyTo(mismatch.AsSpan(fieldTable + rowSize + 4, 2));
        File.WriteAllBytes(Path.Combine(output, "MismatchedProvider.dll"), mismatch);
        Console.WriteLine("PASS imported generic instance/static field MemberRefs and snapshot round-trip");
    }
}
