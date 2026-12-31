//! Conservative IL-boundary root plans. No native root publication or scanning.
use super::{
    Error, gc_layout,
    profile::{Profile, Ty},
};
use neoclr::metadata::Instruction as Op;
use serde_json::{Value, json};

pub(super) fn native_body(
    p: &Profile<'_>,
    i: usize,
    details: Option<&crate::fault_details::Options>,
) -> bool {
    if p.dispatch.contains_key(&i) {
        return true;
    }
    details.is_some_and(|d| {
        // The noncollecting UTF-8 view leaf needs a framed store boundary when
        // its managed result is published through live-GC checked stores.
        (d.experimental_live_gc_stores && d.byte_view_utf8.contains(&i))
            || d.console_terminal.iter().any(|(index, _)| *index == i)
            || d.tls.contains_key(&i)
            || d.cryptography.contains_key(&i)
            || d.primitive_parsers.contains_key(&i)
            || d.object_type_queries.contains_key(&i)
            || d.scalar_box_queries.contains_key(&i)
            || d.int64_boxes.contains_key(&i)
            || d.int32_boxes.contains_key(&i)
            || d.boolean_boxes.contains_key(&i)
            || d.empty_record_boxes.contains_key(&i)
            || [
                &d.byte_view_get,
                &d.byte_view_set,
                &d.byte_memory_create,
                &d.byte_memory_length,
                &d.byte_memory_slice,
                &d.byte_memory_readonly,
                &d.memory_view_bounds_fault,
                &d.console_read_byte,
                &d.console_write_line,
                &d.console_write_bytes,
                &d.console_flush,
                &d.parse_int32,
                &d.parse_int64,
                &d.entry_task_drain,
                &d.task_queue_register,
                &d.task_queue_default,
                &d.task_queue_current,
                &d.socket_accept,
                &d.socket_wait_read_closure,
                &d.file_append_start,
                &d.file_append_cancel,
                &d.file_append_result,
                &d.dns_lookup,
                &d.dns_lookup_until,
                &d.dns_cancel,
                &d.dns_result,
                &d.dns_addresses,
                &d.input_file_open,
                &d.input_file_read,
                &d.input_file_seek,
                &d.input_file_position,
                &d.input_file_open_length,
                &d.input_file_open_modified,
                &d.input_file_close,
                &d.storage_kind,
                &d.storage_list,
                &d.storage_names,
                &d.socket_connect_addresses,
                &d.socket_connect_addresses_until,
                &d.socket_connect,
                &d.socket_connect_result,
                &d.socket_cancel,
                &d.socket_receive,
                &d.socket_send,
                &d.socket_transfer_result,
                &d.scheduler_submit,
                &d.task_schedule,
                &d.scheduler_register,
                &d.scheduler_activate,
                &d.scheduler_cancel,
                &d.scheduler_capture,
                &d.scheduler_submit_to,
                &d.stack_trace_capture,
                &d.gc_collect,
                &d.runtime_async_create,
                &d.runtime_async_start,
                &d.runtime_async_startmanaged,
                &d.runtime_async_createowned,
                &d.runtime_async_currentowner,
                &d.runtime_async_completeunit,
                &d.runtime_async_awaitunit,
                &d.runtime_async_release,
                &d.runtime_async_iscompleted,
                &d.runtime_async_waitcompletion,
                &d.timer_start,
                &d.timer_try_start,
                &d.timer_cancel,
                &d.socket_deadline_after,
                &d.socket_deadline_expired,
                &d.socket_receive_until,
                &d.socket_send_until,
                &d.string_compare_ordinal,
                &d.path_combine,
                &d.file_output,
                &d.file_append,
                &d.file_input,
                &d.file_watch,
                &d.path_file_name,
                &d.socket_listen,
                &d.socket_local_port,
                &d.socket_close,
                &d.int32_to_string,
                &d.string_contains_ordinal,
                &d.string_starts_with_ordinal,
                &d.string_ends_with_ordinal,
                &d.string_concat,
                &d.string_replace_ordinal,
                &d.try_write_floating,
                &d.try_copy_utf8,
                &d.string_join_parts,
                &d.string_grapheme_count,
                &d.string_grapheme_at,
                &d.string_graphemes,
                &d.string_scalars,
                &d.system_culture,
                &d.environment_platform,
                &d.child_process,
                &d.environment_snapshot,
                &d.time_zone_exists,
                &d.clock_monotonic_ticks,
                &d.clock_unix_ticks,
                &d.time_zone_offset,
                &d.time_zone_version,
                &d.string_from_chars,
                &d.string_upper,
                &d.string_lower,
                &d.string_compare_ignore_case,
                &d.string_compare_canonical,
                &d.string_hash_ordinal,
                &d.string_hash_ignore_case,
                &d.string_hash_canonical,
                &d.string_intern,
                &d.string_byte_count,
                &d.utf8_decode,
                &d.utf8_grapheme_count,
                &d.utf8_decode_slice,
                &d.utf8_encode,
                &d.string_slice_graphemes,
                &d.string_slice_utf8,
                &d.char_from_string,
                &d.char_text,
                &d.single_format,
                &d.double_format,
                &d.int64_to_string,
                &d.uint64_to_string,
                &d.native_integer_to64,
            ]
            .iter()
            .any(|indices| indices.contains(&i))
    })
}

