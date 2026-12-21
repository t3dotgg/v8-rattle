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
    let controller = TraceEventHelper::get_tracing_controller();
    ((*controller.cast::<Ptr<TracingControllerVtable>>()).add_trace_event)(
        controller.raw(),
        phase,
        category_group_enabled.raw(),
        name.raw(),
        scope.raw(),
        id,
        bind_id,
        num_args,
        arg_names.raw(),
        arg_types.raw(),
        arg_values.raw(),
        arg_convertables.p().raw()
            as *mut unique_ptr<ConvertableToTraceFormat, default_delete<ConvertableToTraceFormat>>,
        flags,
    )
}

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
    let controller = TraceEventHelper::get_tracing_controller();
    ((*controller.cast::<Ptr<TracingControllerVtable>>()).add_trace_event_with_timestamp)(
        controller.raw(),
        phase,
        category_group_enabled.raw(),
        name.raw(),
        scope.raw(),
        id,
        bind_id,
        num_args,
        arg_names.raw(),
        arg_types.raw(),
        arg_values.raw(),
        arg_convertables.p().raw()
            as *mut unique_ptr<ConvertableToTraceFormat, default_delete<ConvertableToTraceFormat>>,
        flags,
        timestamp,
    )
}

impl ScopedTracer {
    #[inline]
    pub unsafe fn destroy(&self) {
        if !self.p_data.is_null() && relaxed_load_i8(self.data.category_group_enabled.raw() as *const i8) != 0 {
            let object = TraceEventHelper::get_tracing_controller();
            ((*object.cast::<Ptr<TracingControllerVtable>>()).update_trace_event_duration)(
                object.raw(),
                self.data.category_group_enabled.raw(),
                self.data.name.raw(),
                self.data.event_handle,
            );
        }
    }
}

impl TraceEventHelper {
    pub unsafe fn get_tracing_controller() -> Ptr<TracingController> {
        let object = V8::get_current_platform();
        Ptr::new(((*object.cast::<Ptr<PlatformVtable>>()).get_tracing_controller)(object.raw()))
    }
}
