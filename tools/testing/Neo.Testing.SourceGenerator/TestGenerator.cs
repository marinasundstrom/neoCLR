using System.Text;
using System.Text.Json;
using Raven.CodeAnalysis;
using Raven.CodeAnalysis.Syntax;

namespace Neo.Testing.SourceGenerator;

public sealed class TestGenerator : ISourceGenerator
{
    private const string Scope = "Neo.Testing.";
    private static readonly DiagnosticDescriptor Invalid = DiagnosticDescriptor.Create(
        "NEOTEST001", "Invalid test registration", "The test cannot be registered.", "",
        "{0}", "Testing", DiagnosticSeverity.Error);

    public void Initialize(GeneratorInitializationContext context) { }

    public void Execute(GeneratorExecutionContext context)
    {
        var functions = new Lazy<(string Scope, string Name)[]>(() =>
            context.Compilation.SyntaxTrees.SelectMany(tree =>
            {
                var model = context.Compilation.GetSemanticModel(tree);
                return tree.GetRoot(context.CancellationToken).DescendantNodes().OfType<FunctionStatementSyntax>()
                    .Where(node => node.Parent is GlobalStatementSyntax)
                    .Select(node => model.GetDeclaredSymbol(node)).OfType<MethodSymbol>()
                    .Select(method => (Namespace(method.ContainingNamespace), method.Name));
            }).ToArray());
        var invalid = false;
        var registrations = new SortedDictionary<string, string>(StringComparer.Ordinal);
        var ids = new HashSet<string>(StringComparer.Ordinal);
        foreach (var tree in context.Compilation.SyntaxTrees)
        {
            var model = context.Compilation.GetSemanticModel(tree);
            foreach (var node in tree.GetRoot(context.CancellationToken).DescendantNodes())
            {
                if (node is not (FunctionStatementSyntax { AttributeLists.Count: > 0 } or MethodDeclarationSyntax { AttributeLists.Count: > 0 }))
                    continue;
                context.CancellationToken.ThrowIfCancellationRequested();
                if (model.GetDeclaredSymbol(node) is not MethodSymbol method) continue;
                var attributes = method.GetAttributes();
                var marker = attributes.FirstOrDefault(a => FullName(a) == Scope + "TestAttribute");
                if (marker is null) continue;
                try
                {
                    if (node is not FunctionStatementSyntax || node.Parent is not GlobalStatementSyntax || method.TypeParameters.Length != 0)
                        throw new InvalidDataException("Expected a nongeneric module function");
                    Register(method, marker, context.Compilation.AssemblyName!, functions, registrations, ids);
                }
                catch (InvalidDataException error)
                {
                    invalid = true;
                    context.ReportDiagnostic(Diagnostic.Create(Invalid, tree.GetLocation(node.Span), method.Name + ": " + error.Message));
                }
            }
        }
        if (invalid) return;
        var source = new StringBuilder("module Neo.Testing\nimport System.*\nfunc RegisterDiscoveredTests(suite: TestSuite) {\n");
        foreach (var line in registrations.Values) source.AppendLine(line);
        context.AddSource("TestRegistry.rvn", source.AppendLine("}").ToString());
    }

