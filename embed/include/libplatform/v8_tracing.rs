// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/libplatform/v8-tracing.h
// What libv8.so has in another form than include/libplatform/v8_tracing.rs, or alone.

use super::*;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceWriterVtable {
    pub destroy: unsafe extern "C" fn(*mut TraceWriter),
    pub delete: unsafe extern "C" fn(*mut TraceWriter),
    pub append_trace_event: unsafe extern "C" fn(*mut TraceWriter, *mut TraceObject),
    pub flush: unsafe extern "C" fn(*mut TraceWriter),
}

unsafe extern "C" fn trace_writer_vtable_destroy(p0: *mut TraceWriter) { (*p0).destroy() }

unsafe extern "C" fn trace_writer_vtable_delete(p0: *mut TraceWriter) {
    (*p0).destroy();
    rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
}

unsafe extern "C" fn trace_writer_vtable_append_trace_event(p0: *mut TraceWriter, p1: *mut TraceObject) {
    rt::pure_virtual()
}

unsafe extern "C" fn trace_writer_vtable_flush(p0: *mut TraceWriter) { rt::pure_virtual() }

pub static TRACE_WRITER_VTABLE: rt::Const<(rt::VTable<TraceWriterVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: TraceWriterVtable {
        destroy: trace_writer_vtable_destroy,
        delete: trace_writer_vtable_delete,
        append_trace_event: trace_writer_vtable_append_trace_event,
        flush: trace_writer_vtable_flush,
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceBufferVtable {
    pub destroy: unsafe extern "C" fn(*mut TraceBuffer),
    pub delete: unsafe extern "C" fn(*mut TraceBuffer),
    pub add_trace_event: unsafe extern "C" fn(*mut TraceBuffer, *mut usize) -> *mut TraceObject,
    pub get_event_by_handle: unsafe extern "C" fn(*mut TraceBuffer, usize) -> *mut TraceObject,
    pub flush: unsafe extern "C" fn(*mut TraceBuffer) -> bool,
}

unsafe extern "C" fn trace_buffer_vtable_destroy(p0: *mut TraceBuffer) { (*p0).destroy() }

unsafe extern "C" fn trace_buffer_vtable_delete(p0: *mut TraceBuffer) {
    (*p0).destroy();
    rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
}

unsafe extern "C" fn trace_buffer_vtable_add_trace_event(p0: *mut TraceBuffer, p1: *mut usize) -> *mut TraceObject {
    rt::pure_virtual()
}

unsafe extern "C" fn trace_buffer_vtable_get_event_by_handle(p0: *mut TraceBuffer, p1: usize) -> *mut TraceObject {
    rt::pure_virtual()
}

unsafe extern "C" fn trace_buffer_vtable_flush(p0: *mut TraceBuffer) -> bool { rt::pure_virtual() }

pub static TRACE_BUFFER_VTABLE: rt::Const<(rt::VTable<TraceBufferVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: TraceBufferVtable {
        destroy: trace_buffer_vtable_destroy,
        delete: trace_buffer_vtable_delete,
        add_trace_event: trace_buffer_vtable_add_trace_event,
        get_event_by_handle: trace_buffer_vtable_get_event_by_handle,
        flush: trace_buffer_vtable_flush,
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TracingControllerVtable {
    pub destroy: unsafe extern "C" fn(*mut TracingController),
    pub delete: unsafe extern "C" fn(*mut TracingController),
    pub get_category_group_enabled: unsafe extern "C" fn(*mut TracingController, *const i8) -> *const u8,
    pub add_trace_event: unsafe extern "C" fn(
        *mut TracingController,
        i8,
        *const u8,
        *const i8,
        *const i8,
        usize,
        usize,
        i32,
        *mut Ptr<i8>,
        *const u8,
        *const usize,
        *mut unique_ptr<ConvertableToTraceFormat, default_delete<ConvertableToTraceFormat>>,
        u32,
    ) -> usize,
    pub add_trace_event_with_timestamp: unsafe extern "C" fn(
        *mut TracingController,
        i8,
        *const u8,
        *const i8,
        *const i8,
        usize,
        usize,
        i32,
        *mut Ptr<i8>,
        *const u8,
        *const usize,
        *mut unique_ptr<ConvertableToTraceFormat, default_delete<ConvertableToTraceFormat>>,
        u32,
        isize,
    ) -> usize,
    pub update_trace_event_duration: unsafe extern "C" fn(*mut TracingController, *const u8, *const i8, usize),
    pub add_trace_state_observer: unsafe extern "C" fn(*mut TracingController, *mut TraceStateObserver),
    pub remove_trace_state_observer: unsafe extern "C" fn(*mut TracingController, *mut TraceStateObserver),
    pub current_timestamp_microseconds: unsafe extern "C" fn(*mut TracingController) -> isize,
    pub current_cpu_timestamp_microseconds: unsafe extern "C" fn(*mut TracingController) -> isize,
}

unsafe extern "C" fn tracing_controller_vtable_destroy(p0: *mut TracingController) { (*p0).destroy() }

unsafe extern "C" fn tracing_controller_vtable_delete(p0: *mut TracingController) {
    (*p0).destroy();
    rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
}

unsafe extern "C" fn tracing_controller_vtable_get_category_group_enabled(
    p0: *mut TracingController,
    p1: *const i8,
) -> *const u8 {
    (*p0).get_category_group_enabled(Ptr::new(p1)).raw()
}

unsafe extern "C" fn tracing_controller_vtable_add_trace_event(
    p0: *mut TracingController,
    p1: i8,
    p2: *const u8,
    p3: *const i8,
    p4: *const i8,
    p5: usize,
    p6: usize,
    p7: i32,
    p8: *mut Ptr<i8>,
    p9: *const u8,
    p10: *const usize,
    p11: *mut unique_ptr<ConvertableToTraceFormat, default_delete<ConvertableToTraceFormat>>,
    p12: u32,
) -> usize {
    (*p0).add_trace_event(
        p1,
        Ptr::new(p2),
        Ptr::new(p3),
        Ptr::new(p4),
        p5,
        p6,
        p7,
        Ptr::new(p8),
        Ptr::new(p9),
        Ptr::new(p10),
        Ptr::new(p11),
        p12,
    )
}

unsafe extern "C" fn tracing_controller_vtable_add_trace_event_with_timestamp(
    p0: *mut TracingController,
    p1: i8,
    p2: *const u8,
    p3: *const i8,
    p4: *const i8,
    p5: usize,
    p6: usize,
    p7: i32,
    p8: *mut Ptr<i8>,
    p9: *const u8,
    p10: *const usize,
    p11: *mut unique_ptr<ConvertableToTraceFormat, default_delete<ConvertableToTraceFormat>>,
    p12: u32,
    p13: isize,
) -> usize {
    (*p0).add_trace_event_with_timestamp(
        p1,
        Ptr::new(p2),
        Ptr::new(p3),
        Ptr::new(p4),
        p5,
        p6,
        p7,
        Ptr::new(p8),
        Ptr::new(p9),
        Ptr::new(p10),
        Ptr::new(p11),
        p12,
        p13,
    )
}

unsafe extern "C" fn tracing_controller_vtable_update_trace_event_duration(
    p0: *mut TracingController,
    p1: *const u8,
    p2: *const i8,
    p3: usize,
) {
    (*p0).update_trace_event_duration(Ptr::new(p1), Ptr::new(p2), p3)
}

unsafe extern "C" fn tracing_controller_vtable_add_trace_state_observer(
    p0: *mut TracingController,
    p1: *mut TraceStateObserver,
) {
    (*p0).add_trace_state_observer(Ptr::new(p1))
}

unsafe extern "C" fn tracing_controller_vtable_remove_trace_state_observer(
    p0: *mut TracingController,
    p1: *mut TraceStateObserver,
) {
    (*p0).remove_trace_state_observer(Ptr::new(p1))
}

unsafe extern "C" fn tracing_controller_vtable_current_timestamp_microseconds(p0: *mut TracingController) -> isize {
    (*p0).current_timestamp_microseconds()
}

unsafe extern "C" fn tracing_controller_vtable_current_cpu_timestamp_microseconds(p0: *mut TracingController) -> isize {
    (*p0).current_cpu_timestamp_microseconds()
}

pub static TRACING_CONTROLLER_VTABLE: rt::Const<(rt::VTable<TracingControllerVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: TracingControllerVtable {
            destroy: tracing_controller_vtable_destroy,
            delete: tracing_controller_vtable_delete,
            get_category_group_enabled: tracing_controller_vtable_get_category_group_enabled,
            add_trace_event: tracing_controller_vtable_add_trace_event,
            add_trace_event_with_timestamp: tracing_controller_vtable_add_trace_event_with_timestamp,
            update_trace_event_duration: tracing_controller_vtable_update_trace_event_duration,
            add_trace_state_observer: tracing_controller_vtable_add_trace_state_observer,
            remove_trace_state_observer: tracing_controller_vtable_remove_trace_state_observer,
            current_timestamp_microseconds: tracing_controller_vtable_current_timestamp_microseconds,
            current_cpu_timestamp_microseconds: tracing_controller_vtable_current_cpu_timestamp_microseconds,
        },
    },));
