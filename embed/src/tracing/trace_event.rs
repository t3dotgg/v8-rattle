// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/tracing/trace-event.cc, src/tracing/trace-event.h
// What libv8.so has in another form than src/tracing/trace_event.rs, or alone.

use super::*;
use crate::include::v8_platform::{PlatformVtable, TracingControllerVtable};

#[inline(always)]
pub unsafe fn add_trace_event_impl(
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
    let mut arg_convertables =
        rt::room!([unique_ptr<ConvertableToTraceFormat, default_delete<ConvertableToTraceFormat>>; 2]);
    rt::construct_array(
        &raw mut arg_convertables
            as *mut unique_ptr<ConvertableToTraceFormat, default_delete<ConvertableToTraceFormat>>,
        rt::len(&raw const arg_convertables),
        |e_1| *e_1 = unique_ptr::<ConvertableToTraceFormat, default_delete<ConvertableToTraceFormat>>::new(),
    );
    let _arg_convertables = rt::guard(&raw mut arg_convertables);
    if num_args > 0 && *arg_types.add(0) == 8 {
        unique_ptr::<ConvertableToTraceFormat, default_delete<ConvertableToTraceFormat>>::reset_ptr::<(), (), ()>(
            &raw mut arg_convertables[0],
            *arg_values.add(0) as *mut ConvertableToTraceFormat,
        );
    }
    if num_args > 1 && *arg_types.add(1) == 8 {
        unique_ptr::<ConvertableToTraceFormat, default_delete<ConvertableToTraceFormat>>::reset_ptr::<(), (), ()>(
            &raw mut arg_convertables[1],
            *arg_values.add(1) as *mut ConvertableToTraceFormat,
        );
    }
    let controller = TraceEventHelper::get_tracing_controller();
    ((**(controller as *const *const TracingControllerVtable)).add_trace_event)(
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
        &raw mut arg_convertables
            as *mut unique_ptr<ConvertableToTraceFormat, default_delete<ConvertableToTraceFormat>>,
        flags,
    )
}

#[inline(always)]
pub unsafe fn add_trace_event_with_timestamp_impl(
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
    let mut arg_convertables =
        rt::room!([unique_ptr<ConvertableToTraceFormat, default_delete<ConvertableToTraceFormat>>; 2]);
    rt::construct_array(
        &raw mut arg_convertables
            as *mut unique_ptr<ConvertableToTraceFormat, default_delete<ConvertableToTraceFormat>>,
        rt::len(&raw const arg_convertables),
        |e_1| *e_1 = unique_ptr::<ConvertableToTraceFormat, default_delete<ConvertableToTraceFormat>>::new(),
    );
    let _arg_convertables = rt::guard(&raw mut arg_convertables);
    if num_args > 0 && *arg_types.add(0) == 8 {
        unique_ptr::<ConvertableToTraceFormat, default_delete<ConvertableToTraceFormat>>::reset_ptr::<(), (), ()>(
            &raw mut arg_convertables[0],
            *arg_values.add(0) as *mut ConvertableToTraceFormat,
        );
    }
    if num_args > 1 && *arg_types.add(1) == 8 {
        unique_ptr::<ConvertableToTraceFormat, default_delete<ConvertableToTraceFormat>>::reset_ptr::<(), (), ()>(
            &raw mut arg_convertables[1],
            *arg_values.add(1) as *mut ConvertableToTraceFormat,
        );
    }
    let controller = TraceEventHelper::get_tracing_controller();
    ((**(controller as *const *const TracingControllerVtable)).add_trace_event_with_timestamp)(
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
        &raw mut arg_convertables
            as *mut unique_ptr<ConvertableToTraceFormat, default_delete<ConvertableToTraceFormat>>,
        flags,
        timestamp,
    )
}

impl ScopedTracer {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        if !(*this).p_data.is_null() && relaxed_load_i8((*this).data.category_group_enabled as *const i8) != 0 {
            let object = TraceEventHelper::get_tracing_controller();
            ((**(object as *const *const TracingControllerVtable)).update_trace_event_duration)(
                object,
                (*this).data.category_group_enabled,
                (*this).data.name,
                (*this).data.event_handle,
            );
        }
    }
}

impl TraceEventHelper {
    pub unsafe fn get_tracing_controller() -> *mut TracingController {
        let object = V8::get_current_platform();
        ((**(object as *const *const PlatformVtable)).get_tracing_controller)(object)
    }
}
