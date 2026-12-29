# Repository workflow

## Work priorities

- Treat [the platform roadmap](docs/platform-roadmap.md) as the authoritative default
  for work priorities, milestone sequencing and scope unless the author explicitly
  directs work otherwise. Explicit author directions take precedence.
- Detailed milestone plans, API plans, backlogs and older direction notes support
  that roadmap; they do not independently override its priorities. Proposals remain
  exploratory inputs, not specifications or implementation commitments.
- Select the next bounded task from the active milestone. Keep roadmap status and
  linked evidence current as work completes. Record significant author-directed
  changes in direction without inferring a permanent reprioritization from a one-off task.

## Raven integration work

- Maintain two development tracks in each repository: stable main and a separate
  bootstrapping track (author direction, 2026-12-10). neoCLR framework feature
  development may continue on main after the integrated metadata-image work,
  without waiting for Raven bootstrapping to finish. Follow the active roadmap
  for feature selection and retain explicit qualification gaps. Synchronize main
  into bootstrap branches deliberately, preserving ongoing work; bring qualified
  bootstrap changes back with stable-compiler compatibility evidence.
- Keep neoCLR main compatible with the stable compiler from Raven main (author
  direction, 2026-12-10). The integrated metadata-image work belongs on neoCLR
  main; bootstrap-only compiler changes must not become required dependencies
  of main. Validate stable Raven-main compatibility before integrating changes.
- Any neoCLR changes made by the Raven bootstrapping task must use a separate
  neoCLR bootstrapping branch/worktree based on current neoCLR main, including
  its integrated metadata-image work (author direction, 2026-12-10). Establish
  that workspace before the task's next neoCLR modification; preserve existing
  dirty worktrees. This is a required ownership boundary, not an optional future
  proposal. Integrate qualified changes back deliberately with compatibility
  evidence; do not make bootstrap-driven changes directly on neoCLR main.
- General Raven compiler work uses unified main, which contains both .NET and
  neoCLR targets (author clarification, 2026-10-31); Raven bootstrapping uses its
  separate track as clarified on 2026-12-10. This is not a return to separate
  target branches. Preserve explicit target ownership and validate the
  affected targets; integration does not qualify every experimental capability.
  Keep provisional APIs and remaining gaps documented separately from integration
  status, and do not infer authorization for unrelated structural work.
- Keep target-specific mappings and capability checks behind explicit contracts;
  ordinary .NET behavior remains the default. Document temporary bridge encoding,
  its limitations, validation and eventual native metadata/backend replacement.
- Document compiler-affecting integration changes in both Raven's compiler docs and
  neoCLR's integration docs, with changelog updates in both repositories. Include
  Runtime Contract configuration, semantic/emission effects, limitations and validation.
- Review mixed changes by behavior and dependencies. A general metadata/emission fix
  is not permanently experimental just because neoCLR exposed it. Record deferred
  general candidates explicitly until they can be validated independently.

## Raven code conventions

- Follow [idiomatic Raven conventions](docs/raven-conventions.md), grounded in
  Raven’s own style and feature guides. Apply them to all hand-authored Raven code,
  including the runtime library, applications, tooling, tests, experiments, samples,
  documentation and website examples. Prefer inferred local and callback types;
  retain annotations when required by the compiler or an otherwise unclear contract.
  Use `let` for immutable lexical bindings
  and `val` for read-only properties. Compile target examples instead of assuming
  every host Raven/.NET API or syntax spelling is supported.

- For tests written in `NeoClr.Testing`, prefer descriptive backtick identifiers
  when stating behavior. Traditional method/function names remain valid when they
  already communicate the test clearly. Whenever a test needs a prose description,
  put it in the backtick identifier and use `[Test]`, not a Test attribute description.
  Keep description arguments only in fixtures specifically exercising that attribute
  feature. Keep helper/data-source names conventional and meaningful. Renames change
  test IDs, name filters and discovery order; update active expectations and callers
  without rewriting historical validation evidence.

