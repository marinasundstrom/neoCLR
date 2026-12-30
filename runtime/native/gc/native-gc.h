#ifndef NEOCLR_NATIVE_GC_H
#define NEOCLR_NATIVE_GC_H
#ifdef NEOCLR_DIAGNOSTICS
#include "../diagnostics/attach.h"
#endif
#include "../memory/text-arena.h"
#include "root-probe.h"
/* Private nonmoving heap in the caller buffer. No malloc, external runtime or
 * arbitrary native-stack scan. All entry/arena lifetime restrictions still apply. */
enum { NEOCLR_GC_TEXT = 1, NEOCLR_GC_OBJECT = 2, NEOCLR_GC_BYTES = 3, NEOCLR_GC_STRINGS = 4, NEOCLR_GC_RECORDS = 5, NEOCLR_GC_INTERN = 6 };
/* The upper word identifies the closed array backing. Tagged references
 * occupy one lane. Tagged multi-lane records have a distinct storage tag.
 * Untagged records retain the original layout for any supported width. */
static inline int neoclr_record_array_layout_valid(uint64_t tag, uint64_t length,
    uint64_t lanes, uint64_t bytes) {
    uint64_t owner = tag >> 32;
    if (owner > NEOCLR_NATIVE_TYPE_LIMIT || !lanes || lanes > NEOCLR_NATIVE_LAYOUT_LANES ||
        bytes < 24 || length > 65536 || length > (bytes - 24) / (lanes * 8 + 1)) return 0;
    uint32_t kind = owner && lanes > 1 ? UINT32_C(0x80000007) : UINT32_C(0x80000005);
    return (uint32_t)tag == kind;
}
/* Experimental exclusive allocation scope, one per native thread. Acquire only
 * an empty arena; release on the same thread before resetting/freeing it.
 * While acquired, only this runtime may change descriptors, data/capacity/used.
 * Native helpers may access admitted payloads but must not overwrite headers.
 * No cross-thread arena operations or ownership handoff are permitted.
 * Allocation and cached exact-base admission may omit full-heap validation;
 * cache misses, GC and release still validate. Reclaimed positive entries are
 * revoked before reuse; release clears all entries. Interior/forged pointers
 * are never inserted.
 * Scope storage is thread-local, not part of the context/compiler ABI. External
 * arenas outside this scope retain complete checked allocation semantics.
 * Release clears the scope even when it reports corruption (without repairing it). */
int32_t neoclr_gc_heap_acquire_v1(neoclr_aot_text_arena *);
int32_t neoclr_gc_heap_release_v1(neoclr_aot_text_arena *);
typedef struct {
    uint64_t collections, allocations, reclaimed_allocations, reclaimed_bytes;
} neoclr_gc_statistics;
/* Opt-in collector diagnostics. Timers are compiled out unless NEOCLR_GC_PROFILE
 * is defined; separate from the experimental heap/context layout. Cumulative,
 * thread-local and inclusive of validation/mark/sweep, including failed attempts. */
#define NEOCLR_GC_PAUSE_BUCKETS 64
/* Bucket i covers [2^i, 2^(i+1)-1] ns; bucket 0 also includes zero.
 * Live bytes count requested payload, excluding headers/padding/free spans.
 * Peaks are across contexts on this thread since reset, not summed heaps. */
typedef struct {
    uint64_t attempts, nanoseconds, maximum_nanoseconds;
    uint64_t failures, allocated_bytes, peak_arena_used;
    uint64_t live_bytes, live_blocks, peak_live_bytes;
    uint64_t pause_buckets[NEOCLR_GC_PAUSE_BUCKETS];
} neoclr_gc_profile;
neoclr_gc_profile neoclr_gc_profile_v1(void);
/* Reset diagnostics only, between operations; never changes heap/GC state.
 * Disabled builds return zero diagnostics and reset is a no-op. */
void neoclr_gc_profile_reset_v1(void);
/* Opt-in origin diagnostics: requests on the calling native thread, not completed
 * collections. Worker delegation may collect elsewhere; direct conditional/participant
 * entries bypass these origins. Counts include failed dispatches. Disabled builds
 * return zero and allocate no trigger TLS. Reset only between operations; it never
 * changes pacing or heap state. */
