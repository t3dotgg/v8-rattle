// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/libplatform/v8-tracing.h

use crate::include::v8_platform::TracingController_TraceStateObserver;
use crate::lib::__atomic::atomic::{__Cr_atomic_d82f7, __atomic_base_bool_0};
use crate::lib::__memory::unique_ptr::{
    unique_ptr_ConvertableToTraceFormat, unique_ptr_Mutex, unique_ptr_TraceBuffer, unique_ptr_TraceConfig,
};
use crate::lib::__vector::vector::vector_string;
use crate::lib::unordered_set::unordered_set_TraceStateObserver_ptr;

pub const kTraceMaxNumArgs: i32 = 2;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceObject {
    pub pid_: i32,
    pub tid_: i32,
    pub phase_: i8,
    pub name_: *const i8,
    pub scope_: *const i8,
    pub category_enabled_flag_: *const u8,
    pub id_: usize,
    pub bind_id_: usize,
    pub num_args_: i32,
    pub arg_names_: [*const i8; kTraceMaxNumArgs as usize],
    pub arg_types_: [u8; kTraceMaxNumArgs as usize],
    pub arg_values_: [TraceObject_ArgValue; kTraceMaxNumArgs as usize],
    pub arg_convertables_: [unique_ptr_ConvertableToTraceFormat; kTraceMaxNumArgs as usize],
    pub parameter_copy_storage_: *mut i8,
    pub flags_: u32,
    pub ts_: isize,
    pub tts_: isize,
    pub duration_: usize,
    pub cpu_duration_: usize,
}

impl rt::Destroy for TraceObject {
    #[inline(always)]
    unsafe fn destroy(this: *mut TraceObject) { TraceObject::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceObject_ArgValue {
    pub as_uint: usize,
}

impl TraceObject_ArgValue {
    #[inline(always)]
    pub unsafe fn as_int(&self) -> *mut isize { &raw const *self as *mut isize }

    #[inline(always)]
    pub unsafe fn as_double(&self) -> *mut f64 { &raw const *self as *mut f64 }

    #[inline(always)]
    pub unsafe fn as_pointer(&self) -> *mut *const rt::c_void { &raw const *self as *mut *const rt::c_void }

    #[inline(always)]
    pub unsafe fn as_string(&self) -> *mut *const i8 { &raw const *self as *mut *const i8 }
}

impl TraceObject {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).num_args_ = 0;
        rt::construct_array(
            &raw mut (*this).arg_convertables_ as *mut unique_ptr_ConvertableToTraceFormat,
            rt::len(&raw const (*this).arg_convertables_),
            |e_1| *e_1 = unique_ptr_ConvertableToTraceFormat::new_157(),
        );
        (*this).parameter_copy_storage_ = std::ptr::null_mut::<i8>();
    }

    #[inline]
    pub unsafe fn pid(this: *const Self) -> i32 { (*this).pid_ }

    #[inline]
    pub unsafe fn tid(this: *const Self) -> i32 { (*this).tid_ }

    #[inline]
    pub unsafe fn phase(this: *const Self) -> i8 { (*this).phase_ }

    #[inline]
    pub unsafe fn category_enabled_flag(this: *const Self) -> *const u8 { (*this).category_enabled_flag_ }

    #[inline]
    pub unsafe fn name(this: *const Self) -> *const i8 { (*this).name_ }

    #[inline]
    pub unsafe fn scope(this: *const Self) -> *const i8 { (*this).scope_ }

    #[inline]
    pub unsafe fn id(this: *const Self) -> usize { (*this).id_ }

    #[inline]
    pub unsafe fn bind_id(this: *const Self) -> usize { (*this).bind_id_ }

    #[inline]
    pub unsafe fn num_args(this: *const Self) -> i32 { (*this).num_args_ }

    #[inline]
    pub unsafe fn arg_names(this: *mut Self) -> *mut *const i8 { &raw mut (*this).arg_names_ as *mut *const i8 }

    #[inline]
    pub unsafe fn arg_types(this: *mut Self) -> *mut u8 { &raw mut (*this).arg_types_ as *mut u8 }

    #[inline]
    pub unsafe fn arg_values(this: *mut Self) -> *mut TraceObject_ArgValue {
        &raw mut (*this).arg_values_ as *mut TraceObject_ArgValue
    }

    #[inline]
    pub unsafe fn arg_convertables(this: *mut Self) -> *mut unique_ptr_ConvertableToTraceFormat {
        &raw mut (*this).arg_convertables_ as *mut unique_ptr_ConvertableToTraceFormat
    }

    #[inline]
    pub unsafe fn flags(this: *const Self) -> u32 { (*this).flags_ }

