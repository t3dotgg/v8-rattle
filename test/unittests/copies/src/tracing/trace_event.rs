// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/tracing/trace-event.h

use crate::include::v8_platform::ConvertableToTraceFormat;
use crate::src::tracing::trace_event::{
    AddTraceEventImpl, SetTraceValue, SetTraceValue_ConvertableToTraceFormat_ptr,
    SetTraceValue_TraceStringWithCopy_ref, SetTraceValue_i8_ptr, SetTraceValue_void_ptr, TraceStringWithCopy,
};
use crate::test_::shared::copies::src::tracing::trace_event::SetTraceValue_i32;
use crate::test_::unittests::copies::lib::__memory::unique_ptr::unique_ptr_ConvertableToTraceFormatMock;
use crate::test_::unittests::libplatform::tracing_unittest::ConvertableToTraceFormatMock;

// Define SetTraceValue for each allowed type. It stores the type and
// value in the return arguments. This allows this API to avoid declaring any
// structures so that it is portable to third_party libraries.
// This is the base implementation for integer types (including bool) and enums.
#[inline(always)]
pub unsafe fn SetTraceValue_bool(arg: bool, type_: *mut u8, value: *mut usize) {
    *type_ = 1;
    *value = arg as usize;
}

#[inline(always)]
pub unsafe fn SetTraceValue_isize(arg: isize, type_: *mut u8, value: *mut usize) {
    *type_ = 3;
    *value = arg as usize;
}

#[inline(always)]
pub unsafe fn SetTraceValue_i16(arg: i16, type_: *mut u8, value: *mut usize) {
    *type_ = 3;
    *value = arg as usize;
}

#[inline(always)]
pub unsafe fn SetTraceValue_i8(arg: i8, type_: *mut u8, value: *mut usize) {
    *type_ = 3;
    *value = arg as usize;
}

#[inline(always)]
pub unsafe fn SetTraceValue_u8(arg: u8, type_: *mut u8, value: *mut usize) {
    *type_ = 2;
    *value = arg as usize;
}

#[inline(always)]
pub unsafe fn SetTraceValue_u32(arg: u32, type_: *mut u8, value: *mut usize) {
    *type_ = 2;
    *value = arg as usize;
}

#[inline(always)]
pub unsafe fn SetTraceValue_usize(arg: usize, type_: *mut u8, value: *mut usize) {
    *type_ = 2;
    *value = arg;
}

#[inline(always)]
pub unsafe fn SetTraceValue_u16(arg: u16, type_: *mut u8, value: *mut usize) {
    *type_ = 2;
    *value = arg as usize;
}

#[inline(always)]
pub unsafe fn SetTraceValue_ConvertableToTraceFormatMock(
    mut ptr: unique_ptr_ConvertableToTraceFormatMock,
    type_: *mut u8,
    value: *mut usize,
) {
    let _ptr = rt::guard(&raw mut ptr);
    SetTraceValue_ConvertableToTraceFormat_ptr(
        unique_ptr_ConvertableToTraceFormatMock::release(&raw mut ptr) as *mut ConvertableToTraceFormat,
        type_,
        value,
    );
}

