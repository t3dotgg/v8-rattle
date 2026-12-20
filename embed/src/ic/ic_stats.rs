// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/ic/ic-stats.cc, src/ic/ic-stats.h
// What libv8.so has in another form than src/ic/ic_stats.rs, or alone.

use super::*;
use crate::include::v8_platform::TracingControllerVtable;

impl ICStats {
    pub unsafe fn dump(this: *mut Self) {
        rt::scoped!(unique_ptr<TracedValue, default_delete<TracedValue>>, value = TracedValue::create());
        TracedValue::begin_array_with_name(value.arrow(), c"data".as_ptr());
        let mut i: i32 = 0;
        while i < (*this).pos {
            ICInfo::append_to_traced_value(
                vector::<ICInfo, allocator<ICInfo>>::index_mut(&raw mut (*this).ic_infos, i as usize),
                value.get(),
            );
            i += 1;
        }
        TracedValue::end_array(value.arrow());
        let mut trace_event_unique_category_group_enabled =
            acquire_load_isize(TRACE_EVENT_UNIQUE_ATOMIC54.p()) as usize as *const u8;
        if trace_event_unique_category_group_enabled.is_null() {
            let object = TraceEventHelper::get_tracing_controller();
            trace_event_unique_category_group_enabled = ((**(object as *const *const TracingControllerVtable))
                .get_category_group_enabled)(
                object, c"disabled-by-default-v8.ic_stats".as_ptr()
            );
            release_store_isize(
                TRACE_EVENT_UNIQUE_ATOMIC54.p(),
                trace_event_unique_category_group_enabled as usize as isize,
            );
        }
        if (relaxed_load_i8(trace_event_unique_category_group_enabled as *const i8) as i32
            & (ENABLED_FOR_RECORDING_CATEGORY_GROUP_ENABLED_FLAGS as i32
                | ENABLED_FOR_EVENT_CALLBACK_CATEGORY_GROUP_ENABLED_FLAGS as i32))
            != 0
        {
            add_trace_event_with_arg1_name_traced_value(
                b'I' as i8,
                trace_event_unique_category_group_enabled,
                c"V8.ICStats".as_ptr(),
                std::ptr::null::<i8>(),
                NO_ID,
                NO_ID,
                0 | (2 << 2),
                c"ic-stats".as_ptr(),
                &raw mut value,
            );
        }
        Self::reset(this);
    }
}
