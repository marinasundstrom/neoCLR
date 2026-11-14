# Asynchronous file logging — contract proposal

Status: **file append and bounded asynchronous logger implemented in development**. Initially reviewed 2026-11-13; revised
2026-11-14 for the author’s async-first direction, against
neoCLR `b696cc3bf` and the .NET 10 sources below. The author requested design
before implementation, with minimal changes and stable I/O/Storage contracts.
After the async-first revision, the author explicitly selected “Implement the first slice”.
The author subsequently explicitly requested asynchronous file logging as well.
The implementation below is bounded; broader Storage changes remain proposals.

## Implemented foundation (2026-11-14)

`AppendAllText` now returns `Task<Result<Void, FileWriteError>>`, accepts an optional
cancellation token, and uses a bounded native-copy service. Existing blocking
helpers became `ReadAllTextSync`, `WriteAllTextSync` and `AppendAllTextSync`;
configuration JSON, localization and the still-synchronous file logger were migrated.
`FileWriteError.Busy` reports admission rejection without filesystem effects.

The service has four process-wide native worker permits and a 4 MiB copied-input
budget, plus eight unconsumed operations per invocation. These are initial provider
limits, not stable logger defaults. Native completion currently shares the host's
64-slot operation table. It retains callbacks on the owner and paths/text on native
workers, checks cancellation before open and between 64 KiB writes, and reports
completion only after close. Cancellation can lose to completion or leave a prefix;
there is no uncertain-write retry or fsync promise. Teardown releases guest roots
and requests cancellation; a stuck OS call retains only bounded native state.

The existing callback-to-Task adapter uses Promise, consistently with DNS. This is
a documented temporary adapter, not a decision to retain Promise as the eventual
runtime task representation. Native append work is separate from the managed-worker
lease and does not execute managed callbacks on native threads. The interpreter
scheduler and native owner completion host each deliver completion. The native
file-output binding selects the service; no public socket API is required.

