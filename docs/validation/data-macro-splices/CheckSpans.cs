using Raven.CodeAnalysis;
using Raven.CodeAnalysis.NeoClr;

var service = new MsBuildProjectSystemService(
    RavenProjectConventions.Default, false, null, null,
    compilerSupportReferencePaths: [typeof(Compilation).Assembly.Location],
    metadataProvider: new NeoClrProjectMetadataProvider());
var workspace = RavenWorkspace.Create(projectSystemService: service);
var project = workspace.OpenProject(Path.GetFullPath(args.Single()));
var compilation = workspace.GetCompilation(project);
var errors = compilation.GetDiagnostics().Where(d => d.Id == "RAV0103").ToArray();
Check("XmlSplices.rvn", ["missingBare", "missingAttribute", "missingContent", "missingOperand"]);
Check("HtmlSplices.rvn", ["missingBare", "missingAttribute", "missingContent", "missingOperand"]);
Check("JsonSplices.rvn", ["missingBare", "missingOperand", "missingQuoted"]);

void Check(string file, string[] names)
{
    var tree = compilation.SyntaxTrees.Single(t => Path.GetFileName(t.FilePath) == file);
    var source = tree.GetText().ToString();
    var diagnostics = errors.Where(d => ReferenceEquals(d.Location.SourceTree, tree)).ToArray();
    foreach (var name in names)
    {
        // An earlier key or string can contain the same text as the unbound name.
        var expected = source.LastIndexOf(name, StringComparison.Ordinal);
        if (expected < 0 || !diagnostics.Any(d => d.Location.SourceSpan.Start == expected
            && d.Location.SourceSpan.Length == name.Length && d.GetMessage().Contains($"'{name}'", StringComparison.Ordinal)))
            throw new Exception($"Missing exact diagnostic for {name} in {file}. Diagnostics: {string.Join("; ", diagnostics.AsEnumerable())}");
    }
    if (diagnostics.Length != names.Length)
        throw new Exception($"Expected {names.Length} unbound names in {file}, got {diagnostics.Length}.");
    Console.WriteLine($"{file}: verified {names.Length} exact identifier spans.");
}
