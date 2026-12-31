//! Experimental, private macOS qualification path for one frozen framework dependency.
//! Keep source binding and constructor discovery in the ordinary loader.
use crate::{LoadedProgram, metadata::Function};
use sha2::{Digest, Sha256};
use std::{
    alloc::{GlobalAlloc, Layout, System},
    cell::RefCell,
    sync::atomic::{AtomicBool, AtomicU64, Ordering::Relaxed},
    time::Instant,
};

pub(crate) const MODULE: &str =
    "NeoMetadata_FA566E42DA73C41D0ED223A539A12D10E8367B0894994E7B5C2FF433E6686E17";
type Error = Box<dyn std::error::Error>;

static COUNT: AtomicBool = AtomicBool::new(false);
static FREED: AtomicU64 = AtomicU64::new(0);
static CALLS: AtomicU64 = AtomicU64::new(0);
static BYTES: AtomicU64 = AtomicU64::new(0);
// Diagnostic scopes are thread-local. Nested scopes charge only the innermost site.
thread_local! {static SITE: std::cell::Cell<usize> = const {std::cell::Cell::new(0)};}
thread_local! {static IDENTITY_ALLOC: std::cell::Cell<(u64,u64)> = const {std::cell::Cell::new((0,0))};}
pub(crate) fn identity_allocations() -> (u64, u64) {
    IDENTITY_ALLOC.get()
}
const SITES: usize = 8;
static SITE_CALLS: [AtomicU64; SITES] = [const { AtomicU64::new(0) }; SITES];
static SITE_BYTES: [AtomicU64; SITES] = [const { AtomicU64::new(0) }; SITES];
static BLOCKS: AtomicU64 = AtomicU64::new(0);
static INSTRUCTIONS: AtomicU64 = AtomicU64::new(0);
static CALLBACKS: AtomicU64 = AtomicU64::new(0);
pub(crate) struct Scope(Option<usize>);
impl Drop for Scope {
    fn drop(&mut self) {
        if let Some(previous) = self.0 {
            SITE.set(previous);
        }
    }
}
pub(crate) fn allocation_scope(site: usize) -> Scope {
    Scope(COUNT.load(Relaxed).then(|| SITE.replace(site)))
}
// Keep the coarse allocation groups recoverable by subdividing only their own scopes.
pub(crate) fn allocation_subscope(parent: usize, child: usize) -> Scope {
    static DETAIL: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    if COUNT.load(Relaxed)
        && *DETAIL.get_or_init(|| std::env::var_os("NEOCLR_WARM_ALLOC_DETAIL").is_some())
        && SITE.get() == parent
    {
        Scope(Some(SITE.replace(child)))
    } else {
        Scope(None)
    }
}
pub(crate) fn scalar_progress(blocks: usize, instructions: usize, callbacks: usize) {
    if COUNT.load(Relaxed) {
        if blocks != 0 {
            BLOCKS.fetch_add(blocks as u64, Relaxed);
            INSTRUCTIONS.fetch_add(instructions as u64, Relaxed);
        }
        if callbacks != 0 {
            CALLBACKS.fetch_add(callbacks as u64, Relaxed);
        }
    }
}
/// Sample cumulative allocator requests at workload milestones. The sampling
/// thread is enabled only in the standalone profiling executable.
pub fn start_sampling() {
    let sample = std::env::var_os("NEOCLR_QUALIFY").is_some();
    COUNT.store(
        sample || std::env::var_os("NEOCLR_FLOW_ALLOC").is_some(),
        Relaxed,
    );
    if sample {
        let mut signals = unsafe { std::mem::zeroed() };
        unsafe {
            libc::sigemptyset(&mut signals);
            libc::sigaddset(&mut signals, libc::SIGUSR1);
            // Set the mask before the runtime creates any worker threads.
            assert_eq!(
                libc::pthread_sigmask(libc::SIG_BLOCK, &signals, std::ptr::null_mut()),
                0
            );
        }
        std::thread::spawn(move || {
            loop {
                let mut signal = 0;
                if unsafe { libc::sigwait(&signals, &mut signal) } != 0 {
                    break;
                }
                crate::identity_audit::snapshot();
                crate::warm_profile::snapshot();
                eprintln!(
                    "SCALAR_PROGRESS {} {} {}",
                    BLOCKS.load(Relaxed),
                    INSTRUCTIONS.load(Relaxed),
                    CALLBACKS.load(Relaxed)
                );
                for i in 0..SITES {
                    eprintln!(
                        "ALLOC_SITE {i} {} {}",
                        SITE_CALLS[i].load(Relaxed),
                        SITE_BYTES[i].load(Relaxed)
                    );
                }
                eprintln!("HOST_ALLOC {} {}", CALLS.load(Relaxed), BYTES.load(Relaxed));
            }
        });
    }
}
pub struct Allocator;
fn count(n: usize) {
    if COUNT.load(Relaxed) {
        let site = SITE.try_with(|v| v.get()).unwrap_or(0);
        if site == 1 {
            let (calls, bytes) = IDENTITY_ALLOC.get();
            IDENTITY_ALLOC.set((calls + 1, bytes + n as u64));
        }
        SITE_CALLS[site].fetch_add(1, Relaxed);
        SITE_BYTES[site].fetch_add(n as u64, Relaxed);
        CALLS.fetch_add(1, Relaxed);
        BYTES.fetch_add(n as u64, Relaxed);
    }
}
unsafe impl GlobalAlloc for Allocator {
    unsafe fn alloc(&self, l: Layout) -> *mut u8 {
        count(l.size());
        unsafe { System.alloc(l) }
    }
    unsafe fn alloc_zeroed(&self, l: Layout) -> *mut u8 {
        count(l.size());
        unsafe { System.alloc_zeroed(l) }
    }
    unsafe fn realloc(&self, p: *mut u8, l: Layout, n: usize) -> *mut u8 {
        if COUNT.load(Relaxed) {
            FREED.fetch_add(l.size() as u64, Relaxed);
        }
        count(n);
        unsafe { System.realloc(p, l, n) }
    }
    unsafe fn dealloc(&self, p: *mut u8, l: Layout) {
        if COUNT.load(Relaxed) {
            FREED.fetch_add(l.size() as u64, Relaxed);
        }
        unsafe { System.dealloc(p, l) }
    }
}
fn cpu() -> u64 {
    let mut t = libc::timespec {
        tv_sec: 0,
        tv_nsec: 0,
    };
    assert_eq!(
        unsafe { libc::clock_gettime(libc::CLOCK_PROCESS_CPUTIME_ID, &mut t) },
        0
    );
    t.tv_sec as u64 * 1_000_000_000 + t.tv_nsec as u64
}
struct Meter(Instant, u64, u64, u64);
impl Meter {
    fn start() -> Self {
        Self(
            Instant::now(),
            cpu(),
            CALLS.load(Relaxed),
            BYTES.load(Relaxed),
        )
    }
    fn accumulate(self, total: &mut [u64; 4]) {
        total[0] += self.0.elapsed().as_nanos() as u64;
        total[1] += cpu() - self.1;
        total[2] += CALLS.load(Relaxed) - self.2;
        total[3] += BYTES.load(Relaxed) - self.3;
    }
    fn end(&self, name: &str) {
        eprintln!(
            "FLOW_COST {name} {} {} {} {}",
            self.0.elapsed().as_nanos(),
            cpu() - self.1,
            CALLS.load(Relaxed) - self.2,
            BYTES.load(Relaxed) - self.3
        );
    }
}
thread_local! { static LOADER:RefCell<Option<Meter>>=const{RefCell::new(None)}; }
pub struct Session;
impl Drop for Session {
    fn drop(&mut self) {
        LOADER.take();
    }
}

