// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/tracing/trace-event.h

use crate::src::tracing::trace_event::{add_trace_event_impl, add_trace_event_with_timestamp_impl, set_trace_value_str};
use crate::test_::shared::copies::src::tracing::trace_event::set_trace_value;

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
    arg1_val: *const [i8; 4],
) -> usize {
    let num_args: i32 = 1;
    let mut arg_type: u8 = 0;
    let mut arg_value: usize = 0;
    set_trace_value_str(arg1_val as *const i8, &raw mut arg_type, &raw mut arg_value);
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
pub unsafe fn add_trace_event_arg1_val_i8(
    phase: i8,
    category_group_enabled: *const u8,
    name: *const i8,
    scope: *const i8,
    id: usize,
    bind_id: usize,
    flags: u32,
    arg1_name: *const i8,
    arg1_val: *const [i8; 4],
    arg2_name: *const i8,
    arg2_val: *mut i32,
) -> usize {
    let num_args: i32 = 2;
    let mut arg_names: [*const i8; 2] = [arg1_name, arg2_name];
    let mut arg_types = rt::room!([u8; 2]);
    let mut arg_values = rt::room!([usize; 2]);
    set_trace_value_str(arg1_val as *const i8, &raw mut arg_types[0], &raw mut arg_values[0]);
    set_trace_value(*arg2_val, &raw mut arg_types[1], &raw mut arg_values[1]);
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
pub unsafe fn add_trace_event_arg1_val_i32(
    phase: i8,
    category_group_enabled: *const u8,
    name: *const i8,
    scope: *const i8,
    id: usize,
    bind_id: usize,
    flags: u32,
    arg1_name: *const i8,
    arg1_val: i32,
    arg2_name: *const i8,
    arg2_val: *const [i8; 4],
) -> usize {
    let num_args: i32 = 2;
    let mut arg_names: [*const i8; 2] = [arg1_name, arg2_name];
    let mut arg_types = rt::room!([u8; 2]);
    let mut arg_values = rt::room!([usize; 2]);
    set_trace_value(arg1_val, &raw mut arg_types[0], &raw mut arg_values[0]);
    set_trace_value_str(arg2_val as *const i8, &raw mut arg_types[1], &raw mut arg_values[1]);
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
pub unsafe fn add_trace_event_with_timestamp(
    phase: i8,
    category_group_enabled: *const u8,
    name: *const i8,
    scope: *const i8,
    id: usize,
    bind_id: usize,
    flags: u32,
    timestamp: isize,
    mut arg1_name: *const i8,
    arg1_val: i32,
) -> usize {
    let num_args: i32 = 1;
    let mut arg_type: u8 = 0;
    let mut arg_value: usize = 0;
    set_trace_value(arg1_val, &raw mut arg_type, &raw mut arg_value);
    add_trace_event_with_timestamp_impl(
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
        timestamp,
    )
}

#[inline(always)]
pub unsafe fn add_trace_event_with_timestamp_with_arg2_name(
    phase: i8,
    category_group_enabled: *const u8,
    name: *const i8,
    scope: *const i8,
    id: usize,
    bind_id: usize,
    flags: u32,
    timestamp: isize,
    arg1_name: *const i8,
    arg1_val: i32,
    arg2_name: *const i8,
    arg2_val: *mut i32,
) -> usize {
    let num_args: i32 = 2;
    let mut arg_names: [*const i8; 2] = [arg1_name, arg2_name];
    let mut arg_types = rt::room!([u8; 2]);
    let mut arg_values = rt::room!([usize; 2]);
    set_trace_value(arg1_val, &raw mut arg_types[0], &raw mut arg_values[0]);
    set_trace_value(*arg2_val, &raw mut arg_types[1], &raw mut arg_values[1]);
    add_trace_event_with_timestamp_impl(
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
        timestamp,
    )
}