    #[inline]
    pub unsafe fn ts(this: *mut Self) -> isize { (*this).ts_ }

    #[inline]
    pub unsafe fn tts(this: *mut Self) -> isize { (*this).tts_ }

    #[inline]
    pub unsafe fn duration(this: *mut Self) -> usize { (*this).duration_ }

    #[inline]
    pub unsafe fn cpu_duration(this: *mut Self) -> usize { (*this).cpu_duration_ }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceWriter_vtable {
    pub destroy: unsafe fn(*mut TraceWriter),
    pub delete: unsafe fn(*mut TraceWriter),
    pub AppendTraceEvent: unsafe fn(*mut TraceWriter, *mut TraceObject),
    pub Flush: unsafe fn(*mut TraceWriter),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceWriter {
    pub vptr: *const rt::Table,
}

pub static TraceWriter_VTABLE: rt::Const<(rt::VTable<TraceWriter_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TraceWriter_vtable {
        destroy: TraceWriter::dtor,
        delete: |p0| unsafe {
            TraceWriter::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        AppendTraceEvent: |p0, p1| rt::pure_virtual(),
        Flush: |p0| rt::pure_virtual(),
    },
},));

impl TraceWriter {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: &raw const TraceWriter_VTABLE.0.0.slots as *const rt::Table } }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {}
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceBufferChunk {
    pub next_free_: usize,
    pub chunk_: [TraceObject; TraceBufferChunk::kChunkSize],
    pub seq_: u32,
}

impl TraceBufferChunk {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        rt::destroy_array(&raw mut (*this).chunk_ as *mut TraceObject, rt::len(&raw const (*this).chunk_));
    }

    #[inline]
    pub unsafe fn IsFull(this: *const Self) -> bool { (*this).next_free_ == Self::kChunkSize }

    #[inline]
    pub unsafe fn GetEventAt(this: *mut Self, index: usize) -> *mut TraceObject {
        (&raw mut (*this).chunk_ as *mut TraceObject).add(index)
    }

    #[inline]
    pub unsafe fn seq(this: *const Self) -> u32 { (*this).seq_ }

    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { (*this).next_free_ }

    pub const kChunkSize: usize = 64;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceBuffer_vtable {
    pub destroy: unsafe fn(*mut TraceBuffer),
    pub delete: unsafe fn(*mut TraceBuffer),
    pub AddTraceEvent: unsafe fn(*mut TraceBuffer, *mut usize) -> *mut TraceObject,
    pub GetEventByHandle: unsafe fn(*mut TraceBuffer, usize) -> *mut TraceObject,
    pub Flush: unsafe fn(*mut TraceBuffer) -> bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceBuffer {
    pub vptr: *const rt::Table,
}

pub static TraceBuffer_VTABLE: rt::Const<(rt::VTable<TraceBuffer_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TraceBuffer_vtable {
        destroy: TraceBuffer::dtor,
        delete: |p0| unsafe {
            TraceBuffer::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        AddTraceEvent: |p0, p1| rt::pure_virtual(),
        GetEventByHandle: |p0, p1| rt::pure_virtual(),
        Flush: |p0| rt::pure_virtual(),
    },
},));

impl TraceBuffer {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: &raw const TraceBuffer_VTABLE.0.0.slots as *const rt::Table } }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {}

    pub const kRingBufferChunks: usize = 1024;
}

/// Options determines how the trace buffer stores data.
pub type TraceRecordMode = u32;
/// Record until the trace buffer is full.
pub const RECORD_UNTIL_FULL: TraceRecordMode = 0;
/// Record until the user ends the trace. The trace buffer is a fixed size
/// and we use it as a ring buffer during recording.
pub const RECORD_CONTINUOUSLY: TraceRecordMode = 1;
/// Record until the trace buffer is full, but with a huge buffer size.
pub const RECORD_AS_MUCH_AS_POSSIBLE: TraceRecordMode = 2;
/// Echo to console. Events are discarded.
pub const ECHO_TO_CONSOLE: TraceRecordMode = 3;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceConfig {
    pub record_mode_: TraceRecordMode,
    pub bits: u8,
    pub included_categories_: vector_string,
}

impl TraceConfig {
    #[inline(always)]
    pub unsafe fn enable_systrace_(&self) -> bool { rt::bits_get(&raw const self.bits, 0, 1) != 0 }

    #[inline(always)]
    pub unsafe fn set_enable_systrace_(&mut self, value: bool) { rt::bits_set(&raw mut self.bits, 0, 1, value as u8) }

    #[inline(always)]
    pub unsafe fn enable_argument_filter_(&self) -> bool { rt::bits_get(&raw const self.bits, 1, 1) != 0 }

