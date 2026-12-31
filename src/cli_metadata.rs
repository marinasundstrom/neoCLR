//! CLI-authoritative admission: bounded scalar and local nominal profiles.
//! This is intentionally a bounded importer, not a fallback for unknown extensions.
use crate::{
    Fault, Module, cil,
    metadata::{Function, FunctionRef, Instruction, Type, Visibility},
    pe,
};
use std::collections::{BTreeMap, HashSet};
mod attributes;
mod extensions;
mod finally;
mod nominal;
mod type_names;

fn invalid(message: impl std::fmt::Display) -> Fault {
    Fault::new(format!("CLI metadata: {message}"))
}
struct Cursor<'a> {
    data: &'a [u8],
    offset: usize,
}
impl<'a> Cursor<'a> {
    fn new(data: &'a [u8]) -> Self {
        Self { data, offset: 0 }
    }
    fn take(&mut self, count: usize) -> Result<&'a [u8], Fault> {
        let end = self
            .offset
            .checked_add(count)
            .ok_or_else(|| invalid("range overflow"))?;
        let value = self
            .data
            .get(self.offset..end)
            .ok_or_else(|| invalid("truncated metadata"))?;
        self.offset = end;
        Ok(value)
    }
    fn u8(&mut self) -> Result<u8, Fault> {
        Ok(self.take(1)?[0])
    }
    fn u16(&mut self) -> Result<u16, Fault> {
        Ok(u16::from_le_bytes(self.take(2)?.try_into().unwrap()))
    }
    fn u32(&mut self) -> Result<u32, Fault> {
        Ok(u32::from_le_bytes(self.take(4)?.try_into().unwrap()))
    }
    fn u64(&mut self) -> Result<u64, Fault> {
        Ok(u64::from_le_bytes(self.take(8)?.try_into().unwrap()))
    }
    fn index(&mut self, wide: bool) -> Result<usize, Fault> {
        Ok(if wide {
            self.u32()? as usize
        } else {
            self.u16()? as usize
        })
    }
    fn compressed(&mut self) -> Result<usize, Fault> {
        let first = self.u8()?;
        match first {
            0..=0x7f => Ok(first as usize),
            0x80..=0xbf => {
                let n = ((first as usize & 0x3f) << 8) | self.u8()? as usize;
                if n < 0x80 {
                    return Err(invalid("nonminimal compressed integer"));
                }
                Ok(n)
            }
            0xc0..=0xdf => {
                let rest = self.take(3)?;
                let n = ((first as usize & 0x1f) << 24)
                    | ((rest[0] as usize) << 16)
                    | ((rest[1] as usize) << 8)
                    | rest[2] as usize;
                if n < 0x4000 {
                    return Err(invalid("nonminimal compressed integer"));
                }
                Ok(n)
            }
            _ => Err(invalid("invalid compressed integer")),
        }
    }
    fn end(&self) -> Result<(), Fault> {
        if self.offset != self.data.len() {
            return Err(invalid("trailing signature data"));
        }
        Ok(())
    }
}

pub(crate) struct Streams<'a> {
    pub legacy_marker: bool,
    pub extended: bool,
    pub entries: BTreeMap<&'a str, &'a [u8]>,
}
/// Validate the directory before selecting an authoritative format. Never retry a
/// malformed or unknown #Neo image as ordinary CLI metadata.
pub(crate) fn streams<'a>(image: &'a pe::Image<'_>) -> Result<Streams<'a>, Fault> {
    let data = image.metadata();
    let mut c = Cursor::new(data);
    if c.take(4)? != b"BSJB" || c.u16()? != 1 || c.u16()? != 1 || c.u32()? != 0 {
        return Err(invalid("unsupported metadata root"));
    }
    let size = c.u32()? as usize;
    if size == 0 || size > 256 || size % 4 != 0 {
        return Err(invalid("invalid version size"));
    }
    let version = c.take(size)?;
    let zero = version
        .iter()
        .position(|b| *b == 0)
        .ok_or_else(|| invalid("unterminated version"))?;
    if version[zero..].iter().any(|b| *b != 0) {
        return Err(invalid("invalid version padding"));
    }
    let legacy_marker = version[..zero].starts_with(b"neoCLR.NEOX.");
    let extended = version[..zero].starts_with(b"neoCLR.CLI.");
    if extended && &version[..zero] != b"neoCLR.CLI.1" {
        return Err(invalid("unsupported extended CLI marker"));
    }
    if c.u16()? != 0 {
        return Err(invalid("unsupported metadata flags"));
    }
    let count = c.u16()? as usize;
    if count == 0 || count > 16 {
        return Err(invalid("invalid stream count"));
    }
    let mut entries = BTreeMap::new();
    let mut ranges = Vec::new();
    for _ in 0..count {
        let offset = c.u32()? as usize;
        let length = c.u32()? as usize;
        let start = c.offset;
        while c.u8()? != 0 {
            if c.offset - start >= 32 {
                return Err(invalid("stream name too long"));
            }
        }
        let name = std::str::from_utf8(&data[start..c.offset - 1]).map_err(invalid)?;
        if name.is_empty() || !name.is_ascii() {
            return Err(invalid("invalid stream name"));
        }
        while c.offset % 4 != 0 {
            if c.u8()? != 0 {
                return Err(invalid("invalid stream padding"));
            }
        }
        let end = offset
            .checked_add(length)
            .ok_or_else(|| invalid("stream overflow"))?;
        let value = data
            .get(offset..end)
            .ok_or_else(|| invalid("stream outside metadata"))?;
        if offset % 4 != 0 || entries.insert(name, value).is_some() {
            return Err(invalid("unaligned or duplicate stream"));
        }
        ranges.push((offset, end));
    }
    ranges.sort_unstable();
    let mut end = c.offset;
    for (start, next) in ranges {
        if start < end {
            return Err(invalid("overlapping metadata streams"));
        }
        end = next;
    }
    Ok(Streams {
        legacy_marker,
        extended,
        entries,
    })
}

