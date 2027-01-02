# Website structure and feature maintenance

Use the following checklist when writing or reviewing a platform article. The
later sections record site structure, maintenance procedures and earlier decisions.

The shared header offers Get started, Guides, API reference and Blog. The brand links home. Place Raven at the start of Guides and keep About neoCLR and Project direction in the shared footer.

## Blog and homepage announcements

Use the blog for dated announcements and accounts of how the project develops. Give each post a concrete subject, explain why it matters and link to the guide readers can use today. Keep evolving instructions in that guide. The homepage introduces the platform and features the latest post; the blog archive keeps earlier announcements discoverable. [How to publish a post](../../website/README.md#publishing-a-blog-post)

## Compiler terminology

Call the Raven build artifact a **managed assembly**, its instructions **neoIL** and its type and member descriptions **neoCLR metadata**. Use **neoIL emitter** for the compiler component that writes those instructions. Use **machine code** for processor instructions. Qualify the producer when it matters: **JIT-compiled machine code** during execution or **native executable** for an ahead-of-time publish artifact. A historical option or identifier containing `Native` may refer to the neoCLR metadata format; keep its spelling in commands and explain its meaning in prose.

## Editing a platform page

Start an API contract with a question an application author can answer by
running code. Show inputs, outputs, ownership, failure cases and limits the
caller can observe. Keep binary layouts, compiler decisions, validation logs
and proposed changes in repository documents. Reserve comparisons with other
platforms for pages whose purpose is comparison.

For a feature page, keep setup, output, failure behavior, ownership and
target limits that change a caller’s choices. Put the evidence for those
limits in [technical sources for the feature guides](feature-guide-sources.md).
For example, explain how to choose a native profile in the guide and keep
the method counts used to tune the compiler in the reachability study.

Place the article using the [Guides navigation model](#guides-navigation-2026-10-09) before choosing examples or adding sidebar links.

Choose one reader question and give the page a clear job. Let that job determine
the structure. In an overview, readers should be able to skip to the feature
they need after the opening example. In a tutorial, each step can depend on the
previous one, so keep prerequisites, actions and expected results in order.
A reference entry should be useful to someone landing directly on a member.

| Page | What the reader should find first |
| --- | --- |
| Feature overview | What the feature does, one representative example and its visible result. For a framework, show the smallest complete program. For slicing, one expression and its result can be enough. The ASP.NET Core overview introduces a single route before parameter binding. [ASP.NET Core APIs](https://learn.microsoft.com/en-us/aspnet/core/fundamentals/apis) |
| Tutorial | A goal, the prerequisites to try it, and the first runnable step. Run the example and show its output before explaining the parts, as in the Rust book. [Hello, World!](https://doc.rust-lang.org/book/ch01-02-hello-world.html) |
| API reference | The signature, what callers supply and what they receive. Group cases and methods for lookup and put examples beside the operation they illustrate. [Rust Option reference](https://doc.rust-lang.org/std/option/enum.Option.html) |

For a **Build applications** guide, introduce the feature and what someone would
use it for in a few sentences. Then show a small, complete application with its
imports, entry point and expected output. Give the app its own heading when that
helps navigation. Use later sections to explain a choice the app makes or show
how it changes when the reader needs another capability.

Use display names such as **Neo Web framework**, **Neo Units** and **Neo Humanizer** in titles, navigation and prose about the library. Use exact module names such as `Neo.Web`, `Neo.Units` and `Neo.Humanizer` when identifying a module, writing an import or linking to its API reference.

Use **Native compilation** in navigation and headings, and **native compilation** in prose, for publishing a platform executable. Explain what the reader can build and run. When comparing execution modes, “ahead of time” clarifies when compilation happens. Keep literal command names, flags and diagnostic output exact.

### A worked example

The [Neo Web framework overview](../../website/content/features/neo-web/index.md) starts
with one route. A reader can see how `/hello/Ada` becomes `Hello, Ada!` before
meeting middleware or dependency injection. Link to the larger runnable sample
when the reader is ready to change something. If the behavior is invisible,
show the observation that proves it: the cache example uses the handler execution
count because cached and uncached responses have the same body.

When judging how much detail to keep, compare a page with documentation for
the same task. Microsoft Learn introduces one endpoint, adds route parameters,
then links to a quick reference. That is a useful scale for our Neo Web framework
overview. [ASP.NET Core APIs](https://learn.microsoft.com/en-us/aspnet/core/fundamentals/apis)

The Rust book explains HTTP framing when the reader has to write a response
to a socket. In our greeting app the framework writes it, so the reader only
needs the request and its visible result. Go’s wiki tutorial assumes basic HTTP
knowledge and keeps using the same page model as it adds capabilities. Our
guides can likewise assume programming experience and reuse a familiar example.
[Rust web server](https://doc.rust-lang.org/book/ch21-01-single-threaded.html) ·
[Go web applications](https://go.dev/doc/articles/wiki/)

### Patterns from neoCLR guides

- **Change one input.** Configuration runs the same program twice. Setting one
  environment variable changes the greeting from `Ada` to `Grace`, so the reader
  can see which source wins. [Configuration](../../website/content/features/configuration/index.md#override-a-json-setting-with-an-environment-variable)
- **Compare views of the same value.** Strings uses one combining-accent letter
  to explain why one character occupies three UTF-8 bytes. Interfaces uses one
  array list to show why a reader and an editor can take different parameter
  types. [Strings](../../website/content/features/strings/index.md#count-and-iterate-characters) ·
  [Interfaces](../../website/content/features/interfaces/index.md)
- **Trace a choice to its result.** Localization shows the requested key, the
  catalogue that supplied it and the displayed text side by side. Use a table
  when the reader needs to compare outcomes across cases.
  [Localization](../../website/content/features/localization/index.md#follow-a-resource-key-through-fallback)

### Keep the article focused

Introduce a tool or file when the reader first needs it. In a first-app guide,
give the command to run and the output to expect. When a library needs a
dependency, show the manifest entry that makes that example work. Link to the
CLI guide for SDK selection and updates, and to the manifest guide for field
definitions and project-selection rules. A reader should be able to finish the
task before following either link.

- Give each example one point. Use tested source, identify the input, and show
  the output or state change. Keep setup that the reader needs beside the example.
- Assume familiarity with programming. Explain a platform-specific term at its
  first consequential use. For example, show which part of a URL becomes a
  handler argument before using the term “route capture.” Explain prerequisites
  that affect the outcome, even when the code itself is short.
- Keep the names a reader needs to understand or change the example. Move
  member inventories and implementation details to the reference.
- Link a type or member where following the link would answer a likely question.
  One link at its introduction usually suffices. Use RavenDoc `xref:` for indexed
  symbols, or a generated API page for native symbols supplied by the overlay.
  Put links in prose and keep code copyable.
- State a limitation beside the operation it affects. Put shared preview
  availability in one note or badge.
- Write website updates in the format of the destination page. For example,
  show the request and the translated response in a feature overview. Record
  the interpreter and JIT checks in repository development notes. Use the
  [changelog](../../CHANGELOG.md) for change history and the
  [development timeline](../development-timeline.md) for design discussions.

### Article review checklist

1. Can a reader tell what this page helps them do or decide from the opening?
2. Can they try the example and recognize success? Check changed commands,
   output and links against the sample.
3. Can a paragraph, heading, repeated link or caveat be removed without losing
   a decision, a needed instruction or a useful qualification?
4. When moving detail, preserve existing bookmarks and leave a path to the
   tutorial, sample or reference that now covers it.
5. Does each addition belong in this page's overview, tutorial or reference
   format? Move implementation progress, test reports and integration notes
   to contributor documentation. Keep instructions a reader needs to run the example.

## Editorial direction — 2026-09-23

Present neoCLR as an **experimental application platform**: application APIs, runtime,
language integration and development tools together. Keep “Experimental” visible
beside the header name; “preview” describes individual releases.
Use a technical, approachable tone. Explain the current implementation, useful
features, limits and the intended direction. Use the comparison page for .NET differences. Prefer
subject headings and concrete behavior over slogans, sales copy or unqualified
claims of improvement. Separate published releases, development experiments and
unimplemented proposals. Derive sequencing from the authoritative platform roadmap.

General information must be available on the website. Link between site pages for
background, feature explanations, roadmap summaries and setup. Reserve GitHub docs
for optional depth: exact contracts, research, implementation evidence and historical
records. Readers should not need those links to understand the project or a feature.
GitHub source, issues and pull requests remain appropriate participation destinations.

Make participation accessible to a potential community: questions, sample reports,
documentation, tests, design comparisons and code all count. Keep the design open to
criticism without inventing an established contributor community, governance process
or commitment to proposed APIs. The overview page explains background and goals;
the homepage provides current status and feature entry points.

Author clarification, 2026-10-14: website and release documentation should retain
limits and disclaimers that affect platform selection or practical usage. Avoid
attaching caveats to every implementation detail. Keep implementation restrictions,
qualification history and detailed evidence in the repository's technical docs,
linked where useful rather than repeated throughout the site.

## Current-state presentation — 2026-09-27

At the author's direction, feature pages describe current behavior, useful examples
and limits. Remove superseded experiments, development chronology and routine preview
migration notes. Keep only a breaking-change note that is necessary to use an
available artifact; preview churn does not need a page-by-page history. Brief possible
directions are welcome, clearly distinguished from implementation. Setup/download
pages retain accurate package availability. Preserve changelog, published release
notes and development history outside the feature narrative.

Author clarification, 2026-10-09: apply the same style to API guides and reference
prose. Lead with purpose and current usage; keep limits beside the relevant contract.
Do not retain obsolete “Preview 11” labels or turn reference sections into a sequence
of implementation updates. Keep meaningful benchmark/research dates and explicit
experiment status. Preserve incoming anchors when replacing historical headings.

## Installation and language navigation — author direction, 2026-10-07

Give installation one short path: prerequisites, download, install the editor extension,
open a sample and run it. Put optional verification and troubleshooting after those steps;
keep source-build qualification and bootstrap internals in linked maintainer docs.
Keep Raven in the main navigation. Its page links directly to the Raven language website
and playground, explaining that the playground is for the language rather than neoCLR's
runtime libraries. The site's experimental identity supplies general context; repeat only
concrete limitations or availability differences that affect the reader's next action.

## Case-based samples — author direction, 2026-09-27

This is a general website convention, especially for feature pages: explain a
feature or API through a small realistic case and show its essential code directly
on the feature page. A reader should be able to recognize what the feature does
and how to use it from that example. Link to a dedicated case page for the complete
project or additional context; a link alone does not replace the on-page example.
Apply this when developing and reviewing feature pages, without inflating a simple
sample into a large application.

Keep the sample’s main scenario visible from its entry point. Keep closely related
steps together so a reader can trace an input to its result in one pass. A single
file works well for a small example. When setup or presentation starts to obscure
the feature, move it into a file named for its role. For example, the shipping
sample keeps form validation and the rate lookup together and puts HTML rendering
in `QuoteViews.rvn`. When several files matter, use the README to show where to
start and where to find the supporting code.

Present samples as coherent application cases, especially paired HTTP clients and
servers. For Web, introduce a general HttpClient sample and its capabilities first;
then show a server followed by the client that connects to it (author clarification
on the same date). Lead with the use case and exchange, then show shared models/payloads,
server behavior, client calls, expected responses and failure behavior. Include
complete downloadable projects and on-site run instructions tied to the matching
release or development toolchain. Extract displayed code from tested sources.
Individual API snippets can support the walkthrough but should not substitute for
it. Give a selected use case a dedicated `website/content/cases/<case>/index.md`
page, a descriptive “Case:” title and navigation from its feature guide and the
cases list. The author emphasizes that these can stay small: a real or realistic
purpose and understandable context matter more than size or tutorial depth. Do not
expand a sample into a large application merely to justify calling it a case.
Evolve the report case into the selected Web API story as nested JSON and
WebApplication become implemented; do not show planned endpoints as runnable code.

## Website and repository audiences — author direction, 2026-10-09

The website helps visitors understand, evaluate and use neoCLR. The homepage must
explain the product immediately: runtime, class library, Raven and tools, with a clear
path to installation and examples. Use the tone of a software project page. Avoid
manifestos, repeated methodological qualifications and claims of superiority.

Repository documentation serves contributors and implementers: exact contracts,
design alternatives, compiler/backend boundaries, validation commands, artifact
revisions and development history. Website content must not echo that documentation
in the same detail or structure. Explain the user-facing model on site and link to
GitHub for optional implementation depth. Keep public API usage contracts in the
on-site API reference; this audience split does not remove API documentation duties.

Maintain current explanations instead of appending progress reports. Remove resolved
limitations and stale checkpoints from feature narratives. Preserve their evidence in
repository records and Git history. Keep exact availability in setup/download pages,
with local exceptions only where needed to use a particular API or versioned sample.

A feature guide normally needs a purpose, a tested example, important behavior,
current limitations and links to reference material. Length follows the reader's
need, not a fixed word quota. Dedicated benchmark reports keep measurements alongside
methodology and caveats; feature introductions link to them without retelling the
optimization history. Preserve useful public anchors when reorganizing pages.

## Information structure

| Location | Purpose | Required distinction |
| --- | --- | --- |
| `website/content/comparison/index.md` | Maintained neoCLR/.NET comparison with primary sources and practical tradeoffs | Runtime versus language/library policy; development versus published availability |
| `website/content/about/index.md` | Project background, goals, relationship to .NET, current scope and participation | Intent versus implemented capability |
| `website/content/index.html` | Product overview, release/download status and entry points | Published capabilities versus development-only examples |
| `website/content/features/<name>/index.md` | What currently works, a useful example where appropriate, limits and feedback | Implemented behavior versus “Where we’re heading” |
| `website/content/cases/<case>/index.md` | Small realistic use cases, tested code, run instructions and observable results | Working case versus future extensions; link to the general feature/API guide |
| `website/content/try/index.md` | Reader-facing installation, .rvnproj workflow, expected output and troubleshooting | Published bundle instructions versus development-only API availability |
| `website/content/raven/index.md` | Introduce the Raven language, examples and the .NET/neoCLR target distinction | Language capabilities versus target-specific library support |
| `api-docs/namespaces.md` → `/docs/namespaces.html` | Current namespace contents and links to reference pages and guides; extend as APIs land | Implemented namespaces versus proposals; overview versus member coverage |
| `website/content/proposals/index.md` | Brief summaries of ideas across the platform, linked to original proposals and maintained design records | Proposals are not promises or a release checklist |
| `docs/` and release notes | Detailed contracts, research, verification and historical release behavior | Preserve published release notes; record corrections under Unreleased |

Use the [guide menu](../../website/guides-toc.yml) for the current list of
feature pages. Keep the scope proportional to the reader’s task. For example,
the [array guide](../../website/content/features/arrays/index.md) follows
changes to a single collection. The [web guide](../../website/content/features/neo-web/index.md)
uses a short task list to let readers choose a path through a larger example.

Keep open questions and possible directions in the proposals overview and
the linked repository design record. Put platform comparisons on the
comparison page. In a guide, mention a planned change only when it affects
a decision the reader needs to make now. Label it as a proposal.

## With each feature change

1. Review the homepage, relevant feature page and proposals overview alongside the
   implementation. Update affected descriptions, status and limits
   in the feature's documentation slice. A new page is optional; an accurate update
   to an existing page may be enough.
2. When a proposal becomes executable, update its status and link to the current
   implementation. Keep unresolved parts labeled as proposals. Preserve the original
   supplied proposal texts and explain subsequent decisions in maintained notes.
3. Source displayed code from executable samples through `scripts/build-website.py`.
   Verify changed samples with their matching toolchain and expected-output checks.
   Do not duplicate an untested version in Markdown or HTML content. Small implementation notes need not
   reproduce every test case or every API member.
4. Run the RavenDoc publisher tests, full page build and link checks documented in
   [the website README](../../website/README.md). Inspect rendered changed pages;
   check desktop and narrow layouts when changing layout or CSS.
5. Include the website status in release review. Confirm downloads, instructions,
   examples and claims match the released product. If the public site also shows
   development work, label it explicitly and keep it separate from the download.

## Publication is a separate action

Relevant pushes and pull requests build and validate the website. They **do not
publish it**. The `Project website` workflow deploys only when manually dispatched
on `main`. Its deploy job alone has Pages/OIDC write permissions. Build runs from
pushes cannot cancel an in-progress manual deployment through its concurrency group.

Before publishing, review the selected revision and its release-status text. In
GitHub Actions, open **Project website → Run workflow**, select **main**, and run it.
Check the build and deployment result and inspect the public page. A successful
local build or push is not publication; record the deployment revision when it occurs.
No deployment is triggered by this documentation change.

## How the structure evolved

The author's initial direction was in-depth feature guides for the next preview.
The Introspection walkthrough was implemented first. The author then clarified that
minimal working APIs and short current-state pages are enough, with design left open
for input. They requested a proposals overview, feature-specific future directions,
a durable record of this structure and a website review with feature/release work.
The workflow now separates continuous validation from manual publication.
See [the development conversation record](../development-timeline.md).

Homepage feature boxes link to their corresponding feature page as the primary
next step. Repository samples and technical contracts belong as supporting links
on the feature page, rather than replacing that explanation.

Keep user-facing explanations and setup instructions on the website. Repository
links are optional implementation/research references, never a required step to
understand a feature or try a published bundle. Prefer .rvnproj as the evaluator
entry point. Host complete sample downloads on the site. Update prerequisites,
package names, build/run commands and expected output with each release; do not
present local developer installations as public downloads.

When describing prerequisites, distinguish runtime execution from development tools:
neoCLR and its guest programs do not require .NET. Raven compilation, MSBuild, the
import bridge and Raven Language Server use .NET; the VS Code extension connects
to that server. Do not imply the extension itself is a .NET application.

## Natural Raven examples

Website samples should show idiomatic Raven as developers would write it, following
[the code conventions](../raven-conventions.md#lambda-signatures). Avoid redundant
type annotations and explanatory syntax when the operation and surrounding code
already make the meaning clear. Keep annotations that current compilation requires
or that clarify an otherwise unclear contract, and compile the exact displayed
example. Do not add annotations merely to teach or over-explain the language.


## RavenDoc site and landing page — 2026-09-24

The author selected one RavenDoc site, replacing the bespoke website renderer and
separate DocFX reference. Adapt content to the documentation structure rather than
mechanically carrying over the old landing page. Feature/API guides remain separate
pages alongside generated namespace, type and member reference. The documentation
entry point links both, and guides link their corresponding reference.

The homepage is an HTML body fragment with a hero on its own background and feature
boxes beneath. It has no enclosing article panel or “On this page” outline. Raven
and CloudShell's landing pages supplied layout inspiration; neoCLR uses a restrained
slate/blue palette.

RavenDoc accepts Markdown and HTML body fragments with optional scalar front matter:
`title`, `layout: docs|landing`, and `toc: true|false`. Use the shared header
and footer; the landing page is not a second website. Long guides
and generated reference retain the outline when useful. Site settings live in
`website/site.json`; presentation lives in `website/custom.css`.

The portable RavenDoc archive, immutable source revision, checksum and upstream
source revision are maintained in `tools/ravendoc`. Follow its README to
update the build, then verify the whole site before publication. CI validates the
same repository-contained build without a sibling Raven checkout or DocFX restore.


Author direction, 2026-09-24: Networking and Web each deserve their own feature
page and homepage box once the corresponding POC is working. Networking starts
with the hostname/TCP echo client; Web remains gated on an executable HTTP POC.
Keep protocol-level Web information separate from transport and hostname contracts.

## Maintaining the .NET comparison

Review `website/content/comparison/index.md` when a change affects a compared
contract, compatibility boundary, implementation limit or release availability.
Update the relevant row and review date after checking evidence. Link to the
feature page that owns details; avoid duplicating a full capability inventory.
Keep primary .NET references, costs and benefits, and development labels current.
About and Guides link to this canonical comparison instead of maintaining copies.

## Guides navigation (2026-10-09)

Group API reference pages by ownership. **Standard library** covers the built-in types and `System.*` modules, **Neo framework** covers `Neo.*` application services, **Macros** covers compiler-hosted syntax, and **Other libraries** includes testing, benchmarking and experimental host APIs. Link between sections when a caller uses them together. Keep existing symbol URLs when reorganizing navigation.

Give each article one home based on the question that brings the reader there.

| Guides section | Reader question | What belongs here |
| --- | --- | --- |
| Who it’s for | Does neoCLR fit my project? | Audience, uses and entry points |
| Cases | How do these APIs work together? | A complete application and the choices it makes |
| Build applications | How do I use this framework or service? | A feature overview that begins with a small working application |
| Everyday code | How do I express this in Raven? | Language and library idioms with a representative example |
| Runtime and tools | How do I inspect, run or measure a program? | Tool and runtime guides, with benchmark evidence alongside the relevant workload |
| Walkthroughs | Can I do this myself? | One task with prerequisites, ordered steps and an observable result |
| API contracts | What behavior can my code rely on? | Guarantees, failure conditions and limits, grouped by domain |
| Platform foundations | How does the platform fit together? | Architecture, modules, metadata and comparisons |

Open Platform foundations with Architecture and trace one application through the layers.
Use Modules for source declarations and imports, and Metadata for what tools can discover
in the compiled assembly. Keep the module directory and file-format contracts as lookup
pages. Link to them at the point where a reader needs the detail.

Use the Guides landing page to help readers choose a path. Put exact type and member
signatures in the API browser. For example, a storage walkthrough runs the same
operation on disk and in memory. It links to the provider contract for ownership
rules, which in turn links to the relevant members. Keep the runnable steps in the
walkthrough. Use task verbs for tutorials and familiar domain terms for contracts.

When reorganizing, preserve published URLs and incoming section anchors. Check that
each article appears once in the sidebar, its current entry is selected and readers
can reach the relevant guide, contract or symbol from where the question arises.

`website/guides-toc.yml` owns the Guides article hierarchy; `website/toc.yml`
contains API overview/reference navigation and structural type contracts. The build stages guide sources
under an explicit RavenDoc navigation section while preserving their published
`/features/`, `/docs/` and other article URLs. This keeps saved links stable and
lets Guides use the same visible article sidebar across folders. The API browser
continues to list library symbols separately. A page's `toc: false` disables only
its in-page outline, not the Guides sidebar.

## Benchmark placement — author direction, 2026-10-12

Publish HTTP request-processing measurements with the HTTP pages, through the
[HTTP benchmark report](../../website/content/benchmarks/http/index.md): plain text,
JSON, and JSON with database access, across interpreter, JIT and AOT. Keep client
and server measurements distinguishable. The AOT/native-compilation page points
to [general execution performance](../../website/content/benchmarks/execution/index.md),
including CPU, serialization, startup and memory rather than centering HTTP.

Graphs are a presentation option for qualified measurements, not a substitute for
raw evidence. Include units, workload/configuration, revision/date, variability,
a numerical table and reproduction links. Do not combine different historical
builds, infer HTTP performance from standalone SQL/JSON timings, or render missing
measurements as zero. Retain historical reports in the repository and preserve useful incoming anchors. Publication
remains the separate manual workflow described above.


## Introductory guides and historical material — author direction, 2026-10-12

Lead with what a reader can do, one tested example and the limitations needed to
try it. Reveal further detail through focused case pages, API guides and references;
do not make an introductory feature page double as a development log. Organize the
guide entry points around application tasks before implementation concepts.

Remove historical website material unless it is needed to use an available version,
interpret a measurement or understand an unresolved limitation. Keep development
chronology, superseded experiments and unqualified measurements in repository records
and Git history. Preserve published release notes and changelog sections. Dates and
revisions necessary to interpret actual benchmark evidence are not editorial clutter.

## Public benchmark history — author direction, 2026-10-13

Retain a browsable [benchmark history](../../website/content/benchmarks/history/index.md)
as an explicit exception to removing historical website material. Keep introductory
feature pages focused on current behavior; link dated measurements and immutable raw
runs from benchmark reports. Preserve slower runs as well as improvements. Follow the
[history and regression policy](../benchmark-history.md): compare stable workloads
under matching conditions, and do not turn noisy exploratory runs into regression gates.

## Audience and error-handling emphasis — author direction, 2026-10-23

The dedicated “Who it’s for” page presents Raven and neoCLR as a modern programming
experience based on .NET, combining familiar managed APIs/runtime services with
unions, explicit outcomes and pattern matching. State up front that neoCLR is a new
platform incompatible with existing .NET libraries; distinguish Raven's separate
.NET target. Explain cross-platform and AOT-first direction beside current support. Distinguish
Raven’s C#/Swift/Rust/Kotlin influences and pattern syntax from neoCLR’s fresh API
design: UTF-8 strings, Optional/Result and efficient Span/Memory views.

The general error-handling guide leads with outcome/error unions, patterns and
propagation, then API authors' outward contract choices. Error and ContextError
are optional platform conventions introduced afterward, not the organizing center.
