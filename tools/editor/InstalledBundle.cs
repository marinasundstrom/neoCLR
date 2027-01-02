using System;
using System.IO;
using System.Runtime.CompilerServices;

namespace NeoCLR.Editor;

internal static class InstalledBundle
{
    // VS Code launches an isolated copy of the server DLL. Discover the SDK
    // the same way a shell locates neo, before MSBuild snapshots its environment.
    [ModuleInitializer]
    internal static void ConfigureProjectEnvironment()
    {
        if (!string.IsNullOrEmpty(Environment.GetEnvironmentVariable("NeoClrBundleRoot")))
            return;

        var executable = OperatingSystem.IsWindows() ? "neo.exe" : "neo";
        foreach (var entry in (Environment.GetEnvironmentVariable("PATH") ?? "").Split(Path.PathSeparator))
        {
            var directory = entry.Trim('"');
            if (!Path.IsPathFullyQualified(directory))
                continue;
            var host = new FileInfo(Path.Combine(directory, executable));
            if (!host.Exists)
                continue;
            var target = host.ResolveLinkTarget(returnFinalTarget: true);
            var root = Directory.GetParent(target?.FullName ?? host.FullName)?.Parent;
            if (root != null && File.Exists(Path.Combine(root.FullName, "lib", "NeoCLR.ClassLibrary.props")))
            {
                Environment.SetEnvironmentVariable("NeoClrBundleRoot", root.FullName);
                return;
            }
        }
    }
}
