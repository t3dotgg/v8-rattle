// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/tracing/trace-event.cc, src/tracing/trace-event.h

use crate::include::v8_platform::{ConvertableToTraceFormat, Platform_vtable, TracingController, TracingController_vtable};
use crate::lib::__memory::unique_ptr::{
    __Cr_default_delete_b7b17, __Cr_unique_ptr_3dab3, unique_ptr_ConvertableToTraceFormat, unique_ptr_TracedValue,
};
use crate::src::base::atomicops::Relaxed_Load_i8;
use crate::src::init::v8::V8;
use crate::src::tracing::traced_value::TracedValue;
#[cfg(feature = "tests")]
use crate::test_::shared::copies::src::tracing::trace_event::SetTraceValue_i32;

impl TraceEventHelper {
    pub unsafe fn GetTracingController() -> *mut TracingController {
        let this_1 = V8::GetCurrentPlatform();
        ((**(this_1 as *const *const Platform_vtable)).GetTracingController)(this_1)
    }
}

// Include first to ensure that V8_USE_PERFETTO can be defined before use.

// This header file defines implementation details of how the trace macros in
// trace-event-no-perfetto.h collect and store trace events. Anything not
// implementation-specific should go in trace_macros_common.h instead of here.

/// The pointer returned from GetCategoryGroupEnabled() points to a
/// value with zero or more of the following bits. Used in this class only.
/// The TRACE_EVENT macros should only use the value as a bool.
/// These values must be in sync with macro values in trace_log.h in
/// chromium.
pub type CategoryGroupEnabledFlags = u32;
/// Category group enabled for the recording mode.
pub const kEnabledForRecording_CategoryGroupEnabledFlags: CategoryGroupEnabledFlags = 1 << 0;
/// Category group enabled by SetEventCallbackEnabled().
pub const kEnabledForEventCallback_CategoryGroupEnabledFlags: CategoryGroupEnabledFlags = 1 << 2;
/// Category group enabled to export events to ETW.
pub const kEnabledForETWExport_CategoryGroupEnabledFlags: CategoryGroupEnabledFlags = 1 << 3;

/// Specify these values when the corresponding argument of AddTraceEvent
/// is not used.
pub const kZeroNumArgs: i32 = 0;

pub const kNoId: usize = 0;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceEventHelper {
    pub _empty: u8,
}

/// TraceID encapsulates an ID that can either be an integer or pointer.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceID {
    pub scope_: *const i8,
    pub raw_id_: usize,
}

impl TraceID {
    #[inline]
    pub unsafe fn new_usize(raw_id: usize, flags: *mut u32) -> Self {
        Self { scope_: std::ptr::null::<i8>(), raw_id_: raw_id }
    }

    #[inline]
    pub unsafe fn new_u32(raw_id: u32, flags: *mut u32) -> Self {
        Self { scope_: std::ptr::null::<i8>(), raw_id_: raw_id as usize }
    }

    #[inline]
    pub unsafe fn new(raw_id: i32, flags: *mut u32) -> Self {
        Self { scope_: std::ptr::null::<i8>(), raw_id_: raw_id as usize }
    }

    #[inline]
    pub unsafe fn raw_id(self) -> usize { self.raw_id_ }

    #[inline]
    pub unsafe fn scope(self) -> *const i8 { self.scope_ }
}

/// Simple container for const char* that should be copied instead of retained.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceStringWithCopy {
    pub str_: *const i8,
}

impl TraceStringWithCopy {
    #[inline]
    pub unsafe fn new(str_: *const i8) -> Self { Self { str_ } }
}

#[inline(always)]
pub unsafe fn AddTraceEventImpl(
    phase: i8,
    category_group_enabled: *const u8,
    name: *const i8,
    scope: *const i8,
    id: usize,
    bind_id: usize,
    num_args: i32,
    arg_names: *mut *const i8,
    arg_types: *const u8,
    arg_values: *const usize,
    flags: u32,
) -> usize {
    let mut arg_convertables = rt::room!([unique_ptr_ConvertableToTraceFormat; 2]);
    rt::construct_array(
        &raw mut arg_convertables as *mut unique_ptr_ConvertableToTraceFormat,
        rt::len(&raw const arg_convertables),
        |e_1| *e_1 = unique_ptr_ConvertableToTraceFormat::new_157(),
    );
    let _arg_convertables = rt::guard(&raw mut arg_convertables);
    if num_args > 0 && *arg_types.add(0) == 8 {
        unique_ptr_ConvertableToTraceFormat::reset_ConvertableToTraceFormat_ptr(
            &raw mut arg_convertables[0],
            *arg_values.add(0) as *mut ConvertableToTraceFormat,
        );
    }
    if num_args > 1 && *arg_types.add(1) == 8 {
        unique_ptr_ConvertableToTraceFormat::reset_ConvertableToTraceFormat_ptr(
            &raw mut arg_convertables[1],
            *arg_values.add(1) as *mut ConvertableToTraceFormat,
        );
    }
    let controller = TraceEventHelper::GetTracingController();
    ((**(controller as *const *const TracingController_vtable)).AddTraceEvent)(
        controller,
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
        &raw mut arg_convertables as *mut unique_ptr_ConvertableToTraceFormat,
        flags,
    )
}

