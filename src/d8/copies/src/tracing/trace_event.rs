// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/tracing/trace-event.h

use crate::src::tracing::trace_event::{add_trace_event_with_timestamp_impl, set_trace_value};
use rt::{Place as _, Ptr, Text as _};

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
    arg1_val: f64,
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
