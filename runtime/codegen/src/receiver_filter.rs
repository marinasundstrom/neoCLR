//! Conservative rejection for ordinary record-to-interface queries during specialization.
use neoclr::Module;
use neoclr::metadata::{Representation, Type};
use std::hash::{DefaultHasher, Hash, Hasher};

fn nominal_name(ty: &Type) -> Option<&str> {
    match ty {
        Type::Named(name) => Some(name),
        Type::Constructed { definition, .. } => Some(definition),
        _ => None,
    }
}

// Collisions retain extra candidates. A matching bit never establishes conformance.
fn bit(name: &str) -> u64 {
    let mut hasher = DefaultHasher::new();
    name.hash(&mut hasher);
    1 << (hasher.finish() % 64)
}

pub(super) fn target_bit(module: &Module, target: &Type) -> Option<u64> {
    let name = nominal_name(target)?;
    let def = module.type_definition(target)?;
    if def.representation != Representation::Interface
        || name == "System.Object"
        || neoclr::native_metadata::interface_has_variance(module, target)
    {
        return None;
    }
    Some(bit(name))
}

fn receiver_mask(module: &Module, owner: &Type) -> Option<u64> {
    nominal_name(owner)?;
    if module.type_definition(owner)?.representation != Representation::Record {
        return None;
    }
    // Use the runtime closure so inherited interfaces, generic arguments and Self
    // are resolved in exactly the same environment as the full conformance check.
    let views = neoclr::native_metadata::interface_views(module, owner).ok()?;
    views
        .iter()
        .try_fold(0, |mask, view| Some(mask | bit(nominal_name(view)?)))
}

#[derive(Default)]
pub(super) struct ReceiverFilter {
    masks: Vec<u64>,
}

impl ReceiverFilter {
    // The ordered inventory only appends during this wave. Other contracts may
    // inspect a shorter prefix without removing any receiver identities.
    pub(super) fn prepare(&mut self, module: &Module, owners: &[Type]) {
        if let Some(new) = owners.get(self.masks.len()..) {
            self.masks.extend(
                new.iter()
                    .map(|owner| receiver_mask(module, owner).unwrap_or(u64::MAX)),
            );
        }
    }

    pub(super) fn excludes(&self, index: usize, target: u64) -> bool {
        self.masks[index] & target == 0
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::selection::implements_interface;

    fn named(s: &str) -> Type {
        Type::Named(s.into())
    }
    fn closed(name: &str, ty: Type) -> Type {
        Type::Constructed {
            definition: name.into(),
            arguments: vec![ty],
        }
    }

    #[test]
    fn inherited_and_growing_receivers_keep_the_exact_generic_check() {
        let module = neoclr::assemble(".module Filters\n.interface Item<T>\n.end\n.interface More<T>\n.implements Item<T>\n.end\n.type class Parent<T>\n.implements More<T>\n.end\n.type class Parcel\n.extends Parent<Int32>\n.end\n.type class Empty\n.end\n").unwrap();
        let wanted = closed("Item", Type::Int32);
        let tag = target_bit(&module, &wanted).unwrap();
        let mut owners = vec![named("Empty")];
        let mut filter = ReceiverFilter::default();
        filter.prepare(&module, &owners);
        assert!(filter.excludes(0, tag));
        owners.push(named("Parcel"));
        filter.prepare(&module, &owners);
        assert!(!filter.excludes(1, tag));
        assert!(implements_interface(&module, &owners[1], &wanted));
        assert!(!implements_interface(
            &module,
            &owners[1],
            &closed("Item", Type::Byte)
        ));
        filter.prepare(&module, &owners[..1]);
        assert!(!filter.excludes(1, tag));
    }

    #[test]
    fn ineligible_or_unresolved_relationships_take_the_direct_path() {
        let mut module = neoclr::assemble(".module Conservative\n.interface Marker\n.end\n.interface Variant<T>\n.variance out\n.end\n.type class Incomplete\n.end\n").unwrap();
        module
            .types
            .iter_mut()
            .find(|ty| ty.name == "Incomplete")
            .unwrap()
            .implements
            .push(named("Missing"));
        let tag = target_bit(&module, &named("Marker")).unwrap();
        let mut filter = ReceiverFilter::default();
        filter.prepare(
            &module,
            &[
                named("Unknown"),
                named("Incomplete"),
                Type::Int32,
                Type::ArrayRef(Box::new(Type::String)),
            ],
        );
        for index in 0..4 {
            assert!(!filter.excludes(index, tag));
        }
        for target in [
            closed("Variant", Type::String),
            named("Incomplete"),
            named("Missing"),
        ] {
            assert!(target_bit(&module, &target).is_none());
        }
    }

    #[test]
    fn colliding_names_only_add_candidates() {
        let mut buckets = std::collections::HashMap::new();
        let (first, second) = (0..65)
            .find_map(|i| {
                let name = format!("I{i}");
                buckets
                    .insert(bit(&name), name.clone())
                    .map(|seen| (seen, name))
            })
            .unwrap();
        let module = neoclr::assemble(&format!(".module Collision\n.interface {first}\n.end\n.interface {second}\n.end\n.type class Packet\n.implements {first}\n.end\n")).unwrap();
        let owner = named("Packet");
        let mut filter = ReceiverFilter::default();
        filter.prepare(&module, std::slice::from_ref(&owner));
        for (target, answer) in [(first, true), (second, false)] {
            let target = named(&target);
            assert!(!filter.excludes(0, target_bit(&module, &target).unwrap()));
            assert_eq!(implements_interface(&module, &owner, &target), answer);
        }
    }
}