enum {
    NEOCLR_GC_TRIGGER_DIRECT, NEOCLR_GC_TRIGGER_IDLE, NEOCLR_GC_TRIGGER_PRESSURE,
    NEOCLR_GC_TRIGGER_MANAGED, NEOCLR_GC_TRIGGER_CONTEXT, NEOCLR_GC_TRIGGER_EPOCH,
    NEOCLR_GC_TRIGGER_ALLOCATION, NEOCLR_GC_TRIGGER_PUBLICATION, NEOCLR_GC_TRIGGER_COUNT
};
typedef struct {
    uint64_t requests[NEOCLR_GC_TRIGGER_COUNT], failures[NEOCLR_GC_TRIGGER_COUNT];
} neoclr_gc_trigger_profile;
neoclr_gc_trigger_profile neoclr_gc_trigger_profile_v1(void);
void neoclr_gc_trigger_profile_reset_v1(void);

/* Private lookup diagnostics, enabled with NEOCLR_GC_PROFILE. Counts are
 * cumulative per native thread, including failed operations. Reset only between
 * operations; it never changes caches, heap state or ordinary statistics. */
typedef struct {
    uint64_t base_calls, base_cache_hits, base_walks, base_spans;
    uint64_t index_build_spans, index_queries, index_outside, index_probes;
    uint64_t mark_candidates, payload_matches, newly_marked, object_words;
} neoclr_gc_lookup_profile;
neoclr_gc_lookup_profile neoclr_gc_lookup_profile_v1(void);
void neoclr_gc_lookup_profile_reset_v1(void);
/* Explicit managed collection uses the current published root chain. */
int32_t neoclr_gc_collect_managed_v1(neoclr_aot_context *, void *output);
/* Private current logical-stack capture; names are immutable current-image text.
 * Caller supplies complete published roots. One output allocation may collect/retry
 * when the top frame belongs to this context (or the host is quiescent). Capturing
 * an ancestor context under a foreign top frame stays noncollecting. Returns owned
 * text; output publishes only on success and Fault state is unchanged. */
int32_t neoclr_stack_trace_capture_v1(int32_t skip, neoclr_aot_context *,
    const neoclr_aot_text **output, const neoclr_aot_text *const *names, uint32_t count);
/* Private thread-affine strong handles for future host-held callbacks/buffers.
 * Context, buffer and creating thread must remain alive until every handle is released.
 * Only null or an untagged live allocation base in that context is admitted.
 * No allocation/collection/reentry occurs in these operations; outputs are atomic on failure.
 * Limits are per native thread, shared across contexts. Handles are never reused.
 * This does not permit cross-thread context use or extend an entry/arena lifetime. */
#define NEOCLR_GC_HOST_ROOT_LIMIT 256
int32_t neoclr_gc_host_root_create_v1(neoclr_aot_context *context, void *value, uint64_t *output);
/* Private dependent handle: nonnull live owner retains value only while owner
 * is independently reachable. Participates in every collection, including stack
 * safepoints. On owner death, pointers clear before sweep; read/callback/replace
 * then reject without changing outputs. Release remains required and valid.
 * Same thread/context/quota rules as strong handles. Reading does not strengthen
 * ownership: callback dispatch rejects dependent handles. Read and create a
 * strong handle without an intervening collection before dispatch. Replacing a live value preserves its original owner.
 * No managed cleanup runs. Ordinary strong handles are unchanged. */
int32_t neoclr_gc_host_root_create_owned_v1(neoclr_aot_context *, void *owner,
    void *value, uint64_t *output);
int32_t neoclr_gc_host_root_replace_v1(neoclr_aot_context *context, uint64_t handle, void *value);
int32_t neoclr_gc_host_root_read_v1(neoclr_aot_context *context, uint64_t handle, void **output);
int32_t neoclr_gc_host_root_release_v1(neoclr_aot_context *context, uint64_t handle);
/* Private native resource ownership (not guest finalization). Registration is
 * caller-owned, zero-initialized and stable until release. It does not root owner.
 * On successful collection of owner, or explicit release, unlink/clear first,
 * then call cleanup exactly once. Cleanup may free the registration itself.
 * Cleanup must not perform I/O, call managed code, allocate in the managed heap,
 * reenter runtime services or fail. This is a trusted adapter contract.
 * Context and creating thread must outlive every registration. Before discarding
 * an arena, adapters explicitly release their records; entry reset rejects live
 * registrations. No callbacks run on failed tracing. Up to 1024 per context. */
typedef struct neoclr_gc_resource {
    neoclr_aot_context *context;
    void *owner, *state;
    void (*cleanup)(void *);
    struct neoclr_gc_resource *next;
} neoclr_gc_resource;
int32_t neoclr_gc_resource_attach_v1(neoclr_aot_context *, void *owner,
    neoclr_gc_resource *, void *state, void (*cleanup)(void *));
