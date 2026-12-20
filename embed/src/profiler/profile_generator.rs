// Copyright 2010 the V8 project authors. All rights reserved.
// Copyright 2011 the V8 project authors. All rights reserved.
// Copyright 2012 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/profiler/profile-generator-inl.h, src/profiler/profile-generator.cc, src/profiler/profile-generator.h
// What libv8.so has in another form than src/profiler/profile_generator.rs, or alone.

use super::*;
use crate::include::v8_platform::TracingControllerVtable;
use crate::include::v8_profiler::DiscardedSamplesDelegateVtable;

impl CpuProfileMaxSamplesCallbackTask {
    #[inline]
    pub unsafe fn run(this: *mut Self) {
        let object = (*this).delegate.arrow();
        ((**(object as *const *const DiscardedSamplesDelegateVtable)).notify)(object);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CpuProfileMaxSamplesCallbackTaskVtable {
    pub destroy: unsafe extern "C" fn(*mut CpuProfileMaxSamplesCallbackTask),
    pub delete: unsafe extern "C" fn(*mut CpuProfileMaxSamplesCallbackTask),
    pub run: unsafe extern "C" fn(*mut CpuProfileMaxSamplesCallbackTask),
}

unsafe extern "C" fn cpu_profile_max_samples_callback_task_vtable_destroy(p0: *mut CpuProfileMaxSamplesCallbackTask) {
    CpuProfileMaxSamplesCallbackTask::destroy(p0)
}

unsafe extern "C" fn cpu_profile_max_samples_callback_task_vtable_delete(p0: *mut CpuProfileMaxSamplesCallbackTask) {
    CpuProfileMaxSamplesCallbackTask::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}

unsafe extern "C" fn cpu_profile_max_samples_callback_task_vtable_run(p0: *mut CpuProfileMaxSamplesCallbackTask) {
    CpuProfileMaxSamplesCallbackTask::run(p0)
}

pub static CPU_PROFILE_MAX_SAMPLES_CALLBACK_TASK_VTABLE: rt::Const<(
    rt::VTable<CpuProfileMaxSamplesCallbackTaskVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: CpuProfileMaxSamplesCallbackTaskVtable {
        destroy: cpu_profile_max_samples_callback_task_vtable_destroy,
        delete: cpu_profile_max_samples_callback_task_vtable_delete,
        run: cpu_profile_max_samples_callback_task_vtable_run,
    },
},));

