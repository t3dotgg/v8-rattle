// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/tracing/trace-event.h

use crate::src::tracing::trace_event::{add_trace_event_impl, add_trace_event_with_timestamp_impl, set_trace_value_str};
use crate::test_::shared::copies::src::tracing::trace_event::set_trace_value;
use rt::{Place as _, Ptr, Text as _};

#[inline(always)]
pub unsafe fn add_trace_event_i8(
    phase: i8,
    category_group_enabled: Ptr<u8>,
    name: Ptr<i8>,
    scope: Ptr<i8>,
    id: usize,
    bind_id: usize,
    flags: u32,
    arg1_name: Ptr<i8>,
    arg1_val: Ptr<[i8; 4]>,
    arg2_name: Ptr<i8>,
    arg2_val: Ptr<i32>,
) -> usize {
    let num_args: i32 = 2;
    let mut arg_names: [Ptr<i8>; 2] = [arg1_name, arg2_name];
    let mut arg_types = rt::room!([u8; 2]);
    let mut arg_values = rt::room!([usize; 2]);
    set_trace_value_str(arg1_val.cast(), arg_types[0].p(), arg_values[0].p());
    set_trace_value(*arg2_val, arg_types[1].p(), arg_values[1].p());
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
pub unsafe fn add_trace_event_i32(
    phase: i8,
    category_group_enabled: Ptr<u8>,
    name: Ptr<i8>,
    scope: Ptr<i8>,
    id: usize,
    bind_id: usize,
    flags: u32,
    arg1_name: Ptr<i8>,
    arg1_val: i32,
    arg2_name: Ptr<i8>,
    arg2_val: Ptr<[i8; 4]>,
) -> usize {
    let num_args: i32 = 2;
    let mut arg_names: [Ptr<i8>; 2] = [arg1_name, arg2_name];
    let mut arg_types = rt::room!([u8; 2]);
    let mut arg_values = rt::room!([usize; 2]);
    set_trace_value(arg1_val, arg_types[0].p(), arg_values[0].p());
    set_trace_value_str(arg2_val.cast(), arg_types[1].p(), arg_values[1].p());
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
pub unsafe fn add_trace_event_with_timestamp(
    phase: i8,
    category_group_enabled: Ptr<u8>,
    name: Ptr<i8>,
    scope: Ptr<i8>,
    id: usize,
    bind_id: usize,
    flags: u32,
    timestamp: isize,
    mut arg1_name: Ptr<i8>,
    arg1_val: i32,
) -> usize {
    let num_args: i32 = 1;
    let mut arg_type: u8 = 0;
    let mut arg_value: usize = 0;
    set_trace_value(arg1_val, arg_type.p(), arg_value.p());
    add_trace_event_with_timestamp_impl(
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
        timestamp,
    )
}

#[inline(always)]
pub unsafe fn add_trace_event_with_timestamp_with_arg2_name(
    phase: i8,
    category_group_enabled: Ptr<u8>,
    name: Ptr<i8>,
    scope: Ptr<i8>,
    id: usize,
    bind_id: usize,
    flags: u32,
    timestamp: isize,
    arg1_name: Ptr<i8>,
    arg1_val: i32,
    arg2_name: Ptr<i8>,
    arg2_val: Ptr<i32>,
) -> usize {
    let num_args: i32 = 2;
    let mut arg_names: [Ptr<i8>; 2] = [arg1_name, arg2_name];
    let mut arg_types = rt::room!([u8; 2]);
    let mut arg_values = rt::room!([usize; 2]);
    set_trace_value(arg1_val, arg_types[0].p(), arg_values[0].p());
    set_trace_value(*arg2_val, arg_types[1].p(), arg_values[1].p());
    add_trace_event_with_timestamp_impl(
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
        timestamp,
    )
}
