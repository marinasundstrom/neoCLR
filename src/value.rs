use crate::metadata::Type;

#[derive(Debug, Clone, PartialEq)]
pub enum Value {
    /// Internal reserved array slot; guest element reads fault until initialized.
    Uninitialized(Type),
    Function(crate::Function),
    Void,
    Single(f32),
    Double(f64),
    Int32(i32),
    SByte(i8),
    Byte(u8),
    Int16(i16),
    UInt16(u16),
    Char(String),
    UInt32(u32),
    Int64(i64),
    UInt64(u64),

    IntPtr(isize),
    UIntPtr(usize),
    Boolean(bool),
    /// Noncanonical CLI Boolean storage byte; loads zero-extend to Int32.
    BooleanBits(u8),
    /// Immutable UTF-8 text. Host-owned strings convert with `text.into()`.
    String(crate::StringValue),
    /// Opaque interpreter capability for explicitly admitted Span/Memory metadata.
    MemoryView(crate::MemoryView),
    /// Interpreter storage for explicit erasure, not a guest heap reference.
    Erased(Box<Value>),
    /// Owned metadata snapshot, not an arbitrary-value container or native pointer.
    RuntimeTypeHandle(Box<crate::TypeDescriptor>),
    Array {
        element: Type,
        elements: Vec<Value>,
    },
    Object {
        ty: Type,
        fields: Vec<Value>,
    },
    /// Class, interface or array object reference. Cloning copies identity, never contents.
    ObjectReference(ObjectReference),
    /// Typed null for object-reference storage; not an uninitialized slot or a byref.
    NullObjectReference(Type),
    SlotReference(crate::SlotReference),
    Pointer(crate::memory::Pointer),
    /// An interface projection retaining its managed concrete slot.
    SlotInterface {
        interface: Type,
        receiver: crate::SlotReference,
    },
    InterfaceRef {
        interface: Type,
        receiver: crate::memory::Pointer,
    },
}

/// Heap-only object handle, distinct from a managed byref to a slot.
#[derive(Debug, Clone)]
pub struct ObjectReference {
    pub(crate) reference: crate::SlotReference,
    pub(crate) view: Option<Type>,
}
impl PartialEq for ObjectReference {
    fn eq(&self, other: &Self) -> bool {
        self.reference == other.reference
    }
}
impl ObjectReference {
    /// Concrete allocation type, independent of an interface view.
    pub fn concrete_type(&self) -> Type {
        match self.reference.target() {
            Type::Array(element) => Type::ArrayRef(element.clone()),
            ty => ty.clone(),
        }
    }
    pub fn allocation_id(&self) -> usize {
        self.reference.allocation_id().expect("heap object")
    }
    pub fn target(&self) -> &Type {
        self.view
            .as_ref()
            .unwrap_or_else(|| self.reference.target())
    }
}

impl Value {
    /// Traverse inline payloads at the return boundary. Heap references are not
    /// followed: heap storage independently rejects borrowed capabilities.
    pub(crate) fn check_frame_return(
        &self,
        addresses_frame: impl Fn(&crate::SlotReference) -> bool,
    ) -> Result<(), crate::Fault> {
        // Borrow sibling iterators instead of cloning payloads. Flat records,
        // arrays and ordinary scalar/reference returns need no traversal allocation.
        let mut pending = Vec::new();
        let mut current = std::slice::from_ref(self).iter();
        loop {
            let Some(value) = current.next() else {
                let Some(siblings) = pending.pop() else { break };
                current = siblings;
                continue;
            };
            let reference = match value {
                Self::MemoryView(view) => {
                    view.assigned()?;
                    view.reference()
                }
                Self::SlotReference(reference)
                | Self::SlotInterface {
                    receiver: reference,
                    ..
                } => Some(reference),
                _ => None,
            };
            if reference.is_some_and(&addresses_frame) {
                return Err(crate::Fault::new(
                    "cannot return a managed reference to the current frame",
                ));
            }
            let children = match value {
                Self::Object { fields, .. }
                | Self::Array {
                    elements: fields, ..
                } => Some(fields.as_slice()),
                Self::Erased(value) => Some(std::slice::from_ref(value.as_ref())),
                Self::Function(function) => function.receiver.as_deref().map(std::slice::from_ref),
                _ => None,
            };
            if let Some(children) = children.filter(|children| !children.is_empty()) {
                if current.len() != 0 {
                    pending.push(current);
                }
                current = children.iter();
            }
        }
        Ok(())
    }

