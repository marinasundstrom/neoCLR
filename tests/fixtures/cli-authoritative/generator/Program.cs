using System.Reflection;
using System.Reflection.Metadata;
using System.Reflection.Metadata.Ecma335;
using System.Reflection.PortableExecutable;
using System.Runtime.Loader;
using System.Text.Json;

var output = Path.GetFullPath(args[0]);
Directory.CreateDirectory(output);
var metadata = new MetadataBuilder();
metadata.AddModule(0, metadata.GetOrAddString("ScalarCli.dll"), metadata.GetOrAddGuid(new Guid("54d09160-bd23-4fb0-95d9-9918ff66ae01")), default, default);
metadata.AddAssembly(metadata.GetOrAddString("ScalarCli"), new Version(1, 0, 0, 0), default, default, (AssemblyFlags)0, AssemblyHashAlgorithm.None);
metadata.AddTypeDefinition(TypeAttributes.NotPublic, default, metadata.GetOrAddString("<Module>"), default, MetadataTokens.FieldDefinitionHandle(1), MetadataTokens.MethodDefinitionHandle(1));
var bodies = new BlobBuilder();
var encoder = new MethodBodyStreamEncoder(bodies);
BlobBuilder Blob(params byte[] bytes) { var b = new BlobBuilder(); b.WriteBytes(bytes); return b; }
int Body(byte[] code, StandaloneSignatureHandle locals = default) => encoder.AddMethodBody(new InstructionEncoder(Blob(code)), maxStack: 1, localVariablesSignature: locals, attributes: locals.IsNil ? MethodBodyAttributes.None : MethodBodyAttributes.InitLocals);
var identityBody = Body([0x02, 0x2a]);
var locals = metadata.AddStandaloneSignature(metadata.GetOrAddBlob(Blob(0x07, 0x01, 0x08)));
var mainBody = Body([0x1f, 42, 0x28, 1, 0, 0, 6, 0x0a, 0x06, 0x2a], locals);
var identity = metadata.AddMethodDefinition(MethodAttributes.Public | MethodAttributes.Static | MethodAttributes.HideBySig, MethodImplAttributes.IL, metadata.GetOrAddString("Identity"), metadata.GetOrAddBlob(Blob(0, 1, 8, 8)), identityBody, MetadataTokens.ParameterHandle(1));
var main = metadata.AddMethodDefinition(MethodAttributes.Public | MethodAttributes.Static | MethodAttributes.HideBySig, MethodImplAttributes.IL, metadata.GetOrAddString("Main"), metadata.GetOrAddBlob(Blob(0, 0, 8)), mainBody, MetadataTokens.ParameterHandle(1));
var builder = new ManagedPEBuilder(new PEHeaderBuilder(imageCharacteristics: Characteristics.ExecutableImage | Characteristics.LargeAddressAware), new MetadataRootBuilder(metadata), bodies, entryPoint: main, strongNameSignatureSize: 0, flags: CorFlags.ILOnly, deterministicIdProvider: _ => new BlobContentId(Guid.Parse("6c3c06b0-3e14-416a-a5a5-868f9c7c5ea9"), 0));
var image = new BlobBuilder(); builder.Serialize(image);
var bytes = image.ToArray();
File.WriteAllBytes(Path.Combine(output, "scalar.dll"), bytes);
using var reader = new PEReader(new MemoryStream(bytes));
var md = reader.GetMetadataReader();
int FileOffset(int rva) { var section = reader.PEHeaders.SectionHeaders.Single(s => rva >= s.VirtualAddress && rva < s.VirtualAddress + s.VirtualSize); return section.PointerToRawData + rva - section.VirtualAddress; }
var method = md.GetMethodDefinition(main);
var body = reader.GetMethodBody(method.RelativeVirtualAddress);
var assembly = AssemblyLoadContext.Default.LoadFromStream(new MemoryStream(bytes));
var value = (int)assembly.EntryPoint!.Invoke(null, null)!;
if (value != 42) throw new Exception("CLR comparison failed");
File.WriteAllText(Path.Combine(output, "report.json"), JsonSerializer.Serialize(new {
    GeneratorRuntime = System.Runtime.InteropServices.RuntimeInformation.FrameworkDescription,
    ClrResult = value,
    MetadataOffset = reader.PEHeaders.MetadataStartOffset,
    MainBodyOffset = FileOffset(method.RelativeVirtualAddress),
    MainCodeOffset = FileOffset(method.RelativeVirtualAddress) + 12,
    MainSignatureOffset = MetadataTokens.GetHeapOffset(method.Signature),
    IdentitySignatureOffset = MetadataTokens.GetHeapOffset(md.GetMethodDefinition(identity).Signature),
    MainRva = method.RelativeVirtualAddress,
    body.MaxStack,
    EntryToken = MetadataTokens.GetToken(main)
}, new JsonSerializerOptions { WriteIndented = true }) + "\n");
Console.WriteLine($"CLI tables and bodies emitted; CLR returned {value}");
Nominal.Write(output);
