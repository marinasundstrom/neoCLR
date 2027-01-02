//! Explicit native service implementations after original-scope verification and
//! closed-world selection. Ordinary managed wrappers are never replaced.
use neoclr::metadata::{Instruction as Op, Type};
use serde_json::{Value, json};
type Error = Box<dyn std::error::Error>;

pub fn user_fault(input: &mut neoclr::Module, selection: &Value) -> Result<Value, Error> {
    let mut bindings = vec![];
    for row in selection["functions"]
        .as_array()
        .ok_or("missing selection inventory")?
    {
        let legacy =
            row["name"] == "neoCLR.Runtime.Fault" && row["definition"]["module"] == "System";
        let source_owned = row["name"] == "neoCLR.Runtime.Fail";
        if !legacy && !source_owned {
            continue;
        }
        let index = row["compiledIndex"]
            .as_u64()
            .ok_or("missing compiled index")? as usize;
        let never = input.is_core_never(&input.functions[index].returns);
        let f = &mut input.functions[index];
        let valid_return = (f.returns == Type::Void && (!source_owned || f.no_result))
            || (source_owned && never && !f.no_result);
        if f.name != row["name"].as_str().unwrap()
            || f.owner.is_some()
            || f.instance
            || f.receiver_byref
            || f.receiver_readonly
            || f.parameters != [Type::String]
            || !valid_return
            || f.impl_flags != 0x1000
            || f.pinvoke.is_some()
            || !f.body.is_empty()
            || !f.locals.is_empty()
            || f.is_virtual
            || f.is_override
            || f.is_abstract
            || !f.generic_parameters.is_empty()
            || !f.generic_arguments.is_empty()
            || !f.generic_constraints.is_empty()
            || !f.interface_implementations.is_empty()
            || !f.out_parameters.is_empty()
            || !f.out_when_true.is_empty()
            || !f.readonly_parameters.is_empty()
        {
            return Err("native UserFault binding requires exact neoCLR.Runtime.Fault(String) -> void (legacy value returns pending migration) or neoCLR.Runtime.Fail(String) -> Never (previously void) InternalCall contract".into());
        }
        // The supplied String remains a normal argument. Diagnostic lowering uses
        // the explicit binding index to capture that message at the terminal site.
        f.impl_flags = 0;
        f.body = vec![Op::Fault("native UserFault service".into())];
        bindings.push(json!({"definition": row["definition"], "name": row["name"],
            "compiledIndex": row["compiledIndex"], "implementation": "terminal-user-fault-v1",
            "status": 4, "diagnostics": "UTF-8 message and managed frames; caller-owned ABI v3"}));
    }
    Ok(json!(bindings))
}

/// Bind only the verified reserved service, never its public managed wrapper.
pub fn console_read_byte(
    input: &mut neoclr::Module,
    selection: &Value,
) -> Result<Vec<Value>, Error> {
    let mut bindings = vec![];
    for row in selection["functions"]
        .as_array()
        .ok_or("missing selection inventory")?
    {
        let name = row["name"].as_str().unwrap_or("");
        let (parameters, returns, implementation, symbol) = match name {
            "neoCLR.Runtime.ConsoleReadByte" => (
                vec![],
                Type::Value,
                "console-read-byte-v1",
                "neoclr_console_read_byte_v1",
            ),
            "neoCLR.Runtime.ConsoleTerminalOpen" => (
                vec![Type::Boolean],
                Type::Int32,
                "console-terminal-open-v1",
                "neoclr_terminal_scope_open_v1",
            ),
            "neoCLR.Runtime.ConsoleTerminalReadByte" => (
                vec![Type::Int32, Type::Int32],
                Type::Int32,
                "console-terminal-read-byte-v1",
                "neoclr_terminal_scope_read_byte_v1",
            ),
            "neoCLR.Runtime.ConsoleTerminalClose" => (
                vec![Type::Int32],
                Type::Int32,
                "console-terminal-close-v1",
                "neoclr_terminal_scope_close_v1",
            ),
            _ => continue,
        };
        let f = &mut input.functions[row["compiledIndex"]
            .as_u64()
            .ok_or("missing compiled index")? as usize];
        if f.name != name
            || f.owner.is_some()
            || f.instance
            || f.receiver_byref
            || f.receiver_readonly
            || f.parameters != parameters
            || f.returns != returns
            || f.no_result
            || f.impl_flags != 0x1000
            || f.pinvoke.is_some()
            || !f.body.is_empty()
            || !f.locals.is_empty()
            || f.is_virtual
            || f.is_override
            || f.is_abstract
            || !f.generic_parameters.is_empty()
            || !f.generic_arguments.is_empty()
            || !f.generic_constraints.is_empty()
            || !f.interface_implementations.is_empty()
            || !f.out_parameters.is_empty()
            || !f.out_when_true.is_empty()
            || !f.readonly_parameters.is_empty()
        {
            return Err("native byte input binding requires exact neoCLR.Runtime.ConsoleReadByte() -> System.Value InternalCall contract".into());
        }
        // A verifiable private placeholder. Only this reported definition is lowered
        // to the native service; no opcode or guest name is an intrinsic by itself.
        f.impl_flags = 0;
        f.body = if returns == Type::Value {
            vec![Op::Void, Op::PackValue(Type::Void), Op::Return]
        } else {
            vec![Op::Int(0), Op::Return]
        };
        bindings.push(json!({"definition": row["definition"], "name": row["name"],
            "compiledIndex": row["compiledIndex"], "implementation": implementation,
            "symbol": symbol}));
    }
    Ok(bindings)
}

/// Output service used by the ordinary string, Boolean and empty-line wrappers.
pub fn console_write_line(
    input: &mut neoclr::Module,
    selection: &Value,
) -> Result<Vec<Value>, Error> {
    let mut bindings = vec![];
    for row in selection["functions"]
        .as_array()
        .ok_or("missing selection inventory")?
    {
        if row["name"] != "neoCLR.Runtime.WriteLine" {
            continue;
        }
        let f = &mut input.functions[row["compiledIndex"]
            .as_u64()
            .ok_or("missing compiled index")? as usize];
        if f.name != "neoCLR.Runtime.WriteLine"
            || f.owner.is_some()
            || f.instance
            || f.receiver_byref
            || f.receiver_readonly
            || f.parameters != [Type::String]
            || f.returns != Type::Void
            || f.impl_flags != 0x1000
            || f.pinvoke.is_some()
            || !f.body.is_empty()
            || !f.locals.is_empty()
            || f.is_virtual
            || f.is_override
            || f.is_abstract
            || !f.generic_parameters.is_empty()
            || !f.generic_arguments.is_empty()
            || !f.generic_constraints.is_empty()
            || !f.interface_implementations.is_empty()
            || !f.out_parameters.is_empty()
            || !f.out_when_true.is_empty()
            || !f.readonly_parameters.is_empty()
        {
            return Err("native line output binding requires exact neoCLR.Runtime.WriteLine(String) -> Void/void InternalCall contract".into());
        }
        f.impl_flags = 0;
        f.body = if f.no_result {
            vec![Op::Return]
        } else {
            vec![Op::Void, Op::Return]
        };
        bindings.push(json!({"definition": row["definition"], "name": row["name"],
            "compiledIndex": row["compiledIndex"], "implementation": "console-write-line-v1",
            "symbol": "neoclr_console_write_line_utf8_v1"}));
    }
    Ok(bindings)
}

/// Explicit formatting producer for invocation-owned String data.
pub fn int32_to_string(input: &mut neoclr::Module, selection: &Value) -> Result<Vec<Value>, Error> {
    let mut bindings = vec![];
    for row in selection["functions"]
        .as_array()
        .ok_or("missing selection inventory")?
    {
        if row["name"] != "neoCLR.Runtime.Int32ToString" {
            continue;
        }
        let f = &mut input.functions[row["compiledIndex"]
            .as_u64()
            .ok_or("missing compiled index")? as usize];
        if f.name != "neoCLR.Runtime.Int32ToString"
            || f.owner.is_some()
            || f.instance
            || f.receiver_byref
            || f.receiver_readonly
            || f.parameters != [Type::Int32]
            || f.returns != Type::String
            || f.no_result
            || f.impl_flags != 0x1000
            || f.pinvoke.is_some()
            || !f.body.is_empty()
            || !f.locals.is_empty()
            || f.is_virtual
            || f.is_override
            || f.is_abstract
            || !f.generic_parameters.is_empty()
            || !f.generic_arguments.is_empty()
            || !f.generic_constraints.is_empty()
            || !f.interface_implementations.is_empty()
            || !f.out_parameters.is_empty()
            || !f.out_when_true.is_empty()
            || !f.readonly_parameters.is_empty()
        {
            return Err("native formatting binding requires exact neoCLR.Runtime.Int32ToString(Int32) -> String InternalCall contract".into());
        }
        f.impl_flags = 0;
        f.body = vec![Op::String(String::new()), Op::Return];
        bindings.push(json!({"definition": row["definition"], "name": row["name"],
            "compiledIndex": row["compiledIndex"], "implementation": "int32-to-string-v1",
            "symbol": "neoclr_int32_to_string_v1", "storage": "caller-owned-text-arena-v4"}));
    }
    Ok(bindings)
}

/// UTF-8 grapheme characters retain immutable text; validation uses the same
/// pinned Unicode segmentation dependency as the interpreter, statically linked.
pub fn character_text(input: &mut neoclr::Module, selection: &Value) -> Result<Vec<Value>, Error> {
    let mut bindings = vec![];
    for row in selection["functions"]
        .as_array()
        .ok_or("missing selection inventory")?
    {
        let (parameter, result, implementation) = match row["name"].as_str() {
            Some("neoCLR.Runtime.CharFromString") => {
                (Type::String, Type::Char, "char-from-string-v1")
            }
            Some("neoCLR.Runtime.CharText") => (Type::Char, Type::String, "char-text-v1"),
            _ => continue,
        };
        let f = &mut input.functions[row["compiledIndex"]
            .as_u64()
            .ok_or("missing compiled index")? as usize];
        if f.name != row["name"].as_str().unwrap()
            || f.owner.is_some()
            || f.instance
            || f.receiver_byref
            || f.receiver_readonly
            || f.parameters != [parameter]
            || f.returns != result
            || f.no_result
            || f.impl_flags != 0x1000
            || f.pinvoke.is_some()
            || !f.body.is_empty()
            || !f.locals.is_empty()
            || f.is_virtual
            || f.is_override
            || f.is_abstract
            || !f.generic_parameters.is_empty()
            || !f.generic_arguments.is_empty()
            || !f.generic_constraints.is_empty()
            || !f.interface_implementations.is_empty()
            || !f.out_parameters.is_empty()
            || !f.out_when_true.is_empty()
            || !f.readonly_parameters.is_empty()
        {
            return Err("native character binding requires exact CharFromString(String) -> Char or CharText(Char) -> String InternalCall contract".into());
        }
        f.impl_flags = 0;
        if result == Type::Char {
            f.locals = vec![Type::Char];
            f.body = vec![
                Op::LocalAddress(0),
                Op::InitializeObject(Type::Char),
                Op::Load(0),
                Op::Return,
            ];
        } else {
            f.body = vec![Op::String(String::new()), Op::Return];
        }
        bindings.push(json!({"definition": row["definition"], "name": row["name"],
            "compiledIndex": row["compiledIndex"], "implementation": implementation,
            "validationSymbol": if result == Type::Char { Some("neoclr_is_single_grapheme_v1") } else { None },
            "storage": "borrowed immutable image or invocation text; no allocation"}));
    }
    Ok(bindings)
}

/// Explicit primitive parsing, wide integer formatting and native-width conversion.
pub fn integer_text(input: &mut neoclr::Module, selection: &Value) -> Result<Vec<Value>, Error> {
    let mut bindings = vec![];
    for row in selection["functions"]
        .as_array()
        .ok_or("missing selection inventory")?
    {
        let (parameter, result, implementation) = match row["name"].as_str() {
            Some("neoCLR.Runtime.ParseSByte") => (Type::String, Type::Value, "parse-sbyte-v1"),
            Some("neoCLR.Runtime.ParseByte") => (Type::String, Type::Value, "parse-byte-v1"),
            Some("neoCLR.Runtime.ParseInt16") => (Type::String, Type::Value, "parse-int16-v1"),
            Some("neoCLR.Runtime.ParseUInt16") => (Type::String, Type::Value, "parse-uint16-v1"),
            Some("neoCLR.Runtime.ParseUInt32") => (Type::String, Type::Value, "parse-uint32-v1"),
            Some("neoCLR.Runtime.ParseUInt64") => (Type::String, Type::Value, "parse-uint64-v1"),
            Some("neoCLR.Runtime.ParseSingle") => (Type::String, Type::Value, "parse-single-v1"),
            Some("neoCLR.Runtime.ParseDouble") => (Type::String, Type::Value, "parse-double-v1"),
            Some("neoCLR.Runtime.ParseBoolean") => (Type::String, Type::Value, "parse-boolean-v1"),
            Some("neoCLR.Runtime.ParseInt64") => (Type::String, Type::Value, "parse-int64-v1"),
            Some("neoCLR.Runtime.ParseInt32") => (Type::String, Type::Value, "parse-int32-v1"),
            Some("neoCLR.Runtime.FormatGroupedSingle") => {
                (Type::Single, Type::String, "single-grouped-format-v1")
            }
            Some("neoCLR.Runtime.FormatSingle") => (Type::Single, Type::String, "single-format-v1"),
            Some("neoCLR.Runtime.FormatGroupedDouble") => {
                (Type::Double, Type::String, "double-grouped-format-v1")
            }
            Some("neoCLR.Runtime.FormatDouble") => (Type::Double, Type::String, "double-format-v1"),
            Some("neoCLR.Runtime.Int64ToString") => {
                (Type::Int64, Type::String, "int64-to-string-v1")
            }
            Some("neoCLR.Runtime.UInt64ToString") => {
                (Type::UInt64, Type::String, "uint64-to-string-v1")
            }
            Some("neoCLR.Runtime.IntPtrToInt64") => {
                (Type::IntPtr, Type::Int64, "native-integer-to64-v1")
            }
            Some("neoCLR.Runtime.UIntPtrToUInt64") => {
                (Type::UIntPtr, Type::UInt64, "native-integer-to64-v1")
            }
            _ => continue,
        };
        let f = &mut input.functions[row["compiledIndex"]
            .as_u64()
            .ok_or("missing compiled index")? as usize];
        if f.name != row["name"].as_str().unwrap()
            || f.owner.is_some()
            || f.instance
            || f.receiver_byref
            || f.receiver_readonly
            || f.parameters
                != if matches!(implementation, "single-format-v1" | "double-format-v1") {
                    vec![parameter, Type::Int32, Type::Int32, Type::Boolean]
                } else if matches!(
                    implementation,
                    "single-grouped-format-v1" | "double-grouped-format-v1"
                ) {
                    vec![parameter, Type::Int32, Type::Int32, Type::Int32]
                } else {
                    vec![parameter]
                }
            || f.returns != result
            || f.no_result
            || f.impl_flags != 0x1000
            || f.pinvoke.is_some()
            || !f.body.is_empty()
            || !f.locals.is_empty()
            || f.is_virtual
            || f.is_override
            || f.is_abstract
            || !f.generic_parameters.is_empty()
            || !f.generic_arguments.is_empty()
            || !f.generic_constraints.is_empty()
            || !f.interface_implementations.is_empty()
            || !f.out_parameters.is_empty()
            || !f.out_when_true.is_empty()
            || !f.readonly_parameters.is_empty()
        {
            return Err("native integer text binding requires exact reserved Int32/Int64 parsing or other primitive parsing, integer/floating formatting or native-integer conversion InternalCall contract".into());
        }
        f.impl_flags = 0;
        f.body = if result == Type::String {
            vec![Op::String(String::new()), Op::Return]
        } else if result == Type::Value {
            vec![Op::Void, Op::PackValue(Type::Void), Op::Return]
        } else {
            vec![Op::Int64(0), Op::Return]
        };
        bindings.push(json!({"definition": row["definition"], "name": row["name"],
            "compiledIndex": row["compiledIndex"], "implementation": implementation,
            "nativePrimitiveParser": implementation.starts_with("parse-") && !matches!(implementation, "parse-int32-v1" | "parse-int64-v1"),
            "symbol": match implementation {
                "parse-sbyte-v1" => Some("neoclr_parse_sbyte_v1"),
                "parse-byte-v1" => Some("neoclr_parse_byte_v1"),
                "parse-int16-v1" => Some("neoclr_parse_int16_v1"),
                "parse-uint16-v1" => Some("neoclr_parse_uint16_v1"),
                "parse-uint32-v1" => Some("neoclr_parse_uint32_v1"),
                "parse-uint64-v1" => Some("neoclr_parse_uint64_v1"),
                "parse-single-v1" => Some("neoclr_parse_single_v1"),
                "parse-double-v1" => Some("neoclr_parse_double_v1"),
                "parse-boolean-v1" => Some("neoclr_parse_boolean_v1"),
                "parse-int64-v1" => Some("neoclr_parse_int64_v1"),
                "parse-int32-v1" => Some("neoclr_parse_int32_v1"),
                "single-grouped-format-v1" => Some("neoclr_single_grouped_format_v1"),
                "single-format-v1" => Some("neoclr_single_format_v1"),
                "double-grouped-format-v1" => Some("neoclr_double_grouped_format_v1"),
                "double-format-v1" => Some("neoclr_double_format_v1"),
                "int64-to-string-v1" => Some("neoclr_int64_to_string_v1"),
                "uint64-to-string-v1" => Some("neoclr_uint64_to_string_v1"),
                _ => None,
            }, "storage": if result == Type::String { "caller-owned-text-arena-v4" } else if result == Type::Value { "allocation-free erased primitive or typed status payload" } else { "64-bit target bit-preserving conversion" }}));
    }
    Ok(bindings)
}