#[derive(Clone, Copy)]
struct Heaps<'a> {
    strings: &'a [u8],
    blobs: &'a [u8],
    guids: &'a [u8],
    user_strings: &'a [u8],
}
impl Heaps<'_> {
    fn string(&self, index: usize) -> Result<String, Fault> {
        let tail = self
            .strings
            .get(index..)
            .ok_or_else(|| invalid("string index outside heap"))?;
        let count = tail
            .iter()
            .position(|b| *b == 0)
            .ok_or_else(|| invalid("unterminated heap string"))?;
        if count > 1024 {
            return Err(invalid("name exceeds profile limit"));
        }
        Ok(std::str::from_utf8(&tail[..count])
            .map_err(invalid)?
            .to_owned())
    }
    fn user_string(&self, token: u32) -> Result<String, Fault> {
        if token >> 24 != 0x70 || token & 0xffffff == 0 || self.user_strings.first() != Some(&0) {
            return Err(invalid("invalid user-string token or heap"));
        }
        let mut c = Cursor::new(
            self.user_strings
                .get((token & 0xffffff) as usize..)
                .ok_or_else(|| invalid("user-string index outside heap"))?,
        );
        let length = c.compressed()?;
        if length == 0 || length % 2 != 1 || length > 131073 {
            return Err(invalid("invalid user-string length"));
        }
        let bytes = c.take(length)?;
        if bytes[length - 1] > 1 {
            return Err(invalid("invalid user-string terminal flag"));
        }
        let units = bytes[..length - 1]
            .chunks_exact(2)
            .map(|pair| u16::from_le_bytes([pair[0], pair[1]]))
            .collect::<Vec<_>>();
        let value = String::from_utf16(&units)
            .map_err(|_| invalid("user-string is not valid Unicode for neoCLR UTF-8 String"))?;
        if value.len() > 65536 {
            return Err(invalid("user-string exceeds UTF-8 literal limit"));
        }
        Ok(value)
    }
    fn blob(&self, index: usize) -> Result<&[u8], Fault> {
        let mut c = Cursor::new(
            self.blobs
                .get(index..)
                .ok_or_else(|| invalid("blob index outside heap"))?,
        );
        let size = c.compressed()?;
        c.take(size)
    }
}
struct Method {
    name: String,
    parameters: usize,
    no_result: bool,
    rva: u32,
    visibility: Visibility,
}

pub(crate) fn decode(image: &pe::Image<'_>, streams: Streams<'_>) -> Result<Module, Fault> {
    prepare(image, streams)?.lower()
}

// Resolve a bounded PE dependency set without lowering provider bodies to answer
// type queries. Declaration collection currently supports acyclic dependencies;
// a stalled pass returns its original admission error instead of guessing a type.
pub(crate) fn decode_set(bytes: &[&[u8]]) -> Result<Vec<Module>, Fault> {
    if bytes.len() > 256 {
        return Err(invalid("dependency image limit exceeded"));
    }
    let images = bytes
        .iter()
        .map(|bytes| pe::Image::parse(bytes, pe::Profile::StaticCallsV1).map_err(invalid))
        .collect::<Result<Vec<_>, _>>()?;
    let mut prepared: Vec<Option<PreparedImage<'_, '_>>> =
        (0..images.len()).map(|_| None).collect();
    let mut errors: Vec<Option<Fault>> = (0..images.len()).map(|_| None).collect();
    loop {
        let declarations = prepared
            .iter()
            .filter_map(|p| match p {
                Some(PreparedImage::Nominal(d)) => Some(d),
                _ => None,
            })
            .collect::<Vec<_>>();
        let catalog = nominal::DeclarationCatalog::new(&declarations)?;
        let mut completed = Vec::new();
        for (index, image) in images.iter().enumerate() {
            if prepared[index].is_some() {
                continue;
            }
            let metadata = streams(image)?;
            let result = if metadata.legacy_marker || metadata.entries.contains_key("#Neo") {
                crate::metadata_container::decode(bytes[index]).map(PreparedImage::Static)
            } else {
                prepare_with_catalog(image, metadata, Some(&catalog))
            };
            match result {
                Ok(value) => completed.push((index, value)),
                Err(error) => errors[index] = Some(error),
            }
        }
        if completed.is_empty() {
            if let Some(error) = errors.into_iter().flatten().next() {
                return Err(error);
            }
            break;
        }
        for (index, value) in completed {
            prepared[index] = Some(value);
            errors[index] = None;
        }
    }
    // Recheck every image against the complete catalog: an earlier successful
    // CLASS signature must not bypass a later provider's value declaration.
    let declarations = prepared
        .iter()
        .filter_map(|p| match p {
            Some(PreparedImage::Nominal(d)) => Some(d),
            _ => None,
        })
        .collect::<Vec<_>>();
    let catalog = nominal::DeclarationCatalog::new(&declarations)?;
    let mut output = Vec::with_capacity(images.len());
    for (index, image) in images.iter().enumerate() {
        match &prepared[index] {
            Some(PreparedImage::Nominal(_)) => {
                output.push(prepare_with_catalog(image, streams(image)?, Some(&catalog))?.lower()?)
            }
            Some(PreparedImage::Static(module)) => output.push(module.clone()),
            None => return Err(invalid("unresolved dependency declarations")),
        }
    }
    Ok(output)
}