pub fn start_validation() {
    if std::env::var_os("NEOCLR_FLOW_TRIAL").is_some() {
        LOADER.replace(Some(Meter::start()));
    }
}

pub fn verify(program: &LoadedProgram) -> Result<(), Error> {
    let Some(loader) = LOADER.take() else {
        program.verify().map_err(|error| error.to_string())?;
        return Ok(());
    };
    loader.end("original_scope");
    let time = Meter::start();
    let report = program.verify().map_err(|error| error.to_string())?;
    time.end("typed");
    let mut h = Sha256::new();
    for r in &report.functions {
        h.update(serde_json::to_vec(&(
            &r.definition,
            r.function_index,
            &r.name,
            &r.owner,
            &r.parameters,
            r.instance,
            r.maximum_stack,
            r.reachable_instructions,
        ))?);
    }
    eprintln!("FLOW_REPORT {:x}", h.finalize());
    Ok(())
}

pub(crate) struct RowMeter(Meter, u64);
impl RowMeter {
    pub(crate) fn start() -> Self {
        Self(Meter::start(), FREED.load(Relaxed))
    }
    pub(crate) fn end(self, source: &str, phase: &str) {
        let freed = FREED.load(Relaxed) - self.1;
        let mut a = [0; 4];
        self.0.accumulate(&mut a);
        eprintln!(
            "SOURCE_PHASE {source} {phase} {} {} {} {} {}",
            a[0],
            a[1],
            a[2],
            a[3],
            a[3] as i64 - freed as i64
        );
    }
}
thread_local! {
    static DETAIL: std::cell::Cell<bool> = const {std::cell::Cell::new(false)};
    static RESOLUTION: RefCell<[[u64;5];3]> = const {RefCell::new([[0;5];3])};
    static CLONE_DETAIL: std::cell::Cell<bool> = const {std::cell::Cell::new(false)};
}
#[derive(Clone, Copy, Default)]
pub(crate) enum IdentityPolicy {
    #[default]
    Full,
    Project,
    Audit,
}

