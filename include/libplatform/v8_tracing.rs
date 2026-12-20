// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/libplatform/v8-tracing.h

use crate::include::v8_platform;
use crate::include::v8_maybe::Destroy;
use crate::include::v8_platform::{ConvertableToTraceFormat, TraceStateObserver};
use crate::lib::atomic::AtomicBool;
use crate::lib::memory::{allocator, default_delete, unique_ptr};
use crate::lib::string::string;
use crate::lib::unordered_set::UnorderedSetTraceStateObserver;
use crate::lib::vector::vector;
use crate::src::base::platform::mutex::Mutex;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::memory::Delete;

pub const TRACE_MAX_NUM_ARGS: i32 = 2;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceObject {
    pub pid: i32,
    pub tid: i32,
    pub phase: i8,
    pub name: *const i8,
    pub scope: *const i8,
    pub category_enabled_flag: *const u8,
    pub id: usize,
    pub bind_id: usize,
    pub num_args: i32,
    pub arg_names: [*const i8; TRACE_MAX_NUM_ARGS as usize],
    pub arg_types: [u8; TRACE_MAX_NUM_ARGS as usize],
    pub arg_values: [ArgValue; TRACE_MAX_NUM_ARGS as usize],
    pub arg_convertables:
        [unique_ptr<ConvertableToTraceFormat, default_delete<ConvertableToTraceFormat>>; TRACE_MAX_NUM_ARGS as usize],
    pub parameter_copy_storage: *mut i8,
    pub flags: u32,
    pub ts: isize,
    pub tts: isize,
    pub duration: usize,
    pub cpu_duration: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArgValue {
    pub as_uint: usize,
}

impl ArgValue {
    #[inline(always)]
    pub unsafe fn as_int(&self) -> *mut isize { &raw const self.as_uint as *mut isize }

    #[inline(always)]
    pub unsafe fn as_double(&self) -> *mut f64 { &raw const self.as_uint as *mut f64 }

    #[inline(always)]
    pub unsafe fn as_pointer(&self) -> *mut *const rt::c_void { &raw const self.as_uint as *mut *const rt::c_void }

    #[inline(always)]
    pub unsafe fn as_string(&self) -> *mut *const i8 { &raw const self.as_uint as *mut *const i8 }
}

impl TraceObject {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        (*this).num_args = 0;
        rt::construct_array(
            &raw mut (*this).arg_convertables
                as *mut unique_ptr<ConvertableToTraceFormat, default_delete<ConvertableToTraceFormat>>,
            rt::len(&raw const (*this).arg_convertables),
            |e_1| *e_1 = unique_ptr::<ConvertableToTraceFormat, default_delete<ConvertableToTraceFormat>>::new(),
        );
        (*this).parameter_copy_storage = std::ptr::null_mut::<i8>();
    }

    #[inline]
    pub unsafe fn pid(this: *const Self) -> i32 { (*this).pid }

    #[inline]
    pub unsafe fn tid(this: *const Self) -> i32 { (*this).tid }

    #[inline]
    pub unsafe fn phase(this: *const Self) -> i8 { (*this).phase }

    #[inline]
    pub unsafe fn category_enabled_flag(this: *const Self) -> *const u8 { (*this).category_enabled_flag }

    #[inline]
    pub unsafe fn name(this: *const Self) -> *const i8 { (*this).name }

    #[inline]
    pub unsafe fn scope(this: *const Self) -> *const i8 { (*this).scope }

    #[inline]
    pub unsafe fn id(this: *const Self) -> usize { (*this).id }

    #[inline]
    pub unsafe fn bind_id(this: *const Self) -> usize { (*this).bind_id }

    #[inline]
    pub unsafe fn num_args(this: *const Self) -> i32 { (*this).num_args }

    #[inline]
    pub unsafe fn arg_names(this: *mut Self) -> *mut *const i8 { &raw mut (*this).arg_names as *mut *const i8 }

    #[inline]
    pub unsafe fn arg_types(this: *mut Self) -> *mut u8 { &raw mut (*this).arg_types as *mut u8 }

    #[inline]
    pub unsafe fn arg_values(this: *mut Self) -> *mut ArgValue { &raw mut (*this).arg_values as *mut ArgValue }

    #[inline]
    pub unsafe fn arg_convertables(
        this: *mut Self,
    ) -> *mut unique_ptr<ConvertableToTraceFormat, default_delete<ConvertableToTraceFormat>> {
        &raw mut (*this).arg_convertables
            as *mut unique_ptr<ConvertableToTraceFormat, default_delete<ConvertableToTraceFormat>>
    }

    #[inline]
    pub unsafe fn flags(this: *const Self) -> u32 { (*this).flags }

    #[inline]
    pub unsafe fn ts(this: *mut Self) -> isize { (*this).ts }

    #[inline]
    pub unsafe fn tts(this: *mut Self) -> isize { (*this).tts }

    #[inline]
    pub unsafe fn duration(this: *mut Self) -> usize { (*this).duration }

    #[inline]
    pub unsafe fn cpu_duration(this: *mut Self) -> usize { (*this).cpu_duration }
}

