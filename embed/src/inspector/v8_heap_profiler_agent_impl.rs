// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/inspector/v8-heap-profiler-agent-impl.cc, src/inspector/v8-heap-profiler-agent-impl.h
// What libv8.so has in another form than src/inspector/v8_heap_profiler_agent_impl.rs, or alone.

use super::*;
use crate::include::v8_inspector::V8InspectorClientVtable;
use crate::include::v8_platform::TaskRunnerVtable;
use crate::include::v8_profiler::AllocationProfileVtable;
use crate::src::inspector::v8_inspector_session_impl::V8InspectorSessionImplVtable;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapSnapshotProgressVtable {
    pub destroy: unsafe extern "C" fn(*mut HeapSnapshotProgress),
    pub delete: unsafe extern "C" fn(*mut HeapSnapshotProgress),
    pub report_progress_value: unsafe extern "C" fn(*mut HeapSnapshotProgress, u32, u32) -> u32,
}

unsafe extern "C" fn heap_snapshot_progress_vtable_destroy(p0: *mut HeapSnapshotProgress) { (*p0).destroy() }

unsafe extern "C" fn heap_snapshot_progress_vtable_delete(p0: *mut HeapSnapshotProgress) {
    (*p0).destroy();
    rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
}

unsafe extern "C" fn heap_snapshot_progress_vtable_report_progress_value(
    p0: *mut HeapSnapshotProgress,
    p1: u32,
    p2: u32,
) -> u32 {
    (*p0).report_progress_value(p1, p2) as u32
}

