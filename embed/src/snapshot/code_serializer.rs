// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/snapshot/code-serializer.cc, src/snapshot/code-serializer.h
// What libv8.so has in another form than src/snapshot/code_serializer.rs, or alone.

use super::*;
use crate::include::v8_platform::{PageAllocatorVtable, TracingControllerVtable};

impl GuardedCodeCacheForTesting {
    pub unsafe fn construct(this: *mut Self, data: *const u8, length: i32) {
        VirtualMemory::construct(&raw mut (*this).memory);
        (*this).guard_page = NULL_ADDRESS;
        (*this).data = ConstVector::<u8>::new();
        let page_allocator = get_platform_page_allocator();
        let page_size: usize =
            ((**(page_allocator as *const *const PageAllocatorVtable)).allocate_page_size)(page_allocator);
        let data_size = round_up_usize(checked_cast_usize(length), page_size as isize);
        {
            rt::temp!(t, VirtualMemory);
            VirtualMemory::construct_with_page_allocator(
                t.p(),
                page_allocator,
                data_size.wrapping_add(page_size),
                PageAllocatorAllocationHint::new(),
                page_size,
                PageAllocatorPermission::NoAccess,
            );
            VirtualMemory::assign_move(&raw mut (*this).memory, t.live());
        }
        check!(VirtualMemory::is_reserved(&raw const (*this).memory), c"memory_.IsReserved()");
        check!(
            VirtualMemory::set_permissions(
                &raw mut (*this).memory,
                VirtualMemory::address(&raw const (*this).memory),
                data_size,
                PageAllocatorPermission::ReadWrite
            ),
            c"memory_.SetPermissions(memory_.address(), data_size, PageAllocator::kReadWrite)"
        );
        (*this).guard_page = VirtualMemory::address(&raw const (*this).memory).wrapping_add(data_size);
        // Code cache sizes are pointer-aligned, so AlignedCachedData uses the copy as
        // is.
        check!(is_aligned_i32_isize(length, POINTER_ALIGNMENT), c"IsAligned(length, kPointerAlignment)");
        let copy = (*this).guard_page.wrapping_sub(length as usize) as *mut u8;
        copy_n_str_i32(data, length, copy);
        (*this).data = vector_of_with_size::<*mut u8, Vector<u8>>(copy, length as usize).to_u8_vector();
    }
}

