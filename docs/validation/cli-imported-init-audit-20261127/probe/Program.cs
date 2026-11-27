using NeoCLR.Metadata.Experimental.Model;
using AssemblyDefinition = NeoCLR.Metadata.Experimental.Model.AssemblyDefinition;
var output = args[0];
var core = new AssemblyIdentity("System.Runtime", new(1,0,0,0));
var library = new AssemblyBuilder(new("InitProvider", new(1,0,0,0)), core);
var owner = library.AddGenericClass("Example", "Box", ["T"]);
var t = SignatureType.TypeParameter(0);
var field = owner.AddField("Stored", t);
var ctor = owner.AddConstructor([]); ctor.Return();
var setter = owner.AddInstanceMethod("set_Value", new(PrimitiveType.Void, [t]));
setter.LoadArgument(0); setter.LoadArgument(1); setter.StoreField(field.MakeConstructedReference(t)); setter.Return();
var getter = owner.AddInstanceMethod("get_Value", new(t, []));
getter.LoadArgument(0); getter.LoadField(field.MakeConstructedReference(t)); getter.Return();
owner.AddProperty("Value", t, getter, setter, isInitOnly: true);
var provider = library.WriteExtendedCliAssembly();
File.WriteAllBytes(Path.Combine(output,"InitProvider.dll"),provider);
var source = AssemblyDefinition.ReadExtendedCliAssembly(provider).MainModule.Types.Single();
var app = new AssemblyBuilder(new("InitConsumer", new(1,0,0,0)),core);
var main = app.AddFunction("Main", new(PrimitiveType.Int32, []));
var create = app.ImportReference(source.Methods.Single(m=>m.Name==".ctor"),core).MakeConstructedReference([PrimitiveType.Int32]);
var set = app.ImportReference(source.Methods.Single(m=>m.Name=="set_Value"),core).MakeConstructedReference([PrimitiveType.Int32]);
var get = app.ImportReference(source.Methods.Single(m=>m.Name=="get_Value"),core).MakeConstructedReference([PrimitiveType.Int32]);
main.NewObject(create); main.Emit(OpCode.Dup); main.LoadConstant(42); main.Call(set); main.Call(get); main.Return();
var image = app.WriteExtendedCliAssembly();
File.WriteAllBytes(Path.Combine(output,"InitConsumer.dll"),image);
Console.WriteLine("PASS imported constructed init setter authoring/writing");
try {
 var snapshot=AssemblyDefinition.ReadExtendedCliAssembly(image);
 Console.WriteLine("snapshot exact: " + snapshot.WriteExtendedCliAssembly().SequenceEqual(image));
} catch(Exception ex) { Console.WriteLine(ex.ToString()); Environment.ExitCode=1; }
var runtimeProvider = System.Reflection.Assembly.Load(provider);
System.Runtime.Loader.AssemblyLoadContext.Default.Resolving += (_, name) => name.Name == "InitProvider" ? runtimeProvider : null;
var runtimeConsumer = System.Reflection.Assembly.Load(image);
Console.WriteLine("CLR result: " + runtimeConsumer.ManifestModule.GetMethod("Main")!.Invoke(null,null));
foreach (var filename in new[]{"InitConsumer.dll","bin/neoclr/ImportedInitLibrary.dll","bin/neoclr/ImportedInitConsumer.dll"}) {
 using var pe = new System.Reflection.PortableExecutable.PEReader(File.OpenRead(Path.Combine(output, filename)));
 var md=System.Reflection.Metadata.PEReaderExtensions.GetMetadataReader(pe);
 foreach(var h in md.MethodDefinitions) {
  var m=md.GetMethodDefinition(h);
  if(md.GetString(m.Name)=="set_Value") Console.WriteLine(filename+" MethodDef: "+Convert.ToHexString(md.GetBlobBytes(m.Signature)));
 }
 foreach(var h in md.MemberReferences) {
  var m=md.GetMemberReference(h);
  if(md.GetString(m.Name)=="set_Value") Console.WriteLine(filename+" MemberRef: "+Convert.ToHexString(md.GetBlobBytes(m.Signature)));
 }
}