#[inline(always)]
pub unsafe fn AddTraceEvent_bool_ref(
    phase: i8,
    category_group_enabled: *const u8,
    name: *const i8,
    scope: *const i8,
    id: usize,
    bind_id: usize,
    flags: u32,
    mut arg1_name: *const i8,
    arg1_val: bool,
) -> usize {
    let num_args: i32 = 1;
    let mut arg_type: u8 = 0;
    let mut arg_value: usize = 0;
    SetTraceValue_bool(arg1_val, &raw mut arg_type, &raw mut arg_value);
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
pub unsafe fn AddTraceEvent_i8_ptr_ref(
    phase: i8,
    category_group_enabled: *const u8,
    name: *const i8,
    scope: *const i8,
    id: usize,
    bind_id: usize,
    flags: u32,
    mut arg1_name: *const i8,
    arg1_val: *const i8,
) -> usize {
    let num_args: i32 = 1;
    let mut arg_type: u8 = 0;
    let mut arg_value: usize = 0;
    SetTraceValue_i8_ptr(arg1_val, &raw mut arg_type, &raw mut arg_value);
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
pub unsafe fn AddTraceEvent_f64_ref(
    phase: i8,
    category_group_enabled: *const u8,
    name: *const i8,
    scope: *const i8,
    id: usize,
    bind_id: usize,
    flags: u32,
    mut arg1_name: *const i8,
    arg1_val: f64,
) -> usize {
    let num_args: i32 = 1;
    let mut arg_type: u8 = 0;
    let mut arg_value: usize = 0;
    SetTraceValue(arg1_val, &raw mut arg_type, &raw mut arg_value);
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
pub unsafe fn AddTraceEvent_i32_ref(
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
pub unsafe fn AddTraceEvent_isize_ref(
    phase: i8,
    category_group_enabled: *const u8,
    name: *const i8,
    scope: *const i8,
    id: usize,
    bind_id: usize,
    flags: u32,
    mut arg1_name: *const i8,
    arg1_val: isize,
) -> usize {
    let num_args: i32 = 1;
    let mut arg_type: u8 = 0;
    let mut arg_value: usize = 0;
    SetTraceValue_isize(arg1_val, &raw mut arg_type, &raw mut arg_value);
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
pub unsafe fn AddTraceEvent_i16_ref(
    phase: i8,
    category_group_enabled: *const u8,
    name: *const i8,
    scope: *const i8,
    id: usize,
    bind_id: usize,
    flags: u32,
    mut arg1_name: *const i8,
    arg1_val: i16,
) -> usize {
    let num_args: i32 = 1;
    let mut arg_type: u8 = 0;
    let mut arg_value: usize = 0;
    SetTraceValue_i16(arg1_val, &raw mut arg_type, &raw mut arg_value);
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
pub unsafe fn AddTraceEvent_i8_ref(
    phase: i8,
    category_group_enabled: *const u8,
    name: *const i8,
    scope: *const i8,
    id: usize,
    bind_id: usize,
    flags: u32,
    mut arg1_name: *const i8,
    arg1_val: i8,
) -> usize {
    let num_args: i32 = 1;
    let mut arg_type: u8 = 0;
    let mut arg_value: usize = 0;
    SetTraceValue_i8(arg1_val, &raw mut arg_type, &raw mut arg_value);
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
pub unsafe fn AddTraceEvent_u8_ref(
    phase: i8,
    category_group_enabled: *const u8,
    name: *const i8,
    scope: *const i8,
    id: usize,
    bind_id: usize,
    flags: u32,
    mut arg1_name: *const i8,
    arg1_val: u8,
) -> usize {
    let num_args: i32 = 1;
    let mut arg_type: u8 = 0;
    let mut arg_value: usize = 0;
    SetTraceValue_u8(arg1_val, &raw mut arg_type, &raw mut arg_value);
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
pub unsafe fn AddTraceEvent_u32_ref(
    phase: i8,
    category_group_enabled: *const u8,
    name: *const i8,
    scope: *const i8,
    id: usize,
    bind_id: usize,
    flags: u32,
    mut arg1_name: *const i8,
    arg1_val: u32,
) -> usize {
    let num_args: i32 = 1;
    let mut arg_type: u8 = 0;
    let mut arg_value: usize = 0;
    SetTraceValue_u32(arg1_val, &raw mut arg_type, &raw mut arg_value);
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
pub unsafe fn AddTraceEvent_usize_ref(
    phase: i8,
    category_group_enabled: *const u8,
    name: *const i8,
    scope: *const i8,
    id: usize,
    bind_id: usize,
    flags: u32,
    mut arg1_name: *const i8,
    arg1_val: usize,
) -> usize {
    let num_args: i32 = 1;
    let mut arg_type: u8 = 0;
    let mut arg_value: usize = 0;
    SetTraceValue_usize(arg1_val, &raw mut arg_type, &raw mut arg_value);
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
pub unsafe fn AddTraceEvent_u16_ref(
    phase: i8,
    category_group_enabled: *const u8,
    name: *const i8,
    scope: *const i8,
    id: usize,
    bind_id: usize,
    flags: u32,
    mut arg1_name: *const i8,
    arg1_val: u16,
) -> usize {
    let num_args: i32 = 1;
    let mut arg_type: u8 = 0;
    let mut arg_value: usize = 0;
    SetTraceValue_u16(arg1_val, &raw mut arg_type, &raw mut arg_value);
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
pub unsafe fn AddTraceEvent_TraceStringWithCopy(
    phase: i8,
    category_group_enabled: *const u8,
    name: *const i8,
    scope: *const i8,
    id: usize,
    bind_id: usize,
    flags: u32,
    mut arg1_name: *const i8,
    arg1_val: *mut TraceStringWithCopy,
) -> usize {
    let num_args: i32 = 1;
    let mut arg_type: u8 = 0;
    let mut arg_value: usize = 0;
    SetTraceValue_TraceStringWithCopy_ref(arg1_val, &raw mut arg_type, &raw mut arg_value);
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
pub unsafe fn AddTraceEvent_ConvertableToTraceFormatMock_ptr(
    phase: i8,
    category_group_enabled: *const u8,
    name: *const i8,
    scope: *const i8,
    id: usize,
    bind_id: usize,
    flags: u32,
    mut arg1_name: *const i8,
    arg1_val: *mut ConvertableToTraceFormatMock,
) -> usize {
    let num_args: i32 = 1;
    let mut arg_type: u8 = 0;
    let mut arg_value: usize = 0;
    SetTraceValue_ConvertableToTraceFormat_ptr(
        arg1_val as *mut ConvertableToTraceFormat,
        &raw mut arg_type,
        &raw mut arg_value,
    );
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
pub unsafe fn AddTraceEvent_void_ptr_ref(
    phase: i8,
    category_group_enabled: *const u8,
    name: *const i8,
    scope: *const i8,
    id: usize,
    bind_id: usize,
    flags: u32,
    mut arg1_name: *const i8,
    arg1_val: *mut rt::c_void,
) -> usize {
    let num_args: i32 = 1;
    let mut arg_type: u8 = 0;
    let mut arg_value: usize = 0;
    SetTraceValue_void_ptr(arg1_val, &raw mut arg_type, &raw mut arg_value);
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
pub unsafe fn AddTraceEvent_const_i8_ptr_const_i8_ptr(
    phase: i8,
    category_group_enabled: *const u8,
    name: *const i8,
    scope: *const i8,
    id: usize,
    bind_id: usize,
    flags: u32,
    arg1_name: *const i8,
    arg1_val: *const i8,
    arg2_name: *const i8,
    arg2_val: *mut *const i8,
) -> usize {
    let num_args: i32 = 2;
    let mut arg_names: [*const i8; 2] = [arg1_name, arg2_name];
    let mut arg_types = rt::room!([u8; 2]);
    let mut arg_values = rt::room!([usize; 2]);
    SetTraceValue_i8_ptr(arg1_val, &raw mut arg_types[0], &raw mut arg_values[0]);
    SetTraceValue_i8_ptr(*arg2_val, &raw mut arg_types[1], &raw mut arg_values[1]);
    AddTraceEventImpl(
        phase,
        category_group_enabled,
        name,
        scope,
        id,
        bind_id,
        num_args,
        &raw mut arg_names as *mut *const i8,
        &raw mut arg_types as *const u8,
        &raw mut arg_values as *const usize,
        flags,
    )
}

#[inline(always)]
pub unsafe fn AddTraceEvent_4b5f(
    phase: i8,
    category_group_enabled: *const u8,
    name: *const i8,
    scope: *const i8,
    id: usize,
    bind_id: usize,
    flags: u32,
    arg1_name: *const i8,
    arg1_val: *mut unique_ptr_ConvertableToTraceFormatMock,
    arg2_name: *const i8,
    arg2_val: *mut *mut ConvertableToTraceFormatMock,
) -> usize {
    let num_args: i32 = 2;
    let mut arg_names: [*const i8; 2] = [arg1_name, arg2_name];
    let mut arg_types = rt::room!([u8; 2]);
    let mut arg_values = rt::room!([usize; 2]);
    SetTraceValue_ConvertableToTraceFormatMock(
        unique_ptr_ConvertableToTraceFormatMock::new(arg1_val),
        &raw mut arg_types[0],
        &raw mut arg_values[0],
    );
    SetTraceValue_ConvertableToTraceFormat_ptr(
        *arg2_val as *mut ConvertableToTraceFormat,
        &raw mut arg_types[1],
        &raw mut arg_values[1],
    );
    AddTraceEventImpl(
        phase,
        category_group_enabled,
        name,
        scope,
        id,
        bind_id,
        num_args,
        &raw mut arg_names as *mut *const i8,
        &raw mut arg_types as *const u8,
        &raw mut arg_values as *const usize,
        flags,
    )
}

#[inline(always)]
pub unsafe fn AddTraceEvent_usize_ref_i8_ptr_ref(
    phase: i8,
    category_group_enabled: *const u8,
    name: *const i8,
    scope: *const i8,
    id: usize,
    bind_id: usize,
    flags: u32,
    arg1_name: *const i8,
    arg1_val: usize,
    arg2_name: *const i8,
    arg2_val: *mut *const i8,
) -> usize {
    let num_args: i32 = 2;
    let mut arg_names: [*const i8; 2] = [arg1_name, arg2_name];
    let mut arg_types = rt::room!([u8; 2]);
    let mut arg_values = rt::room!([usize; 2]);
    SetTraceValue_usize(arg1_val, &raw mut arg_types[0], &raw mut arg_values[0]);
    SetTraceValue_i8_ptr(*arg2_val, &raw mut arg_types[1], &raw mut arg_values[1]);
    AddTraceEventImpl(
        phase,
        category_group_enabled,
        name,
        scope,
        id,
        bind_id,
        num_args,
        &raw mut arg_names as *mut *const i8,
        &raw mut arg_types as *const u8,
        &raw mut arg_values as *const usize,
        flags,
    )
}

#[inline(always)]
pub unsafe fn AddTraceEvent_8de4(
    phase: i8,
    category_group_enabled: *const u8,
    name: *const i8,
    scope: *const i8,
    id: usize,
    bind_id: usize,
    flags: u32,
    arg1_name: *const i8,
    arg1_val: *mut TraceStringWithCopy,
    arg2_name: *const i8,
    arg2_val: *mut TraceStringWithCopy,
) -> usize {
    let num_args: i32 = 2;
    let mut arg_names: [*const i8; 2] = [arg1_name, arg2_name];
    let mut arg_types = rt::room!([u8; 2]);
    let mut arg_values = rt::room!([usize; 2]);
    SetTraceValue_TraceStringWithCopy_ref(arg1_val, &raw mut arg_types[0], &raw mut arg_values[0]);
    SetTraceValue_TraceStringWithCopy_ref(arg2_val, &raw mut arg_types[1], &raw mut arg_values[1]);
    AddTraceEventImpl(
        phase,
        category_group_enabled,
        name,
        scope,
        id,
        bind_id,
        num_args,
        &raw mut arg_names as *mut *const i8,
        &raw mut arg_types as *const u8,
        &raw mut arg_values as *const usize,
        flags,
    )
}