// The older scalar-only profile has no nominal declarations to resolve and still
// uses its existing eager decoder. Nominal images retain a separate deferred stage.
#[allow(clippy::large_enum_variant)] // One transient preparation record per input assembly.
enum PreparedImage<'a, 'image> {
    Nominal(nominal::Declarations<'a, 'image>),
    Static(Module),
}
impl PreparedImage<'_, '_> {
    fn lower(self) -> Result<Module, Fault> {
        match self {
            Self::Nominal(declarations) => declarations.lower(),
            Self::Static(module) => Ok(module),
        }
    }
}

fn prepare<'a, 'image>(
    image: &'a pe::Image<'image>,
    streams: Streams<'image>,
) -> Result<PreparedImage<'a, 'image>, Fault> {
    prepare_with_catalog(image, streams, None)
}

fn prepare_with_catalog<'a, 'image>(
    image: &'a pe::Image<'image>,
    streams: Streams<'image>,
    catalog: Option<&nominal::DeclarationCatalog<'_, '_, '_>>,
) -> Result<PreparedImage<'a, 'image>, Fault> {
    if streams.legacy_marker
        || streams.entries.keys().any(|name| {
            !matches!(
                *name,
                "#~" | "#Strings" | "#Blob" | "#GUID" | "#US" | "#Nex"
            )
        })
    {
        return Err(invalid("unsupported metadata stream or required extension"));
    }
    if streams.extended != streams.entries.contains_key("#Nex") {
        return Err(invalid("extended CLI requires both marker and #Nex stream"));
    }
    let get = |name| {
        streams
            .entries
            .get(name)
            .copied()
            .ok_or_else(|| invalid(format!("missing {name} heap/stream")))
    };
    let heaps = Heaps {
        strings: get("#Strings")?,
        blobs: get("#Blob")?,
        guids: get("#GUID")?,
        user_strings: streams.entries.get("#US").copied().unwrap_or(&[0]),
    };
    if heaps.strings.first() != Some(&0)
        || heaps.blobs.first() != Some(&0)
        || heaps.guids.len() % 16 != 0
    {
        return Err(invalid("invalid heap framing"));
    }
    let mut tables = Cursor::new(get("#~")?);
    if tables.u32()? != 0 || tables.u8()? != 2 || tables.u8()? != 0 {
        return Err(invalid("unsupported tables version"));
    }
    let sizes = tables.u8()?;
    if sizes & !7 != 0 || tables.u8()? != 1 {
        return Err(invalid("unsupported table flags"));
    }
    let valid = tables.u64()?;
    let _sorted = tables.u64()?;
    let allowed = (1u64 << 0)
        | (1 << 1)
        | (1 << 2)
        | (1 << 4)
        | (1 << 6)
        | (1 << 8)
        | (1 << 9)
        | (1 << 10)
        | (1 << 11)
        | (1 << 12)
        | (1 << 17)
        | (1 << 21)
        | (1 << 23)
        | (1 << 24)
        | (1 << 25)
        | (1 << 27)
        | (1 << 32)
        | (1 << 35)
        | (1 << 41)
        | (1 << 42)
        | (1 << 43)
        | (1 << 44);
    if valid & !allowed != 0 {
        return Err(invalid("unsupported table in CLI admission profile"));
    }
    let mut rows = [0usize; 64];
    for (i, row) in rows.iter_mut().enumerate() {
        if valid & (1 << i) != 0 {
            *row = tables.u32()? as usize;
        }
        if *row > 4096 {
            return Err(invalid("table exceeds 4096-row profile limit"));
        }
    }
    if rows[0] != 1
        || rows[2] == 0
        || (rows[6] == 0 && rows[11] == 0 && !(streams.entries.contains_key("#Nex") && rows[2] > 1))
        || rows[32] != 1
    {
        return Err(invalid(
            "profile requires one module, module pseudo-type and assembly, with functions, constants or extended type declarations",
        ));
    }
    let s = sizes & 1 != 0;
    let g = sizes & 2 != 0;
    let b = sizes & 4 != 0;
    // Module: generation, name, MVID, EncId, EncBaseId.
    if tables.u16()? != 0 {
        return Err(invalid("edit-and-continue modules are unsupported"));
    }
    let physical_name = heaps.string(tables.index(s)?)?;
    let mvid = tables.index(g)?;
    if physical_name.is_empty()
        || mvid == 0
        || mvid > heaps.guids.len() / 16
        || tables.index(g)? != 0
        || tables.index(g)? != 0
    {
        return Err(invalid("invalid Module row"));
    }
    let extensions = streams
        .entries
        .get("#Nex")
        .map(|data| extensions::Extensions::read(data, &heaps, &rows))
        .transpose()?;
    if rows[27] != 0 && extensions.is_none() {
        return Err(invalid("TypeSpec requires extended profile"));
    }
    if extensions.is_some()
        || rows[2] > 1
        || rows[1] > 0
        || rows[4] > 0
        || rows[8] > 0
        || rows[9] > 0
        || rows[10] > 0
        || rows[11] > 0
        || rows[12] > 0
        || rows[23] > 0
        || rows[35] > 0
    {
        return Ok(PreparedImage::Nominal(nominal::collect(
            image,
            &heaps,
            tables,
            &rows,
            sizes,
            physical_name,
            extensions,
            catalog,
        )?));
    }
    // TypeDef: only the standard <Module> pseudo-type is admitted in this slice.
    if tables.u32()? != 0
        || heaps.string(tables.index(s)?)? != "<Module>"
        || !heaps.string(tables.index(s)?)?.is_empty()
        || tables.u16()? != 0
        || tables.u16()? != 1
        || tables.u16()? != 1
    {
        return Err(invalid(
            "profile requires the ordinary global module pseudo-type",
        ));
    }
    let mut methods = Vec::new();
    let mut overloads = HashSet::new();
    for _ in 0..rows[6] {
        let rva = tables.u32()?;
        let implementation = tables.u16()?;
        let flags = tables.u16()?;
        let name = heaps.string(tables.index(s)?)?;
        let signature = tables.index(b)?;
        let params = tables.u16()?;
        // Plain static managed IL; visibility is meaningful and retained. No
        // virtuals, synchronization, P/Invoke, constructors or special semantics.
        if implementation != 0
            || flags & !0x97 != 0
            || flags & 0x10 == 0
            || !matches!(flags & 7, 1 | 3 | 6)
            || params != 1
            || name.is_empty()
        {
            return Err(invalid("unsupported MethodDef flags or parameter metadata"));
        }
        let mut sig = Cursor::new(heaps.blob(signature)?);
        if sig.u8()? != 0 {
            return Err(invalid(
                "profile requires nongeneric static default signatures",
            ));
        }
        let parameters = sig.compressed()?;
        if parameters > 256 {
            return Err(invalid("too many parameters"));
        }
        let no_result = match sig.u8()? {
            1 => true,
            8 => false,
            _ => return Err(invalid("unsupported return signature")),
        };
        for _ in 0..parameters {
            if sig.u8()? != 8 {
                return Err(invalid("profile parameters must be Int32"));
            }
        }
        sig.end()?;
        if !overloads.insert((name.clone(), parameters)) {
            return Err(invalid("duplicate method signature"));
        }
        methods.push(Method {
            name,
            parameters,
            no_result,
            rva,
            visibility: match flags & 7 {
                1 => Visibility::Private,
                3 => Visibility::Internal,
                _ => Visibility::Public,
            },
        });
    }
    let mut locals = Vec::new();
    for _ in 0..rows[17] {
        let mut sig = Cursor::new(heaps.blob(tables.index(b)?)?);
        if sig.u8()? != 7 {
            return Err(invalid("unsupported standalone signature"));
        }
        let count = sig.compressed()?;
        if count > 256 {
            return Err(invalid("too many locals"));
        }
        for _ in 0..count {
            if sig.u8()? != 8 {
                return Err(invalid("profile locals must be Int32"));
            }
        }
        sig.end()?;
        locals.push(count);
    }
    let hash = tables.u32()?;
    if !matches!(hash, 0 | 0x8004) {
        return Err(invalid("unsupported assembly hash algorithm"));
    }
    let version = format!(
        "{}.{}.{}.{}",
        tables.u16()?,
        tables.u16()?,
        tables.u16()?,
        tables.u16()?
    );
    if tables.u32()? != 0 || !heaps.blob(tables.index(b)?)?.is_empty() {
        return Err(invalid("profile requires unsigned assembly"));
    }
    let name = heaps.string(tables.index(s)?)?;
    if name.is_empty() || !heaps.string(tables.index(s)?)?.is_empty() {
        return Err(invalid("profile requires a named neutral assembly"));
    }
    let trailing = &tables.data[tables.offset..];
    // CLI writers may append a zero sentinel plus alignment padding.
    if trailing.len() > 4 || trailing.iter().any(|v| *v != 0) {
        return Err(invalid("unexpected table data"));
    }
    let full_name = format!("{name}, Version={version}, Culture=neutral, PublicKeyToken=null");
    let mut module = Module {
        native_descriptors: vec![],
        friend_access: Default::default(),
        object_root: None,
        assemblies: vec![crate::metadata_origin::AssemblyMetadata {
            module_custom_attributes: Default::default(),
            custom_attributes: vec![],
            declaration_modules: None,
            name: name.clone(),
            full_name: full_name.clone(),
            modules: vec![physical_name.clone()],
            references: vec![],
            value_type_references: vec![],
            native_module_bindings: vec![],
            native_type_bindings: vec![],
            array_backing: None,
            constants: vec![],
        }],
        format: 5,
        name,
        revision: Some(version),
        references: Some(vec![]),
        entry: String::new(),
        types: vec![],
        functions: vec![],
    };
    let mut body_budget = 1024 * 1024usize;
    for (index, method) in methods.iter().enumerate() {
        let body = image.method_body(method.rva).map_err(invalid)?;
        body_budget = body_budget
            .checked_sub(body.code.len())
            .ok_or_else(|| invalid("cumulative method bodies exceed 1 MiB profile limit"))?;
        let count = match body.local_signature {
            Some(token) => *locals
                .get((token & 0xffffff) as usize - 1)
                .ok_or_else(|| invalid("invalid local signature token"))?,
            None => 0,
        };
        let code = lower(&body, method, &methods, count)?;
        let origin = crate::metadata_origin::MetadataOrigin {
            full_name: Some(method.name.clone()),
            assembly: full_name.clone(),
            module: physical_name.clone(),
            name: method.name.clone(),
            token: 0x06000001 + index as u32,
            publicly_visible: None,
            member_access: Some(match method.visibility {
                Visibility::Private => crate::metadata_origin::SourceAccess::Private,
                Visibility::Internal => crate::metadata_origin::SourceAccess::Assembly,
                _ => crate::metadata_origin::SourceAccess::Public,
            }),
            declaring_type_token: None,
            field_tokens: vec![],
            field_access: vec![],
            field_readonly: vec![],
            property_tokens: vec![],
            parameter_tokens: vec![0; method.parameters],
            return_token: None,
            generic_parameter_tokens: vec![],
            nullable_annotations: vec![],
        };
        module.functions.push(Function {
            native_interface_slot: None,
            function_type: None,
            boxed_arguments: None,
            value_default_slot: None,
            projects_callable_binding: false,
            namespace: String::new(),
            sequence_points: vec![],
            visibility: method.visibility,
            definition: None,
            custom_attributes: vec![],
            origin: Some(origin),
            name: method.name.clone(),
            owner: None,
            instance: false,
            parameters: vec![Type::Int32; method.parameters],
            parameter_names: vec![],
            parameter_defaults: vec![],
            out_parameters: vec![],
            out_when_true: vec![],
            readonly_parameters: vec![],
            receiver_byref: false,
            receiver_readonly: false,
            is_virtual: false,
            is_override: false,
            interface_implementations: vec![],
            generic_constraints: vec![],
            generic_parameters: vec![],
            generic_arguments: vec![],
            is_abstract: false,
            no_result: method.no_result,
            returns: if method.no_result {
                Type::Void
            } else {
                Type::Int32
            },
            locals: vec![Type::Int32; count],
            local_names: vec![],
            body: code,
            impl_flags: 0,
            pinvoke: None,
        });
    }
    if let Some(token) = image.entry_point_token {
        let method = methods
            .get((token & 0xffffff) as usize - 1)
            .ok_or_else(|| invalid("invalid entry point token"))?;
        if method.parameters != 0 {
            return Err(invalid("profile entry point must have no parameters"));
        }
        module.entry = method.name.clone();
    }
    Ok(PreparedImage::Static(module))
}

