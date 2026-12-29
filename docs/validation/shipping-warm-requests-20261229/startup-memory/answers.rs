// Time the original decision only. Classify it after stopping the clock.
use neoclr::metadata::Type;
use std::{
    cell::RefCell,
    collections::{HashMap, HashSet},
    time::Instant,
};

#[derive(Default)]
struct Pass {
    types: HashMap<Type, usize>,
    pairs: HashSet<(usize, usize)>,
    totals: [[(u64, u128); 2]; 2],
}
thread_local! { static ACTIVE: RefCell<Option<Pass>> = const { RefCell::new(None) }; }

impl Pass {
    fn id(&mut self, ty: &Type) -> usize {
        if let Some(&id) = self.types.get(ty) {
            return id;
        }
        let id = self.types.len();
        self.types.insert(ty.clone(), id);
        id
    }
}

pub fn begin() {
    ACTIVE.with_borrow_mut(|slot| assert!(slot.replace(Pass::default()).is_none()));
}

pub fn measure(receiver: &Type, target: &Type, check: impl FnOnce() -> bool) -> bool {
    if !ACTIVE.with_borrow(Option::is_some) {
        return check();
    }
    let start = Instant::now();
    let answer = check();
    let ns = start.elapsed().as_nanos();
    ACTIVE.with_borrow_mut(|slot| {
        let p = slot.as_mut().unwrap();
        let key = (p.id(receiver), p.id(target));
        let first = p.pairs.insert(key);
        let (count, time) = &mut p.totals[answer as usize][first as usize];
        *count += 1;
        *time += ns;
    });
    answer
}

pub fn finish() {
    let p = ACTIVE.with_borrow_mut(|slot| slot.take().unwrap());
    for (answer, row) in p.totals.iter().enumerate() {
        for (first, (count, ns)) in row.iter().enumerate() {
            eprintln!("PROFILE_ANSWER {answer} {first} {count} {ns}");
        }
    }
}
