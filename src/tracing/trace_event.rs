// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/tracing/trace-event.cc, src/tracing/trace-event.h

use crate::include::v8_platform::{ConvertableToTraceFormat, TracingController};
use crate::lib::memory::{default_delete, unique_ptr};
use crate::src::base::atomicops::relaxed_load_i8;
use crate::src::init::v8::V8;
use crate::src::tracing::traced_value::TracedValue;
#[cfg(feature = "tests")]
use crate::test_::shared::copies::src::tracing::trace_event;
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::src::tracing::trace_event::{
    set_trace_value_bool, set_trace_value_i16, set_trace_value_i8, set_trace_value_isize, set_trace_value_u16,
    set_trace_value_u32, set_trace_value_u8, set_trace_value_usize,
};
use rt::{Place as _, Ptr, Text as _};

// Include first to ensure that V8_USE_PERFETTO can be defined before use.

// This header file defines implementation details of how the trace macros in
// trace-event-no-perfetto.h collect and store trace events. Anything not
// implementation-specific should go in trace_macros_common.h instead of here.

/// The pointer returned from get_category_group_enabled() points to a
/// value with zero or more of the following bits. Used in this class only.
/// The TRACE_EVENT macros should only use the value as a bool.
/// These values must be in sync with macro values in trace_log.h in
/// chromium.
pub type CategoryGroupEnabledFlags = u32;
/// Category group enabled for the recording mode.
pub const ENABLED_FOR_RECORDING_CATEGORY_GROUP_ENABLED_FLAGS: CategoryGroupEnabledFlags = 1 << 0;
/// Category group enabled by SetEventCallbackEnabled().
pub const ENABLED_FOR_EVENT_CALLBACK_CATEGORY_GROUP_ENABLED_FLAGS: CategoryGroupEnabledFlags = 1 << 2;
/// Category group enabled to export events to ETW.
pub const ENABLED_FOR_ETW_EXPORT_CATEGORY_GROUP_ENABLED_FLAGS: CategoryGroupEnabledFlags = 1 << 3;

/// Specify these values when the corresponding argument of add_trace_event
/// is not used.
pub const ZERO_NUM_ARGS: i32 = 0;

pub const NO_ID: usize = 0;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceEventHelper {
    pub _empty: u8,
}

/// TraceID encapsulates an ID that can either be an integer or pointer.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceID {
    pub scope: Ptr<i8>,
    pub raw_id: usize,
}

impl TraceID {
    #[inline]
    pub unsafe fn new(raw_id: usize, flags: Ptr<u32>) -> Self { Self { scope: Ptr::null(), raw_id } }

    #[inline]
    pub unsafe fn new_u32(raw_id: u32, flags: Ptr<u32>) -> Self { Self { scope: Ptr::null(), raw_id: raw_id as usize } }

    #[inline]
    pub unsafe fn new_i32(raw_id: i32, flags: Ptr<u32>) -> Self { Self { scope: Ptr::null(), raw_id: raw_id as usize } }

    #[inline]
    pub unsafe fn raw_id(self) -> usize { self.raw_id }

    #[inline]
    pub unsafe fn scope(self) -> Ptr<i8> { self.scope }
}

/// Simple container for const char* that should be copied instead of retained.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceStringWithCopy {
    pub str_: Ptr<i8>,
}

impl TraceStringWithCopy {
    #[inline]
    pub unsafe fn new(str_: Ptr<i8>) -> Self { Self { str_ } }
}

