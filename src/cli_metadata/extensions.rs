//! Version-1 extended CLI relationships. Ordinary tables remain authoritative.
use super::*;

pub(super) struct Extensions {
    pub(super) features: u32,
    pub(super) dependent_signatures: BTreeMap<u32, (u32, bool)>,
    pub(super) array_backing: Option<u32>,
    pub(super) declaration_modules: Option<crate::metadata_origin::DeclarationModules>,
    pub(super) primitives: BTreeMap<u32, (Type, bool)>,
    pub(super) memory_views: BTreeMap<u32, crate::metadata::MemoryViewKind>,
    pub(super) function_constraints: std::collections::HashSet<u32>,
    pub(super) closed_hierarchies: std::collections::HashSet<u32>,
    namespaces: BTreeMap<u32, String>,
}
impl Extensions {
    pub(super) fn read(data: &[u8], heaps: &Heaps<'_>, rows: &[usize; 64]) -> Result<Self, Fault> {
        let mut c = Cursor::new(data);
        if c.take(4)? != b"NXMD" || c.u16()? != 1 || c.u16()? != 0 {
            return Err(invalid(
                "unsupported extended metadata version or required features",
            ));
        }
        let features = c.u32()?;
        if features & 3 != 3 || features & !131071 != 0 {
            return Err(invalid("unsupported required extension features"));
        }
        let count = c.u32()? as usize;
        if count > 8192 {
            return Err(invalid("too many namespace relationships"));
        }
        let mut namespaces = BTreeMap::new();
        for _ in 0..count {
            let token = c.u32()?;
            let table = (token >> 24) as usize;
            let row = (token & 0xffffff) as usize;
            if !(matches!(table, 6 | 10) || table == 4 && features & 128 != 0)
                || row == 0
                || row > rows[table]
            {
                return Err(invalid("invalid namespace relationship token"));
            }
            let ns = heaps.string(c.u32()? as usize)?;
            if ns.is_empty()
                || ns.chars().any(char::is_control)
                || ns.split('.').any(|p| p.trim().is_empty())
            {
                return Err(invalid("invalid function namespace"));
            }
            if namespaces.insert(token, ns).is_some() {
                return Err(invalid("duplicate namespace relationship"));
            }
        }
        let declaration_modules = if features & 16 != 0 {
            let count = c.u32()? as usize;
            if count > 4096 {
                return Err(invalid("too many declaration modules"));
            }
            let mut names = Vec::with_capacity(count);
            let mut seen = std::collections::HashSet::new();
            for _ in 0..count {
                let name = heaps.string(c.u32()? as usize)?;
                if name.chars().any(char::is_control)
                    || !name.is_empty() && name.split('.').any(|p| p.trim().is_empty())
                    || !seen.insert(name.clone())
                {
                    return Err(invalid("invalid or duplicate declaration module"));
                }
                names.push(name);
            }
            Some(crate::metadata_origin::DeclarationModules { version: 1, names })
        } else {
            None
        };
        let mut primitives = BTreeMap::new();
        if features & 256 != 0 {
            let count = c.u32()?;
            if count == 0 || count > 18 {
                return Err(invalid("invalid primitive binding count"));
            }
            let mut kinds = std::collections::HashSet::new();
            for _ in 0..count {
                let token = c.u32()?;
                let kind = match c.u8()? {
                    2 => Type::Boolean,
                    4 => Type::SByte,
                    5 => Type::Byte,
                    6 => Type::Int16,
                    7 => Type::UInt16,
                    8 => Type::Int32,
                    9 => Type::UInt32,
                    10 => Type::Int64,
                    11 => Type::UInt64,
                    12 => Type::Single,
                    13 => Type::Double,
                    14 => Type::String,
                    0x80 => Type::Char,
                    0x81 => Type::Value,
                    0x82 => Type::Void,
                    0x83 => Type::RuntimeTypeHandle,
                    0x18 => Type::IntPtr,
                    0x19 => Type::UIntPtr,
                    _ => return Err(invalid("unknown primitive storage kind")),
                };
                let flags = c.u8()?;
                if token >> 24 != 2
                    || token & 0xffffff < 2
                    || (token & 0xffffff) as usize > rows[2]
                    || flags > 1
                    || matches!(kind, Type::Char | Type::String) && flags != 0
                    || c.u16()? != 0
                    || !kinds.insert(kind.clone())
                    || primitives.insert(token, (kind, flags == 1)).is_some()
                {
                    return Err(invalid("invalid/duplicate primitive binding"));
                }
            }
        }
        let mut memory_views = BTreeMap::new();
        if features & 512 != 0 {
            let count = c.u32()?;
            if count == 0 || count > 4 {
                return Err(invalid("invalid memory-view binding count"));
            }
            let mut kinds = std::collections::HashSet::new();
            for _ in 0..count {
                let token = c.u32()?;
                let code = c.u8()?;
                let kind = match code {
                    0 => crate::metadata::MemoryViewKind::Slice,
                    1 => crate::metadata::MemoryViewKind::ReadOnlySlice,
                    2 => crate::metadata::MemoryViewKind::Memory,
                    3 => crate::metadata::MemoryViewKind::ReadOnlyMemory,
                    _ => return Err(invalid("unknown memory-view binding kind")),
                };
                if token >> 24 != 2
                    || token & 0xffffff < 2
                    || (token & 0xffffff) as usize > rows[2]
                    || c.u8()? != 0
                    || c.u16()? != 0
                    || !kinds.insert(code)
                    || primitives.contains_key(&token)
                    || memory_views.insert(token, kind).is_some()
                {
                    return Err(invalid("invalid/duplicate memory-view binding"));
                }
            }
        }
        let mut closed_hierarchies = std::collections::HashSet::new();
        if features & 1024 != 0 {
            let count = c.u32()?;
            if count == 0 || count > 4096 {
                return Err(invalid("invalid closed-hierarchy count"));
            }
            for _ in 0..count {
                let token = c.u32()?;
                if token >> 24 != 2
                    || token & 0xffffff < 2
                    || (token & 0xffffff) as usize > rows[2]
                    || primitives.contains_key(&token)
                    || memory_views.contains_key(&token)
                    || !closed_hierarchies.insert(token)
                {
                    return Err(invalid("invalid/duplicate closed-hierarchy token"));
                }
            }
        }
        let mut function_constraints = std::collections::HashSet::new();
        if features & 4096 != 0 {
            let count = c.u32()?;
            if count == 0 || count > 4096 {
                return Err(invalid("invalid function constraint count"));
            }
            for _ in 0..count {
                let token = c.u32()?;
                if token >> 24 != 0x2a
                    || token & 0xffffff == 0
                    || (token & 0xffffff) as usize > rows[42]
                    || !function_constraints.insert(token)
                {
                    return Err(invalid("invalid/duplicate function constraint token"));
                }
            }
        }
        let array_backing = if features & 16384 != 0 {
            let token = c.u32()?;
            if token >> 24 != 2
                || token & 0xffffff < 2
                || (token & 0xffffff) as usize > rows[2]
                || primitives.contains_key(&token)
                || memory_views.contains_key(&token)
            {
                return Err(invalid("invalid array backing token"));
            }
            Some(token)
        } else {
            None
        };
        let mut dependent_signatures = BTreeMap::new();
        if features & 65536 != 0 {
            let count = c.u32()?;
            if count == 0 || count > 4096 {
                return Err(invalid("invalid dependent signature count"));
            }
            for _ in 0..count {
                let method = c.u32()?;
                let ty = c.u32()?;
                let boxed = c.u32()?;
                if method >> 24 != 6
                    || method & 0xffffff == 0
                    || (method & 0xffffff) as usize > rows[6]
                    || ty >> 24 != 0x1b
                    || ty & 0xffffff == 0
                    || (ty & 0xffffff) as usize > rows[27]
                    || boxed > 1
                    || dependent_signatures
                        .insert(method, (ty, boxed == 1))
                        .is_some()
                {
                    return Err(invalid(
                        "invalid/duplicate dependent signature relationship",
                    ));
                }
            }
        }
        c.end()?;
        Ok(Self {
            features,
            dependent_signatures,
            array_backing,
            declaration_modules,
            namespaces,
            primitives,
            memory_views,
            closed_hierarchies,
            function_constraints,
        })
    }
    pub(super) fn namespace(&self, token: u32) -> String {
        self.namespaces.get(&token).cloned().unwrap_or_default()
    }
}
