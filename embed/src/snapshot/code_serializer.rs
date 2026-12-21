// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/snapshot/code-serializer.cc, src/snapshot/code-serializer.h
// What libv8.so has in another form than src/snapshot/code_serializer.rs, or alone.

use super::*;
use crate::include::v8_platform::{PageAllocatorVtable, TracingControllerVtable};

impl GuardedCodeCacheForTesting {
    pub unsafe fn construct(&self, data: Ptr<u8>, length: i32) {
        self.memory.construct();
        self.m().guard_page = NULL_ADDRESS;
        self.m().data = Vector::<u8>::new();
        let page_allocator = get_platform_page_allocator();
        let page_size: usize =
            ((*page_allocator.cast::<Ptr<PageAllocatorVtable>>()).allocate_page_size)(page_allocator.raw());
        let data_size = round_up_usize(checked_cast_usize(length), page_size as isize);
        {
            rt::object!(
                t = VirtualMemory::construct_with_page_allocator(
                    page_allocator,
                    data_size.wrapping_add(page_size),
                    PageAllocatorAllocationHint::new(),
                    page_size,
                    PageAllocatorPermission::NoAccess
                )
            );
            self.memory.assign_move(t);
        }
        check!(self.memory.is_reserved(), c"memory_.IsReserved()");
        check!(
            self.memory.set_permissions(self.memory.address(), data_size, PageAllocatorPermission::ReadWrite),
            c"memory_.SetPermissions(memory_.address(), data_size, PageAllocator::kReadWrite)"
        );
        self.m().guard_page = self.memory.address().wrapping_add(data_size);
        // Code cache sizes are pointer-aligned, so AlignedCachedData uses the copy as
        // is.
        check!(is_aligned_i32_isize(length, POINTER_ALIGNMENT), c"IsAligned(length, kPointerAlignment)");
        let copy = Ptr::new(self.guard_page.wrapping_sub(length as usize) as *mut u8);
        copy_n::<_, _, u8>(data, length, copy);
        self.m().data = vector_of_with_size(copy, length as usize).to_vector();
    }
}

impl CodeSerializer {
    pub unsafe fn serialize(isolate: Ptr<Isolate>, info: Handle_2<SharedFunctionInfo>) -> Ptr<CachedData> {
        rt::object!(
            histogram_timer = NestedTimedHistogramScope::construct(isolate.counters().compile_serialize(), Ptr::null())
        );
        let mut trace_event_unique_category_group_enabled =
            Ptr::new(acquire_load_isize(TRACE_EVENT_UNIQUE_ATOMIC101.p().raw()) as usize as *mut u8);
        if trace_event_unique_category_group_enabled.is_null() {
            let object = TraceEventHelper::get_tracing_controller();
            trace_event_unique_category_group_enabled = Ptr::new(((*object.cast::<Ptr<TracingControllerVtable>>())
                .get_category_group_enabled)(
                object.raw(),
                c"disabled-by-default-v8.compile".as_ptr(),
            ));
            release_store_isize(
                TRACE_EVENT_UNIQUE_ATOMIC101.p().raw(),
                trace_event_unique_category_group_enabled.raw() as usize as isize,
            );
        }
        rt::scoped!(ScopedTracer, trace_event_unique_tracer = ScopedTracer::new());
        if (relaxed_load_i8(trace_event_unique_category_group_enabled.raw() as *const i8) as i32
            & (ENABLED_FOR_RECORDING_CATEGORY_GROUP_ENABLED_FLAGS as i32
                | ENABLED_FOR_EVENT_CALLBACK_CATEGORY_GROUP_ENABLED_FLAGS as i32))
            != 0
        {
            let h = add_trace_event(
                b'X' as i8,
                trace_event_unique_category_group_enabled,
                c"V8.CompileSerialize".p(),
                Ptr::null(),
                NO_ID,
                NO_ID,
                0,
            );
            trace_event_unique_tracer.initialize(
                trace_event_unique_category_group_enabled,
                c"V8.CompileSerialize".p(),
                h,
            );
        }
        let timer = ElapsedTimer::new();
        if V8_FLAGS.profile_deserialization.to_value() {
            timer.start();
        }
        let script =
            <DirectHandle<Script>>::with_object(cast::<Script, HeapObject, _, Tagged<Script>>(info.script()), isolate);
        if V8_FLAGS.trace_serializer.to_value() {
            printf(c"[Serializing from".p(), rt::va!());
            short_print(script.name(), *stdout.p());
            printf(c"]\n".p(), rt::va!());
        }
        // Serialize code object.
        let source = <DirectHandle<String>>::with_object(
            cast::<String, Union<String, Undefined>, _, Tagged<String>>(script.source()),
            isolate,
        );
        let mut wrapped_arguments = <DirectHandle<FixedArray>>::new();
        if script.is_wrapped() {
            wrapped_arguments = <DirectHandle<FixedArray>>::with_object(script.wrapped_arguments(), isolate);
        }
        let _scope = rt::scoped(HandleScope::new(isolate));
        rt::object!(
            cs = Self::construct(isolate, {
                rt::local!(
                    v = SourceHash::construct_with_source(source, wrapped_arguments, script.origin_options(), isolate)
                );
                *v
            })
        );
        cs.reference_map().add_attached_reference(source.deref().base);
        let cached_data = cs.serialize_shared_function_info(info);
        if V8_FLAGS.profile_deserialization.to_value() {
            let ms = timer.elapsed().in_milliseconds_f();
            let length = cached_data.length();
            printf(c"[Serializing to %d bytes took %0.3f ms]\n".p(), rt::va!(length, ms));
        }
        let result = rt::operator_new(size_of::<CachedData>()).cast::<CachedData>();
        result.construct(cached_data.data(), cached_data.length(), BufferPolicy::BufferOwned);
        cached_data.release_data_ownership();
        if !cached_data.is_null() {
            cached_data.destroy();
            rt::operator_delete(cached_data.cast::<rt::c_void>());
        }
        result
    }
}