#[cfg(not(feature = "libv8.so"))]
#[inline(always)]
pub unsafe fn add_trace_event_impl(
    phase: i8,
    category_group_enabled: Ptr<u8>,
    name: Ptr<i8>,
    scope: Ptr<i8>,
    id: usize,
    bind_id: usize,
    num_args: i32,
    arg_names: Ptr<Ptr<i8>>,
    arg_types: Ptr<u8>,
    arg_values: Ptr<usize>,
    flags: u32,
) -> usize {
    let mut arg_convertables =
        rt::room!([unique_ptr<ConvertableToTraceFormat, default_delete<ConvertableToTraceFormat>>; 2]);
    rt::construct_array(
        arg_convertables.p().cast::<unique_ptr<ConvertableToTraceFormat, default_delete<ConvertableToTraceFormat>>>(),
        rt::len(arg_convertables.p()),
        |e_1| *e_1.m() = unique_ptr::<ConvertableToTraceFormat, default_delete<ConvertableToTraceFormat>>::new(),
    );
    let _arg_convertables = rt::guard(arg_convertables.p());
    if num_args > 0 && *arg_types.add(0) == 8 {
        arg_convertables[0].reset::<(), (), (), ()>(Ptr::new(*arg_values.add(0) as *mut ConvertableToTraceFormat));
    }
    if num_args > 1 && *arg_types.add(1) == 8 {
        arg_convertables[1].reset::<(), (), (), ()>(Ptr::new(*arg_values.add(1) as *mut ConvertableToTraceFormat));
    }
    rt::dcheck!(num_args <= 2);
    let controller = TraceEventHelper::get_tracing_controller();
    controller.dyn_add_trace_event(
        phase,
        category_group_enabled,
        name,
        scope,
        id,
        bind_id,
        num_args,
        arg_names,
        arg_types,
        arg_values,
        arg_convertables.p().cast(),
        flags,
    )
}

#[cfg(not(feature = "libv8.so"))]
#[inline(always)]
pub unsafe fn add_trace_event_with_timestamp_impl(
    phase: i8,
    category_group_enabled: Ptr<u8>,
    name: Ptr<i8>,
    scope: Ptr<i8>,
    id: usize,
    bind_id: usize,
    num_args: i32,
    arg_names: Ptr<Ptr<i8>>,
    arg_types: Ptr<u8>,
    arg_values: Ptr<usize>,
    flags: u32,
    timestamp: isize,
) -> usize {
    let mut arg_convertables =
        rt::room!([unique_ptr<ConvertableToTraceFormat, default_delete<ConvertableToTraceFormat>>; 2]);
    rt::construct_array(
        arg_convertables.p().cast::<unique_ptr<ConvertableToTraceFormat, default_delete<ConvertableToTraceFormat>>>(),
        rt::len(arg_convertables.p()),
        |e_1| *e_1.m() = unique_ptr::<ConvertableToTraceFormat, default_delete<ConvertableToTraceFormat>>::new(),
    );
    let _arg_convertables = rt::guard(arg_convertables.p());
    if num_args > 0 && *arg_types.add(0) == 8 {
        arg_convertables[0].reset::<(), (), (), ()>(Ptr::new(*arg_values.add(0) as *mut ConvertableToTraceFormat));
    }
    if num_args > 1 && *arg_types.add(1) == 8 {
        arg_convertables[1].reset::<(), (), (), ()>(Ptr::new(*arg_values.add(1) as *mut ConvertableToTraceFormat));
    }
    rt::dcheck!(num_args <= 2);
    let controller = TraceEventHelper::get_tracing_controller();
    controller.dyn_add_trace_event_with_timestamp(
        phase,
        category_group_enabled,
        name,
        scope,
        id,
        bind_id,
        num_args,
        arg_names,
        arg_types,
        arg_values,
        arg_convertables.p().cast(),
        flags,
        timestamp,
    )
}