/// Raw stream services keep recoverable I/O/range errors in managed Result wrappers.
pub fn console_stream_output(
    input: &mut neoclr::Module,
    selection: &Value,
) -> Result<Vec<Value>, Error> {
    let mut bindings = vec![];
    for row in selection["functions"]
        .as_array()
        .ok_or("missing selection inventory")?
    {
        let name = row["name"].as_str().unwrap();
        let index = row["compiledIndex"]
            .as_u64()
            .ok_or("missing compiled index")? as usize;
        let memory_parameters = &input.functions[index].parameters;
        let readonly_memory = matches!(memory_parameters.as_slice(), [Type::Boolean, ty]
            if input.type_definition(ty).is_some_and(|t|
                crate::memory_views::byte_memory(t) &&
                matches!(t.memory_view, Some(neoclr::metadata::MemoryViewKind::ReadOnlyMemory | neoclr::metadata::MemoryViewKind::ReadOnlySpan))));
        let (parameters, implementation, symbol) = match name {
            "neoCLR.Runtime.ConsoleWriteBytes" if readonly_memory => (
                memory_parameters.clone(),
                "console-write-memory-v1",
                "neoclr_console_write_bytes_v1",
            ),
            "neoCLR.Runtime.ConsoleWriteBytes" => (
                vec![
                    Type::Boolean,
                    Type::ArrayRef(Box::new(Type::Byte)),
                    Type::Int32,
                    Type::Int32,
                ],
                "console-write-bytes-v1",
                "neoclr_console_write_bytes_v1",
            ),
            "neoCLR.Runtime.ConsoleFlush" => (
                vec![Type::Boolean],
                "console-flush-v1",
                "neoclr_console_flush_v1",
            ),
            _ => continue,
        };
        let f = &mut input.functions[row["compiledIndex"]
            .as_u64()
            .ok_or("missing compiled index")? as usize];
        if f.name != name
            || f.owner.is_some()
            || f.instance
            || f.receiver_byref
            || f.receiver_readonly
            || f.parameters != parameters
            || f.returns != Type::Value
            || f.no_result
            || f.impl_flags != 0x1000
            || f.pinvoke.is_some()
            || !f.body.is_empty()
            || !f.locals.is_empty()
            || f.is_virtual
            || f.is_override
            || f.is_abstract
            || !f.generic_parameters.is_empty()
            || !f.generic_arguments.is_empty()
            || !f.generic_constraints.is_empty()
            || !f.interface_implementations.is_empty()
            || !f.out_parameters.is_empty()
            || !f.out_when_true.is_empty()
            || !f.readonly_parameters.is_empty()
        {
            return Err("native stream output binding requires exact ConsoleWriteBytes(Boolean, ReadOnlySpan<Byte> or ReadOnlyMemory<Byte>) (legacy array/range accepted for bootstrap) or ConsoleFlush(Boolean) -> Value InternalCall contract".into());
        }
        f.impl_flags = 0;
        f.body = vec![Op::Int(0), Op::PackValue(Type::Int32), Op::Return];
        bindings.push(json!({"definition":row["definition"],"name":row["name"],"compiledIndex":row["compiledIndex"],"implementation":implementation,"symbol":symbol}));
    }
    Ok(bindings)
}

/// UTF-8-native text operations; ordinary String wrappers remain CIL.
/// Lexical paths for the selected target.
pub fn paths(
    input: &mut neoclr::Module,
    selection: &Value,
    windows: bool,
) -> Result<Vec<Value>, Error> {
    let mut bindings = vec![];
    for row in selection["functions"]
        .as_array()
        .ok_or("missing selection inventory")?
    {
        let (name, arity, implementation, symbol) = match row["name"].as_str() {
            Some("neoCLR.Runtime.PathCombine") => (
                "neoCLR.Runtime.PathCombine",
                2,
                "path-combine-unix-v1",
                "neoclr_path_combine_unix_v1",
            ),
            Some("neoCLR.Runtime.PathGetFileName") => (
                "neoCLR.Runtime.PathGetFileName",
                1,
                "path-file-name-unix-v1",
                "neoclr_path_file_name_unix_v1",
            ),
            _ => continue,
        };
        let f = &mut input.functions[row["compiledIndex"]
            .as_u64()
            .ok_or("missing compiled index")? as usize];
        if f.name != name
            || f.owner.is_some()
            || f.instance
            || f.receiver_byref
            || f.receiver_readonly
            || f.parameters != vec![Type::String; arity]
            || f.returns != Type::String
            || f.no_result
            || f.impl_flags != 0x1000
            || f.pinvoke.is_some()
            || !f.body.is_empty()
            || !f.locals.is_empty()
            || f.is_virtual
            || f.is_override
            || f.is_abstract
            || !f.generic_parameters.is_empty()
            || !f.generic_arguments.is_empty()
            || !f.generic_constraints.is_empty()
            || !f.interface_implementations.is_empty()
            || !f.out_parameters.is_empty()
            || !f.out_when_true.is_empty()
            || !f.readonly_parameters.is_empty()
        {
            return Err("native paths require exact PathCombine(String, String) -> String or PathGetFileName(String) -> String InternalCall contracts".into());
        }
        f.impl_flags = 0;
        f.body = vec![Op::String(String::new()), Op::Return];
        let platform = if windows { "windows" } else { "unix" };
        let implementation = implementation.replace("unix", platform);
        let symbol = symbol.replace("unix", platform);
        bindings.push(json!({"definition":row["definition"],"name":row["name"],"compiledIndex":row["compiledIndex"],
            "implementation":implementation,"symbol":symbol,"semantics":format!("lexical UTF-8, {platform} separators; no normalization or filesystem access")}));
    }
    Ok(bindings)
}

/// Explicit bounded file-output service; Result construction remains managed CIL.
pub fn file_output(input: &mut neoclr::Module, selection: &Value) -> Result<Vec<Value>, Error> {
    let mut bindings = vec![];
    for row in selection["functions"]
        .as_array()
        .ok_or("missing selection inventory")?
    {
        if row["name"] != "neoCLR.Runtime.WriteAllText"
            && row["name"] != "neoCLR.Runtime.AppendAllText"
        {
            continue;
        }
        let append = row["name"] == "neoCLR.Runtime.AppendAllText";
        let name = if append {
            "neoCLR.Runtime.AppendAllText"
        } else {
            "neoCLR.Runtime.WriteAllText"
        };
        let f = &mut input.functions[row["compiledIndex"]
            .as_u64()
            .ok_or("missing compiled index")? as usize];
        if f.name != name
            || f.owner.is_some()
            || f.instance
            || f.receiver_byref
            || f.receiver_readonly
            || f.parameters != vec![Type::String, Type::String, Type::Int32]
            || f.returns != Type::Int32
            || f.no_result
            || f.impl_flags != 0x1000
            || f.pinvoke.is_some()
            || !f.body.is_empty()
            || !f.locals.is_empty()
            || f.is_virtual
            || f.is_override
            || f.is_abstract
            || !f.generic_parameters.is_empty()
            || !f.generic_arguments.is_empty()
            || !f.generic_constraints.is_empty()
            || !f.interface_implementations.is_empty()
            || !f.out_parameters.is_empty()
            || !f.out_when_true.is_empty()
            || !f.readonly_parameters.is_empty()
        {
            return Err("native file output requires exact file-output (String, String, Int32) -> Int32 InternalCall contract".into());
        }
        f.impl_flags = 0;
        f.body = vec![Op::Int(0), Op::Return];
        bindings.push(json!({"definition":row["definition"],"name":row["name"],"compiledIndex":row["compiledIndex"],
            "implementation":if append {"file-append-utf8-v1"} else {"file-write-utf8-v1"},"symbol":if append {"neoclr_file_append_utf8_v1"} else {"neoclr_file_write_utf8_v1"},"semantics":"bounded blocking UTF-8 file output; ordinary host permissions; preflight before open"}));
    }
    Ok(bindings)
}

/// Explicit bounded file input; decoding and public Result construction remain separate.
pub fn file_input(
    input: &mut neoclr::Module,
    selection: &Value,
    file_handles: bool,
    storage: bool,
) -> Result<Vec<Value>, Error> {
    let mut bindings = vec![];
    for row in selection["functions"]
        .as_array()
        .ok_or("missing selection inventory")?
    {
        let Some(name) = row["name"].as_str() else {
            continue;
        };
        let (parameters, result, implementation, symbol, semantics) = match name {
            "neoCLR.Runtime.ReadAllText" => (
                vec![Type::String, Type::Int32],
                Type::Value,
                "file-read-utf8-v1",
                "neoclr_file_read_utf8_v1",
                "bounded blocking UTF-8 file input; ordinary host permissions; preflight before open",
            ),
            "neoCLR.Runtime.FileOpenRead" if file_handles => (
                vec![Type::String],
                Type::Value,
                "input-file-open-v1",
                "neoclr_input_file_open_v1",
                "invocation-owned regular file input",
            ),
            "neoCLR.Runtime.FileReadInto" if file_handles => {
                let index = row["compiledIndex"]
                    .as_u64()
                    .ok_or("missing compiled index")? as usize;
                let memory = input.functions[index]
                    .parameters
                    .get(1)
                    .ok_or("missing file destination")?;
                if !input.type_definition(memory).is_some_and(|t| {
                    crate::memory_views::byte_memory(t)
                        && t.memory_view == Some(neoclr::metadata::MemoryViewKind::Memory)
                }) {
                    return Err("FileReadInto requires writable byte memory".into());
                }
                (
                    vec![Type::Int32, memory.clone()],
                    Type::Value,
                    "input-file-read-v1",
                    "neoclr_input_file_read_v1",
                    "invocation-owned regular file input",
                )
            }
            "neoCLR.Runtime.FileSeek" if file_handles => (
                vec![Type::Int32, Type::Int64],
                Type::Value,
                "input-file-seek-v1",
                "neoclr_input_file_seek_v1",
                "invocation-owned regular file input",
            ),
            "neoCLR.Runtime.FilePosition" if file_handles => (
                vec![Type::Int32],
                Type::Value,
                "input-file-position-v1",
                "neoclr_input_file_position_v1",
                "invocation-owned regular file input",
            ),
            "neoCLR.Runtime.FileOpenLength" if file_handles => (
                vec![Type::Int32],
                Type::Value,
                "input-file-open-length-v1",
                "neoclr_input_file_open_length_v1",
                "invocation-owned regular file input",
            ),
            "neoCLR.Runtime.FileOpenModified" if file_handles => (
                vec![Type::Int32],
                Type::Value,
                "input-file-open-modified-v1",
                "neoclr_input_file_open_modified_v1",
                "invocation-owned regular file input",
            ),
            "neoCLR.Runtime.FileClose" if file_handles => (
                vec![Type::Int32],
                Type::Value,
                "input-file-close-v1",
                "neoclr_input_file_close_v1",
                "invocation-owned regular file input",
            ),
            "neoCLR.Runtime.StorageList" if storage => (
                vec![Type::String, Type::Int32],
                Type::Value,
                "storage-list-v1",
                "neoclr_storage_list_v1",
                "bounded ordinal directory snapshot",
            ),
            "neoCLR.Runtime.StorageKind" if storage => (
                vec![Type::String],
                Type::Value,
                "storage-kind-v1",
                "neoclr_storage_kind_v1",
                "follow links to regular files or directories",
            ),
            "neoCLR.Runtime.StorageNames" if storage => (
                vec![Type::Value],
                Type::ArrayRef(Box::new(Type::String)),
                "storage-names-v1",
                "neoclr_storage_names_v1",
                "fresh managed array of snapshot names",
            ),
            _ => continue,
        };
        let f = &mut input.functions[row["compiledIndex"]
            .as_u64()
            .ok_or("missing compiled index")? as usize];
        if f.name != name
            || f.owner.is_some()
            || f.instance
            || f.receiver_byref
            || f.receiver_readonly
            || f.parameters != parameters
            || f.returns != result
            || f.no_result
            || f.impl_flags != 0x1000
            || f.pinvoke.is_some()
            || !f.body.is_empty()
            || !f.locals.is_empty()
            || f.is_virtual
            || f.is_override
            || f.is_abstract
            || !f.generic_parameters.is_empty()
            || !f.generic_arguments.is_empty()
            || !f.generic_constraints.is_empty()
            || !f.interface_implementations.is_empty()
            || !f.out_parameters.is_empty()
            || !f.out_when_true.is_empty()
            || !f.readonly_parameters.is_empty()
        {
            return Err(format!(
                "native file input requires the exact {name} InternalCall contract"
            )
            .into());
        }
        f.impl_flags = 0;
        f.body = if result != Type::Value {
            vec![Op::Branch(0)]
        } else {
            vec![
                Op::String(String::new()),
                Op::PackValue(Type::String),
                Op::Return,
            ]
        };
        bindings.push(json!({"definition":row["definition"],"name":row["name"],"compiledIndex":row["compiledIndex"],
            "implementation":implementation,"symbol":symbol,"semantics":semantics}));
    }
    Ok(bindings)
}

/// Explicit host-preference binding; separate from pure UTF-8 operations.
pub fn system_culture(input: &mut neoclr::Module, selection: &Value) -> Result<Vec<Value>, Error> {
    let mut bindings = vec![];
    for row in selection["functions"]
        .as_array()
        .ok_or("missing selection inventory")?
    {
        if row["name"] != "neoCLR.Runtime.SystemCultureName" {
            continue;
        }
        let index = row["compiledIndex"]
            .as_u64()
            .ok_or("missing compiled index")? as usize;
        let f = &mut input.functions[index];
        if f.name != "neoCLR.Runtime.SystemCultureName"
            || f.owner.is_some()
            || f.instance
            || !f.parameters.is_empty()
            || f.returns != Type::String
            || f.no_result
            || f.impl_flags != 0x1000
            || !f.body.is_empty()
            || !f.locals.is_empty()
            || f.pinvoke.is_some()
            || f.receiver_byref
            || f.receiver_readonly
            || f.is_virtual
            || f.is_override
            || f.is_abstract
            || !f.generic_parameters.is_empty()
            || !f.generic_arguments.is_empty()
            || !f.generic_constraints.is_empty()
            || !f.interface_implementations.is_empty()
            || !f.out_parameters.is_empty()
            || !f.out_when_true.is_empty()
            || !f.readonly_parameters.is_empty()
        {
            return Err("native culture binding requires exact SystemCultureName() -> String InternalCall contract".into());
        }
        f.impl_flags = 0;
        f.body = vec![Op::String(String::new()), Op::Return];
        bindings.push(
            json!({"definition":row["definition"],"name":row["name"],"compiledIndex":index,
            "implementation":"system-culture-name-v1","symbol":"neoclr_system_culture_name_v1"}),
        );
    }
    Ok(bindings)
}

pub fn environment_platform(
    input: &mut neoclr::Module,
    selection: &Value,
) -> Result<Vec<Value>, Error> {
    let mut bindings = vec![];
    for row in selection["functions"]
        .as_array()
        .ok_or("missing selection inventory")?
    {
        if row["name"] != "neoCLR.Runtime.EnvironmentPlatformInfo" {
            continue;
        }
        let index = row["compiledIndex"]
            .as_u64()
            .ok_or("missing compiled index")? as usize;
        let f = &mut input.functions[index];
        if f.name != "neoCLR.Runtime.EnvironmentPlatformInfo"
            || f.owner.is_some()
            || f.instance
            || f.parameters.as_slice() != [Type::Int32]
            || f.returns != Type::String
            || f.no_result
            || f.impl_flags != 0x1000
            || !f.body.is_empty()
            || !f.locals.is_empty()
            || f.pinvoke.is_some()
            || f.receiver_byref
            || f.receiver_readonly
            || f.is_virtual
            || f.is_override
            || f.is_abstract
            || !f.generic_parameters.is_empty()
            || !f.generic_arguments.is_empty()
            || !f.generic_constraints.is_empty()
            || !f.interface_implementations.is_empty()
            || !f.out_parameters.is_empty()
            || !f.out_when_true.is_empty()
            || !f.readonly_parameters.is_empty()
        {
            return Err("native platform binding requires exact EnvironmentPlatformInfo(Int32) -> String InternalCall contract".into());
        }
        f.impl_flags = 0;
        f.body = vec![Op::String(String::new()), Op::Return];
        bindings.push(
            json!({"definition":row["definition"],"name":row["name"],"compiledIndex":index,
            "implementation":"environment-platform-v1","symbol":"neoclr_environment_platform_v1"}),
        );
    }
    Ok(bindings)
}

