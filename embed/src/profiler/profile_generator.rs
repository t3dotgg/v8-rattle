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
    pub unsafe fn run(&self) {
        let object = self.delegate.arrow();
        ((*object.cast::<Ptr<DiscardedSamplesDelegateVtable>>()).notify)(object.raw());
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
    (*p0).destroy()
}

unsafe extern "C" fn cpu_profile_max_samples_callback_task_vtable_delete(p0: *mut CpuProfileMaxSamplesCallbackTask) {
    (*p0).destroy();
    rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
}

unsafe extern "C" fn cpu_profile_max_samples_callback_task_vtable_run(p0: *mut CpuProfileMaxSamplesCallbackTask) {
    (*p0).run()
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
        &self,
        profiler: Ptr<CpuProfiler>,
        id: u32,
        title: Ptr<i8>,
        options: Ptr<CpuProfilingOptions>,
        mut delegate: unique_ptr<DiscardedSamplesDelegate, default_delete<DiscardedSamplesDelegate>>,
    ) {
        let _delegate = rt::guard(delegate.p());
        self.m().title = title;
        self.options.construct_move(options);
        self.m().delegate = unique_ptr::new_move(delegate.p());
        self.m().context_filter = ContextFilter::new(NULL_ADDRESS);
        self.m().start_time = TimeTicks::now();
        self.m().end_time = TimeTicks::new();
        self.m().samples = deque::<CpuProfileSampleInfo>::new();
        self.top_down.construct(profiler.isolate(), profiler.code_entries());
        self.m().profiler = profiler;
        self.m().streaming_next_sample = 0;
        self.m().id = id;
        self.m().next_sample_delta = TimeDelta::new();
        // The startTime timestamp is not converted to Perfetto's clock domain and
        // will get out of sync with other timestamps Perfetto knows about, including
        // the automatic trace event "ts" timestamp. startTime is included for
        // backward compatibility with the tracing protocol but the value of "ts"
        // should be used instead (it is recorded nearly immediately after).
        rt::scoped!(unique_ptr<TracedValue, default_delete<TracedValue>>, value = TracedValue::create());
        value.set_double(c"startTime".p(), self.start_time.since_origin().in_microseconds() as f64);
        value.set_string_str(c"source".p(), to_string(self.options.profile_source()));
        let mut trace_event_unique_category_group_enabled =
            Ptr::new(acquire_load_isize(TRACE_EVENT_UNIQUE_ATOMIC625.p().raw()) as usize as *mut u8);
        if trace_event_unique_category_group_enabled.is_null() {
            let object = TraceEventHelper::get_tracing_controller();
            trace_event_unique_category_group_enabled = Ptr::new(((*object.cast::<Ptr<TracingControllerVtable>>())
                .get_category_group_enabled)(
                object.raw(),
                c"disabled-by-default-v8.cpu_profiler".as_ptr(),
            ));
            release_store_isize(
                TRACE_EVENT_UNIQUE_ATOMIC625.p().raw(),
                trace_event_unique_category_group_enabled.raw() as usize as isize,
            );
        }
        if (relaxed_load_i8(trace_event_unique_category_group_enabled.raw() as *const i8) as i32
            & (ENABLED_FOR_RECORDING_CATEGORY_GROUP_ENABLED_FLAGS as i32
                | ENABLED_FOR_EVENT_CALLBACK_CATEGORY_GROUP_ENABLED_FLAGS as i32))
            != 0
        {
            let mut trace_event_flags: u32 = 0 | (1 << 1);
            let trace_event_trace_id = TraceID::new_u32(self.id, trace_event_flags.p());
            add_trace_event_with_arg1_name_traced_value(
                b'P' as i8,
                trace_event_unique_category_group_enabled,
                c"Profile".p(),
                trace_event_trace_id.scope(),
                trace_event_trace_id.raw_id(),
                NO_ID,
                trace_event_flags,
                c"data".p(),
                value.p(),
            );
        }
        if self.delegate.to_bool() {
            self.delegate.set_id(self.id);
        }
        if self.options.has_filter_context() {
            let raw_filter_context = self.options.raw_filter_context().raw() as usize;
            self.context_filter.set_native_context_address(raw_filter_context);
        }
    }
}

