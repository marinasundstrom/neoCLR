using System.Reflection.Metadata;
using System.Reflection.PortableExecutable;
using Microsoft.CodeAnalysis;
using Microsoft.CodeAnalysis.CSharp;

// Minimal compiler declarations only. None of these placeholder bodies may execute.
static class CoreDeclarations
{
    public const string Identity = "NeoCLR.CoreProbe";
    public static void Write(string path, bool includeConsole = true, bool stringParameter = true, bool unionProbe = false, bool collectionProbe = false, bool libraryBootstrap = false, bool checkedStorage = false, bool collectionStorage = false, bool comparerStorage = false, bool includeFail = true, bool includeMath = true)
    {
        collectionStorage |= comparerStorage;
        var declarations = TargetSurface.Declarations(includeConsole, stringParameter, includeMath);
        if (comparerStorage) declarations += "public struct RuntimeTypeHandle { } namespace Runtime.CompilerServices { public struct Self { } public enum MethodImplOptions { NoInlining = 8, InternalCall = 4096 } public sealed class MethodImplAttribute : System.Attribute { public MethodImplAttribute(MethodImplOptions options) { } } }";
        if (checkedStorage || collectionStorage || libraryBootstrap || collectionProbe) declarations += InitializedArrayBindings.Declarations;
        if (collectionStorage) declarations += FunctionBindings.Declarations
            + (includeFail ? "public static class PanicFunctions { public static void Panic(string message) { } }" : "");
        if (unionProbe)
            declarations = declarations.Replace("public static class Console {", "public static class Console { " + ProcessBindings.ConsoleDeclaration).Replace("public static class Math {",
                "public static class Math { public const double Pi = 3.14159265358979323846; public const double E = 2.7182818284590452354; public const double Tau = 6.283185307179586476925; " + DoubleBindings.MathDeclarations + " public static Result<int, OverflowError> Abs(int value) => default; public static Result<int, InvalidRangeError> Clamp(int value, int min, int max) => default;")
                + "public static class PanicFunctions { public static void Panic(string message) { } }" + UnionDeclarations.Source + FunctionBindings.Declarations + ProcessBindings.Declarations + CalendarBindings.Declarations + HashCodeBindings.Declarations + IPAddressBindings.Declarations + UriBindings.Declarations + PathBindings.Declarations + FileBindings.Declarations + StorageItemBindings.Declarations + StreamBindings.Declarations + StringBuilderBindings.Declarations + ReaderBindings.Declarations + StorageProviderBindings.Declarations + FileSystemBindings.Declarations + ResultBindings.Declarations;
        if (collectionProbe) declarations += FileSystemWatcherDeclarations.Source + SslDeclarations.Source + CompressionDeclarations.Source + CryptographyDeclarations.Source + SqlBindings.Declarations + IndexRangeDeclarations.Source + TupleBindings.Declarations + JsonBindings.Declarations + HttpBindings.Declarations + SocketBindings.ForReference(libraryBootstrap) + CancellationBindings.Declarations + WorkerBindings.Declarations + TaskBindings.ForReference(libraryBootstrap) + Utf8Bindings.Declarations + UnicodeScalarBindings.Declarations + QueryBindings.Declarations + OutcomeOperatorBindings.Declarations + GlobalizationBindings.Declarations + ComparerBindings.Declarations + CollectionDeclarations.Source + ReflectionBindings.Declarations + ReflectionBindings.ProviderDeclarations + NativeMemoryBindings.Declaration + ForeignImportDeclarations.Source + GCBindings.Declarations + InterfaceBindings.Declarations
            + """
                namespace Diagnostics {
                    public class Stopwatch {
                        public static Stopwatch StartNew() => default;
                        public bool IsRunning => default;
                        public long ElapsedTicks => default;
                        public long ElapsedMilliseconds => default;
                        public System.Time.Duration Elapsed => default;
                        public void Start() { }
                        public void Stop() { }
                        public void Reset() { }
                        public void Restart() { }
                    }
                }
                """
            + "namespace Diagnostics { public class StackTrace { public StackTrace() { } public override string ToString() => default; } }";
        if (collectionProbe) declarations = ErrorContextDeclarations.ProjectLeaves(declarations) + ErrorContextDeclarations.Source;
        if (libraryBootstrap) declarations += RuntimeFailureBindings.Declarations + NativeAllocationBindings.Declarations + ParameterSnapshotBindings.Declarations + RuntimeServiceBindings.Declarations + ValueStorageBindings.Declarations;
        var source = Source.Replace("public struct Double { }", unionProbe ? DoubleBindings.Declarations : "public struct Double { }").Replace("public struct Int32 { }", unionProbe ? Int32Bindings.Declarations : "public struct Int32 { }").Replace("public sealed class String { }", StringBindings.Declarations(unionProbe, collectionProbe))
            .Replace("public static class Console { public static void WriteLine(string value) { } }", declarations)
            .Replace("// Obsolete attribute", collectionProbe ? "[System.AttributeUsage((System.AttributeTargets)6140, Inherited = false)] public sealed class ObsoleteAttribute : System.Attribute { public ObsoleteAttribute() {} public ObsoleteAttribute(string? message) {} public ObsoleteAttribute(string? message, bool error) {} public string? Message => default; public bool IsError => default; }" : "")
            .Replace("// Friend assembly attribute", collectionProbe ? "[System.AttributeUsage(System.AttributeTargets.Assembly, AllowMultiple = true, Inherited = false)] public sealed class InternalsVisibleToAttribute : System.Attribute { public InternalsVisibleToAttribute(string assemblyName) { } public string AssemblyName => default; }" : "")
            .Replace("// Union probe attribute", unionProbe ? "public sealed class UnionAttribute : System.Attribute { }" : "");
        if (comparerStorage)
            source = source.Replace("public struct Int32 { }", "public struct Int32 { public int CompareTo(int other) => 0; public bool Equals(int other) => false; public new string ToString() => default; }")
                .Replace("public struct Char { }", "public struct Char { public new string ToString() => default; }")
                .Replace("public struct Int64 { }", "public struct Int64 { public int CompareTo(long other) => 0; }")
                .Replace("public sealed class String {", "public sealed class String { public char this[int index] => default; public static int CompareOrdinalIgnoreCase(string left, string right) => 0;");
        if (comparerStorage)
            source += RuntimeServiceBindings.NativeBootstrapDeclarations;
        if (unionProbe) source = PrimitiveBindings.Project(source).Replace("public struct Boolean { }", BooleanBindings.Declaration);
        if (collectionProbe) source = InterfaceBindings.Project(source.Replace("public class Type { }", "").Replace("public abstract class Enum : ValueType { }", EnumHelpersBindings.Declaration)
            .Replace("public abstract class Object {", "public abstract class Object { public System.Introspection.TypeInfo GetType() => default;"));
        var compilation = CSharpCompilation.Create(Identity,
            [CSharpSyntaxTree.ParseText(source)], references: [],
            options: new CSharpCompilationOptions(OutputKind.DynamicallyLinkedLibrary, allowUnsafe: true));
        using var stream = new MemoryStream();
        var result = compilation.Emit(stream, options: new Microsoft.CodeAnalysis.Emit.EmitOptions(metadataOnly: true, includePrivateMembers: false));
        if (!result.Success) throw new Exception(string.Join("\n", result.Diagnostics));
        stream.Position = 0;
        if (unionProbe)
        {
            using var image = Mono.Cecil.AssemblyDefinition.ReadAssembly(stream);
            var module = image.MainModule;
            if (collectionProbe) { NumberBindings.Project(module); InterfaceBindings.ProjectSelf(module); }
            CalendarBindings.ProjectLayout(module);
            HashCodeBindings.ProjectLayout(module);
            if (collectionProbe)
            {
                var stringFactory = module.GetType("System.String").Methods.Single(m => m.Name == "CreateFromCharacters");
                stringFactory.IsPublic = false;
                stringFactory.IsAssembly = true;
            }
            if (libraryBootstrap) { PrimitiveLibrary.Project(module); OpaqueLibrary.Project(module); EmptyLibrary.Project(module); ErrorCarrierLibrary.Project(module); GenericUnionLibrary.Project(module); }
            if (libraryBootstrap && collectionProbe)
            {
                ArrayLibrary.Project(module);
                var local = module.GetType("System.Time.LocalDateTime");
                var localFactory = new Mono.Cecil.MethodDefinition("FromUnixTimeTicks",
                    Mono.Cecil.MethodAttributes.Public | Mono.Cecil.MethodAttributes.Static | Mono.Cecil.MethodAttributes.HideBySig, local);
                localFactory.Parameters.Add(new Mono.Cecil.ParameterDefinition("ticks", Mono.Cecil.ParameterAttributes.None,
                    module.GetType("System.Time.Instant").Methods.Single(m => m.Name == "FromUnixTimeTicks").Parameters[0].ParameterType));
                local.Methods.Add(localFactory);
                foreach (var provider in new[] { "RuntimeTypeInfo", "RuntimeNominalTypeInfo", "RuntimeFunctionTypeInfo" })
                {
                    var info = module.GetType("System.Introspection." + provider);
                    // Metadata-only C# emission omits internal getters. Retain this
                    // exact provider capability for library authoring, never consumers.
                    if (!info.Methods.Any(m => m.Name == "get_ExecutionHandle"))
                    {
                        var getter = new Mono.Cecil.MethodDefinition("get_ExecutionHandle",
                            Mono.Cecil.MethodAttributes.Assembly | Mono.Cecil.MethodAttributes.HideBySig
                            | Mono.Cecil.MethodAttributes.SpecialName, module.GetType("System.RuntimeTypeHandle"));
                        info.Methods.Add(getter);
                        info.Properties.Add(new Mono.Cecil.PropertyDefinition("ExecutionHandle",
                            Mono.Cecil.PropertyAttributes.None, getter.ReturnType)
                        { GetMethod = getter });
                    }
                    if (!info.Methods.Any(m => m.Name == "FromHandle"))
                    {
                        var factory = new Mono.Cecil.MethodDefinition("FromHandle",
                            Mono.Cecil.MethodAttributes.Assembly | Mono.Cecil.MethodAttributes.Static | Mono.Cecil.MethodAttributes.HideBySig, module.GetType("System.Introspection.TypeInfo"));
                        factory.Parameters.Add(new Mono.Cecil.ParameterDefinition("handle", Mono.Cecil.ParameterAttributes.None,
                            module.GetType("System.RuntimeTypeHandle")));
                        info.Methods.Add(factory);
                    }
                }
            }
            if (collectionProbe) { IntrospectionHierarchy.Project(module); FunctionBindings.Project(module); TaskBindings.Project(module); WorkerBindings.Project(module); CancellationBindings.Project(module); SocketBindings.Project(module, libraryBootstrap); HttpBindings.Project(module); ReaderBindings.Project(module); }
            StorageHierarchy.Project(module);
            IPAddressBindings.Project(module);
            if (collectionProbe) JsonBindings.Project(module);
            NamespaceFunctions.ProjectMath(module);
            NamespaceFunctions.ProjectFault(module);
            var unit = module.GetType("System.PropagationUnit");
            var targetVoid = new Mono.Cecil.TypeReference("System", "Void", module, module, true);
            Mono.Cecil.TypeReference Project(Mono.Cecil.TypeReference type)
            {
                if (type.FullName == unit.FullName) return targetVoid;
                if (type is Mono.Cecil.ByReferenceType byref) return new Mono.Cecil.ByReferenceType(Project(byref.ElementType));
                if (type is Mono.Cecil.GenericInstanceType generic)
                    for (var i = 0; i < generic.GenericArguments.Count; i++) generic.GenericArguments[i] = Project(generic.GenericArguments[i]);
                return type;
            }
            foreach (var type in module.Types)
            {
                foreach (var contract in type.Interfaces) contract.InterfaceType = Project(contract.InterfaceType);
                foreach (var property in type.Properties)
                {
                    property.PropertyType = Project(property.PropertyType);
                    foreach (var parameter in property.Parameters) parameter.ParameterType = Project(parameter.ParameterType);
                }
                foreach (var method in type.Methods)
                {
                    method.ReturnType = Project(method.ReturnType);
                    foreach (var parameter in method.Parameters) parameter.ParameterType = Project(parameter.ParameterType);
                }
            }
            module.Types.Remove(unit);
            foreach (var method in module.Types.SelectMany(t => t.Methods).Where(m => m.HasBody))
            { _ = method.Body.Instructions.Count; _ = method.Body.Variables.Count; }
            foreach (var reference in module.AssemblyReferences.ToArray())
            {
                if (module.GetTypeReferences().Any(t => ReferenceEquals(t.Scope, reference)))
                    throw new InvalidDataException("Core projection introduced an external type scope.");
                module.AssemblyReferences.Remove(reference);
            }
            image.Write(path);
        }
        else if (collectionStorage)
        {
            using var image = Mono.Cecil.AssemblyDefinition.ReadAssembly(stream);
            if (includeFail) NamespaceFunctions.ProjectFault(image.MainModule);
            image.Write(path);
        }
        else File.WriteAllBytes(path, stream.ToArray());
        if (unionProbe && collectionProbe) SourceUnionReferences.Project(path);
    }

