//! Diagnostic attribution for executed managed frames. Closed instantiations and
//! overloads remain separate. Only a change of active frame needs a CPU timestamp.
use crate::metadata::Function;
use std::{
    collections::HashMap,
    sync::{
        Arc, Mutex, OnceLock,
        atomic::{AtomicU64, Ordering::Relaxed},
    },
};

#[derive(Default)]
pub(crate) struct Row {
    calls: AtomicU64,
    ns: AtomicU64,
}
struct Method {
    row: Arc<Row>,
    name: String,
}
type Rows = Mutex<HashMap<Vec<u8>, Method>>;
static ROWS: OnceLock<Option<Rows>> = OnceLock::new();

pub(crate) fn enabled() -> bool {
    ROWS.get_or_init(|| std::env::var_os("NEOCLR_WARM_PROFILE").map(|_| Mutex::default()))
        .is_some()
}

fn enter(f: &Function) -> Arc<Row> {
    let mut rows = ROWS.get().unwrap().as_ref().unwrap().lock().unwrap();
    let method = rows
        .entry(crate::entry_tier::identity_and_abi(f))
        .or_insert_with(|| {
            let name = f
                .origin
                .as_ref()
                .and_then(|o| o.full_name.clone())
                .unwrap_or_else(|| f.name.clone());
            let name = match &f.definition {
                Some(id) => format!("{name}#{}", id.index),
                None => name,
            };
            Method {
                name,
                row: Arc::default(),
            }
        });
    method.row.calls.fetch_add(1, Relaxed);
    method.row.clone()
}

pub(crate) fn cpu_ns() -> u64 {
    let mut t = libc::timespec {
        tv_sec: 0,
        tv_nsec: 0,
    };
    assert_eq!(
        unsafe { libc::clock_gettime(libc::CLOCK_THREAD_CPUTIME_ID, &mut t) },
        0
    );
    t.tv_sec as u64 * 1_000_000_000 + t.tv_nsec as u64
}

#[derive(Default)]
pub(crate) struct Active(Option<(Arc<Row>, u64)>);
impl Active {
    pub(crate) fn instruction(&mut self, slot: &mut Option<Arc<Row>>, f: &Function) {
        let row = slot.get_or_insert_with(|| enter(f));
        if self
            .0
            .as_ref()
            .is_some_and(|(active, _)| Arc::ptr_eq(row, active))
        {
            return;
        }
        let now = cpu_ns();
        if let Some((previous, start)) = self.0.replace((row.clone(), now)) {
            previous.ns.fetch_add(now - start, Relaxed);
        }
    }
}
impl Drop for Active {
    fn drop(&mut self) {
        if let Some((row, start)) = self.0.take() {
            row.ns.fetch_add(cpu_ns() - start, Relaxed);
        }
    }
}

pub(crate) fn snapshot() {
    if let Some(Some(rows)) = ROWS.get() {
        let mut totals = std::collections::BTreeMap::<String, (u64, u64)>::new();
        for method in rows.lock().unwrap().values() {
            let counts = totals.entry(method.name.clone()).or_default();
            counts.0 += method.row.calls.load(Relaxed);
            counts.1 += method.row.ns.load(Relaxed);
        }
        eprintln!("WARM_METHODS {}", serde_json::to_string(&totals).unwrap());
    }
}