pub fn child_process(
    input: &mut neoclr::Module,
    selection: &Value,
    enabled: bool,
) -> Result<Vec<Value>, Error> {
    let mut bindings = vec![];
    for row in selection["functions"]
        .as_array()
        .ok_or("missing selection inventory")?
    {
        if row["name"] != "neoCLR.Runtime.ChildProcess" {
            continue;
        }
        let index = row["compiledIndex"]
            .as_u64()
            .ok_or("missing compiled index")? as usize;
        let f = &mut input.functions[index];
        if f.name != "neoCLR.Runtime.ChildProcess"
            || f.owner.is_some()
            || f.instance
            || f.parameters != [Type::Int32, Type::Int64, Type::String]
            || f.returns != Type::Int64
            || f.no_result
            || f.impl_flags != 0x1000
            || !f.body.is_empty()
            || !f.locals.is_empty()
            || f.pinvoke.is_some()
            || f.receiver_byref
            || f.receiver_readonly
            || f.is_virtual
            || f.is_override
            || f.is_abstract
            || !f.generic_parameters.is_empty()
            || !f.generic_arguments.is_empty()
            || !f.generic_constraints.is_empty()
            || !f.interface_implementations.is_empty()
            || !f.out_parameters.is_empty()
            || !f.out_when_true.is_empty()
            || !f.readonly_parameters.is_empty()
        {
            return Err("native platform binding requires exact ChildProcess(Int32, Int64, String) -> Int64 InternalCall contract".into());
        }
        f.impl_flags = 0;
        // An object-file host has no invocation-owned launcher in this slice.
        f.body = vec![Op::Int64(neoclr::child_process::UNAVAILABLE), Op::Return];
        if !enabled {
            continue;
        }
        bindings.push(
            json!({"definition":row["definition"],"name":row["name"],"compiledIndex":index,
            "implementation":"child-process-v1","symbol":"neoclr_child_process_v1"}),
        );
    }
    Ok(bindings)
}

/// Platform clock readings and pinned time-zone rule bindings.
pub fn environment_snapshot(
    input: &mut neoclr::Module,
    selection: &Value,
) -> Result<Vec<Value>, Error> {
    let mut bindings = vec![];
    for row in selection["functions"]
        .as_array()
        .ok_or("missing selection inventory")?
    {
        if row["name"] != "neoCLR.Runtime.EnvironmentSnapshot" {
            continue;
        }
        let index = row["compiledIndex"]
            .as_u64()
            .ok_or("missing compiled index")? as usize;
        let f = &mut input.functions[index];
        if f.name != "neoCLR.Runtime.EnvironmentSnapshot"
            || f.owner.is_some()
            || f.instance
            || !f.parameters.is_empty()
            || f.returns != Type::String
            || f.no_result
            || f.impl_flags != 0x1000
            || !f.body.is_empty()
            || !f.locals.is_empty()
            || f.pinvoke.is_some()
            || f.receiver_byref
            || f.receiver_readonly
            || f.is_virtual
            || f.is_override
            || f.is_abstract
            || !f.generic_parameters.is_empty()
            || !f.generic_arguments.is_empty()
            || !f.generic_constraints.is_empty()
            || !f.interface_implementations.is_empty()
            || !f.out_parameters.is_empty()
            || !f.out_when_true.is_empty()
            || !f.readonly_parameters.is_empty()
        {
            return Err("native platform binding requires exact EnvironmentSnapshot() -> String InternalCall contract".into());
        }
        f.impl_flags = 0;
        f.body = vec![Op::String(String::new()), Op::Return];
        bindings.push(
            json!({"definition":row["definition"],"name":row["name"],"compiledIndex":index,
            "implementation":"environment-snapshot-v1","symbol":"neoclr_environment_snapshot_v1"}),
        );
    }
    Ok(bindings)
}

/// Platform clock readings and pinned time-zone rule bindings.
pub fn time_zone_rules(input: &mut neoclr::Module, selection: &Value) -> Result<Vec<Value>, Error> {
    let mut bindings = vec![];
    for row in selection["functions"]
        .as_array()
        .ok_or("missing selection inventory")?
    {
        let (name, parameters, returns, symbol, implementation, placeholder) =
            match row["name"].as_str() {
                Some("neoCLR.Runtime.MonotonicTicks") => (
                    "neoCLR.Runtime.MonotonicTicks",
                    vec![],
                    Type::Int64,
                    "neoclr_clock_monotonic_ticks_v1",
                    "clock-monotonic-ticks-v1",
                    Op::Int64(0),
                ),
                Some("neoCLR.Runtime.UnixTimeTicks") => (
                    "neoCLR.Runtime.UnixTimeTicks",
                    vec![],
                    Type::Int64,
                    "neoclr_clock_unix_ticks_v1",
                    "clock-unix-ticks-v1",
                    Op::Int64(0),
                ),
                Some("neoCLR.Runtime.TimeZoneExists") => (
                    "neoCLR.Runtime.TimeZoneExists",
                    vec![Type::String],
                    Type::Boolean,
                    "neoclr_time_zone_exists_v1",
                    "time-zone-exists-v1",
                    Op::Bool(false),
                ),
                Some("neoCLR.Runtime.TimeZoneOffset") => (
                    "neoCLR.Runtime.TimeZoneOffset",
                    vec![Type::String, Type::Int64],
                    Type::Int32,
                    "neoclr_time_zone_offset_v1",
                    "time-zone-offset-v1",
                    Op::Int(i32::MIN),
                ),
                Some("neoCLR.Runtime.TimeZoneDatabaseVersion") => (
                    "neoCLR.Runtime.TimeZoneDatabaseVersion",
                    vec![],
                    Type::String,
                    "neoclr_time_zone_version_v1",
                    "time-zone-version-v1",
                    Op::String(String::new()),
                ),
                _ => continue,
            };
        let index = row["compiledIndex"]
            .as_u64()
            .ok_or("missing compiled index")? as usize;
        let f = &mut input.functions[index];
        if f.name != name
            || f.owner.is_some()
            || f.instance
            || f.parameters != parameters
            || f.returns != returns
            || f.no_result
            || f.impl_flags != 0x1000
            || !f.body.is_empty()
            || !f.locals.is_empty()
            || f.pinvoke.is_some()
            || f.receiver_byref
            || f.receiver_readonly
            || f.is_virtual
            || f.is_override
            || f.is_abstract
            || !f.generic_parameters.is_empty()
            || !f.generic_arguments.is_empty()
            || !f.generic_constraints.is_empty()
            || !f.interface_implementations.is_empty()
            || !f.out_parameters.is_empty()
            || !f.out_when_true.is_empty()
            || !f.readonly_parameters.is_empty()
        {
            return Err("native time-zone binding requires exact MonotonicTicks/UnixTimeTicks/TimeZoneExists/TimeZoneOffset/TimeZoneDatabaseVersion InternalCall contracts".into());
        }
        f.impl_flags = 0;
        f.body = vec![placeholder, Op::Return];
        bindings.push(
            json!({"definition":row["definition"],"name":row["name"],"compiledIndex":index,
            "implementation":implementation,"symbol":symbol}),
        );
    }
    Ok(bindings)
}

pub fn utf8_text(input: &mut neoclr::Module, selection: &Value) -> Result<Vec<Value>, Error> {
    let mut bindings = vec![];
    for row in selection["functions"]
        .as_array()
        .ok_or("missing selection inventory")?
    {
        let name = row["name"].as_str().unwrap();
        let (parameters, result, implementation, symbol) = match name {
            "neoCLR.Runtime.StringGraphemeCount" => (
                vec![Type::String],
                Type::Int32,
                "string-grapheme-count-v1",
                "neoclr_string_grapheme_count_v1",
            ),
            "neoCLR.Runtime.StringGraphemeAt" => (
                vec![Type::String, Type::Int32],
                Type::Char,
                "string-grapheme-at-v1",
                "neoclr_string_grapheme_at_v1",
            ),
            "neoCLR.Runtime.StringGraphemes" => (
                vec![Type::String],
                Type::Array(Box::new(Type::Char)),
                "string-graphemes-v1",
                "neoclr_string_graphemes_v1",
            ),
            "neoCLR.Runtime.StringScalars" => (
                vec![Type::String],
                Type::ArrayRef(Box::new(Type::UInt32)),
                "string-scalars-v1",
                "neoclr_string_scalars_v1",
            ),
            "neoCLR.Runtime.StringFromChars" => (
                vec![Type::ArrayRef(Box::new(Type::Char))],
                Type::String,
                "string-from-chars-v1",
                "neoclr_string_from_chars_v1",
            ),
            "neoCLR.Runtime.StringToUpperInvariant" => (
                vec![Type::String],
                Type::String,
                "string-upper-v1",
                "neoclr_string_upper_v1",
            ),
            "neoCLR.Runtime.StringToLowerInvariant" => (
                vec![Type::String],
                Type::String,
                "string-lower-v1",
                "neoclr_string_lower_v1",
            ),
            "neoCLR.Runtime.StringCompareCanonical" => (
                vec![Type::String, Type::String],
                Type::Int32,
                "string-compare-canonical-v1",
                "neoclr_string_compare_canonical_v1",
            ),
            "neoCLR.Runtime.StringHashCanonical" => (
                vec![Type::String],
                Type::Int32,
                "string-hash-canonical-v1",
                "neoclr_string_hash_canonical_v1",
            ),
            "neoCLR.Runtime.CharIsSingleGrapheme" => (
                vec![Type::String],
                Type::Boolean,
                "char-is-single-grapheme-v1",
                "neoclr_char_is_single_grapheme_v1",
            ),
            "neoCLR.Runtime.CharCompareOrdinal" => (
                vec![Type::Char, Type::Char],
                Type::Int32,
                "string-compare-ordinal-v1",
                "neoclr_string_compare_ordinal_v1",
            ),
            "neoCLR.Runtime.CharCompareOrdinalIgnoreCase" => (
                vec![Type::Char, Type::Char],
                Type::Int32,
                "string-compare-ignore-case-v1",
                "neoclr_string_compare_ignore_case_v1",
            ),
            "neoCLR.Runtime.CharCompareCanonical" => (
                vec![Type::Char, Type::Char],
                Type::Int32,
                "string-compare-canonical-v1",
                "neoclr_string_compare_canonical_v1",
            ),
            "neoCLR.Runtime.CharHashCanonical" => (
                vec![Type::Char],
                Type::Int32,
                "string-hash-canonical-v1",
                "neoclr_string_hash_canonical_v1",
            ),
            "neoCLR.Runtime.StringCompareOrdinalIgnoreCase" => (
                vec![Type::String, Type::String],
                Type::Int32,
                "string-compare-ignore-case-v1",
                "neoclr_string_compare_ignore_case_v1",
            ),
            "neoCLR.Runtime.StringHashOrdinal" => (
                vec![Type::String],
                Type::Int32,
                "string-hash-ordinal-v1",
                "neoclr_string_hash_ordinal_v1",
            ),
            "neoCLR.Runtime.StringHashOrdinalIgnoreCase" => (
                vec![Type::String],
                Type::Int32,
                "string-hash-ignore-case-v1",
                "neoclr_string_hash_ignore_case_v1",
            ),
            "neoCLR.Runtime.StringIntern" => (
                vec![Type::String],
                Type::String,
                "string-intern-v1",
                "neoclr_string_intern_v1",
            ),
            "neoCLR.Runtime.StringCompareOrdinal" => (
                vec![Type::String, Type::String],
                Type::Int32,
                "string-compare-ordinal-v1",
                "neoclr_string_compare_ordinal_v1",
            ),
            "neoCLR.Runtime.StringContainsCanonical" => (
                vec![Type::String, Type::String],
                Type::Boolean,
                "string-contains-canonical-v1",
                "neoclr_string_contains_canonical_v1",
            ),
            "neoCLR.Runtime.StringStartsWithCanonical" => (
                vec![Type::String, Type::String],
                Type::Boolean,
                "string-starts-with-canonical-v1",
                "neoclr_string_starts_with_canonical_v1",
            ),
            "neoCLR.Runtime.StringEndsWithCanonical" => (
                vec![Type::String, Type::String],
                Type::Boolean,
                "string-ends-with-canonical-v1",
                "neoclr_string_ends_with_canonical_v1",
            ),
            "neoCLR.Runtime.StringContainsOrdinalIgnoreCase" => (
                vec![Type::String, Type::String],
                Type::Boolean,
                "string-contains-ignore-case-v1",
                "neoclr_string_contains_ignore_case_v1",
            ),
            "neoCLR.Runtime.StringStartsWithOrdinalIgnoreCase" => (
                vec![Type::String, Type::String],
                Type::Boolean,
                "string-starts-with-ignore-case-v1",
                "neoclr_string_starts_with_ignore_case_v1",
            ),
            "neoCLR.Runtime.StringEndsWithOrdinalIgnoreCase" => (
                vec![Type::String, Type::String],
                Type::Boolean,
                "string-ends-with-ignore-case-v1",
                "neoclr_string_ends_with_ignore_case_v1",
            ),
            "neoCLR.Runtime.StringContainsOrdinal" => (
                vec![Type::String, Type::String],
                Type::Boolean,
                "string-contains-ordinal-v1",
                "neoclr_string_contains_ordinal_v1",
            ),
            "neoCLR.Runtime.StringStartsWithOrdinal" => (
                vec![Type::String, Type::String],
                Type::Boolean,
                "string-starts-with-ordinal-v1",
                "neoclr_string_starts_with_ordinal_v1",
            ),
            "neoCLR.Runtime.StringEndsWithOrdinal" => (
                vec![Type::String, Type::String],
                Type::Boolean,
                "string-ends-with-ordinal-v1",
                "neoclr_string_ends_with_ordinal_v1",
            ),
            "neoCLR.Runtime.TryWriteFloating" => (
                vec![
                    Type::Double,
                    Type::Int32,
                    Type::Int32,
                    Type::Int32,
                    Type::Int32,
                    Type::Int32,
                    Type::ArrayRef(Box::new(Type::Byte)),
                    Type::Int32,
                ],
                Type::Int32,
                "try-write-floating-v1",
                "neoclr_try_write_floating_v1",
            ),
            "neoCLR.Runtime.TryCopyUtf8" => (
                vec![
                    Type::String,
                    Type::ArrayRef(Box::new(Type::Byte)),
                    Type::Int32,
                ],
                Type::Int32,
                "try-copy-utf8-v1",
                "neoclr_try_copy_utf8_v1",
            ),
            "neoCLR.Runtime.StringJoinParts" => (
                vec![
                    Type::ArrayRef(Box::new(Type::String)),
                    Type::Int32,
                    Type::String,
                    Type::Int32,
                ],
                Type::String,
                "string-join-parts-v1",
                "neoclr_string_join_parts_v1",
            ),
            "neoCLR.Runtime.StringReplaceLineEndings" => (
                vec![Type::String, Type::String],
                Type::String,
                "string-replace-line-endings-v1",
                "neoclr_string_replace_line_endings_v1",
            ),
            "neoCLR.Runtime.StringReplaceOrdinal" => (
                vec![Type::String, Type::String, Type::String],
                Type::String,
                "string-replace-ordinal-v1",
                "neoclr_string_replace_ordinal_v1",
            ),
            "neoCLR.Runtime.StringConcat" => (
                vec![Type::String, Type::String],
                Type::String,
                "string-concat-v1",
                "neoclr_string_concat_v1",
            ),
            "neoCLR.Runtime.Utf8DecodeSlice" | "neoCLR.Runtime.Utf8GraphemeCount" => {
                let index = row["compiledIndex"]
                    .as_u64()
                    .ok_or("missing compiled index")? as usize;
                let parameters = &input.functions[index].parameters;
                if parameters.len() != 1
                    || !input.type_definition(&parameters[0]).is_some_and(|t| {
                        crate::memory_views::byte_memory(t)
                            && t.memory_view == Some(neoclr::metadata::MemoryViewKind::ReadOnlySpan)
                    })
                {
                    return Err("UTF-8 decoding requires exactly ReadOnlySpan<Byte>".into());
                }
                if name == "neoCLR.Runtime.Utf8GraphemeCount" {
                    (
                        parameters.clone(),
                        Type::Int32,
                        "utf8-grapheme-count-v1",
                        "neoclr_utf8_grapheme_count_v1",
                    )
                } else {
                    (
                        parameters.clone(),
                        Type::Value,
                        "utf8-decode-slice-v1",
                        "neoclr_utf8_decode_slice_v1",
                    )
                }
            }
            "neoCLR.Runtime.Utf8Decode" => (
                vec![Type::ArrayRef(Box::new(Type::Byte))],
                Type::Value,
                "utf8-decode-v1",
                "neoclr_utf8_decode_v1",
            ),
            "neoCLR.Runtime.Utf8Encode" => (
                vec![Type::String],
                Type::Array(Box::new(Type::Byte)),
                "utf8-encode-v1",
                "neoclr_utf8_encode_v1",
            ),
            "neoCLR.Runtime.StringByteCount" => (
                vec![Type::String],
                Type::Int32,
                "string-byte-count-v1",
                "neoclr_string_byte_count_v1",
            ),
            "neoCLR.Runtime.StringSliceGraphemes" => (
                vec![Type::String, Type::Int32, Type::Int32],
                Type::String,
                "string-slice-graphemes-v1",
                "neoclr_string_slice_graphemes_v1",
            ),
            "neoCLR.Runtime.StringSliceUtf8" => (
                vec![Type::String, Type::Int32, Type::Int32],
                Type::Value,
                "string-slice-utf8-v1",
                "neoclr_string_slice_utf8_v1",
            ),
            _ => continue,
        };
        let f = &mut input.functions[row["compiledIndex"]
            .as_u64()
            .ok_or("missing compiled index")? as usize];
        // Native source declarations expose managed vectors directly. The old
        // seed's copied-array spelling remains admitted only for these exact
        // runtime-owned result contracts; do not relax arbitrary array bindings.
        let native_array_result = match name {
            "neoCLR.Runtime.Utf8Encode" => f.returns == Type::ArrayRef(Box::new(Type::Byte)),
            "neoCLR.Runtime.StringGraphemes" => f.returns == Type::ArrayRef(Box::new(Type::Char)),
            _ => false,
        };
        if f.name != name
            || f.owner.is_some()
            || f.instance
            || f.receiver_byref
            || f.receiver_readonly
            || f.parameters != parameters
            || (f.returns != result && !native_array_result)
            || f.no_result
            || f.impl_flags != 0x1000
            || f.pinvoke.is_some()
            || !f.body.is_empty()
            || !f.locals.is_empty()
            || f.is_virtual
            || f.is_override
            || f.is_abstract
            || !f.generic_parameters.is_empty()
            || !f.generic_arguments.is_empty()
            || !f.generic_constraints.is_empty()
            || !f.interface_implementations.is_empty()
            || !f.out_parameters.is_empty()
            || !f.out_when_true.is_empty()
            || !f.readonly_parameters.is_empty()
        {
            return Err("native UTF-8 binding requires exact StringByteCount(String) -> Int32 or StringSliceUtf8(String, Int32, Int32) -> Value or Utf8Encode(String) -> Byte[] or Utf8Decode(arrayref<Byte>) -> Value or StringConcat(String, String) -> String or StringCompareOrdinal(String, String) -> Int32 or StringReplaceOrdinal(String, String, String) -> String or ordinal String predicates(String, String) -> Boolean InternalCall contract".into());
        }
        f.impl_flags = 0;
        // A verifier-valid nonreturning placeholder needs no unsupported array
        // constructor; only the reported InternalCall is lowered to native code.
        f.body = if matches!(result, Type::Array(_) | Type::ArrayRef(_) | Type::Char) {
            vec![Op::Branch(0)]
        } else if result == Type::Boolean {
            vec![Op::Bool(false), Op::Return]
        } else if result == Type::String {
            vec![Op::String(String::new()), Op::Return]
        } else if result == Type::Value {
            vec![
                Op::String(String::new()),
                Op::PackValue(Type::String),
                Op::Return,
            ]
        } else {
            vec![Op::Int(0), Op::Return]
        };
        bindings.push(json!({"definition":row["definition"],"name":row["name"],"compiledIndex":row["compiledIndex"],"implementation":implementation,"symbol":symbol}));
    }
    Ok(bindings)
}