impl CpuProfile {
    pub unsafe fn construct(
        this: *mut Self,
        profiler: *mut CpuProfiler,
        id: u32,
        title: *const i8,
        options: *mut CpuProfilingOptions,
        mut delegate: unique_ptr<DiscardedSamplesDelegate, default_delete<DiscardedSamplesDelegate>>,
    ) {
        let _delegate = rt::guard(&raw mut delegate);
        (*this).title = title;
        CpuProfilingOptions::construct_move(&raw mut (*this).options, options);
        (*this).delegate = unique_ptr::new_move(&raw mut delegate);
        (*this).context_filter = ContextFilter::new(NULL_ADDRESS);
        (*this).start_time = TimeTicks::now();
        (*this).end_time = TimeTicks::new();
        (*this).samples = deque::new();
        ProfileTree::construct(
            &raw mut (*this).top_down,
            CpuProfiler::isolate(profiler),
            CpuProfiler::code_entries(profiler),
        );
        (*this).profiler = profiler;
        (*this).streaming_next_sample = 0;
        (*this).id = id;
        (*this).next_sample_delta = TimeDelta::new();
        // The startTime timestamp is not converted to Perfetto's clock domain and
        // will get out of sync with other timestamps Perfetto knows about, including
        // the automatic trace event "ts" timestamp. startTime is included for
        // backward compatibility with the tracing protocol but the value of "ts"
        // should be used instead (it is recorded nearly immediately after).
        rt::scoped!(unique_ptr<TracedValue, default_delete<TracedValue>>, value = TracedValue::create());
        TracedValue::set_double(
            value.arrow(),
            c"startTime".as_ptr(),
            TimeDelta::in_microseconds(&(*this).start_time.base.since_origin()) as f64,
        );
        TracedValue::set_string_str(
            value.arrow(),
            c"source".as_ptr(),
            to_string(CpuProfilingOptions::profile_source(&raw const (*this).options)),
        );
        let mut trace_event_unique_category_group_enabled =
            acquire_load_isize(TRACE_EVENT_UNIQUE_ATOMIC625.p()) as usize as *const u8;
        if trace_event_unique_category_group_enabled.is_null() {
            let object = TraceEventHelper::get_tracing_controller();
            trace_event_unique_category_group_enabled = ((**(object as *const *const TracingControllerVtable))
                .get_category_group_enabled)(
                object, c"disabled-by-default-v8.cpu_profiler".as_ptr()
            );
            release_store_isize(
                TRACE_EVENT_UNIQUE_ATOMIC625.p(),
                trace_event_unique_category_group_enabled as usize as isize,
            );
        }
        if (relaxed_load_i8(trace_event_unique_category_group_enabled as *const i8) as i32
            & (ENABLED_FOR_RECORDING_CATEGORY_GROUP_ENABLED_FLAGS as i32
                | ENABLED_FOR_EVENT_CALLBACK_CATEGORY_GROUP_ENABLED_FLAGS as i32))
            != 0
        {
            let mut trace_event_flags: u32 = 0 | (1 << 1);
            let trace_event_trace_id = TraceID::new_u32((*this).id, &raw mut trace_event_flags);
            add_trace_event_with_arg1_name_traced_value(
                b'P' as i8,
                trace_event_unique_category_group_enabled,
                c"Profile".as_ptr(),
                trace_event_trace_id.scope(),
                trace_event_trace_id.raw_id(),
                NO_ID,
                trace_event_flags,
                c"data".as_ptr(),
                &raw mut value,
            );
        }
        if (*this).delegate.to_bool() {
            DiscardedSamplesDelegate::set_id((*this).delegate.arrow(), (*this).id);
        }
        if CpuProfilingOptions::has_filter_context(&raw const (*this).options) {
            let raw_filter_context = CpuProfilingOptions::raw_filter_context(&raw const (*this).options) as usize;
            ContextFilter::set_native_context_address(&raw mut (*this).context_filter, raw_filter_context);
        }
    }
}