    pub(crate) fn check_suspension(&self) -> Result<(), crate::Fault> {
        let mut pending = Vec::new();
        let mut current = std::slice::from_ref(self).iter();
        loop {
            let Some(value) = current.next() else {
                let Some(siblings) = pending.pop() else { break };
                current = siblings;
                continue;
            };
            if matches!(value, Self::MemoryView(view) if view.is_borrowed()) {
                return Err(crate::Fault::new(
                    "borrowed memory views cannot cross suspension",
                ));
            }
            let children = match value {
                Self::Object { fields, .. }
                | Self::Array {
                    elements: fields, ..
                } => Some(fields.as_slice()),
                Self::Erased(value) => Some(std::slice::from_ref(value.as_ref())),
                Self::Function(function) => function.receiver.as_deref().map(std::slice::from_ref),
                _ => None,
            };
            if let Some(children) = children.filter(|children| !children.is_empty()) {
                if current.len() != 0 {
                    pending.push(current);
                }
                current = children.iter();
            }
        }
        Ok(())
    }

    pub(crate) fn initialized(&self) -> Result<&Self, crate::Fault> {
        if let Self::MemoryView(view) = self {
            view.assigned()?;
        }
        if matches!(self, Self::Char(value) if unicode_segmentation::UnicodeSegmentation::graphemes(value.as_str(), true).count() != 1)
        {
            return Err(crate::Fault::new(
                "Char requires exactly one extended grapheme cluster",
            ));
        }
        if matches!(self, Self::Uninitialized(_)) {
            Err(crate::Fault::new("read of uninitialized array element"))
        } else {
            Ok(self)
        }
    }
    /// Values embedded in fields, erased payloads or heap storage may only carry
    /// heap-backed references. A scoped reference cannot acquire a longer lifetime.
    pub(crate) fn ensure_heap_references(&self) -> Result<(), crate::Fault> {
        let mut pending = vec![self];
        while let Some(value) = pending.pop() {
            match value {
                Self::MemoryView(view) => {
                    if view.is_borrowed() {
                        return Err(crate::Fault::new(
                            "borrowed memory views cannot escape into stored values",
                        ));
                    }
                    view.assigned()?;
                }
                Self::ObjectReference(object) => object.reference.assigned()?,
                Self::Function(d) => pending.extend(d.receiver.as_deref()),
                Self::SlotReference(reference)
                | Self::SlotInterface {
                    receiver: reference,
                    ..
                } => {
                    if reference.allocation_id().is_none() {
                        return Err(crate::Fault::new(
                            "frame-backed references cannot escape into stored values",
                        ));
                    }
                    reference.assigned()?;
                }
                Self::Object { fields, .. }
                | Self::Array {
                    elements: fields, ..
                } => pending.extend(fields),
                Self::Erased(value) => pending.push(value),
                _ => (),
            }
        }
        Ok(())
    }

