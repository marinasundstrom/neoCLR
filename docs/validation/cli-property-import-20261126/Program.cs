using NeoCLR.Metadata.Experimental.Model;
using NeoCLR.Metadata.Experimental.Introspection;
foreach(var path in args) {
Console.WriteLine(path);
var bytes=File.ReadAllBytes(path);
var a=path.Contains("cli-typespec")?AssemblyDefinition.ReadNativeAssembly(bytes):AssemblyDefinition.ReadExtendedCliAssembly(bytes);
var context=new MetadataLoadContext([a]);
var t=context.Resolve(a.Identity).GetTypes().Single(t=>t.Name == "ArrayList`1");
Console.WriteLine(t.DisplayName);
foreach(var p in t.GetProperties()) Console.WriteLine($"Property {p.Name} type={p.PropertyType.DisplayName} getter={p.GetMethod?.Name} token={p.GetMethod?.MetadataToken:X8} static={p.IsStatic} virtual={p.GetMethod?.IsVirtual} abstract={p.GetMethod?.IsAbstract} newslot={p.GetMethod?.IsNewSlot} flags={a.MainModule.GetMethodDefinition(p.GetMethod!.MetadataToken)!.Attributes:X}");
foreach(var f in t.GetFields()) Console.WriteLine($"Field {f.Name}");
}