impl CpuProfile {
    pub unsafe fn stream_pending_trace_events(this: *mut Self) {
        let mut pending_nodes = rt::room!(vector<*const ProfileNode, allocator<*const ProfileNode>>);
        ProfileTree::take_pending_nodes(&raw mut pending_nodes, &raw mut (*this).top_down);
        let _pending_nodes = rt::guard(&raw mut pending_nodes);
        if vector::empty(&raw const pending_nodes) && deque::empty(&raw const (*this).samples) {
            return;
        }
        rt::scoped!(unique_ptr<TracedValue, default_delete<TracedValue>>, value = TracedValue::create());
        TracedValue::set_string_str(
            value.arrow(),
            c"source".as_ptr(),
            to_string(CpuProfilingOptions::profile_source(&raw const (*this).options)),
        );
        if !vector::empty(&raw const pending_nodes)
            || (*this).streaming_next_sample != deque::size(&raw const (*this).samples)
        {
            TracedValue::begin_dictionary_with_name(value.arrow(), c"cpuProfile".as_ptr());
            if !vector::empty(&raw const pending_nodes) {
                TracedValue::begin_array_with_name(value.arrow(), c"nodes".as_ptr());
                for node in rt::values(
                    vector::begin_mut(&raw mut pending_nodes).__i,
                    vector::end_mut(&raw mut pending_nodes).__i,
                ) {
                    TracedValue::begin_dictionary(value.arrow());
                    build_node_value(node, value.get());
                    TracedValue::end_dictionary(value.arrow());
                }
                TracedValue::end_array(value.arrow());
            }
            if (*this).streaming_next_sample != deque::size(&raw const (*this).samples) {
                TracedValue::begin_array_with_name(value.arrow(), c"samples".as_ptr());
                let mut i = (*this).streaming_next_sample;
                while i < deque::size(&raw const (*this).samples) {
                    TracedValue::append_integer(
                        value.arrow(),
                        ProfileNode::id((*deque::index_mut::<9>(&raw mut (*this).samples, i)).node) as i32,
                    );
                    i += 1;
                }
                TracedValue::end_array(value.arrow());
                TracedValue::begin_dictionary_with_name(value.arrow(), c"trace_ids".as_ptr());
                let mut i = (*this).streaming_next_sample;
                while i < deque::size(&raw const (*this).samples) {
                    'next: {
                        if !(*deque::index_mut::<9>(&raw mut (*this).samples, i))
                            .trace_id
                            .base
                            .base
                            .base
                            .base
                            .base
                            .has_value()
                        {
                            break 'next;
                        }
                        {
                            rt::temp!(t, string);
                            TracedValue::set_unsigned_integer(
                                value.arrow(),
                                string::c_str_i8({
                                    to_string_usize(
                                        t.p(),
                                        *optional::value(
                                            &raw const (*deque::index_mut::<9>(&raw mut (*this).samples, i)).trace_id,
                                        ),
                                    );
                                    t.live()
                                }),
                                ProfileNode::id((*deque::index_mut::<9>(&raw mut (*this).samples, i)).node) as usize,
                            );
                        }
                    }
                    i += 1;
                }
                TracedValue::end_dictionary(value.arrow());
            }
            TracedValue::end_dictionary(value.arrow());
        }
        if (*this).streaming_next_sample != deque::size(&raw const (*this).samples) {
            // timeDeltas are computed within CLOCK_MONOTONIC. However, trace event
            // "ts" timestamps are converted to CLOCK_BOOTTIME by Perfetto. To get
            // absolute timestamps in CLOCK_BOOTTIME from timeDeltas, add them to
            // the "ts" timestamp from the initial "Profile" trace event sent by
            // CpuProfile::CpuProfile().
            //
            // Note that if the system is suspended and resumed while samples is
            // captured, timeDeltas derived after resume will not be convertible to
            // correct CLOCK_BOOTTIME time values (for instance, producing
            // CLOCK_BOOTTIME time values in the middle of the suspended period).
            TracedValue::begin_array_with_name(value.arrow(), c"timeDeltas".as_ptr());
            let mut last_timestamp: TimeTicks = if (*this).streaming_next_sample != 0 {
                (*deque::index_mut::<9>(&raw mut (*this).samples, (*this).streaming_next_sample.wrapping_sub(1)))
                    .timestamp
            } else {
                Self::start_time(this)
            };
            let mut i = (*this).streaming_next_sample;
            while i < deque::size(&raw const (*this).samples) {
                TracedValue::append_integer(
                    value.arrow(),
                    TimeDelta::in_microseconds(
                        &(*deque::index_mut::<9>(&raw mut (*this).samples, i)).timestamp.base.sub(last_timestamp),
                    ) as i32,
                );
                last_timestamp = (*deque::index_mut::<9>(&raw mut (*this).samples, i)).timestamp;
                i += 1;
            }
            TracedValue::end_array(value.arrow());
            let has_non_zero_lines = any_of(
                deque::begin_mut::<9>(&raw mut (*this).samples).add::<9>((*this).streaming_next_sample as isize),
                deque::end_mut::<9>(&raw mut (*this).samples),
                |sample: *const CpuProfileSampleInfo| (*sample).line_and_column.line != 0,
            );
            if has_non_zero_lines {
                TracedValue::begin_array_with_name(value.arrow(), c"lines".as_ptr());
                let mut i = (*this).streaming_next_sample;
                while i < deque::size(&raw const (*this).samples) {
                    TracedValue::append_integer(
                        value.arrow(),
                        (*deque::index_mut::<9>(&raw mut (*this).samples, i)).line_and_column.line,
                    );
                    i += 1;
                }
                TracedValue::end_array(value.arrow());
                TracedValue::begin_array_with_name(value.arrow(), c"columns".as_ptr());
                let mut i = (*this).streaming_next_sample;
                while i < deque::size(&raw const (*this).samples) {
                    TracedValue::append_integer(
                        value.arrow(),
                        (*deque::index_mut::<9>(&raw mut (*this).samples, i)).line_and_column.column,
                    );
                    i += 1;
                }
                TracedValue::end_array(value.arrow());
            }
            (*this).streaming_next_sample = deque::size(&raw const (*this).samples);
        }
        let mut trace_event_unique_category_group_enabled =
            acquire_load_isize(TRACE_EVENT_UNIQUE_ATOMIC802.p()) as usize as *const u8;
        if trace_event_unique_category_group_enabled.is_null() {
            let object = TraceEventHelper::get_tracing_controller();
            trace_event_unique_category_group_enabled = ((**(object as *const *const TracingControllerVtable))
                .get_category_group_enabled)(
                object, c"disabled-by-default-v8.cpu_profiler".as_ptr()
            );
            release_store_isize(
                TRACE_EVENT_UNIQUE_ATOMIC802.p(),
                trace_event_unique_category_group_enabled as usize as isize,
            );
        }
        if (relaxed_load_i8(trace_event_unique_category_group_enabled as *const i8) as i32
            & (ENABLED_FOR_RECORDING_CATEGORY_GROUP_ENABLED_FLAGS as i32
                | ENABLED_FOR_EVENT_CALLBACK_CATEGORY_GROUP_ENABLED_FLAGS as i32))
            != 0
        {
            let mut trace_event_flags: u32 = 0 | (1 << 1);
            let trace_event_trace_id = TraceID::new_u32((*this).id, &raw mut trace_event_flags);
            add_trace_event_with_arg1_name_traced_value(
                b'P' as i8,
                trace_event_unique_category_group_enabled,
                c"ProfileChunk".as_ptr(),
                trace_event_trace_id.scope(),
                trace_event_trace_id.raw_id(),
                NO_ID,
                trace_event_flags,
                c"data".as_ptr(),
                &raw mut value,
            );
        }
    }
}