#[cfg(feature = "unittests")]
rt::forward!(bool as SetTraceValue: set_trace_value(arg: Self, type_: Ptr<u8>, value: Ptr<usize>) = set_trace_value_bool);
#[cfg(feature = "tests")]
rt::forward!(i32 as SetTraceValue: set_trace_value(arg: Self, type_: Ptr<u8>, value: Ptr<usize>) = trace_event::set_trace_value);
#[cfg(feature = "unittests")]
rt::forward!(isize as SetTraceValue: set_trace_value(arg: Self, type_: Ptr<u8>, value: Ptr<usize>) = set_trace_value_isize);
#[cfg(feature = "unittests")]
rt::forward!(i16 as SetTraceValue: set_trace_value(arg: Self, type_: Ptr<u8>, value: Ptr<usize>) = set_trace_value_i16);
#[cfg(feature = "unittests")]
rt::forward!(i8 as SetTraceValue: set_trace_value(arg: Self, type_: Ptr<u8>, value: Ptr<usize>) = set_trace_value_i8);
#[cfg(feature = "unittests")]
rt::forward!(u8 as SetTraceValue: set_trace_value(arg: Self, type_: Ptr<u8>, value: Ptr<usize>) = set_trace_value_u8);
#[cfg(feature = "unittests")]
rt::forward!(u32 as SetTraceValue: set_trace_value(arg: Self, type_: Ptr<u8>, value: Ptr<usize>) = set_trace_value_u32);
#[cfg(feature = "unittests")]
rt::forward!(usize as SetTraceValue: set_trace_value(arg: Self, type_: Ptr<u8>, value: Ptr<usize>) = set_trace_value_usize);
#[cfg(feature = "unittests")]
rt::forward!(u16 as SetTraceValue: set_trace_value(arg: Self, type_: Ptr<u8>, value: Ptr<usize>) = set_trace_value_u16);

#[inline(always)]
pub unsafe fn set_trace_value(arg: f64, type_: Ptr<u8>, value: Ptr<usize>) {
    *type_.m() = 4;
    *value.m() = 0;
    value.cast::<f64>().write_unaligned(arg);
}

rt::forward!(f64 as SetTraceValueStr: set_trace_value(arg: Self, type_: Ptr<u8>, value: Ptr<usize>) = set_trace_value);

#[inline(always)]
pub unsafe fn set_trace_value_void(arg: Ptr<rt::c_void>, type_: Ptr<u8>, value: Ptr<usize>) {
    *type_.m() = 5;
    *value.m() = 0;
    value.cast::<Ptr<rt::c_void>>().write_unaligned(arg);
}

rt::forward!(Ptr<rt::c_void> as SetTraceValueStr: set_trace_value(arg: Self, type_: Ptr<u8>, value: Ptr<usize>) = set_trace_value_void);

#[inline(always)]
pub unsafe fn set_trace_value_str(arg: Ptr<i8>, type_: Ptr<u8>, value: Ptr<usize>) {
    *type_.m() = 6;
    *value.m() = 0;
    value.cast::<Ptr<i8>>().write_unaligned(arg);
}

rt::forward!(Ptr<i8> as SetTraceValueStr: set_trace_value(arg: Self, type_: Ptr<u8>, value: Ptr<usize>) = set_trace_value_str);

#[inline(always)]
pub unsafe fn set_trace_value_trace_string_with_copy(arg: Ptr<TraceStringWithCopy>, type_: Ptr<u8>, value: Ptr<usize>) {
    *type_.m() = 7;
    *value.m() = 0;
    const { assert!(size_of::<TraceStringWithCopy>() <= size_of::<usize>()) };
    rt::memcpy_inline(value.cast::<rt::c_void>(), arg.cast::<rt::c_void>(), size_of::<TraceStringWithCopy>());
}

rt::forward!(Ptr<TraceStringWithCopy> as SetTraceValueStr: set_trace_value(arg: Self, type_: Ptr<u8>, value: Ptr<usize>) = set_trace_value_trace_string_with_copy);

#[inline(always)]
pub unsafe fn set_trace_value_convertable_to_trace_format(
    convertable_value: Ptr<ConvertableToTraceFormat>,
    type_: Ptr<u8>,
    value: Ptr<usize>,
) {
    *type_.m() = 8;
    *value.m() = convertable_value.raw() as usize;
}

rt::forward!(Ptr<ConvertableToTraceFormat> as SetTraceValueStr: set_trace_value(convertable_value: Self, type_: Ptr<u8>, value: Ptr<usize>) = set_trace_value_convertable_to_trace_format);

