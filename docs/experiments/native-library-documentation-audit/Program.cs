using Raven.CodeAnalysis;
using Raven.CodeAnalysis.NeoClr;
using System.Text.Json;
if (args.Length is not (2 or 3 or 4)) throw new ArgumentException("Specify bundle, fresh output directory and optional neoCLR repository root and source commit for website links.");
var bundle = Path.GetFullPath(args[0]);
var output = Path.GetFullPath(args[1]);
if (Directory.Exists(output)) throw new IOException("Output must be fresh.");
Directory.CreateDirectory(output);
// Historical bundle sidecars contain XML blocks mislabeled as Markdown. Normalize
// only those complete XML blocks in a private input copy for this migration audit.
if (args.Length >= 3)
{
    var inputCopy = Path.Combine(output, "inputs");
    foreach (var file in Directory.EnumerateFiles(bundle, "*", SearchOption.AllDirectories))
    {
        var target = Path.Combine(inputCopy, Path.GetRelativePath(bundle, file));
        Directory.CreateDirectory(Path.GetDirectoryName(target)!);
        File.Copy(file, target);
    }
    var normalized = new List<string>();
    foreach (var file in Directory.EnumerateFiles(inputCopy, "*.md", SearchOption.AllDirectories))
    {
        var text = File.ReadAllText(file);
        var delimiter = text.IndexOf("\n---", StringComparison.Ordinal);
        if (!text.StartsWith("---\n", StringComparison.Ordinal) || delimiter < 0) continue;
        var start = delimiter + 4;
        var body = text[start..].Trim();
        if (!body.StartsWith("<summary>", StringComparison.Ordinal))
        {
            // Older declarations can mix a plain summary with XML contract tags.
            var contract = System.Text.RegularExpressions.Regex.Match(body, @"(?m)^<(?:param|returns|remarks)[ >]");
            if (!contract.Success || body[..contract.Index].Contains('<')) continue;
            body = new System.Xml.Linq.XElement("summary", body[..contract.Index].Trim()).ToString()
                + body[contract.Index..];
        }
        var xml = System.Xml.Linq.XElement.Parse("<doc>" + body + "</doc>");
        if (xml.Elements().Any(element => element.HasElements || element.Name.LocalName is not ("summary" or "param" or "returns" or "remarks")))
            throw new InvalidDataException("Unsupported historical XML sidecar: " + file);
        var markdown = string.Join("\n\n", xml.Elements().Select(element => element.Name.LocalName switch
        {
            "param" => "@param " + element.Attribute("name")!.Value + " " + element.Value,
            "returns" => "@returns " + element.Value,
            "remarks" => "@remarks " + element.Value,
            _ => element.Value
        }));
        File.WriteAllText(file, text[..start] + "\n\n" + markdown + "\n");
        normalized.Add(Path.GetRelativePath(inputCopy, file));
    }
    File.WriteAllText(Path.Combine(output, "normalized-sidecars.json"), JsonSerializer.Serialize(normalized));
    bundle = inputCopy;
}
var names = new[] { "System.Runtime", "System.Data", "System.Networking", "System.Web" }
    .Concat(new[] { "System.Diagnostics.Process", "Neo.DependencyInjection.Abstractions", "Neo.DependencyInjection", "Neo.Localization.Abstractions", "Neo.Localization", "Neo.Logging.Abstractions", "Neo.Logging", "Neo.Configuration.Abstractions", "Neo.Configuration", "Neo.Configuration.Json", "Neo.Configuration.Toml", "Neo.Configuration.EnvironmentVariables", "Neo.Logging.Configuration", "Neo.Options.Abstractions", "Neo.Options", "Neo.Options.Configuration", "Neo.Web", "Neo.Units", "Neo.Humanizer" }
        .Where(name => File.Exists(Path.Combine(bundle, name + ".dll"))))
    .Concat(File.Exists(Path.Combine(bundle, "System.Data.PostgreSql.dll"))
        ? new[] { "System.Data.PostgreSql" } : Array.Empty<string>()).ToArray();
