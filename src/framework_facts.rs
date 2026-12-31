//! Experimental, private macOS qualification path for one frozen framework dependency.
//! Keep source binding and constructor discovery in the ordinary loader.
use crate::{
    Fault, LoadedProgram, Module,
    metadata::{Function, Instruction as Op, Type},
    verifier::FunctionVerification,
};
use sha2::{Digest, Sha256};
use std::{
    alloc::{GlobalAlloc, Layout, System},
    cell::RefCell,
    fs,
    io::{Read, Write},
    os::unix::fs::{MetadataExt, OpenOptionsExt},
    path::PathBuf,
    sync::atomic::{AtomicBool, AtomicU64, Ordering::Relaxed},
    time::Instant,
};

pub(crate) const MODULE: &str =
    "NeoMetadata_FA566E42DA73C41D0ED223A539A12D10E8367B0894994E7B5C2FF433E6686E17";
const MAGIC: &[u8; 8] = b"NCFLOW01";
const HEADER: usize = 8 + 4 + 4 + 32 + 32;
const ROW: usize = 4 + 32 + 32 + 2 + 2;
const LIMIT: usize = 1024 * 1024;
type Error = Box<dyn std::error::Error>;

static COUNT: AtomicBool = AtomicBool::new(false);
static FREED: AtomicU64 = AtomicU64::new(0);
static CALLS: AtomicU64 = AtomicU64::new(0);
static BYTES: AtomicU64 = AtomicU64::new(0);
pub struct Allocator;
fn count(n: usize) {
    if COUNT.load(Relaxed) {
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
        if COUNT.load(Relaxed) { FREED.fetch_add(l.size() as u64, Relaxed); }
        count(n);
        unsafe { System.realloc(p, l, n) }
    }
    unsafe fn dealloc(&self, p: *mut u8, l: Layout) {
        if COUNT.load(Relaxed) { FREED.fetch_add(l.size() as u64, Relaxed); }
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
#[derive(Clone, Copy)]
struct Fact {
    row: u32,
    method: [u8; 32],
    callee: [u8; 32],
    stack: u16,
    reachable: u16,
}
struct Trial {
    dir: Option<PathBuf>,
    header: Vec<u8>,
    facts: Vec<Fact>,
    next: Vec<Fact>,
    hits: [usize; 2],
    misses: usize,
    witness_cost: [u64; 4],
    eligible_analysis: [u64; 4],
}
thread_local! { static TRIAL:RefCell<Option<Trial>>=const{RefCell::new(None)}; }

// Codegen serializes sessions. Clear even when decoding or original binding fails.
pub struct Session;
impl Drop for Session {
    fn drop(&mut self) {
        TRIAL.take();
        LOADER.take();
        COUNT.store(false, Relaxed);
    }
}
pub fn begin(image: &[u8]) {
    let Some(mode) = std::env::var_os("NEOCLR_FLOW_TRIAL") else {
        return;
    };
    COUNT.store(std::env::var_os("NEOCLR_FLOW_ALLOC").is_some(), Relaxed);
    let time = Meter::start();
    let dir = (mode != "direct").then(|| PathBuf::from(mode));
    let mut header = Vec::new();
    if dir.is_some() {
        header.extend(MAGIC);
        header.extend(1u32.to_le_bytes()); // runtime contract
        header.extend(1u32.to_le_bytes()); // verifier and evidence format
        let image_time = Meter::start();
        header.extend(Sha256::digest(image));
        image_time.end("dependency_hash"); // same bytes as decoder
        // This stand-alone probe measures the conservative cost of identifying the
        // actual executable. Failure to establish its identity disables reuse.
        let exe_time = Meter::start();
        let exe = std::env::current_exe().and_then(fs::read);
        let Ok(bytes) = exe else { return };
        header.extend(Sha256::digest(bytes));
        exe_time.end("verifier_hash");
    }
    time.end("identity");
    TRIAL.replace(Some(Trial {
        dir,
        header,
        facts: vec![],
        next: vec![],
        hits: [0; 2],
        misses: 0,
        witness_cost: [0; 4],
        eligible_analysis: [0; 4],
    }));
}
fn load(t: &mut Trial) -> Result<&'static str, Error> {
    let dir = t.dir.as_ref().unwrap();
    let meta = fs::symlink_metadata(dir)?;
    if !meta.is_dir() || meta.uid() != unsafe { libc::geteuid() } || meta.mode() & 0o077 != 0 {
        return Err("flow artifact directory must be private and owned".into());
    }
    let file = match fs::OpenOptions::new()
        .read(true)
        .custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK)
        .open(dir.join("facts"))
    {
        Ok(f) => f,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok("absent"),
        Err(e) => return Err(e.into()),
    };
    let m = file.metadata()?;
    if !m.is_file() || m.uid() != meta.uid() || m.mode() & 0o077 != 0 {
        return Err("unexpected artifact ownership or permissions".into());
    }
    let mut data = Vec::new();
    file.take((LIMIT + 1) as u64).read_to_end(&mut data)?;
    if data.len() > LIMIT || data.len() < HEADER + 32 || (data.len() - HEADER - 32) % ROW != 0 {
        return Ok("invalid");
    }
    let (data, stamp) = data.split_at(data.len() - 32);
    if Sha256::digest(data).as_slice() != stamp {
        return Ok("invalid");
    }
    if data[..HEADER] != t.header {
        return Ok("incompatible");
    }
    for r in data[HEADER..].chunks_exact(ROW) {
        let row = u32::from_le_bytes(r[..4].try_into()?);
        if t.facts.last().is_some_and(|prior| prior.row >= row) {
            t.facts.clear();
            return Ok("invalid");
        }
        t.facts.push(Fact {
            row,
            method: r[4..36].try_into()?,
            callee: r[36..68].try_into()?,
            stack: u16::from_le_bytes(r[68..70].try_into()?),
            reachable: u16::from_le_bytes(r[70..72].try_into()?),
        });
    }
    Ok("compatible")
}
fn store(t: &mut Trial) -> Result<(), Error> {
    t.next.sort_by_key(|r| r.row);
    let mut data = t.header.clone();
    for r in &t.next {
        data.extend(r.row.to_le_bytes());
        data.extend(r.method);
        data.extend(r.callee);
        data.extend(r.stack.to_le_bytes());
        data.extend(r.reachable.to_le_bytes());
    }
    data.extend(Sha256::digest(&data));
    let dir = t.dir.as_ref().unwrap();
    let temp = dir.join(format!(".facts-{}", std::process::id()));
    let mut f = fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .mode(0o600)
        .open(&temp)?;
    let result = f
        .write_all(&data)
        .and_then(|_| fs::rename(&temp, dir.join("facts")));
    if result.is_err() {
        let _ = fs::remove_file(temp);
    }
    result?;
    Ok(())
}