    #[inline(always)]
    pub unsafe fn set_enable_argument_filter_(&mut self, value: bool) {
        rt::bits_set(&raw mut self.bits, 1, 1, value as u8)
    }
}

impl TraceConfig {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { vector_string::__Cr_dtor_617c0(&raw mut (*this).included_categories_); }

    #[inline]
    pub unsafe fn new() -> Self { Self { record_mode_: 0, bits: 0, included_categories_: vector_string::new() } }

    #[inline]
    pub unsafe fn IsSystraceEnabled(this: *const Self) -> bool { (*this).enable_systrace_() }

    #[inline]
    pub unsafe fn IsArgumentFilterEnabled(this: *const Self) -> bool { (*this).enable_argument_filter_() }
}

/// *
/// V8 Tracing controller default implementation.
///
/// Will become obsolete in Perfetto build
/// (v8_use_perfetto_json_export = true).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TracingController {
    pub base: crate::include::v8_platform::TracingController,
    pub mutex_: unique_ptr_Mutex,
    pub trace_config_: unique_ptr_TraceConfig,
    pub recording_: __Cr_atomic_d82f7<bool, __atomic_base_bool_0>,
    pub observers_: unordered_set_TraceStateObserver_ptr,
    pub trace_buffer_: unique_ptr_TraceBuffer,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TracingController_vtable {
    pub destroy: unsafe fn(*mut TracingController),
    pub delete: unsafe fn(*mut TracingController),
    pub GetCategoryGroupEnabled: unsafe fn(*mut TracingController, *const i8) -> *const u8,
    pub AddTraceEvent: unsafe fn(
        *mut TracingController,
        i8,
        *const u8,
        *const i8,
        *const i8,
        usize,
        usize,
        i32,
        *mut *const i8,
        *const u8,
        *const usize,
        *mut unique_ptr_ConvertableToTraceFormat,
        u32,
    ) -> usize,
    pub AddTraceEventWithTimestamp: unsafe fn(
        *mut TracingController,
        i8,
        *const u8,
        *const i8,
        *const i8,
        usize,
        usize,
        i32,
        *mut *const i8,
        *const u8,
        *const usize,
        *mut unique_ptr_ConvertableToTraceFormat,
        u32,
        isize,
    ) -> usize,
    pub UpdateTraceEventDuration: unsafe fn(*mut TracingController, *const u8, *const i8, usize),
    pub AddTraceStateObserver: unsafe fn(*mut TracingController, *mut TracingController_TraceStateObserver),
    pub RemoveTraceStateObserver: unsafe fn(*mut TracingController, *mut TracingController_TraceStateObserver),
    pub CurrentTimestampMicroseconds: unsafe fn(*mut TracingController) -> isize,
    pub CurrentCpuTimestampMicroseconds: unsafe fn(*mut TracingController) -> isize,
}

pub static TracingController_VTABLE: rt::Const<(rt::VTable<TracingController_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TracingController_vtable {
            destroy: TracingController::dtor,
            delete: |p0| unsafe {
                TracingController::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            GetCategoryGroupEnabled: TracingController::GetCategoryGroupEnabled,
            AddTraceEvent: TracingController::AddTraceEvent,
            AddTraceEventWithTimestamp: TracingController::AddTraceEventWithTimestamp,
            UpdateTraceEventDuration: TracingController::UpdateTraceEventDuration,
            AddTraceStateObserver: TracingController::AddTraceStateObserver,
            RemoveTraceStateObserver: TracingController::RemoveTraceStateObserver,
            CurrentTimestampMicroseconds: TracingController::CurrentTimestampMicroseconds,
            CurrentCpuTimestampMicroseconds: TracingController::CurrentCpuTimestampMicroseconds,
        },
    },));

/// The pointer returned from GetCategoryGroupEnabled() points to a value with
/// zero or more of the following bits. Used in this class only. The
/// TRACE_EVENT macros should only use the value as a bool. These values must
/// be in sync with macro values in TraceEvent.h in Blink.
pub type TracingController_CategoryGroupEnabledFlags = u32;
impl TracingController {
    /// Category group enabled for the recording mode.
    pub const ENABLED_FOR_RECORDING: TracingController_CategoryGroupEnabledFlags = 1 << 0;
    /// Category group enabled by SetEventCallbackEnabled().
    pub const ENABLED_FOR_EVENT_CALLBACK: TracingController_CategoryGroupEnabledFlags = 1 << 2;
    /// Category group enabled to export events to ETW.
    pub const ENABLED_FOR_ETW_EXPORT: TracingController_CategoryGroupEnabledFlags = 1 << 3;
}