thread_local! {
    static POLICY: std::cell::Cell<IdentityPolicy> = const {std::cell::Cell::new(IdentityPolicy::Full)};
    static CALL_COUNTS: RefCell<[u64;4]> = const {RefCell::new([0;4])};
}
pub(crate) fn identity_policy() -> IdentityPolicy {
    POLICY.get()
}
pub(crate) fn with_identity_policy<T>(
    policy: IdentityPolicy,
    source: &str,
    run: impl FnOnce() -> T,
) -> T {
    struct Restore(IdentityPolicy);
    impl Drop for Restore {
        fn drop(&mut self) {
            POLICY.set(self.0);
        }
    }
    let guard = Restore(POLICY.replace(policy));
    let value = run();
    drop(guard);
    let [borrowed, owned, failed, clones] = CALL_COUNTS.take();
    if DETAIL.get() {
        eprintln!("IDENTITY_COUNTS {source} {borrowed} {owned} {failed} {clones}");
    }
    value
}
pub(crate) fn identity_result(slot: usize) {
    if DETAIL.get() {
        CALL_COUNTS.with_borrow_mut(|n| n[slot] += 1);
    }
}

pub(crate) struct CloneScope;
impl CloneScope {
    pub(crate) fn begin(on: bool) -> Self {
        CLONE_DETAIL.set(on);
        Self
    }
}
impl Drop for CloneScope {
    fn drop(&mut self) {
        CLONE_DETAIL.set(false);
    }
}
pub(crate) fn clone_for_mapping(row: &Function) -> Function {
    let _scope = allocation_subscope(3, 4);
    identity_result(3);
    if CLONE_DETAIL.get() {
        record_operation(2, || row.clone())
    } else {
        row.clone()
    }
}
pub(crate) fn detail(on: bool) {
    DETAIL.set(on);
}
pub(crate) fn measured_resolution<T>(kind: usize, resolve: impl FnOnce() -> T) -> T {
    if !DETAIL.get() {
        return resolve();
    }
    record_operation(kind, resolve)
}
fn record_operation<T>(kind: usize, resolve: impl FnOnce() -> T) -> T {
    let timer = Meter::start();
    let result = resolve();
    let mut a = [0; 4];
    timer.accumulate(&mut a);
    RESOLUTION.with_borrow_mut(|r| {
        r[kind][0] += 1;
        for (sum, n) in r[kind][1..].iter_mut().zip(a) {
            *sum += n;
        }
    });
    result
}
pub(crate) fn finish_resolution(source: &str) {
    detail(false);
    for (kind, a) in RESOLUTION.take().into_iter().enumerate() {
        eprintln!(
            "SOURCE_RESOLVE {source} {kind} {} {} {} {} {}",
            a[0], a[1], a[2], a[3], a[4]
        );
    }
}