impl rt::Destroy for TraceObject {
    #[inline(always)]
    unsafe fn destroy(this: *mut TraceObject) { TraceObject::destroy(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceWriter {
    pub vptr: *const rt::Table,
}

impl TraceWriter {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: rt::table!(TRACE_WRITER_VTABLE) } }

    #[cfg(not(feature = "libv8.so"))]
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const TraceWriterVtable)).delete)(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {}

    #[cfg(not(feature = "libv8.so"))]
    #[inline(always)]
    pub unsafe fn append_trace_event(this: *mut Self, trace_event: *mut TraceObject) {
        ((**(this as *const *const TraceWriterVtable)).append_trace_event)(this, trace_event)
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline(always)]
    pub unsafe fn flush(this: *mut Self) { ((**(this as *const *const TraceWriterVtable)).flush)(this) }
}

#[cfg(not(feature = "libv8.so"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceWriterVtable {
    pub destroy: unsafe fn(*mut TraceWriter),
    pub delete: unsafe fn(*mut TraceWriter),
    pub append_trace_event: unsafe fn(*mut TraceWriter, *mut TraceObject),
    pub flush: unsafe fn(*mut TraceWriter),
}

#[cfg(not(feature = "libv8.so"))]
pub static TRACE_WRITER_VTABLE: rt::Const<(rt::VTable<TraceWriterVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TraceWriterVtable {
        destroy: TraceWriter::destroy,
        delete: |p0| unsafe {
            TraceWriter::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        append_trace_event: |p0, p1| rt::pure_virtual(),
        flush: |p0| rt::pure_virtual(),
    },
},));

#[cfg(not(feature = "libv8.so"))]
rt::forward!(TraceWriter as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceBufferChunk {
    pub next_free: usize,
    pub chunk: [TraceObject; TraceBufferChunk::CHUNK_SIZE],
    pub seq: u32,
}

impl TraceBufferChunk {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        rt::destroy_array(&raw mut (*this).chunk as *mut TraceObject, rt::len(&raw const (*this).chunk));
    }
}

rt::forward!(TraceBufferChunk as Destroy<(), (), (), 0, 0, 0>: destroy(this: *mut Self) = Self::destroy);

impl TraceBufferChunk {
    #[inline]
    pub unsafe fn is_full(this: *const Self) -> bool { (*this).next_free == Self::CHUNK_SIZE }

    #[inline]
    pub unsafe fn get_event_at(this: *mut Self, index: usize) -> *mut TraceObject {
        (&raw mut (*this).chunk as *mut TraceObject).add(index)
    }

    #[inline]
    pub unsafe fn seq(this: *const Self) -> u32 { (*this).seq }

    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { (*this).next_free }

    pub const CHUNK_SIZE: usize = 64;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceBuffer {
    pub vptr: *const rt::Table,
}

impl TraceBuffer {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: rt::table!(TRACE_BUFFER_VTABLE) } }

    #[cfg(not(feature = "libv8.so"))]
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const TraceBufferVtable)).delete)(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {}

    pub const RING_BUFFER_CHUNKS: usize = 1024;
}

#[cfg(not(feature = "libv8.so"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceBufferVtable {
    pub destroy: unsafe fn(*mut TraceBuffer),
    pub delete: unsafe fn(*mut TraceBuffer),
    pub add_trace_event: unsafe fn(*mut TraceBuffer, *mut usize) -> *mut TraceObject,
    pub get_event_by_handle: unsafe fn(*mut TraceBuffer, usize) -> *mut TraceObject,
    pub flush: unsafe fn(*mut TraceBuffer) -> bool,
}

#[cfg(not(feature = "libv8.so"))]
pub static TRACE_BUFFER_VTABLE: rt::Const<(rt::VTable<TraceBufferVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TraceBufferVtable {
        destroy: TraceBuffer::destroy,
        delete: |p0| unsafe {
            TraceBuffer::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        add_trace_event: |p0, p1| rt::pure_virtual(),
        get_event_by_handle: |p0, p1| rt::pure_virtual(),
        flush: |p0| rt::pure_virtual(),
    },
},));

#[cfg(not(feature = "libv8.so"))]
rt::forward!(TraceBuffer as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

/// Options determines how the trace buffer stores data.
#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum TraceRecordMode {
    /// Record until the trace buffer is full.
    RECORD_UNTIL_FULL,
    /// Record until the user ends the trace. The trace buffer is a fixed size
    /// and we use it as a ring buffer during recording.
    RECORD_CONTINUOUSLY,
    /// Record until the trace buffer is full, but with a huge buffer size.
    RECORD_AS_MUCH_AS_POSSIBLE,
    /// Echo to console. Events are discarded.
    ECHO_TO_CONSOLE,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceConfig {
    pub record_mode: TraceRecordMode,
    pub bits: u8,
    pub included_categories: vector<string, allocator<string>>,
}

impl TraceConfig {
    #[inline(always)]
    pub unsafe fn enable_systrace_bit(&self) -> bool { rt::bits_get(&raw const self.bits, 0, 1) != 0 }

    #[inline(always)]
    pub unsafe fn set_enable_systrace(&mut self, value: bool) { rt::bits_set(&raw mut self.bits, 0, 1, value as u8) }

    #[inline(always)]
    pub unsafe fn enable_argument_filter_bit(&self) -> bool { rt::bits_get(&raw const self.bits, 1, 1) != 0 }

    #[inline(always)]
    pub unsafe fn set_enable_argument_filter(&mut self, value: bool) {
        rt::bits_set(&raw mut self.bits, 1, 1, value as u8)
    }
}

impl TraceConfig {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        vector::<string, allocator<string>>::destroy_2(&raw mut (*this).included_categories);
    }
}

