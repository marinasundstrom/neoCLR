---
uid: P:Neo.Web.WebApplicationBuilder.EnvironmentName
---
## Selected host environment

The explicit builder argument wins, followed by DOTNET_ENVIRONMENT,
ASPNETCORE_ENVIRONMENT and Production. See the [hosting contract](/docs/neo-web.html#default-application-settings-development-2026-11-13)
and [declaration source](https://github.com/marinasundstrom/neoCLR/blob/main/extensions/Neo.Web/src/Neo.Web/Neo/Web/WebApplicationBuilder.rvn#L19).
