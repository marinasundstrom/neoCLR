using System;
using System.IO;
using System.Runtime.CompilerServices;

namespace NeoCLR.Editor;

internal static class InstalledBundle
{
    // Match neo's process-level selection before MSBuild snapshots its environment.
    // The --sdk switch applies only to the CLI invocation that received it.
    [ModuleInitializer]
    internal static void ConfigureProjectEnvironment()
    {
        try
        {
            var root = Environment.GetEnvironmentVariable("NeoClrBundleRoot")
                ?? ReadSelectedRoot()
                ?? FindAdjacentRoot();
            if (root == null)
                return;

            var host = OperatingSystem.IsWindows() ? "neoclr.exe" : "neoclr";
            if (root.Length == 0 || !File.Exists(Path.Combine(root, "bin", host)))
                throw new IOException($"Missing neoCLR host in '{root}/bin'.");

            Environment.SetEnvironmentVariable("NeoClrBundleRoot", Path.GetFullPath(root));
        }
        catch (Exception error) when (error is IOException or UnauthorizedAccessException or ArgumentException)
        {
            // Keep the language server available for ordinary Raven projects.
            Environment.SetEnvironmentVariable("NeoClrBundleRoot", null);
            Console.Error.WriteLine($"Cannot select neoCLR SDK: {error.Message}");
        }
    }

    private static string? ReadSelectedRoot()
    {
        var config = Environment.GetEnvironmentVariable("NEO_CLI_HOME");
        if (config == null)
        {
            var home = Environment.GetEnvironmentVariable(OperatingSystem.IsWindows() ? "USERPROFILE" : "HOME");
            if (home == null)
                return null;
            config = Path.Combine(home, ".neo");
        }

        try
        {
            return File.ReadAllText(Path.Combine(config, "sdk-root"));
        }
        catch (FileNotFoundException) { return null; }
        catch (DirectoryNotFoundException) { return null; }
    }

    private static string? FindAdjacentRoot()
    {
        var executable = OperatingSystem.IsWindows() ? "neo.exe" : "neo";
        foreach (var entry in (Environment.GetEnvironmentVariable("PATH") ?? "").Split(Path.PathSeparator))
        {
            var directory = entry.Trim('"');
            if (!Path.IsPathFullyQualified(directory))
                continue;
            var cli = new FileInfo(Path.Combine(directory, executable));
            if (!cli.Exists)
                continue;
            if (!OperatingSystem.IsWindows() && (File.GetUnixFileMode(cli.FullName) &
                (UnixFileMode.UserExecute | UnixFileMode.GroupExecute | UnixFileMode.OtherExecute)) == 0)
                continue;
            var resolved = cli.ResolveLinkTarget(returnFinalTarget: true);
            return Directory.GetParent(resolved?.FullName ?? cli.FullName)?.Parent?.FullName;
        }
        return null;
    }
}