rt::forward!(TraceConfig as Destroy<(), (), (), 0, 0, 0>: destroy(this: *mut Self) = Self::destroy);

impl TraceConfig {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            record_mode: TraceRecordMode::RECORD_UNTIL_FULL,
            bits: 0,
            included_categories: vector::<string, allocator<string>>::new(),
        }
    }

    #[inline]
    pub unsafe fn is_systrace_enabled(this: *const Self) -> bool { (*this).enable_systrace_bit() }

    #[inline]
    pub unsafe fn is_argument_filter_enabled(this: *const Self) -> bool { (*this).enable_argument_filter_bit() }
}

/// V8 Tracing controller default implementation.
///
/// Will become obsolete in Perfetto build
/// (v8_use_perfetto_json_export = true).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TracingController {
    pub base: v8_platform::TracingController,
    pub mutex: unique_ptr<Mutex, default_delete<Mutex>>,
    pub trace_config: unique_ptr<TraceConfig, default_delete<TraceConfig>>,
    pub recording: AtomicBool,
    pub observers: UnorderedSetTraceStateObserver,
    pub trace_buffer: unique_ptr<TraceBuffer, default_delete<TraceBuffer>>,
}

/// The pointer returned from get_category_group_enabled() points to a value with
/// zero or more of the following bits. Used in this class only. The
/// TRACE_EVENT macros should only use the value as a bool. These values must
/// be in sync with macro values in TraceEvent.h in Blink.
pub type TracingControllerCategoryGroupEnabledFlags = u32;
impl TracingController {
    /// Category group enabled for the recording mode.
    pub const ENABLED_FOR_RECORDING: TracingControllerCategoryGroupEnabledFlags = 1 << 0;
    /// Category group enabled by SetEventCallbackEnabled().
    pub const ENABLED_FOR_EVENT_CALLBACK: TracingControllerCategoryGroupEnabledFlags = 1 << 2;
    /// Category group enabled to export events to ETW.
    pub const ENABLED_FOR_ETW_EXPORT: TracingControllerCategoryGroupEnabledFlags = 1 << 3;

    #[cfg(not(feature = "libv8.so"))]
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const TracingControllerVtable)).delete)(this) }
}

#[cfg(not(feature = "libv8.so"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TracingControllerVtable {
    pub destroy: unsafe fn(*mut TracingController),
    pub delete: unsafe fn(*mut TracingController),
    pub get_category_group_enabled: unsafe fn(*mut TracingController, *const i8) -> *const u8,
    pub add_trace_event: unsafe fn(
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
        *mut unique_ptr<ConvertableToTraceFormat, default_delete<ConvertableToTraceFormat>>,
        u32,
    ) -> usize,
    pub add_trace_event_with_timestamp: unsafe fn(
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
        *mut unique_ptr<ConvertableToTraceFormat, default_delete<ConvertableToTraceFormat>>,
        u32,
        isize,
    ) -> usize,
    pub update_trace_event_duration: unsafe fn(*mut TracingController, *const u8, *const i8, usize),
    pub add_trace_state_observer: unsafe fn(*mut TracingController, *mut TraceStateObserver),
    pub remove_trace_state_observer: unsafe fn(*mut TracingController, *mut TraceStateObserver),
    pub current_timestamp_microseconds: unsafe fn(*mut TracingController) -> isize,
    pub current_cpu_timestamp_microseconds: unsafe fn(*mut TracingController) -> isize,
}

#[cfg(not(feature = "libv8.so"))]
pub static TRACING_CONTROLLER_VTABLE: rt::Const<(rt::VTable<TracingControllerVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TracingControllerVtable {
            destroy: TracingController::destroy,
            delete: |p0| unsafe {
                TracingController::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            get_category_group_enabled: TracingController::get_category_group_enabled,
            add_trace_event: TracingController::add_trace_event,
            add_trace_event_with_timestamp: TracingController::add_trace_event_with_timestamp,
            update_trace_event_duration: TracingController::update_trace_event_duration,
            add_trace_state_observer: TracingController::add_trace_state_observer,
            remove_trace_state_observer: TracingController::remove_trace_state_observer,
            current_timestamp_microseconds: TracingController::current_timestamp_microseconds,
            current_cpu_timestamp_microseconds: TracingController::current_cpu_timestamp_microseconds,
        },
    },));

#[cfg(not(feature = "libv8.so"))]
rt::forward!(TracingController as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

#[cfg(feature = "libv8.so")]
#[path = "../../embed/include/libplatform/v8_tracing.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