impl CodeSerializer {
    pub unsafe fn serialize(isolate: *mut Isolate, info: Handle<SharedFunctionInfo>) -> *mut CachedData {
        rt::object!(
            histogram_timer = NestedTimedHistogramScope::construct(
                Counters::compile_serialize(Isolate::counters(isolate)),
                std::ptr::null_mut::<Isolate>()
            )
        );
        let mut trace_event_unique_category_group_enabled =
            acquire_load_isize(TRACE_EVENT_UNIQUE_ATOMIC101.p()) as usize as *const u8;
        if trace_event_unique_category_group_enabled.is_null() {
            let object = TraceEventHelper::get_tracing_controller();
            trace_event_unique_category_group_enabled = ((**(object as *const *const TracingControllerVtable))
                .get_category_group_enabled)(
                object, c"disabled-by-default-v8.compile".as_ptr()
            );
            release_store_isize(
                TRACE_EVENT_UNIQUE_ATOMIC101.p(),
                trace_event_unique_category_group_enabled as usize as isize,
            );
        }
        rt::scoped!(ScopedTracer, trace_event_unique_tracer = ScopedTracer::new());
        if (relaxed_load_i8(trace_event_unique_category_group_enabled as *const i8) as i32
            & (ENABLED_FOR_RECORDING_CATEGORY_GROUP_ENABLED_FLAGS as i32
                | ENABLED_FOR_EVENT_CALLBACK_CATEGORY_GROUP_ENABLED_FLAGS as i32))
            != 0
        {
            let h = add_trace_event(
                b'X' as i8,
                trace_event_unique_category_group_enabled,
                c"V8.CompileSerialize".as_ptr(),
                std::ptr::null::<i8>(),
                NO_ID,
                NO_ID,
                0,
            );
            ScopedTracer::initialize(
                &raw mut trace_event_unique_tracer,
                trace_event_unique_category_group_enabled,
                c"V8.CompileSerialize".as_ptr(),
                h,
            );
        }
        let mut timer = ElapsedTimer::new();
        if V8_FLAGS.profile_deserialization.to_bool() {
            ElapsedTimer::start(&raw mut timer);
        }
        let script = DirectHandle::<Script>::with_object(
            cast::<TaggedHeapObject, Tagged<Script>, Script, HeapObject>(SharedFunctionInfo::script(
                info.arrow().arrow(),
            )),
            isolate,
        );
        if V8_FLAGS.trace_serializer.to_bool() {
            print_f(c"[Serializing from".as_ptr(), rt::va!());
            short_print(Script::name(script.arrow().arrow().arrow()), *stdout.p());
            print_f(c"]\n".as_ptr(), rt::va!());
        }
        // Serialize code object.
        let source = DirectHandle::<String>::with_object(
            cast::<TaggedUnion<Union<String, Undefined>>, Tagged<String>, String, Union<String, Undefined>>(
                Script::source(script.arrow().arrow().arrow()),
            ),
            isolate,
        );
        let mut wrapped_arguments = DirectHandle::<FixedArray>::new();
        if Script::is_wrapped(script.arrow().arrow().arrow()) {
            wrapped_arguments = DirectHandle::<FixedArray>::with_object(
                Script::wrapped_arguments(script.arrow().arrow().arrow()),
                isolate,
            );
        }
        let _scope = rt::scoped(HandleScope::new(isolate));
        rt::object!(
            cs = Self::construct(isolate, {
                rt::local!(
                    v = SourceHash::construct_with_source(
                        source,
                        wrapped_arguments,
                        Script::origin_options(script.arrow().arrow().arrow()),
                        isolate
                    )
                );
                *v
            })
        );
        SerializerReferenceMap::add_attached_reference(
            Serializer::reference_map(cs as *mut Serializer),
            source.deref().base,
        );
        let cached_data = Self::serialize_shared_function_info(cs, info);
        if V8_FLAGS.profile_deserialization.to_bool() {
            let ms = TimeDelta::in_milliseconds_f(&ElapsedTimer::elapsed(&raw const timer));
            let length = AlignedCachedData::length(cached_data);
            print_f(c"[Serializing to %d bytes took %0.3f ms]\n".as_ptr(), rt::va!(length, ms));
        }
        let result = rt::operator_new(size_of::<CachedData>()) as *mut CachedData;
        CachedData::construct(
            result,
            AlignedCachedData::data(cached_data),
            AlignedCachedData::length(cached_data),
            BufferPolicy::BufferOwned,
        );
        AlignedCachedData::release_data_ownership(cached_data);
        if !cached_data.is_null() {
            AlignedCachedData::destroy(cached_data);
            rt::operator_delete(cached_data as *mut rt::c_void);
        }
        result
    }
}

