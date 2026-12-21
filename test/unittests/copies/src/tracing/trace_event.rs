// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/tracing/trace-event.h

use crate::lib::memory::{default_delete, unique_ptr};
use crate::src::tracing::trace_event::{
    TraceStringWithCopy, add_trace_event_impl, set_trace_value_convertable_to_trace_format, set_trace_value_str,
    set_trace_value_trace_string_with_copy, set_trace_value_unique_ptr,
};
use crate::test_::unittests::libplatform::tracing_unittest::ConvertableToTraceFormatMock;
use rt::{Place as _, Ptr, Text as _};

/// Define SetTraceValue for each allowed type. It stores the type and
/// value in the return arguments. This allows this API to avoid declaring any
/// structures so that it is portable to third_party libraries.
/// This is the base implementation for integer types (including bool) and enums.
#[inline(always)]
pub unsafe fn set_trace_value_bool(arg: bool, type_: Ptr<u8>, value: Ptr<usize>) {
    *type_.m() = 1;
    *value.m() = arg as usize;
}

#[inline(always)]
pub unsafe fn set_trace_value_isize(arg: isize, type_: Ptr<u8>, value: Ptr<usize>) {
    *type_.m() = 3;
    *value.m() = arg as usize;
}

#[inline(always)]
pub unsafe fn set_trace_value_i16(arg: i16, type_: Ptr<u8>, value: Ptr<usize>) {
    *type_.m() = 3;
    *value.m() = arg as usize;
}

#[inline(always)]
pub unsafe fn set_trace_value_i8(arg: i8, type_: Ptr<u8>, value: Ptr<usize>) {
    *type_.m() = 3;
    *value.m() = arg as usize;
}

#[inline(always)]
pub unsafe fn set_trace_value_u8(arg: u8, type_: Ptr<u8>, value: Ptr<usize>) {
    *type_.m() = 2;
    *value.m() = arg as usize;
}

#[inline(always)]
pub unsafe fn set_trace_value_u32(arg: u32, type_: Ptr<u8>, value: Ptr<usize>) {
    *type_.m() = 2;
    *value.m() = arg as usize;
}

#[inline(always)]
pub unsafe fn set_trace_value_usize(arg: usize, type_: Ptr<u8>, value: Ptr<usize>) {
    *type_.m() = 2;
    *value.m() = arg;
}

#[inline(always)]
pub unsafe fn set_trace_value_u16(arg: u16, type_: Ptr<u8>, value: Ptr<usize>) {
    *type_.m() = 2;
    *value.m() = arg as usize;
}

#[inline(always)]
pub unsafe fn add_trace_event_str(
    phase: i8,
    category_group_enabled: Ptr<u8>,
    name: Ptr<i8>,
    scope: Ptr<i8>,
    id: usize,
    bind_id: usize,
    flags: u32,
    arg1_name: Ptr<i8>,
    arg1_val: Ptr<i8>,
    arg2_name: Ptr<i8>,
    arg2_val: Ptr<Ptr<i8>>,
) -> usize {
    let num_args: i32 = 2;
    let mut arg_names: [Ptr<i8>; 2] = [arg1_name, arg2_name];
    let mut arg_types = rt::room!([u8; 2]);
    let mut arg_values = rt::room!([usize; 2]);
    set_trace_value_str(arg1_val, arg_types[0].p(), arg_values[0].p());
    set_trace_value_str(*arg2_val, arg_types[1].p(), arg_values[1].p());
    add_trace_event_impl(
        phase,
        category_group_enabled,
        name,
        scope,
        id,
        bind_id,
        num_args,
        arg_names.p().cast(),
        arg_types.p().cast(),
        arg_values.p().cast(),
        flags,
    )
}

#[inline(always)]
pub unsafe fn add_trace_event_convertable_to_trace_format_mock(
    phase: i8,
    category_group_enabled: Ptr<u8>,
    name: Ptr<i8>,
    scope: Ptr<i8>,
    id: usize,
    bind_id: usize,
    flags: u32,
    arg1_name: Ptr<i8>,
    arg1_val: Ptr<unique_ptr<ConvertableToTraceFormatMock, default_delete<ConvertableToTraceFormatMock>>>,
    arg2_name: Ptr<i8>,
    arg2_val: Ptr<Ptr<ConvertableToTraceFormatMock>>,
) -> usize {
    let num_args: i32 = 2;
    let mut arg_names: [Ptr<i8>; 2] = [arg1_name, arg2_name];
    let mut arg_types = rt::room!([u8; 2]);
    let mut arg_values = rt::room!([usize; 2]);
    set_trace_value_unique_ptr(unique_ptr::new_move(arg1_val), arg_types[0].p(), arg_values[0].p());
    set_trace_value_convertable_to_trace_format((*arg2_val).cast(), arg_types[1].p(), arg_values[1].p());
    add_trace_event_impl(
        phase,
        category_group_enabled,
        name,
        scope,
        id,
        bind_id,
        num_args,
        arg_names.p().cast(),
        arg_types.p().cast(),
        arg_values.p().cast(),
        flags,
    )
}

#[inline(always)]
pub unsafe fn add_trace_event_usize(
    phase: i8,
    category_group_enabled: Ptr<u8>,
    name: Ptr<i8>,
    scope: Ptr<i8>,
    id: usize,
    bind_id: usize,
    flags: u32,
    arg1_name: Ptr<i8>,
    arg1_val: usize,
    arg2_name: Ptr<i8>,
    arg2_val: Ptr<Ptr<i8>>,
) -> usize {
    let num_args: i32 = 2;
    let mut arg_names: [Ptr<i8>; 2] = [arg1_name, arg2_name];
    let mut arg_types = rt::room!([u8; 2]);
    let mut arg_values = rt::room!([usize; 2]);
    set_trace_value_usize(arg1_val, arg_types[0].p(), arg_values[0].p());
    set_trace_value_str(*arg2_val, arg_types[1].p(), arg_values[1].p());
    add_trace_event_impl(
        phase,
        category_group_enabled,
        name,
        scope,
        id,
        bind_id,
        num_args,
        arg_names.p().cast(),
        arg_types.p().cast(),
        arg_values.p().cast(),
        flags,
    )
}

#[inline(always)]
pub unsafe fn add_trace_event_trace_string_with_copy(
    phase: i8,
    category_group_enabled: Ptr<u8>,
    name: Ptr<i8>,
    scope: Ptr<i8>,
    id: usize,
    bind_id: usize,
    flags: u32,
    arg1_name: Ptr<i8>,
    arg1_val: Ptr<TraceStringWithCopy>,
    arg2_name: Ptr<i8>,
    arg2_val: Ptr<TraceStringWithCopy>,
) -> usize {
    let num_args: i32 = 2;
    let mut arg_names: [Ptr<i8>; 2] = [arg1_name, arg2_name];
    let mut arg_types = rt::room!([u8; 2]);
    let mut arg_values = rt::room!([usize; 2]);
    set_trace_value_trace_string_with_copy(arg1_val, arg_types[0].p(), arg_values[0].p());
    set_trace_value_trace_string_with_copy(arg2_val, arg_types[1].p(), arg_values[1].p());
    add_trace_event_impl(
        phase,
        category_group_enabled,
        name,
        scope,
        id,
        bind_id,
        num_args,
        arg_names.p().cast(),
        arg_types.p().cast(),
        arg_values.p().cast(),
        flags,
    )
}