pub(super) fn point(p: &Profile<'_>, op: &Op, stack: &[Ty]) -> Result<Option<Value>, Error> {
    let (consumed, kind, result, receiver) = match op {
        Op::StaticField { owner, index } => (
            0,
            "static-storage",
            Some(p.static_field(owner, *index)?.1),
            None,
        ),
        Op::SetStaticField { .. } => (1, "static-storage", None, None),
        Op::BindFunction {
            function_type,
            target,
        } => (
            usize::from(target.instance),
            "callback-bind",
            Some(p.ty(function_type)?),
            None,
        ),
        Op::Call(target) | Op::CallVirtual(target)
            if crate::selection::callable_invoke(target).is_some() =>
        {
            let shape = crate::selection::callable_invoke(target).unwrap();
            (
                shape.parameters.len() + 1,
                "callback-invoke",
                if shape.no_result {
                    None
                } else {
                    Some(p.ty(&shape.returns)?)
                },
                None,
            )
        }
        Op::Call(target) | Op::CallVirtual(target) | Op::Construct(target) => {
            let callee = p.callee(target)?;
            let construct = matches!(op, Op::Construct(_));
            let result = if construct {
                Some(p.ty(target.owner.as_ref().ok_or("constructor owner missing")?)?)
            } else {
                p.results[callee].clone()
            };
            (
                p.args[callee].len() - usize::from(construct),
                if construct { "construct" } else { "call" },
                result,
                construct.then(|| p.args[callee][0].clone()),
            )
        }
        Op::PackValue(t) if super::profile::erased_tag(t).is_err() => {
            (1, "erased-snapshot", Some(Ty::Erased), None)
        }
        Op::NewArray(t) | Op::ReserveArray(t) => (
            1,
            "array-allocation",
            Some(p.ty(&neoclr::metadata::Type::ArrayRef(Box::new(t.clone())))?),
            None,
        ),
        // Literal materialization is conservative: identity-observable text can
        // allocate even though other literals remain image data.
        Op::String(_) => (0, "text-materialization", Some(Ty::Literal), None),
        _ => return Ok(None),
    };
    stack_plan(p, stack, consumed, kind, result, receiver).map(Some)
}

