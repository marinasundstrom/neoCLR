using System.Reflection;
using System.Reflection.Metadata;
using System.Reflection.Metadata.Ecma335;
using System.Reflection.PortableExecutable;

// Ordinary ECMA tables and signatures: no neoCLR category hint or custom stream.
var output = Path.GetFullPath(args[0]);
Directory.CreateDirectory(output);
foreach (var value in new[] { true, false })
{
    var md = new MetadataBuilder();
    var name = value ? "ValueForward" : "WrongClassForward";
    md.AddModule(0, md.GetOrAddString(name + ".dll"), md.GetOrAddGuid(new Guid("223a0d4f-5500-4fd0-808d-d5cf3ffec022")), default, default);
    md.AddAssembly(md.GetOrAddString(name), new Version(1, 0, 0, 0), default, default, 0, AssemblyHashAlgorithm.None);
    var owner = md.AddAssemblyReference(md.GetOrAddString("ValueBoxes"), new Version(1, 0, 0, 0), default, default, 0, default);
    md.AddTypeReference(owner, md.GetOrAddString("Example"), md.GetOrAddString("Payload"));
    md.AddTypeDefinition(TypeAttributes.NotPublic, default, md.GetOrAddString("<Module>"), default, MetadataTokens.FieldDefinitionHandle(1), MetadataTokens.MethodDefinitionHandle(1));
    var bodies = new BlobBuilder();
    var code = new BlobBuilder();
    code.WriteBytes(new byte[] { 0x02, 0x2a }); // ldarg.0; ret
    var body = new MethodBodyStreamEncoder(bodies).AddMethodBody(new InstructionEncoder(code), maxStack: 1);
    var signature = new BlobBuilder();
    var tag = value ? (byte)0x11 : (byte)0x12;
    signature.WriteBytes(new byte[] { 0, 1, tag, 5, tag, 5 });
    md.AddMethodDefinition(MethodAttributes.Public | MethodAttributes.Static, MethodImplAttributes.IL, md.GetOrAddString("Forward"), md.GetOrAddBlob(signature), body, MetadataTokens.ParameterHandle(1));
    var pe = new ManagedPEBuilder(new PEHeaderBuilder(imageCharacteristics: Characteristics.ExecutableImage | Characteristics.Dll), new MetadataRootBuilder(md), bodies, strongNameSignatureSize: 0, flags: CorFlags.ILOnly,
        deterministicIdProvider: _ => new BlobContentId(Guid.Parse("3cc56e1e-9daf-4aa0-839e-360bca004572"), 0));
    var image = new BlobBuilder();
    pe.Serialize(image);
    File.WriteAllBytes(Path.Combine(output, name + ".dll"), image.ToArray());
}