thread_local! { static LOADER:RefCell<Option<Meter>>=const{RefCell::new(None)}; }
pub fn start_validation() {
    if TRIAL.with_borrow(Option::is_some) {
        LOADER.replace(Some(Meter::start()));
    }
}

pub fn verify(program: &LoadedProgram) -> Result<(), Error> {
    if TRIAL.with_borrow(Option::is_none) {
        program.verify().map_err(|e| e.to_string())?;
        return Ok(());
    }
    if let Some(loader) = LOADER.take() {
        loader.end("original_scope");
    }
    let load_time = Meter::start();
    let status = TRIAL.with_borrow_mut(|trial| {
        let t = trial.as_mut().unwrap();
        if t.dir.is_some() {
            match load(t) {
                Ok(status) => status,
                Err(_) => {
                    t.dir = None;
                    t.facts.clear();
                    "unavailable"
                }
            }
        } else {
            "direct"
        }
    });
    load_time.end("load");
    let time = Meter::start();
    let report = program.verify().map_err(|e| e.to_string());
    time.end("typed");
    let mut t = TRIAL.take().unwrap();
    let report = report?;
    // Compare the entire ordered report with direct verification in the harness.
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
    eprintln!(
        "FLOW_WITNESS {} {} {} {}",
        t.witness_cost[0], t.witness_cost[1], t.witness_cost[2], t.witness_cost[3]
    );
    eprintln!(
        "FLOW_ELIGIBLE {} {} {} {}",
        t.eligible_analysis[0],
        t.eligible_analysis[1],
        t.eligible_analysis[2],
        t.eligible_analysis[3]
    );
    let write = Meter::start();
    if t.dir.is_some() && (status != "compatible" || t.misses > 0) {
        if let Err(e) = store(&mut t) {
            eprintln!("FLOW_STORE_UNAVAILABLE {e}");
        }
    }
    write.end("publish");
    eprintln!(
        "FLOW_FACTS {status} {} {} {} {} {} {}",
        t.hits[0],
        t.hits[1],
        t.misses,
        t.next.len(),
        (t.next.capacity() + t.facts.capacity()) * std::mem::size_of::<Fact>(),
        std::mem::size_of::<Fact>()
    );
    COUNT.store(false, Relaxed);
    Ok(())
}