/// Bounded synchronous listener lifecycle, with resources owned by a host scope.
pub fn socket_listener(input: &mut neoclr::Module, selection: &Value) -> Result<Vec<Value>, Error> {
    let mut bindings = vec![];
    for row in selection["functions"]
        .as_array()
        .ok_or("missing selection inventory")?
    {
        let (parameters, implementation, symbol) = match row["name"].as_str() {
            Some("neoCLR.Runtime.SocketListen") => (
                vec![Type::String, Type::Int32, Type::Int32],
                "socket-listen-v1",
                "neoclr_socket_listen_v1",
            ),
            Some("neoCLR.Runtime.SocketLocalPort") => (
                vec![Type::Int64],
                "socket-local-port-v1",
                "neoclr_socket_local_port_v1",
            ),
            Some("neoCLR.Runtime.SocketClose") => (
                vec![Type::Int64],
                "socket-close-v1",
                "neoclr_socket_close_v1",
            ),
            _ => continue,
        };
        let f = &mut input.functions[row["compiledIndex"]
            .as_u64()
            .ok_or("missing compiled index")? as usize];
        if f.name != row["name"].as_str().unwrap()
            || f.owner.is_some()
            || f.instance
            || f.receiver_byref
            || f.receiver_readonly
            || f.parameters != parameters
            || f.returns != Type::Value
            || f.no_result
            || f.impl_flags != 0x1000
            || f.pinvoke.is_some()
            || !f.body.is_empty()
            || !f.locals.is_empty()
            || f.is_virtual
            || f.is_override
            || f.is_abstract
            || !f.generic_parameters.is_empty()
            || !f.generic_arguments.is_empty()
            || !f.generic_constraints.is_empty()
            || !f.interface_implementations.is_empty()
            || !f.out_parameters.is_empty()
            || !f.out_when_true.is_empty()
            || !f.readonly_parameters.is_empty()
        {
            return Err("native socket listener binding requires exact reserved SocketListen/SocketLocalPort/SocketClose InternalCall contract".into());
        }
        f.impl_flags = 0;
        f.body = vec![Op::Void, Op::PackValue(Type::Void), Op::Return];
        bindings.push(json!({"definition": row["definition"], "name": row["name"],
            "compiledIndex": row["compiledIndex"], "implementation": implementation, "symbol": symbol,
            "storage": "explicit host socket scope; 64 listeners; no guest references or callbacks retained"}));
    }
    Ok(bindings)
}

pub fn socket_accept(input: &mut neoclr::Module, selection: &Value) -> Result<Vec<Value>, Error> {
    let mut bindings = vec![];
    for row in selection["functions"]
        .as_array()
        .ok_or("missing selection inventory")?
    {
        let (parameters, result, implementation, symbol) = match row["name"].as_str() {
            Some("neoCLR.Runtime.SocketWaitReadClosure") => (
                vec![
                    Type::Int64,
                    neoclr::assembler::parse_type("fn<Void>").expect("fixed callback signature"),
                ],
                Type::Value,
                "socket-wait-read-closure-v1",
                "neoclr_socket_wait_read_closure_v1",
            ),
            Some("neoCLR.Runtime.SocketAccept") => (
                vec![
                    Type::Int64,
                    neoclr::assembler::parse_type("fn<Void>").expect("fixed callback signature"),
                ],
                Type::Value,
                "socket-accept-v1",
                "neoclr_socket_accept_v1",
            ),
            Some("neoCLR.Runtime.SocketConnectResult") => (
                vec![Type::Int64],
                Type::Value,
                "socket-connect-result-v1",
                "neoclr_socket_connect_result_v1",
            ),
            Some("neoCLR.Runtime.SocketCancel") => (
                vec![Type::Int64],
                Type::Boolean,
                "socket-cancel-v1",
                "neoclr_socket_cancel_v1",
            ),
            _ => continue,
        };
        let f = &mut input.functions[row["compiledIndex"]
            .as_u64()
            .ok_or("missing compiled index")? as usize];
        if f.name != row["name"].as_str().unwrap()
            || f.owner.is_some()
            || f.instance
            || f.receiver_byref
            || f.receiver_readonly
            || f.parameters != parameters
            || f.returns != result
            || f.no_result
            || f.impl_flags != 0x1000
            || f.pinvoke.is_some()
            || !f.body.is_empty()
            || !f.locals.is_empty()
            || f.is_virtual
            || f.is_override
            || f.is_abstract
            || !f.generic_parameters.is_empty()
            || !f.generic_arguments.is_empty()
            || !f.generic_constraints.is_empty()
            || !f.interface_implementations.is_empty()
            || !f.out_parameters.is_empty()
            || !f.out_when_true.is_empty()
            || !f.readonly_parameters.is_empty()
        {
            return Err("native socket accept binding requires exact reserved WaitReadClosure/Accept/ConnectResult/Cancel InternalCall contract".into());
        }
        f.impl_flags = 0;
        f.body = if result == Type::Boolean {
            vec![Op::Bool(false), Op::Return]
        } else {
            vec![Op::Void, Op::PackValue(Type::Void), Op::Return]
        };
        bindings.push(json!({"definition": row["definition"], "name": row["name"],
            "compiledIndex": row["compiledIndex"], "implementation": implementation, "symbol": symbol,
            "storage": "explicit host socket scope; 64 shared operations; rooted callbacks; owner-thread deferred polling"}));
    }
    Ok(bindings)
}

pub fn socket_client(input: &mut neoclr::Module, selection: &Value) -> Result<Vec<Value>, Error> {
    async_host_service(input, selection, false)
}

pub fn file_append(input: &mut neoclr::Module, selection: &Value) -> Result<Vec<Value>, Error> {
    async_host_service(input, selection, true)
}

fn async_host_service(
    input: &mut neoclr::Module,
    selection: &Value,
    files: bool,
) -> Result<Vec<Value>, Error> {
    let mut bindings = vec![];
    let callback = neoclr::assembler::parse_type("fn<Void>").expect("fixed callback signature");
    for row in selection["functions"]
        .as_array()
        .ok_or("missing selection inventory")?
    {
        if row["name"]
            .as_str()
            .is_some_and(|n| n.starts_with("neoCLR.Runtime.FileAppend"))
            != files
        {
            continue;
        }
        let (parameters, result, implementation, symbol) = match row["name"].as_str() {
            Some("neoCLR.Runtime.FileAppendStart") => (
                vec![Type::String, Type::String, Type::Int32, callback.clone()],
                Type::Value,
                "file-append-start-v1",
                "neoclr_file_append_start_v1",
            ),
            Some("neoCLR.Runtime.FileAppendCancel") => (
                vec![Type::Int64],
                Type::Boolean,
                "file-append-cancel-v1",
                "neoclr_file_append_cancel_v1",
            ),
            Some("neoCLR.Runtime.FileAppendResult") => (
                vec![Type::Int64],
                Type::Value,
                "file-append-result-v1",
                "neoclr_file_append_result_v1",
            ),
            Some("neoCLR.Runtime.DnsLookup") => (
                vec![Type::String, callback.clone()],
                Type::Value,
                "dns-lookup-v1",
                "neoclr_dns_lookup_v1",
            ),
            Some("neoCLR.Runtime.DnsLookupUntil") => (
                vec![Type::String, Type::Int64, callback.clone()],
                Type::Value,
                "dns-lookup-until-v1",
                "neoclr_dns_lookup_until_v1",
            ),
            Some("neoCLR.Runtime.DnsCancel") => (
                vec![Type::Int64],
                Type::Boolean,
                "dns-cancel-v1",
                "neoclr_dns_cancel_v1",
            ),
            Some("neoCLR.Runtime.DnsResult") => (
                vec![Type::Int64],
                Type::Value,
                "dns-result-v1",
                "neoclr_dns_result_v1",
            ),
            Some("neoCLR.Runtime.DnsAddresses") => (
                vec![Type::Value],
                Type::ArrayRef(Box::new(Type::String)),
                "dns-addresses-v1",
                "neoclr_dns_addresses_v1",
            ),
            Some("neoCLR.Runtime.SocketConnect") => (
                vec![Type::String, Type::Int32, callback.clone()],
                Type::Value,
                "socket-connect-v1",
                "neoclr_socket_connect_v1",
            ),
            Some("neoCLR.Runtime.SocketConnectAddresses") => (
                vec![
                    Type::ArrayRef(Box::new(Type::String)),
                    Type::Int32,
                    callback.clone(),
                ],
                Type::Value,
                "socket-connect-addresses-v1",
                "neoclr_socket_connect_addresses_v1",
            ),
            Some("neoCLR.Runtime.SocketConnectAddressesUntil") => (
                vec![
                    Type::ArrayRef(Box::new(Type::String)),
                    Type::Int32,
                    Type::Int64,
                    callback.clone(),
                ],
                Type::Value,
                "socket-connect-addresses-until-v1",
                "neoclr_socket_connect_addresses_until_v1",
            ),
            _ => continue,
        };
        let f = &mut input.functions[row["compiledIndex"]
            .as_u64()
            .ok_or("missing compiled index")? as usize];
        if f.name != row["name"].as_str().unwrap()
            || f.owner.is_some()
            || f.instance
            || f.receiver_byref
            || f.receiver_readonly
            || f.parameters != parameters
            || f.returns != result
            || f.no_result
            || f.impl_flags != 0x1000
            || f.pinvoke.is_some()
            || !f.body.is_empty()
            || !f.locals.is_empty()
            || f.is_virtual
            || f.is_override
            || f.is_abstract
            || !f.generic_parameters.is_empty()
            || !f.generic_arguments.is_empty()
            || !f.generic_constraints.is_empty()
            || !f.interface_implementations.is_empty()
            || !f.out_parameters.is_empty()
            || !f.out_when_true.is_empty()
            || !f.readonly_parameters.is_empty()
        {
            return Err(
                "native asynchronous service binding requires exact reserved DNS/connect InternalCall contract"
                    .into(),
            );
        }
        f.impl_flags = 0;
        f.body = if result == Type::Boolean {
            vec![Op::Bool(false), Op::Return]
        } else if matches!(result, Type::ArrayRef(_)) {
            vec![Op::Branch(0)]
        } else {
            vec![Op::Void, Op::PackValue(Type::Void), Op::Return]
        };
        bindings.push(json!({"definition": row["definition"], "name": row["name"],
            "compiledIndex": row["compiledIndex"], "implementation": implementation, "symbol": symbol,
            "storage": "bounded DNS workers own host data only; rooted callbacks and owner-thread nonblocking connect"}));
    }
    Ok(bindings)
}

