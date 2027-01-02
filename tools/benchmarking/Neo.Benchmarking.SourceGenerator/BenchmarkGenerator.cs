using System.Text;
using System.Text.Json;
using Raven.CodeAnalysis;
using Raven.CodeAnalysis.Syntax;

namespace Neo.Benchmarking.SourceGenerator;

public sealed class BenchmarkGenerator : ISourceGenerator
{
    private const string Scope = "Neo.Benchmarking";
    private static readonly DiagnosticDescriptor Invalid = DiagnosticDescriptor.Create(
        "NEOBENCH001", "Invalid benchmark registration", "The benchmark cannot be registered.", "",
        "{0}", "Benchmarking", DiagnosticSeverity.Error);

    public void Initialize(GeneratorInitializationContext context) { }

    public void Execute(GeneratorExecutionContext context)
    {
        var functions = new List<MethodSymbol>();
        var benchmarks = new List<(MethodSymbol Method, SyntaxNode Node)>();
        foreach (var tree in context.Compilation.SyntaxTrees)
        {
            var model = context.Compilation.GetSemanticModel(tree);
            foreach (var node in tree.GetRoot(context.CancellationToken).DescendantNodes())
            {
                bool moduleFunction = node is FunctionStatementSyntax && node.Parent is GlobalStatementSyntax;
                if (!moduleFunction && node is not (MethodDeclarationSyntax { AttributeLists.Count: > 0 }
                    or FunctionStatementSyntax { AttributeLists.Count: > 0 })) continue;
                context.CancellationToken.ThrowIfCancellationRequested();
                if (model.GetDeclaredSymbol(node) is not MethodSymbol method) continue;
                if (moduleFunction) functions.Add(method);
                if (method.GetAttributes().Any(a => IsAttribute(a, "BenchmarkAttribute")))
                    benchmarks.Add((method, node));
            }
        }

        var registrations = new SortedDictionary<string, string>(StringComparer.Ordinal);
        bool invalid = false;
        foreach (var (method, node) in benchmarks)
        {
            try
            {
                var asyncResult = method.ReturnType is NamedTypeSymbol task && task.Name == "Task" &&
                    Namespace(task.ContainingNamespace) == "System.Concurrency.Tasks" &&
                    task.TypeArguments is [{ SpecialType: SpecialType.System_Int32 }];
                if (node is not FunctionStatementSyntax || node.Parent is not GlobalStatementSyntax ||
                    !IsAccessibleFunction(method) || (!asyncResult && method.ReturnType.SpecialType != SpecialType.System_Int32))
                    throw new InvalidDataException("Expected an accessible nongeneric module function returning int or Task<int>");
                Register(method, functions, registrations, asyncResult ? "AddAsync" : "Add");
            }
            catch (InvalidDataException error)
            {
                invalid = true;
                context.ReportDiagnostic(Diagnostic.Create(Invalid, node.GetLocation(), method.Name + ": " + error.Message));
            }
        }
        if (invalid) return;

        var source = new StringBuilder("module Neo.Benchmarking\nimport System.*\nfunc RegisterDiscoveredBenchmarks(suite: BenchmarkSuite) {\n");
        foreach (var registration in registrations.Values) source.AppendLine(registration);
        context.AddSource("BenchmarkRegistry.rvn", source.AppendLine("}").ToString());
    }

