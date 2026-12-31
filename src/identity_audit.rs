//! Diagnostic only. Snapshot windows reset at the benchmark's SIGUSR1 boundary.
use crate::metadata::{Function, MemberId};
use std::{
    cell::RefCell,
    collections::{BTreeMap, HashMap, HashSet},
    sync::{Mutex, OnceLock},
};

#[derive(Default)]
struct Row {
    requests: u64,
    generic: u64,
    calls: u64,
    bytes: u64,
    cpu_ns: u64,
    identities: HashSet<u32>,
    sites: HashSet<(MemberId, usize, u32)>,
    located: u64,
}
#[derive(Default)]
struct Audit {
    identities: HashMap<Vec<u8>, u32>,
    rows: BTreeMap<&'static str, Row>,
}
static AUDIT: OnceLock<Option<Mutex<Audit>>> = OnceLock::new();
fn audit() -> Option<&'static Mutex<Audit>> {
    AUDIT
        .get_or_init(|| std::env::var_os("NEOCLR_IDENTITY_AUDIT").map(|_| Mutex::default()))
        .as_ref()
}
thread_local! {static SITE:RefCell<Option<(MemberId,usize)>> = const {RefCell::new(None)};}
pub(crate) fn site(caller: Option<(&Function, usize)>) {
    if audit().is_some() {
        SITE.replace(caller.and_then(|(f, pc)| Some((f.definition.clone()?, pc))));
    }
}

pub(crate) fn start() -> Option<(u64, u64, u64)> {
    audit()?;
    let (calls, bytes) = crate::framework_facts::identity_allocations();
    Some((calls, bytes, crate::warm_profile::cpu_ns()))
}

pub(crate) fn finish(start: Option<(u64, u64, u64)>, op: &'static str, f: &Function, key: &[u8]) {
    let Some((calls, bytes, start)) = start else {
        return;
    };
    let elapsed = crate::warm_profile::cpu_ns() - start;
    let (c, b) = crate::framework_facts::identity_allocations();
    let mut a = audit().unwrap().lock().unwrap();
    let id = if let Some(id) = a.identities.get(key) {
        *id
    } else {
        let id = u32::try_from(a.identities.len()).unwrap();
        a.identities.insert(key.to_vec(), id);
        id
    };
    let row = a.rows.entry(op).or_default();
    row.requests += 1;
    row.calls += c - calls;
    row.bytes += b - bytes;
    row.cpu_ns += elapsed;
    row.generic += u64::from(
        !f.generic_arguments.is_empty()
            || f.owner
                .as_ref()
                .is_some_and(|o| !o.generic_arguments().is_empty()),
    );
    row.identities.insert(id);
    if matches!(op, "prepare" | "check") {
        SITE.with_borrow(|slot| {
            if let Some((member, pc)) = slot {
                row.located += 1;
                row.sites.insert((member.clone(), *pc, id));
            }
        });
    }
}
pub(crate) fn snapshot() {
    if let Some(a) = audit() {
        let window = std::mem::take(&mut *a.lock().unwrap());
        for (op, r) in window.rows {
            eprintln!(
                "IDENTITY_AUDIT {op} {} {} {} {} {} {} {} {}",
                r.requests,
                r.identities.len(),
                r.generic,
                r.located,
                r.sites.len(),
                r.calls,
                r.bytes,
                r.cpu_ns
            );
        }
    }
}