/// Worker scheduling is stricter than collection-point selection. Operations
/// without a collection point can still write through a heap/interior address.
/// Keep unreviewed operations exclusive: new IL must not silently gain permission
/// to run beside a marker. Stack-local writes never follow a borrowed address.
pub(super) fn worker_exclusive(op: &Op, collection_point: bool) -> bool {
    collection_point
        || !matches!(
            op,
            Op::Unaligned(_)
                | Op::Int(_)
                | Op::Int64(_)
                | Op::Float32 { .. }
                | Op::Float64 { .. }
                | Op::Bool(_)
                | Op::Void
                | Op::Arg(_)
                | Op::Load(_)
                | Op::Store(_)
                | Op::StoreArg(_)
                | Op::LocalAddress(_)
                | Op::ArgumentAddress(_)
                | Op::Receiver { .. }
                | Op::Dup
                | Op::Pop
                | Op::BitAnd
                | Op::BitOr
                | Op::BitXor
                | Op::BitNot
                | Op::Negate
                | Op::ShiftLeft
                | Op::ShiftRight
                | Op::ShiftRightUnsigned
                | Op::Add
                | Op::Sub
                | Op::Mul
                | Op::Divide
                | Op::DivideUnsigned
                | Op::Remainder
                | Op::RemainderUnsigned
                | Op::Equal
                | Op::Greater
                | Op::GreaterUnsigned
                | Op::Less
                | Op::LessUnsigned
                | Op::Branch(_)
                | Op::BranchTrue(_)
                | Op::BranchFalse(_)
                | Op::BranchEqual(_)
                | Op::BranchNotEqual(_)
                | Op::BranchGreater(_)
                | Op::BranchGreaterUnsigned(_)
                | Op::BranchLess(_)
                | Op::BranchLessUnsigned(_)
                | Op::BranchGreaterEqual(_)
                | Op::BranchGreaterEqualUnsigned(_)
                | Op::BranchLessEqual(_)
                | Op::BranchLessEqualUnsigned(_)
                | Op::Switch(_)
                | Op::ConvertInt8
                | Op::ConvertInt16
                | Op::ConvertInt32
                | Op::ConvertInt64
                | Op::ConvertUInt8
                | Op::ConvertUInt16
                | Op::ConvertUInt32
                | Op::ConvertUInt64
                | Op::ConvertNativeInt
                | Op::ConvertNativeUInt
                | Op::ConvertFloat32
                | Op::ConvertFloat64
                | Op::ConvertFloatUnsigned
                | Op::LoadIndirectInt8
                | Op::LoadIndirectUInt8
                | Op::LoadIndirectInt16
                | Op::LoadIndirectUInt16
                | Op::LoadIndirectInt32
                | Op::LoadIndirectUInt32
                | Op::LoadIndirectInt64
                | Op::LoadIndirectNative
                | Op::LoadIndirectFloat32
                | Op::LoadIndirectFloat64
                | Op::LoadObject(_)
                | Op::Field(_)
                | Op::FieldAddress(_)
                | Op::ArrayElement(_)
                | Op::ArrayAddress(_)
                | Op::ArrayLength
                | Op::ReferenceEqual
                | Op::ReferenceIsNull
                | Op::NullPointer(_)
                | Op::PointerCast(_)
                | Op::PointerFromInt(_)
                | Op::PointerAdd
                | Op::SizeOf(_)
                | Op::AlignOf(_)
        )
}

pub(super) fn worker_point(p: &Profile<'_>, stack: &[Ty]) -> Result<Value, Error> {
    stack_plan(p, stack, 0, "worker-safepoint", None, None)
}

fn stack_plan(
    p: &Profile<'_>,
    stack: &[Ty],
    consumed: usize,
    kind: &str,
    result: Option<Ty>,
    receiver: Option<Ty>,
) -> Result<Value, Error> {
    let split = stack
        .len()
        .checked_sub(consumed)
        .ok_or("root plan stack underflow")?;
    let mut lane_base = 0;
    let mut roots = vec![];
    let mut spill_lanes = vec![];
    for (value, ty) in stack.iter().enumerate() {
        spill_lanes.extend(
            gc_layout::seed_lanes(p, ty)
                .into_iter()
                .map(|lane| lane_base + lane),
        );
        let layout = gc_layout::layout(p, ty);
        if !layout["traceSlots"].as_array().unwrap().is_empty() {
            roots.push(json!({"stackValue": value, "laneBase": lane_base,
                "role": if value < split { "caller-retained" } else { "pending-operand" },
                "layout": layout}));
        }
        lane_base += p.lanes(ty);
    }
    Ok(
        json!({"kind": kind, "stackValues": stack.len(), "stackLanes": lane_base,
        "consumedValues": consumed, "roots": roots, "requiredSpillLanes": spill_lanes,
        "resultAfterSuccess": result.as_ref().map(|t| gc_layout::layout(p, t)),
        "constructorReceiverBeforeCall": receiver.as_ref().map(|t| gc_layout::layout(p, t)),
        "resultActiveBeforeOperation": false}),
    )
}

pub(super) fn point_at(
    p: &Profile<'_>,
    function: usize,
    pc: usize,
    stack: &[Ty],
) -> Result<Option<Value>, Error> {
    point_for_body(p, &p.input.functions[function], pc, stack)
}

pub(super) fn point_for_body(p: &Profile<'_>, f: &neoclr::metadata::Function, pc: usize, stack: &[Ty]) -> Result<Option<Value>, Error> {
    let mut plan = point(p, &f.body[pc], stack)?;
    if pc == 0
        && let Some(cctor) = crate::type_initialization::entry_owner(p.input, f)
            .and_then(|owner| crate::type_initialization::initializer(p.input, owner))
    {
        let f = &p.input.functions[cctor];
        if plan.is_none() {
            let target = neoclr::metadata::FunctionRef {
                import: None,
                definition: f.definition.clone(),
                name: f.name.clone(),
                owner: f.owner.clone(),
                instance: false,
                generic_arguments: vec![],
                parameters: vec![],
            };
            plan = point(p, &Op::Call(target), stack)?;
        }
        if let Some(plan) = plan.as_mut() {
            plan["typeInitializerBeforeEntry"] = json!(f.name);
        }
    }
    Ok(plan)
}