impl CpuProfile {
    pub unsafe fn stream_pending_trace_events(&self) {
        rt::object!(vector<Ptr<ProfileNode>, allocator<Ptr<ProfileNode>>>, mut pending_nodes = self.top_down.take_pending_nodes());
        if pending_nodes.empty() && self.samples.empty() {
            return;
        }
        rt::scoped!(unique_ptr<TracedValue, default_delete<TracedValue>>, value = TracedValue::create());
        value.set_string_str(c"source".p(), to_string(self.options.profile_source()));
        if !pending_nodes.empty() || self.streaming_next_sample != self.samples.size() {
            value.begin_dictionary_with_name(c"cpuProfile".p());
            if !pending_nodes.empty() {
                value.begin_array_with_name(c"nodes".p());
                for node in rt::values(pending_nodes.begin_mut().__i, pending_nodes.end_mut().__i) {
                    value.begin_dictionary();
                    build_node_value(node, value.get());
                    value.end_dictionary();
                }
                value.end_array();
            }
            if self.streaming_next_sample != self.samples.size() {
                value.begin_array_with_name(c"samples".p());
                let mut i = self.streaming_next_sample;
                while i < self.samples.size() {
                    value.append_integer(self.samples.index_mut::<9>(i).node.id() as i32);
                    i += 1;
                }
                value.end_array();
                value.begin_dictionary_with_name(c"trace_ids".p());
                let mut i = self.streaming_next_sample;
                while i < self.samples.size() {
                    'next: {
                        if !self.samples.index_mut::<9>(i).trace_id.has_value() {
                            break 'next;
                        }
                        rt::temp!(t, string);
                        value.set_unsigned_integer(
                            ({
                                to_string_usize(t.p().raw(), *self.samples.index_mut::<9>(i).trace_id.value());
                                t.live()
                            })
                            .c_str(),
                            self.samples.index_mut::<9>(i).node.id() as usize,
                        );
                    }
                    i += 1;
                }
                value.end_dictionary();
            }
            value.end_dictionary();
        }
        if self.streaming_next_sample != self.samples.size() {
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
            value.begin_array_with_name(c"timeDeltas".p());
            let mut last_timestamp: TimeTicks = if self.streaming_next_sample != 0 {
                self.samples.index_mut::<9>(self.streaming_next_sample.wrapping_sub(1)).timestamp
            } else {
                self.start_time()
            };
            let mut i = self.streaming_next_sample;
            while i < self.samples.size() {
                value.append_integer(
                    self.samples.index_mut::<9>(i).timestamp.sub(last_timestamp).in_microseconds() as i32
                );
                last_timestamp = self.samples.index_mut::<9>(i).timestamp;
                i += 1;
            }
            value.end_array();
            let has_non_zero_lines = any_of(
                self.samples.begin_mut::<9>().add::<9>(self.streaming_next_sample as isize),
                self.samples.end_mut::<9>(),
                |sample: Ptr<CpuProfileSampleInfo>| sample.line_and_column.line != 0,
            );
            if has_non_zero_lines {
                value.begin_array_with_name(c"lines".p());
                let mut i = self.streaming_next_sample;
                while i < self.samples.size() {
                    value.append_integer(self.samples.index_mut::<9>(i).line_and_column.line);
                    i += 1;
                }
                value.end_array();
                value.begin_array_with_name(c"columns".p());
                let mut i = self.streaming_next_sample;
                while i < self.samples.size() {
                    value.append_integer(self.samples.index_mut::<9>(i).line_and_column.column);
                    i += 1;
                }
                value.end_array();
            }
            self.m().streaming_next_sample = self.samples.size();
        }
        let mut trace_event_unique_category_group_enabled =
            Ptr::new(acquire_load_isize(TRACE_EVENT_UNIQUE_ATOMIC802.p().raw()) as usize as *mut u8);
        if trace_event_unique_category_group_enabled.is_null() {
            let object = TraceEventHelper::get_tracing_controller();
            trace_event_unique_category_group_enabled = Ptr::new(((*object.cast::<Ptr<TracingControllerVtable>>())
                .get_category_group_enabled)(
                object.raw(),
                c"disabled-by-default-v8.cpu_profiler".as_ptr(),
            ));
            release_store_isize(
                TRACE_EVENT_UNIQUE_ATOMIC802.p().raw(),
                trace_event_unique_category_group_enabled.raw() as usize as isize,
            );
        }
        if (relaxed_load_i8(trace_event_unique_category_group_enabled.raw() as *const i8) as i32
            & (ENABLED_FOR_RECORDING_CATEGORY_GROUP_ENABLED_FLAGS as i32
                | ENABLED_FOR_EVENT_CALLBACK_CATEGORY_GROUP_ENABLED_FLAGS as i32))
            != 0
        {
            let mut trace_event_flags: u32 = 0 | (1 << 1);
            let trace_event_trace_id = TraceID::new_u32(self.id, trace_event_flags.p());
            add_trace_event_with_arg1_name_traced_value(
                b'P' as i8,
                trace_event_unique_category_group_enabled,
                c"ProfileChunk".p(),
                trace_event_trace_id.scope(),
                trace_event_trace_id.raw_id(),
                NO_ID,
                trace_event_flags,
                c"data".p(),
                value.p(),
            );
        }
    }
}