    pub(crate) fn erase(self, ty: &Type) -> Result<Self, crate::Fault> {
        let value = self.for_storage(ty)?;
        // Erasure permits recursive value shapes. Bound their copy/drop depth before
        // installing another wrapper, without following native pointers or Ref handles.
        let mut pending = vec![(&value, 1usize)];
        let mut remaining = 16_384usize;
        while let Some((item, depth)) = pending.pop() {
            if depth > 64 || remaining == 0 {
                return Err(crate::Fault::new(
                    "erased value exceeds depth or complexity limit",
                ));
            }
            remaining -= 1;
            match item {
                Self::MemoryView(view) if view.is_borrowed() => {
                    return Err(crate::Fault::new("borrowed memory views cannot be erased"));
                }
                Self::SlotReference(reference)
                | Self::SlotInterface {
                    receiver: reference,
                    ..
                } if reference.allocation_id().is_none() => {
                    return Err(crate::Fault::new(
                        "frame-backed references cannot be erased",
                    ));
                }
                Self::Erased(payload) => {
                    pending.push((payload, depth + 1));
                }
                Self::Function(function) => {
                    pending.extend(
                        function
                            .receiver
                            .as_deref()
                            .map(|receiver| (receiver, depth + 1)),
                    );
                }
                Self::Object { fields, .. }
                | Self::Array {
                    elements: fields, ..
                } => {
                    pending.extend(fields.iter().map(|field| (field, depth + 1)));
                }
                _ => {}
            }
        }
        Ok(Self::Erased(Box::new(value)))
    }

    pub fn ty(&self) -> Type {
        #[cfg(all(target_os = "macos", feature = "experimental-framework-facts"))]
        let _scope = crate::framework_facts::allocation_subscope(0, 7);
        match self {
            Self::Uninitialized(ty) => ty.clone(),
            Self::Function(d) => d.view.as_ref().unwrap_or(&d.ty).clone(),
            Self::Void => Type::Void,
            Self::Single(_) => Type::Single,
            Self::Double(_) => Type::Double,
            Self::Int32(_) => Type::Int32,
            Self::SByte(_) => Type::SByte,
            Self::Byte(_) => Type::Byte,
            Self::Int16(_) => Type::Int16,
            Self::UInt16(_) => Type::UInt16,
            Self::Char(_) => Type::Char,
            Self::UInt32(_) => Type::UInt32,
            Self::Int64(_) => Type::Int64,
            Self::UInt64(_) => Type::UInt64,
            Self::IntPtr(_) => Type::IntPtr,
            Self::UIntPtr(_) => Type::UIntPtr,
            Self::Boolean(_) | Self::BooleanBits(_) => Type::Boolean,
            Self::String(_) => Type::String,
            Self::MemoryView(view) => view.ty(),
            Self::Erased(_) => Type::Value,
            Self::RuntimeTypeHandle(_) => Type::RuntimeTypeHandle,
            Self::Object { ty, .. } => ty.clone(),
            Self::ObjectReference(object) => object.target().clone(),
            Self::NullObjectReference(ty) => ty.clone(),
            Self::Array { element, .. } => Type::Array(Box::new(element.clone())),
            Self::SlotInterface {
                interface,
                receiver,
            } => {
                if receiver.is_readonly() {
                    Type::ReadOnlyByRef(Box::new(interface.clone()))
                } else {
                    Type::ByRef(Box::new(interface.clone()))
                }
            }
            Self::InterfaceRef { interface, .. } => Type::InterfaceRef(Box::new(interface.clone())),
            Self::SlotReference(reference) => {
                if reference.is_readonly() {
                    Type::ReadOnlyByRef(Box::new(reference.target().clone()))
                } else {
                    Type::ByRef(Box::new(reference.target().clone()))
                }
            }
            Self::Pointer(pointer) => Type::Ptr(Box::new(pointer.target.clone())),
        }
    }

    pub(crate) fn boolean_byte(bits: u8) -> Self {
        match bits {
            0 => Self::Boolean(false),
            1 => Self::Boolean(true),
            other => Self::BooleanBits(other),
        }
    }

