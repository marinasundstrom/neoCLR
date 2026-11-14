// Small, stable CLI input; do not use the growing test harness as a metadata fixture.

public struct ValueOverrideFixture
{
    public override string ToString() => "value override";
}
public class ReferenceOverrideFixture
{
    public override string ToString() => "reference override";
}

namespace System.Runtime.CompilerServices
{
    [AttributeUsage(AttributeTargets.Class)]
    public sealed class TopLevelAttribute : Attribute { }
}
namespace Example
{
    [System.Runtime.CompilerServices.TopLevel]
    public static class ArbitraryContainer { public static int Echo(int value) => value; }
    public static class UnmarkedContainer { public static int Echo(int value) => value; }
}

public enum LocalTargets { Method = 64 }
public sealed class EnumPayloadAttribute : Attribute
{
    public EnumPayloadAttribute(LocalTargets targets) { }
}

[AttributeUsage(AttributeTargets.Method | AttributeTargets.Class, AllowMultiple = true, Inherited = false)]
public sealed class UsageContractAttribute : Attribute { }
