//! Negative dispatch answers for one specialization of an immutable source module.
use neoclr::metadata::Type;
use std::collections::HashMap;

const MAX_TYPES: usize = 4096;
// At 64 receivers per block, this bounds the slot table at 256 KiB.
const MAX_BLOCKS: usize = 16_384;

#[derive(Clone, Copy, Default)]
struct Block {
    key: u32,
    receivers: u64,
}

#[derive(Default)]
struct NegativeBlocks {
    slots: Vec<Block>,
}

impl NegativeBlocks {
    fn index(key: u32, length: usize) -> usize {
        ((u64::from(key.wrapping_mul(0x9e37_79b9)) * length as u64) >> 32) as usize
    }

    fn contains(&self, key: u32, mask: u64) -> bool {
        self.slots
            .get(Self::index(key, self.slots.len()))
            .is_some_and(|block| block.key == key && block.receivers & mask != 0)
    }

    fn insert(&mut self, key: u32, mask: u64, limit: usize) {
        if self.slots.is_empty() {
            self.slots.resize(limit.min(16), Block::default());
        }
        let mut i = Self::index(key, self.slots.len());
        let occupied = self.slots[i];
        if occupied.receivers != 0 && occupied.key != key && self.slots.len() < limit {
            // Doubling splits each old bucket into two. Existing entries cannot collide.
            let mut larger = vec![Block::default(); self.slots.len() * 2];
            for block in &self.slots {
                if block.receivers != 0 {
                    let destination = Self::index(block.key, larger.len());
                    larger[destination] = *block;
                }
            }
            self.slots = larger;
            i = Self::index(key, self.slots.len());
        }
        let block = &mut self.slots[i];
        if block.key != key {
            *block = Block { key, receivers: 0 };
        }
        block.receivers |= mask;
    }
}

pub(super) struct Conformance<'a> {
    source: &'a neoclr::Module,
    types: HashMap<Type, u16>,
    negatives: NegativeBlocks,
}

impl<'a> Conformance<'a> {
    pub(super) fn new(source: &'a neoclr::Module) -> Self {
        Self {
            source,
            types: HashMap::new(),
            negatives: NegativeBlocks::default(),
        }
    }

    pub(super) fn type_id(&mut self, ty: &Type) -> Option<u16> {
        if let Some(&id) = self.types.get(ty) {
            return Some(id);
        }
        if self.types.len() >= MAX_TYPES {
            return None;
        }
        let id = self.types.len() as u16;
        self.types.insert(ty.clone(), id);
        Some(id)
    }

    /// Inventories grow by appending shapes. A display contract may see a shorter prefix.
    pub(super) fn prepare_receivers(&mut self, ids: &mut Vec<Option<u16>>, owners: &[Type]) {
        if let Some(new) = owners.get(ids.len()..) {
            ids.extend(new.iter().map(|owner| self.type_id(owner)));
        }
    }

    #[cfg(test)]
    fn implements(&mut self, receiver: &Type, target: &Type) -> bool {
        let ids = (self.type_id(receiver), self.type_id(target));
        self.check(receiver, target, ids)
    }

    pub(super) fn check(
        &mut self,
        receiver: &Type,
        target: &Type,
        ids: (Option<u16>, Option<u16>),
    ) -> bool {
        let (Some(receiver_id), Some(target_id)) = ids else {
            return crate::selection::implements_interface(self.source, receiver, target);
        };
        // One block holds 64 distinct receiver IDs for this exact target.
        let key = (u32::from(target_id) << 16) | u32::from(receiver_id / 64);
        let mask = 1u64 << (receiver_id % 64);
        if self.negatives.contains(key, mask) {
            return false;
        }
        let answer = crate::selection::implements_interface(self.source, receiver, target);
        if !answer {
            self.negatives.insert(key, mask, MAX_BLOCKS);
        }
        answer
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn negative_answers_use_the_complete_closed_target_and_the_current_module() {
        let with_impl = neoclr::assemble(
            ".module Cases\n.interface Marker<T>\n.end\n.type class Parcel\n.implements Marker<Int32>\n.end\n",
        ).unwrap();
        let receiver = Type::Named("Parcel".into());
        let target = |ty| Type::Constructed {
            definition: "Marker".into(),
            arguments: vec![ty],
        };
        let mut cache = Conformance::new(&with_impl);
        assert!(!cache.implements(&receiver, &target(Type::Byte)));
        assert!(cache.implements(&receiver, &target(Type::Int32)));
        assert!(!cache.implements(&receiver, &target(Type::Byte)));

        let other = neoclr::assemble(
            ".module Other\n.interface Marker<T>\n.end\n.type class Parcel\n.implements Marker<Byte>\n.end\n",
        ).unwrap();
        assert!(Conformance::new(&other).implements(&receiver, &target(Type::Byte)));

        for n in 0..MAX_TYPES {
            cache.type_id(&Type::Named(format!("Unused{n}")));
        }
        assert_eq!(cache.types.len(), MAX_TYPES);
        assert!(cache.type_id(&Type::String).is_none());
        assert_eq!(
            cache.implements(&Type::String, &target(Type::Byte)),
            crate::selection::implements_interface(&with_impl, &Type::String, &target(Type::Byte))
        );
    }

    #[test]
    fn unadmitted_inventory_entries_still_use_the_modules_positive_conformance() {
        let module = neoclr::assemble(
            ".module Cases\n.interface Marker\n.end\n.type class Parcel\n.implements Marker\n.end\n",
        ).unwrap();
        let mut cache = Conformance::new(&module);
        let target = Type::Named("Marker".into());
        let target_id = cache.type_id(&target);
        for n in 1..MAX_TYPES {
            cache.type_id(&Type::Named(format!("Unused{n}")));
        }
        let receiver = Type::Named("Parcel".into());
        let mut ids = Vec::new();
        cache.prepare_receivers(&mut ids, std::slice::from_ref(&receiver));
        assert_eq!(ids, [None]);
        assert!(cache.check(&receiver, &target, (ids[0], target_id)));
    }

    #[test]
    fn colliding_blocks_evict_all_old_bits_without_rejecting_an_unseen_pair() {
        let mut blocks = NegativeBlocks::default();
        blocks.insert(1, 2, 1);
        blocks.insert(1, 4, 1);
        assert!(blocks.contains(1, 2));
        assert!(blocks.contains(1, 4));
        blocks.insert(2, 8, 1);
        assert!(!blocks.contains(1, 8));
        assert!(!blocks.contains(1, 2));
        assert!(!blocks.contains(2, 4));
        assert!(blocks.contains(2, 8));
    }
}
