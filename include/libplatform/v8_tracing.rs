// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/libplatform/v8-tracing.h

use std::ptr;
use crate::include::v8_platform;
use crate::include::v8_platform::{ConvertableToTraceFormat, TraceStateObserver};
use crate::lib::atomic::AtomicBool;
use crate::lib::memory::{allocator, default_delete, unique_ptr};
use crate::lib::string::string;
use crate::lib::unordered_set::UnorderedSetTraceStateObserver;
use crate::lib::vector::vector;
use crate::src::base::platform::mutex::Mutex;
use rt::{Place as _, Ptr, Text as _};

pub const TRACE_MAX_NUM_ARGS: i32 = 2;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceObject {
    pub pid: i32,
    pub tid: i32,
    pub phase: i8,
    pub name: Ptr<i8>,
    pub scope: Ptr<i8>,
    pub category_enabled_flag: Ptr<u8>,
    pub id: usize,
    pub bind_id: usize,
    pub num_args: i32,
    pub arg_names: [Ptr<i8>; TRACE_MAX_NUM_ARGS as usize],
    pub arg_types: [u8; TRACE_MAX_NUM_ARGS as usize],
    pub arg_values: [ArgValue; TRACE_MAX_NUM_ARGS as usize],
    pub arg_convertables:
        [unique_ptr<ConvertableToTraceFormat, default_delete<ConvertableToTraceFormat>>; TRACE_MAX_NUM_ARGS as usize],
    pub parameter_copy_storage: Ptr<i8>,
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
    pub unsafe fn as_int(&self) -> Ptr<isize> { Ptr::new(&raw const self.as_uint as *mut isize) }

    #[inline(always)]
    pub unsafe fn as_double(&self) -> Ptr<f64> { Ptr::new(&raw const self.as_uint as *mut f64) }

    #[inline(always)]
    pub unsafe fn as_pointer(&self) -> Ptr<Ptr<rt::c_void>> {
        Ptr::new(&raw const self.as_uint as *mut Ptr<rt::c_void>)
    }

    #[inline(always)]
    pub unsafe fn as_string(&self) -> Ptr<Ptr<i8>> { Ptr::new(&raw const self.as_uint as *mut Ptr<i8>) }
}

impl TraceObject {
    #[inline]
    pub unsafe fn construct(&self) {
        self.m().num_args = 0;
        rt::construct_array(
            self.arg_convertables
                .p()
                .cast::<unique_ptr<ConvertableToTraceFormat, default_delete<ConvertableToTraceFormat>>>(),
            rt::len(self.arg_convertables.p()),
            |e_1| *e_1.m() = unique_ptr::<ConvertableToTraceFormat, default_delete<ConvertableToTraceFormat>>::new(),
        );
        self.m().parameter_copy_storage = Ptr::null();
    }

    #[inline]
    pub unsafe fn pid(&self) -> i32 { self.pid }

    #[inline]
    pub unsafe fn tid(&self) -> i32 { self.tid }

    #[inline]
    pub unsafe fn phase(&self) -> i8 { self.phase }

    #[inline]
    pub unsafe fn category_enabled_flag(&self) -> Ptr<u8> { self.category_enabled_flag }

    #[inline]
    pub unsafe fn name(&self) -> Ptr<i8> { self.name }

    #[inline]
    pub unsafe fn scope(&self) -> Ptr<i8> { self.scope }

    #[inline]
    pub unsafe fn id(&self) -> usize { self.id }

    #[inline]
    pub unsafe fn bind_id(&self) -> usize { self.bind_id }

    #[inline]
    pub unsafe fn num_args(&self) -> i32 { self.num_args }

    #[inline]
    pub unsafe fn arg_names(&self) -> Ptr<Ptr<i8>> { self.arg_names.p().cast() }

    #[inline]
    pub unsafe fn arg_types(&self) -> Ptr<u8> { self.arg_types.p().cast() }

    #[inline]
    pub unsafe fn arg_values(&self) -> Ptr<ArgValue> { self.arg_values.p().cast() }

    #[inline]
    pub unsafe fn arg_convertables(
        &self,
    ) -> Ptr<unique_ptr<ConvertableToTraceFormat, default_delete<ConvertableToTraceFormat>>> {
        self.arg_convertables.p().cast()
    }

    #[inline]
    pub unsafe fn flags(&self) -> u32 { self.flags }

    #[inline]
    pub unsafe fn ts(&self) -> isize { self.ts }

    #[inline]
    pub unsafe fn tts(&self) -> isize { self.tts }

    #[inline]
    pub unsafe fn duration(&self) -> usize { self.duration }

    #[inline]
    pub unsafe fn cpu_duration(&self) -> usize { self.cpu_duration }
}

impl rt::Destroy for TraceObject {
    #[inline(always)]
    unsafe fn destroy(this: *mut TraceObject) { TraceObject::destroy(&*this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceWriter {
    pub vptr: Ptr<rt::Table>,
}

impl TraceWriter {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: Ptr::new(rt::table!(TRACE_WRITER_VTABLE)) } }

    #[cfg(not(feature = "libv8.so"))]
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<TraceWriterVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) {}

