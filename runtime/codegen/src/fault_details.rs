//! Private ABI v3 diagnostic capture. The caller owns storage; image data owns text.
use cranelift_codegen::ir::{self, InstBuilder, MemFlags, condcodes::IntCC, types};
use cranelift_frontend::FunctionBuilder;
use cranelift_module::{DataDescription, DataId, Linkage, Module};
use neoclr::metadata::Instruction as Op;
use std::collections::{HashMap, HashSet};
type Error = Box<dyn std::error::Error>;

#[derive(Clone, Default)]
pub struct Options {
    pub probe_stack_roots: bool,
    pub native_gc: bool,
    // Internal qualification path; no CLI option or implicit runtime enablement.
    pub experimental_live_gc_stores: bool,
    pub native_worker_safepoints: bool,
    pub native_host_bootstrap: bool,
    pub native_stack_budget: bool,
    pub windows_stack_experiment: bool,
    pub windows_heap_experiment: bool,
    pub windows_console_experiment: bool,
    pub windows_http_experiment: bool,
    pub user_faults: Vec<usize>,
    pub console_read_byte: Vec<usize>,
    pub console_terminal: Vec<(usize, usize)>,
    pub console_write_line: Vec<usize>,
    pub console_write_bytes: Vec<usize>,
    pub console_write_memory: Vec<usize>,
    pub console_flush: Vec<usize>,
    pub cryptography: HashMap<usize, i32>,
    pub tls: HashMap<usize, i32>,
    pub entry_host_io: bool,
    pub entry_task_drain: Vec<usize>,
    pub task_queue_register: Vec<usize>,
    pub task_queue_default: Vec<usize>,
    pub task_queue_current: Vec<usize>,
    pub task_queue_run: Option<usize>,
    pub task_queue_drain: Option<usize>,
    pub socket_listen: Vec<usize>,
    pub socket_local_port: Vec<usize>,
    pub socket_close: Vec<usize>,
    pub file_append_start: Vec<usize>,
    pub file_append_cancel: Vec<usize>,
    pub file_append_result: Vec<usize>,
    pub dns_lookup: Vec<usize>,
    pub dns_lookup_until: Vec<usize>,
    pub dns_cancel: Vec<usize>,
    pub dns_result: Vec<usize>,
    pub dns_addresses: Vec<usize>,
    pub socket_connect: Vec<usize>,
    pub socket_connect_addresses: Vec<usize>,
    pub socket_connect_addresses_until: Vec<usize>,
    pub socket_accept: Vec<usize>,
    pub socket_wait_read_closure: Vec<usize>,
    pub socket_connect_result: Vec<usize>,
    pub socket_cancel: Vec<usize>,
    pub socket_receive: Vec<usize>,
    pub socket_memory: HashSet<usize>,
    pub socket_send: Vec<usize>,
    pub scheduler_submit: Vec<usize>,
    pub task_schedule: Vec<usize>,
    pub scheduler_register: Vec<usize>,
    pub scheduler_activate: Vec<usize>,
    pub scheduler_cancel: Vec<usize>,
    pub scheduler_capture: Vec<usize>,
    pub scheduler_submit_to: Vec<usize>,
    pub timer_start: Vec<usize>,
    pub timer_try_start: Vec<usize>,
    pub stack_trace_capture: Vec<usize>,
    pub gc_collect: Vec<usize>,
    pub runtime_async_create: Vec<usize>,
    pub runtime_async_start: Vec<usize>,
    pub runtime_async_startmanaged: Vec<usize>,
    pub runtime_async_createowned: Vec<usize>,
    pub runtime_async_currentowner: Vec<usize>,

    pub runtime_async_completeunit: Vec<usize>,
    pub runtime_async_awaitunit: Vec<usize>,
    pub runtime_async_release: Vec<usize>,
    pub runtime_async_iscompleted: Vec<usize>,
    pub runtime_async_waitcompletion: Vec<usize>,
    pub timer_cancel: Vec<usize>,
    pub socket_deadline_after: Vec<usize>,
    pub socket_deadline_expired: Vec<usize>,
    pub socket_receive_until: Vec<usize>,
    pub socket_send_until: Vec<usize>,

