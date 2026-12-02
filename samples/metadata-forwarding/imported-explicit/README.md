# Imported explicit interface dispatch

Provider declares Reader<T> and Derived<T>. Consumer implements Reader<int>.Read
explicitly through its inherited Derived<int> contract and returns 42 through Reader<int>.
Run the qualification script in docs/validation/cli-imported-explicit-20261202 from
the repository root. Native, extended CLI and ordinary .NET share the source.