pub static HEAP_SNAPSHOT_PROGRESS_VTABLE: rt::Const<(rt::VTable<HeapSnapshotProgressVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: HeapSnapshotProgressVtable {
            destroy: heap_snapshot_progress_vtable_destroy,
            delete: heap_snapshot_progress_vtable_delete,
            report_progress_value: heap_snapshot_progress_vtable_report_progress_value,
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ContextNameResolverVtable {
    pub get_name: unsafe extern "C" fn(*mut ContextNameResolver, u64) -> *const i8,
    pub destroy: unsafe extern "C" fn(*mut ContextNameResolver),
    pub delete: unsafe extern "C" fn(*mut ContextNameResolver),
}

unsafe extern "C" fn context_name_resolver_vtable_get_name(p0: *mut ContextNameResolver, p1: u64) -> *const i8 {
    (*p0).get_name(rt::same_bytes(p1)).raw()
}

unsafe extern "C" fn context_name_resolver_vtable_destroy(p0: *mut ContextNameResolver) { (*p0).destroy() }

unsafe extern "C" fn context_name_resolver_vtable_delete(p0: *mut ContextNameResolver) {
    (*p0).destroy();
    rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
}

pub static CONTEXT_NAME_RESOLVER_VTABLE: rt::Const<(rt::VTable<ContextNameResolverVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: ContextNameResolverVtable {
            get_name: context_name_resolver_vtable_get_name,
            destroy: context_name_resolver_vtable_destroy,
            delete: context_name_resolver_vtable_delete,
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapSnapshotOutputStreamVtable {
    pub destroy: unsafe extern "C" fn(*mut HeapSnapshotOutputStream),
    pub delete: unsafe extern "C" fn(*mut HeapSnapshotOutputStream),
    pub end_of_stream: unsafe extern "C" fn(*mut HeapSnapshotOutputStream),
    pub get_chunk_size: unsafe extern "C" fn(*mut HeapSnapshotOutputStream) -> i32,
    pub write_ascii_chunk: unsafe extern "C" fn(*mut HeapSnapshotOutputStream, *mut i8, i32) -> u32,
    pub write_heap_stats_chunk: unsafe extern "C" fn(*mut HeapSnapshotOutputStream, *mut HeapStatsUpdate, i32) -> u32,
}

unsafe extern "C" fn heap_snapshot_output_stream_vtable_destroy(p0: *mut HeapSnapshotOutputStream) { (*p0).destroy() }

unsafe extern "C" fn heap_snapshot_output_stream_vtable_delete(p0: *mut HeapSnapshotOutputStream) {
    (*p0).destroy();
    rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
}

unsafe extern "C" fn heap_snapshot_output_stream_vtable_end_of_stream(p0: *mut HeapSnapshotOutputStream) {
    (*p0).end_of_stream()
}

unsafe extern "C" fn heap_snapshot_output_stream_vtable_get_chunk_size(p0: *mut HeapSnapshotOutputStream) -> i32 {
    (*p0).get_chunk_size()
}

unsafe extern "C" fn heap_snapshot_output_stream_vtable_write_ascii_chunk(
    p0: *mut HeapSnapshotOutputStream,
    p1: *mut i8,
    p2: i32,
) -> u32 {
    (*p0).write_ascii_chunk(Ptr::new(p1), p2) as u32
}

unsafe extern "C" fn heap_snapshot_output_stream_vtable_write_heap_stats_chunk(
    p0: *mut HeapSnapshotOutputStream,
    p1: *mut HeapStatsUpdate,
    p2: i32,
) -> u32 {
    Ptr::new(p0 as *mut OutputStream).write_heap_stats_chunk(Ptr::new(p1), p2) as u32
}

pub static HEAP_SNAPSHOT_OUTPUT_STREAM_VTABLE: rt::Const<(rt::VTable<HeapSnapshotOutputStreamVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: HeapSnapshotOutputStreamVtable {
            destroy: heap_snapshot_output_stream_vtable_destroy,
            delete: heap_snapshot_output_stream_vtable_delete,
            end_of_stream: heap_snapshot_output_stream_vtable_end_of_stream,
            get_chunk_size: heap_snapshot_output_stream_vtable_get_chunk_size,
            write_ascii_chunk: heap_snapshot_output_stream_vtable_write_ascii_chunk,
            write_heap_stats_chunk: heap_snapshot_output_stream_vtable_write_heap_stats_chunk,
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InspectableHeapObjectVtable {
    pub get: unsafe extern "C" fn(*mut InspectableHeapObject, u64) -> u64,
    pub destroy: unsafe extern "C" fn(*mut InspectableHeapObject),
    pub delete: unsafe extern "C" fn(*mut InspectableHeapObject),
}

unsafe extern "C" fn inspectable_heap_object_vtable_get(p0: *mut InspectableHeapObject, p1: u64) -> u64 {
    rt::same_bytes((*p0).get(rt::same_bytes(p1)))
}

unsafe extern "C" fn inspectable_heap_object_vtable_destroy(p0: *mut InspectableHeapObject) { (*p0).destroy() }

unsafe extern "C" fn inspectable_heap_object_vtable_delete(p0: *mut InspectableHeapObject) {
    (*p0).destroy();
    rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
}

pub static INSPECTABLE_HEAP_OBJECT_VTABLE: rt::Const<(rt::VTable<InspectableHeapObjectVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: InspectableHeapObjectVtable {
            get: inspectable_heap_object_vtable_get,
            destroy: inspectable_heap_object_vtable_destroy,
            delete: inspectable_heap_object_vtable_delete,
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapStatsStreamVtable {
    pub destroy: unsafe extern "C" fn(*mut HeapStatsStream),
    pub delete: unsafe extern "C" fn(*mut HeapStatsStream),
    pub end_of_stream: unsafe extern "C" fn(*mut HeapStatsStream),
    pub get_chunk_size: unsafe extern "C" fn(*mut HeapStatsStream) -> i32,
    pub write_ascii_chunk: unsafe extern "C" fn(*mut HeapStatsStream, *mut i8, i32) -> u32,
    pub write_heap_stats_chunk: unsafe extern "C" fn(*mut HeapStatsStream, *mut HeapStatsUpdate, i32) -> u32,
}

unsafe extern "C" fn heap_stats_stream_vtable_destroy(p0: *mut HeapStatsStream) { (*p0).destroy() }

unsafe extern "C" fn heap_stats_stream_vtable_delete(p0: *mut HeapStatsStream) {
    (*p0).destroy();
    rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
}

unsafe extern "C" fn heap_stats_stream_vtable_end_of_stream(p0: *mut HeapStatsStream) { (*p0).end_of_stream() }

unsafe extern "C" fn heap_stats_stream_vtable_get_chunk_size(p0: *mut HeapStatsStream) -> i32 {
    Ptr::new(p0 as *mut OutputStream).get_chunk_size()
}

unsafe extern "C" fn heap_stats_stream_vtable_write_ascii_chunk(p0: *mut HeapStatsStream, p1: *mut i8, p2: i32) -> u32 {
    (*p0).write_ascii_chunk(Ptr::new(p1), p2) as u32
}

unsafe extern "C" fn heap_stats_stream_vtable_write_heap_stats_chunk(
    p0: *mut HeapStatsStream,
    p1: *mut HeapStatsUpdate,
    p2: i32,
) -> u32 {
    (*p0).write_heap_stats_chunk(Ptr::new(p1), p2) as u32
}

pub static HEAP_STATS_STREAM_VTABLE: rt::Const<(rt::VTable<HeapStatsStreamVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: HeapStatsStreamVtable {
        destroy: heap_stats_stream_vtable_destroy,
        delete: heap_stats_stream_vtable_delete,
        end_of_stream: heap_stats_stream_vtable_end_of_stream,
        get_chunk_size: heap_stats_stream_vtable_get_chunk_size,
        write_ascii_chunk: heap_stats_stream_vtable_write_ascii_chunk,
        write_heap_stats_chunk: heap_stats_stream_vtable_write_heap_stats_chunk,
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct V8HeapProfilerAgentImplGCTaskVtable {
    pub destroy: unsafe extern "C" fn(*mut V8HeapProfilerAgentImplGCTask),
    pub delete: unsafe extern "C" fn(*mut V8HeapProfilerAgentImplGCTask),
    pub run: unsafe extern "C" fn(*mut V8HeapProfilerAgentImplGCTask),
}

unsafe extern "C" fn v8_heap_profiler_agent_impl_gc_task_vtable_destroy(p0: *mut V8HeapProfilerAgentImplGCTask) {
    (*p0).destroy()
}

unsafe extern "C" fn v8_heap_profiler_agent_impl_gc_task_vtable_delete(p0: *mut V8HeapProfilerAgentImplGCTask) {
    (*p0).destroy();
    rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
}

unsafe extern "C" fn v8_heap_profiler_agent_impl_gc_task_vtable_run(p0: *mut V8HeapProfilerAgentImplGCTask) {
    (*p0).run()
}

pub static V8_HEAP_PROFILER_AGENT_IMPL_GC_TASK_VTABLE: rt::Const<(rt::VTable<V8HeapProfilerAgentImplGCTaskVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: V8HeapProfilerAgentImplGCTaskVtable {
            destroy: v8_heap_profiler_agent_impl_gc_task_vtable_destroy,
            delete: v8_heap_profiler_agent_impl_gc_task_vtable_delete,
            run: v8_heap_profiler_agent_impl_gc_task_vtable_run,
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapSnapshotTaskVtable {
    pub destroy: unsafe extern "C" fn(*mut HeapSnapshotTask),
    pub delete: unsafe extern "C" fn(*mut HeapSnapshotTask),
    pub run: unsafe extern "C" fn(*mut HeapSnapshotTask),
}

unsafe extern "C" fn heap_snapshot_task_vtable_destroy(p0: *mut HeapSnapshotTask) { (*p0).destroy() }

unsafe extern "C" fn heap_snapshot_task_vtable_delete(p0: *mut HeapSnapshotTask) {
    (*p0).destroy();
    rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
}

unsafe extern "C" fn heap_snapshot_task_vtable_run(p0: *mut HeapSnapshotTask) { (*p0).run() }

pub static HEAP_SNAPSHOT_TASK_VTABLE: rt::Const<(rt::VTable<HeapSnapshotTaskVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: HeapSnapshotTaskVtable {
        destroy: heap_snapshot_task_vtable_destroy,
        delete: heap_snapshot_task_vtable_delete,
        run: heap_snapshot_task_vtable_run,
    },
},));

impl V8HeapProfilerAgentImpl {
    pub unsafe fn take_heap_snapshot(
        &self,
        report_progress: optional_2<bool>,
        treat_global_objects_as_roots: optional_2<bool>,
        capture_numeric_value: optional_2<bool>,
        expose_internals: optional_2<bool>,
        mut callback: unique_ptr<TakeHeapSnapshotCallback, default_delete<TakeHeapSnapshotCallback>>,
    ) {
        let _callback = rt::guard(callback.p());
        let mut protocol_options = HeapSnapshotProtocolOptions::new(
            report_progress,
            treat_global_objects_as_roots,
            capture_numeric_value,
            expose_internals,
        );
        rt::scoped!(
            shared_ptr<TaskRunner>,
            task_runner = get_current_platform().get_foreground_task_runner(self.m_isolate)
        );
        // Heap snapshots can be more accurate if we wait until the stack is empty and
        // run the garbage collector without conservative stack scanning, as done in
        // V8HeapProfilerAgentImpl::collectGarbage. However, heap snapshots can also
        // be requested while paused in the debugger, in which case the snapshot must
        // be taken immediately with conservative stack scanning enabled.
        if self.m_session.inspector().debugger().is_paused()
            || !{
                let object = task_runner.arrow();
                ((*object.cast::<Ptr<TaskRunnerVtable>>()).non_nestable_tasks_enabled)(object.raw())
            }
        {
            rt::object!(
                DispatchResponse,
                response =
                    self.take_heap_snapshot_now(protocol_options.p(), EmbedderStackState::MayContainHeapPointers)
            );
            if response.is_success() {
                callback.arrow().cast::<TakeHeapSnapshotCallbackImpl>().send_success();
            } else {
                callback.arrow().cast::<TakeHeapSnapshotCallbackImpl>().send_failure(response);
            }
            return;
        }
        rt::scoped!(unique_ptr<HeapSnapshotTask, default_delete<HeapSnapshotTask>>, task = make_unique_with_args_heap_snapshot_task(self.p(), self.m_async_callbacks, protocol_options.p(), callback.p()));
        self.m_async_callbacks.m_heap_snapshot_tasks.push_back_move(task.get());
        task_runner.post_non_nestable_task(
            unique_ptr::<Task, default_delete<Task>>::from_unique_ptr(task.p()),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_316_VALUE.p() }),
        );
    }

    pub unsafe fn get_object_by_heap_object_id(
        &self,
        ret: Ptr<DispatchResponse>,
        heap_snapshot_object_id: Ptr<String16>,
        object_group: Ptr<OptionalString16>,
        result: Ptr<unique_ptr<RemoteObject, default_delete<RemoteObject>>>,
    ) {
        let mut ok = false;
        let id = heap_snapshot_object_id.to_integer(ok.p());
        if !ok {
            DispatchResponse::server_error(
                ret,
                Ptr::to(
                    &mut rt::scoped(string::with_value(
                        c"Invalid heap snapshot object id".p(),
                        rt::zeroed!(allocator<i8>),
                    ))
                    .0,
                ),
            );
            return;
        }
        let _handles = rt::scoped(HandleScope::new(self.m_isolate));
        let heap_object = object_by_heap_object_id(self.m_isolate, id);
        if heap_object.base.is_empty() {
            DispatchResponse::server_error(
                ret,
                Ptr::to(
                    &mut rt::scoped(string::with_value(c"Object is not available".p(), rt::zeroed!(allocator<i8>))).0,
                ),
            );
            return;
        }
        let object = self.m_session.inspector().client();
        if !((*object.cast::<Ptr<V8InspectorClientVtable>>()).is_inspectable_heap_object)(
            object.raw(),
            rt::same_bytes(heap_object),
        ) {
            DispatchResponse::server_error(
                ret,
                Ptr::to(
                    &mut rt::scoped(string::with_value(c"Object is not available".p(), rt::zeroed!(allocator<i8>))).0,
                ),
            );
            return;
        }
        let mut creation_context = Local::<Context>::new();
        if !heap_object.get_creation_context_with_isolate(self.m_isolate).to_local(creation_context.p()) {
            DispatchResponse::server_error(
                ret,
                Ptr::to(
                    &mut rt::scoped(string::with_value(c"Object is not available".p(), rt::zeroed!(allocator<i8>))).0,
                ),
            );
            return;
        }
        {
            rt::temp!(t, String16);
            rt::scoped!(unique_ptr<RemoteObject, default_delete<RemoteObject>>, t_2 = self.m_session.wrap_object_string16(creation_context, Local::from_local_object(heap_object), {
                object_group.value_or_i8_array(t.p(), Ptr::new(rt::EMPTY.as_ptr() as *mut [i8; 1]));
                t.live()
            }, false));
            result.assign_move::<(), (), ()>(t_2.p());
        }
        if !result.to_bool() {
            DispatchResponse::server_error(
                ret,
                Ptr::to(
                    &mut rt::scoped(string::with_value(c"Object is not available".p(), rt::zeroed!(allocator<i8>))).0,
                ),
            );
            return;
        }
        DispatchResponse::success(ret);
    }

    pub unsafe fn add_inspected_heap_object(
        &self,
        ret: Ptr<DispatchResponse>,
        inspected_heap_object_id: Ptr<String16>,
    ) {
        let mut ok = false;
        let id = inspected_heap_object_id.to_integer(ok.p());
        if !ok {
            DispatchResponse::server_error(
                ret,
                Ptr::to(
                    &mut rt::scoped(string::with_value(
                        c"Invalid heap snapshot object id".p(),
                        rt::zeroed!(allocator<i8>),
                    ))
                    .0,
                ),
            );
            return;
        }
        let _handles = rt::scoped(HandleScope::new(self.m_isolate));
        let heap_object = object_by_heap_object_id(self.m_isolate, id);
        if heap_object.base.is_empty() {
            DispatchResponse::server_error(
                ret,
                Ptr::to(
                    &mut rt::scoped(string::with_value(c"Object is not available".p(), rt::zeroed!(allocator<i8>))).0,
                ),
            );
            return;
        }
        let object = self.m_session.inspector().client();
        if !((*object.cast::<Ptr<V8InspectorClientVtable>>()).is_inspectable_heap_object)(
            object.raw(),
            rt::same_bytes(heap_object),
        ) {
            DispatchResponse::server_error(
                ret,
                Ptr::to(
                    &mut rt::scoped(string::with_value(c"Object is not available".p(), rt::zeroed!(allocator<i8>))).0,
                ),
            );
            return;
        }
        ((*self.m_session.cast::<Ptr<V8InspectorSessionImplVtable>>()).add_inspected_object)(self.m_session.raw(), rt::same_bytes(unique_ptr::<V8InspectorSessionInspectable, default_delete<V8InspectorSessionInspectable>>::from_unique_ptr(Ptr::to(&mut rt::scoped(unique_ptr::<InspectableHeapObject, default_delete<InspectableHeapObject>>::with_ptr(rt::new_at(rt::operator_new(size_of::<InspectableHeapObject>()).cast::<InspectableHeapObject>(), InspectableHeapObject::new(id)))).0))));
        DispatchResponse::success(ret);
    }

    pub unsafe fn request_heap_stats_update(&self) {
        let mut stream = HeapStatsStream::new(self.m_frontend.p());
        let last_seen_object_id = self.m_isolate.get_heap_profiler().get_heap_stats(stream.p().cast(), Ptr::null());
        self.m_frontend.last_seen_object_id(last_seen_object_id as i32, {
            let object = self.m_session.inspector().client();
            ((*object.cast::<Ptr<V8InspectorClientVtable>>()).current_time_ms)(object.raw())
        });
    }

    pub unsafe extern "C" fn on_timer_c(p0: *mut rt::c_void) { Self::on_timer(Ptr::new(p0)) }
}

impl V8HeapProfilerAgentImpl {
    pub unsafe fn on_timer_impl(&self) {
        let start = TimeTicks::now();
        self.request_heap_stats_update();
        let elapsed = TimeTicks::now().sub(start);
        if self.m_has_timer {
            // requestHeapStatsUpdate can take a long time on large heaps. To ensure
            // that there is still some time for the thread to make progress on running
            // JavaScript or doing other useful work, we'll adjust the timer delay here.
            let min_acceptable_delay = *max(Ptr::to(&mut elapsed.mul(2)), DEFAULT_TIMER_DELAY_STATIC.p());
            let ideal_delay = *max(Ptr::to(&mut elapsed.mul(3)), DEFAULT_TIMER_DELAY_STATIC.p());
            let max_acceptable_delay = *max(Ptr::to(&mut elapsed.mul(4)), DEFAULT_TIMER_DELAY_STATIC.p());
            if self.m_timer_delay_in_seconds < min_acceptable_delay.in_seconds_f()
                || self.m_timer_delay_in_seconds > max_acceptable_delay.in_seconds_f()
            {
                // The existing timer's speed is not very close to ideal, so cancel it and
                // start a new timer.
                let object = self.m_session.inspector().client();
                ((*object.cast::<Ptr<V8InspectorClientVtable>>()).cancel_timer)(
                    object.raw(),
                    self.p().raw() as *mut rt::c_void,
                );
                self.m().m_timer_delay_in_seconds = ideal_delay.in_seconds_f();
                let object_2 = self.m_session.inspector().client();
                ((*object_2.cast::<Ptr<V8InspectorClientVtable>>()).start_repeating_timer)(
                    object_2.raw(),
                    self.m_timer_delay_in_seconds,
                    Some(Self::on_timer_c),
                    self.p().raw() as *mut rt::c_void,
                );
            }
        }
    }

    pub unsafe fn start_tracking_heap_objects_internal(&self, track_allocations: bool) {
        self.m_isolate.get_heap_profiler().start_tracking_heap_objects(track_allocations);
        if !self.m_has_timer {
            self.m().m_has_timer = true;
            self.m().m_timer_delay_in_seconds = DEFAULT_TIMER_DELAY_STATIC.p().in_seconds_f();
            let object = self.m_session.inspector().client();
            ((*object.cast::<Ptr<V8InspectorClientVtable>>()).start_repeating_timer)(
                object.raw(),
                self.m_timer_delay_in_seconds,
                Some(Self::on_timer_c),
                self.p().raw() as *mut rt::c_void,
            );
        }
    }

    pub unsafe fn stop_tracking_heap_objects_internal(&self) {
        if self.m_has_timer {
            let object = self.m_session.inspector().client();
            ((*object.cast::<Ptr<V8InspectorClientVtable>>()).cancel_timer)(
                object.raw(),
                self.p().raw() as *mut rt::c_void,
            );
            self.m().m_has_timer = false;
        }
        self.m_isolate.get_heap_profiler().stop_tracking_heap_objects();
        {
            rt::temp!(t, String16);
            self.m_state.set_boolean(
                {
                    t.p().construct_from_str(HEAP_OBJECTS_TRACKING_ENABLED.p().cast());
                    t.live()
                },
                false,
            );
        }
        rt::temp!(t, String16);
        self.m_state.set_boolean(
            {
                t.p().construct_from_str(ALLOCATION_TRACKING_ENABLED.p().cast());
                t.live()
            },
            false,
        );
    }
}

impl V8HeapProfilerAgentImpl {
    pub unsafe fn get_sampling_profile(
        &self,
        ret: Ptr<DispatchResponse>,
        profile: Ptr<unique_ptr<SamplingHeapProfile, default_delete<SamplingHeapProfile>>>,
    ) {
        let profiler = self.m_isolate.get_heap_profiler();
        // Need a scope as v8::AllocationProfile contains Local handles.
        let _scope = rt::scoped(HandleScope::new(self.m_isolate));
        rt::scoped!(unique_ptr<AllocationProfile, default_delete<AllocationProfile>>, v8_profile = unique_ptr::<AllocationProfile, default_delete<AllocationProfile>>::with_ptr(profiler.get_allocation_profile()));
        if !v8_profile.to_bool() {
            DispatchResponse::server_error(
                ret,
                Ptr::to(
                    &mut rt::scoped(string::with_value(
                        c"V8 sampling heap profiler was not started.".p(),
                        rt::zeroed!(allocator<i8>),
                    ))
                    .0,
                ),
            );
            return;
        }
        let object = v8_profile.arrow();
        let root = Ptr::new(((*object.cast::<Ptr<AllocationProfileVtable>>()).get_root_node)(object.raw()));
        rt::scoped!(unique_ptr<VectorSamplingHeapProfileSample, default_delete<VectorSamplingHeapProfileSample>>, samples = make_unique::<_, unique_ptr<VectorSamplingHeapProfileSample, default_delete<VectorSamplingHeapProfileSample>>>(VectorSamplingHeapProfileSample::new()));
        let object_2 = v8_profile.arrow();
        let range = Ptr::new(((*object_2.cast::<Ptr<AllocationProfileVtable>>()).get_samples)(object_2.raw()));
        for sample in rt::each(range.begin().__i, range.end().__i) {
            samples.emplace_back_with_arg::<unique_ptr<SamplingHeapProfileSample, default_delete<SamplingHeapProfileSample>>, Ptr<unique_ptr<SamplingHeapProfileSample, default_delete<SamplingHeapProfileSample>>>>(Ptr::to(&mut rt::scoped(Ptr::to(&mut rt::scoped(SamplingHeapProfileSample::create()).0).set_size(sample.size.wrapping_mul(sample.count as usize) as f64).set_node_id(sample.node_id as i32).set_ordinal(sample.sample_id as f64).build()).0));
        }
        profile.assign_move::<(), (), ()>(Ptr::to(
            &mut rt::scoped(
                Ptr::to(&mut rt::scoped(SamplingHeapProfile::create()).0)
                    .set_head(build_samping_heap_profile_node(self.m_isolate, root))
                    .set_samples(unique_ptr::new_move(samples.p()))
                    .build(),
            )
            .0,
        ));
        DispatchResponse::success(ret);
    }
}