pub fn socket_transfer(input: &mut neoclr::Module, selection: &Value) -> Result<Vec<Value>, Error> {
    let mut bindings = vec![];
    for row in selection["functions"]
        .as_array()
        .ok_or("missing selection inventory")?
    {
        let (mut parameters, result, mut implementation, mut symbol) = match row["name"].as_str() {
            Some("neoCLR.Runtime.SocketReceive") => (
                vec![
                    Type::Int64,
                    Type::ArrayRef(Box::new(Type::Byte)),
                    Type::Int32,
                    Type::Int32,
                    neoclr::assembler::parse_type("fn<Void>").expect("fixed callback signature"),
                ],
                Type::Value,
                "socket-receive-v1",
                "neoclr_socket_receive_v1",
            ),
            Some("neoCLR.Runtime.SocketSend") => (
                vec![
                    Type::Int64,
                    Type::ArrayRef(Box::new(Type::Byte)),
                    Type::Int32,
                    Type::Int32,
                    neoclr::assembler::parse_type("fn<Void>").expect("fixed callback signature"),
                ],
                Type::Value,
                "socket-send-v1",
                "neoclr_socket_send_v1",
            ),
            Some("neoCLR.Runtime.SocketTransferResult") => (
                vec![Type::Int64],
                Type::Value,
                "socket-transfer-result-v1",
                "neoclr_socket_transfer_result_v1",
            ),
            Some("neoCLR.Runtime.SocketDeadlineAfter") => (
                vec![Type::Int32],
                Type::Int64,
                "socket-deadline-after-v1",
                "neoclr_socket_deadline_after_v1",
            ),
            Some("neoCLR.Runtime.SocketDeadlineExpired") => (
                vec![Type::Int64],
                Type::Boolean,
                "socket-deadline-expired-v1",
                "neoclr_socket_deadline_expired_v1",
            ),
            Some("neoCLR.Runtime.SocketReceiveUntil") => (
                vec![
                    Type::Int64,
                    Type::ArrayRef(Box::new(Type::Byte)),
                    Type::Int32,
                    Type::Int32,
                    Type::Int64,
                    neoclr::assembler::parse_type("fn<Void>").expect("fixed callback signature"),
                ],
                Type::Value,
                "socket-receive-until-v1",
                "neoclr_socket_receive_until_v1",
            ),
            Some("neoCLR.Runtime.SocketSendUntil") => (
                vec![
                    Type::Int64,
                    Type::ArrayRef(Box::new(Type::Byte)),
                    Type::Int32,
                    Type::Int32,
                    Type::Int64,
                    neoclr::assembler::parse_type("fn<Void>").expect("fixed callback signature"),
                ],
                Type::Value,
                "socket-send-until-v1",
                "neoclr_socket_send_until_v1",
            ),
            _ => continue,
        };
        let index = row["compiledIndex"]
            .as_u64()
            .ok_or("missing compiled index")? as usize;
        let actual = &input.functions[index].parameters;
        let name = row["name"].as_str().unwrap();
        let transfer = matches!(
            name,
            "neoCLR.Runtime.SocketReceive"
                | "neoCLR.Runtime.SocketSend"
                | "neoCLR.Runtime.SocketReceiveUntil"
                | "neoCLR.Runtime.SocketSendUntil"
        );
        if transfer && actual.len() + 2 == parameters.len() {
            let kind = if name.contains("Receive") {
                neoclr::metadata::MemoryViewKind::Memory
            } else {
                neoclr::metadata::MemoryViewKind::ReadOnlyMemory
            };
            if actual
                .get(1)
                .and_then(|ty| input.type_definition(ty))
                .is_some_and(|t| crate::memory_views::byte_memory(t) && t.memory_view == Some(kind))
            {
                parameters.splice(1..4, [actual[1].clone()]);
                (implementation, symbol) = match name {
                    "neoCLR.Runtime.SocketReceive" => (
                        "socket-receive-memory-v1",
                        "neoclr_socket_receive_memory_v1",
                    ),
                    "neoCLR.Runtime.SocketSend" => {
                        ("socket-send-memory-v1", "neoclr_socket_send_memory_v1")
                    }
                    "neoCLR.Runtime.SocketReceiveUntil" => (
                        "socket-receive-until-memory-v1",
                        "neoclr_socket_receive_until_memory_v1",
                    ),
                    _ => (
                        "socket-send-until-memory-v1",
                        "neoclr_socket_send_until_memory_v1",
                    ),
                };
            }
        }
        let f = &mut input.functions[row["compiledIndex"]
            .as_u64()
            .ok_or("missing compiled index")? as usize];
        if f.name != row["name"].as_str().unwrap()
            || f.owner.is_some()
            || f.instance
            || f.receiver_byref
            || f.receiver_readonly
            || f.parameters != parameters
            || f.returns != result
            || f.no_result
            || f.impl_flags != 0x1000
            || f.pinvoke.is_some()
            || !f.body.is_empty()
            || !f.locals.is_empty()
            || f.is_virtual
            || f.is_override
            || f.is_abstract
            || !f.generic_parameters.is_empty()
            || !f.generic_arguments.is_empty()
            || !f.generic_constraints.is_empty()
            || !f.interface_implementations.is_empty()
            || !f.out_parameters.is_empty()
            || !f.out_when_true.is_empty()
            || !f.readonly_parameters.is_empty()
        {
            return Err("native socket transfer binding requires exact reserved Receive/Send/TransferResult InternalCall contract".into());
        }
        f.impl_flags = 0;
        f.body = if result == Type::Boolean {
            vec![Op::Bool(false), Op::Return]
        } else if result == Type::Int64 {
            vec![Op::Int64(0), Op::Return]
        } else {
            vec![Op::Void, Op::PackValue(Type::Void), Op::Return]
        };
        bindings.push(json!({"definition": row["definition"], "name": row["name"],
            "compiledIndex": row["compiledIndex"], "implementation": implementation, "symbol": symbol,
            "storage": "explicit host socket scope; 64 shared socket operations; rooted callbacks; owner-thread deferred polling"}));
    }
    Ok(bindings)
}

pub fn timers(input: &mut neoclr::Module, selection: &Value) -> Result<Vec<Value>, Error> {
    completion_services(input, selection, false)
}
pub fn scheduler(input: &mut neoclr::Module, selection: &Value) -> Result<Vec<Value>, Error> {
    completion_services(input, selection, true)
}
fn completion_services(
    input: &mut neoclr::Module,
    selection: &Value,
    submission: bool,
) -> Result<Vec<Value>, Error> {
    let mut bindings = vec![];
    for row in selection["functions"]
        .as_array()
        .ok_or("missing selection inventory")?
    {
        if row["name"].as_str().is_some_and(|name| {
            name.starts_with("neoCLR.Runtime.Scheduler") || name == "neoCLR.Runtime.ScheduleTask"
        }) != submission
        {
            continue;
        }
        let (parameters, result, implementation, symbol) = match row["name"].as_str() {
            Some("neoCLR.Runtime.SchedulerRegister") => (
                vec![
                    Type::Int64,
                    neoclr::assembler::parse_type("fn<Void>")
                        .expect("fixed scheduler callback signature"),
                ],
                Type::Int64,
                "scheduler-register-v1",
                "neoclr_scheduler_register_managed_v1",
            ),
            Some("neoCLR.Runtime.SchedulerActivate") => (
                vec![Type::Int64],
                Type::Boolean,
                "scheduler-activate-v1",
                "neoclr_scheduler_activate_managed_v1",
            ),
            Some("neoCLR.Runtime.SchedulerCancel") => (
                vec![Type::Int64],
                Type::Boolean,
                "scheduler-cancel-v1",
                "neoclr_scheduler_cancel_managed_v1",
            ),
            Some("neoCLR.Runtime.SchedulerCapture") => (
                vec![],
                Type::Int64,
                "scheduler-capture-v1",
                "neoclr_scheduler_capture_managed_v1",
            ),
            Some("neoCLR.Runtime.SchedulerSubmitTo") => (
                vec![
                    Type::Int64,
                    neoclr::assembler::parse_type("fn<Void>")
                        .expect("fixed scheduler callback signature"),
                ],
                Type::Int32,
                "scheduler-submit-to-v1",
                "neoclr_scheduler_submit_to_managed_v1",
            ),
            Some("neoCLR.Runtime.ScheduleTask") => (
                vec![
                    neoclr::assembler::parse_type("fn<Void>")
                        .expect("fixed task callback signature"),
                ],
                Type::Void,
                "task-schedule-v1",
                "neoclr_schedule_task_managed_v1",
            ),
            Some("neoCLR.Runtime.SchedulerSubmit") => (
                vec![
                    neoclr::assembler::parse_type("fn<Void>")
                        .expect("fixed scheduler callback signature"),
                ],
                Type::Int32,
                "scheduler-submit-v1",
                "neoclr_scheduler_submit_managed_v1",
            ),
            Some("neoCLR.Runtime.TimerStart") => (
                vec![
                    Type::Int32,
                    neoclr::assembler::parse_type("fn<Void>")
                        .expect("fixed timer callback signature"),
                ],
                Type::Int64,
                "timer-start-v1",
                "neoclr_timer_start_v1",
            ),
            Some("neoCLR.Runtime.TimerTryStart") => (
                vec![
                    Type::Int32,
                    neoclr::assembler::parse_type("fn<Void>")
                        .expect("fixed timer callback signature"),
                ],
                Type::Int64,
                "timer-try-start-v1",
                "neoclr_timer_try_start_v1",
            ),
            Some("neoCLR.Runtime.TimerCancel") => (
                vec![Type::Int64],
                Type::Boolean,
                "timer-cancel-v1",
                "neoclr_timer_cancel_v1",
            ),
            _ => continue,
        };
        let f = &mut input.functions[row["compiledIndex"]
            .as_u64()
            .ok_or("missing compiled index")? as usize];
        if f.name != row["name"].as_str().unwrap()
            || f.owner.is_some()
            || f.instance
            || f.receiver_byref
            || f.receiver_readonly
            || (f.parameters != parameters
                && !(implementation == "task-schedule-v1"
                    && f.parameters
                        == vec![
                            neoclr::assembler::parse_type("fn<void>")
                                .expect("fixed no-result task callback signature"),
                        ]))
            || f.returns != result
            || (f.no_result && implementation != "task-schedule-v1")
            || f.impl_flags != 0x1000
            || f.pinvoke.is_some()
            || !f.body.is_empty()
            || !f.locals.is_empty()
            || f.is_virtual
            || f.is_override
            || f.is_abstract
            || !f.generic_parameters.is_empty()
            || !f.generic_arguments.is_empty()
            || !f.generic_constraints.is_empty()
            || !f.interface_implementations.is_empty()
            || !f.out_parameters.is_empty()
            || !f.out_when_true.is_empty()
            || !f.readonly_parameters.is_empty()
        {
            return Err("native completion binding requires exact reserved TimerStart/TimerCancel/SchedulerSubmit InternalCall contract".into());
        }
        f.impl_flags = 0;
        f.body = if f.no_result {
            vec![Op::Return]
        } else if result == Type::Void {
            vec![Op::Void, Op::Return]
        } else if result == Type::Boolean {
            vec![Op::Bool(false), Op::Return]
        } else if result == Type::Int64 {
            vec![Op::Int64(0), Op::Return]
        } else {
            vec![Op::Int(0), Op::Return]
        };
        bindings.push(json!({"definition": row["definition"], "name": row["name"],
            "compiledIndex": row["compiledIndex"], "implementation": implementation, "symbol": symbol,
            "storage": "private polled host scope; bounded shared operation table; rooted one-shot callbacks"}));
    }
    Ok(bindings)
}

pub fn stack_trace(input: &mut neoclr::Module, selection: &Value) -> Result<Vec<Value>, Error> {
    let mut bindings = vec![];
    for row in selection["functions"]
        .as_array()
        .ok_or("missing selection inventory")?
    {
        if row["name"] != "neoCLR.Runtime.StackTraceCapture" {
            continue;
        }
        let f = &mut input.functions[row["compiledIndex"]
            .as_u64()
            .ok_or("missing compiled index")? as usize];
        if f.name != "neoCLR.Runtime.StackTraceCapture"
            || f.owner.is_some()
            || f.instance
            || f.parameters != [Type::Int32]
            || f.returns != Type::String
            || f.no_result
            || f.impl_flags != 0x1000
            || f.pinvoke.is_some()
            || !f.body.is_empty()
            || !f.locals.is_empty()
            || !f.generic_parameters.is_empty()
            || !f.generic_arguments.is_empty()
            || !f.generic_constraints.is_empty()
            || f.receiver_byref
            || f.receiver_readonly
            || f.is_virtual
            || f.is_override
            || f.is_abstract
            || !f.interface_implementations.is_empty()
            || !f.out_parameters.is_empty()
            || !f.out_when_true.is_empty()
            || !f.readonly_parameters.is_empty()
        {
            return Err(
                "stack capture binding requires exact reserved InternalCall contract".into(),
            );
        }
        f.impl_flags = 0;
        f.body = vec![Op::Branch(0)];
        bindings.push(json!({"definition":row["definition"], "name":row["name"],
            "compiledIndex":row["compiledIndex"], "implementation":"stack-trace-capture-v1",
            "symbol":"neoclr_stack_trace_capture_v1", "storage":"owned UTF-8 snapshot of active logical guest frames"}));
    }
    Ok(bindings)
}

pub fn gc_collect(input: &mut neoclr::Module, selection: &Value) -> Result<Vec<Value>, Error> {
    let mut bindings = vec![];
    for row in selection["functions"]
        .as_array()
        .ok_or("missing selection inventory")?
    {
        let (parameters, result, implementation, symbol) = match row["name"].as_str() {
            Some("neoCLR.Runtime.GCCollect") => (
                vec![],
                Type::Void,
                "gc-collect-v1",
                "neoclr_gc_collect_managed_v1",
            ),
            _ => continue,
        };
        let f = &mut input.functions[row["compiledIndex"]
            .as_u64()
            .ok_or("missing compiled index")? as usize];
        if f.name != row["name"].as_str().unwrap()
            || f.owner.is_some()
            || f.instance
            || f.receiver_byref
            || f.receiver_readonly
            || f.parameters != parameters
            || f.returns != result
            || f.no_result != (result == Type::Void)
            || f.impl_flags != 0x1000
            || f.pinvoke.is_some()
            || !f.body.is_empty()
            || !f.locals.is_empty()
            || f.is_virtual
            || f.is_override
            || f.is_abstract
            || !f.generic_parameters.is_empty()
            || !f.generic_arguments.is_empty()
            || !f.generic_constraints.is_empty()
            || !f.interface_implementations.is_empty()
            || !f.out_parameters.is_empty()
            || !f.out_when_true.is_empty()
            || !f.readonly_parameters.is_empty()
        {
            return Err(format!("native GC binding requires exact reserved InternalCall contract: {} params {:?} returns {:?} no_result {}", f.name, f.parameters, f.returns, f.no_result).into());
        }
        f.impl_flags = 0;
        f.body = vec![Op::Return];
        bindings.push(json!({"definition": row["definition"], "name": row["name"],
            "compiledIndex": row["compiledIndex"], "implementation": implementation, "symbol": symbol,
            "storage": "explicit collection using published guest and host roots"}));
    }
    Ok(bindings)
}

pub fn runtime_async(input: &mut neoclr::Module, selection: &Value) -> Result<Vec<Value>, Error> {
    let mut bindings = vec![];
    for row in selection["functions"]
        .as_array()
        .ok_or("missing selection inventory")?
    {
        let (parameters, result, implementation, symbol) = match row["name"].as_str() {
            Some("neoCLR.Runtime.RuntimeAsyncStartManaged") => (
                vec![
                    Type::Named("System.Object".into()),
                    neoclr::assembler::parse_type("fn<Void>").expect("fixed callback shape"),
                ],
                Type::Int64,
                "runtime-async-startmanaged-v1",
                "neoclr_runtime_async_startmanaged_v1",
            ),
            Some("neoCLR.Runtime.RuntimeAsyncCreateOwned") => (
                vec![Type::Named("System.Object".into())],
                Type::Int64,
                "runtime-async-createowned-v1",
                "neoclr_runtime_async_createowned_v1",
            ),
            Some("neoCLR.Runtime.RuntimeAsyncCurrentOwner") => (
                vec![],
                Type::Named("System.Object".into()),
                "runtime-async-currentowner-v1",
                "neoclr_runtime_async_currentowner_v1",
            ),
            Some("neoCLR.Runtime.RuntimeAsyncCreate") => (
                vec![],
                Type::Int64,
                "runtime-async-create-v1",
                "neoclr_runtime_async_create_v1",
            ),
            Some("neoCLR.Runtime.RuntimeAsyncStart") => (
                vec![
                    neoclr::assembler::parse_type("fn<Void>")
                        .expect("fixed runtime callback signature"),
                ],
                Type::Int64,
                "runtime-async-start-v1",
                "neoclr_runtime_async_start_v1",
            ),
            Some("neoCLR.Runtime.RuntimeAsyncCompleteUnit") => (
                vec![Type::Int64],
                Type::Boolean,
                "runtime-async-completeunit-v1",
                "neoclr_runtime_async_completeunit_v1",
            ),
            Some("neoCLR.Runtime.RuntimeAsyncAwaitUnit") => (
                vec![Type::Int64],
                Type::Void,
                "runtime-async-awaitunit-v1",
                "neoclr_runtime_async_awaitunit_v1",
            ),
            Some("neoCLR.Runtime.RuntimeAsyncRelease") => (
                vec![Type::Int64],
                Type::Boolean,
                "runtime-async-release-v1",
                "neoclr_runtime_async_release_v1",
            ),
            Some("neoCLR.Runtime.RuntimeAsyncIsCompleted") => (
                vec![Type::Int64],
                Type::Boolean,
                "runtime-async-iscompleted-v1",
                "neoclr_runtime_async_iscompleted_v1",
            ),
            Some("neoCLR.Runtime.RuntimeAsyncWaitCompletion") => (
                vec![Type::Int64],
                Type::Boolean,
                "runtime-async-waitcompletion-v1",
                "neoclr_runtime_async_waitcompletion_v1",
            ),
            _ => continue,
        };
        let f = &mut input.functions[row["compiledIndex"]
            .as_u64()
            .ok_or("missing compiled index")? as usize];
        if f.name != row["name"].as_str().unwrap()
            || f.owner.is_some()
            || f.instance
            || f.receiver_byref
            || f.receiver_readonly
            || f.parameters != parameters
            || f.returns != result
            || f.no_result != (result == Type::Void)
            || f.impl_flags != 0x1000
            || f.pinvoke.is_some()
            || !f.body.is_empty()
            || !f.locals.is_empty()
            || f.is_virtual
            || f.is_override
            || f.is_abstract
            || !f.generic_parameters.is_empty()
            || !f.generic_arguments.is_empty()
            || !f.generic_constraints.is_empty()
            || !f.interface_implementations.is_empty()
            || !f.out_parameters.is_empty()
            || !f.out_when_true.is_empty()
            || !f.readonly_parameters.is_empty()
        {
            return Err(format!("native runtime-async binding requires exact reserved InternalCall contract: {} params {:?} returns {:?} no_result {}", f.name, f.parameters, f.returns, f.no_result).into());
        }
        f.impl_flags = 0;
        f.body = if result == Type::Boolean {
            vec![Op::Bool(false), Op::Return]
        } else if result == Type::Int64 {
            vec![Op::Int64(0), Op::Return]
        } else if result != Type::Void {
            vec![Op::Branch(0)]
        } else {
            vec![Op::Return]
        };
        bindings.push(json!({"definition": row["definition"], "name": row["name"],
            "compiledIndex": row["compiledIndex"], "implementation": implementation, "symbol": symbol,
            "storage": "private polled host scope; bounded shared operation table; rooted one-shot callbacks"}));
    }
    Ok(bindings)
}