    /// Storage signatures remain precise; small integers load as Int32.
    pub(crate) fn on_stack(self) -> Self {
        match self {
            Self::Boolean(n) => Self::Int32(i32::from(n)),
            Self::BooleanBits(n) => Self::Int32(i32::from(n)),
            Self::Single(n) => Self::Double(n as f64),
            Self::SByte(n) => Self::Int32(n as _),
            Self::Byte(n) => Self::Int32(n as _),
            Self::Int16(n) => Self::Int32(n as _),
            Self::UInt16(n) => Self::Int32(n as _),
            Self::UInt32(n) => Self::Int32(n as _),
            Self::UInt64(n) => Self::Int64(n as _),
            value => value,
        }
    }

    /// Apply nominal reference assignability before enforcing exact slot representation.
    pub(crate) fn for_storage_in(
        self,
        module: &crate::Module,
        ty: &Type,
    ) -> Result<Self, crate::Fault> {
        if crate::memory_view_contract::kind(module, ty).is_some()
            && !matches!(self, Self::MemoryView(_))
        {
            return Err(crate::Fault::new(
                "opaque memory-view storage requires a runtime view",
            ));
        }
        if crate::compositions::is_compound(ty) {
            match &self {
                Self::NullObjectReference(_) => (),
                Self::Function(binding)
                    if crate::compositions::matches_object(module, &binding.ty, ty) => {}
                Self::ObjectReference(object)
                    if crate::compositions::matches_object(module, &object.concrete_type(), ty) => {
                }
                _ => {
                    return Err(crate::Fault::coded(
                        crate::FaultCode::InvalidCast,
                        "value does not satisfy compound reference storage",
                    ));
                }
            }
        }
        if self.ty() != *ty && module.reference_assignable(&self.ty(), ty) {
            match self {
                Self::ObjectReference(mut object) => {
                    object.reference.assigned()?;
                    object.view = Some(ty.clone());
                    return Ok(Self::ObjectReference(object));
                }
                Self::Function(mut binding) => {
                    binding.view = (*ty != binding.ty).then(|| ty.clone());
                    return Ok(Self::Function(binding));
                }
                Self::NullObjectReference(_) => return Ok(Self::NullObjectReference(ty.clone())),
                other => return other.for_storage(ty),
            }
        }
        self.for_storage(ty)
    }

    /// CLI integer storage truncates a stack integer to the destination width.
    pub(crate) fn for_storage(self, ty: &Type) -> Result<Self, crate::Fault> {
        self.initialized()?;
        let mut value = match (&self, ty) {
            (Self::BooleanBits(n), Type::Boolean) => Self::boolean_byte(*n),
            (Self::Int32(n), Type::Boolean) => Self::boolean_byte(*n as u8),
            (Self::Double(n), Type::Single) => Self::Single(*n as f32),
            (Self::Int32(n), Type::SByte) => Self::SByte(*n as i8),
            (Self::Int32(n), Type::Byte) => Self::Byte(*n as u8),
            (Self::Int32(n), Type::Int16) => Self::Int16(*n as i16),
            (Self::Int32(n), Type::UInt16) => Self::UInt16(*n as u16),
            (Self::Int32(n), Type::UInt32) => Self::UInt32(*n as u32),
            (Self::Int64(n), Type::UInt64) => Self::UInt64(*n as u64),
            _ => self,
        };
        if let Type::ReadOnlyByRef(target) = ty {
            if value.ty() == Type::ByRef(target.clone()) {
                match &mut value {
                    Self::SlotReference(reference)
                    | Self::SlotInterface {
                        receiver: reference,
                        ..
                    } => reference.restrict_readonly(),
                    _ => (),
                }
            }
        }
        if matches!(value.ty(), Type::ReadOnlyByRef(_)) && matches!(ty, Type::ByRef(_)) {
            return Err(crate::Fault::new(
                "readonly reference cannot satisfy writable storage contract",
            ));
        }
        if value.ty() == *ty {
            Ok(value)
        } else {
            Err(crate::Fault::new(format!(
                "expected {ty:?}, got {:?}",
                value.ty()
            )))
        }
    }
}
