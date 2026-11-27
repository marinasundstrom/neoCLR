# Constructed structural constraints

Local.rvn uses Root & Contract<int>. Provider.rvn exports union/intersection bounds
containing First<int>; Consumer.rvn calls them and Forward.rvn forwards a generic
argument with the same bounds. All three executables return 42 in both engines.
Local.rvn also returns 42 on .NET.

[Projects, validation and invalid caller](../../../docs/validation/cli-constructed-structural-20261127/README.md).
