---
uid: T:Neo.Configuration.EnvironmentVariablesExtensions
---
## Process environment registration

`ConfigurationBuilder.AddEnvironmentVariables(prefix: string? = null)` appends
an environment source and returns the builder. Null and empty prefixes include all
variables; Build and Reload read them. Register after JSON to override file settings.

[Declaration source](https://github.com/marinasundstrom/neoCLR/blob/main/extensions/Neo.Configuration/src/Neo.Configuration.EnvironmentVariables/Neo/Configuration/EnvironmentVariablesExtensions.rvn#L6) · [Complete contract](/docs/configuration.html#environment-variables).

The current renderer does not attach a declaration link to this native extension
container; the explicit link above preserves navigation to its actual source.