var paths = names.Select(n => Path.Combine(bundle, n + ".dll")).ToArray();
var provider = new NeoClrProjectMetadataProvider();
var settings = new Dictionary<string, string>
{
    ["RavenNeoClrCoreReference"] = Path.Combine(bundle, "Core.dll"),
    ["RavenNeoClrRuntimeSeed"] = Path.Combine(bundle, "System.runtime.neox"),
    ["RavenNeoClrBootstrapOwnership"] = Path.Combine(bundle, "ownership.json"),
    ["RavenNeoClrObjectLibrary"] = "System.Runtime",
    ["RavenNeoClrAsyncLibrary"] = "System.Runtime"
};
if (JsonDocument.Parse(File.ReadAllText(Path.Combine(bundle, "bundle.json"))).RootElement
    .GetProperty("kind").GetString() == "native-source-core-class-library")
{
    settings.Remove("RavenNeoClrCoreReference");
    settings.Remove("RavenNeoClrBootstrapOwnership");
    settings.Remove("RavenNeoClrObjectLibrary");
    settings["RavenNeoClrNativeCoreReference"] = Path.Combine(bundle, "System.Runtime.dll");
    settings["RavenNeoClrRuntimeContracts"] = Path.Combine(bundle, "ownership.json");
}
var config = provider.Load(Path.Combine(bundle, "Docs.rvnproj"), "Documentation", CompilationOptions.NeoCLR.WithOutputKind(OutputKind.DynamicallyLinkedLibrary), settings, paths);
var compilation = Compilation.Create("Documentation", syntaxTrees: [], references: config.References.ToArray(), options: config.Options);
var errors = compilation.GetDiagnostics().Where(d => d.Severity == DiagnosticSeverity.Error).ToArray();
if (errors.Length != 0) throw new Exception(string.Join("\n", errors.Select(d => d.ToString())));
var assemblies = config.References.OfType<NeoClrMetadataReference>().Select(r => (AssemblySymbol)compilation.GetAssemblyOrModuleSymbol(r)!).ToArray();
if (args.Length >= 3)
{
    // Recover reviewed XML help only when its canonical ID matches a real native
    // declaration. NamespaceMembers is the documented temporary CLI carrier.
    var sourceXml = System.Xml.Linq.XDocument.Load(Path.Combine(Path.GetFullPath(args[2]), "api-docs/NeoCLR.CoreProbe.xml"));
    var comments = sourceXml.Descendants("member").ToDictionary(
        element => element.Attribute("name")!.Value.Replace(".NamespaceMembers.", ".", StringComparison.Ordinal));
    var idBuilder = typeof(Compilation).Assembly.GetType("Raven.CodeAnalysis.Documentation.DocumentationCommentIdBuilder")!
        .GetMethod("TryGetMemberId")!;
    var restored = new List<object>();
    foreach (var assembly in assemblies)
    {
        var xmlPath = Path.Combine(bundle, assembly.Name + ".xml");
        var xml = System.Xml.Linq.XDocument.Load(xmlPath);
        var members = xml.Root!.Element("members")!;
        var existing = members.Elements("member").Select(element => element.Attribute("name")!.Value).ToHashSet();
        void Recover(Symbol symbol)
        {
            object?[] arguments = [symbol, null];
            if ((bool)idBuilder.Invoke(null, arguments)! && arguments[1] is string id &&
                comments.TryGetValue(id, out var comment) && existing.Add(id))
            {
                var copy = new System.Xml.Linq.XElement(comment);
                copy.SetAttributeValue("name", id);
                members.Add(copy);
                restored.Add(new { assembly = assembly.Name, id, sourceId = comment.Attribute("name")!.Value });
            }
            if (symbol is NamespaceOrTypeSymbol owner)
                foreach (var child in owner.GetMembers()) Recover(child);
        }
        Recover(assembly.GlobalNamespace);
        xml.Save(xmlPath);
    }
    File.WriteAllText(Path.Combine(output, "restored-xml-comments.json"), JsonSerializer.Serialize(restored, new JsonSerializerOptions { WriteIndented = true }));
    // Reload immutable documentation snapshots after preparing the private inputs.
    config = provider.Load(Path.Combine(bundle, "Docs.rvnproj"), "Documentation", CompilationOptions.NeoCLR.WithOutputKind(OutputKind.DynamicallyLinkedLibrary), settings, paths);
    compilation = Compilation.Create("Documentation", syntaxTrees: [], references: config.References.ToArray(), options: config.Options);
    errors = compilation.GetDiagnostics().Where(d => d.Severity == DiagnosticSeverity.Error).ToArray();
    if (errors.Length != 0) throw new InvalidDataException(string.Join("\n", errors.Select(d => d.ToString())));
    assemblies = config.References.OfType<NeoClrMetadataReference>().Select(r => (AssemblySymbol)compilation.GetAssemblyOrModuleSymbol(r)!).ToArray();
}
File.WriteAllText(Path.Combine(output, "constants.json"), JsonSerializer.Serialize(
    config.References.OfType<NeoClrMetadataReference>().Select(reference => new
    {
        assembly = reference.Definition.Identity.Name,
        constants = reference.Definition.MainModule.Constants.Select(constant => new { constant.Namespace, constant.Name, constant.Value, visibility = constant.Visibility.ToString() })
    }), new JsonSerializerOptions { WriteIndented = true }));