fn lower(
    body: &pe::MethodBody<'_>,
    method: &Method,
    methods: &[Method],
    locals: usize,
) -> Result<Vec<Instruction>, Fault> {
    if !body.exception_regions.is_empty() {
        return Err(invalid("EH outside static-call profile"));
    }
    let mut code = Vec::new();
    let mut initialized = vec![body.init_locals; locals];
    if body.init_locals {
        for index in 0..locals {
            code.extend([Instruction::Int(0), Instruction::Store(index)]);
        }
    }
    let mut stack = 0usize;
    let mut returned = false;
    for instruction in body.decode().map_err(invalid)? {
        let error = |message| {
            invalid(format!(
                "{} IL_{:04x}: {message}",
                method.name, instruction.offset
            ))
        };
        if returned {
            return Err(error("instructions after return are outside this profile"));
        }
        let (pop, push, lowered) = match instruction.operation {
            cil::Operation::Nop => (0, 0, None),
            cil::Operation::Int32(value) => (0, 1, Some(Instruction::Int(value))),
            cil::Operation::LoadArgument(index) => {
                if index as usize >= method.parameters {
                    return Err(error("argument index out of range"));
                }
                (0, 1, Some(Instruction::Arg(index as usize)))
            }
            cil::Operation::LoadLocal(index) => {
                if initialized.get(index as usize) != Some(&true) {
                    return Err(error("uninitialized or invalid local"));
                }
                (0, 1, Some(Instruction::Load(index as usize)))
            }
            cil::Operation::StoreLocal(index) => {
                *initialized
                    .get_mut(index as usize)
                    .ok_or_else(|| error("local index out of range"))? = true;
                (1, 0, Some(Instruction::Store(index as usize)))
            }
            cil::Operation::AddChecked => (2, 1, Some(Instruction::AddChecked)),
            cil::Operation::AddCheckedUnsigned => (2, 1, Some(Instruction::AddCheckedUnsigned)),
            cil::Operation::MultiplyChecked => (2, 1, Some(Instruction::MulChecked)),
            cil::Operation::MultiplyCheckedUnsigned => {
                (2, 1, Some(Instruction::MulCheckedUnsigned))
            }
            cil::Operation::SubtractChecked => (2, 1, Some(Instruction::SubChecked)),
            cil::Operation::SubtractCheckedUnsigned => {
                (2, 1, Some(Instruction::SubCheckedUnsigned))
            }
            cil::Operation::Add => (2, 1, Some(Instruction::Add)),
            cil::Operation::Subtract => (2, 1, Some(Instruction::Sub)),
            cil::Operation::Multiply => (2, 1, Some(Instruction::Mul)),
            cil::Operation::CheckedInt8 => (1, 1, Some(Instruction::CheckedInt8)),
            cil::Operation::CheckedUInt8 => (1, 1, Some(Instruction::CheckedUInt8)),
            cil::Operation::CheckedInt16 => (1, 1, Some(Instruction::CheckedInt16)),
            cil::Operation::CheckedUInt16 => (1, 1, Some(Instruction::CheckedUInt16)),
            cil::Operation::CheckedInt32 => (1, 1, Some(Instruction::CheckedInt32)),
            cil::Operation::CheckedUInt32 => (1, 1, Some(Instruction::CheckedUInt32)),
            cil::Operation::CheckedInt64 => (1, 1, Some(Instruction::CheckedInt64)),
            cil::Operation::CheckedUInt64 => (1, 1, Some(Instruction::CheckedUInt64)),
            cil::Operation::CheckedNativeInt => (1, 1, Some(Instruction::CheckedNativeInt)),
            cil::Operation::CheckedNativeUInt => (1, 1, Some(Instruction::CheckedNativeUInt)),
            cil::Operation::CheckedInt8Unsigned => (1, 1, Some(Instruction::CheckedInt8Unsigned)),
            cil::Operation::CheckedUInt8Unsigned => (1, 1, Some(Instruction::CheckedUInt8Unsigned)),
            cil::Operation::CheckedInt16Unsigned => (1, 1, Some(Instruction::CheckedInt16Unsigned)),
            cil::Operation::CheckedUInt16Unsigned => {
                (1, 1, Some(Instruction::CheckedUInt16Unsigned))
            }
            cil::Operation::CheckedInt32Unsigned => (1, 1, Some(Instruction::CheckedInt32Unsigned)),
            cil::Operation::CheckedUInt32Unsigned => {
                (1, 1, Some(Instruction::CheckedUInt32Unsigned))
            }
            cil::Operation::CheckedInt64Unsigned => (1, 1, Some(Instruction::CheckedInt64Unsigned)),
            cil::Operation::CheckedUInt64Unsigned => {
                (1, 1, Some(Instruction::CheckedUInt64Unsigned))
            }
            cil::Operation::CheckedNativeIntUnsigned => {
                (1, 1, Some(Instruction::CheckedNativeIntUnsigned))
            }
            cil::Operation::CheckedNativeUIntUnsigned => {
                (1, 1, Some(Instruction::CheckedNativeUIntUnsigned))
            }
            cil::Operation::ConvertInt32 => (1, 1, Some(Instruction::ConvertInt32)),
            cil::Operation::ConvertInt8 => (1, 1, Some(Instruction::ConvertInt8)),
            cil::Operation::ConvertUInt8 => (1, 1, Some(Instruction::ConvertUInt8)),
            cil::Operation::ConvertInt16 => (1, 1, Some(Instruction::ConvertInt16)),
            cil::Operation::ConvertUInt16 => (1, 1, Some(Instruction::ConvertUInt16)),
            cil::Operation::Negate => (1, 1, Some(Instruction::Negate)),
            cil::Operation::BitAnd => (2, 1, Some(Instruction::BitAnd)),
            cil::Operation::BitOr => (2, 1, Some(Instruction::BitOr)),
            cil::Operation::BitXor => (2, 1, Some(Instruction::BitXor)),
            cil::Operation::BitNot => (1, 1, Some(Instruction::BitNot)),
            cil::Operation::ShiftLeft => (2, 1, Some(Instruction::ShiftLeft)),
            cil::Operation::ShiftRight => (2, 1, Some(Instruction::ShiftRight)),
            cil::Operation::Divide => (2, 1, Some(Instruction::Divide)),
            cil::Operation::Remainder => (2, 1, Some(Instruction::Remainder)),
            cil::Operation::Equal => (2, 1, Some(Instruction::Equal)),
            cil::Operation::Less => (2, 1, Some(Instruction::Less)),
            cil::Operation::Greater => (2, 1, Some(Instruction::Greater)),
            cil::Operation::Dup => (1, 2, Some(Instruction::Dup)),
            cil::Operation::Pop => (1, 0, Some(Instruction::Pop)),
            cil::Operation::Call(token) => {
                if token >> 24 != 6 {
                    return Err(error("profile requires local MethodDef calls"));
                }
                let target = methods
                    .get((token & 0xffffff) as usize - 1)
                    .ok_or_else(|| error("unknown method token"))?;
                (
                    target.parameters,
                    usize::from(!target.no_result),
                    Some(Instruction::Call(FunctionRef {
                        import: None,
                        definition: None,
                        name: target.name.clone(),
                        owner: None,
                        instance: false,
                        generic_arguments: vec![],
                        parameters: vec![Type::Int32; target.parameters],
                    })),
                )
            }
            cil::Operation::Return => {
                if stack != usize::from(!method.no_result) {
                    return Err(error("return stack does not match signature"));
                }
                returned = true;
                (stack, 0, Some(Instruction::Return))
            }
            _ => return Err(error("instruction outside scalar global-method profile")),
        };
        stack = stack
            .checked_sub(pop)
            .ok_or_else(|| error("evaluation stack underflow"))?
            + push;
        if stack > body.max_stack as usize {
            return Err(error("declared maxstack exceeded"));
        }
        if let Some(instruction) = lowered {
            code.push(instruction);
        }
    }
    if !returned {
        return Err(invalid(format!("{}: missing return", method.name)));
    }
    Ok(code)
}