#[inline(always)]
pub unsafe fn AddTraceEventWithTimestampImpl(
    phase: i8,
    category_group_enabled: *const u8,
    name: *const i8,
    scope: *const i8,
    id: usize,
    bind_id: usize,
    num_args: i32,
    arg_names: *mut *const i8,
    arg_types: *const u8,
    arg_values: *const usize,
    flags: u32,
    timestamp: isize,
) -> usize {
    let mut arg_convertables = rt::room!([unique_ptr_ConvertableToTraceFormat; 2]);
    rt::construct_array(
        &raw mut arg_convertables as *mut unique_ptr_ConvertableToTraceFormat,
        rt::len(&raw const arg_convertables),
        |e_1| *e_1 = unique_ptr_ConvertableToTraceFormat::new_157(),
    );
    let _arg_convertables = rt::guard(&raw mut arg_convertables);
    if num_args > 0 && *arg_types.add(0) == 8 {
        unique_ptr_ConvertableToTraceFormat::reset_ConvertableToTraceFormat_ptr(
            &raw mut arg_convertables[0],
            *arg_values.add(0) as *mut ConvertableToTraceFormat,
        );
    }
    if num_args > 1 && *arg_types.add(1) == 8 {
        unique_ptr_ConvertableToTraceFormat::reset_ConvertableToTraceFormat_ptr(
            &raw mut arg_convertables[1],
            *arg_values.add(1) as *mut ConvertableToTraceFormat,
        );
    }
    let controller = TraceEventHelper::GetTracingController();
    ((**(controller as *const *const TracingController_vtable)).AddTraceEventWithTimestamp)(
        controller,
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
        &raw mut arg_convertables as *mut unique_ptr_ConvertableToTraceFormat,
        flags,
        timestamp,
    )
}

#[inline(always)]
pub unsafe fn SetTraceValue(arg: f64, type_: *mut u8, value: *mut usize) {
    *type_ = 4;
    *value = 0;
    (value as *mut f64).write_unaligned(arg);
}

#[inline(always)]
pub unsafe fn SetTraceValue_void_ptr(arg: *const rt::c_void, type_: *mut u8, value: *mut usize) {
    *type_ = 5;
    *value = 0;
    (value as *mut *const rt::c_void).write_unaligned(arg);
}

#[inline(always)]
pub unsafe fn SetTraceValue_i8_ptr(arg: *const i8, type_: *mut u8, value: *mut usize) {
    *type_ = 6;
    *value = 0;
    (value as *mut *const i8).write_unaligned(arg);
}

#[inline(always)]
pub unsafe fn SetTraceValue_TraceStringWithCopy_ref(
    arg: *const TraceStringWithCopy,
    type_: *mut u8,
    value: *mut usize,
) {
    *type_ = 7;
    *value = 0;
    const { assert!(size_of::<TraceStringWithCopy>() <= size_of::<usize>()) };
    rt::memcpy_inline(value as *mut rt::c_void, arg as *const rt::c_void, size_of::<TraceStringWithCopy>());
}

#[inline(always)]
pub unsafe fn SetTraceValue_ConvertableToTraceFormat_ptr(
    convertable_value: *mut ConvertableToTraceFormat,
    type_: *mut u8,
    value: *mut usize,
) {
    *type_ = 8;
    *value = convertable_value as usize;
}

#[inline(always)]
pub unsafe fn SetTraceValue_T<T: Copy>(
    mut ptr: __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>,
    type_: *mut u8,
    value: *mut usize,
) where
    __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>: rt::Destroy,
{
    let _ptr = rt::guard(&raw mut ptr);
    SetTraceValue_ConvertableToTraceFormat_ptr(
        __Cr_unique_ptr_3dab3::<T, __Cr_default_delete_b7b17<T>>::release(&raw mut ptr)
            as *mut ConvertableToTraceFormat,
        type_,
        value,
    );
}

// These AddTraceEvent template
// function is defined here instead of in the macro, because the arg_values
// could be temporary objects, such as std::string. In order to store
// pointers to the internal c_str and pass through to the tracing API,
// the arg_values must live throughout these procedures.

