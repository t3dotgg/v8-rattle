// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/tracing/trace-event.h

use crate::include::v8_platform::ConvertableToTraceFormat;
use crate::lib::memory::{default_delete, unique_ptr};
use crate::src::tracing::trace_event::{
    TraceStringWithCopy, add_trace_event_impl, set_trace_value_convertable_to_trace_format, set_trace_value_str,
    set_trace_value_trace_string_with_copy, set_trace_value_unique_ptr,
};
use crate::test_::unittests::libplatform::tracing_unittest::ConvertableToTraceFormatMock;

/// Define SetTraceValue for each allowed type. It stores the type and
/// value in the return arguments. This allows this API to avoid declaring any
/// structures so that it is portable to third_party libraries.
/// This is the base implementation for integer types (including bool) and enums.
#[inline(always)]
pub unsafe fn set_trace_value_bool(arg: bool, type_: *mut u8, value: *mut usize) {
    *type_ = 1;
    *value = arg as usize;
}

#[inline(always)]
pub unsafe fn set_trace_value_isize(arg: isize, type_: *mut u8, value: *mut usize) {
    *type_ = 3;
    *value = arg as usize;
}

#[inline(always)]
pub unsafe fn set_trace_value_i16(arg: i16, type_: *mut u8, value: *mut usize) {
    *type_ = 3;
    *value = arg as usize;
}

#[inline(always)]
pub unsafe fn set_trace_value_i8(arg: i8, type_: *mut u8, value: *mut usize) {
    *type_ = 3;
    *value = arg as usize;
}

#[inline(always)]
pub unsafe fn set_trace_value_u8(arg: u8, type_: *mut u8, value: *mut usize) {
    *type_ = 2;
    *value = arg as usize;
}

#[inline(always)]
pub unsafe fn set_trace_value_u32(arg: u32, type_: *mut u8, value: *mut usize) {
    *type_ = 2;
    *value = arg as usize;
}

#[inline(always)]
pub unsafe fn set_trace_value_usize(arg: usize, type_: *mut u8, value: *mut usize) {
    *type_ = 2;
    *value = arg;
}

#[inline(always)]
pub unsafe fn set_trace_value_u16(arg: u16, type_: *mut u8, value: *mut usize) {
    *type_ = 2;
    *value = arg as usize;
}

#[inline(always)]
pub unsafe fn add_trace_event(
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
    set_trace_value_convertable_to_trace_format(
        arg1_val as *mut ConvertableToTraceFormat,
        &raw mut arg_type,
        &raw mut arg_value,
    );
    add_trace_event_impl(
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
pub unsafe fn add_trace_event_arg1_val_str(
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
    set_trace_value_str(arg1_val, &raw mut arg_types[0], &raw mut arg_values[0]);
    set_trace_value_str(*arg2_val, &raw mut arg_types[1], &raw mut arg_values[1]);
    add_trace_event_impl(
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
pub unsafe fn add_trace_event_arg1_val_convertable_to_trace_format_mock(
    phase: i8,
    category_group_enabled: *const u8,
    name: *const i8,
    scope: *const i8,
    id: usize,
    bind_id: usize,
    flags: u32,
    arg1_name: *const i8,
    arg1_val: *mut unique_ptr<ConvertableToTraceFormatMock, default_delete<ConvertableToTraceFormatMock>>,
    arg2_name: *const i8,
    arg2_val: *mut *mut ConvertableToTraceFormatMock,
) -> usize {
    let num_args: i32 = 2;
    let mut arg_names: [*const i8; 2] = [arg1_name, arg2_name];
    let mut arg_types = rt::room!([u8; 2]);
    let mut arg_values = rt::room!([usize; 2]);
    set_trace_value_unique_ptr::<ConvertableToTraceFormatMock>(
        unique_ptr::<ConvertableToTraceFormatMock, default_delete<ConvertableToTraceFormatMock>>::new_move(arg1_val),
        &raw mut arg_types[0],
        &raw mut arg_values[0],
    );
    set_trace_value_convertable_to_trace_format(
        *arg2_val as *mut ConvertableToTraceFormat,
        &raw mut arg_types[1],
        &raw mut arg_values[1],
    );
    add_trace_event_impl(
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
pub unsafe fn add_trace_event_arg1_val_usize(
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
    set_trace_value_usize(arg1_val, &raw mut arg_types[0], &raw mut arg_values[0]);
    set_trace_value_str(*arg2_val, &raw mut arg_types[1], &raw mut arg_values[1]);
    add_trace_event_impl(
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
pub unsafe fn add_trace_event_arg1_val_trace_string_with_copy(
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
    set_trace_value_trace_string_with_copy(arg1_val, &raw mut arg_types[0], &raw mut arg_values[0]);
    set_trace_value_trace_string_with_copy(arg2_val, &raw mut arg_types[1], &raw mut arg_values[1]);
    add_trace_event_impl(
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