pub unsafe fn finalize_deserialization(
    isolate: Ptr<Isolate>,
    result: DirectHandle<SharedFunctionInfo>,
    timer: Ptr<ElapsedTimer>,
    script_details: Ptr<ScriptDetails>,
) {
    // Devtools can report time in this function as profiler overhead, since none
    // of the following tasks would need to happen normally.
    let mut trace_event_unique_category_group_enabled =
        Ptr::new(acquire_load_isize(TRACE_EVENT_UNIQUE_ATOMIC413.p().raw()) as usize as *mut u8);
    if trace_event_unique_category_group_enabled.is_null() {
        let object = TraceEventHelper::get_tracing_controller();
        trace_event_unique_category_group_enabled = Ptr::new(((*object.cast::<Ptr<TracingControllerVtable>>())
            .get_category_group_enabled)(
            object.raw(),
            c"disabled-by-default-v8.compile".as_ptr(),
        ));
        release_store_isize(
            TRACE_EVENT_UNIQUE_ATOMIC413.p().raw(),
            trace_event_unique_category_group_enabled.raw() as usize as isize,
        );
    }
    rt::scoped!(ScopedTracer, trace_event_unique_tracer = ScopedTracer::new());
    if (relaxed_load_i8(trace_event_unique_category_group_enabled.raw() as *const i8) as i32
        & (ENABLED_FOR_RECORDING_CATEGORY_GROUP_ENABLED_FLAGS as i32
            | ENABLED_FOR_EVENT_CALLBACK_CATEGORY_GROUP_ENABLED_FLAGS as i32))
        != 0
    {
        let h = add_trace_event(
            b'X' as i8,
            trace_event_unique_category_group_enabled,
            c"V8.FinalizeDeserialization".p(),
            Ptr::null(),
            NO_ID,
            NO_ID,
            0,
        );
        trace_event_unique_tracer.initialize(
            trace_event_unique_category_group_enabled,
            c"V8.FinalizeDeserialization".p(),
            h,
        );
    }
    let log_code_creation = isolate.is_logging_code_creation();
    if isolate.interpreted_frames_native_stack() {
        create_interpreter_data_for_deserialized_code(isolate, result, log_code_creation);
    }
    let script =
        <DirectHandle<Script>>::with_object(cast::<Script, HeapObject, _, Tagged<Script>>(result.script()), isolate);
    // Reset the script details, including host-defined options.
    let mut no_gc = DisallowGarbageCollection::new();
    set_script_fields_from_details(isolate, script.deref(), script_details, no_gc.p());
    let needs_source_positions = isolate.needs_source_positions();
    if !log_code_creation && !needs_source_positions {
        return;
    }
    if needs_source_positions {
        Script::init_line_ends(isolate, script);
    }
    let name = <DirectHandle<String>>::with_object(
        if is_string(script.name()) {
            cast::<String, Object, _, Tagged<String>>(script.name())
        } else {
            <Tagged<String>>::from_tagged_internalized_string(ReadOnlyRoots::from_isolate(isolate).empty_string())
        },
        isolate,
    );
    if V8_FLAGS.log_function_events.to_value() {
        if V8_FLAGS.log.to_value() {
            isolate.v8_file_logger().function_event(
                c"deserialize".p(),
                script.id(),
                timer.elapsed().in_milliseconds_f(),
                result.start_position(),
                result.end_position(),
                name.deref(),
            );
        }
    }
    rt::local!(iter = SharedFunctionInfoScriptIterator::construct_with_isolate(isolate, script.deref()));
    let mut info = iter.next();
    while !info.base.is_null() {
        'next: {
            if !info.is_compiled() {
                break 'next;
            }
            let shared_info = <DirectHandle<SharedFunctionInfo>>::with_object(info, isolate);
            if needs_source_positions {
                SharedFunctionInfo::ensure_source_positions_available(isolate, shared_info);
            }
            let mut pos_info = ScriptPositionInfo::new();
            Script::get_position_info_script(
                script,
                shared_info.start_position(),
                pos_info.p(),
                OffsetFlag::WithOffset,
            );
            let line_num = pos_info.line.wrapping_add(1);
            let column_num = pos_info.column.wrapping_add(1);
            isolate.logger().code_create_event_shared_function_info_with_line(
                if shared_info.is_toplevel() { CodeTag::Script } else { CodeTag::Function },
                direct_handle_tagged::<AbstractCode, _, Handle_2<AbstractCode>>(
                    shared_info.abstract_code(isolate),
                    isolate,
                ),
                shared_info,
                <DirectHandle<Name>>::from_direct_handle(name),
                line_num,
                column_num,
            );
        }
        info = iter.next();
    }
}