pub unsafe fn finalize_deserialization(
    isolate: *mut Isolate,
    result: DirectHandle<SharedFunctionInfo>,
    timer: *const ElapsedTimer,
    script_details: *const ScriptDetails,
) {
    // Devtools can report time in this function as profiler overhead, since none
    // of the following tasks would need to happen normally.
    let mut trace_event_unique_category_group_enabled =
        acquire_load_isize(TRACE_EVENT_UNIQUE_ATOMIC413.p()) as usize as *const u8;
    if trace_event_unique_category_group_enabled.is_null() {
        let object = TraceEventHelper::get_tracing_controller();
        trace_event_unique_category_group_enabled = ((**(object as *const *const TracingControllerVtable))
            .get_category_group_enabled)(
            object, c"disabled-by-default-v8.compile".as_ptr()
        );
        release_store_isize(
            TRACE_EVENT_UNIQUE_ATOMIC413.p(),
            trace_event_unique_category_group_enabled as usize as isize,
        );
    }
    rt::scoped!(ScopedTracer, trace_event_unique_tracer = ScopedTracer::new());
    if (relaxed_load_i8(trace_event_unique_category_group_enabled as *const i8) as i32
        & (ENABLED_FOR_RECORDING_CATEGORY_GROUP_ENABLED_FLAGS as i32
            | ENABLED_FOR_EVENT_CALLBACK_CATEGORY_GROUP_ENABLED_FLAGS as i32))
        != 0
    {
        let h = add_trace_event(
            b'X' as i8,
            trace_event_unique_category_group_enabled,
            c"V8.FinalizeDeserialization".as_ptr(),
            std::ptr::null::<i8>(),
            NO_ID,
            NO_ID,
            0,
        );
        ScopedTracer::initialize(
            &raw mut trace_event_unique_tracer,
            trace_event_unique_category_group_enabled,
            c"V8.FinalizeDeserialization".as_ptr(),
            h,
        );
    }
    let log_code_creation = Isolate::is_logging_code_creation(isolate);
    if Isolate::interpreted_frames_native_stack(isolate) {
        create_interpreter_data_for_deserialized_code(isolate, result, log_code_creation);
    }
    let script = DirectHandle::<Script>::with_object(
        cast::<TaggedHeapObject, Tagged<Script>, Script, HeapObject>(SharedFunctionInfo::script(
            result.arrow().arrow().arrow(),
        )),
        isolate,
    );
    // Reset the script details, including host-defined options.
    let mut no_gc = DisallowGarbageCollection::new();
    set_script_fields_from_details(isolate, script.deref(), script_details, &raw mut no_gc);
    let needs_source_positions = Isolate::needs_source_positions(isolate);
    if !log_code_creation && !needs_source_positions {
        return;
    }
    if needs_source_positions {
        Script::init_line_ends(isolate, script);
    }
    let name = DirectHandle::<String>::with_object(
        if is_string(Script::name(script.arrow().arrow().arrow())) {
            cast::<TaggedObject, Tagged<String>, String, Object>(Script::name(script.arrow().arrow().arrow()))
        } else {
            <Tagged<String>>::from_tagged_internalized_string(ReadOnlyRoots::from_isolate(isolate).empty_string())
        },
        isolate,
    );
    if V8_FLAGS.log_function_events.to_bool() {
        if V8_FLAGS.log.to_bool() {
            V8FileLogger::function_event(
                Isolate::v8_file_logger(isolate),
                c"deserialize".as_ptr(),
                Script::id(script.arrow().arrow().arrow()),
                TimeDelta::in_milliseconds_f(&ElapsedTimer::elapsed(timer)),
                SharedFunctionInfo::start_position(result.arrow().arrow().arrow()),
                SharedFunctionInfo::end_position(result.arrow().arrow().arrow()),
                name.deref(),
            );
        }
    }
    rt::local!(iter = SharedFunctionInfoScriptIterator::construct_with_isolate(isolate, script.deref()));
    let mut info = SharedFunctionInfoScriptIterator::next(iter);
    while !info.base.is_null() {
        'next: {
            if !SharedFunctionInfo::is_compiled(info.arrow()) {
                break 'next;
            }
            let shared_info = DirectHandle::<SharedFunctionInfo>::with_object(info, isolate);
            if needs_source_positions {
                SharedFunctionInfo::ensure_source_positions_available(isolate, shared_info);
            }
            let mut pos_info = ScriptPositionInfo::new();
            Script::get_position_info_script(
                script,
                SharedFunctionInfo::start_position(shared_info.arrow().arrow().arrow()),
                &raw mut pos_info,
                OffsetFlag::WithOffset,
            );
            let line_num = pos_info.line.wrapping_add(1);
            let column_num = pos_info.column.wrapping_add(1);
            Logger::code_create_event_shared_function_info_with_line(
                Isolate::logger(isolate),
                if SharedFunctionInfo::is_toplevel(shared_info.arrow().arrow().arrow()) {
                    CodeTag::Script
                } else {
                    CodeTag::Function
                },
                direct_handle_tagged::<Tagged<AbstractCode>, AbstractCode>(
                    SharedFunctionInfo::abstract_code(shared_info.arrow().arrow().arrow(), isolate),
                    isolate,
                ),
                shared_info,
                DirectHandle::<Name>::from_direct_handle(name),
                line_num,
                column_num,
            );
        }
        info = SharedFunctionInfoScriptIterator::next(iter);
    }
}