    private static void Register(MethodSymbol method, List<MethodSymbol> functions, SortedDictionary<string, string> registrations, string registration)
    {
        var scope = Namespace(method.ContainingNamespace);
        var name = QualifiedName(method);
        var reference = RavenNames.Reference(scope, method.Name);
        var labels = new CaseLabels();
        foreach (var attribute in method.GetAttributes())
        {
            if (IsAttribute(attribute, "CategoryAttribute"))
                labels.AddCategory(attribute.ConstructorArguments[0].Value as string);
            if (IsAttribute(attribute, "TraitAttribute"))
                labels.AddTrait(attribute.ConstructorArguments[0].Value as string, attribute.ConstructorArguments[1].Value as string);
        }
        var labelArguments = labels.Arguments(testing: false);
        var rows = method.GetAttributes().Where(a => IsAttribute(a, "ArgumentsAttribute") || IsAttribute(a, "ArgumentsSourceAttribute")).ToArray();
        void Add(string selector, string code)
        {
            if (!registrations.TryAdd(selector, code))
                throw new InvalidDataException("Duplicate benchmark selector: " + selector);
        }
        if (rows.Length == 0)
        {
            if (method.Parameters.Length != 0)
                throw new InvalidDataException("Parameterized benchmarks require Arguments or ArgumentsSource");
            Add(name, $"    suite.{registration}({RavenNames.StringLiteral(name)}, {reference}{labelArguments})");
        }
        foreach (var row in rows)
        {
            if (IsAttribute(row, "ArgumentsAttribute"))
            {
                var values = row.ConstructorArguments;
                if (values.Length != method.Parameters.Length)
                    throw new InvalidDataException("Wrong number of inline arguments");
                for (int i = 0; i < values.Length; i++)
                {
                    var type = values[i].Value switch
                    {
                        int => SpecialType.System_Int32,
                        string => SpecialType.System_String,
                        bool => SpecialType.System_Boolean,
                        _ => throw new InvalidDataException("Expected an int, string or bool argument")
                    };
                    if (type != method.Parameters[i].Type.SpecialType)
                        throw new InvalidDataException("Inline argument type does not match the benchmark parameter");
                }
                var selector = name + "(" + string.Join(", ", values.Select(v => JsonSerializer.Serialize(v.Value))) + ")";
                var literals = string.Join(", ", values.Select(v => v.Value is string s ? RavenNames.StringLiteral(s) : JsonSerializer.Serialize(v.Value)));
                Add(selector, $"    suite.{registration}({RavenNames.StringLiteral(selector)}, () => {reference}({literals}){labelArguments})");
            }
            else
            {
                if (method.Parameters.Length != 1 || row.ConstructorArguments is not [{ Value: string provider }])
                    throw new InvalidDataException("ArgumentsSource requires a provider name and one benchmark parameter");
                var candidates = functions.Where(f => QualifiedName(f) == provider ||
                    (Namespace(f.ContainingNamespace) == scope && f.Name == provider)).ToArray();
                if (candidates.Length != 1)
                    throw new InvalidDataException("Missing or ambiguous source: " + provider);
                var function = candidates[0];
                if (!IsAccessibleFunction(function) || function.Parameters.Length != 0 ||
                    function.ReturnType is not ArrayTypeSymbol { Rank: 1 } array ||
                    !SymbolEqualityComparer.Default.Equals(array.ElementType, method.Parameters[0].Type))
                    throw new InvalidDataException("Expected an accessible parameterless source returning an array of the benchmark input type");
                var selector = name + "/" + QualifiedName(function);
                var call = RavenNames.Reference(Namespace(function.ContainingNamespace), function.Name);
                Add(selector, $$"""
                        if true {
                            let rows = {{call}}()
                            if rows.Length == 0 { Panic("Data source returned no rows") }
                            if rows.Length > 10000 { Panic("Data source exceeded 10000 rows") }
                            for index in 0..rows.Length {
                                let value = rows[index]
                                suite.{{registration}}({{RavenNames.StringLiteral(selector)}} + "[" + index.ToString() + "]", () => {{reference}}(value){{labelArguments}})
                            }
                        }
                    """);
            }
        }
    }

    private static bool IsAccessibleFunction(MethodSymbol method) =>
        method.TypeParameters.Length == 0 && method.DeclaredAccessibility is Accessibility.Public or Accessibility.Internal;

    private static bool IsAttribute(AttributeData data, string name) =>
        data.AttributeClass.Name == name && Namespace(data.AttributeClass.ContainingNamespace) == Scope;

    private static string QualifiedName(MethodSymbol method)
    {
        var scope = Namespace(method.ContainingNamespace);
        return scope.Length == 0 ? method.Name : scope + "." + method.Name;
    }

    private static string Namespace(NamespaceSymbol? scope)
    {
        if (scope == null || scope.IsGlobalNamespace) return "";
        var parent = Namespace(scope.ContainingNamespace);
        return parent.Length == 0 ? scope.Name : parent + "." + scope.Name;
    }
}