#[inline(always)]
pub unsafe fn set_trace_value_unique_ptr<T: Copy>(
    mut ptr: unique_ptr<T, default_delete<T>>,
    type_: Ptr<u8>,
    value: Ptr<usize>,
) where
    unique_ptr<T, default_delete<T>>: rt::Destroy,
{
    let _ptr = rt::guard(ptr.p());
    set_trace_value_convertable_to_trace_format(ptr.release().cast(), type_, value);
}

// These add_trace_event template
// function is defined here instead of in the macro, because the arg_values
// could be temporary objects, such as std::string. In order to store
// pointers to the internal c_str and pass through to the tracing API,
// the arg_values must live throughout these procedures.

#[inline(always)]
pub unsafe fn add_trace_event(
    phase: i8,
    category_group_enabled: Ptr<u8>,
    name: Ptr<i8>,
    scope: Ptr<i8>,
    id: usize,
    bind_id: usize,
    flags: u32,
) -> usize {
    add_trace_event_impl(
        phase,
        category_group_enabled,
        name,
        scope,
        id,
        bind_id,
        ZERO_NUM_ARGS,
        Ptr::null(),
        Ptr::null(),
        Ptr::null(),
        flags,
    )
}

pub trait SetTraceValue: Sized {
    unsafe fn set_trace_value(arg: Self, type_: Ptr<u8>, value: Ptr<usize>);
}

pub trait SetTraceValueStr: Sized {
    unsafe fn set_trace_value(arg: Self, type_: Ptr<u8>, value: Ptr<usize>);
}

#[inline(always)]
pub unsafe fn add_trace_event_with_arg1_name<T: Copy>(
    phase: i8,
    category_group_enabled: Ptr<u8>,
    name: Ptr<i8>,
    scope: Ptr<i8>,
    id: usize,
    bind_id: usize,
    flags: u32,
    mut arg1_name: Ptr<i8>,
    arg1_val: T,
) -> usize
where
    T: SetTraceValue,
{
    let num_args: i32 = 1;
    let mut arg_type: u8 = 0;
    let mut arg_value: usize = 0;
    <T as SetTraceValue>::set_trace_value(arg1_val, arg_type.p(), arg_value.p());
    add_trace_event_impl(
        phase,
        category_group_enabled,
        name,
        scope,
        id,
        bind_id,
        num_args,
        arg1_name.p(),
        arg_type.p(),
        arg_value.p(),
        flags,
    )
}

#[inline(always)]
pub unsafe fn add_trace_event_with_arg1_name_3<T: Copy, U: Copy>(
    phase: i8,
    category_group_enabled: Ptr<u8>,
    name: Ptr<i8>,
    scope: Ptr<i8>,
    id: usize,
    bind_id: usize,
    flags: u32,
    mut arg1_name: Ptr<i8>,
    arg1_val: Ptr<T>,
) -> usize
where
    Ptr<U>: SetTraceValueStr,
{
    let num_args: i32 = 1;
    let mut arg_type: u8 = 0;
    let mut arg_value: usize = 0;
    <Ptr<U> as SetTraceValueStr>::set_trace_value(arg1_val.cast(), arg_type.p(), arg_value.p());
    add_trace_event_impl(
        phase,
        category_group_enabled,
        name,
        scope,
        id,
        bind_id,
        num_args,
        arg1_name.p(),
        arg_type.p(),
        arg_value.p(),
        flags,
    )
}

#[inline(always)]
pub unsafe fn add_trace_event_with_arg1_name_2<T: Copy>(
    phase: i8,
    category_group_enabled: Ptr<u8>,
    name: Ptr<i8>,
    scope: Ptr<i8>,
    id: usize,
    bind_id: usize,
    flags: u32,
    mut arg1_name: Ptr<i8>,
    arg1_val: T,
) -> usize
where
    T: SetTraceValueStr,
{
    let num_args: i32 = 1;
    let mut arg_type: u8 = 0;
    let mut arg_value: usize = 0;
    <T as SetTraceValueStr>::set_trace_value(arg1_val, arg_type.p(), arg_value.p());
    add_trace_event_impl(
        phase,
        category_group_enabled,
        name,
        scope,
        id,
        bind_id,
        num_args,
        arg1_name.p(),
        arg_type.p(),
        arg_value.p(),
        flags,
    )
}

