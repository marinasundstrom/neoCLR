using Raven.CodeAnalysis;
using Raven.CodeAnalysis.NeoClr;

var service = new MsBuildProjectSystemService(
    RavenProjectConventions.Default, false, null, null,
    compilerSupportReferencePaths: [typeof(Compilation).Assembly.Location],
    metadataProvider: new NeoClrProjectMetadataProvider());
var workspace = RavenWorkspace.Create(projectSystemService: service);
var project = workspace.OpenProject(Path.GetFullPath(args.Single()));
var compilation = workspace.GetCompilation(project);
var tree = compilation.SyntaxTrees.Single(t => Path.GetFileName(t.FilePath) == "Splices.rvn");
var source = tree.GetText().ToString();
var errors = compilation.GetDiagnostics().Where(d => d.Id == "RAV0103").ToArray();
string[] names = ["missingBare", "missingAttribute", "missingContent", "missingOperand"];
foreach (var name in names)
{
    var expected = source.LastIndexOf(name, StringComparison.Ordinal);
    if (!errors.Any(d => ReferenceEquals(d.Location.SourceTree, tree)
        && d.Location.SourceSpan.Start == expected && d.Location.SourceSpan.Length == name.Length
        && d.GetMessage().Contains($"'{name}'", StringComparison.Ordinal)))
        throw new Exception($"Missing exact diagnostic for {name}. Diagnostics: {string.Join("; ", errors.AsEnumerable())}");
}
if (errors.Length != names.Length)
    throw new Exception($"Expected {names.Length} unbound names, got {errors.Length}.");
Console.WriteLine("All four XML splice diagnostics cover the authored identifier.");