/// Reference-arena identity uses the same verified primitive as CIL ref.equal.
pub fn object_reference_equals(
    input: &mut neoclr::Module,
    selection: &Value,
) -> Result<Vec<Value>, Error> {
    let mut bindings = vec![];
    for row in selection["functions"]
        .as_array()
        .ok_or("missing selection inventory")?
    {
        if row["name"] != "neoCLR.Runtime.ObjectReferenceEquals" {
            continue;
        }
        let f = &mut input.functions[row["compiledIndex"]
            .as_u64()
            .ok_or("missing compiled index")? as usize];
        let object = Type::Named("System.Object".into());
        if f.name != row["name"].as_str().unwrap()
            || f.owner.is_some()
            || f.instance
            || f.receiver_byref
            || f.receiver_readonly
            || f.parameters != [object.clone(), object]
            || f.returns != Type::Boolean
            || f.no_result
            || f.impl_flags != 0x1000
            || f.pinvoke.is_some()
            || !f.body.is_empty()
            || !f.locals.is_empty()
            || f.is_virtual
            || f.is_override
            || f.is_abstract
            || !f.generic_parameters.is_empty()
            || !f.generic_arguments.is_empty()
            || !f.generic_constraints.is_empty()
            || !f.interface_implementations.is_empty()
            || !f.out_parameters.is_empty()
            || !f.out_when_true.is_empty()
            || !f.readonly_parameters.is_empty()
        {
            return Err("native identity binding requires exact ObjectReferenceEquals(Object,Object) -> Boolean InternalCall contract".into());
        }
        f.impl_flags = 0;
        f.body = vec![Op::Arg(0), Op::Arg(1), Op::ReferenceEqual, Op::Return];
        bindings.push(json!({"definition": row["definition"], "name": row["name"],
            "compiledIndex": row["compiledIndex"], "implementation": "object-reference-equals-intrinsic-v1",
            "semantics": "reference identity including null; no content comparison or allocation"}));
    }
    Ok(bindings)
}

/// Closed-image type identity shares the token equality primitive; no addresses escape.
pub fn type_equals(input: &mut neoclr::Module, selection: &Value) -> Result<Vec<Value>, Error> {
    let mut bindings = vec![];
    for row in selection["functions"]
        .as_array()
        .ok_or("missing selection inventory")?
    {
        if row["name"] != "neoCLR.Runtime.TypeEquals" {
            continue;
        }
        let f = &mut input.functions[row["compiledIndex"]
            .as_u64()
            .ok_or("missing compiled index")? as usize];
        if f.name != row["name"].as_str().unwrap()
            || f.owner.is_some()
            || f.instance
            || f.receiver_byref
            || f.receiver_readonly
            || f.parameters != [Type::RuntimeTypeHandle, Type::RuntimeTypeHandle]
            || f.returns != Type::Boolean
            || f.no_result
            || f.impl_flags != 0x1000
            || f.pinvoke.is_some()
            || !f.body.is_empty()
            || !f.locals.is_empty()
            || f.is_virtual
            || f.is_override
            || f.is_abstract
            || !f.generic_parameters.is_empty()
            || !f.generic_arguments.is_empty()
            || !f.generic_constraints.is_empty()
            || !f.interface_implementations.is_empty()
            || !f.out_parameters.is_empty()
            || !f.out_when_true.is_empty()
            || !f.readonly_parameters.is_empty()
        {
            return Err("native identity binding requires exact TypeEquals(RuntimeTypeHandle,RuntimeTypeHandle) -> Boolean InternalCall contract".into());
        }
        f.impl_flags = 0;
        f.body = vec![Op::Arg(0), Op::Arg(1), Op::Equal, Op::Return];
        bindings.push(json!({"definition": row["definition"], "name": row["name"],
            "compiledIndex": row["compiledIndex"], "implementation": "type-equals-intrinsic-v1",
            "semantics": "closed-image type identity; no names, addresses, allocation or invocation rights"}));
    }
    Ok(bindings)
}

#[cfg(test)]
mod identity_tests {
    use super::*;

    #[test]
    fn identity_binding_requires_exact_reserved_contract() {
        let mut source = neoclr::assemble(".module Identity\n.type class System.Object\n.end\n.function neoCLR.Runtime.ObjectReferenceEquals(System.Object left, System.Object right) -> Boolean\nldc.bool false\nret\n.end\n").unwrap();
        source.functions[0].impl_flags = 0x1000;
        source.functions[0].body.clear();
        let inventory = json!({"functions":[{"name":"neoCLR.Runtime.ObjectReferenceEquals","compiledIndex":0}]});
        for change in 0..6 {
            let mut input = source.clone();
            match change {
                0 => input.functions[0].impl_flags = 0,
                1 => input.functions[0].body = vec![Op::Bool(false), Op::Return],
                2 => input.functions[0].parameters[0] = Type::String,
                3 => input.functions[0].returns = Type::Int32,
                4 => input.functions[0].receiver_byref = true,
                _ => input.functions[0].out_parameters = vec![0],
            }
            assert!(object_reference_equals(&mut input, &inventory).is_err());
        }
        assert_eq!(
            object_reference_equals(&mut source, &inventory)
                .unwrap()
                .len(),
            1
        );
        assert_eq!(source.functions[0].impl_flags, 0);
        assert!(matches!(source.functions[0].body[2], Op::ReferenceEqual));
    }
}

#[cfg(test)]
mod deadline_tests {
    use super::*;
    #[test]
    fn deadlines_and_timers_require_exact_reserved_signatures_and_internal_bodies() {
        for (name, signature) in [
            ("ScheduleTask", "fn<Void> callback) -> Void"),
            ("ScheduleTask", "fn<void> callback) -> Void"),
            ("ScheduleTask", "fn<void> callback) -> void"),
            ("SchedulerSubmit", "fn<Void> callback) -> Int32"),
            ("SchedulerCapture", ") -> Int64"),
            (
                "SchedulerRegister",
                "Int64 destination, fn<Void> callback) -> Int64",
            ),
            ("SchedulerActivate", "Int64 registration) -> Boolean"),
            ("SchedulerCancel", "Int64 registration) -> Boolean"),
            (
                "SchedulerSubmitTo",
                "Int64 destination, fn<Void> callback) -> Int32",
            ),
            (
                "TimerStart",
                "Int32 milliseconds, fn<Void> callback) -> Int64",
            ),
            (
                "TimerTryStart",
                "Int32 milliseconds, fn<Void> callback) -> Int64",
            ),
            ("TimerCancel", "Int64 handle) -> Boolean"),
            ("SocketDeadlineAfter", "Int32 milliseconds) -> Int64"),
            ("SocketDeadlineExpired", "Int64 deadline) -> Boolean"),
            (
                "SocketReceiveUntil",
                "Int64 socket, arrayref<Byte> buffer, Int32 offset, Int32 count, Int64 deadline, fn<Void> callback) -> Value",
            ),
            (
                "SocketSendUntil",
                "Int64 socket, arrayref<Byte> buffer, Int32 offset, Int32 count, Int64 deadline, fn<Void> callback) -> Value",
            ),
        ] {
            let source = neoclr::assemble(&format!(".module Contract\n.function neoCLR.Runtime.{name}({signature}\n.methodimpl InternalCall\n.end")).unwrap();
            let inventory =
                json!({"functions":[{"name":format!("neoCLR.Runtime.{name}"),"compiledIndex":0}]});
            let bind = if name.starts_with("Scheduler") || name == "ScheduleTask" {
                scheduler
            } else if name.starts_with("Timer") {
                timers
            } else {
                socket_transfer
            };
            for change in 0..6 {
                let mut input = source.clone();
                match change {
                    0 => input.functions[0].impl_flags = 0,
                    1 => input.functions[0].body = vec![Op::Void, Op::Return],
                    2 => {
                        if input.functions[0].parameters.is_empty() {
                            input.functions[0].parameters.push(Type::String);
                        } else {
                            input.functions[0].parameters[0] = Type::String;
                        }
                    }
                    3 => input.functions[0].returns = Type::String,
                    4 => {
                        input.functions[0].no_result = true;
                        if name == "ScheduleTask" {
                            input.functions[0].returns = Type::Int32;
                        }
                    }
                    _ => input.functions[0].out_parameters = vec![0],
                }
                assert!(
                    bind(&mut input, &inventory).is_err(),
                    "{name}: mutation {change}"
                );
            }
            assert_eq!(bind(&mut source.clone(), &inventory).unwrap().len(), 1);
        }
    }
}

/// Match verified closed instantiations while retaining the source-owned queue contract.
pub fn task_queue(
    input: &mut neoclr::Module,
    selection: &Value,
    source: &neoclr::Module,
) -> Result<(Vec<Value>, Value), Error> {
    let mut rows = vec![];
    let mut queue_type = None;
    for row in selection["functions"]
        .as_array()
        .ok_or("missing selection inventory")?
    {
        let (register, implementation, symbol) = match row["name"].as_str() {
            Some("neoCLR.Runtime.RegisterTaskQueue") => (
                true,
                "task-queue-register-v1",
                "neoclr_task_queue_register_v1",
            ),
            Some("neoCLR.Runtime.GetDefaultTaskQueue") => (
                false,
                "task-queue-default-v1",
                "neoclr_task_queue_default_v1",
            ),
            Some("neoCLR.Runtime.GetCurrentTaskQueue") => (
                false,
                "task-queue-current-v1",
                "neoclr_task_queue_current_v1",
            ),
            _ => continue,
        };
        let arguments: Vec<Type> = serde_json::from_value(row["methodArguments"].clone())?;
        let [ty] = arguments.as_slice() else {
            return Err("task queue binding requires one closed type argument".into());
        };
        let definition = source
            .type_definition(ty)
            .ok_or("missing source TaskQueue declaration")?;
        let is_queue = definition
            .origin
            .as_ref()
            .is_some_and(|o| o.name == "System.Concurrency.Tasks.TaskQueue")
            || (definition.name == "System.Concurrency.Tasks.TaskQueue"
                && (definition
                    .definition
                    .as_ref()
                    .is_some_and(|d| d.module == "System")
                    || selection["types"].as_array().is_some_and(|types| {
                        types.iter().any(|row| {
                            row["name"] == definition.name
                                && row["definition"]["module"] == "System"
                        })
                    })));
        if !is_queue
            || !definition.is_reference_type
            || !definition.generic_parameters.is_empty()
            || queue_type.as_ref().is_some_and(|other| other != ty)
        {
            return Err(
                "native task queue binding requires one source-owned TaskQueue type".into(),
            );
        }
        let member = |f: &neoclr::metadata::Function| {
            f.origin
                .as_ref()
                .map_or_else(
                    || f.name.rsplit('.').next().unwrap_or(""),
                    |o| o.name.as_str(),
                )
                .to_owned()
        };
        if source
            .functions
            .iter()
            .filter(|f| {
                f.owner.as_ref() == Some(ty)
                    && f.instance
                    && f.no_result
                    && f.parameters.is_empty()
                    && f.generic_parameters.is_empty()
                    && member(f) == "Drain"
            })
            .count()
            != 1
        {
            return Err("native task queue binding requires unique source Drain contract".into());
        }
        queue_type = Some(ty.clone());
        let f = &mut input.functions[row["compiledIndex"]
            .as_u64()
            .ok_or("missing compiled index")? as usize];
        if f.name
            != row["compiledName"]
                .as_str()
                .ok_or("missing compiled service name")?
            || f.owner.is_some()
            || f.instance
            || f.receiver_byref
            || f.receiver_readonly
            || f.parameters != if register { vec![ty.clone()] } else { vec![] }
            || f.returns != if register { Type::Void } else { ty.clone() }
            || (f.no_result && !register)
            || f.impl_flags != 0x1000
            || f.pinvoke.is_some()
            || !f.body.is_empty()
            || !f.locals.is_empty()
            || f.is_virtual
            || f.is_override
            || f.is_abstract
            || !f.generic_parameters.is_empty()
            || !f.generic_arguments.is_empty()
            || !f.generic_constraints.is_empty()
            || !f.interface_implementations.is_empty()
            || !f.out_parameters.is_empty()
            || !f.out_when_true.is_empty()
            || !f.readonly_parameters.is_empty()
        {
            return Err(
                "native task queue binding requires exact closed InternalCall contract".into(),
            );
        }
        f.impl_flags = 0;
        f.body = if register && f.no_result {
            vec![Op::Return]
        } else if register {
            vec![Op::Void, Op::Return]
        } else {
            vec![Op::Branch(0)]
        };
        rows.push(json!({"definition":row["definition"],"name":row["name"],"compiledIndex":row["compiledIndex"],
            "implementation":implementation,"symbol":symbol,"queueType":ty}));
    }
    for row in selection["functions"].as_array().unwrap() {
        if row["name"] != "neoCLR.Runtime.DrainEntryTasks" {
            continue;
        }
        let host_io = selection["functions"].as_array().unwrap().iter().any(|r| {
            r["name"].as_str().is_some_and(|n| {
                n.starts_with("neoCLR.Runtime.Timer")
                    || n.starts_with("neoCLR.Runtime.Dns")
                    || n.starts_with("neoCLR.Runtime.FileAppend")
                    || (n.starts_with("neoCLR.Runtime.Socket")
                        && !matches!(
                            n,
                            "neoCLR.Runtime.SocketListen"
                                | "neoCLR.Runtime.SocketLocalPort"
                                | "neoCLR.Runtime.SocketClose"
                                | "neoCLR.Runtime.SocketDeadlineAfter"
                                | "neoCLR.Runtime.SocketDeadlineExpired"
                        ))
            })
        });
        let f = &mut input.functions[row["compiledIndex"]
            .as_u64()
            .ok_or("missing compiled index")? as usize];
        if f.name != "neoCLR.Runtime.DrainEntryTasks"
            || f.owner.is_some()
            || f.instance
            || f.receiver_byref
            || f.receiver_readonly
            || !f.parameters.is_empty()
            || f.returns != Type::Void
            || f.impl_flags != 0x1000
            || f.pinvoke.is_some()
            || !f.body.is_empty()
            || !f.locals.is_empty()
            || f.is_virtual
            || f.is_override
            || f.is_abstract
            || !f.generic_parameters.is_empty()
            || !f.generic_arguments.is_empty()
            || !f.generic_constraints.is_empty()
            || !f.interface_implementations.is_empty()
            || !f.out_parameters.is_empty()
            || !f.out_when_true.is_empty()
            || !f.readonly_parameters.is_empty()
            || row["methodArguments"]
                .as_array()
                .is_some_and(|a| !a.is_empty())
        {
            return Err("native entry drain binding requires exact DrainEntryTasks() -> Void InternalCall contract".into());
        }
        f.impl_flags = 0;
        f.body = if f.no_result {
            vec![Op::Return]
        } else {
            vec![Op::Void, Op::Return]
        };
        rows.push(json!({"definition":row["definition"],"name":row["name"],"compiledIndex":row["compiledIndex"],
            "implementation":"entry-task-drain-v1","requiresHostIo":host_io}));
    }
    let mut frames = json!({});
    if let Some(ty) = queue_type {
        for (index, f) in input.functions.iter().enumerate() {
            if f.owner.as_ref() != Some(&ty)
                || !f.instance
                || !f.no_result
                || !f.generic_parameters.is_empty()
            {
                continue;
            }
            let name = f.origin.as_ref().map_or_else(
                || f.name.rsplit('.').next().unwrap_or(""),
                |o| o.name.as_str(),
            );
            if (name == "Drain" && f.parameters.is_empty())
                || (name == "Run"
                    && f.parameters
                        == [neoclr::assembler::parse_type("fn<Void>").expect("fixed signature")])
            {
                if !frames[name].is_null() {
                    return Err("ambiguous TaskQueue execution member".into());
                }
                frames[name] = json!(index);
            }
        }
    }
    Ok((rows, frames))
}