#[inline(always)]
pub unsafe fn add_trace_event_with_arg1_name_traced_value(
    phase: i8,
    category_group_enabled: Ptr<u8>,
    name: Ptr<i8>,
    scope: Ptr<i8>,
    id: usize,
    bind_id: usize,
    flags: u32,
    mut arg1_name: Ptr<i8>,
    arg1_val: Ptr<unique_ptr<TracedValue, default_delete<TracedValue>>>,
) -> usize {
    let num_args: i32 = 1;
    let mut arg_type: u8 = 0;
    let mut arg_value: usize = 0;
    set_trace_value_unique_ptr(unique_ptr::new_move(arg1_val), arg_type.p(), arg_value.p());
    add_trace_event_impl(
        phase,
        category_group_enabled,
        name,
        scope,
        id,
        bind_id,
        num_args,
        arg1_name.p(),
        arg_type.p(),
        arg_value.p(),
        flags,
    )
}

#[inline(always)]
pub unsafe fn add_trace_event_with_timestamp(
    phase: i8,
    category_group_enabled: Ptr<u8>,
    name: Ptr<i8>,
    scope: Ptr<i8>,
    id: usize,
    bind_id: usize,
    flags: u32,
    timestamp: isize,
) -> usize {
    add_trace_event_with_timestamp_impl(
        phase,
        category_group_enabled,
        name,
        scope,
        id,
        bind_id,
        ZERO_NUM_ARGS,
        Ptr::null(),
        Ptr::null(),
        Ptr::null(),
        flags,
        timestamp,
    )
}

/// Used by TRACE_EVENTx macros. Do not use directly.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScopedTracer {
    pub p_data: Ptr<ScopedTracerData>,
    pub data: ScopedTracerData,
}

/// This Data struct workaround is to avoid initializing all the members
/// in Data during construction of this object, since this object is always
/// constructed, even when tracing is disabled. If the members of Data were
/// members of this class instead, compiler warnings occur about potential
/// uninitialized accesses.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScopedTracerData {
    pub category_group_enabled: Ptr<u8>,
    pub name: Ptr<i8>,
    pub event_handle: usize,
}

impl ScopedTracer {
    /// Note: members of data intentionally left uninitialized. See Initialize.
    #[inline]
    pub unsafe fn new() -> Self { Self { p_data: Ptr::null(), data: rt::room!(ScopedTracerData) } }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn destroy(&self) {
        if !self.p_data.is_null() && relaxed_load_i8(self.data.category_group_enabled.raw() as *const i8) != 0 {
            TraceEventHelper::get_tracing_controller().dyn_update_trace_event_duration(
                self.data.category_group_enabled,
                self.data.name,
                self.data.event_handle,
            );
        }
    }

    #[inline]
    pub unsafe fn initialize(&self, category_group_enabled: Ptr<u8>, name: Ptr<i8>, event_handle: usize) {
        self.m().data.category_group_enabled = category_group_enabled;
        self.m().data.name = name;
        self.m().data.event_handle = event_handle;
        self.m().p_data = self.data.p();
    }
}

impl rt::Destroy for ScopedTracer {
    #[inline(always)]
    unsafe fn destroy(this: *mut ScopedTracer) { ScopedTracer::destroy(&*this) }
}

#[cfg(not(feature = "libv8.so"))]
impl TraceEventHelper {
    pub unsafe fn get_tracing_controller() -> Ptr<TracingController> {
        V8::get_current_platform().get_tracing_controller()
    }
}

#[cfg(feature = "libv8.so")]
#[path = "../../embed/src/tracing/trace_event.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