    #[cfg(not(feature = "libv8.so"))]
    #[inline(always)]
    pub unsafe fn append_trace_event(&self, trace_event: Ptr<TraceObject>) {
        ((*self.p().cast::<Ptr<TraceWriterVtable>>()).append_trace_event)(self.p().raw(), trace_event.raw())
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline(always)]
    pub unsafe fn flush(&self) { ((*self.p().cast::<Ptr<TraceWriterVtable>>()).flush)(self.p().raw()) }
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
    type_info: ptr::null(),
    slots: TraceWriterVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        append_trace_event: |p0, p1| rt::pure_virtual(),
        flush: |p0| rt::pure_virtual(),
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceBufferChunk {
    pub next_free: usize,
    pub chunk: [TraceObject; TraceBufferChunk::CHUNK_SIZE],
    pub seq: u32,
}

impl TraceBufferChunk {
    #[inline]
    pub unsafe fn destroy(&self) { rt::destroy_array(self.chunk.p().cast::<TraceObject>(), rt::len(self.chunk.p())); }

    #[inline]
    pub unsafe fn is_full(&self) -> bool { self.next_free == Self::CHUNK_SIZE }

    #[inline]
    pub unsafe fn get_event_at(&self, index: usize) -> Ptr<TraceObject> {
        self.chunk.p().cast::<TraceObject>().add(index)
    }

    #[inline]
    pub unsafe fn seq(&self) -> u32 { self.seq }

    #[inline]
    pub unsafe fn size(&self) -> usize { self.next_free }

    pub const CHUNK_SIZE: usize = 64;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceBuffer {
    pub vptr: Ptr<rt::Table>,
}

impl TraceBuffer {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: Ptr::new(rt::table!(TRACE_BUFFER_VTABLE)) } }

    #[cfg(not(feature = "libv8.so"))]
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<TraceBufferVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) {}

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
    type_info: ptr::null(),
    slots: TraceBufferVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        add_trace_event: |p0, p1| rt::pure_virtual(),
        get_event_by_handle: |p0, p1| rt::pure_virtual(),
        flush: |p0| rt::pure_virtual(),
    },
},));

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
    pub unsafe fn set_enable_systrace(&self, value: bool) {
        rt::bits_set((&raw const self.bits).cast_mut(), 0, 1, value as u8)
    }

    #[inline(always)]
    pub unsafe fn enable_argument_filter_bit(&self) -> bool { rt::bits_get(&raw const self.bits, 1, 1) != 0 }

    #[inline(always)]
    pub unsafe fn set_enable_argument_filter(&self, value: bool) {
        rt::bits_set((&raw const self.bits).cast_mut(), 1, 1, value as u8)
    }
}

impl TraceConfig {
    #[inline]
    pub unsafe fn destroy(&self) { self.included_categories.destroy_2(); }

    #[inline]
    pub unsafe fn new() -> Self {
        Self { record_mode: TraceRecordMode::RECORD_UNTIL_FULL, bits: 0, included_categories: vector::new() }
    }

    #[inline]
    pub unsafe fn is_systrace_enabled(&self) -> bool { self.enable_systrace_bit() }

    #[inline]
    pub unsafe fn is_argument_filter_enabled(&self) -> bool { self.enable_argument_filter_bit() }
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

rt::derives!(TracingController, base: v8_platform::TracingController);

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
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<TracingControllerVtable>>()).delete)(self.p().raw()) }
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
        *mut Ptr<i8>,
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
        *mut Ptr<i8>,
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
        type_info: ptr::null(),
        slots: TracingControllerVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            get_category_group_enabled: |p0, p1| unsafe {
                (*p0).get_category_group_enabled(Ptr::new(p1)).raw() as *const u8
            },
            add_trace_event: |p0, p1, p2, p3, p4, p5, p6, p7, p8, p9, p10, p11, p12| unsafe {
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
            },
            add_trace_event_with_timestamp: |p0, p1, p2, p3, p4, p5, p6, p7, p8, p9, p10, p11, p12, p13| unsafe {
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
            },
            update_trace_event_duration: |p0, p1, p2, p3| unsafe {
                (*p0).update_trace_event_duration(Ptr::new(p1), Ptr::new(p2), p3)
            },
            add_trace_state_observer: |p0, p1| unsafe { (*p0).add_trace_state_observer(Ptr::new(p1)) },
            remove_trace_state_observer: |p0, p1| unsafe { (*p0).remove_trace_state_observer(Ptr::new(p1)) },
            current_timestamp_microseconds: |p0| unsafe { (*p0).current_timestamp_microseconds() },
            current_cpu_timestamp_microseconds: |p0| unsafe { (*p0).current_cpu_timestamp_microseconds() },
        },
    },));

#[cfg(feature = "libv8.so")]
#[path = "../../embed/include/libplatform/v8_tracing.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