See the [API contract](../../api-docs/storage-items.md#asynchronous-append-development-2026-11-14)
and [qualification record](../validation/async-file-append-20261114/README.md).
## Implemented logger slice (2026-11-14)

FileLoggerProvider/AddFile now enqueue owned formatted entries with their resolved
paths. A single drain awaits one append per entry. Limits include the in-flight
entry: 256 entries, 1 MiB retained UTF-8 and 64 KiB per entry by default. Admission
uses observable DropWrite; it never blocks the logging caller. Flush captures an
accepted-entry watermark; Stop seals acceptance then drains. Native failures are
sticky and returned as LogWriteError, with no uncertain-write retry. The factory
starts every provider barrier before awaiting them and observes all results.

Dispose is a nonblocking fallback: queued records are discarded and in-flight work
is allowed to settle. Await Stop before Dispose for graceful shutdown. Allowing an
in-flight append to finish avoids cancellation interrupting managed cleanup; its
cost is that disposal cannot promise immediate cessation of file writes. Explicit
SyncFileLoggerProvider/AddFileSync preserve blocking behavior. Queue limits are
startup settings, while filters and paths reload; paths are captured on admission.

See [contracts](../../api-docs/logging.md) and
[qualification](../validation/async-file-logging-20261114/README.md).
The remaining design sections retain the proposal history; batching, rolling,
persistent handles and broader Storage migrations are not implemented.

## Recommendation

Use neoCLR's existing [async-first convention](../raven-conventions.md#async-first-api-naming-2026-10-12):
ordinary names for operations that may wait; `Sync` suffixes for explicit blocking
alternatives on a common surface. Preserve immediate computation, registration,
properties and collection operations. Keep the directional stream and logical
Storage models; change misleading blocking defaults as bounded migrations.

Recommend `FileText.AppendAllText` returning a Task, with the current operation
renamed `AppendAllTextSync`. Recommend `FileLoggerProvider`/`AddFile` for queued
file delivery and `SyncFileLoggerProvider`/`AddFileSync` for direct blocking output.
Logging lifecycle methods become `Flush` and `Stop`, both awaited. These are
intentional breaking changes, not compatibility aliases that hide blocking work.

The original 2026-11-13 draft proposed AppendAllTextAsync, FlushAsync/StopAsync and
an opt-in BufferedFileLoggerProvider while preserving blocking AddFile. The author
subsequently reaffirmed async defaults, explicit Sync alternatives and freedom to
rename, and required alignment with neoCLR's design philosophy. This revision
supersedes that recommendation. Queue-loss and disposal policies below remain
assistant proposals; “continue” is not approval of every earlier choice.

This is minimal in public surface, not zero runtime work: moving file operations
off the runtime owner requires a qualified native completion/lifetime boundary.
Returning a completed Task after a blocking write is not that implementation.

## Fit with neoCLR's design philosophy

- **Async is the normal waiting contract.** Keep immediate work immediate; a Task
  may complete inline, but filesystem waits must not occupy the runtime owner.
  Optional synchronous capabilities perform direct work, never sync-over-async.
- **Recovery is explicit.** Use typed Result for supported I/O recovery, cancelled
  tasks for cancellation, and terminal failure for lifecycle misuse. Do not convert
  background write errors to success or hide uncertain partial effects.
- **Ownership is visible.** Borrow synchronous slices only during a call; retain
  immutable UTF-8 payloads until asynchronous work settles. Flush, graceful stop
  and disposal have different jobs. No worker touches live configuration or
  arbitrary caller-owned formatting state.
- **Capabilities stay separate.** An async output need not be seekable, readable
  or synchronously writable. Storage remains logical addressing/lookup; byte/text
  transfer and logging policy do not migrate into its provider interface.
- **Stable contracts precede optimization.** Preserve observable ordering, errors
  and lifecycle if batching or persistent handles change. Native workers may use
  validated primitive representations; do not introduce wrappers or a second task
  completion architecture without a demonstrated need.

These follow [Raven conventions](../raven-conventions.md), the existing
[stream capability decisions](../stream-design.md) and the repository's .NET-first
research process. .NET is a behavioral reference; its Async suffixes do not
supersede the author's established neoCLR naming convention.

## Current implementation versus .NET

| Area | neoCLR today, verified in source | .NET baseline and consequence |
| --- | --- | --- |
| Byte output | [OutputStream](../../runtime/System.Runtime/src/System.Runtime/System/IO/OutputStream.rvn) already has task-returning Write/Flush, cancellation, full-range success and explicit Close. Callers retain buffers until settlement. | Stream.WriteAsync/FlushAsync and buffer ownership are the relevant baseline [1]. Keep these semantics. Separate directional interfaces and unsuffixed asynchronous stream methods are existing deliberate differences, not reasons for another migration. |
| File implementation | [FileOutputStream](../../runtime/System.Runtime/src/System.Runtime/System/IO/FileOutputStream.rvn) only offers CreateNew. Write and Flush execute blocking calls, then return Task.FromResult. Cancellation is checked before starting. | FileStream supports opening modes and asynchronous strategies [2,3]. The task shape already exists; scheduling and append support are gaps. |
| Target coverage | [Interpreter file streams](../../src/file_streams.rs) implement handle-based operations. No FileCreateNew/FileWriteChunk/FileFlush lowering was found in current runtime/codegen/src; the separate [whole-text bindings](../../runtime/codegen/src/bindings.rs) do support native file writes/appends. | Do not assume that a class-library declaration qualifies JIT/AOT support. Switching logging to FileOutputStream currently expands backend work considerably. This is a source audit, not a newly executed target probe. |
| Existing logger | [FileLoggerProvider](../../extensions/Neo.Logging/src/Neo.Logging/Neo/Logging/FileLoggerProvider.rvn) formats on the caller, then uses blocking FileText.AppendAllText, opening/closing on each entry. Configured paths are resolved at each write. | ILogger.Log and ILoggerProvider.Dispose remain synchronous. The .NET console processor queues formatted messages on a background thread and provides bounded Wait/DropWrite policies [4]; that implementation is a comparison, not a generic .NET file-provider contract. |
| Flush | OutputStream excludes durability. [File streams](../../src/file_streams.rs) use Rust Write::flush, not sync_all; whole-text append promises no fsync. | FileStream.FlushAsync does not flush OS intermediate buffers to the device; Flush(true) is the distinct request [5]. Do not call either queue admission or durable storage simply “flushed.” |
| Text output | [StreamWriter](../../runtime/System.Runtime/src/System.Runtime/System/IO/StreamWriter.rvn) has asynchronous writes, explicit encoder Finish, separate Flush, a Busy guard and a 64 KiB per-operation bound. | .NET StreamWriter has its own buffering/encoder and async-disposal behavior [6]. Keep the existing neoCLR Finish distinction; a UTF-8 log record can be fully formatted/encoded without changing TextWriter. |
| Disposal | OutputStream.Close is immediate and cannot report close failures. [AsyncDisposable](../../runtime/System.Runtime/src/System.Runtime/System/AsyncDisposable.rvn) exists, returning Task<unit>, with a no-operation-pending precondition. | .NET Stream implements IDisposable/IAsyncDisposable [1]. NeoCLR needs a recoverable flush/stop result before cleanup; merely adding AsyncDisposable cannot carry that Result under its current signature. |
| Storage | [StorageProvider](../../runtime/System.Runtime/src/System.Runtime/System/Storage/StorageProvider.rvn) performs synchronous logical-path lookup. [File](../../runtime/System.Runtime/src/System.Runtime/System/Storage/StorageItems.rvn) has OpenRead/CreateNew; [FileSystem](../../runtime/System.Runtime/src/System.Runtime/System/Storage/FileSystem.rvn) delegates to host streams. | This provider-oriented model differs from System.IO File/Directory and resembles a lookup/open separation. Logging currently accepts a host path; provider-neutral/remote storage is not a prerequisite. Do not break every Storage implementation for one local sink. |
| Scheduling | Task.Run submits guest work; ThreadPool/Thread expose additional worker mechanisms. Native service admission and owner/GC rules still apply (Tasks.rvn, Workers.rvn, src/vm.rs, runtime/codegen/src/values.rs). | .NET Task.Run uses its thread pool, but the existence of neoCLR Task.Run is not proof that arbitrary file calls and captured logger/configuration objects are safe on every target. Audit and qualify the actual operation boundary. |

Documentation debt discovered during review: api-docs/streams.md says both that
no synchronous I/O interfaces exist and, later, documents SyncInputStream and
SyncOutputStream. Its “OS flush” wording is also stronger than the current Rust
adapter establishes. Correct these descriptions in the implementation/docs slice;
neither implies that the existing stream contract must change. Historical
proposals and experiment reports are not authoritative implementation inventories.

## Minimum proposed public changes

The following are signature sketches, **not compiled Raven examples** or shipped
APIs. Names and defaults are review candidates.

1. Add to System.Storage.FileText:

   ```text
   AppendAllText(path: string, text: string, maxBytes: int,
                 cancellationToken: CancellationToken = default)
       -> Task<Result<Void, FileWriteError>>
   ```

   Rename today's blocking method to AppendAllTextSync, retaining its direct
   synchronous Result contract. Do not retain a blocking AppendAllText overload,
   even one lacking a cancellation token. This intentionally differs from .NET's
   suffix convention [7], while retaining append and failure semantics. Successful
   completion means the requested UTF-8 bytes were appended and the operation's
   handle was released. It means neither atomic multiwriter records nor durability.
   No BOM/newline/directory creation is implied. Validate the entire payload/limit
   before opening, retain an immutable snapshot, and preserve existing content.

   Add one recoverable `FileWriteError.Busy` case for bounded native operation
   admission failure, with no filesystem side effects. This is a breaking change
   for exhaustive matches and must be documented. Do not repurpose TooLarge or
   WriteFailed for queue saturation. Existing errors remain the filesystem result
   contract; cleanup failure maps to WriteFailed, with the original write failure
   taking precedence. The new async path must check close failures even though the
   existing synchronous convenience path currently discards them.

2. Make FileLoggerProvider/AddFile the asynchronous-delivery default, including
   configuration registration. Rename today's direct provider SyncFileLoggerProvider
   and its helpers AddFileSync. Registration remains immediate; the selected sink's
   delivery behavior is what differs. Retain the `File` configuration alias for both;
   rules using the old full provider type name need migration. Update consumers
   deliberately: queued delivery and an awaited shutdown are observable changes,
   not merely renamed symbols. No scopes, rolling or arbitrary encodings are added.

3. Add a small optional `LoggingLifecycle` capability, implemented by the buffered
   provider and DefaultLoggerFactory:

   ```text
   Flush() -> Task<Result<unit, LogWriteError>>
   Stop()  -> Task<Result<unit, LogWriteError>>
   ```

   It does not extend Logger, LoggerProvider or LoggerFactory, so custom existing
   implementations remain valid. DefaultLoggerFactory discovers participating
   providers through this capability. Synchronous providers need no implementation.
   This protocol is a deliberate neoCLR extension: Microsoft.Extensions.Logging
   has no universal provider flush/stop contract [8]. It gives typed I/O outcomes
   without changing AsyncDisposable or turning Logger.Log into a fallible task.

   Proposed LogWriteError cases: File(path, FileWriteError, unconfirmedEntries),
   Busy and Closed. Keep the original typed failure/path, without implicitly capturing stacks. Buffered
   providers expose LastError and a cumulative RejectedEntryCount. Do not add a
   general logging health/metrics framework for two observations.

**No required structural changes** to InputStream, OutputStream, TextWriter,
StreamWriter, StorageProvider, File, Directory, Path, or AsyncDisposable for the
logging slice. Blocking filesystem entry points do need explicit names; the next
section separates that migration from implementing new asynchronous capabilities.
A future persistent
append stream can replace the logger's internal adapter without changing these
logging lifecycle guarantees. If a measured consumer needs that later, design
append opening separately using .NET FileMode semantics [2]; do not equate seek-to-
EOF with cross-process record atomicity.

## Naming and migration boundaries

The organizing principle is *what the operation promises*, not whether a method
happens to use the `async` keyword. An operation promising I/O completion returns
Task; a pure transform, event admission or registration stays immediate. No Sync
method may secretly block on a Task. Cancellation-token overloads have the same
execution model as overloads omitting the token.

| Surface | Proposed shape | Scope |
| --- | --- | --- |
| FileText append | `AppendAllText(...) -> Task<Result<Void, FileWriteError>>`; `AppendAllTextSync(...) -> Result<Void, FileWriteError>` | First implementation slice. Async means filesystem waits leave the owner; synchronous variant uses the direct host path. |
| Other FileText operations | Rename current blocking calls to `ReadAllTextSync` / `WriteAllTextSync`. Reserve `ReadAllText` / `WriteAllText` for genuine async implementations. | Migrate callers explicitly in the same naming cleanup; do not implement unused async variants merely to fill a symmetric API. |
| Stream byte/text I/O | Keep ordinary `Read`, `Write`, `Flush`, `Finish` task-returning members. Public blocking counterparts on a mixed surface use `ReadSync`, `WriteSync`, etc. | Existing asynchronous contracts remain canonical. Their currently blocking file adapters are implementation gaps requiring qualification, not a reason to call them asynchronous in performance claims. |
| Explicit synchronous capabilities | Retain existing `SyncInputStream`, `SyncOutputStream`, `SyncTextReader` and `SyncTextWriter` contracts and their explicit views for this slice. | The 2026-10-20 author-approved capability design already identifies the execution model through an explicitly Sync-named type. Do not mechanically rename every member or force async-only providers to implement sync operations. If concrete mixed APIs expose both, use Sync suffixes rather than return-type selection. |
| File opening | Current `FileInputStream.Open` / `FileOutputStream.CreateNew` become `OpenSync` / `CreateNewSync`. Future ordinary names return tasks and preserve open/create semantics. | Naming migration can precede a separately qualified asynchronous handle backend. No blocking alias under the ordinary name. |
| Storage filesystem operations | Current blocking lookups/enumeration/opening migrate to `GetItemSync`, `GetFileSync`, `GetDirectorySync`, `GetItemsSync`, `OpenReadSync`, `CreateNewSync`. Future ordinary names are Task<Result<...>>; synchronous support is optional, not a requirement imposed on every async provider. | A coherent separate Storage migration covering interfaces, implementations, samples and docs; no wholesale provider redesign or remote-provider implementation is needed for logging. `FileAt`, if it only validates/builds a location, remains immediate. Audit the implementation, not the word “File,” to decide. |
| In-memory/value operations | Path parsing, encoding owned text, configuration lookup, AddProvider/AddFile registration and queue admission retain ordinary names. | No I/O wait or task is implied. Live configuration reload that performs filesystem reads belongs in a subsequent async-first audit; do not silently change its callback contract here. |
| Logging lifecycle | `Flush()` / `Stop()` return Task<Result<unit, LogWriteError>>. | These operations promise completion, so callers await them. There is no blocking FlushSync/StopSync unless a real supported implementation warrants one. |
| Close and disposal | Keep the existing immediate release versus awaited graceful shutdown distinction. `AsyncDisposable.DisposeAsync` remains the existing compiler/runtime protocol spelling. | Do not mechanically rename compiler protocols, change `use`, or turn Close/Dispose into implicit flush. Blocking native close remains an implementation/lifecycle issue; the append worker owns its open/write/close sequence. A general awaitable stream-close design is separate. |

This deliberately differs from .NET naming, as the author’s existing convention
requires. .NET remains the reference for cancellation, full-write completion,
partial effects, append behavior and flush/durability separation. The benefit is
clear async defaults and conspicuous blocking alternatives; the cost is source
migration and less direct copying of .NET examples.

For the first slice, rename all three FileText blocking helpers together, migrate
their consumers (including configuration providers) to the explicit Sync names,
and supply the new asynchronous AppendAllText only. That does **not** make JSON
reload nonblocking; it exposes the current dependency truthfully. Queue delivery
must never read configuration from a worker or hide a blocking reload inside Log.

Use a separate bounded migration for file-stream factories and Storage interfaces;
list them as unresolved naming debt until that lands. Do not claim those APIs
already conform to the new proposal. Permission to break compatibility is not a
requirement to bundle every migration into the logging implementation.

Default file logging must not ship with unchanged callers assuming synchronous
Dispose drains it. Update FileLoggingIntro to async Main with awaited Stop and
explicit Result handling. Migrate every existing AddFile caller either to awaited
lifecycle or intentionally to AddFileSync. Until Neo.Web's awaited teardown is
qualified, its sample must choose AddFileSync explicitly and document that gap.
Update native metadata/reference snapshots, source links, tests and all affected
examples in each migration; retain historical validation evidence as history.

## Stable behavioral contract to agree first

### Admission, ownership and overload

- Logger.Log is immediate event submission, not a filesystem completion operation.
  It stays owner-thread serialized and returns no Task; it never claims the entry
  was written. This is analogous to an immediate queue enqueue. The default file
  provider does not wait for filesystem completion in Log. Explicitly selected
  Sync sinks may block, and formatting or other registered providers can still
  affect total call latency; do not advertise the whole logging pipeline as
  nonblocking without qualifying those providers. Filtering and
  formatting happen before admission. Capture the complete formatted UTF-8 entry,
  newline and resolved destination at that point. Workers must never capture a
  mutable application state object, formatter, Error, configuration root or logger.
- Start draining when an empty queue receives its first entry; no periodic timer
  or explicit Flush is required for progress. Initially cap each batch at 64 KiB.
- Give each admitted entry a monotonically ordered sequence. One consumer writes
  entries in that order; batch only contiguous entries targeting the same path.
  Do not merge across a path change. Cut batches at an active flush watermark so
  later entries cannot extend its work. Retain admitted bytes until completion.
- Bound **both entry count and retained UTF-8 bytes**, including destination text;
  account for the in-flight batch too. Native copies need their own bounded budget.
  Candidate startup defaults: 256 entries, 1 MiB retained bytes, 64 KiB per entry
  including newline. These are provisional logger options, not permanent stream
  or platform limits; validate their allocation behavior before choosing defaults.
- Recommend DropWrite for the first buffered provider: reject the incoming entry
  on capacity/size limits, increment RejectedEntryCount and preserve queued order.
  Successful Log return is not a persistence or admission acknowledgement. A
  successful Flush covers admitted entries, not rejected ones. These semantics
  must be visible in documentation and the sample, not hidden behind “best effort.”
- This differs from the .NET console processor's default Wait policy [4]. A
  synchronous wait on neoCLR's owner can prevent the completion needed to free
  queue space. DropWrite favors application progress over lossless logging. Do not
  add blocking Wait, an unbounded queue, synchronous write fallback or silent
  dropping. If lossless backpressure is required, it needs a separate awaited
  admission contract and is a larger design decision.
- Capacity/batch policy is fixed for a provider's lifetime in the first slice.
  Reloaded level rules affect future Log calls. The file path is snapshotted for
  each admitted entry; already queued entries keep their old path and level
  decision. A relative path is resolved against a stable working-directory base
  captured when the provider starts, rather than being redirected by a later cwd
  change. Invalid configuration still follows the existing terminal validation
  contract before admission; background filesystem failures are recoverable below.

### Flush, stop and failure

- Flush captures an admission watermark before its first suspension. Success
  means every admitted entry through that watermark completed append/close. New
  entries do not extend the barrier. It does not force one OS flush per entry.
- Keep lifecycle state bounded: permit one active Flush; another concurrent Flush
  returns LogWriteError.Busy. Stop closes admission immediately, drains after any
  active Flush, and creates one shared stop task. Repeated Stop calls share that
  operation. Flush during Stop can return the stronger stop barrier without new
  provider waiter state. This avoids an unbounded queue of control records.
- Recommend **no cancellation parameter on the initial Flush/Stop**.
  Once admitted, writes must continue to a known terminal result. A caller may
  stop waiting using a separate timeout/wait facility, but must not dispose the
  provider until its stop task settles. An unresponsive filesystem can delay Stop
  indefinitely; there is no shutdown deadline or forced abort guarantee. If later
  adding cancellation, it must cancel only the caller's wait, never accepted work
  or other waiters. This explicitly limited surface is preferable to publishing
  misleading abort semantics now; the append primitive still supports cancellation.
- Stop is the shutdown barrier: cease admission, drain accepted entries, release
  native work/resources, then return a Result. Repeated calls return the terminal
  result until Dispose; lifecycle calls after Dispose return Closed. After successful
  Stop, Flush succeeds without work; Log after Stop is
  disabled. Never release buffers still used by a worker.
- A partial write can precede failure. Latch the first background file error, cease
  admission, and do not retry an uncertain batch: retrying could duplicate its
  already appended prefix. Pending entries are no longer promised delivery;
  Flush/Stop return the latched failure. Account for rejected future entries and
  report unconfirmedEntries as the failed batch plus all later admitted entries.
  It is not an exact lost-entry count: the failing batch may have partially reached
  the file. Release these queued payloads after work settles, retaining only the
  bounded error/count state. No automatic recovery,
  fallback recursion through the logger, or silent restart on path reload.
- The native async append primitive checks pre-cancellation before effects. If
  cancellation wins before start, no file is opened; after work starts it is best
  effort and may leave a prefix. Settlement and buffer release wait until native
  work actually ends; an uncancellable OS call may delay cancellation. The logger
  submits accepted writes without cancellation.
- Factory Flush captures each participating provider's barrier synchronously on
  the owner before awaiting. Factory Stop freezes logging/registration first,
  starts every participating provider's stop, awaits all, and reports the first
  failure in registration order. Do not abandon later providers on the first error.
- For the proposed default file logging, synchronous Dispose must **not** pump the owner,
  silently discard pending entries or pretend to join native work. Require a
  completed Stop (success or failure) before Dispose; violation is a lifecycle
  misuse fault. Factory disposal preflights this before disposing any providers.
  A factory containing this capability requires its own Stop to have settled,
  even if a caller separately stopped an individual provider. This lets it preflight
  using its lifecycle state without adding status members to the capability.
  Existing synchronous-only factory disposal retains its current behavior.

The lifecycle rule is intentionally stricter than the .NET console processor's
bounded blocking disposal [4]. It makes loss/error handling explicit on a runtime
whose owner must remain available for completion. It also means generic `use`
alone is insufficient for the proposed file provider; the sample must await Stop,
handle its Result, then dispose. This is the main usability cost to review.

## Implementation boundary and alternatives

Prefer a runtime-owned **bounded native I/O operation service** behind the new
FileText method, reusing the runtime's completion/wakeup machinery where qualified.
Copy path/text into native-owned storage before submission; workers perform open,
append and close without touching managed objects. Publish the typed completion
on the owner, rooted until observed; define invocation cancellation/join and stale
handle rejection across interpreter/JIT/AOT. Audit the existing task-completion
bridge rather than adding an independently managed Promise/handle layer by habit.

| Alternative | Evaluation |
| --- | --- |
| Task.FromResult(AppendAllTextSync(...)) or an owner-queue callback | Still blocks the owner during filesystem work; reject as the implementation of this feature. |
| Task.Run around existing file calls | Potential implementation candidate, not assumed unsafe or assumed supported. Requires explicit service admission, GC/ownership, bounded scheduling and shutdown qualification on each target. It does not by itself define those contracts. |
| Native worker pool with owner completion | Recommended first mechanism; portable blocking filesystem calls run away from the owner, with copied bytes and bounded jobs. Costs native memory copies, worker resources and a new runtime operation binding. |
| Separate native library via FFI | Viable if an opaque operation ABI integrates with owner wakeup, cancellation and invocation teardown without managed access. Adds packaging/ABI work; does not remove lifetime obligations. Reconsider placement if the existing FFI/completion machinery can satisfy these requirements more cheaply. |
| Persistent append stream plus native async stream backend | Better candidate when open/close cost is measured to matter; larger first scope because append opening, handle bindings, close, cancellation and target parity are all missing or incomplete. Not required to stabilize logging semantics. |
| Broad asynchronous Storage redesign | Needed for general remote providers eventually, not justified by one host-path logger. Defer separately. |

An internal future stream-backed implementation may buffer differently, but must
retain watermark, destination, failure and shutdown semantics. Initial batches
open/close their file; Flush is consequently a queue/write-completion barrier,
not fsync. No public durable-flush mode is proposed now.

## First-slice migration checklist

- Rename the public blocking FileText wrappers and all direct callers together.
  Their existing InternalCall names/ABI may stay unchanged: a public wrapper rename
  is not a reason to churn the native bridge. Add a distinct asynchronous operation
  boundary only when its completion/ownership contract is qualified.
- JSON/localization loading and existing explicit synchronous samples must call the
  Sync wrappers; changing their spelling does not secretly make those workflows async.
- Move the current direct file provider to SyncFileLoggerProvider; share formatting
  and the File settings alias. Implement the ordinary provider only over the actual
  asynchronous append operation, never Task.FromResult around the Sync wrapper.
- Migrate each AddFile call site deliberately to awaited factory Stop or AddFileSync.
  Do not mask lifecycle incompatibility by silently falling back to blocking I/O.
- Update tests, documentation/reference assemblies and source links from matching
  builds. Test both renamed Sync behavior and genuinely pending async operations;
  a passing inline-completion test alone does not establish the async contract.

## Implementation sequence and acceptance gate

1. Apply the author-directed async-first naming; review the proposed admission/loss
   policy and awaited lifecycle rule. These are semantic
   choices, not implementation details to postpone until after publishing APIs.
2. Qualify async append independently on interpreter/JIT/AOT: existing content,
   UTF-8/empty writes, validation-before-open, saturation, partial failure, errors
   on close, cancellation before/during work, retained bytes, forced GC and
   invocation teardown. Test that a slow filesystem operation does not block an
   unrelated owner timer/request. Check Windows and Unix separately; no inferred
   qualification from compilation or one backend's results.
3. Add the bounded provider and optional factory lifecycle. Use a deterministic
   delayed/failing sink to test watermarks, capacity/byte limits, ordering,
   overlapping flush/stop calls, path reload while queued, sticky errors, disposal
   preconditions and cleanup of every provider. Validate bounded waiter state.
4. Extend FileLoggingIntro to await Stop and report failures/rejections. Measure
   owner latency, throughput, native copies and peak retained bytes versus the
   synchronous sample before claiming a performance benefit.
5. Then migrate Neo.Web to the asynchronous default only with awaited shutdown. Its current
   [Dispose](../../extensions/Neo.Web/src/Neo.Web/Neo/Web/WebApplication.rvn)
   synchronously disposes services, logging, then configuration. An awaited shutdown
   path must let service-disposal logs be admitted before stopping logging, retain
   configuration through the final capture, then dispose logging/configuration.
   Container-owned custom factories require explicit lifetime handling; do not
   silently advertise compatibility with synchronous DI disposal. This can be a
   bounded hosting followup; generic asynchronous DI disposal is not a prerequisite
   for the standalone consumer.

No code, bindings, public APIs or generated API snapshots are changed by this
proposal. No executable/performance tests were run for this source review.

## Primary sources

1. [.NET 10 Stream](https://github.com/dotnet/runtime/blob/v10.0.0/src/libraries/System.Private.CoreLib/src/System/IO/Stream.cs).
2. [.NET 10 FileMode](https://github.com/dotnet/runtime/blob/v10.0.0/src/libraries/System.Private.CoreLib/src/System/IO/FileMode.cs).
3. [.NET 10 FileStream](https://github.com/dotnet/runtime/blob/v10.0.0/src/libraries/System.Private.CoreLib/src/System/IO/FileStream.cs) and [OSFileStreamStrategy](https://github.com/dotnet/runtime/blob/v10.0.0/src/libraries/System.Private.CoreLib/src/System/IO/Strategies/OSFileStreamStrategy.cs).
4. [.NET 10 ConsoleLoggerProcessor](https://github.com/dotnet/runtime/blob/v10.0.0/src/libraries/Microsoft.Extensions.Logging.Console/src/ConsoleLoggerProcessor.cs).
5. [FileStream.FlushAsync](https://learn.microsoft.com/en-us/dotnet/api/system.io.filestream.flushasync?view=net-10.0).
6. [.NET 10 StreamWriter](https://github.com/dotnet/runtime/blob/v10.0.0/src/libraries/System.Private.CoreLib/src/System/IO/StreamWriter.cs).
7. [.NET 10 File.AppendAllTextAsync implementation](https://github.com/dotnet/runtime/blob/v10.0.0/src/libraries/System.Private.CoreLib/src/System/IO/File.cs).
8. [.NET 10 ILoggerProvider](https://github.com/dotnet/runtime/blob/v10.0.0/src/libraries/Microsoft.Extensions.Logging.Abstractions/src/ILoggerProvider.cs).
