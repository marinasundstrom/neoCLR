namespace System;

// Executable .NET acceptance adapter for the generic neoCLR array factory.
public static class Array<T>
{
    public static T[] Create(int length) => new T[length];
}
