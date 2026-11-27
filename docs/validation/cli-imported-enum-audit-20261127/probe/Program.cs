using NeoCLR.Metadata.Experimental.Model;
using System.Security.Cryptography;
var host = typeof(object).Assembly.GetName();
var core = new AssemblyIdentity(host.Name!, host.Version!);
var id = new AssemblyIdentity("EnumProvider", new(1,0,0,0));
var provider = new AssemblyBuilder(id,core);
var choice=provider.AddEnum("Example","Choice");
choice.AddEnumMember("Answer",42);
var providerImage=provider.WriteExtendedCliAssembly();
var app=new AssemblyBuilder(new("EnumConsumer",new(1,0,0,0)),core);
var imported=app.CreateEnumReference(id,core,Convert.ToHexString(SHA256.HashData(providerImage)),"Example","Choice");
var main=app.AddFunction("Main",new(PrimitiveType.Int32,[]));
main.LoadConstant(42);
main.GetILGenerator().ConvertToEnum(imported);
main.GetILGenerator().ConvertFromEnum(imported);
main.Return();
var cli=app.Write();
var loaded=System.Reflection.Assembly.Load(providerImage);
System.Runtime.Loader.AssemblyLoadContext.Default.Resolving += (_,name)=>name.Name=="EnumProvider"?loaded:null;
var consumer=System.Reflection.Assembly.Load(cli);
Console.WriteLine("ordinary CLI/.NET result: "+consumer.ManifestModule.GetMethod("Main")!.Invoke(null,null));
try { app.WriteExtendedCliAssembly(); Console.WriteLine("extended writing passed"); }
catch(InvalidDataException e) { Console.WriteLine("extended rejection: "+e.Message); }