#[cfg(test)]
mod task_queue_tests {
    use super::*;
    #[test]
    fn entry_drain_requires_exact_service_and_marks_host_completion_work() {
        let mut source = neoclr::assemble(".module System\n.references ()\n.function neoCLR.Runtime.DrainEntryTasks() -> Void\nldvoid\nret\n.end").unwrap();
        source.functions[0].impl_flags = 0x1000;
        source.functions[0].body.clear();
        let inventory =
            json!({"functions":[{"name":"neoCLR.Runtime.DrainEntryTasks","compiledIndex":0}]});
        let (rows, _) = task_queue(&mut source.clone(), &inventory, &source).unwrap();
        assert_eq!(rows[0]["implementation"], "entry-task-drain-v1");
        let mut no_result = source.clone();
        no_result.functions[0].no_result = true;
        task_queue(&mut no_result, &inventory, &source).unwrap();
        assert!(matches!(
            no_result.functions[0].body.as_slice(),
            [Op::Return]
        ));
        for change in 0..8 {
            let mut input = source.clone();
            match change {
                0 => input.functions[0].impl_flags = 0,
                1 => input.functions[0].body = vec![Op::Void, Op::Return],
                2 => input.functions[0].parameters.push(Type::Int32),
                3 => input.functions[0].returns = Type::Int32,
                4 => input.functions[0].instance = true,
                5 => input.functions[0].receiver_readonly = true,
                6 => input.functions[0].generic_arguments.push(Type::Int32),
                _ => input.functions[0].out_parameters.push(0),
            }
            assert!(
                task_queue(&mut input, &inventory, &source).is_err(),
                "mutation {change}"
            );
        }
        for service in [
            "SocketWaitReadClosure",
            "SocketAccept",
            "SocketReceive",
            "SocketSend",
            "SocketReceiveUntil",
            "SocketSendUntil",
            "SocketConnectResult",
            "DnsLookup",
            "DnsLookupUntil",
        ] {
            let mut selected = inventory.clone();
            selected["functions"]
                .as_array_mut()
                .unwrap()
                .push(json!({"name":format!("neoCLR.Runtime.{service}")}));
            let (rows, _) = task_queue(&mut source.clone(), &selected, &source).unwrap();
            assert_eq!(rows[0]["requiresHostIo"], true);
        }
    }
    #[test]
    fn queue_binding_preserves_closed_source_ownership_and_rejects_impostors() {
        for service in [
            "RegisterTaskQueue",
            "GetDefaultTaskQueue",
            "GetCurrentTaskQueue",
        ] {
            let register = service == "RegisterTaskQueue";
            let parameters = if register {
                "System.Concurrency.Tasks.TaskQueue queue"
            } else {
                ""
            };
            let returns = if register {
                "Void"
            } else {
                "System.Concurrency.Tasks.TaskQueue"
            };
            let compiled = format!("neoCLR.Runtime.{service}$aot_method_1");
            let mut source = neoclr::assemble(&format!(".module System\n.references ()\n.type class System.Concurrency.Tasks.TaskQueue\n.method instance Drain() -> void\nret\n.end\n.end\n.function Stub({parameters}) -> {returns}\nAgain:\nbr Again\n.end")).unwrap();
            source.functions[1].name = compiled.clone();
            source.functions[1].impl_flags = 0x1000;
            source.functions[1].body.clear();
            let inventory = json!({"functions":[{"name":format!("neoCLR.Runtime.{service}"),"compiledName":compiled,"compiledIndex":1,"methodArguments":[Type::Named("System.Concurrency.Tasks.TaskQueue".into())]}]});
            let (rows, frames) = task_queue(&mut source.clone(), &inventory, &source).unwrap();
            assert_eq!(rows.len(), 1);
            assert_eq!(frames["Drain"], 0);
            for change in 0..6 {
                let mut input = source.clone();
                match change {
                    0 => input.functions[1].impl_flags = 0,
                    1 => input.functions[1].body = vec![Op::Void, Op::Return],
                    2 => input.functions[1].parameters.push(Type::Int32),
                    3 => input.functions[1].returns = Type::Int32,
                    4 => input.functions[1].no_result = true,
                    _ => input.functions[1].readonly_parameters = vec![0],
                }
                if change == 4 && register {
                    assert!(task_queue(&mut input, &inventory, &source).is_ok());
                } else {
                    assert!(task_queue(&mut input, &inventory, &source).is_err());
                }
            }
            let mut missing_drain = source.clone();
            missing_drain.functions[0].name = "Different".into();
            assert!(task_queue(&mut source.clone(), &inventory, &missing_drain).is_err());
            let mut wrong_owner = source.clone();
            wrong_owner.types[0].is_reference_type = false;
            assert!(task_queue(&mut source.clone(), &inventory, &wrong_owner).is_err());
            let mut no_argument = inventory.clone();
            no_argument["functions"][0]["methodArguments"] = json!([]);
            assert!(task_queue(&mut source.clone(), &no_argument, &source).is_err());
        }
    }
}

#[cfg(test)]
mod type_identity_tests {
    use super::*;

    #[test]
    fn type_equals_requires_exact_reserved_contract() {
        let source = neoclr::assemble(".module Identity\n.function neoCLR.Runtime.TypeEquals(RuntimeTypeHandle left, RuntimeTypeHandle right) -> Boolean\n.methodimpl InternalCall\n.end\n").unwrap();
        let inventory =
            json!({"functions":[{"name":"neoCLR.Runtime.TypeEquals","compiledIndex":0}]});
        for change in 0..8 {
            let mut input = source.clone();
            match change {
                0 => input.functions[0].impl_flags = 0,
                1 => input.functions[0].body = vec![Op::Bool(false), Op::Return],
                2 => input.functions[0].parameters[0] = Type::UInt64,
                3 => input.functions[0].returns = Type::Int32,
                4 => input.functions[0].receiver_byref = true,
                5 => input.functions[0].out_parameters = vec![0],
                6 => input.functions[0].owner = Some(Type::Named("Pretender".into())),
                _ => input.functions[0].generic_parameters = vec![Some("T".into())],
            }
            assert!(type_equals(&mut input, &inventory).is_err());
        }
        let mut input = source.clone();
        assert_eq!(type_equals(&mut input, &inventory).unwrap().len(), 1);
        assert_eq!(input.functions[0].impl_flags, 0);
        assert!(matches!(input.functions[0].body[2], Op::Equal));
    }
    #[test]
    fn append_requires_the_exact_file_output_contract() {
        let source = neoclr::assemble(".module AppendBinding\n.function neoCLR.Runtime.AppendAllText(String path,String text,Int32 limit) -> Int32\n.methodimpl InternalCall\n.end\n").unwrap();
        let inventory =
            json!({"functions":[{"compiledIndex":0,"name":"neoCLR.Runtime.AppendAllText"}]});
        for variant in 0..6 {
            let mut input = source.clone();
            let f = &mut input.functions[0];
            match variant {
                0 => f.parameters.push(Type::Int32),
                1 => f.returns = Type::String,
                2 => f.impl_flags = 0,
                3 => f.body.push(Op::Int(0)),
                4 => f.no_result = true,
                _ => f.locals.push(Type::String),
            }
            assert!(file_output(&mut input, &inventory).is_err());
        }
        let mut input = source;
        let bindings = file_output(&mut input, &inventory).unwrap();
        assert_eq!(bindings[0]["symbol"], "neoclr_file_append_utf8_v1");
    }

    #[test]
    fn system_culture_requires_the_exact_internal_call_contract() {
        let source = neoclr::assemble(".module CultureBinding\n.function neoCLR.Runtime.SystemCultureName() -> String\n.methodimpl InternalCall\n.end\n").unwrap();
        let inventory =
            json!({"functions":[{"compiledIndex":0,"name":"neoCLR.Runtime.SystemCultureName"}]});
        for variant in 0..6 {
            let mut input = source.clone();
            let f = &mut input.functions[0];
            match variant {
                0 => f.parameters.push(Type::Int32),
                1 => f.returns = Type::Int32,
                2 => f.impl_flags = 0,
                3 => f.body.push(Op::String(String::new())),
                4 => f.no_result = true,
                _ => f.locals.push(Type::String),
            }
            assert!(system_culture(&mut input, &inventory).is_err());
        }
        let mut input = source;
        let bindings = system_culture(&mut input, &inventory).unwrap();
        assert_eq!(bindings[0]["symbol"], "neoclr_system_culture_name_v1");
        assert_eq!(input.functions[0].impl_flags, 0);
    }

    #[test]
    fn environment_snapshot_requires_the_exact_internal_call_contract() {
        let source = neoclr::assemble(".module CultureBinding\n.function neoCLR.Runtime.EnvironmentSnapshot() -> String\n.methodimpl InternalCall\n.end\n").unwrap();
        let inventory =
            json!({"functions":[{"compiledIndex":0,"name":"neoCLR.Runtime.EnvironmentSnapshot"}]});
        for variant in 0..6 {
            let mut input = source.clone();
            let f = &mut input.functions[0];
            match variant {
                0 => f.parameters.push(Type::Int32),
                1 => f.returns = Type::Int32,
                2 => f.impl_flags = 0,
                3 => f.body.push(Op::String(String::new())),
                4 => f.no_result = true,
                _ => f.locals.push(Type::String),
            }
            assert!(environment_snapshot(&mut input, &inventory).is_err());
        }
        let mut input = source;
        let bindings = environment_snapshot(&mut input, &inventory).unwrap();
        assert_eq!(bindings[0]["symbol"], "neoclr_environment_snapshot_v1");
        assert_eq!(input.functions[0].impl_flags, 0);
    }

    #[test]
    fn file_watcher_requires_the_exact_internal_call_contract() {
        let source = neoclr::assemble(".module WatchBinding\n.function neoCLR.Runtime.FileWatch(Int32 operation,String path,String filter,Int64 handle,Int32 recursive) -> Value\n.methodimpl InternalCall\n.end\n").unwrap();
        let inventory =
            json!({"functions":[{"compiledIndex":0,"name":"neoCLR.Runtime.FileWatch"}]});
        for variant in 0..5 {
            let mut input = source.clone();
            match variant {
                0 => input.functions[0].parameters[3] = Type::Int32,
                1 => input.functions[0].returns = Type::String,
                2 => input.functions[0].impl_flags = 0,
                3 => input.functions[0].body.push(Op::Int(0)),
                _ => input.functions[0].locals.push(Type::String),
            }
            assert!(file_watch(&mut input, &inventory).is_err());
        }
        let mut input = source;
        assert_eq!(
            file_watch(&mut input, &inventory).unwrap()[0]["symbol"],
            "neoclr_file_watch_v1"
        );
    }

    #[test]
    fn environment_platform_requires_the_exact_internal_call_contract() {
        let source = neoclr::assemble(".module CultureBinding\n.function neoCLR.Runtime.EnvironmentPlatformInfo(Int32 selector) -> String\n.methodimpl InternalCall\n.end\n").unwrap();
        let inventory = json!({"functions":[{"compiledIndex":0,"name":"neoCLR.Runtime.EnvironmentPlatformInfo"}]});
        for variant in 0..6 {
            let mut input = source.clone();
            let f = &mut input.functions[0];
            match variant {
                0 => f.parameters.push(Type::Int32),
                1 => f.returns = Type::Int32,
                2 => f.impl_flags = 0,
                3 => f.body.push(Op::String(String::new())),
                4 => f.no_result = true,
                _ => f.locals.push(Type::String),
            }
            assert!(environment_platform(&mut input, &inventory).is_err());
        }
        let mut input = source;
        let bindings = environment_platform(&mut input, &inventory).unwrap();
        assert_eq!(bindings[0]["symbol"], "neoclr_environment_platform_v1");
        assert_eq!(input.functions[0].impl_flags, 0);
    }

    #[test]
    fn time_zone_rules_require_exact_internal_call_contracts() {
        for (name, signature, result, symbol) in [
            ("UnixTimeTicks", "", "Int64", "neoclr_clock_unix_ticks_v1"),
            (
                "MonotonicTicks",
                "",
                "Int64",
                "neoclr_clock_monotonic_ticks_v1",
            ),
            (
                "TimeZoneExists",
                "String id",
                "Boolean",
                "neoclr_time_zone_exists_v1",
            ),
            (
                "TimeZoneOffset",
                "String id, Int64 ticks",
                "Int32",
                "neoclr_time_zone_offset_v1",
            ),
            (
                "TimeZoneDatabaseVersion",
                "",
                "String",
                "neoclr_time_zone_version_v1",
            ),
        ] {
            let source = neoclr::assemble(&format!(".module ZoneBinding\n.function neoCLR.Runtime.{name}({signature}) -> {result}\n.methodimpl InternalCall\n.end\n")).unwrap();
            let inventory =
                json!({"functions":[{"compiledIndex":0,"name":format!("neoCLR.Runtime.{name}")}]});
            for variant in 0..6 {
                let mut input = source.clone();
                let f = &mut input.functions[0];
                match variant {
                    0 => f.parameters.push(Type::Int32),
                    1 => f.returns = Type::Void,
                    2 => f.impl_flags = 0,
                    3 => f.body.push(Op::Int(0)),
                    4 => f.no_result = true,
                    _ => f.locals.push(Type::String),
                }
                assert!(time_zone_rules(&mut input, &inventory).is_err());
            }
            let mut input = source;
            let bindings = time_zone_rules(&mut input, &inventory).unwrap();
            assert_eq!(bindings[0]["symbol"], symbol);
            assert_eq!(input.functions[0].impl_flags, 0);
        }
    }

    #[test]
    fn runtime_async_requires_exact_native_contracts() {
        for (name, parameters, result) in [
            ("RuntimeAsyncCreate", "", "Int64"),
            ("RuntimeAsyncStart", "fn<Void> callback", "Int64"),
            ("RuntimeAsyncCompleteUnit", "Int64 operation", "Boolean"),
            ("RuntimeAsyncAwaitUnit", "Int64 operation", "void"),
            ("RuntimeAsyncRelease", "Int64 operation", "Boolean"),
            ("RuntimeAsyncIsCompleted", "Int64 operation", "Boolean"),
            ("RuntimeAsyncWaitCompletion", "Int64 operation", "Boolean"),
            ("GCCollect", "", "void"),
        ] {
            let source = neoclr::assemble(&format!(".module AsyncBinding\n.function neoCLR.Runtime.{name}({parameters}) -> {result}\n.methodimpl InternalCall\n.end\n")).unwrap();
            let inventory =
                json!({"functions":[{"compiledIndex":0,"name":format!("neoCLR.Runtime.{name}")}]});
            for variant in 0..6 {
                let mut input = source.clone();
                let f = &mut input.functions[0];
                match variant {
                    0 => f.parameters.push(Type::Int32),
                    1 => f.returns = Type::String,
                    2 => f.impl_flags = 0,
                    3 => f.body.push(Op::Int(0)),
                    4 => f.no_result = !f.no_result,
                    _ => f.locals.push(Type::String),
                }
                let bind = if name == "GCCollect" {
                    gc_collect
                } else {
                    runtime_async
                };
                assert!(
                    bind(&mut input, &inventory).is_err(),
                    "{name} variant {variant}"
                );
            }
            let mut input = source;
            let bind = if name == "GCCollect" {
                gc_collect
            } else {
                runtime_async
            };
            assert_eq!(bind(&mut input, &inventory).unwrap().len(), 1);
            assert_eq!(input.functions[0].impl_flags, 0);
        }
    }

    #[test]
    fn stack_trace_requires_exact_native_contract() {
        let source = neoclr::assemble(".module CaptureBinding\n.function neoCLR.Runtime.StackTraceCapture(Int32 skip) -> String\n.methodimpl InternalCall\n.end\n").unwrap();
        let inventory =
            json!({"functions":[{"compiledIndex":0,"name":"neoCLR.Runtime.StackTraceCapture"}]});
        for variant in 0..7 {
            let mut input = source.clone();
            let f = &mut input.functions[0];
            match variant {
                0 => f.parameters.clear(),
                1 => f.returns = Type::Int32,
                2 => f.impl_flags = 0,
                3 => f.body.push(Op::Int(0)),
                4 => f.no_result = true,
                5 => f.locals.push(Type::String),
                _ => f.instance = true,
            }
            assert!(
                stack_trace(&mut input, &inventory).is_err(),
                "variant {variant}"
            );
        }
        let mut input = source;
        assert_eq!(stack_trace(&mut input, &inventory).unwrap().len(), 1);
        assert_eq!(input.functions[0].impl_flags, 0);
    }
}

/// Private byte-slice cryptography contracts; explicit host binding, no foreign lookup.
pub fn cryptography(input: &mut neoclr::Module, selection: &Value) -> Result<Vec<Value>, Error> {
    let mut bindings = vec![];
    for row in selection["functions"]
        .as_array()
        .ok_or("missing selection inventory")?
    {
        let (operation, arity, result) = match row["name"].as_str() {
            Some("neoCLR.Runtime.CryptoSha256") => (1, 2, Type::Int32),
            Some("neoCLR.Runtime.CryptoHmacSha256") => (2, 3, Type::Int32),
            Some("neoCLR.Runtime.CryptoHmacSha256Verify") => (3, 3, Type::Boolean),
            Some("neoCLR.Runtime.CryptoRandomFill") => (4, 1, Type::Int32),
            _ => continue,
        };
        let index = row["compiledIndex"]
            .as_u64()
            .ok_or("missing compiled index")? as usize;
        let parameters = &input.functions[index].parameters;
        let valid_parameters = parameters.len() == arity
            && parameters.iter().enumerate().all(|(position, ty)| {
                let writable = operation == 4 || operation != 3 && position == arity - 1;
                input.type_definition(ty).is_some_and(|t| {
                    crate::memory_views::byte_memory(t)
                        && t.memory_view
                            == Some(if writable {
                                neoclr::metadata::MemoryViewKind::Span
                            } else {
                                neoclr::metadata::MemoryViewKind::ReadOnlySpan
                            })
                })
            });
        let f = &mut input.functions[index];
        if f.name != row["name"].as_str().unwrap()
            || f.owner.is_some()
            || f.instance
            || !valid_parameters
            || f.returns != result
            || f.no_result
            || f.impl_flags != 0x1000
            || !f.body.is_empty()
            || !f.locals.is_empty()
            || f.pinvoke.is_some()
            || f.receiver_byref
            || f.receiver_readonly
            || f.is_virtual
            || f.is_override
            || f.is_abstract
            || !f.generic_parameters.is_empty()
            || !f.generic_arguments.is_empty()
            || !f.generic_constraints.is_empty()
            || !f.interface_implementations.is_empty()
            || !f.out_parameters.is_empty()
            || !f.out_when_true.is_empty()
            || !f.readonly_parameters.is_empty()
        {
            return Err("native cryptography binding requires exact nongeneric byte-slice InternalCall contracts".into());
        }
        f.impl_flags = 0;
        f.body = vec![
            if result == Type::Boolean {
                Op::Bool(false)
            } else {
                Op::Int(0)
            },
            Op::Return,
        ];
        bindings.push(json!({"definition":row["definition"], "name":row["name"], "compiledIndex":index,
            "implementation":"cryptography-v1", "operation":operation, "symbol":"neoclr_cryptography_slices_v1"}));
    }
    Ok(bindings)
}