pub(super) fn report(
    p: &Profile<'_>,
    details: Option<&crate::fault_details::Options>,
) -> Result<Value, Error> {
    let mut functions = vec![];
    for (i, f) in p.input.functions.iter().enumerate() {
        if native_body(p, i, details) {
            functions.push(
                json!({"index": i, "name": f.name, "coverage": "native-body-requires-separate-plan",
                "diagnosticFrame": "typed-arguments-only", "serviceInternalRoots": "uncovered"}),
            );
            continue;
        }
        let shapes = p.analyze(i)?;
        let mut points = vec![];
        for (pc, shape) in shapes.iter().enumerate().take(f.body.len()) {
            let Some(shape) = shape else {
                continue;
            };
            let candidate = point_at(p, i, pc, shape)?;
            let exclusive = worker_exclusive(&f.body[pc], candidate.is_some());
            let plan = if candidate.is_none() && details.is_some_and(|d| d.native_worker_safepoints)
            {
                Some(worker_point(p, shape)?)
            } else {
                candidate
            };
            if let Some(mut plan) = plan {
                if details.is_some_and(|d| d.native_worker_safepoints) {
                    plan["exclusiveHeapOperation"] = json!(exclusive);
                }
                plan["instruction"] = json!(pc);
                points.push(plan);
            }
        }
        functions.push(json!({"index": i, "name": f.name, "coverage": "managed-il-boundaries", "points": points}));
    }
    Ok(
        json!({"schema": "neoclr-pre-operation-roots-v1", "functions": functions,
        "collection": if details.is_some_and(|d| d.native_worker_safepoints) { "worker-coordinated-nonmoving" } else if details.is_some_and(|d| d.native_gc) { "nonmoving-conservative-pre-operation" } else { "disabled" },
        "notice": if details.is_some_and(|d| d.native_worker_safepoints) {
            "Private synchronous worker profile: every reachable IL boundary publishes roots; shared GC waits for participants, and allocating/native operations and potentially mutating or unreviewed operations execute exclusively. No async resources or type initializers."
        } else if details.is_some_and(|d| d.native_gc) {
            "Collection runs only at published pre-operation boundaries; allocation services never collect. In-buffer descriptors recover interior owners, caller storage covers stack borrows, and fault contexts retain messages. Conservative candidates can over-retain. General host handles and concurrent collection are unsupported."
        } else {
            "Conservative reachable IL boundaries, not native safepoints. Opt-in diagnostic frames expose typed storage and call-result handoff; native wrappers expose arguments only. This diagnostic-only mode forbids collection."
        }}),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn worker_mutations_are_exclusive_without_becoming_gc_points() {
        use neoclr::metadata::Type;
        let mutations = [
            Op::SetField(0),
            Op::StoreArrayElement(Type::Int32),
            Op::StoreObject(Type::Int32),
            Op::InitializeObject(Type::Int32),
            Op::CopyObject(Type::Int32),
            Op::CopyBlock,
            Op::InitializeBlock,
            Op::StoreIndirectInt8,
            Op::StoreIndirectInt16,
            Op::StoreIndirectInt32,
            Op::StoreIndirectInt64,
            Op::StoreIndirectNative,
            Op::StoreIndirectFloat32,
            Op::StoreIndirectFloat64,
        ];
        for op in mutations {
            assert!(worker_exclusive(&op, false), "{op:?}");
        }
        for op in [
            Op::Field(0),
            Op::LoadObject(Type::Int32),
            Op::ArrayElement(Type::Int32),
            Op::LoadIndirectInt32,
            Op::Add,
            Op::Load(0),
            Op::Store(0),
        ] {
            assert!(!worker_exclusive(&op, false), "{op:?}");
            assert!(
                worker_exclusive(&op, true),
                "collection admission wins: {op:?}"
            );
        }
        assert!(worker_exclusive(&Op::AllocateLocal, false));
        assert!(worker_exclusive(&Op::Return, false));
        let module = neoclr::assemble(".module WorkerStores\n.function Main(out Int32& value) -> Int32\nldarg value\nldc.i4 7\nstobj Int32\nldc.i4 0\nret\n.end").unwrap();
        let p = Profile::new(
            &module,
            false,
            None,
            None,
            &[],
            None,
            None,
            None,
            None,
            false,
        )
        .unwrap();
        assert!(point(&p, &Op::StoreIndirectInt32, &[]).unwrap().is_none());
        let details = crate::fault_details::Options {
            native_worker_safepoints: true,
            ..Default::default()
        };
        let report = report(&p, Some(&details)).unwrap();
        let points = report["functions"][0]["points"].as_array().unwrap();
        assert_eq!(points[2]["exclusiveHeapOperation"], true);
        assert_eq!(points[0]["exclusiveHeapOperation"], false);
    }

    #[test]
    fn root_plans_stage_constructor_receivers_arrays_and_output_borrows() {
        let source = r#".module Stages
.entry Main
.type class Box
.field Text String
.method instance .ctor(String text) -> void
ldarg 0
ldarg text
stfld 0
ret
.end
.end
.function Fill(out String& text) -> void
ldarg text
ldstr "filled"
stobj String
ret
.end
.function Main() -> Int32
.local String result
ldstr "retained"
ldstr "argument"
newobj.ctor instance Box::.ctor(String)
pop
ldc.i4 2
newarr String
pop
ldloca result
call Fill(String&)
pop
ldc.i4 0
ret
.end
"#;
        let module = neoclr::assemble(source).unwrap();
        let details = crate::fault_details::Options {
            reference_arena: true,
            ..Default::default()
        };
        super::super::compile(
            &module,
            "Main",
            Some(&details),
            crate::compiler::Target::MacosArm64,
        )
        .unwrap();
        let p = Profile::new(
            &module,
            true,
            None,
            None,
            &[],
            None,
            None,
            None,
            None,
            false,
        )
        .unwrap();
        let report = report(&p, Some(&details)).unwrap();
        let functions = report["functions"].as_array().unwrap();
        let main = functions.iter().find(|f| f["name"] == "Main").unwrap();
        let points = main["points"].as_array().unwrap();
        let ctor = points.iter().find(|p| p["kind"] == "construct").unwrap();
        assert_eq!(
            ctor["consumedValues"], 1,
            "receiver is not yet on the input stack"
        );
        assert_eq!(ctor["roots"][0]["role"], "caller-retained");
        assert_eq!(ctor["roots"][1]["role"], "pending-operand");
        assert_eq!(
            ctor["constructorReceiverBeforeCall"]["traceSlots"][0]["trace"]["kind"],
            "object-view"
        );
        let array = points
            .iter()
            .find(|p| p["kind"] == "array-allocation")
            .unwrap();
        assert_eq!(array["stackValues"], 2);
        assert_eq!(
            array["roots"].as_array().unwrap().len(),
            1,
            "length is not a root"
        );
        assert_eq!(
            array["resultAfterSuccess"]["traceSlots"][0]["trace"]["kind"],
            "string-array"
        );
        let call = points.iter().find(|p| p["kind"] == "call").unwrap();
        assert_eq!(
            call["roots"][1]["layout"]["traceSlots"][0]["trace"]["kind"],
            "managed-borrow"
        );
        assert!(
            call["resultAfterSuccess"].is_null(),
            "no-result calls must not invent roots"
        );
    }
    #[test]
    fn spill_selection_keeps_discriminators_and_excludes_wide_integers() {
        let module =
            neoclr::assemble(".module Spill\n.function Main() -> Int32\nldc.i4 0\nret\n.end")
                .unwrap();
        let p = Profile::new(
            &module,
            false,
            None,
            None,
            &[],
            None,
            None,
            None,
            None,
            false,
        )
        .unwrap();
        let plan = point(
            &p,
            &Op::String("next".into()),
            &[Ty::Wide, Ty::Erased, Ty::Literal],
        )
        .unwrap()
        .unwrap();
        assert_eq!(plan["stackLanes"], 4);
        assert_eq!(plan["requiredSpillLanes"], json!([1, 2, 3]));
        assert_eq!(plan["roots"][0]["laneBase"], 1);
        assert_eq!(plan["roots"][1]["laneBase"], 3);
        let details = crate::fault_details::Options {
            console_write_line: vec![0],
            ..Default::default()
        };
        let report = report(&p, Some(&details)).unwrap();
        assert_eq!(
            report["functions"][0]["coverage"],
            "native-body-requires-separate-plan"
        );
        assert!(report["functions"][0]["points"].is_null());
    }
}