#[cfg(test)]
mod user_string_tests {
    use super::*;

    fn heap(units: &[u16]) -> Vec<u8> {
        let length = units.len() * 2 + 1;
        let mut bytes = vec![0];
        if length < 128 {
            bytes.push(length as u8);
        } else if length < 16384 {
            bytes.extend([(length >> 8) as u8 | 0x80, length as u8]);
        } else {
            bytes.extend([
                (length >> 24) as u8 | 0xc0,
                (length >> 16) as u8,
                (length >> 8) as u8,
                length as u8,
            ]);
        }
        bytes.extend(units.iter().flat_map(|u| u.to_le_bytes()));
        bytes.push(1);
        bytes
    }
    fn read(bytes: &[u8], token: u32) -> Result<String, Fault> {
        Heaps {
            strings: &[0],
            blobs: &[0],
            guids: &[],
            user_strings: bytes,
        }
        .user_string(token)
    }
    #[test]
    fn user_strings_preserve_unicode_and_enforce_utf8_literal_bounds() {
        for text in [String::new(), "Neo ☃😀\0".into(), "a".repeat(65536)] {
            assert_eq!(
                read(&heap(&text.encode_utf16().collect::<Vec<_>>()), 0x70000001).unwrap(),
                text
            );
        }
        assert!(
            read(
                &heap(&"é".repeat(32769).encode_utf16().collect::<Vec<_>>()),
                0x70000001
            )
            .is_err()
        );
        for units in [vec![0xd800], vec![0xdc00], vec![0xd800, 65]] {
            assert!(read(&heap(&units), 0x70000001).is_err());
        }
        for bytes in [
            vec![0, 0],
            vec![0, 2, 0, 0],
            vec![0, 3, 65],
            vec![0, 1, 2],
            vec![1, 1, 0],
        ] {
            assert!(read(&bytes, 0x70000001).is_err());
        }
        for token in [0, 0x70000000, 0x70000010, 0x71000001] {
            assert!(read(&heap(&[]), token).is_err());
        }
    }
}