int32_t neoclr_gc_resource_release_v1(neoclr_aot_context *, neoclr_gc_resource *);
/* Called after an ordinary entry unwinds. Interned values remain ordinary managed
 * values, but the completed invocation no longer owns permanent intern roots.
 * Bootstrap/callback hosting keeps its context live and does not call this hook. */
int32_t neoclr_gc_complete_invocation_v1(neoclr_aot_context *);
/* Entry reset is forbidden while this thread holds roots or guest frames for the context. */
int32_t neoclr_gc_entry_check_v1(neoclr_aot_context *context);
/* Quiescent exclusive ownership check. The supplied distinct handles must be
 * exactly this thread's complete root set for the context; no mutation occurs. */
int32_t neoclr_gc_owned_roots_check_v1(neoclr_aot_context *, const uint64_t *, uint32_t);
/* Private dispatcher admission: quiescent, fault-free context and rooted Function
 * descriptor. Output remains unchanged on rejection. Context belongs to one image. */
int32_t neoclr_gc_callback_read_v1(neoclr_aot_context *context, uint64_t handle, void **output);
/* Generated only for images with bound fn<Void> targets. Does not reset the heap,
 * release the root, or clear a prior fault. Host failures return 3 without a guest fault. */
int32_t neoclr_invoke_void_callback_v1(uint64_t handle, neoclr_aot_context *context);
/* Private adapter borrow validation: exact live allocation base in this context.
 * Outputs publish only on success; no roots, allocation or collection. */
int32_t neoclr_gc_allocation_info_v1(neoclr_aot_context *, const void *,
    uint64_t *bytes, uint32_t *kind);
#ifdef NEOCLR_GC_ALLOCATION_DISPATCH
/* Private owner-service adapter. Dispatch occurs before inspecting the arena.
 * The callback must preserve non-collecting allocation semantics and output-on-
 * success behavior. Caller supplies a valid output pointer; service coordinates
 * arena lifetime and all allocation/sweep access. No shared-heap admission.
 * Successful callbacks also return the authoritative post-allocation used extent
 * for requester-local profiling. Use the storage primitive on the service thread
 * to avoid double-counting; public allocation attributes pacing to the requester.
 */
typedef int32_t (*neoclr_gc_allocation_dispatch)(neoclr_aot_text_arena *, uint64_t, uint32_t, void **, uint64_t *);
extern _Thread_local neoclr_gc_allocation_dispatch neoclr_gc_allocation_dispatch_hook;
/* Owner-service operation only: checked allocation, no dispatch, collection or
 * accounting. Exactly one public requester accounts for each successful call. */
int32_t neoclr_gc_allocate_dispatch_storage_v1(neoclr_aot_text_arena *, uint64_t, uint32_t, void **);
#endif
/* Allocation never collects; output is published only on success.
 * Successful storage is fully zeroed, including reused payload and padding.
 * Constructors may rely on this guarantee; non-GC arena reservation differs. */
int32_t neoclr_gc_allocate_v1(neoclr_aot_text_arena *arena, uint64_t bytes,
                             uint32_t kind, void **output);
/* Private opt-in admission: try allocation, collect once on recoverable arena
 * exhaustion, then retry that allocation only. Output publishes only on success.
 * boundary must be the current complete root chain (and match this context), or
 * NULL in a quiescent host. The caller MUST publish all live operands and native
 * temporaries in frame storage or host roots before calling. Identity checks do
 * not prove root completeness. Returned storage must be rooted before another
 * collecting call. No reentry/concurrency or calls from resource cleanup.
 * The arena-only allocator above remains non-collecting. No helper/compiler path
 * is implicitly opted in by adding this internal contract. */
int32_t neoclr_gc_allocate_rooted_v1(neoclr_aot_context *, const neoclr_probe_frame *,
    uint64_t bytes, uint32_t kind, void **output);
/* Same admission contract, plus up to 16 borrowed managed values/temporaries
 * protected for this allocation attempt. Values may be null, image literals or
 * interior pointers. The caller must publish the returned result before another
 * collecting operation. This does not protect other native caller temporaries. */
int32_t neoclr_gc_allocate_rooted_values_v1(neoclr_aot_context *, const neoclr_probe_frame *,
    const void *const *, uint32_t count, uint64_t bytes, uint32_t kind, void **output);
/* Only at a complete compiler root boundary, or quiescent host with no guest
 * frames. Root addresses are observed, never rewritten. No reentry/concurrency
 * on this context. Service temporaries must not be live at a collection boundary. */
