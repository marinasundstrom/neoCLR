using System.Reflection;
using System.Reflection.Metadata;
using System.Reflection.Metadata.Ecma335;
using System.Reflection.PortableExecutable;
using System.Runtime.Loader;
using System.Text.Json;

static class Nominal
{
    public static void Write(string output)
    {
        var md = new MetadataBuilder();
        md.AddModule(0, md.GetOrAddString("NominalCli.dll"), md.GetOrAddGuid(Guid.Parse("a436e1b7-3e5c-41e2-805e-906615729add")), default, default);
        md.AddAssembly(md.GetOrAddString("NominalCli"), new Version(1,0,0,0), default, default, (AssemblyFlags)0, AssemblyHashAlgorithm.None);
        var coreName = typeof(object).Assembly.GetName();
        var core = md.AddAssemblyReference(md.GetOrAddString(coreName.Name!), coreName.Version!, default, md.GetOrAddBlob(coreName.GetPublicKeyToken()!), (AssemblyFlags)0, default);
        var obj = md.AddTypeReference(core, md.GetOrAddString("System"), md.GetOrAddString("Object"));
        var value = md.AddTypeReference(core, md.GetOrAddString("System"), md.GetOrAddString("ValueType"));
        BlobBuilder Blob(params byte[] bytes) { var b = new BlobBuilder(); b.WriteBytes(bytes); return b; }
        var baseCtor = md.AddMemberReference(obj, md.GetOrAddString(".ctor"), md.GetOrAddBlob(Blob(0x20,0,1)));
        md.AddTypeDefinition(TypeAttributes.NotPublic, default, md.GetOrAddString("<Module>"), default, MetadataTokens.FieldDefinitionHandle(1), MetadataTokens.MethodDefinitionHandle(1));
        md.AddTypeDefinition(TypeAttributes.Public, md.GetOrAddString("Demo"), md.GetOrAddString("Cell"), obj, MetadataTokens.FieldDefinitionHandle(1), MetadataTokens.MethodDefinitionHandle(5));
        md.AddTypeDefinition(TypeAttributes.Public | TypeAttributes.Sealed | TypeAttributes.SequentialLayout, md.GetOrAddString("Demo"), md.GetOrAddString("Pair"), value, MetadataTokens.FieldDefinitionHandle(2), MetadataTokens.MethodDefinitionHandle(6));
        md.AddFieldDefinition(FieldAttributes.Public, md.GetOrAddString("Number"), md.GetOrAddBlob(Blob(6,8)));
        md.AddFieldDefinition(FieldAttributes.Public, md.GetOrAddString("Number"), md.GetOrAddBlob(Blob(6,8)));
        var classLocal=md.AddStandaloneSignature(md.GetOrAddBlob(Blob(7,1,0x12,8)));
        var structLocal=md.AddStandaloneSignature(md.GetOrAddBlob(Blob(7,1,0x11,12)));
        var bodies = new BlobBuilder(); var encoder = new MethodBodyStreamEncoder(bodies);
        MethodDefinitionHandle Method(string name, byte[] signature, byte[] code, bool ctor=false, StandaloneSignatureHandle locals=default)
        {
            var body=encoder.AddMethodBody(new InstructionEncoder(Blob(code)), maxStack:2, localVariablesSignature:locals, attributes:locals.IsNil?MethodBodyAttributes.None:MethodBodyAttributes.InitLocals);
            return md.AddMethodDefinition(MethodAttributes.Public | MethodAttributes.HideBySig | (ctor ? MethodAttributes.SpecialName | MethodAttributes.RTSpecialName : MethodAttributes.Static), MethodImplAttributes.IL, md.GetOrAddString(name), md.GetOrAddBlob(Blob(signature)), body, MetadataTokens.ParameterHandle(1));
        }
        var main=Method("ClassMain", [0,0,8], [0x1f,42,0x73,5,0,0,6,0x0a,0x06,0x28,3,0,0,6,0x7b,1,0,0,4,0x2a], locals:classLocal);
        Method("StructMain", [0,0,8], [0x1f,42,0x73,6,0,0,6,0x0a,0x06,0x28,4,0,0,6,0x7b,2,0,0,4,0x2a], locals:structLocal);
        Method("ClassIdentity", [0,1,0x12,8,0x12,8], [0x02,0x2a]);
        Method("StructIdentity", [0,1,0x11,12,0x11,12], [0x02,0x2a]);
        Method(".ctor", [0x20,1,1,8], [0x02,0x28,1,0,0,10,0x02,0x03,0x7d,1,0,0,4,0x2a], true);
        Method(".ctor", [0x20,1,1,8], [0x02,0x03,0x7d,2,0,0,4,0x2a], true);
        var builder = new ManagedPEBuilder(new PEHeaderBuilder(imageCharacteristics:Characteristics.ExecutableImage|Characteristics.LargeAddressAware),new MetadataRootBuilder(md),bodies,entryPoint:main,strongNameSignatureSize:0,flags:CorFlags.ILOnly,deterministicIdProvider:_=>new BlobContentId(Guid.Parse("32dc2e86-a24f-4d93-bc8a-e19a8c343620"),0));
        var image=new BlobBuilder();builder.Serialize(image);var bytes=image.ToArray();File.WriteAllBytes(Path.Combine(output,"nominal.dll"),bytes);
        var assembly=AssemblyLoadContext.Default.LoadFromStream(new MemoryStream(bytes));
        var globals=assembly.ManifestModule;
        var classResult=(int)globals.GetMethod("ClassMain")!.Invoke(null,null)!;
        var structResult=(int)globals.GetMethod("StructMain")!.Invoke(null,null)!;
        if(classResult!=42 || structResult!=42)throw new Exception("nominal CLR comparison failed");
        using var pe=new PEReader(new MemoryStream(bytes));var reader=pe.GetMetadataReader();
        int Offset(int rva){var section=pe.PEHeaders.SectionHeaders.Single(s=>rva>=s.VirtualAddress&&rva<s.VirtualAddress+s.VirtualSize);return section.PointerToRawData+rva-section.VirtualAddress;}
        File.WriteAllText(Path.Combine(output,"nominal-report.json"),JsonSerializer.Serialize(new {
            CoreName=coreName.Name,CoreVersion=coreName.Version!.ToString(),CoreIdentity=coreName.FullName,ClassResult=classResult,StructResult=structResult,
            MetadataOffset=pe.PEHeaders.MetadataStartOffset,
            TypeDefOffset=pe.PEHeaders.MetadataStartOffset+reader.GetTableMetadataOffset(TableIndex.TypeDef),
            TypeDefRowSize=reader.GetTableRowSize(TableIndex.TypeDef),
            TypeRefOffset=pe.PEHeaders.MetadataStartOffset+reader.GetTableMetadataOffset(TableIndex.TypeRef),
            MemberRefOffset=pe.PEHeaders.MetadataStartOffset+reader.GetTableMetadataOffset(TableIndex.MemberRef),
            BlobOffset=pe.PEHeaders.MetadataStartOffset+reader.GetHeapMetadataOffset(HeapIndex.Blob),
            Methods=reader.MethodDefinitions.Select(h=>{var d=reader.GetMethodDefinition(h);var body=pe.GetMethodBody(d.RelativeVirtualAddress);return new {Token=MetadataTokens.GetToken(h),Name=reader.GetString(d.Name),Signature=MetadataTokens.GetHeapOffset(d.Signature),CodeOffset=Offset(d.RelativeVirtualAddress)+(body.LocalSignature.IsNil?1:12)};})
        },new JsonSerializerOptions{WriteIndented=true})+"\n");
        Console.WriteLine($"Nominal CLI: CLR class={classResult}, struct={structResult}; core={coreName.FullName}");
    }
}
