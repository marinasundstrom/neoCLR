# Contribute a change

Choose a bounded task from the [platform roadmap](../platform-roadmap.md). Describe the result a caller should see and find an existing sample or test that exercises that path. The [repository workflow](../../AGENTS.md) covers project-wide conventions.

## Validate the change

Run commands from the repository root. Start with the check closest to the behavior you changed, then exercise a caller that depends on it.

| Change | How to check it |
| --- | --- |
| Rust runtime | Run the relevant integration test. For example, `cargo test --locked --test arrays` runs [the array tests](../../tests/arrays.rs). |
| Raven library | Add or update a behavior test using [Neo.Testing](../../api-docs/testing.md). Select the affected suite and execution mode, and run a sample that calls the API. |
| Runtime performance | Compare the same workload on the interpreter and JIT. For a specific operation, use [Neo.Benchmarking](../../api-docs/benchmarking.md). For elapsed time inside a running program, use [System.Diagnostics.Stopwatch](../../api-docs/stopwatch.md). For native deployment, measure the published executable on the target platform. |
| Website or API reference | Use the [editorial checklist](../design/feature-pages.md#editing-a-platform-page). For site changes, [build and preview the site](../../website/README.md#build-and-preview). For public API changes, [update and validate the reference snapshot](../../api-docs/README.md). |

Use the [parcel-count reference project](../../samples/cli/parcel-count/README.md) to check changes to CLI discovery, generated entry points and artifact locations.

## Prepare the commit

Update [Unreleased](../../CHANGELOG.md#unreleased) with the observable change. Stage the entry alongside the implementation, tests and relevant docs. Review the staged diff and run `git diff --cached --check`. When sharing the change, give the check you ran, its result and any target still unverified. See the [changelog workflow](../changelog.md).