#[cfg(test)]
mod cryptography_tests {
    use super::*;
    #[test]
    fn crypto_binding_does_not_replace_managed_bodies_or_accept_changed_contracts() {
        let source = ".module Probe\n.function Placeholder(arrayref<Byte> data,arrayref<Byte> output) -> Int32\nldc.i4 0\nret\n.end";
        let mut original = neoclr::assemble(source).unwrap();
        for (name, kind) in [
            ("Read", neoclr::metadata::MemoryViewKind::ReadOnlySpan),
            ("Write", neoclr::metadata::MemoryViewKind::Span),
        ] {
            let mut t = crate::memory_views::test_module(kind, Type::Byte)
                .types
                .remove(0);
            t.name = name.into();
            original.types.push(t);
        }
        original.functions[0].name = "neoCLR.Runtime.CryptoSha256".into();
        original.functions[0].body.clear();
        original.functions[0].impl_flags = 0x1000;
        original.functions[0].parameters =
            vec![Type::Named("Read".into()), Type::Named("Write".into())];
        let selection =
            json!({"functions":[{"name":"neoCLR.Runtime.CryptoSha256","compiledIndex":0}]});
        let mut valid = original.clone();
        let rows = cryptography(&mut valid, &selection).unwrap();
        assert_eq!(rows[0]["operation"], 1);
        assert_eq!(rows[0]["symbol"], "neoclr_cryptography_slices_v1");
        for change in 0..8 {
            let mut bad = original.clone();
            let f = &mut bad.functions[0];
            match change {
                0 => {
                    f.impl_flags = 0;
                    f.body = vec![Op::Int(42), Op::Return];
                }
                1 => f.parameters[0] = Type::ArrayRef(Box::new(Type::Int32)),
                2 => f.returns = Type::Boolean,
                3 => f.generic_parameters.push(Some("T".into())),
                4 => f.no_result = true,
                5 => f.parameters.swap(0, 1),
                6 => f.parameters[0] = Type::ArrayRef(Box::new(Type::Byte)),
                _ => f.parameters[1] = Type::Named("Read".into()),
            }
            assert!(cryptography(&mut bad, &selection).is_err());
        }
    }
}

/// Private byte-array tls contracts; explicit host binding, no foreign lookup.
pub fn tls(input: &mut neoclr::Module, selection: &Value) -> Result<Vec<Value>, Error> {
    let mut bindings = vec![];
    for row in selection["functions"]
        .as_array()
        .ok_or("missing selection inventory")?
    {
        let (operation, arity, result) = match row["name"].as_str() {
            Some("neoCLR.Runtime.TlsCreateClient") => (1, 3, Type::Int32),
            Some("neoCLR.Runtime.TlsCreateServer") => (2, 4, Type::Int32),
            Some("neoCLR.Runtime.TlsCreateSession") => (3, 3, Type::Int32),
            Some("neoCLR.Runtime.TlsRelease") => (4, 1, Type::Int32),
            Some("neoCLR.Runtime.TlsAbort") => (5, 1, Type::Int32),
            Some("neoCLR.Runtime.TlsPump") => (6, 5, Type::Int32),
            _ => continue,
        };
        let index = row["compiledIndex"]
            .as_u64()
            .ok_or("missing compiled index")? as usize;
        let f = &mut input.functions[index];
        if f.name != row["name"].as_str().unwrap()
            || f.owner.is_some()
            || f.instance
            || f.parameters != vec![Type::ArrayRef(Box::new(Type::Byte)); arity]
            || f.returns != result
            || f.no_result
            || f.impl_flags != 0x1000
            || !f.body.is_empty()
            || !f.locals.is_empty()
            || f.pinvoke.is_some()
            || f.receiver_byref
            || f.receiver_readonly
            || f.is_virtual
            || f.is_override
            || f.is_abstract
            || !f.generic_parameters.is_empty()
            || !f.generic_arguments.is_empty()
            || !f.generic_constraints.is_empty()
            || !f.interface_implementations.is_empty()
            || !f.out_parameters.is_empty()
            || !f.out_when_true.is_empty()
            || !f.readonly_parameters.is_empty()
        {
            return Err(
                "native tls binding requires exact nongeneric byte-array InternalCall contracts"
                    .into(),
            );
        }
        f.impl_flags = 0;
        f.body = vec![
            if result == Type::Boolean {
                Op::Bool(false)
            } else {
                Op::Int(0)
            },
            Op::Return,
        ];
        bindings.push(
            json!({"definition":row["definition"], "name":row["name"], "compiledIndex":index,
            "implementation":"tls-v1", "operation":operation, "symbol":"neoclr_tls_managed_v2"}),
        );
    }
    Ok(bindings)
}

#[cfg(test)]
mod tls_tests {
    use super::*;
    #[test]
    fn tls_binding_does_not_replace_managed_bodies_or_accept_changed_contracts() {
        let source = ".module Probe\n.function neoCLR.Runtime.TlsCreateClient(arrayref<Byte> owner,arrayref<Byte> roots,arrayref<Byte> alpn) -> Int32\n.methodimpl InternalCall\n.end";
        let original = neoclr::assemble(source).unwrap();
        let selection =
            json!({"functions":[{"name":"neoCLR.Runtime.TlsCreateClient","compiledIndex":0}]});
        let mut valid = original.clone();
        let rows = tls(&mut valid, &selection).unwrap();
        assert_eq!(rows[0]["operation"], 1);
        assert_eq!(rows[0]["symbol"], "neoclr_tls_managed_v2");
        for change in 0..5 {
            let mut bad = original.clone();
            let f = &mut bad.functions[0];
            match change {
                0 => {
                    f.impl_flags = 0;
                    f.body = vec![Op::Int(42), Op::Return];
                }
                1 => f.parameters[0] = Type::ArrayRef(Box::new(Type::Int32)),
                2 => f.returns = Type::Boolean,
                3 => f.generic_parameters.push(Some("T".into())),
                _ => f.no_result = true,
            }
            assert!(tls(&mut bad, &selection).is_err());
        }
    }
}

#[cfg(test)]
mod native_text_array_tests {
    use super::*;

    #[test]
    fn source_owned_text_vectors_keep_exact_elements_and_internal_contracts() {
        for (name, element) in [("Utf8Encode", "Byte"), ("StringGraphemes", "Char")] {
            for result in [format!("{element}[]"), format!("arrayref<{element}>")] {
                let source = neoclr::assemble(&format!(
                    ".module System\n.references ()\n.function neoCLR.Runtime.{name}(String) -> {result}\n.methodimpl InternalCall\n.end\n"
                )).unwrap();
                let inventory = json!({"functions":[{"name":format!("neoCLR.Runtime.{name}"),"compiledIndex":0}]});
                let mut valid = source.clone();
                assert_eq!(utf8_text(&mut valid, &inventory).unwrap().len(), 1);
                assert_eq!(valid.functions[0].returns, source.functions[0].returns);
                assert!(matches!(
                    valid.functions[0].body.as_slice(),
                    [Op::Branch(0)]
                ));
                for mutation in 0..4 {
                    let mut invalid = source.clone();
                    match mutation {
                        0 => invalid.functions[0].returns = Type::ArrayRef(Box::new(Type::Int64)),
                        1 => invalid.functions[0].parameters[0] = Type::Int32,
                        2 => invalid.functions[0].impl_flags = 0,
                        _ => invalid.functions[0].body = vec![Op::Branch(0)],
                    }
                    assert!(utf8_text(&mut invalid, &inventory).is_err());
                }
            }
        }
    }
}

#[cfg(test)]
mod console_memory_tests {
    use super::*;
    #[test]
    fn console_memory_requires_retained_readonly_byte_identity() {
        use neoclr::metadata::MemoryViewKind;
        for kind in [
            MemoryViewKind::Span,
            MemoryViewKind::ReadOnlySpan,
            MemoryViewKind::Memory,
            MemoryViewKind::ReadOnlyMemory,
        ] {
            for element in [Type::Byte, Type::Int32] {
                let mut m = crate::memory_views::test_module(kind, element.clone());
                let mut f = neoclr::assemble(
                    ".module Test\n.function P() -> Value\nldc.i4 0\nvalue.pack Int32\nret\n.end",
                )
                .unwrap()
                .functions
                .remove(0);
                f.name = "neoCLR.Runtime.ConsoleWriteBytes".into();
                f.parameters = vec![Type::Boolean, Type::Named(m.types[0].name.clone())];
                f.body.clear();
                f.impl_flags = 0x1000;
                m.functions = vec![f];
                let selection = json!({"functions":[{"name":"neoCLR.Runtime.ConsoleWriteBytes","compiledIndex":0}]});
                let expected = matches!(
                    kind,
                    MemoryViewKind::ReadOnlyMemory | MemoryViewKind::ReadOnlySpan
                ) && element == Type::Byte;
                let result = console_stream_output(&mut m.clone(), &selection);
                assert_eq!(result.is_ok(), expected);
                if expected {
                    assert_eq!(
                        result.unwrap()[0]["implementation"],
                        "console-write-memory-v1"
                    );
                    m.types[0].memory_view = None;
                    assert!(console_stream_output(&mut m, &selection).is_err());
                }
            }
        }
    }
}

#[cfg(test)]
mod socket_memory_tests {
    use super::*;
    #[test]
    fn socket_transfer_requires_exact_persistent_byte_capabilities() {
        use neoclr::metadata::MemoryViewKind;
        for name in [
            "SocketReceive",
            "SocketSend",
            "SocketReceiveUntil",
            "SocketSendUntil",
        ] {
            let kind = if name.contains("Receive") {
                MemoryViewKind::Memory
            } else {
                MemoryViewKind::ReadOnlyMemory
            };
            for candidate in [
                MemoryViewKind::Memory,
                MemoryViewKind::ReadOnlyMemory,
                MemoryViewKind::Span,
                MemoryViewKind::ReadOnlySpan,
            ] {
                for element in [Type::Byte, Type::Int32] {
                    let mut m = crate::memory_views::test_module(candidate, element.clone());
                    let mut f = neoclr::assemble(".module Test\n.function P() -> Value\nldc.i4 0\nvalue.pack Int32\nret\n.end").unwrap().functions.remove(0);
                    f.name = format!("neoCLR.Runtime.{name}");
                    f.parameters = vec![Type::Int64, Type::Named(m.types[0].name.clone())];
                    if name.ends_with("Until") {
                        f.parameters.push(Type::Int64);
                    }
                    f.parameters
                        .push(neoclr::assembler::parse_type("fn<Void>").unwrap());
                    f.body.clear();
                    f.impl_flags = 0x1000;
                    let selection = json!({"functions":[{"name":f.name,"compiledIndex":0}]});
                    m.functions = vec![f];
                    assert_eq!(
                        socket_transfer(&mut m, &selection).is_ok(),
                        candidate == kind && element == Type::Byte
                    );
                }
            }
        }
    }
}

#[cfg(test)]
mod utf8_slice_tests {
    use super::*;
    #[test]
    fn utf8_slice_requires_exact_readonly_byte_internalcall() {
        let mut original = crate::memory_views::test_module(
            neoclr::metadata::MemoryViewKind::ReadOnlySpan,
            Type::Byte,
        );
        let mut f = neoclr::assemble(".module Probe\n.function Placeholder() -> Value\nldc.i4 0\nvalue.pack Int32\nret\n.end").unwrap().functions.remove(0);
        f.name = "neoCLR.Runtime.Utf8DecodeSlice".into();
        f.parameters = vec![Type::Named(original.types[0].name.clone())];
        f.body.clear();
        f.impl_flags = 0x1000;
        original.functions = vec![f];
        let selection =
            json!({"functions":[{"name":"neoCLR.Runtime.Utf8DecodeSlice","compiledIndex":0}]});
        assert_eq!(
            utf8_text(&mut original.clone(), &selection).unwrap()[0]["implementation"],
            "utf8-decode-slice-v1"
        );
        for change in 0..6 {
            let mut bad = original.clone();
            match change {
                0 => bad.functions[0].impl_flags = 0,
                1 => bad.functions[0].returns = Type::String,
                2 => bad.types[0].memory_view = Some(neoclr::metadata::MemoryViewKind::Span),
                3 => {
                    bad.types[0].memory_view =
                        Some(neoclr::metadata::MemoryViewKind::ReadOnlyMemory)
                }
                4 => bad.functions[0].parameters = vec![Type::ArrayRef(Box::new(Type::Byte))],
                _ => bad.functions[0].body = vec![Op::Branch(0)],
            }
            assert!(utf8_text(&mut bad, &selection).is_err());
        }
    }
}

#[cfg(test)]
mod terminal_tests {
    use super::*;
    #[test]
    fn terminal_bindings_require_exact_internal_contracts() {
        for (name, parameters) in [
            ("ConsoleTerminalOpen", vec![Type::Boolean]),
            ("ConsoleTerminalReadByte", vec![Type::Int32, Type::Int32]),
            ("ConsoleTerminalClose", vec![Type::Int32]),
        ] {
            let mut original = neoclr::assemble(
                ".module Probe\n.function Placeholder() -> Int32\nldc.i4 0\nret\n.end",
            )
            .unwrap();
            let f = &mut original.functions[0];
            f.name = format!("neoCLR.Runtime.{name}");
            f.parameters = parameters;
            f.body.clear();
            f.impl_flags = 0x1000;
            let selection = json!({"functions":[{"name":f.name,"compiledIndex":0}]});
            assert_eq!(
                console_read_byte(&mut original.clone(), &selection)
                    .unwrap()
                    .len(),
                1
            );
            for change in 0..6 {
                let mut invalid = original.clone();
                let f = &mut invalid.functions[0];
                match change {
                    0 => f.parameters.push(Type::Int32),
                    1 => f.returns = Type::Value,
                    2 => f.body.push(Op::Return),
                    3 => f.impl_flags = 0,
                    4 => f.instance = true,
                    _ => f.no_result = true,
                }
                assert!(
                    console_read_byte(&mut invalid, &selection).is_err(),
                    "{name} mutation {change}"
                );
            }
        }
    }
}

/// OS watcher transport; guest callbacks stay on the owner completion queue.
pub fn file_watch(input: &mut neoclr::Module, selection: &Value) -> Result<Vec<Value>, Error> {
    let mut bindings = vec![];
    for row in selection["functions"]
        .as_array()
        .ok_or("missing selection inventory")?
    {
        if row["name"] != "neoCLR.Runtime.FileWatch" {
            continue;
        }
        let name = "neoCLR.Runtime.FileWatch";
        let f = &mut input.functions[row["compiledIndex"]
            .as_u64()
            .ok_or("missing compiled index")? as usize];
        if f.name != name
            || f.owner.is_some()
            || f.instance
            || f.receiver_byref
            || f.receiver_readonly
            || f.parameters
                != vec![
                    Type::Int32,
                    Type::String,
                    Type::String,
                    Type::Int64,
                    Type::Int32,
                ]
            || f.returns != Type::Value
            || f.no_result
            || f.impl_flags != 0x1000
            || f.pinvoke.is_some()
            || !f.body.is_empty()
            || !f.locals.is_empty()
            || f.is_virtual
            || f.is_override
            || f.is_abstract
            || !f.generic_parameters.is_empty()
            || !f.generic_arguments.is_empty()
            || !f.generic_constraints.is_empty()
            || !f.interface_implementations.is_empty()
            || !f.out_parameters.is_empty()
            || !f.out_when_true.is_empty()
            || !f.readonly_parameters.is_empty()
        {
            return Err("native file watcher requires exact FileWatch(Int32, String, String, Int64, Int32) -> Value InternalCall contract".into());
        }
        f.impl_flags = 0;
        f.body = vec![
            Op::String(String::new()),
            Op::PackValue(Type::String),
            Op::Return,
        ];
        bindings.push(json!({"definition":row["definition"],"name":row["name"],"compiledIndex":row["compiledIndex"],
            "implementation":"file-watch-v1","symbol":"neoclr_file_watch_v1","semantics":"invocation-owned OS file notifications; bounded native queue"}));
    }
    Ok(bindings)
}
