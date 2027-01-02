using System;
using System.Collections.Generic;
using System.IO;
using System.Linq;
using System.Xml.Linq;
using Raven.CodeAnalysis;

namespace Raven.LanguageServer;

internal sealed partial class WorkspaceManager
{
    private readonly Dictionary<ProjectId, string> _testProjects = new();

    partial void FindSdkCompanionProject(Project owner, string documentPath, ref string? companion, ref string? sourceReference)
    {
        if (owner.CompilationOptions?.MetadataImportOptions is null ||
            Path.GetFileName(owner.FilePath) != "raven.toml")
            return;

        var root = Path.GetDirectoryName(owner.FilePath!)!;
        var test = Path.Combine(root, "test");
        if (!IsWithinRoot(documentPath, test) || !Directory.Exists(Path.Combine(root, "src")) ||
            Directory.EnumerateFiles(test, "*.rvnproj").Any() ||
            Path.GetRelativePath(test, documentPath).Split(Path.DirectorySeparatorChar)
                .Any(part => part is "bin" or "obj" or "artifacts"))
            return;

        var sdk = Environment.GetEnvironmentVariable("NeoClrBundleRoot");
        if (sdk is null)
            return;
        var template = Path.Combine(sdk, "sdk", "frameworks", "test-project");
        if (!Directory.Exists(template))
            return;

        if (!_testProjects.TryGetValue(owner.Id, out var project))
        {
            var scratch = Directory.CreateTempSubdirectory("neo-editor-test-");
            AppDomain.CurrentDomain.ProcessExit += (_, _) =>
            {
                try { scratch.Delete(recursive: true); }
                catch (IOException) { }
                catch (UnauthorizedAccessException) { }
            };
            var app = scratch.CreateSubdirectory("app");
            project = Path.Combine(scratch.FullName, "Suite.rvnproj");
            File.Copy(Path.Combine(template, "Suite.rvnproj"), project);
            File.Copy(Path.Combine(template, "app", "App.rvnproj"), Path.Combine(app.FullName, "App.rvnproj"));
            new XElement("Project", new XElement("PropertyGroup", new XElement("SuiteRoot", root)))
                .Save(Path.Combine(scratch.FullName, "Inputs.props"));
            _testProjects.Add(owner.Id, project);
        }
        companion = project;
        sourceReference = Path.Combine(Path.GetDirectoryName(project)!, "app", "App.rvnproj");
    }
}
