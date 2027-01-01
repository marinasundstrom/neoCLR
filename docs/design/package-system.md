# neoCLR package system

**Direction recorded 2027-01-01.** neoCLR owns package distribution and resolution. Raven is one consumer. Today the development SDK can build Shipping from `raven.toml` or `.rvnproj` and check its exact Neo.Web dependency against the installed SDK catalog. The archive, version ranges, restore commands and registry described here are proposed. [Current SDK resolution](../raven-msbuild.md#development-workspace-manifests) · [Shipping manifest](../../samples/shipping-manifest/raven.toml)

## Identity and ownership

| Concept | Responsibility |
| --- | --- |
| Module | Logical declaration scope, symbol resolution and public API. Source imports modules. |
| Assembly | Physical compilation output containing metadata and executable code. Compilers reference assemblies and neoCLR loads and links them. |
| Package | Independently named, versioned distribution containing assets and dependency declarations. |
| Registry | Discovery, publishing and retrieval by package identity. A registry can also index exported modules. |
| Project | Source inputs, build configuration and dependency declarations used to produce outputs. |

For example, the hypothetical package `Neo.Web@1.2.0` could distribute both `System.Web.dll` and `System.Web.Hosting.dll`. The first could define the modules `System.Web`, `System.Web.Html` and `System.Web.Routing`. Moving a module to another assembly could preserve its source import while changing binary compatibility. A metapackage can declare dependencies and ship zero assemblies.

The proposed initial rule gives each exact public module name one defining assembly in a resolved application. Different packages can contribute sibling or descendant modules. A collision diagnostic should name the module, both assemblies and their supplying packages. This rule governs package composition. Native metadata retains its existing assembly and module identities. [Declaration modules](../declaration-modules.md)

## Project input and published artifact

Keep the existing `raven.toml` filename, `[project]` table and `type = "executable"` or `"library"`. A proposed distributable library could declare the following inputs. The package ID defaults to the project name and can be overridden.

```toml
[project]
name = "PaymentsCore"
type = "library"
target = "neoclr"
version = "1.0.0"

[package]
id = "Acme.Payments"
description = "Payment processing abstractions"
license = "MIT"
repository = "https://github.com/acme/payments"

[dependencies]
"Neo.Http" = "^1.0.0"
```

The proposed `.neopkg` format is a ZIP archive. Packing generates `package.toml` from project configuration and actual outputs. For example, `Neo.Web.1.2.0.neopkg` could contain this manifest:

```toml
[package]
id = "Neo.Web"
version = "1.2.0"

[dependencies]
"Neo.Http" = "^1.0.0"

[[assemblies]]
path = "assemblies/System.Web.dll"
modules = ["System.Web", "System.Web.Html", "System.Web.Routing"]

[[assemblies]]
path = "assemblies/System.Web.Hosting.dll"
modules = ["System.Web.Hosting"]
```

The packer reads publicly importable modules from assembly metadata to generate the index. Internal modules stay out of registry results and editor suggestions. The archive can also carry `native/<rid>/` assets, resources, debug symbols, documentation and license files. Optional reference assemblies serve compilation. Portable managed assemblies serve the interpreter, JIT and application-level AOT compiler. AOT publishing can then analyze reachability across the resolved application graph.

## Restore and build

1. TOML and MSBuild providers translate declared dependencies into the same inputs for the neoCLR package manager. A future project DSL or another language can use that interface.
2. Restore resolves direct and transitive constraints to one version per package ID per application. On conflict, report the dependency paths introducing incompatible constraints.
3. Record exact versions, dependency edges, source identities and content hashes in `neo.lock`. Published package versions and verified cache entries are immutable. A locked build can run offline against that cache and should identify a missing asset or hash mismatch.
4. Hand compile-time assembly references to the compiler and selected runtime assemblies, native assets and resources to the runtime or publisher. Network retrieval and version selection belong to restore.

### Local-first dependency lookup

For each direct or transitive dependency, restore tries these sources in order:

1. **Installed framework directory.** Look up the package ID and version supplied by the selected framework distribution in its catalog. Use the catalog to locate the assemblies even when their filenames differ from the package ID.
2. **Local package caches.** If the framework cannot satisfy the dependency, look for a compatible, verified copy in the available caches.
3. **Configured feeds.** If neither local source can satisfy the dependency, retrieve it from a configured feed, verify the content, and cache it for subsequent restores. A feed can be a local directory for the first milestone or a remote registry later.

A candidate must satisfy the application's combined version constraints. For a locked restore it must also match the locked version, source identity and content hash. The cache location is separate from the recorded origin. For example, if Shipping requests a version of Neo.Web missing from the framework but present in a cache, restore uses the cached copy without contacting a feed. In offline mode, report any dependency that cannot be satisfied locally.

Treat compiler extensions as explicitly selected host-executed assets with separate activation from runtime dependencies. The extension isolation mechanism and the manifest fields for minimum runtime version and required capabilities remain open design questions.

## CLI and discovery

| Operation | Intended experience |
| --- | --- |
| Project authoring | `neo new`, `neo add` and `neo remove` create projects and edit explicit dependency declarations. |
| Dependency graph | `neo restore` resolves and retrieves packages, `neo update` updates locked selections, and `neo tree` explains the graph. |
| Application | Keep `neo build`, `neo run` and the existing `neo publish -r <RID>` application publishing command. |
| Distribution | `neo pack` creates an archive. Reserve `neo package push` for uploading it. |
| Discovery | `neo search System.Web.Html` can return matching modules, package IDs and versions. |

An editor could offer to add a package when an import is unresolved. The developer chooses a package and source and records the dependency explicitly. An import alone never initiates a download. [Current CLI design](neo-cli.md)

## Delivery and first acceptance test

Start with local directory sources and archive creation. Add transitive semantic-version resolution, locking and caching, then connect resolved assets to both project readers. Static HTTP and private registries, authenticated publishing, module search and language-server suggestions can follow the local workflow.

The first end-to-end milestone should exercise independent identities:

1. Pack `Acme.Payments@1.0.0` with two assemblies named differently from the package. Put two public modules in one assembly and a third in the other. Give the package a transitive dependency available from the same directory source.
2. Have Shipping declare only the direct package dependency, import an exported module and use its API. Restore, inspect both entries in the lock file, build and run.
3. Repeat with an equivalent `.rvnproj`. Compare resolved assets and observable output.
4. Exercise each lookup tier with an instrumented directory feed. Check that a framework hit makes zero feed requests, a cache hit works when the framework version is incompatible, and a local miss fetches the dependency and populates the cache. Take the feed offline and repeat the locked restore and build. In a separate case, add an assembly claiming an existing public module and check that the diagnostic identifies both owners.

This milestone qualifies a local package workflow independently of the hosted registry. The [platform roadmap](../platform-roadmap.md) governs scheduling.