#[cfg(test)]
mod declaration_stage_tests {
    use super::*;

    #[test]
    fn nominal_declarations_do_not_decode_body_instructions() {
        let mut bytes =
            include_bytes!("../tests/fixtures/cli-nominal-extended/ValueBoxes.dll").to_vec();
        let (offset, expected) = {
            let image = pe::Image::parse(&bytes, pe::Profile::StaticCallsV1).unwrap();
            let PreparedImage::Nominal(declarations) =
                prepare(&image, streams(&image).unwrap()).unwrap()
            else {
                panic!("expected nominal image")
            };
            assert!(declarations.bodies_are_deferred());
            let body = image.method_body(declarations.first_body_rva()).unwrap();
            let offset = body.code.as_ptr() as usize - bytes.as_ptr() as usize;
            let names = declarations
                .types()
                .iter()
                .map(|t| t.name.clone())
                .collect::<Vec<_>>();
            let module = declarations.lower().unwrap();
            assert!(module.functions.iter().any(|f| !f.body.is_empty()));
            (offset, names)
        };
        bytes[offset] = 0xff; // Invalid executable opcode; metadata remains well formed.
        let image = pe::Image::parse(&bytes, pe::Profile::StaticCallsV1).unwrap();
        let PreparedImage::Nominal(declarations) =
            prepare(&image, streams(&image).unwrap()).unwrap()
        else {
            panic!("expected nominal image")
        };
        assert!(declarations.bodies_are_deferred());
        assert_eq!(
            declarations
                .types()
                .iter()
                .map(|t| t.name.clone())
                .collect::<Vec<_>>(),
            expected
        );
        assert!(
            declarations.lower().is_err(),
            "executable admission accepted invalid instructions"
        );
        assert!(crate::metadata_container::decode(&bytes).is_err());
    }

