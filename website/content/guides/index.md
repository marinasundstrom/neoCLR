---
toc: false
---

# Guides

[Install neoCLR and run a sample](/try/) to get started. With the development SDK, [create a two-file Shipping project and run it with `neo run`](/raven/#shipping-project). See the [TOML project format](/raven/toml-projects.html) for manifest options. Next, [create your own Raven application and reference libraries](/raven/project-references.html). To share code between apps, [build a Raven library](/raven/build-a-library.html).

<a id="cases-apis-in-context"></a>

## Build an application

Start with [a one-route Neo Web application](/features/neo-web/), [a PostgreSQL query](/features/sql/) or [reading a file](/features/files/). The **Cases** section shows how those APIs fit into a larger program, such as the [Neo Web reference application](/cases/neo-web/).

<a id="language-and-everyday-code"></a>

## Work with data

**Everyday code** covers the types and operations used throughout the samples. Start with [collections and queries](/features/collections/) to transform data or [Optional and Result](/features/outcomes/) to handle absence and failure.

## Follow a walkthrough

| What do you want to find out? | Walkthrough |
| --- | --- |
| Can I read the same stream twice? | [Write a file, rewind and read again](/docs/storage-poc.html) |
| Where does a file name point? | [Compare disk and memory storage](/walkthroughs/storage-providers.html) |
| Can a cancelled operation still write to my buffer? | [Follow a pending read](/walkthroughs/pending-reads.html) |
| Can distinct objects be equal? | [Compare two keys](/walkthroughs/object-equality.html) |
| Which call stopped my program? | [Read a terminal fault trace](/walkthroughs/terminal-faults.html) |

## Understand the platform

Start **Platform foundations** with [Architecture](/architecture/) to follow a program from source to execution. Continue with [Modules](/features/modules/) to organize source code or [Metadata and compiled libraries](/metadata/) to inspect what the compiler wrote. **Runtime and tools** shows how to work with them, from [inspecting types](/features/introspection/) to [measuring performance](/benchmarks/).

## Go deeper when you need to

Browse [API contracts](/guides/api-contracts.html) by subject when behavior matters across calls, such as [buffer ownership during stream I/O](/docs/streams.html). Use the [API browser](/docs/) to look up a particular type or member.