fn scalar(t: &Type) -> bool {
    matches!(
        t,
        Type::Void | Type::Boolean | Type::String | Type::Int32 | Type::Int64 | Type::Double
    )
}
// This whitelist bounds the *dependencies* of a successful ordinary flow proof.
// The verifier remains authoritative on every miss and every failed guard.
fn witness(module: &Module, f: &Function) -> Option<([u8; 32], [u8; 32])> {
    if f.instance
        || !f.generic_parameters.is_empty()
        || !f.locals.is_empty()
        || !f.generic_constraints.is_empty()
        || !f.parameters.iter().all(scalar)
        || !scalar(&f.returns)
        || f.function_type.is_some()
        || f.parameters.len() > 8
        || f.body.len() > 12
        || !matches!(f.body.last(), Some(Op::Return))
    {
        return None;
    }
    let mut target = None;
    for (pc, op) in f.body[..f.body.len() - 1].iter().enumerate() {
        match op {
            Op::Arg(_) | Op::Int(_) | Op::Int64(_) | Op::Bool(_) | Op::String(_) | Op::Void => (),
            Op::Call(c)
                if pc + 2 == f.body.len()
                    && !c.instance
                    && c.generic_arguments.is_empty()
                    && c.parameters.iter().all(scalar) =>
            {
                target = Some(c);
            }
            _ => return None,
        }
    }
    let mut callee = [0; 32];
    // Normalized scalar signatures have no ancestry/variance/field-layout read.
    // Requiring exact stack storage types prevents reference/assignability proofs.
    let pushed: Vec<_> = f
        .body
        .iter()
        .take_while(|op| !matches!(op, Op::Call(_) | Op::Return))
        .map(|op| match op {
            Op::Arg(i) => f.parameters.get(*i),
            Op::Int(_) => Some(&Type::Int32),
            Op::Int64(_) => Some(&Type::Int64),
            Op::Bool(_) => Some(&Type::Boolean),
            Op::Void => Some(&Type::Void),
            Op::String(_) => Some(&Type::String),
            _ => None,
        })
        .collect::<Option<_>>()?;
    if let Some(c) = target {
        if !pushed.into_iter().eq(c.parameters.iter()) {
            return None;
        }
        let def = crate::vm::resolve(module, c).ok()?;
        if def.definition.is_none()
            || def.instance
            || def.function_type.is_some()
            || def.returns != f.returns
            || def.no_result != f.no_result
        {
            return None;
        }
        callee = Sha256::digest(crate::entry_tier::identity_and_abi(&def)).into();
    } else if f.no_result {
        if !pushed.is_empty() {
            return None;
        }
    } else if pushed.as_slice() != [&f.returns] {
        return None;
    }
    Some((Sha256::digest(serde_json::to_vec(f).ok()?).into(), callee))
}
pub(crate) fn flow(
    module: &Module,
    index: usize,
    f: &Function,
    fresh: impl FnOnce() -> Result<FunctionVerification, Fault>,
) -> Result<FunctionVerification, Fault> {
    let Some(id) = f.definition.as_ref().filter(|id| id.module == MODULE) else {
        return fresh();
    };
    TRIAL.with_borrow_mut(|trial| {
        let Some(t) = trial.as_mut().filter(|t| t.dir.is_some()) else {
            return fresh();
        };
        let cost = COUNT.load(Relaxed).then(Meter::start);
        let evidence = witness(module, f);
        if let Some(m) = cost {
            m.accumulate(&mut t.witness_cost);
        }
        let Some((method, callee)) = evidence else {
            return fresh();
        };
        let prior = t
            .facts
            .binary_search_by_key(&id.index, |r| r.row)
            .ok()
            .map(|i| t.facts[i]);
        let pushes = f.body.len() - 1 - usize::from(callee != [0; 32]);
        let max_stack = pushes.max(usize::from(!f.no_result));
        if let Some(r) = prior.filter(|r| {
            r.method == method
                && r.callee == callee
                && usize::from(r.stack) == max_stack
                && usize::from(r.reachable) == f.body.len()
        }) {
            t.hits[usize::from(callee != [0; 32])] += 1;
            t.next.push(r);
            return Ok(FunctionVerification {
                definition: f.definition.clone(),
                function_index: index,
                name: f.name.clone(),
                owner: f.owner.clone(),
                parameters: f.parameters.clone(),
                instance: f.instance,
                maximum_stack: r.stack as usize,
                reachable_instructions: r.reachable as usize,
            });
        }
        let cost = COUNT.load(Relaxed).then(Meter::start);
        let r = fresh()?;
        if let Some(cost) = cost {
            cost.accumulate(&mut t.eligible_analysis);
        }
        t.misses += 1;
        t.next.push(Fact {
            row: id.index,
            method,
            callee,
            stack: r.maximum_stack.try_into().expect("bounded body"),
            reachable: r.reachable_instructions.try_into().expect("bounded body"),
        });
        Ok(r)
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn changing_a_callee_identity_invalidates_a_forwarding_fact() {
        let mut m = crate::assemble(".module Probe\n.entry Run\n.function Echo(Int32 x) -> Int32\nldarg x\nret\n.end\n.function Run() -> Int32\nldc.i4 1\ncall Echo(Int32)\nret\n.end").unwrap();
        m.normalize_definition_ids().unwrap();
        let original = witness(&m, &m.functions[1]).unwrap();
        m.functions[0].definition.as_mut().unwrap().index = 27;
        let rebound = witness(&m, &m.functions[1]).unwrap();
        assert_eq!(original.0, rebound.0);
        assert_ne!(original.1, rebound.1);
        m.functions[0].returns = Type::Int64;
        assert!(witness(&m, &m.functions[1]).is_none());
    }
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
