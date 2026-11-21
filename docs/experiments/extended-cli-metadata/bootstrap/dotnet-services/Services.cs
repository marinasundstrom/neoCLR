namespace System.Runtime.CompilerServices;

public static class RuntimeFailure
{
    [System.Diagnostics.CodeAnalysis.DoesNotReturn]
    public static void Terminate(string message)
    {
        Console.Error.WriteLine(message);
        Environment.Exit(1);
    }
}

/// <summary>Empty CLR value used for the source library's inhabited unit.</summary>
public readonly struct UnitValue { }