impl CpuProfile {
    pub unsafe fn finish_profile(&self) {
        self.m().end_time = TimeTicks::now();
        // Stop tracking context movements after profiling stops.
        self.context_filter.set_native_context_address(NULL_ADDRESS);
        self.stream_pending_trace_events();
        rt::scoped!(unique_ptr<TracedValue, default_delete<TracedValue>>, value = TracedValue::create());
        value.set_string_str(c"source".p(), to_string(self.options.profile_source()));
        // The endTime timestamp is not converted to Perfetto's clock domain and will
        // get out of sync with other timestamps Perfetto knows about, including the
        // automatic trace event "ts" timestamp. endTime is included for backward
        // compatibility with the tracing protocol: its presence in "data" is used by
        // devtools to identify the last ProfileChunk but the value of "ts" should be
        // used instead (it is recorded nearly immediately after).
        value.set_double(c"endTime".p(), self.end_time.since_origin().in_microseconds() as f64);
        let mut trace_event_unique_category_group_enabled =
            Ptr::new(acquire_load_isize(TRACE_EVENT_UNIQUE_ATOMIC820.p().raw()) as usize as *mut u8);
        if trace_event_unique_category_group_enabled.is_null() {
            let object = TraceEventHelper::get_tracing_controller();
            trace_event_unique_category_group_enabled = Ptr::new(((*object.cast::<Ptr<TracingControllerVtable>>())
                .get_category_group_enabled)(
                object.raw(),
                c"disabled-by-default-v8.cpu_profiler".as_ptr(),
            ));
            release_store_isize(
                TRACE_EVENT_UNIQUE_ATOMIC820.p().raw(),
                trace_event_unique_category_group_enabled.raw() as usize as isize,
            );
        }
        if (relaxed_load_i8(trace_event_unique_category_group_enabled.raw() as *const i8) as i32
            & (ENABLED_FOR_RECORDING_CATEGORY_GROUP_ENABLED_FLAGS as i32
                | ENABLED_FOR_EVENT_CALLBACK_CATEGORY_GROUP_ENABLED_FLAGS as i32))
            != 0
        {
            let mut trace_event_flags: u32 = 0 | (1 << 1);
            let trace_event_trace_id = TraceID::new_u32(self.id, trace_event_flags.p());
            add_trace_event_with_arg1_name_traced_value(
                b'P' as i8,
                trace_event_unique_category_group_enabled,
                c"ProfileChunk".p(),
                trace_event_trace_id.scope(),
                trace_event_trace_id.raw_id(),
                NO_ID,
                trace_event_flags,
                c"data".p(),
                value.p(),
            );
        }
    }
}