    #[test]
    fn imported_value_signature_uses_selected_declaration_before_lowering() {
        let provider_bytes =
            include_bytes!("../tests/fixtures/cli-nominal-extended/ValueBoxes.dll");
        let provider_image = pe::Image::parse(provider_bytes, pe::Profile::StaticCallsV1).unwrap();
        let PreparedImage::Nominal(provider) =
            prepare(&provider_image, streams(&provider_image).unwrap()).unwrap()
        else {
            panic!("expected nominal declarations");
        };
        let catalog = nominal::DeclarationCatalog::new(&[&provider]).unwrap();
        let bytes = include_bytes!("../tests/fixtures/cli-imported-values/ValueForward.dll");
        let image = pe::Image::parse(bytes, pe::Profile::StaticCallsV1).unwrap();
        assert!(prepare(&image, streams(&image).unwrap()).is_err());
        let prepared =
            prepare_with_catalog(&image, streams(&image).unwrap(), Some(&catalog)).unwrap();
        let module = prepared.lower().unwrap();
        let function = module
            .functions
            .iter()
            .find(|f| f.name == "Forward")
            .unwrap();
        let expected = Type::Scoped {
            module: "ValueBoxes".into(),
            name: "Example.Payload".into(),
            arguments: vec![],
        };
        assert_eq!(function.returns, expected);
        assert_eq!(function.parameters[0], expected);
        assert!(!function.body.is_empty());
        assert!(provider.bodies_are_deferred());
        // Execute the lowered signature with explicit provider/core ownership.
        let seed = crate::assemble(".module System\n.references ()\n").unwrap();
        let provider = prepare(&provider_image, streams(&provider_image).unwrap())
            .unwrap()
            .lower()
            .unwrap();
        let core_identity = &provider.assemblies[0].references[0];
        let core_name = core_identity.split(',').next().unwrap();
        let core_revision = core_identity
            .split("Version=")
            .nth(1)
            .unwrap()
            .split(',')
            .next()
            .unwrap();
        let mut core = crate::assemble(&format!(
            r#".module {core_name}
.revision {core_revision}
.references ()
.type class abstract System.Object
.method instance virtual ToString() -> String
ldstr "Object"
ret
.end
.method instance virtual Equals(System.Object other) -> Boolean
ldc.bool false
ret
.end
.method instance virtual GetHashCode() -> Int32
ldc.i4 0
ret
.end
.end
.type class abstract System.ValueType
.extends System.Object
.end
"#
        ))
        .unwrap();
        core.assemblies[0].full_name = core_identity.clone();
        let root = crate::metadata::TypeDefId {
            module: core_name.into(),
            revision: Some(core_revision.into()),
            index: 0,
        };
        let program = crate::LoadedProgram::with_modules_and_object_root(
            &module,
            &seed,
            &[core, provider],
            &root,
        )
        .unwrap();
        program.verify().unwrap();
        let forward = program
            .resolve_function(
                &crate::assembler::parse_function_ref("Forward([ValueBoxes]Example.Payload)")
                    .unwrap(),
            )
            .unwrap();
        let argument = crate::Value::Object {
            ty: expected,
            fields: vec![crate::Value::Int32(42)],
        };
        assert_eq!(
            forward
                .invoke(vec![argument], crate::Limits::default())
                .unwrap()
                .value,
            crate::Value::Object {
                ty: Type::Named("Example.Payload".into()),
                fields: vec![crate::Value::Int32(42)]
            }
        );
        let wrong = include_bytes!("../tests/fixtures/cli-imported-values/WrongClassForward.dll");
        let wrong = pe::Image::parse(wrong, pe::Profile::StaticCallsV1).unwrap();
        let error = match prepare_with_catalog(&wrong, streams(&wrong).unwrap(), Some(&catalog)) {
            Ok(_) => panic!("CLASS must not describe the imported struct"),
            Err(error) => error,
        };
        assert!(error.to_string().contains("CLASS/VALUETYPE"));
    }