- Follow the public API conventions for [choosing the outcome](docs/api-design.md#choosing-the-outcome)
  and [designing the error type](docs/api-design.md#designing-the-error-type).
  Review the caller’s recovery options and the state left after failure.

- Use `await` by default for asynchronous work, including async `Main`. Reserve
  explicit `OnCompleted` for a documented adapter, outcome-observation or callback-test purpose.

- Prefer readable code over compact formatting. Expand block expressions and
  statements across lines when that makes their contents easier to follow; there is
  no requirement to fit a complete block on one line.

- Use standard Raven `union` declarations for class-library unions by default,
  including unions with members. Manual carrier implementations are rare exceptions;
  document the concrete constraint and when to revisit it.
- Prefer union patterns or destructuring to extract case payloads, rather than
  case accessors such as GetSomeCase(). Use idiomatic case construction, such as
  Option<TypeInfo>.Some(owner) or Some(owner) when the target is known; avoid
  explicit carrier wrappers in ordinary API implementations and samples.
- Prefer private `var`/`val` for ordinary storage; Raven emits these as fields.
  Reserve explicit `field` for intentional field declarations (public or private) or compatibility.
- Prefer initialized read-only properties (`val Name: string = value`) for values
  stored at construction. Use expression-bodied getters to compute or forward a
  value on each read. Use short union cases such as `None`, `Some(value)`,
  `Ok(value)`, and `Failure(error)` when imports and the expected type resolve them.

## Friend-assembly conventions

- Use `InternalsVisibleTo` sparingly and avoid a grant when a supported public
  contract meets the need. Grants are mainly for internal tooling and testing
  assemblies; they are not the default dependency mechanism for runtime libraries.
- For a necessary exception, document the concrete need and coupling. Do not make
  implementation helpers public merely to avoid a grant; migrate production
  consumers to suitable public APIs before internalizing those helpers.

## Changelog required for every commit

- Include a staged `CHANGELOG.md` update in every commit, including code, tests,
  documentation, tooling and maintenance commits.
- Make development updates under `Unreleased`, grouped by the current date.
  Revise or extend a related entry from the same date instead of duplicating it.
  Add an entry for a different subject or a later date.
- Keep published changelog sections and published release notes unchanged.
  Record any correction under `Unreleased`, referring to the affected release.
- Describe implemented behavior accurately; label plans as plans and include
  material compatibility or migration notes. Do not invent a release version/date.
- Before committing, review the staged changelog alongside the changes and run
  `git diff --cached --check`.

See [the changelog workflow](docs/changelog.md) for consolidation and release handling.

## Research-backed platform design

- Use the [API design conventions](docs/api-design.md) as the starting point for
  public APIs. Choose recurring names, signatures and behavior for comparable
  operations. Explain the caller benefit of a deliberate exception. For creation,
  see [constructors and factories](docs/api-design.md#choosing-a-constructor-or-factory).

- Default to .NET API structure and semantics unless there is a concrete reason
  to diverge (author clarification, 2026-10-10). Internal implementation need not
  copy the CLR. Learn from other frameworks and account for neoCLR’s UTF-8 platform
  contracts; document each deliberate divergence, its benefit, costs and validation.
  Treat incomplete support as a gap, not a new semantic contract.
- Frame every roadmap capability and substantive improvement to existing features
  as a comparison with .NET/CLR APIs, behavior and implementation layers.
- Follow [design research](docs/design-research.md): use primary sources, distinguish
  shipped behavior from proposals, compare alternatives and record tradeoffs.
- Do not call a divergence an improvement without explaining its benefit and costs.
  Reuse existing research for routine fixes; deepen it when contracts or assumptions change.
- Record provisional choices and validation needs. This process is not an additional
  approval requirement and does not override authorized work.

## Value objects and allocation efficiency

- Value objects belong to the consumer-facing contract: they validate and describe
  correctly formed inputs and outputs. Internally, prefer validated primitive
  representations when materializing a wrapper adds no value (author direction,
  2026-10-23). Construct structured objects lazily at the API boundary where useful,
  retain supplied values, and cache reusable values/formatting when justified.
- Preserve one consistent validation contract across primitive and structured paths;
  avoiding a wrapper must not bypass validation or change observable semantics.
  For example, retain already parsed URI components on an HTTP request and project
  a Uri only when requested, instead of rebuilding/parsing an equivalent URI on
  the hot path. Choose class/struct/record representation separately, accounting
  for copy, allocation and lifetime costs rather than assuming structs are free.
  Do not globally intern or cache arbitrary external input. Measure relevant
  allocation/performance changes rather than assuming fewer wrappers are faster.

## Record significant development conversations

- Maintain [the development conversation record](docs/development-timeline.md) for
  significant exchanges about project direction, questions, proposals and decisions.
  Its purpose is to show how the author works with AI and approaches software
  development through neoCLR, preserving concrete exchanges in a minutes-like record.
- Record what the user asked or directed, what the assistant proposed in response,
  subsequent user decisions/corrections, actions taken, outcomes and what remains open.
  Attribute each part; distinguish proposals from performed actions and link available
  evidence. Mark reported or unknown outcomes rather than inventing completion.
- Record the entry date; do not invent dates or missing replies. Label retrospective
  author-side notes when corresponding assistant messages are unavailable.
- Preserve prior positions when thinking changes. Quote only available original words;
  distinguish quotations, summaries and assistant-reported implementation outcomes.
- Keep routine changes in the changelog. A routine "continue" need not receive its own
  entry; do not infer approval of every implementation choice from continuation or silence.

## Focused validation

- Run only the checks necessary to establish that the changed behavior works.
  Prefer focused contract tests and a relevant executable consumer; reuse unaffected
  evidence instead of repeating broad suites or platform matrices. Run a full suite
  when the change’s impact or unresolved uncertainty makes it necessary.
- Include performance tests when performance is part of the change, a suspected
  regression materially affects supported use, or a release criterion requires it.
  Do not add benchmarks to routine API work without a relevant performance question.
- Do not routinely build the website for unrelated work. Run a website build only
  when needed to verify the change or explicitly requested; honor task-specific skip
  directions. This author direction, clarified 2026-09-27, supersedes earlier routine
  build requirements. Keep website/API content and necessary snapshot checks current.

### Choosing an execution engine

- Prefer the JIT for developing applications. Qualify deployment behavior and
  performance with the intended AOT build and host configuration.
- When investigating a runtime bottleneck, compare the same workload on the
  interpreter and JIT. A slowdown shared by both is a reason to inspect common
  framework and I/O paths. A difference is a reason to profile the engines.
  Keep inputs, concurrency and measurement boundaries comparable, and measure
  startup separately from warm execution.

### Choosing a test or benchmark

- Use [NeoClr.Testing](tools/testing/README.md) for observable behavior. For example,
  feed a decoder a valid message split across two reads and assert the resulting
  value. Include failure cases when they are part of the contract. Prefer a
  deterministic assertion over an elapsed-time threshold.
- Use [NeoClr.Benchmarking](tools/benchmarking/README.md) for a specific cost
  question, such as how much time decoding that message takes. Prepare reusable
  inputs outside measurement, verify the result, warm up, and repeat batches.
  Compare the same input, build settings and engine before and after the change.
  Record batch size, spread and engine configuration. Small differences within
  run-to-run variation are inconclusive.
- The benchmark runner measures wall time for a batch. For allocation questions,
  collect the engine's allocation counters in a separate run. Report what the
  counter measures (managed objects or payload bytes), subtract setup and
  harness overhead where possible, and isolate the operation from concurrent work.
- Use an end-to-end workload when the question involves external I/O, scheduling
  or contention. For example, benchmark packet decoding in isolation, then send
  four concurrent shipping requests and record successes, timeouts and latency.
  A faster decoder alone cannot establish that the timeout is fixed.

## Website maintenance

- When writing or reviewing documentation for platform users, follow the
  [editorial rules and article review checklist](docs/design/feature-pages.md#editing-a-platform-page).
  Apply them to feature pages, walkthroughs, samples and explanatory prose in
  the API reference. Keep the detailed contracts required by the API reference.

- Review website content with each feature change and before release. Follow
  [website structure and maintenance](docs/design/feature-pages.md): homepage for
  the product overview, feature pages for current behavior and short future
  directions, and a separate proposals overview for open ideas.
- Keep pages as small as useful; examples should come from tested samples. Label
  development work and proposals distinctly from published product capabilities.
- Website validation runs on relevant pushes/PRs. Publication is a separate manual
  workflow on main; do not treat a code push or successful local build as deployment.

## API reference documentation

- Public APIs must be covered by the on-site API reference at `/docs/`. Update
  documentation in the same change that adds, changes, renames or removes an API;
  a feature overview alone does not replace type and member documentation.
- Keep signatures, useful XML summaries, parameters/results, errors, limitations
  and examples aligned with the implemented contract. Distinguish development APIs
  from published releases and proposals. Never document a planned API as shipped.
- Keep namespace/type navigation and the API landing page browsable. New public
  APIs must be included in the RavenDoc type selection, with the reference assembly and
  documentation snapshot refreshed from the matching compiler bridge.
- If RavenDoc cannot render a signature, provide a linked manual reference entry and
  record the exact exclusion and reason. Do not silently omit public APIs. Track
  existing coverage gaps explicitly in [API documentation maintenance](api-docs/README.md)
  and close them as those areas are developed.
- Validate the API snapshot before committing API changes; local website builds
  follow the focused-validation rule above. Follow the
  [maintenance procedure](api-docs/README.md); publication remains a separate manual operation.

## Temporary Raven bridge behavior

- Document neoCLR CLI bridge changes with native semantic intent, temporary CLI
  representation, lost/restricted information, owners, validation and the native
  metadata/codegen replacement. See `docs/raven-cli-bridge.md` and Raven's
  `docs/compiler/neoclr-cli-bridge.md`. Bridge limits are not permanent platform rules.
- Identify runtime feature branches and tested bundle revisions explicitly. Raven
  compiler support on main does not imply the corresponding neoCLR feature is on main.