impl CpuProfile {
    pub unsafe fn finish_profile(this: *mut Self) {
        (*this).end_time = TimeTicks::now();
        // Stop tracking context movements after profiling stops.
        ContextFilter::set_native_context_address(&raw mut (*this).context_filter, NULL_ADDRESS);
        Self::stream_pending_trace_events(this);
        rt::scoped!(unique_ptr<TracedValue, default_delete<TracedValue>>, value = TracedValue::create());
        TracedValue::set_string_str(
            value.arrow(),
            c"source".as_ptr(),
            to_string(CpuProfilingOptions::profile_source(&raw const (*this).options)),
        );
        // The endTime timestamp is not converted to Perfetto's clock domain and will
        // get out of sync with other timestamps Perfetto knows about, including the
        // automatic trace event "ts" timestamp. endTime is included for backward
        // compatibility with the tracing protocol: its presence in "data" is used by
        // devtools to identify the last ProfileChunk but the value of "ts" should be
        // used instead (it is recorded nearly immediately after).
        TracedValue::set_double(
            value.arrow(),
            c"endTime".as_ptr(),
            TimeDelta::in_microseconds(&(*this).end_time.base.since_origin()) as f64,
        );
        let mut trace_event_unique_category_group_enabled =
            acquire_load_isize(TRACE_EVENT_UNIQUE_ATOMIC820.p()) as usize as *const u8;
        if trace_event_unique_category_group_enabled.is_null() {
            let object = TraceEventHelper::get_tracing_controller();
            trace_event_unique_category_group_enabled = ((**(object as *const *const TracingControllerVtable))
                .get_category_group_enabled)(
                object, c"disabled-by-default-v8.cpu_profiler".as_ptr()
            );
            release_store_isize(
                TRACE_EVENT_UNIQUE_ATOMIC820.p(),
                trace_event_unique_category_group_enabled as usize as isize,
            );
        }
        if (relaxed_load_i8(trace_event_unique_category_group_enabled as *const i8) as i32
            & (ENABLED_FOR_RECORDING_CATEGORY_GROUP_ENABLED_FLAGS as i32
                | ENABLED_FOR_EVENT_CALLBACK_CATEGORY_GROUP_ENABLED_FLAGS as i32))
            != 0
        {
            let mut trace_event_flags: u32 = 0 | (1 << 1);
            let trace_event_trace_id = TraceID::new_u32((*this).id, &raw mut trace_event_flags);
            add_trace_event_with_arg1_name_traced_value(
                b'P' as i8,
                trace_event_unique_category_group_enabled,
                c"ProfileChunk".as_ptr(),
                trace_event_trace_id.scope(),
                trace_event_trace_id.raw_id(),
                NO_ID,
                trace_event_flags,
                c"data".as_ptr(),
                &raw mut value,
            );
        }
    }
}
