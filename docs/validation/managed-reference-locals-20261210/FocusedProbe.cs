using Raven.CodeAnalysis;
using Raven.CodeAnalysis.NeoClr;
using Raven.CodeAnalysis.Syntax;
using NeoCLR.Metadata.Experimental.Model;

var output = args[0];
var format = args[1];
var captured = args[2] == "captured";
Directory.CreateDirectory(output);
const string coreName = "LocalCore";
var coreSource = """
namespace System
public abstract class Object {
    static func ReferenceEquals(left: Object?, right: Object?) -> bool => false
    virtual func ToString() -> string => "object"
    virtual func GetHashCode() -> int => 0
    virtual func Equals(other: Object?) -> bool => false
}
public abstract class ValueType {}
public abstract class Attribute {}
public struct Byte { private var m_value: byte }
public struct Void {}
public struct Boolean { private var m_value: bool }
public struct Int32 { private var m_value: int }
public struct Int64 { private var m_value: long }
public struct UInt64 { private var m_value: ulong }
public class String { private var m_value: string }
public struct RuntimeTypeHandle {}
public struct Index {
    private val value: int
    private val fromEnd: bool
    init(value: int, fromEnd: bool) { self.value = value; self.fromEnd = fromEnd }
    static func FromEnd(value: int) -> Index => Index(value, true)
    static func FromStart(value: int) -> Index => Index(value, false)
    func GetOffset(length: int) -> int => if fromEnd { length - value } else { value }
}
""";
var ownership = Path.Combine(output, "ownership.json");
File.WriteAllText(ownership, System.Text.Json.JsonSerializer.Serialize(new {
 version = 1,
 libraries = new[] { new { assemblyName = coreName, sources = new[] { "Core.rvn" }, types = new[] { "System.RuntimeTypeHandle", "System.Int32", "System.Int64", "System.UInt64", "System.Boolean", "System.String", "System.Void", "System.Index", "System.Byte" } } },
 nativePrimitives = new Dictionary<string,string> { ["System.RuntimeTypeHandle"] = coreName, ["System.Int32"] = coreName, ["System.Int64"] = coreName, ["System.UInt64"] = coreName, ["System.Byte"] = coreName, ["System.Boolean"] = coreName, ["System.String"] = coreName },
 unit = new { assemblyName = coreName, typeName = "System.Void" }
}));
var provider = new NeoClrProjectMetadataProvider();
var project = Path.Combine(output, "Core.rvnproj");
var properties = new Dictionary<string,string> { ["RavenNeoClrSourceCore"] = "true", ["RavenNeoClrRuntimeContracts"] = ownership, ["RavenNeoClrOutputFormat"] = format };
var configured = provider.Load(project, coreName, CompilationOptions.NeoCLR.WithOutputKind(OutputKind.DynamicallyLinkedLibrary), properties, []);
void Emit(Compilation compilation, string projectPath, string name) {
 var errors = compilation.GetDiagnostics().Where(d => d.Severity == DiagnosticSeverity.Error).ToArray();
 if (errors.Length != 0) throw new Exception(string.Join("\n", errors.Select(x => x.ToString())));
 using var image = new MemoryStream();
 var result = compilation.Emit(image, null, new EmitOptions().WithBackend(provider.GetConfiguration(projectPath).CreateEmissionBackend(name)));
 if (!result.Success) throw new Exception(string.Join("\n", result.Diagnostics));
 File.WriteAllBytes(Path.Combine(output, name + ".dll"), image.ToArray());
}
var markers = SyntaxTree.ParseText("""
namespace System.Runtime.CompilerServices
public class NullableAttribute : System.Attribute {
    init(value: byte) {}
    init(value: byte[]) {}
}
public class NullableContextAttribute : System.Attribute {
    init(value: byte) {}
}
""");
Emit(Compilation.Create(coreName, [SyntaxTree.ParseText(coreSource), markers], [], configured.Options.WithSynthesizeStructuralToString(false)), project, coreName);
var consumerSource = """
public struct IndexedValue {
    var Value: int = 40
    var CountReads: int = 0
    val Count: int { get { CountReads += 1; return 1 } }
    var self[index: int]: int { get => Value; set => Value = value }
}
func Main() -> int {
    var indexed = IndexedValue()
    INDEX_WRITE
    if indexed.Value != 42 { return -1 }
    COUNT_CHECK
    return indexed.Value
}
""".Replace("INDEX_WRITE", captured ? "indexed[^1] += 2" : "indexed[0] += 2")
    .Replace("COUNT_CHECK", captured ? "if indexed.CountReads != 1 { return -2 }" : "if indexed.CountReads != 0 { return -2 }");
File.WriteAllText(Path.Combine(output, "Core.rvn"), coreSource);
File.WriteAllText(Path.Combine(output, "Consumer.rvn"), consumerSource);
var consumerProject = Path.Combine(output, "Consumer.rvnproj");
var consumerProperties = new Dictionary<string,string> { ["RavenNeoClrNativeCoreReference"] = Path.Combine(output, coreName + ".dll"), ["RavenNeoClrRuntimeContracts"] = ownership, ["RavenNeoClrOutputFormat"] = format };
var consumer = provider.Load(consumerProject, "Consumer", CompilationOptions.NeoCLR.WithOutputKind(OutputKind.ConsoleApplication), consumerProperties, []);
Emit(Compilation.Create("Consumer", [SyntaxTree.ParseText(consumerSource)], consumer.References.ToArray(), consumer.Options.WithSynthesizeStructuralToString(false)), consumerProject, "Consumer");
Console.WriteLine("PASS " + format + " " + (captured ? "captured" : "ordinary") + " struct indexer emission");