int32_t neoclr_gc_collect_v1(neoclr_aot_context *context, const neoclr_probe_frame *head);
/* Private collector experiment, not a registration or stable host ABI.
 * Entries retain value only when owner is independently marked. Both pointers
 * must be null, or owner must be a live allocation base and value null/live in
 * this context. Values may point back to owners without keeping a cycle alive.
 * Up to NEOCLR_GC_HOST_ROOT_LIMIT entries; graph/array mutation and reentry are
 * forbidden throughout collection. On success, dead entries are cleared before
 * their allocations are reclaimed; retained is the result of this collection.
 * On failure entries are unchanged. Ordinary strong/parked roots still apply. */
typedef struct {
    void *owner, *value;
    int32_t retained;
} neoclr_gc_conditional_root;
/* Private opt-in generated-boundary policy; explicit/idle collection bypass it.
 * Caller must publish a complete current root boundary. */
int32_t neoclr_gc_idle_v1(neoclr_aot_context *, const neoclr_probe_frame *);
int32_t neoclr_gc_boundary_v1(neoclr_aot_context *, const neoclr_probe_frame *);
/* Private root-probe handoff only: nonnull boundary has just been verified as
 * this thread's current head. No guest execution, root mutation or collection
 * may intervene. General native callers must use the checked boundary above. */
int32_t neoclr_gc_published_boundary_v1(neoclr_aot_context *, const neoclr_probe_frame *);
int32_t neoclr_gc_collect_conditional_v1(neoclr_aot_context *,
    const neoclr_probe_frame *, neoclr_gc_conditional_root *, uint32_t);
/* Private conditional parked-stack registration. Park the active chain only if
 * all frames belong to context and owner is a nonnull live allocation base.
 * Record and frames remain native caller-owned until resume/discard; no collection
 * or allocation here. Failure preserves both the record and active chain.
 * Every collection traces these frames only after the owner becomes reachable.
 * On expiration, the collector clears head/owner and sets expired before sweeping.
 * Expired records cannot resume and still block entry reset until discarded.
 * No cleanup callback runs: the caller must discard and release native resources.
 * This neither weakens host callback handles nor changes ordinary parked stacks. */
int32_t neoclr_gc_roots_park_owned_v1(neoclr_aot_context *, void *, neoclr_parked_roots *);
/* Thread-local cumulative diagnostics across contexts/entries, not heap state. */
neoclr_gc_statistics neoclr_gc_statistics_v1(void);
/* Per-entry strong String pool: 4096 entries / 1 MiB UTF-8 payload, matching
 * interpreter defaults. Hits remain available at quota. No collection/reentry.
 * Failure preserves output; reset at the next admitted entry releases the pool. */
int32_t neoclr_string_intern_rooted_v1(const neoclr_aot_text *, neoclr_aot_text_arena *,
    const neoclr_aot_text **);
int32_t neoclr_string_intern_v1(const neoclr_aot_text *text, neoclr_aot_text_arena *arena,
                               const neoclr_aot_text **output);
/* Private entry-pump reader: the owner must validate its saved suspension boundary. */
int32_t neoclr_gc_callback_read_suspended_v1(neoclr_aot_context *, uint64_t, void **, const neoclr_probe_frame *);
/* Root capture input; independent of collector/worker admission. */
typedef struct { neoclr_aot_context *context; const neoclr_probe_frame *frames; } neoclr_gc_participant;
#ifdef NEOCLR_WORKER_GC
/* Private synchronous worker collector attachment. Caller coordinates all
 * participants, whose frames/diagnostics remain paused for the whole collection.
 * Foreign TLS roots/resources are not enumerated by this contract. */
typedef int32_t (*neoclr_gc_worker_collector)(neoclr_aot_context *, const neoclr_probe_frame *);
typedef void (*neoclr_gc_worker_boundary)(neoclr_aot_context *, const neoclr_probe_frame *, unsigned);
extern _Thread_local neoclr_gc_worker_collector neoclr_gc_worker_collect_hook;
extern _Thread_local neoclr_gc_worker_boundary neoclr_gc_worker_boundary_hook;
int32_t neoclr_gc_collect_participants_v1(neoclr_aot_context *, const neoclr_probe_frame *,
    const neoclr_gc_participant *, unsigned);
int32_t neoclr_gc_worker_roots_check_v1(neoclr_aot_context *, uint64_t);
void neoclr_gc_worker_stack_roots_v1(neoclr_probe_frame *, uint32_t, const uint64_t *, uint32_t,
    const char *, uint32_t, uint32_t);
#endif
#endif