var inventory = new List<object>();
var recordHelpers = new List<string>();
void Visit(NamespaceOrTypeSymbol owner)
{
    foreach (var member in owner.GetMembers())
    {
        // The compiler emits this record copy helper without a callable Raven name.
        if (member is MethodSymbol { Name: "<Clone>$", ContainingType: { } containing })
            recordHelpers.Add($"M:{containing.ToFullyQualifiedMetadataName().Replace('+', '.')}.<Clone>$");
        else if (member is NamespaceSymbol ns) Visit(ns);
        else if (member is NamedTypeSymbol type && type.DeclaredAccessibility == Accessibility.Public)
        {
            inventory.Add(new { name = type.ToDisplayString(), assembly = type.ContainingAssembly.Name, kind = type.TypeKind.ToString() }); Visit(type);
        }
    }
}
foreach (var assembly in assemblies) Visit(assembly.GlobalNamespace);
File.WriteAllText(Path.Combine(output, "types.json"), JsonSerializer.Serialize(inventory, new JsonSerializerOptions { WriteIndented = true }));
var site = Path.Combine(output, "site");
var apiOutput = site;
var options = new DocumentationSiteOptions([], ExcludedMembers: recordHelpers, ExtensionNamespaces: ["System", "System.Collections", "System.Linq", "System.Runtime.Reflection", "System.Concurrency.Tasks", "System.Web.Dom"]);
if (args.Length >= 3)
{
    var repository = Path.GetFullPath(args[2]);
    using var document = JsonDocument.Parse(File.ReadAllText(Path.Combine(repository, "website/site.json")));
    var theme = document.RootElement;
    string? Setting(string name) => theme.TryGetProperty(name, out var value) ? value.GetString() : null;
    var links = theme.GetProperty("links").EnumerateArray()
        .Select(link => new DocumentationSiteLink(link.GetProperty("label").GetString()!, link.GetProperty("url").GetString()!)).ToArray();
    apiOutput = Path.Combine(site, "docs/api");
    var websiteRoot = Path.Combine(repository, "website");
    var navigationType = typeof(DocumentationGenerator).Assembly.GetType("DocumentationTableOfContents")!;
    var loadNavigation = navigationType.GetMethod("Load", System.Reflection.BindingFlags.NonPublic | System.Reflection.BindingFlags.Static)!;
    Func<string, string, string> resolveArticle = (source, _) =>
        Path.ChangeExtension(Path.GetRelativePath(websiteRoot, source), ".html").Replace('\\', '/');
    var navigation = (IReadOnlyList<DocumentationNavigationItem>)loadNavigation.Invoke(null,
        [Path.Combine(websiteRoot, "toc.yml"), websiteRoot, resolveArticle])!;
    // Native namespace functions currently lack canonical XML documentation IDs.
    // Keep their reviewed fallback prose separate from CLI-carrier content IDs.
    var apiContent = Path.Combine(output, "api-content");
    Directory.CreateDirectory(apiContent);
    foreach (var directory in new[] { Path.Combine(repository, "website/api-content"),
        Path.Combine(repository, "docs/experiments/native-library-documentation-audit/api-content") })
        foreach (var file in Directory.EnumerateFiles(directory, "*.md", SearchOption.AllDirectories))
        {
            var destination = Path.Combine(apiContent, Path.GetRelativePath(directory, file));
            Directory.CreateDirectory(Path.GetDirectoryName(destination)!);
            File.Copy(file, destination, overwrite: true);
        }
    var sourceRepository = theme.TryGetProperty("sourceRepository", out var sourceSettings)
        ? sourceSettings.Deserialize<DocumentationSourceRepository>(new JsonSerializerOptions { PropertyNameCaseInsensitive = true })
        : null;
    if (sourceRepository is not null)
        sourceRepository = sourceRepository with { Root = Path.GetFullPath(sourceRepository.Root, websiteRoot) };
    if (args.Length == 4 && sourceRepository is not null)
    {
        if (!System.Text.RegularExpressions.Regex.IsMatch(args[3], "^[0-9a-f]{40}$"))
            throw new ArgumentException("Supply the full commit hash of the indexed source files.");
        sourceRepository = sourceRepository with { DeclarationRevision = args[3] };
        File.WriteAllText(Path.Combine(output, "source-repository.json"), JsonSerializer.Serialize(new
        {
            url = sourceRepository.Url, revision = sourceRepository.Revision, declarationRevision = args[3]
        }));
    }
    options = options with
    {
        ExtensionNamespaces = theme.GetProperty("extensionNamespaces").Deserialize<string[]>(),
        Links = links,
        Navigation = navigation,
        SiteRootDirectory = site,
        ProjectName = Setting("name"),
        Logo = Setting("logo"),
        Stylesheet = Setting("stylesheet"),
        Footer = Setting("footer"),
        Subtitle = Setting("subtitle"),
        Notice = "Development · Native API migration preview · Coverage validation in progress",
        ReleaseUrl = Setting("releaseUrl"),
        ReleaseLabel = Setting("releaseLabel"),
        Favicon = Setting("favicon"),
        NamespaceNavigation = Setting("namespaceNavigation") ?? "flat",
        SharedApiNavigation = true,
        ModuleTerminology = true,
        ApiContent = apiContent,
        SourceRepository = sourceRepository
    };
}
// Audit harness only: invoke the existing internal combined renderer in the host tool.
// No inspected library is loaded or executed through reflection.
typeof(DocumentationGenerator).GetMethod("ProcessAssemblies", System.Reflection.BindingFlags.NonPublic | System.Reflection.BindingFlags.Static)!
 .Invoke(null, [compilation, assemblies, apiOutput, options]);
var booleanPage = File.ReadAllText(Path.Combine(apiOutput, "System/Boolean/index.html"));
if (booleanPage.Contains("ConsoleFlush", StringComparison.Ordinal) ||
    booleanPage.Contains("ConsoleWriteBytes", StringComparison.Ordinal))
    throw new InvalidDataException("Internal console service extensions leaked into the Boolean reference.");
Console.WriteLine("PASS production native metadata rendering with selected explicit core contract");