    #[test]
    fn dependency_declarations_keep_exact_scope_and_storage() {
        let provider_bytes =
            include_bytes!("../tests/fixtures/cli-nominal-extended/StringBinding.dll");
        let other_bytes =
            include_bytes!("../tests/fixtures/cli-nominal-extended/RavenStringStorage.dll");
        let consumer_bytes =
            include_bytes!("../tests/fixtures/cli-nominal-extended/StringInstanceConsumer.dll");
        let grapheme_bytes =
            include_bytes!("../tests/fixtures/cli-nominal-extended/GraphemeStorage.dll");
        let value_bytes = include_bytes!("../tests/fixtures/cli-nominal-extended/ValueBoxes.dll");
        let images = [
            provider_bytes.as_slice(),
            other_bytes.as_slice(),
            consumer_bytes.as_slice(),
            grapheme_bytes.as_slice(),
            value_bytes.as_slice(),
        ]
        .iter()
        .map(|bytes| pe::Image::parse(bytes, pe::Profile::StaticCallsV1).unwrap())
        .collect::<Vec<_>>();
        let prepared = images
            .iter()
            .map(|image| prepare(image, streams(image).unwrap()).unwrap())
            .collect::<Vec<_>>();
        let declarations = prepared
            .iter()
            .map(|p| match p {
                PreparedImage::Nominal(d) => d,
                _ => panic!("expected nominal image"),
            })
            .collect::<Vec<_>>();
        let catalog = nominal::DeclarationCatalog::new(&declarations).unwrap();
        let left = catalog
            .resolve(declarations[0].assembly_identity(), "System.String")
            .unwrap();
        let right = catalog
            .resolve(declarations[1].assembly_identity(), "System.String")
            .unwrap();
        assert_ne!(left.assembly, right.assembly);
        assert!(!left.is_value_type && !right.is_value_type);
        assert_eq!(left.storage, Some(&Type::String));
        assert_eq!(left.definition.name, "System.String");
        assert_eq!(left.token >> 24, 2);
        let imported = declarations[2]
            .resolve_reference(0x01000001, &catalog)
            .unwrap();
        assert_eq!(imported.assembly, left.assembly);
        let grapheme = catalog
            .resolve(declarations[3].assembly_identity(), "System.Character")
            .unwrap();
        assert!(grapheme.is_value_type);
        assert_eq!(grapheme.storage, Some(&Type::Char));
        let value = catalog
            .resolve(declarations[4].assembly_identity(), "Example.Payload")
            .unwrap();
        assert!(value.is_value_type);
        assert_eq!(value.storage, None);
        assert!(
            catalog
                .resolve(
                    "Missing, Version=1.0.0.0, Culture=neutral, PublicKeyToken=null",
                    "System.String"
                )
                .is_err()
        );
        let wrong_revision = declarations[0]
            .assembly_identity()
            .replace("Version=1.0.0.0", "Version=2.0.0.0");
        assert_ne!(wrong_revision, declarations[0].assembly_identity());
        assert!(catalog.resolve(&wrong_revision, "System.String").is_err());
        assert!(
            catalog
                .resolve(declarations[0].assembly_identity(), "Missing")
                .is_err()
        );
        assert!(
            declarations[2]
                .resolve_reference(0x02000001, &catalog)
                .is_err()
        );
        assert!(
            declarations[2]
                .resolve_reference(0x01000000, &catalog)
                .is_err()
        );
        assert!(nominal::DeclarationCatalog::new(&[declarations[0], declarations[0]]).is_err());
        assert!(nominal::DeclarationCatalog::new(&vec![declarations[0]; 257]).is_err());
        assert!(declarations.iter().all(|d| d.bodies_are_deferred()));
        for item in prepared {
            item.lower().unwrap();
        }
    }
}