    private static void Register(MethodSymbol method, AttributeData marker, string assembly,
        Lazy<(string Scope, string Name)[]> functions, SortedDictionary<string, string> registrations,
        HashSet<string> ids)
    {
        var attributes = method.GetAttributes();
        var scope = Namespace(method.ContainingNamespace);
        var name = scope.Length == 0 ? method.Name : scope + "." + method.Name;
        var reference = RavenNames.Reference(scope, method.Name);
        var description = marker.NamedArguments.FirstOrDefault(a => a.Key == "Description").Value.Value as string
            ?? marker.ConstructorArguments.FirstOrDefault().Value as string;
        var id = marker.NamedArguments.FirstOrDefault(a => a.Key == "Id").Value.Value as string
            ?? Part(assembly) + Part(scope) + Part(name) + "()";
        if (id.Length == 0) throw new InvalidDataException("Test ID must be nonempty");
        var labels = new CaseLabels();
        foreach (var attribute in method.GetAttributes())
        {
            if (FullName(attribute) == Scope + "CategoryAttribute")
                labels.AddCategory(attribute.ConstructorArguments[0].Value as string);
            if (FullName(attribute) == Scope + "TraitAttribute")
                labels.AddTrait(attribute.ConstructorArguments[0].Value as string, attribute.ConstructorArguments[1].Value as string);
        }
        var labelArguments = labels.Arguments(testing: true);
        var data = attributes.Where(a => FullName(a) is Scope + "ArgumentsAttribute" or Scope + "MethodDataSourceAttribute").ToArray();
        void Add(string suffix, string callback, string? provider = null)
        {
            if (!ids.Add(id + suffix)) throw new InvalidDataException("Duplicate test ID: " + id + suffix);
            string Label(string text) => RavenNames.StringLiteral(text + suffix) + (provider == null ? "" : " + \"[\" + index.ToString() + \"]\"");
            var display = string.IsNullOrEmpty(description) ? name : description;
            var registration = method.ReturnType.Name == "Task" && Namespace(method.ReturnType.ContainingNamespace) == "System.Concurrency.Tasks" ? "AddAsync" : "Add";
            var add = $"suite.{registration}({Label(id)}, {Label(display)}, {callback}{labelArguments})";
            var source = provider == null ? "    " + add :
                $"    if true {{\n        let rows = {provider}()\n        if rows.Length == 0 || rows.Length > 10000 {{ Panic(\"Expected 1..10000 data rows\") }}\n        for index in 0..rows.Length {{\n            let value = rows[index]\n            {add}\n        }}\n    }}";
            if (!registrations.TryAdd(name + suffix, source))
                throw new InvalidDataException("Duplicate test name: " + name + suffix);
        }
        if (data.Length == 0)
        {
            if (method.Parameters.Length != 0)
                throw new InvalidDataException("Parameterized tests require Arguments or MethodDataSource");
            Add("", reference);
        }
        foreach (var row in data)
        {
            if (FullName(row) == Scope + "ArgumentsAttribute")
            {
                var values = row.ConstructorArguments.Select(a => a.Value).ToArray();
                var suffix = "(" + string.Join(", ", values.Select(v => JsonSerializer.Serialize(v))) + ")";
                var args = string.Join(", ", values.Select(v => v is string s ? RavenNames.StringLiteral(s) : JsonSerializer.Serialize(v)));
                Add(suffix, $"() => {reference}({args})");
            }
            else
            {
                var provider = (string)row.ConstructorArguments.Single().Value!;
                // Match the complete method name before interpreting a dot as a module separator.
                var candidates = functions.Value.Where(f => (f.Scope == scope && f.Name == provider) ||
                    (f.Scope.Length != 0 && f.Scope + "." + f.Name == provider)).ToArray();
                if (candidates.Length != 1)
                    throw new InvalidDataException("Missing or ambiguous data source: " + provider);
                var owner = candidates[0];
                var providerReference = RavenNames.Reference(owner.Scope, owner.Name);
                Add("/" + (owner.Scope.Length == 0 ? "" : owner.Scope + ".") + owner.Name, $"() => {reference}(value)", providerReference);
            }
        }
    }

    private static string Namespace(NamespaceSymbol? scope)
    {
        if (scope == null || scope.IsGlobalNamespace) return "";
        var parent = Namespace(scope.ContainingNamespace);
        return parent.Length == 0 ? scope.Name : parent + "." + scope.Name;
    }

    private static string Part(string text) => text.Length + ":" + text;
    private static string FullName(AttributeData attribute) => Namespace(attribute.AttributeClass.ContainingNamespace) + "." + attribute.AttributeClass.Name;
}