    public static string[] ReadDeclaredTypes(string path)
    {
        using var stream = File.OpenRead(path);
        using var pe = new PEReader(stream);
        var reader = pe.GetMetadataReader();
        if (reader.AssemblyReferences.Count != 0)
            throw new Exception("Core declarations depend on external assemblies.");
        return reader.TypeDefinitions.Select(handle => reader.GetTypeDefinition(handle))
            .Select(type => reader.GetString(type.Namespace) + "." + reader.GetString(type.Name)).Order().ToArray();
    }

    const string Source = """
        #nullable enable annotations
        [assembly: System.Runtime.CompilerServices.ReferenceAssembly]
        namespace System {
            public abstract class Object {
                public static bool ReferenceEquals(object? left, object? right) => false;
                public virtual bool Equals(object? other) => false;
                public virtual int GetHashCode() => 0;
                public virtual string ToString() => "";
            }
        #nullable restore annotations
            public abstract class ValueType { }
            public abstract class Enum : ValueType { }
            public struct Void { }
            namespace Runtime { public struct Value { } }
            public struct Boolean { }
            public struct Char { }
            public struct SByte { }
            public struct Byte { }
            public struct Int16 { }
            public struct UInt16 { }
            public struct Int32 { }
            public struct UInt32 { }
            public struct Int64 { }
            public struct UInt64 { }
            public struct Single { }
            public struct Double { }
            public struct IntPtr { }
            public struct UIntPtr { }
            public sealed class String { }
            public abstract class Array { public int Length => 0; }
            public class Type { }
            public abstract class Attribute { protected Attribute() { } }
            // Metadata-only dependency of Raven's extension marker stub. Throwing
            // or constructing it in executable code remains unsupported.
            public class NotImplementedException { }
            // Obsolete attribute
            public sealed class FlagsAttribute : Attribute { }
            public sealed class ParamArrayAttribute : Attribute { public ParamArrayAttribute() { } }
            [Flags]
            public enum AttributeTargets {
                Assembly = 1, Module = 2, Class = 4, Struct = 8, Enum = 16,
                Constructor = 32, Method = 64, Property = 128, Field = 256,
                Event = 512, Interface = 1024, Parameter = 2048, Delegate = 4096,
                ReturnValue = 8192, GenericParameter = 16384, All = 32767
            }
            public sealed class AttributeUsageAttribute : Attribute {
                public AttributeUsageAttribute(AttributeTargets validOn) { }
                public AttributeTargets ValidOn => default;
                public bool AllowMultiple { get; set; }
                public bool Inherited { get; set; }
            }
            public interface Formattable { string ToString(string format, Globalization.Culture culture); }
            public static class Console { public static void WriteLine(string value) { } }
        }
        namespace System.Runtime.CompilerServices {
            public static class IsExternalInit { }
            // Friend assembly attribute
            // Union probe attribute
            public sealed class ReferenceAssemblyAttribute : System.Attribute { }
            // Raven namespace-member metadata marker; not an executable runtime API.
            public sealed class TopLevelAttribute : System.Attribute { }
            public sealed class CompilerGeneratedAttribute : System.Attribute { }
            public sealed class TupleElementNamesAttribute : System.Attribute {
                public TupleElementNamesAttribute(string[] transformNames) { }
            }
            public sealed class ExtensionAttribute : System.Attribute { }
            internal sealed class SpecialNameAttribute : System.Attribute { }
            public sealed class RefSafetyRulesAttribute : System.Attribute {
                public RefSafetyRulesAttribute(int version) { }
            }
        }
        """;
}