    pub socket_transfer_result: Vec<usize>,
    pub parse_int32: Vec<usize>,
    pub parse_int64: Vec<usize>,
    pub primitive_parsers: HashMap<usize, String>,
    pub int32_to_string: Vec<usize>,
    pub string_compare_ordinal: Vec<usize>,
    pub input_file_open: Vec<usize>,
    pub input_file_read: Vec<usize>,
    pub input_file_seek: Vec<usize>,
    pub input_file_position: Vec<usize>,
    pub input_file_open_length: Vec<usize>,
    pub input_file_open_modified: Vec<usize>,
    pub input_file_close: Vec<usize>,
    pub storage_kind: Vec<usize>,
    pub storage_list: Vec<usize>,
    pub storage_names: Vec<usize>,
    pub file_input: Vec<usize>,
    pub file_watch: Vec<usize>,
    pub file_output: Vec<usize>,
    pub file_append: Vec<usize>,
    pub path_combine: Vec<usize>,
    pub path_file_name: Vec<usize>,
    pub string_contains_canonical: Vec<usize>,
    pub string_starts_with_canonical: Vec<usize>,
    pub string_ends_with_canonical: Vec<usize>,
    pub string_contains_ignore_case: Vec<usize>,
    pub string_starts_with_ignore_case: Vec<usize>,
    pub string_ends_with_ignore_case: Vec<usize>,
    pub string_contains_ordinal: Vec<usize>,
    pub string_starts_with_ordinal: Vec<usize>,
    pub string_ends_with_ordinal: Vec<usize>,
    pub try_write_floating: Vec<usize>,
    pub try_copy_utf8: Vec<usize>,
    pub string_join_parts: Vec<usize>,
    pub string_replace_ordinal: Vec<usize>,
    pub string_concat: Vec<usize>,
    pub string_replace_line_endings: Vec<usize>,
    pub string_grapheme_count: Vec<usize>,
    pub string_grapheme_at: Vec<usize>,
    pub string_graphemes: Vec<usize>,
    pub string_scalars: Vec<usize>,
    pub system_culture: Vec<usize>,
    pub environment_platform: Vec<usize>,
    pub child_process: Vec<usize>,
    pub environment_snapshot: Vec<usize>,
    pub time_zone_exists: Vec<usize>,
    pub clock_monotonic_ticks: Vec<usize>,
    pub clock_unix_ticks: Vec<usize>,
    pub time_zone_offset: Vec<usize>,
    pub time_zone_version: Vec<usize>,
    pub string_from_chars: Vec<usize>,
    pub string_upper: Vec<usize>,
    pub string_lower: Vec<usize>,
    pub string_compare_ignore_case: Vec<usize>,
    pub string_compare_canonical: Vec<usize>,
    pub string_hash_ordinal: Vec<usize>,
    pub string_hash_ignore_case: Vec<usize>,
    pub string_hash_canonical: Vec<usize>,
    pub string_intern: Vec<usize>,
    pub string_byte_count: Vec<usize>,
    pub utf8_decode: Vec<usize>,
    pub utf8_grapheme_count: Vec<usize>,
    pub utf8_decode_slice: Vec<usize>,
    pub utf8_encode: Vec<usize>,
    pub byte_view_get: Vec<usize>,
    pub byte_view_set: Vec<usize>,
    pub byte_view_utf8: Vec<usize>,
    pub byte_memory_create: Vec<usize>,
    pub byte_memory_length: Vec<usize>,
    pub byte_memory_slice: Vec<usize>,
    pub byte_memory_readonly: Vec<usize>,
    pub memory_view_bounds_fault: Vec<usize>,
    pub string_slice_graphemes: Vec<usize>,
    pub string_slice_utf8: Vec<usize>,
    pub char_is_single_grapheme: Vec<usize>,
    pub char_from_string: Vec<usize>,
    pub char_text: Vec<usize>,
    pub grouped_float_format: Vec<usize>,
    pub single_format: Vec<usize>,
    pub double_format: Vec<usize>,
    pub int64_to_string: Vec<usize>,
    pub uint64_to_string: Vec<usize>,
    pub native_integer_to64: Vec<usize>,
    pub reference_arena: bool,
    pub descriptor_queries: Vec<usize>,
    pub reflection_construction: Vec<usize>,
    pub boxed_property_receivers: HashSet<(usize, usize)>,
    pub reflection_array_sites: HashMap<(usize, usize), usize>,
    pub function_info_queries: HashMap<usize, Vec<(usize, usize)>>,
    pub object_type_queries: HashMap<usize, Vec<(usize, neoclr::metadata::Type)>>,
    pub object_function_queries: HashMap<usize, Vec<neoclr::metadata::Type>>,
    pub scalar_box_queries: HashMap<usize, (Option<usize>, bool)>,
    pub floating_boxes: Vec<(usize, bool)>,
    pub integral_boxes: Vec<(usize, bool, bool)>,
    pub boolean_boxes: HashMap<usize, usize>,
    pub int64_boxes: HashMap<usize, usize>,
    pub int32_boxes: HashMap<usize, usize>,
    pub boxed_int32_display: bool,
    pub boxed_int64_display: bool,
    pub boxed_boolean_display: bool,
    pub object_default_display: Vec<(usize, String)>,
    pub empty_record_boxes: HashMap<usize, usize>,
    pub object_base: Option<usize>,
    pub array_backing: Option<usize>,
    pub reference_array_backings: Vec<usize>,
    pub string_dispatch: HashMap<usize, usize>,
    pub primitive_receivers: Vec<usize>,
    pub string_virtual_calls: HashSet<(usize, usize)>,
    pub string_interfaces: Option<Vec<usize>>,
    pub boxed_interfaces: Vec<(usize, usize)>,
    pub object_value_kinds: HashMap<usize, String>,
    pub object_display: HashMap<usize, Vec<(usize, usize)>>,
    pub interface_dispatch: HashMap<usize, Vec<(usize, usize)>>,
    pub frame_names: HashMap<usize, String>,
    pub class_dispatch_thunks: HashSet<usize>,
}
impl Options {
    pub fn from_report(report: Option<&serde_json::Value>) -> Self {
        Self {
            class_dispatch_thunks: report
                .and_then(|r| r["classVirtualDispatch"].as_array())
                .into_iter()
                .flatten()
                .filter_map(|r| r["thunkCompiledIndex"].as_u64().map(|i| i as usize))
                .collect(),
            string_virtual_calls: report
                .and_then(|r| r["stringVirtualCallSites"].as_array())
                .into_iter()
                .flatten()
                .filter_map(|r| {
                    Some((
                        r["compiledIndex"].as_u64()? as usize,
                        r["instruction"].as_u64()? as usize,
                    ))
                })
                .collect(),
            primitive_receivers: report
                .and_then(|r| r["primitiveInstanceProjections"].as_array())
                .into_iter()
                .flatten()
                .filter_map(|r| r["compiledIndex"].as_u64().map(|i| i as usize))
                .collect(),
            probe_stack_roots: false,
            native_gc: false,
            experimental_live_gc_stores: false,
            native_worker_safepoints: false,
            native_host_bootstrap: false,
            native_stack_budget: false,
            windows_stack_experiment: false,
            windows_heap_experiment: false,
            windows_console_experiment: false,
            windows_http_experiment: false,
            string_dispatch: report
                .and_then(|r| r["stringInterfaceDispatch"].as_array())
                .into_iter()
                .flatten()
                .filter_map(|r| {
                    Some((
                        r["contractCompiledIndex"].as_u64()? as usize,
                        r["functionCompiledIndex"].as_u64()? as usize,
                    ))
                })
                .collect(),
            boxed_interfaces: report
                .and_then(|r| r["boxedInterfaceViews"].as_array())
                .into_iter()
                .flatten()
                .filter_map(|r| {
                    Some((
                        r["typeCompiledIndex"].as_u64()? as usize,
                        r["interfaceCompiledIndex"].as_u64()? as usize,
                    ))
                })
                .collect(),
            string_interfaces: report
                .and_then(|r| r["stringInterfaceViews"].as_array())
                .map(|rows| {
                    rows.iter()
                        .filter_map(|i| i.as_u64().map(|i| i as usize))
                        .collect()
                }),
            object_value_kinds: report
                .and_then(|r| r["objectDisplayDispatch"].as_array())
                .into_iter()
                .flatten()
                .filter(|r| matches!(r["kind"].as_str(), Some("Equals" | "GetHashCode")))
                .filter_map(|r| {
                    Some((
                        r["contractCompiledIndex"].as_u64()? as usize,
                        r["kind"].as_str()?.to_owned(),
                    ))
                })
                .collect(),
            object_display: report
                .and_then(|r| r["objectDisplayDispatch"].as_array())
                .into_iter()
                .flatten()
                .filter_map(|r| {
                    Some((
                        r["contractCompiledIndex"].as_u64()? as usize,
                        r["targets"]
                            .as_array()?
                            .iter()
                            .filter_map(|t| {
                                Some((
                                    t["typeCompiledIndex"].as_u64()? as usize,
                                    t["functionCompiledIndex"].as_u64()? as usize,
                                ))
                            })
                            .collect(),
                    ))
                })
                .collect(),
            interface_dispatch: report
                .and_then(|r| r["interfaceDispatch"].as_array())
                .into_iter()
                .flatten()
                .filter_map(|r| {
                    Some((
                        r["contractCompiledIndex"].as_u64()? as usize,
                        r["targets"]
                            .as_array()?
                            .iter()
                            .filter_map(|t| {
                                Some((
                                    t["typeCompiledIndex"].as_u64()? as usize,
                                    t["functionCompiledIndex"].as_u64()? as usize,
                                ))
                            })
                            .collect(),
                    ))
                })
                .collect(),
            object_default_display: report
                .and_then(|r| r["objectDefaultDisplay"].as_array())
                .into_iter()
                .flatten()
                .filter_map(|r| {
                    Some((
                        r["typeCompiledIndex"].as_u64()? as usize,
                        r["name"].as_str()?.to_owned(),
                    ))
                })
                .collect(),
            boxed_int32_display: report.is_some_and(|r| r["boxedInt32Display"] == true),
            boxed_int64_display: report.is_some_and(|r| r["boxedInt64Display"] == true),
            boxed_boolean_display: report.is_some_and(|r| r["boxedBooleanDisplay"] == true),
            descriptor_queries: report
                .and_then(|r| r["nativeBindings"].as_array())
                .into_iter()
                .flatten()
                .filter(|r| {
                    matches!(
                        r["implementation"].as_str(),
                        Some(
                            "type-name-closed-v1"
                                | "type-argument-count-closed-v1"
                                | "type-argument-closed-v1"
                                | "type-shape-closed-v1"
                                | "reflection-construction-retained-v1"
                                | "dynamic-function-closed-v1"
                                | "reflection-array-closed-v1"
                                | "reflection-property-retained-v1"
                                | "reflection-snapshot-retained-v1"
                                | "reflection-collection-retained-v1"
                        )
                    )
                })
                .filter_map(|r| r["compiledIndex"].as_u64().map(|i| i as usize))
                .collect(),
            boxed_property_receivers: report
                .and_then(|r| r["nativeBindings"].as_array())
                .into_iter()
                .flatten()
                .filter(|r| r["implementation"] == "reflection-property-retained-v1")
                .flat_map(|r| {
                    r["boxedReceivers"]
                        .as_array()
                        .into_iter()
                        .flatten()
                        .filter_map(move |pc| {
                            Some((r["compiledIndex"].as_u64()? as usize, pc.as_u64()? as usize))
                        })
                })
                .collect(),
            reflection_array_sites: report
                .and_then(|r| r["nativeBindings"].as_array())
                .into_iter()
                .flatten()
                .filter(|r| {
                    matches!(
                        r["implementation"].as_str(),
                        Some("reflection-array-closed-v1" | "reflection-property-retained-v1")
                    )
                })
                .flat_map(|r| {
                    r["instructionMap"]
                        .as_array()
                        .unwrap()
                        .iter()
                        .map(move |s| {
                            (
                                (
                                    r["compiledIndex"].as_u64().unwrap() as usize,
                                    s["instruction"].as_u64().unwrap() as usize,
                                ),
                                s["adapterInstruction"].as_u64().unwrap() as usize,
                            )
                        })
                })
                .collect(),
            reflection_construction: report
                .and_then(|r| r["nativeBindings"].as_array())
                .into_iter()
                .flatten()
                .filter(|r| {
                    r["implementation"] == "reflection-construction-retained-v1"
                        && r["name"] == "neoCLR.Runtime.ReflectionConstruct"
                })
                .filter_map(|r| r["compiledIndex"].as_u64().map(|i| i as usize))
                .collect(),
            object_function_queries: report
                .and_then(|r| r["nativeBindings"].as_array())
                .into_iter()
                .flatten()
                .filter(|r| r["implementation"] == "object-type-closed-v1")
                .map(|r| {
                    (
                        r["compiledIndex"].as_u64().unwrap() as usize,
                        r["functionTokens"]
                            .as_array()
                            .into_iter()
                            .flatten()
                            .map(|t| serde_json::from_value(t.clone()).unwrap())
                            .collect(),
                    )
                })
                .collect(),
            function_info_queries: report
                .and_then(|r| r["nativeBindings"].as_array())
                .into_iter()
                .flatten()
                .filter(|r| r["implementation"] == "function-info-closed-v1")
                .map(|r| {
                    (
                        r["compiledIndex"].as_u64().unwrap() as usize,
                        serde_json::from_value(r["targets"].clone()).unwrap(),
                    )
                })
                .collect(),
            object_type_queries: report
                .and_then(|r| r["nativeBindings"].as_array())
                .into_iter()
                .flatten()
                .filter(|r| r["implementation"] == "object-type-closed-v1")
                .map(|r| {
                    (
                        r["compiledIndex"].as_u64().unwrap() as usize,
                        r["targets"]
                            .as_array()
                            .unwrap()
                            .iter()
                            .map(|t| {
                                (
                                    t["typeCompiledIndex"].as_u64().unwrap() as usize,
                                    serde_json::from_value(t["token"].clone()).unwrap(),
                                )
                            })
                            .collect(),
                    )
                })
                .collect(),
            scalar_box_queries: report
                .and_then(|r| r["scalarBoxQueries"].as_array())
                .into_iter()
                .flatten()
                .filter_map(|r| {
                    Some((
                        r["helperCompiledIndex"].as_u64()? as usize,
                        (
                            r["typeCompiledIndex"].as_u64().map(|v| v as usize),
                            r["unbox"].as_bool()?,
                        ),
                    ))
                })
                .collect(),
            integral_boxes: report
                .and_then(|r| r["emptyRecordBoxes"].as_array())
                .into_iter()
                .flatten()
                .filter_map(|r| {
                    let (wide, signed) = match r["primitive"].as_str()? {
                        "SByte" | "Int16" => (false, true),
                        "Byte" | "UInt16" | "UInt32" => (false, false),
                        "IntPtr" => (true, true),
                        "UInt64" | "UIntPtr" => (true, false),
                        _ => return None,
                    };
                    Some((r["typeCompiledIndex"].as_u64()? as usize, wide, signed))
                })
                .collect(),
            floating_boxes: report
                .and_then(|r| r["emptyRecordBoxes"].as_array())
                .into_iter()
                .flatten()
                .filter_map(|r| {
                    let wide = match r["primitive"].as_str()? {
                        "Single" => false,
                        "Double" => true,
                        _ => return None,
                    };
                    Some((r["typeCompiledIndex"].as_u64()? as usize, wide))
                })
                .collect(),
            boolean_boxes: report
                .and_then(|r| r["booleanBoxes"].as_array())
                .into_iter()
                .flatten()
                .filter_map(|r| {
                    Some((
                        r["helperCompiledIndex"].as_u64()? as usize,
                        r["typeCompiledIndex"].as_u64()? as usize,
                    ))
                })
                .collect(),
            int64_boxes: report
                .and_then(|r| r["int64Boxes"].as_array())
                .into_iter()
                .flatten()
                .filter_map(|r| {
                    Some((
                        r["helperCompiledIndex"].as_u64()? as usize,
                        r["typeCompiledIndex"].as_u64()? as usize,
                    ))
                })
                .collect(),
            int32_boxes: report
                .and_then(|r| r["int32Boxes"].as_array())
                .into_iter()
                .flatten()
                .filter_map(|r| {
                    Some((
                        r["helperCompiledIndex"].as_u64()? as usize,
                        r["typeCompiledIndex"].as_u64()? as usize,
                    ))
                })
                .collect(),
            empty_record_boxes: report
                .and_then(|r| r["emptyRecordBoxes"].as_array())
                .into_iter()
                .flatten()
                .filter_map(|r| {
                    Some((
                        r["helperCompiledIndex"].as_u64()? as usize,
                        r["typeCompiledIndex"].as_u64()? as usize,
                    ))
                })
                .collect(),
            reference_arena: report.is_some_and(|r| r["referenceArena"] == true),
            reference_array_backings: report
                .and_then(|r| r["referenceArrayBackingProjections"].as_array())
                .into_iter()
                .flatten()
                .filter_map(|r| r["compiledIndex"].as_u64().map(|i| i as usize))
                .collect(),
            array_backing: report
                .and_then(|r| r["arrayBackingProjection"]["compiledIndex"].as_u64())
                .map(|i| i as usize),
            object_base: report
                .and_then(|r| r["objectBaseProjection"]["compiledIndex"].as_u64())
                .map(|i| i as usize),
            frame_names: report
                .and_then(|r| r["functions"].as_array())
                .into_iter()
                .flatten()
                .filter_map(|r| {
                    Some((
                        r["compiledIndex"].as_u64()? as usize,
                        r["name"].as_str()?.to_owned(),
                    ))
                })
                .collect(),
            file_append_start: report
                .and_then(|r| r["nativeBindings"].as_array())
                .into_iter()
                .flatten()
                .filter(|r| r["implementation"] == "file-append-start-v1")
                .filter_map(|r| r["compiledIndex"].as_u64().map(|i| i as usize))
                .collect(),
            file_append_cancel: report
                .and_then(|r| r["nativeBindings"].as_array())
                .into_iter()
                .flatten()
                .filter(|r| r["implementation"] == "file-append-cancel-v1")
                .filter_map(|r| r["compiledIndex"].as_u64().map(|i| i as usize))
                .collect(),
            file_append_result: report
                .and_then(|r| r["nativeBindings"].as_array())
                .into_iter()
                .flatten()
                .filter(|r| r["implementation"] == "file-append-result-v1")
                .filter_map(|r| r["compiledIndex"].as_u64().map(|i| i as usize))
                .collect(),
            dns_lookup: report
                .and_then(|r| r["nativeBindings"].as_array())
                .into_iter()
                .flatten()
                .filter(|r| r["implementation"] == "dns-lookup-v1")
                .filter_map(|r| r["compiledIndex"].as_u64().map(|i| i as usize))
                .collect(),
            dns_lookup_until: report
                .and_then(|r| r["nativeBindings"].as_array())
                .into_iter()
                .flatten()
                .filter(|r| r["implementation"] == "dns-lookup-until-v1")
                .filter_map(|r| r["compiledIndex"].as_u64().map(|i| i as usize))
                .collect(),
            dns_cancel: report
                .and_then(|r| r["nativeBindings"].as_array())
                .into_iter()
                .flatten()
                .filter(|r| r["implementation"] == "dns-cancel-v1")
                .filter_map(|r| r["compiledIndex"].as_u64().map(|i| i as usize))
                .collect(),
            dns_result: report
                .and_then(|r| r["nativeBindings"].as_array())
                .into_iter()
                .flatten()
                .filter(|r| r["implementation"] == "dns-result-v1")
                .filter_map(|r| r["compiledIndex"].as_u64().map(|i| i as usize))
                .collect(),
            input_file_open: report
                .and_then(|r| r["nativeBindings"].as_array())
                .into_iter()
                .flatten()
                .filter(|r| r["implementation"] == "input-file-open-v1")
                .filter_map(|r| r["compiledIndex"].as_u64().map(|i| i as usize))
                .collect(),
            input_file_read: report
                .and_then(|r| r["nativeBindings"].as_array())
                .into_iter()
                .flatten()
                .filter(|r| r["implementation"] == "input-file-read-v1")
                .filter_map(|r| r["compiledIndex"].as_u64().map(|i| i as usize))
                .collect(),
            input_file_seek: report
                .and_then(|r| r["nativeBindings"].as_array())
                .into_iter()
                .flatten()
                .filter(|r| r["implementation"] == "input-file-seek-v1")
                .filter_map(|r| r["compiledIndex"].as_u64().map(|i| i as usize))
                .collect(),
            input_file_position: report
                .and_then(|r| r["nativeBindings"].as_array())
                .into_iter()
                .flatten()
                .filter(|r| r["implementation"] == "input-file-position-v1")
                .filter_map(|r| r["compiledIndex"].as_u64().map(|i| i as usize))
                .collect(),
            input_file_open_length: report
                .and_then(|r| r["nativeBindings"].as_array())
                .into_iter()
                .flatten()
                .filter(|r| r["implementation"] == "input-file-open-length-v1")
                .filter_map(|r| r["compiledIndex"].as_u64().map(|i| i as usize))
                .collect(),
            input_file_open_modified: report
                .and_then(|r| r["nativeBindings"].as_array())
                .into_iter()
                .flatten()
                .filter(|r| r["implementation"] == "input-file-open-modified-v1")
                .filter_map(|r| r["compiledIndex"].as_u64().map(|i| i as usize))
                .collect(),
            input_file_close: report
                .and_then(|r| r["nativeBindings"].as_array())
                .into_iter()
                .flatten()
                .filter(|r| r["implementation"] == "input-file-close-v1")
                .filter_map(|r| r["compiledIndex"].as_u64().map(|i| i as usize))
                .collect(),
            storage_kind: report
                .and_then(|r| r["nativeBindings"].as_array())
                .into_iter()
                .flatten()
                .filter(|r| r["implementation"] == "storage-kind-v1")
                .filter_map(|r| r["compiledIndex"].as_u64().map(|i| i as usize))
                .collect(),
            storage_list: report
                .and_then(|r| r["nativeBindings"].as_array())
                .into_iter()
                .flatten()
                .filter(|r| r["implementation"] == "storage-list-v1")
                .filter_map(|r| r["compiledIndex"].as_u64().map(|i| i as usize))
                .collect(),
            storage_names: report
                .and_then(|r| r["nativeBindings"].as_array())
                .into_iter()
                .flatten()
                .filter(|r| r["implementation"] == "storage-names-v1")
                .filter_map(|r| r["compiledIndex"].as_u64().map(|i| i as usize))
                .collect(),
            dns_addresses: report
                .and_then(|r| r["nativeBindings"].as_array())
                .into_iter()
                .flatten()
                .filter(|r| r["implementation"] == "dns-addresses-v1")
                .filter_map(|r| r["compiledIndex"].as_u64().map(|i| i as usize))
                .collect(),
            socket_connect: report
                .and_then(|r| r["nativeBindings"].as_array())
                .into_iter()
                .flatten()
                .filter(|r| r["implementation"] == "socket-connect-v1")
                .filter_map(|r| r["compiledIndex"].as_u64().map(|i| i as usize))
                .collect(),
            socket_connect_addresses: report
                .and_then(|r| r["nativeBindings"].as_array())
                .into_iter()
                .flatten()
                .filter(|r| r["implementation"] == "socket-connect-addresses-v1")
                .filter_map(|r| r["compiledIndex"].as_u64().map(|i| i as usize))
                .collect(),
            socket_connect_addresses_until: report
                .and_then(|r| r["nativeBindings"].as_array())
                .into_iter()
                .flatten()
                .filter(|r| r["implementation"] == "socket-connect-addresses-until-v1")
                .filter_map(|r| r["compiledIndex"].as_u64().map(|i| i as usize))
                .collect(),
            socket_wait_read_closure: report
                .and_then(|r| r["nativeBindings"].as_array())
                .into_iter()
                .flatten()
                .filter(|r| r["implementation"] == "socket-wait-read-closure-v1")
                .filter_map(|r| r["compiledIndex"].as_u64().map(|i| i as usize))
                .collect(),
            socket_accept: report
                .and_then(|r| r["nativeBindings"].as_array())
                .into_iter()
                .flatten()
                .filter(|r| r["implementation"] == "socket-accept-v1")
                .filter_map(|r| r["compiledIndex"].as_u64().map(|i| i as usize))
                .collect(),
            socket_connect_result: report
                .and_then(|r| r["nativeBindings"].as_array())
                .into_iter()
                .flatten()
                .filter(|r| r["implementation"] == "socket-connect-result-v1")
                .filter_map(|r| r["compiledIndex"].as_u64().map(|i| i as usize))
                .collect(),
            socket_cancel: report
                .and_then(|r| r["nativeBindings"].as_array())
                .into_iter()
                .flatten()
                .filter(|r| r["implementation"] == "socket-cancel-v1")
                .filter_map(|r| r["compiledIndex"].as_u64().map(|i| i as usize))
                .collect(),
            scheduler_register: report
                .and_then(|r| r["nativeBindings"].as_array())
                .into_iter()
                .flatten()
                .filter(|r| r["implementation"] == "scheduler-register-v1")
                .filter_map(|r| r["compiledIndex"].as_u64().map(|i| i as usize))
                .collect(),
            scheduler_activate: report
                .and_then(|r| r["nativeBindings"].as_array())
                .into_iter()
                .flatten()
                .filter(|r| r["implementation"] == "scheduler-activate-v1")
                .filter_map(|r| r["compiledIndex"].as_u64().map(|i| i as usize))
                .collect(),
            scheduler_cancel: report
                .and_then(|r| r["nativeBindings"].as_array())
                .into_iter()
                .flatten()
                .filter(|r| r["implementation"] == "scheduler-cancel-v1")
                .filter_map(|r| r["compiledIndex"].as_u64().map(|i| i as usize))
                .collect(),
            scheduler_capture: report
                .and_then(|r| r["nativeBindings"].as_array())
                .into_iter()
                .flatten()
                .filter(|r| r["implementation"] == "scheduler-capture-v1")
                .filter_map(|r| r["compiledIndex"].as_u64().map(|i| i as usize))
                .collect(),
            scheduler_submit_to: report
                .and_then(|r| r["nativeBindings"].as_array())
                .into_iter()
                .flatten()
                .filter(|r| r["implementation"] == "scheduler-submit-to-v1")
                .filter_map(|r| r["compiledIndex"].as_u64().map(|i| i as usize))
                .collect(),
            task_schedule: report
                .and_then(|r| r["nativeBindings"].as_array())
                .into_iter()
                .flatten()
                .filter(|r| r["implementation"] == "task-schedule-v1")
                .filter_map(|r| r["compiledIndex"].as_u64().map(|i| i as usize))
                .collect(),
            scheduler_submit: report
                .and_then(|r| r["nativeBindings"].as_array())
                .into_iter()
                .flatten()
                .filter(|r| r["implementation"] == "scheduler-submit-v1")
                .filter_map(|r| r["compiledIndex"].as_u64().map(|i| i as usize))
                .collect(),
            stack_trace_capture: report
                .and_then(|r| r["nativeBindings"].as_array())
                .into_iter()
                .flatten()
                .filter(|r| r["implementation"] == "stack-trace-capture-v1")
                .filter_map(|r| r["compiledIndex"].as_u64().map(|i| i as usize))
                .collect(),
            gc_collect: report
                .and_then(|r| r["nativeBindings"].as_array())
                .into_iter()
                .flatten()
                .filter(|b| b["implementation"] == "gc-collect-v1")
                .filter_map(|b| b["compiledIndex"].as_u64().map(|v| v as usize))
                .collect(),
            runtime_async_create: report
                .and_then(|r| r["nativeBindings"].as_array())
                .into_iter()
                .flatten()
                .filter(|b| b["implementation"] == "runtime-async-create-v1")
                .filter_map(|b| b["compiledIndex"].as_u64().map(|v| v as usize))
                .collect(),
            runtime_async_startmanaged: report
                .and_then(|r| r["nativeBindings"].as_array())
                .into_iter()
                .flatten()
                .filter(|b| b["implementation"] == "runtime-async-startmanaged-v1")
                .filter_map(|b| b["compiledIndex"].as_u64().map(|v| v as usize))
                .collect(),
            runtime_async_createowned: report
                .and_then(|r| r["nativeBindings"].as_array())
                .into_iter()
                .flatten()
                .filter(|b| b["implementation"] == "runtime-async-createowned-v1")
                .filter_map(|b| b["compiledIndex"].as_u64().map(|v| v as usize))
                .collect(),
            runtime_async_currentowner: report
                .and_then(|r| r["nativeBindings"].as_array())
                .into_iter()
                .flatten()
                .filter(|b| b["implementation"] == "runtime-async-currentowner-v1")
                .filter_map(|b| b["compiledIndex"].as_u64().map(|v| v as usize))
                .collect(),
            runtime_async_start: report
                .and_then(|r| r["nativeBindings"].as_array())
                .into_iter()
                .flatten()
                .filter(|b| b["implementation"] == "runtime-async-start-v1")
                .filter_map(|b| b["compiledIndex"].as_u64().map(|v| v as usize))
                .collect(),
            runtime_async_completeunit: report
                .and_then(|r| r["nativeBindings"].as_array())
                .into_iter()
                .flatten()
                .filter(|b| b["implementation"] == "runtime-async-completeunit-v1")
                .filter_map(|b| b["compiledIndex"].as_u64().map(|v| v as usize))
                .collect(),
            runtime_async_awaitunit: report
                .and_then(|r| r["nativeBindings"].as_array())
                .into_iter()
                .flatten()
                .filter(|b| b["implementation"] == "runtime-async-awaitunit-v1")
                .filter_map(|b| b["compiledIndex"].as_u64().map(|v| v as usize))
                .collect(),
            runtime_async_release: report
                .and_then(|r| r["nativeBindings"].as_array())
                .into_iter()
                .flatten()
                .filter(|b| b["implementation"] == "runtime-async-release-v1")
                .filter_map(|b| b["compiledIndex"].as_u64().map(|v| v as usize))
                .collect(),
            runtime_async_iscompleted: report
                .and_then(|r| r["nativeBindings"].as_array())
                .into_iter()
                .flatten()
                .filter(|b| b["implementation"] == "runtime-async-iscompleted-v1")
                .filter_map(|b| b["compiledIndex"].as_u64().map(|v| v as usize))
                .collect(),
            runtime_async_waitcompletion: report
                .and_then(|r| r["nativeBindings"].as_array())
                .into_iter()
                .flatten()
                .filter(|b| b["implementation"] == "runtime-async-waitcompletion-v1")
                .filter_map(|b| b["compiledIndex"].as_u64().map(|v| v as usize))
                .collect(),
            timer_start: report
                .and_then(|r| r["nativeBindings"].as_array())
                .into_iter()
                .flatten()
                .filter(|r| r["implementation"] == "timer-start-v1")
                .filter_map(|r| r["compiledIndex"].as_u64().map(|i| i as usize))
                .collect(),
            timer_try_start: report
                .and_then(|r| r["nativeBindings"].as_array())
                .into_iter()
                .flatten()
                .filter(|r| r["implementation"] == "timer-try-start-v1")
                .filter_map(|r| r["compiledIndex"].as_u64().map(|i| i as usize))
                .collect(),
            timer_cancel: report
                .and_then(|r| r["nativeBindings"].as_array())
                .into_iter()
                .flatten()
                .filter(|r| r["implementation"] == "timer-cancel-v1")
                .filter_map(|r| r["compiledIndex"].as_u64().map(|i| i as usize))
                .collect(),
            socket_deadline_after: report
                .and_then(|r| r["nativeBindings"].as_array())
                .into_iter()
                .flatten()
                .filter(|r| r["implementation"] == "socket-deadline-after-v1")
                .filter_map(|r| r["compiledIndex"].as_u64().map(|i| i as usize))
                .collect(),
            socket_deadline_expired: report
                .and_then(|r| r["nativeBindings"].as_array())
                .into_iter()
                .flatten()
                .filter(|r| r["implementation"] == "socket-deadline-expired-v1")
                .filter_map(|r| r["compiledIndex"].as_u64().map(|i| i as usize))
                .collect(),
            socket_receive_until: report
                .and_then(|r| r["nativeBindings"].as_array())
                .into_iter()
                .flatten()
                .filter(|r| {
                    matches!(
                        r["implementation"].as_str(),
                        Some("socket-receive-until-v1" | "socket-receive-until-memory-v1")
                    )
                })
                .filter_map(|r| r["compiledIndex"].as_u64().map(|i| i as usize))
                .collect(),
            socket_send_until: report
                .and_then(|r| r["nativeBindings"].as_array())
                .into_iter()
                .flatten()
                .filter(|r| {
                    matches!(
                        r["implementation"].as_str(),
                        Some("socket-send-until-v1" | "socket-send-until-memory-v1")
                    )
                })
                .filter_map(|r| r["compiledIndex"].as_u64().map(|i| i as usize))
                .collect(),
            socket_memory: report
                .and_then(|r| r["nativeBindings"].as_array())
                .into_iter()
                .flatten()
                .filter(|r| {
                    matches!(
                        r["implementation"].as_str(),
                        Some(
                            "socket-receive-memory-v1"
                                | "socket-send-memory-v1"
                                | "socket-receive-until-memory-v1"
                                | "socket-send-until-memory-v1"
                        )
                    )
                })
                .filter_map(|r| r["compiledIndex"].as_u64().map(|i| i as usize))
                .collect(),
            socket_receive: report
                .and_then(|r| r["nativeBindings"].as_array())
                .into_iter()
                .flatten()
                .filter(|r| {
                    matches!(
                        r["implementation"].as_str(),
                        Some("socket-receive-v1" | "socket-receive-memory-v1")
                    )
                })
                .filter_map(|r| r["compiledIndex"].as_u64().map(|i| i as usize))
                .collect(),
            socket_transfer_result: report
                .and_then(|r| r["nativeBindings"].as_array())
                .into_iter()
                .flatten()
                .filter(|r| r["implementation"] == "socket-transfer-result-v1")
                .filter_map(|r| r["compiledIndex"].as_u64().map(|i| i as usize))
                .collect(),
            socket_send: report
                .and_then(|r| r["nativeBindings"].as_array())
                .into_iter()
                .flatten()
                .filter(|r| {
                    matches!(
                        r["implementation"].as_str(),
                        Some("socket-send-v1" | "socket-send-memory-v1")
                    )
                })
                .filter_map(|r| r["compiledIndex"].as_u64().map(|i| i as usize))
                .collect(),
            entry_host_io: report
                .and_then(|r| r["nativeBindings"].as_array())
                .is_some_and(|rows| {
                    rows.iter().any(|r| {
                        r["implementation"] == "entry-task-drain-v1" && r["requiresHostIo"] == true
                    })
                }),
            entry_task_drain: report
                .and_then(|r| r["nativeBindings"].as_array())
                .into_iter()
                .flatten()
                .filter(|r| r["implementation"] == "entry-task-drain-v1")
                .filter_map(|r| r["compiledIndex"].as_u64().map(|i| i as usize))
                .collect(),
            task_queue_register: report
                .and_then(|r| r["nativeBindings"].as_array())
                .into_iter()
                .flatten()
                .filter(|r| r["implementation"] == "task-queue-register-v1")
                .filter_map(|r| r["compiledIndex"].as_u64().map(|i| i as usize))
                .collect(),
            task_queue_default: report
                .and_then(|r| r["nativeBindings"].as_array())
                .into_iter()
                .flatten()
                .filter(|r| r["implementation"] == "task-queue-default-v1")
                .filter_map(|r| r["compiledIndex"].as_u64().map(|i| i as usize))
                .collect(),
            task_queue_current: report
                .and_then(|r| r["nativeBindings"].as_array())
                .into_iter()
                .flatten()
                .filter(|r| r["implementation"] == "task-queue-current-v1")
                .filter_map(|r| r["compiledIndex"].as_u64().map(|i| i as usize))
                .collect(),
            task_queue_run: report
                .and_then(|r| r["taskQueueFrames"]["Run"].as_u64())
                .map(|i| i as usize),
            task_queue_drain: report
                .and_then(|r| r["taskQueueFrames"]["Drain"].as_u64())
                .map(|i| i as usize),
            socket_listen: report
                .and_then(|r| r["nativeBindings"].as_array())
                .into_iter()
                .flatten()
                .filter(|r| r["implementation"] == "socket-listen-v1")
                .filter_map(|r| r["compiledIndex"].as_u64().map(|i| i as usize))
                .collect(),
            socket_local_port: report
                .and_then(|r| r["nativeBindings"].as_array())
                .into_iter()
                .flatten()
                .filter(|r| r["implementation"] == "socket-local-port-v1")
                .filter_map(|r| r["compiledIndex"].as_u64().map(|i| i as usize))
                .collect(),
            socket_close: report
                .and_then(|r| r["nativeBindings"].as_array())
                .into_iter()
                .flatten()
                .filter(|r| r["implementation"] == "socket-close-v1")
                .filter_map(|r| r["compiledIndex"].as_u64().map(|i| i as usize))
                .collect(),
            console_write_line: report
                .and_then(|r| r["nativeBindings"].as_array())
                .into_iter()
                .flatten()
                .filter(|r| r["implementation"] == "console-write-line-v1")
                .filter_map(|r| r["compiledIndex"].as_u64().map(|i| i as usize))
                .collect(),
            console_write_bytes: report
                .and_then(|r| r["nativeBindings"].as_array())
                .into_iter()
                .flatten()
                .filter(|r| {
                    matches!(
                        r["implementation"].as_str(),
                        Some("console-write-bytes-v1" | "console-write-memory-v1")
                    )
                })
                .filter_map(|r| r["compiledIndex"].as_u64().map(|i| i as usize))
                .collect(),
            console_write_memory: report
                .and_then(|r| r["nativeBindings"].as_array())
                .into_iter()
                .flatten()
                .filter(|r| r["implementation"] == "console-write-memory-v1")
                .filter_map(|r| r["compiledIndex"].as_u64().map(|i| i as usize))
                .collect(),
            cryptography: report
                .and_then(|r| r["nativeBindings"].as_array())
                .into_iter()
                .flatten()
                .filter(|r| r["implementation"] == "cryptography-v1")
                .filter_map(|r| {
                    Some((
                        r["compiledIndex"].as_u64()? as usize,
                        r["operation"].as_i64()? as i32,
                    ))
                })
                .collect(),
            tls: report
                .and_then(|r| r["nativeBindings"].as_array())
                .into_iter()
                .flatten()
                .filter(|r| r["implementation"] == "tls-v1")
                .filter_map(|r| {
                    Some((
                        r["compiledIndex"].as_u64()? as usize,
                        r["operation"].as_i64()? as i32,
                    ))
                })
                .collect(),
            console_flush: report
                .and_then(|r| r["nativeBindings"].as_array())
                .into_iter()
                .flatten()
                .filter(|r| r["implementation"] == "console-flush-v1")
                .filter_map(|r| r["compiledIndex"].as_u64().map(|i| i as usize))
                .collect(),
            utf8_grapheme_count: report
                .and_then(|r| r["nativeBindings"].as_array())
                .into_iter()
                .flatten()
                .filter(|r| r["implementation"] == "utf8-grapheme-count-v1")
                .filter_map(|r| r["compiledIndex"].as_u64().map(|i| i as usize))
                .collect(),
            utf8_decode_slice: report
                .and_then(|r| r["nativeBindings"].as_array())
                .into_iter()
                .flatten()
                .filter(|r| r["implementation"] == "utf8-decode-slice-v1")
                .filter_map(|r| r["compiledIndex"].as_u64().map(|i| i as usize))
                .collect(),
            utf8_decode: report
                .and_then(|r| r["nativeBindings"].as_array())
                .into_iter()
                .flatten()
                .filter(|r| r["implementation"] == "utf8-decode-v1")
                .filter_map(|r| r["compiledIndex"].as_u64().map(|i| i as usize))
                .collect(),
            byte_view_set: report
                .and_then(|r| r["nativeBindings"].as_array())
                .into_iter()
                .flatten()
                .filter(|r| r["implementation"] == "byte-view-set-v1")
                .filter_map(|r| r["compiledIndex"].as_u64().map(|i| i as usize))
                .collect(),
            byte_view_get: report
                .and_then(|r| r["nativeBindings"].as_array())
                .into_iter()
                .flatten()
                .filter(|r| r["implementation"] == "byte-view-get-v1")
                .filter_map(|r| r["compiledIndex"].as_u64().map(|i| i as usize))
                .collect(),
            byte_view_utf8: report
                .and_then(|r| r["nativeBindings"].as_array())
                .into_iter()
                .flatten()
                .filter(|r| r["implementation"] == "byte-view-utf8-v1")
                .filter_map(|r| r["compiledIndex"].as_u64().map(|i| i as usize))
                .collect(),
            byte_memory_create: report
                .and_then(|r| r["nativeBindings"].as_array())
                .into_iter()
                .flatten()
                .filter(|r| r["implementation"] == "byte-memory-create-v1")
                .filter_map(|r| r["compiledIndex"].as_u64().map(|i| i as usize))
                .collect(),
            byte_memory_slice: report
                .and_then(|r| r["nativeBindings"].as_array())
                .into_iter()
                .flatten()
                .filter(|r| r["implementation"] == "byte-memory-slice-v1")
                .filter_map(|r| r["compiledIndex"].as_u64().map(|i| i as usize))
                .collect(),
            memory_view_bounds_fault: report
                .and_then(|r| r["nativeBindings"].as_array())
                .into_iter()
                .flatten()
                .filter(|r| r["implementation"] == "memory-view-bounds-fault-v1")
                .filter_map(|r| r["compiledIndex"].as_u64().map(|i| i as usize))
                .collect(),
            byte_memory_readonly: report
                .and_then(|r| r["nativeBindings"].as_array())
                .into_iter()
                .flatten()
                .filter(|r| r["implementation"] == "byte-memory-readonly-v1")
                .filter_map(|r| r["compiledIndex"].as_u64().map(|i| i as usize))
                .collect(),
            byte_memory_length: report
                .and_then(|r| r["nativeBindings"].as_array())
                .into_iter()
                .flatten()
                .filter(|r| r["implementation"] == "byte-memory-length-v1")
                .filter_map(|r| r["compiledIndex"].as_u64().map(|i| i as usize))
                .collect(),
            utf8_encode: report
                .and_then(|r| r["nativeBindings"].as_array())
                .into_iter()
                .flatten()
                .filter(|r| r["implementation"] == "utf8-encode-v1")
                .filter_map(|r| r["compiledIndex"].as_u64().map(|i| i as usize))
                .collect(),
            file_output: report
                .and_then(|r| r["nativeBindings"].as_array())
                .into_iter()
                .flatten()
                .filter(|r| r["implementation"] == "file-write-utf8-v1")
                .filter_map(|r| r["compiledIndex"].as_u64().map(|i| i as usize))
                .collect(),
            file_append: report
                .and_then(|r| r["nativeBindings"].as_array())
                .into_iter()
                .flatten()
                .filter(|r| r["implementation"] == "file-append-utf8-v1")
                .filter_map(|r| r["compiledIndex"].as_u64().map(|i| i as usize))
                .collect(),
            file_input: report
                .and_then(|r| r["nativeBindings"].as_array())
                .into_iter()
                .flatten()
                .filter(|r| r["implementation"] == "file-read-utf8-v1")
                .filter_map(|r| r["compiledIndex"].as_u64().map(|i| i as usize))
                .collect(),
            file_watch: report
                .and_then(|r| r["nativeBindings"].as_array())
                .into_iter()
                .flatten()
                .filter(|r| r["implementation"] == "file-watch-v1")
                .filter_map(|r| r["compiledIndex"].as_u64().map(|i| i as usize))
                .collect(),
            path_combine: report
                .and_then(|r| r["nativeBindings"].as_array())
                .into_iter()
                .flatten()
                .filter(|r| {
                    matches!(
                        r["implementation"].as_str(),
                        Some("path-combine-unix-v1" | "path-combine-windows-v1")
                    )
                })
                .filter_map(|r| r["compiledIndex"].as_u64().map(|i| i as usize))
                .collect(),
            path_file_name: report
                .and_then(|r| r["nativeBindings"].as_array())
                .into_iter()
                .flatten()
                .filter(|r| {
                    matches!(
                        r["implementation"].as_str(),
                        Some("path-file-name-unix-v1" | "path-file-name-windows-v1")
                    )
                })
                .filter_map(|r| r["compiledIndex"].as_u64().map(|i| i as usize))
                .collect(),
            string_compare_ordinal: report
                .and_then(|r| r["nativeBindings"].as_array())
                .into_iter()
                .flatten()
                .filter(|r| r["implementation"] == "string-compare-ordinal-v1")
                .filter_map(|r| r["compiledIndex"].as_u64().map(|i| i as usize))
                .collect(),
            char_is_single_grapheme: report
                .and_then(|r| r["nativeBindings"].as_array())
                .into_iter()
                .flatten()
                .filter(|r| r["implementation"] == "char-is-single-grapheme-v1")
                .filter_map(|r| r["compiledIndex"].as_u64().map(|i| i as usize))
                .collect(),
            string_contains_canonical: report
                .and_then(|r| r["nativeBindings"].as_array())
                .into_iter()
                .flatten()
                .filter(|r| r["implementation"] == "string-contains-canonical-v1")
                .filter_map(|r| r["compiledIndex"].as_u64().map(|i| i as usize))
                .collect(),
            string_starts_with_canonical: report
                .and_then(|r| r["nativeBindings"].as_array())
                .into_iter()
                .flatten()
                .filter(|r| r["implementation"] == "string-starts-with-canonical-v1")
                .filter_map(|r| r["compiledIndex"].as_u64().map(|i| i as usize))
                .collect(),
            string_ends_with_canonical: report
                .and_then(|r| r["nativeBindings"].as_array())
                .into_iter()
                .flatten()
                .filter(|r| r["implementation"] == "string-ends-with-canonical-v1")
                .filter_map(|r| r["compiledIndex"].as_u64().map(|i| i as usize))
                .collect(),
            string_contains_ignore_case: report
                .and_then(|r| r["nativeBindings"].as_array())
                .into_iter()
                .flatten()
                .filter(|r| r["implementation"] == "string-contains-ignore-case-v1")
                .filter_map(|r| r["compiledIndex"].as_u64().map(|i| i as usize))
                .collect(),
            string_starts_with_ignore_case: report
                .and_then(|r| r["nativeBindings"].as_array())
                .into_iter()
                .flatten()
                .filter(|r| r["implementation"] == "string-starts-with-ignore-case-v1")
                .filter_map(|r| r["compiledIndex"].as_u64().map(|i| i as usize))
                .collect(),
            string_ends_with_ignore_case: report
                .and_then(|r| r["nativeBindings"].as_array())
                .into_iter()
                .flatten()
                .filter(|r| r["implementation"] == "string-ends-with-ignore-case-v1")
                .filter_map(|r| r["compiledIndex"].as_u64().map(|i| i as usize))
                .collect(),
            string_contains_ordinal: report
                .and_then(|r| r["nativeBindings"].as_array())
                .into_iter()
                .flatten()
                .filter(|r| r["implementation"] == "string-contains-ordinal-v1")
                .filter_map(|r| r["compiledIndex"].as_u64().map(|i| i as usize))
                .collect(),
            string_starts_with_ordinal: report
                .and_then(|r| r["nativeBindings"].as_array())
                .into_iter()
                .flatten()
                .filter(|r| r["implementation"] == "string-starts-with-ordinal-v1")
                .filter_map(|r| r["compiledIndex"].as_u64().map(|i| i as usize))
                .collect(),
            string_ends_with_ordinal: report
                .and_then(|r| r["nativeBindings"].as_array())
                .into_iter()
                .flatten()
                .filter(|r| r["implementation"] == "string-ends-with-ordinal-v1")
                .filter_map(|r| r["compiledIndex"].as_u64().map(|i| i as usize))
                .collect(),
            try_write_floating: report
                .and_then(|r| r["nativeBindings"].as_array())
                .into_iter()
                .flatten()
                .filter(|r| r["implementation"] == "try-write-floating-v1")
                .filter_map(|r| r["compiledIndex"].as_u64().map(|i| i as usize))
                .collect(),
            try_copy_utf8: report
                .and_then(|r| r["nativeBindings"].as_array())
                .into_iter()
                .flatten()
                .filter(|r| r["implementation"] == "try-copy-utf8-v1")
                .filter_map(|r| r["compiledIndex"].as_u64().map(|i| i as usize))
                .collect(),
            string_join_parts: report
                .and_then(|r| r["nativeBindings"].as_array())
                .into_iter()
                .flatten()
                .filter(|r| r["implementation"] == "string-join-parts-v1")
                .filter_map(|r| r["compiledIndex"].as_u64().map(|i| i as usize))
                .collect(),
            string_replace_ordinal: report
                .and_then(|r| r["nativeBindings"].as_array())
                .into_iter()
                .flatten()
                .filter(|r| r["implementation"] == "string-replace-ordinal-v1")
                .filter_map(|r| r["compiledIndex"].as_u64().map(|i| i as usize))
                .collect(),
            string_replace_line_endings: report
                .and_then(|r| r["nativeBindings"].as_array())
                .into_iter()
                .flatten()
                .filter(|r| r["implementation"] == "string-replace-line-endings-v1")
                .filter_map(|r| r["compiledIndex"].as_u64().map(|i| i as usize))
                .collect(),
            string_concat: report
                .and_then(|r| r["nativeBindings"].as_array())
                .into_iter()
                .flatten()
                .filter(|r| r["implementation"] == "string-concat-v1")
                .filter_map(|r| r["compiledIndex"].as_u64().map(|i| i as usize))
                .collect(),
            string_grapheme_count: report
                .and_then(|r| r["nativeBindings"].as_array())
                .into_iter()
                .flatten()
                .filter(|r| r["implementation"] == "string-grapheme-count-v1")
                .filter_map(|r| r["compiledIndex"].as_u64().map(|i| i as usize))
                .collect(),
            string_grapheme_at: report
                .and_then(|r| r["nativeBindings"].as_array())
                .into_iter()
                .flatten()
                .filter(|r| r["implementation"] == "string-grapheme-at-v1")
                .filter_map(|r| r["compiledIndex"].as_u64().map(|i| i as usize))
                .collect(),
            string_graphemes: report
                .and_then(|r| r["nativeBindings"].as_array())
                .into_iter()
                .flatten()
                .filter(|r| r["implementation"] == "string-graphemes-v1")
                .filter_map(|r| r["compiledIndex"].as_u64().map(|i| i as usize))
                .collect(),
            system_culture: report
                .and_then(|r| r["nativeBindings"].as_array())
                .into_iter()
                .flatten()
                .filter(|r| r["implementation"] == "system-culture-name-v1")
                .filter_map(|r| r["compiledIndex"].as_u64().map(|i| i as usize))
                .collect(),
            environment_platform: report
                .and_then(|r| r["nativeBindings"].as_array())
                .into_iter()
                .flatten()
                .filter(|r| r["implementation"] == "environment-platform-v1")
                .filter_map(|r| r["compiledIndex"].as_u64().map(|i| i as usize))
                .collect(),
            child_process: report
                .and_then(|r| r["nativeBindings"].as_array())
                .into_iter()
                .flatten()
                .filter(|r| r["implementation"] == "child-process-v1")
                .filter_map(|r| r["compiledIndex"].as_u64().map(|i| i as usize))
                .collect(),
            environment_snapshot: report
                .and_then(|r| r["nativeBindings"].as_array())
                .into_iter()
                .flatten()
                .filter(|r| r["implementation"] == "environment-snapshot-v1")
                .filter_map(|r| r["compiledIndex"].as_u64().map(|i| i as usize))
                .collect(),
            time_zone_exists: report
                .and_then(|r| r["nativeBindings"].as_array())
                .into_iter()
                .flatten()
                .filter(|r| r["implementation"] == "time-zone-exists-v1")
                .filter_map(|r| r["compiledIndex"].as_u64().map(|i| i as usize))
                .collect(),
            clock_monotonic_ticks: report
                .and_then(|r| r["nativeBindings"].as_array())
                .into_iter()
                .flatten()
                .filter(|r| r["implementation"] == "clock-monotonic-ticks-v1")
                .filter_map(|r| r["compiledIndex"].as_u64().map(|i| i as usize))
                .collect(),
            clock_unix_ticks: report
                .and_then(|r| r["nativeBindings"].as_array())
                .into_iter()
                .flatten()
                .filter(|r| r["implementation"] == "clock-unix-ticks-v1")
                .filter_map(|r| r["compiledIndex"].as_u64().map(|i| i as usize))
                .collect(),
            time_zone_offset: report
                .and_then(|r| r["nativeBindings"].as_array())
                .into_iter()
                .flatten()
                .filter(|r| r["implementation"] == "time-zone-offset-v1")
                .filter_map(|r| r["compiledIndex"].as_u64().map(|i| i as usize))
                .collect(),
            time_zone_version: report
                .and_then(|r| r["nativeBindings"].as_array())
                .into_iter()
                .flatten()
                .filter(|r| r["implementation"] == "time-zone-version-v1")
                .filter_map(|r| r["compiledIndex"].as_u64().map(|i| i as usize))
                .collect(),
            string_scalars: report
                .and_then(|r| r["nativeBindings"].as_array())
                .into_iter()
                .flatten()
                .filter(|r| r["implementation"] == "string-scalars-v1")
                .filter_map(|r| r["compiledIndex"].as_u64().map(|i| i as usize))
                .collect(),
            string_from_chars: report
                .and_then(|r| r["nativeBindings"].as_array())
                .into_iter()
                .flatten()
                .filter(|r| r["implementation"] == "string-from-chars-v1")
                .filter_map(|r| r["compiledIndex"].as_u64().map(|i| i as usize))
                .collect(),
            string_upper: report
                .and_then(|r| r["nativeBindings"].as_array())
                .into_iter()
                .flatten()
                .filter(|r| r["implementation"] == "string-upper-v1")
                .filter_map(|r| r["compiledIndex"].as_u64().map(|i| i as usize))
                .collect(),
            string_lower: report
                .and_then(|r| r["nativeBindings"].as_array())
                .into_iter()
                .flatten()
                .filter(|r| r["implementation"] == "string-lower-v1")
                .filter_map(|r| r["compiledIndex"].as_u64().map(|i| i as usize))
                .collect(),
            string_compare_ignore_case: report
                .and_then(|r| r["nativeBindings"].as_array())
                .into_iter()
                .flatten()
                .filter(|r| r["implementation"] == "string-compare-ignore-case-v1")
                .filter_map(|r| r["compiledIndex"].as_u64().map(|i| i as usize))
                .collect(),
            string_compare_canonical: report
                .and_then(|r| r["nativeBindings"].as_array())
                .into_iter()
                .flatten()
                .filter(|r| r["implementation"] == "string-compare-canonical-v1")
                .filter_map(|r| r["compiledIndex"].as_u64().map(|i| i as usize))
                .collect(),
            string_hash_ordinal: report
                .and_then(|r| r["nativeBindings"].as_array())
                .into_iter()
                .flatten()
                .filter(|r| r["implementation"] == "string-hash-ordinal-v1")
                .filter_map(|r| r["compiledIndex"].as_u64().map(|i| i as usize))
                .collect(),
            string_hash_ignore_case: report
                .and_then(|r| r["nativeBindings"].as_array())
                .into_iter()
                .flatten()
                .filter(|r| r["implementation"] == "string-hash-ignore-case-v1")
                .filter_map(|r| r["compiledIndex"].as_u64().map(|i| i as usize))
                .collect(),
            string_hash_canonical: report
                .and_then(|r| r["nativeBindings"].as_array())
                .into_iter()
                .flatten()
                .filter(|r| r["implementation"] == "string-hash-canonical-v1")
                .filter_map(|r| r["compiledIndex"].as_u64().map(|i| i as usize))
                .collect(),
            string_intern: report
                .and_then(|r| r["nativeBindings"].as_array())
                .into_iter()
                .flatten()
                .filter(|r| r["implementation"] == "string-intern-v1")
                .filter_map(|r| r["compiledIndex"].as_u64().map(|i| i as usize))
                .collect(),
            string_byte_count: report
                .and_then(|r| r["nativeBindings"].as_array())
                .into_iter()
                .flatten()
                .filter(|r| r["implementation"] == "string-byte-count-v1")
                .filter_map(|r| r["compiledIndex"].as_u64().map(|i| i as usize))
                .collect(),
            string_slice_graphemes: report
                .and_then(|r| r["nativeBindings"].as_array())
                .into_iter()
                .flatten()
                .filter(|r| r["implementation"] == "string-slice-graphemes-v1")
                .filter_map(|r| r["compiledIndex"].as_u64().map(|i| i as usize))
                .collect(),
            string_slice_utf8: report
                .and_then(|r| r["nativeBindings"].as_array())
                .into_iter()
                .flatten()
                .filter(|r| r["implementation"] == "string-slice-utf8-v1")
                .filter_map(|r| r["compiledIndex"].as_u64().map(|i| i as usize))
                .collect(),
            parse_int32: report
                .and_then(|r| r["nativeBindings"].as_array())
                .into_iter()
                .flatten()
                .filter(|r| r["implementation"] == "parse-int32-v1")
                .filter_map(|r| r["compiledIndex"].as_u64().map(|i| i as usize))
                .collect(),
            primitive_parsers: report
                .and_then(|r| r["nativeBindings"].as_array())
                .into_iter()
                .flatten()
                .filter(|r| r["nativePrimitiveParser"] == true)
                .filter_map(|r| {
                    Some((
                        r["compiledIndex"].as_u64()? as usize,
                        r["symbol"].as_str()?.to_owned(),
                    ))
                })
                .collect(),
            parse_int64: report
                .and_then(|r| r["nativeBindings"].as_array())
                .into_iter()
                .flatten()
                .filter(|r| r["implementation"] == "parse-int64-v1")
                .filter_map(|r| r["compiledIndex"].as_u64().map(|i| i as usize))
                .collect(),
            int32_to_string: report
                .and_then(|r| r["nativeBindings"].as_array())
                .into_iter()
                .flatten()
                .filter(|r| r["implementation"] == "int32-to-string-v1")
                .filter_map(|r| r["compiledIndex"].as_u64().map(|i| i as usize))
                .collect(),
            char_from_string: report
                .and_then(|r| r["nativeBindings"].as_array())
                .into_iter()
                .flatten()
                .filter(|r| r["implementation"] == "char-from-string-v1")
                .filter_map(|r| r["compiledIndex"].as_u64().map(|i| i as usize))
                .collect(),
            char_text: report
                .and_then(|r| r["nativeBindings"].as_array())
                .into_iter()
                .flatten()
                .filter(|r| r["implementation"] == "char-text-v1")
                .filter_map(|r| r["compiledIndex"].as_u64().map(|i| i as usize))
                .collect(),
            grouped_float_format: report
                .and_then(|r| r["nativeBindings"].as_array())
                .into_iter()
                .flatten()
                .filter(|r| {
                    matches!(
                        r["implementation"].as_str(),
                        Some("single-grouped-format-v1" | "double-grouped-format-v1")
                    )
                })
                .filter_map(|r| r["compiledIndex"].as_u64().map(|i| i as usize))
                .collect(),
            single_format: report
                .and_then(|r| r["nativeBindings"].as_array())
                .into_iter()
                .flatten()
                .filter(|r| {
                    r["implementation"] == "single-format-v1"
                        || r["implementation"] == "single-grouped-format-v1"
                })
                .filter_map(|r| r["compiledIndex"].as_u64().map(|i| i as usize))
                .collect(),
            double_format: report
                .and_then(|r| r["nativeBindings"].as_array())
                .into_iter()
                .flatten()
                .filter(|r| {
                    r["implementation"] == "double-format-v1"
                        || r["implementation"] == "double-grouped-format-v1"
                })
                .filter_map(|r| r["compiledIndex"].as_u64().map(|i| i as usize))
                .collect(),
            int64_to_string: report
                .and_then(|r| r["nativeBindings"].as_array())
                .into_iter()
                .flatten()
                .filter(|r| r["implementation"] == "int64-to-string-v1")
                .filter_map(|r| r["compiledIndex"].as_u64().map(|i| i as usize))
                .collect(),
            uint64_to_string: report
                .and_then(|r| r["nativeBindings"].as_array())
                .into_iter()
                .flatten()
                .filter(|r| r["implementation"] == "uint64-to-string-v1")
                .filter_map(|r| r["compiledIndex"].as_u64().map(|i| i as usize))
                .collect(),
            native_integer_to64: report
                .and_then(|r| r["nativeBindings"].as_array())
                .into_iter()
                .flatten()
                .filter(|r| r["implementation"] == "native-integer-to64-v1")
                .filter_map(|r| r["compiledIndex"].as_u64().map(|i| i as usize))
                .collect(),
            console_terminal: report
                .and_then(|r| r["nativeBindings"].as_array())
                .into_iter()
                .flatten()
                .filter_map(|r| {
                    let kind = match r["implementation"].as_str()? {
                        "console-terminal-open-v1" => 0,
                        "console-terminal-read-byte-v1" => 1,
                        "console-terminal-close-v1" => 2,
                        _ => return None,
                    };
                    Some((r["compiledIndex"].as_u64()? as usize, kind))
                })
                .collect(),
            console_read_byte: report
                .and_then(|r| r["nativeBindings"].as_array())
                .into_iter()
                .flatten()
                .filter(|r| r["implementation"] == "console-read-byte-v1")
                .filter_map(|r| r["compiledIndex"].as_u64().map(|i| i as usize))
                .collect(),
            user_faults: report
                .and_then(|r| r["nativeBindings"].as_array())
                .into_iter()
                .flatten()
                .filter(|r| r["implementation"] == "terminal-user-fault-v1")
                .filter_map(|r| r["compiledIndex"].as_u64().map(|i| i as usize))
                .collect(),
        }
    }
}
pub struct Data {
    hidden_frames: HashSet<usize>,
    frames: Vec<DataId>,
    frame_table: Option<DataId>,
    messages: HashMap<(usize, usize), DataId>,
    defaults: [DataId; 10],
}
fn literal(module: &mut impl Module, name: &str, text: &str) -> Result<DataId, Error> {
    let id = module.declare_data(name, Linkage::Local, false, false)?;
    let mut bytes = (text.len() as u64).to_le_bytes().to_vec();
    bytes.extend_from_slice(text.as_bytes());
    let mut data = DataDescription::new();
    data.define(bytes.into_boxed_slice());
    data.set_align(8);
    module.define_data(id, &data)?;
    Ok(id)
}
impl Data {
    pub fn new(
        module: &mut impl Module,
        input: &neoclr::Module,
        options: &Options,
    ) -> Result<Self, Error> {
        let mut frames = vec![];
        let mut messages = HashMap::new();
        for (i, f) in input.functions.iter().enumerate() {
            let name = f
                .origin
                .as_ref()
                .and_then(|o| o.full_name.as_deref())
                .unwrap_or_else(|| {
                    options
                        .frame_names
                        .get(&i)
                        .map_or(f.name.as_str(), String::as_str)
                });
            let name = neoclr::diagnostic_function_name(name);
            frames.push(literal(module, &format!("fault_frame_{i}"), &name)?);
            for (pc, op) in f.body.iter().enumerate() {
                if let Op::Fault(text) = op {
                    messages.insert(
                        (i, pc),
                        literal(module, &format!("fault_message_{i}_{pc}"), text)?,
                    );
                }
            }
        }
        let frame_table = if options.stack_trace_capture.is_empty() {
            None
        } else {
            let id = module.declare_data("stack_trace_names", Linkage::Local, false, false)?;
            let mut data = DataDescription::new();
            data.define(vec![0; frames.len() * 8].into_boxed_slice());
            data.set_align(8);
            for (i, frame) in frames.iter().enumerate() {
                let reference = module.declare_data_in_data(*frame, &mut data);
                data.write_data_addr((i * 8) as u32, reference, 0);
            }
            module.define_data(id, &data)?;
            Some(id)
        };
        let defaults = [
            literal(
                module,
                "fault_divide",
                neoclr::FaultCode::DivideByZero.standard_message().unwrap(),
            )?,
            literal(
                module,
                "fault_overflow",
                neoclr::FaultCode::ArithmeticOverflow
                    .standard_message()
                    .unwrap(),
            )?,
            literal(
                module,
                "fault_runtime",
                neoclr::FaultCode::RuntimeError.standard_message().unwrap(),
            )?,
            literal(
                module,
                "fault_native_memory",
                neoclr::FaultCode::NativeMemoryLimitExceeded
                    .standard_message()
                    .unwrap(),
            )?,
            literal(
                module,
                "fault_null_reference",
                neoclr::FaultCode::NullReference.standard_message().unwrap(),
            )?,
            literal(
                module,
                "fault_array_limit",
                neoclr::FaultCode::ArrayLimitExceeded
                    .standard_message()
                    .unwrap(),
            )?,
            literal(
                module,
                "fault_index",
                neoclr::FaultCode::IndexOutOfRange
                    .standard_message()
                    .unwrap(),
            )?,
            literal(
                module,
                "fault_stack",
                neoclr::FaultCode::StackOverflow.standard_message().unwrap(),
            )?,
            literal(
                module,
                "fault_intern",
                neoclr::FaultCode::InternPoolLimitExceeded
                    .standard_message()
                    .unwrap(),
            )?,
            literal(
                module,
                "fault_invalid_cast",
                neoclr::FaultCode::InvalidCast.standard_message().unwrap(),
            )?,
        ];
        Ok(Self {
            hidden_frames: options.class_dispatch_thunks.clone(),
            frame_table,
            frames,
            messages,
            defaults,
        })
    }
    pub fn stack_names(
        &self,
        module: &mut impl Module,
        b: &mut FunctionBuilder<'_>,
    ) -> [ir::Value; 2] {
        let global = module
            .declare_data_in_func(self.frame_table.expect("stack capture name table"), b.func);
        [
            b.ins().global_value(types::I64, global),
            b.ins().iconst(types::I32, self.frames.len() as i64),
        ]
    }
    pub fn site(
        &self,
        module: &mut impl Module,
        b: &mut FunctionBuilder<'_>,
        context: ir::Value,
        i: usize,
        pc: usize,
    ) -> Site {
        let mut address = |id| {
            let global = module.declare_data_in_func(id, b.func);
            b.ins().global_value(types::I64, global)
        };
        let frame = address(self.frames[i]);
        let defaults = self.defaults.map(&mut address);
        let message = self.messages.get(&(i, pc)).map(|id| address(*id));
        Site {
            context,
            frame,
            pc,
            defaults,
            message,
            capture_frame: !self.hidden_frames.contains(&i),
        }
    }
}
pub struct Site {
    context: ir::Value,
    frame: ir::Value,
    pc: usize,
    defaults: [ir::Value; 10],
    pub message: Option<ir::Value>,
    pub capture_frame: bool,
}
impl Site {
    pub fn remap_instruction(&mut self, pc: usize) {
        self.pc = pc;
    }
    pub fn record(&self, b: &mut FunctionBuilder<'_>, status: ir::Value) {
        let count = b.ins().load(types::I32, MemFlags::new(), self.context, 4);
        let previous = b.ins().load(types::I32, MemFlags::new(), self.context, 0);
        let first = b.ins().icmp_imm(IntCC::Equal, previous, 0);
        let initialize = b.create_block();
        let append = b.create_block();
        b.ins().brif(first, initialize, &[], append, &[]);
        b.switch_to_block(initialize);
        let message = if let Some(message) = self.message {
            message
        } else {
            let overflow = b.ins().icmp_imm(IntCC::Equal, status, 2);
            let other = b.ins().select(overflow, self.defaults[1], self.defaults[2]);
            let divide = b.ins().icmp_imm(IntCC::Equal, status, 1);
            let message = b.ins().select(divide, self.defaults[0], other);
            let memory = b.ins().icmp_imm(IntCC::Equal, status, 5);
            let message = b.ins().select(memory, self.defaults[3], message);
            let null = b.ins().icmp_imm(IntCC::Equal, status, 6);
            let message = b.ins().select(null, self.defaults[4], message);
            let array = b.ins().icmp_imm(IntCC::Equal, status, 7);
            let message = b.ins().select(array, self.defaults[5], message);
            let index = b.ins().icmp_imm(IntCC::Equal, status, 8);
            let message = b.ins().select(index, self.defaults[6], message);
            let stack = b.ins().icmp_imm(IntCC::Equal, status, 9);
            let message = b.ins().select(stack, self.defaults[7], message);
            let intern = b.ins().icmp_imm(IntCC::Equal, status, 10);
            let message = b.ins().select(intern, self.defaults[8], message);
            let invalid_cast = b.ins().icmp_imm(IntCC::Equal, status, 11);
            b.ins().select(invalid_cast, self.defaults[9], message)
        };
        b.ins().store(MemFlags::new(), status, self.context, 0);
        b.ins().store(MemFlags::new(), message, self.context, 8);
        b.ins().jump(append, &[]);
        b.switch_to_block(append);
        if !self.capture_frame {
            return;
        }
        // Fault capture is bounded independently of the live native call stack.
        let room = b.ins().icmp_imm(
            IntCC::UnsignedLessThan,
            count,
            neoclr::StackTrace::MAX_FRAMES as i64,
        );
        let write = b.create_block();
        let done = b.create_block();
        let truncated = b.create_block();
        b.ins().brif(room, write, &[], truncated, &[]);
        b.switch_to_block(truncated);
        let one = b.ins().iconst(types::I32, 1);
        b.ins().store(MemFlags::new(), one, self.context, 16);
        b.ins().jump(done, &[]);
        b.switch_to_block(write);
        let offset = b.ins().uextend(types::I64, count);
        let offset = b.ins().imul_imm(offset, 16);
        let frame = b.ins().iadd(self.context, offset);
        b.ins().store(MemFlags::new(), self.frame, frame, 24);
        let pc = b.ins().iconst(types::I32, self.pc as i64);
        b.ins().store(MemFlags::new(), pc, frame, 32);
        let zero = b.ins().iconst(types::I32, 0);
        b.ins().store(MemFlags::new(), zero, frame, 36);
        let count = b.ins().iadd_imm(count, 1);
        b.ins().store(MemFlags::new(), count, self.context, 4);
        b.ins().jump(done, &[]);
        b.switch_to_block(done);
    }
}
pub fn reset(b: &mut FunctionBuilder<'_>, context: ir::Value) {
    let zero = b.ins().iconst(types::I64, 0);
    b.ins().store(MemFlags::new(), zero, context, 0);
    b.ins().store(MemFlags::new(), zero, context, 8);
    b.ins().store(MemFlags::new(), zero, context, 16);
}