#[inline(always)]
pub unsafe fn AddTraceEvent(
    phase: i8,
    category_group_enabled: *const u8,
    name: *const i8,
    scope: *const i8,
    id: usize,
    bind_id: usize,
    flags: u32,
) -> usize {
    AddTraceEventImpl(
        phase,
        category_group_enabled,
        name,
        scope,
        id,
        bind_id,
        kZeroNumArgs,
        std::ptr::null_mut::<*const i8>(),
        std::ptr::null::<u8>(),
        std::ptr::null::<usize>(),
        flags,
    )
}

#[cfg(feature = "tests")]
#[inline(always)]
pub unsafe fn AddTraceEvent_i8_ptr(
    phase: i8,
    category_group_enabled: *const u8,
    name: *const i8,
    scope: *const i8,
    id: usize,
    bind_id: usize,
    flags: u32,
    mut arg1_name: *const i8,
    arg1_val: i32,
) -> usize {
    let num_args: i32 = 1;
    let mut arg_type: u8 = 0;
    let mut arg_value: usize = 0;
    SetTraceValue_i32(arg1_val, &raw mut arg_type, &raw mut arg_value);
    AddTraceEventImpl(
        phase,
        category_group_enabled,
        name,
        scope,
        id,
        bind_id,
        num_args,
        &raw mut arg1_name,
        &raw const arg_type,
        &raw const arg_value,
        flags,
    )
}

#[inline(always)]
pub unsafe fn AddTraceEvent_unique_ptr_TracedValue(
    phase: i8,
    category_group_enabled: *const u8,
    name: *const i8,
    scope: *const i8,
    id: usize,
    bind_id: usize,
    flags: u32,
    mut arg1_name: *const i8,
    arg1_val: *mut unique_ptr_TracedValue,
) -> usize {
    let num_args: i32 = 1;
    let mut arg_type: u8 = 0;
    let mut arg_value: usize = 0;
    SetTraceValue_T::<TracedValue>(unique_ptr_TracedValue::new(arg1_val), &raw mut arg_type, &raw mut arg_value);
    AddTraceEventImpl(
        phase,
        category_group_enabled,
        name,
        scope,
        id,
        bind_id,
        num_args,
        &raw mut arg1_name,
        &raw const arg_type,
        &raw const arg_value,
        flags,
    )
}

#[inline(always)]
pub unsafe fn AddTraceEventWithTimestamp(
    phase: i8,
    category_group_enabled: *const u8,
    name: *const i8,
    scope: *const i8,
    id: usize,
    bind_id: usize,
    flags: u32,
    timestamp: isize,
) -> usize {
    AddTraceEventWithTimestampImpl(
        phase,
        category_group_enabled,
        name,
        scope,
        id,
        bind_id,
        kZeroNumArgs,
        std::ptr::null_mut::<*const i8>(),
        std::ptr::null::<u8>(),
        std::ptr::null::<usize>(),
        flags,
        timestamp,
    )
}

/// Used by TRACE_EVENTx macros. Do not use directly.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScopedTracer {
    pub p_data_: *mut ScopedTracer_Data,
    pub data_: ScopedTracer_Data,
}

impl rt::Destroy for ScopedTracer {
    #[inline(always)]
    unsafe fn destroy(this: *mut ScopedTracer) { ScopedTracer::dtor(this) }
}

impl ScopedTracer {
    /// Note: members of data_ intentionally left uninitialized. See Initialize.
    #[inline]
    pub unsafe fn new() -> Self {
        Self { p_data_: std::ptr::null_mut::<ScopedTracer_Data>(), data_: rt::room!(ScopedTracer_Data) }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).p_data_.is_null() && Relaxed_Load_i8((*this).data_.category_group_enabled as *const i8) != 0 {
            let this_1 = TraceEventHelper::GetTracingController();
            ((**(this_1 as *const *const TracingController_vtable)).UpdateTraceEventDuration)(
                this_1,
                (*this).data_.category_group_enabled,
                (*this).data_.name,
                (*this).data_.event_handle,
            );
        }
    }

    #[inline]
    pub unsafe fn Initialize(this: *mut Self, category_group_enabled: *const u8, name: *const i8, event_handle: usize) {
        (*this).data_.category_group_enabled = category_group_enabled;
        (*this).data_.name = name;
        (*this).data_.event_handle = event_handle;
        (*this).p_data_ = &raw mut (*this).data_;
    }
}

/// This Data struct workaround is to avoid initializing all the members
/// in Data during construction of this object, since this object is always
/// constructed, even when tracing is disabled. If the members of Data were
/// members of this class instead, compiler warnings occur about potential
/// uninitialized accesses.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScopedTracer_Data {
    pub category_group_enabled: *const u8,
    pub name: *const i8,
    pub event_handle: usize,
}
