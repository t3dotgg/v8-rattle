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

unsafe extern "C" fn heap_snapshot_progress_vtable_destroy(p0: *mut HeapSnapshotProgress) {
    HeapSnapshotProgress::destroy(p0)
}

unsafe extern "C" fn heap_snapshot_progress_vtable_delete(p0: *mut HeapSnapshotProgress) {
    HeapSnapshotProgress::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}

unsafe extern "C" fn heap_snapshot_progress_vtable_report_progress_value(
    p0: *mut HeapSnapshotProgress,
    p1: u32,
    p2: u32,
) -> u32 {
    HeapSnapshotProgress::report_progress_value(p0, p1, p2) as u32
}

pub static HEAP_SNAPSHOT_PROGRESS_VTABLE: rt::Const<(rt::VTable<HeapSnapshotProgressVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: HeapSnapshotProgressVtable {
            destroy: heap_snapshot_progress_vtable_destroy,
            delete: heap_snapshot_progress_vtable_delete,
            report_progress_value: heap_snapshot_progress_vtable_report_progress_value,
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ContextNameResolverVtable {
    pub get_name: unsafe extern "C" fn(*mut ContextNameResolver, usize) -> *const i8,
    pub destroy: unsafe extern "C" fn(*mut ContextNameResolver),
    pub delete: unsafe extern "C" fn(*mut ContextNameResolver),
}

unsafe extern "C" fn context_name_resolver_vtable_get_name(p0: *mut ContextNameResolver, p1: usize) -> *const i8 {
    ContextNameResolver::get_name(p0, rt::same_bytes(p1))
}

unsafe extern "C" fn context_name_resolver_vtable_destroy(p0: *mut ContextNameResolver) {
    ContextNameResolver::destroy(p0)
}

unsafe extern "C" fn context_name_resolver_vtable_delete(p0: *mut ContextNameResolver) {
    ContextNameResolver::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}

pub static CONTEXT_NAME_RESOLVER_VTABLE: rt::Const<(rt::VTable<ContextNameResolverVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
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

unsafe extern "C" fn heap_snapshot_output_stream_vtable_destroy(p0: *mut HeapSnapshotOutputStream) {
    HeapSnapshotOutputStream::destroy(p0)
}

unsafe extern "C" fn heap_snapshot_output_stream_vtable_delete(p0: *mut HeapSnapshotOutputStream) {
    HeapSnapshotOutputStream::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}

unsafe extern "C" fn heap_snapshot_output_stream_vtable_end_of_stream(p0: *mut HeapSnapshotOutputStream) {
    HeapSnapshotOutputStream::end_of_stream(p0)
}

unsafe extern "C" fn heap_snapshot_output_stream_vtable_get_chunk_size(p0: *mut HeapSnapshotOutputStream) -> i32 {
    HeapSnapshotOutputStream::get_chunk_size(p0)
}

unsafe extern "C" fn heap_snapshot_output_stream_vtable_write_ascii_chunk(
    p0: *mut HeapSnapshotOutputStream,
    p1: *mut i8,
    p2: i32,
) -> u32 {
    HeapSnapshotOutputStream::write_ascii_chunk(p0, p1, p2) as u32
}

unsafe extern "C" fn heap_snapshot_output_stream_vtable_write_heap_stats_chunk(
    p0: *mut HeapSnapshotOutputStream,
    p1: *mut HeapStatsUpdate,
    p2: i32,
) -> u32 {
    OutputStream::write_heap_stats_chunk(p0 as *mut OutputStream, p1, p2) as u32
}

pub static HEAP_SNAPSHOT_OUTPUT_STREAM_VTABLE: rt::Const<(rt::VTable<HeapSnapshotOutputStreamVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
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
    pub get: unsafe extern "C" fn(*mut InspectableHeapObject, usize) -> usize,
    pub destroy: unsafe extern "C" fn(*mut InspectableHeapObject),
    pub delete: unsafe extern "C" fn(*mut InspectableHeapObject),
}

unsafe extern "C" fn inspectable_heap_object_vtable_get(p0: *mut InspectableHeapObject, p1: usize) -> usize {
    rt::same_bytes(InspectableHeapObject::get(p0, rt::same_bytes(p1)))
}

unsafe extern "C" fn inspectable_heap_object_vtable_destroy(p0: *mut InspectableHeapObject) {
    InspectableHeapObject::destroy(p0)
}

unsafe extern "C" fn inspectable_heap_object_vtable_delete(p0: *mut InspectableHeapObject) {
    InspectableHeapObject::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}

pub static INSPECTABLE_HEAP_OBJECT_VTABLE: rt::Const<(rt::VTable<InspectableHeapObjectVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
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

unsafe extern "C" fn heap_stats_stream_vtable_destroy(p0: *mut HeapStatsStream) { HeapStatsStream::destroy(p0) }

unsafe extern "C" fn heap_stats_stream_vtable_delete(p0: *mut HeapStatsStream) {
    HeapStatsStream::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}

unsafe extern "C" fn heap_stats_stream_vtable_end_of_stream(p0: *mut HeapStatsStream) {
    HeapStatsStream::end_of_stream(p0)
}

unsafe extern "C" fn heap_stats_stream_vtable_get_chunk_size(p0: *mut HeapStatsStream) -> i32 {
    OutputStream::get_chunk_size(p0 as *mut OutputStream)
}

unsafe extern "C" fn heap_stats_stream_vtable_write_ascii_chunk(p0: *mut HeapStatsStream, p1: *mut i8, p2: i32) -> u32 {
    HeapStatsStream::write_ascii_chunk(p0, p1, p2) as u32
}

unsafe extern "C" fn heap_stats_stream_vtable_write_heap_stats_chunk(
    p0: *mut HeapStatsStream,
    p1: *mut HeapStatsUpdate,
    p2: i32,
) -> u32 {
    HeapStatsStream::write_heap_stats_chunk(p0, p1, p2) as u32
}

pub static HEAP_STATS_STREAM_VTABLE: rt::Const<(rt::VTable<HeapStatsStreamVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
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
    V8HeapProfilerAgentImplGCTask::destroy(p0)
}

unsafe extern "C" fn v8_heap_profiler_agent_impl_gc_task_vtable_delete(p0: *mut V8HeapProfilerAgentImplGCTask) {
    V8HeapProfilerAgentImplGCTask::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}

unsafe extern "C" fn v8_heap_profiler_agent_impl_gc_task_vtable_run(p0: *mut V8HeapProfilerAgentImplGCTask) {
    V8HeapProfilerAgentImplGCTask::run(p0)
}

pub static V8_HEAP_PROFILER_AGENT_IMPL_GC_TASK_VTABLE: rt::Const<(rt::VTable<V8HeapProfilerAgentImplGCTaskVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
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

unsafe extern "C" fn heap_snapshot_task_vtable_destroy(p0: *mut HeapSnapshotTask) { HeapSnapshotTask::destroy(p0) }

unsafe extern "C" fn heap_snapshot_task_vtable_delete(p0: *mut HeapSnapshotTask) {
    HeapSnapshotTask::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}

unsafe extern "C" fn heap_snapshot_task_vtable_run(p0: *mut HeapSnapshotTask) { HeapSnapshotTask::run(p0) }

pub static HEAP_SNAPSHOT_TASK_VTABLE: rt::Const<(rt::VTable<HeapSnapshotTaskVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HeapSnapshotTaskVtable {
        destroy: heap_snapshot_task_vtable_destroy,
        delete: heap_snapshot_task_vtable_delete,
        run: heap_snapshot_task_vtable_run,
    },
},));

impl V8HeapProfilerAgentImpl {
    pub unsafe fn take_heap_snapshot(
        this: *mut Self,
        report_progress: optional<bool>,
        treat_global_objects_as_roots: optional<bool>,
        capture_numeric_value: optional<bool>,
        expose_internals: optional<bool>,
        mut callback: unique_ptr<TakeHeapSnapshotCallback, default_delete<TakeHeapSnapshotCallback>>,
    ) {
        let _callback = rt::guard(&raw mut callback);
        let mut protocol_options = HeapSnapshotProtocolOptions::new(
            report_progress,
            treat_global_objects_as_roots,
            capture_numeric_value,
            expose_internals,
        );
        rt::scoped!(
            shared_ptr<TaskRunner>,
            task_runner = Platform::get_foreground_task_runner(get_current_platform(), (*this).m_isolate)
        );
        // Heap snapshots can be more accurate if we wait until the stack is empty and
        // run the garbage collector without conservative stack scanning, as done in
        // V8HeapProfilerAgentImpl::collectGarbage. However, heap snapshots can also
        // be requested while paused in the debugger, in which case the snapshot must
        // be taken immediately with conservative stack scanning enabled.
        if V8Debugger::is_paused(V8InspectorImpl::debugger(V8InspectorSessionImpl::inspector((*this).m_session)))
            || !{
                let object = task_runner.arrow() as *const TaskRunner;
                ((**(object as *const *const TaskRunnerVtable)).non_nestable_tasks_enabled)(object)
            }
        {
            rt::object!(
                DispatchResponse,
                response = Self::take_heap_snapshot_now(
                    this,
                    &raw const protocol_options,
                    EmbedderStackState::MayContainHeapPointers
                )
            );
            if DispatchResponse::is_success(response) {
                TakeHeapSnapshotCallbackImpl::send_success(callback.arrow() as *mut TakeHeapSnapshotCallbackImpl);
            } else {
                TakeHeapSnapshotCallbackImpl::send_failure(
                    callback.arrow() as *mut TakeHeapSnapshotCallbackImpl,
                    response,
                );
            }
            return;
        }
        rt::scoped!(unique_ptr<HeapSnapshotTask, default_delete<HeapSnapshotTask>>, task = make_unique_heap_snapshot_task(this, (*this).m_async_callbacks, &raw mut protocol_options, &raw mut callback));
        vector::<*mut HeapSnapshotTask, allocator<*mut HeapSnapshotTask>>::push_back_move(
            &raw mut (*(*this).m_async_callbacks.arrow()).m_heap_snapshot_tasks,
            task.get(),
        );
        TaskRunner::post_non_nestable_task(
            task_runner.arrow(),
            unique_ptr::<Task, default_delete<Task>>::from_unique_ptr::<
                unique_ptr<HeapSnapshotTask, default_delete<HeapSnapshotTask>>,
                HeapSnapshotTask,
            >(&raw mut task),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_17_VALUE.p() }),
        );
    }

    pub unsafe fn take_heap_snapshot_now(
        ret: *mut DispatchResponse,
        this: *mut Self,
        protocol_options: *const HeapSnapshotProtocolOptions,
        stack_state: EmbedderStackState,
    ) {
        let profiler = Isolate::get_heap_profiler((*this).m_isolate);
        rt::scoped!(unique_ptr<HeapSnapshotProgress, default_delete<HeapSnapshotProgress>>, progress = unique_ptr::<HeapSnapshotProgress, default_delete<HeapSnapshotProgress>>::new());
        if (*protocol_options).m_report_progress {
            unique_ptr::<HeapSnapshotProgress, default_delete<HeapSnapshotProgress>>::reset_heap_snapshot_progress(
                &raw mut progress,
                rt::new_at(
                    rt::operator_new(size_of::<HeapSnapshotProgress>()) as *mut HeapSnapshotProgress,
                    HeapSnapshotProgress::new(&raw mut (*this).m_frontend),
                ),
            );
        }
        rt::scoped!(ContextNameResolver, resolver = ContextNameResolver::new((*this).m_session));
        let mut options = HeapSnapshotOptions::new();
        options.context_name_resolver = &raw mut resolver as *mut HeapProfilerContextNameResolver;
        options.control = progress.get() as *mut ActivityControl;
        // Not treating global objects as roots results into exposing
        // internals.
        options.snapshot_mode =
            if (*protocol_options).m_expose_internals || !(*protocol_options).m_treat_global_objects_as_roots {
                HeapSnapshotMode::ExposeInternals
            } else {
                HeapSnapshotMode::Regular
            };
        options.numerics_mode = if (*protocol_options).m_capture_numeric_value {
            NumericsMode::ExposeNumericValues
        } else {
            NumericsMode::HideNumericValues
        };
        options.stack_state = stack_state;
        let snapshot = HeapProfiler::take_heap_snapshot(profiler, &raw const options);
        if snapshot.is_null() {
            DispatchResponse::server_error(
                ret,
                &mut rt::scoped(string::with_s(c"Failed to take heap snapshot".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            );
            return;
        }
        let mut stream = HeapSnapshotOutputStream::new(&raw mut (*this).m_frontend);
        HeapSnapshot::serialize(snapshot, &raw mut stream as *mut OutputStream, HeapSnapshotSerializationFormat::JSON);
        HeapSnapshot::delete(snapshot as *mut HeapSnapshot);
        DispatchResponse::success(ret);
    }

    pub unsafe fn get_object_by_heap_object_id(
        ret: *mut DispatchResponse,
        this: *mut Self,
        heap_snapshot_object_id: *const String16,
        object_group: *mut OptionalString16,
        result: *mut unique_ptr<RemoteObject, default_delete<RemoteObject>>,
    ) {
        let mut ok = false;
        let id = String16::to_integer(heap_snapshot_object_id, &raw mut ok);
        if !ok {
            DispatchResponse::server_error(
                ret,
                &mut rt::scoped(string::with_s(
                    c"Invalid heap snapshot object id".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
            );
            return;
        }
        let _handles = rt::scoped(HandleScope::new((*this).m_isolate));
        let heap_object = object_by_heap_object_id((*this).m_isolate, id);
        if heap_object.base.base.is_empty() {
            DispatchResponse::server_error(
                ret,
                &mut rt::scoped(string::with_s(c"Object is not available".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            );
            return;
        }
        let object = V8InspectorImpl::client(V8InspectorSessionImpl::inspector((*this).m_session));
        if !((**(object as *const *const V8InspectorClientVtable)).is_inspectable_heap_object)(
            object,
            rt::same_bytes(heap_object),
        ) {
            DispatchResponse::server_error(
                ret,
                &mut rt::scoped(string::with_s(c"Object is not available".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            );
            return;
        }
        let mut creation_context = Local::<Context>::new();
        if !MaybeLocal::<Context>::to_local(
            &Object::get_creation_context_with_isolate(
                Local::<Object>::arrow(&raw const heap_object),
                (*this).m_isolate,
            ),
            &raw mut creation_context,
        ) {
            DispatchResponse::server_error(
                ret,
                &mut rt::scoped(string::with_s(c"Object is not available".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            );
            return;
        }
        {
            rt::temp!(t, String16);
            rt::temp!(t_2, unique_ptr<RemoteObject, default_delete<RemoteObject>>);
            *t_2.p() = V8InspectorSessionImpl::wrap_object_string16(
                (*this).m_session,
                creation_context,
                Local::<Value>::from_local_object(heap_object),
                {
                    OptionalString16::value_or_i8(t.p(), object_group, rt::EMPTY.as_ptr() as *const [i8; 1]);
                    t.live()
                },
                false,
            );
            unique_ptr::<RemoteObject, default_delete<RemoteObject>>::assign_move::<(), (), ()>(result, t_2.live());
        }
        if !(*result).to_bool() {
            DispatchResponse::server_error(
                ret,
                &mut rt::scoped(string::with_s(c"Object is not available".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            );
            return;
        }
        DispatchResponse::success(ret);
    }

    pub unsafe fn add_inspected_heap_object(
        ret: *mut DispatchResponse,
        this: *mut Self,
        inspected_heap_object_id: *const String16,
    ) {
        let mut ok = false;
        let id = String16::to_integer(inspected_heap_object_id, &raw mut ok);
        if !ok {
            DispatchResponse::server_error(
                ret,
                &mut rt::scoped(string::with_s(
                    c"Invalid heap snapshot object id".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
            );
            return;
        }
        let _handles = rt::scoped(HandleScope::new((*this).m_isolate));
        let heap_object = object_by_heap_object_id((*this).m_isolate, id);
        if heap_object.base.base.is_empty() {
            DispatchResponse::server_error(
                ret,
                &mut rt::scoped(string::with_s(c"Object is not available".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            );
            return;
        }
        let object = V8InspectorImpl::client(V8InspectorSessionImpl::inspector((*this).m_session));
        if !((**(object as *const *const V8InspectorClientVtable)).is_inspectable_heap_object)(
            object,
            rt::same_bytes(heap_object),
        ) {
            DispatchResponse::server_error(
                ret,
                &mut rt::scoped(string::with_s(c"Object is not available".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            );
            return;
        }
        ((**((*this).m_session as *const *const V8InspectorSessionImplVtable)).add_inspected_object)((*this).m_session, rt::same_bytes(unique_ptr::<V8InspectorSessionInspectable, default_delete<V8InspectorSessionInspectable>>::from_unique_ptr::<unique_ptr<InspectableHeapObject, default_delete<InspectableHeapObject>>, InspectableHeapObject>(&mut rt::scoped(unique_ptr::<InspectableHeapObject, default_delete<InspectableHeapObject>>::with_p(rt::new_at(rt::operator_new(size_of::<InspectableHeapObject>()) as *mut InspectableHeapObject, InspectableHeapObject::new(id)))).0)));
        DispatchResponse::success(ret);
    }

    pub unsafe fn request_heap_stats_update(this: *mut Self) {
        let mut stream = HeapStatsStream::new(&raw mut (*this).m_frontend);
        let last_seen_object_id = HeapProfiler::get_heap_stats(
            Isolate::get_heap_profiler((*this).m_isolate),
            &raw mut stream as *mut OutputStream,
            std::ptr::null_mut::<isize>(),
        );
        let object = V8InspectorImpl::client(V8InspectorSessionImpl::inspector((*this).m_session));
        Frontend::last_seen_object_id(
            &raw mut (*this).m_frontend,
            last_seen_object_id as i32,
            ((**(object as *const *const V8InspectorClientVtable)).current_time_ms)(object),
        );
    }

    pub unsafe extern "C" fn on_timer_c(p0: *mut rt::c_void) { Self::on_timer(p0) }
}

impl V8HeapProfilerAgentImpl {
    pub unsafe fn on_timer_impl(this: *mut Self) {
        let start = TimeTicks::now();
        Self::request_heap_stats_update(this);
        let elapsed = TimeTicks::now().base.sub(start);
        if (*this).m_has_timer {
            // requestHeapStatsUpdate can take a long time on large heaps. To ensure
            // that there is still some time for the thread to make progress on running
            // JavaScript or doing other useful work, we'll adjust the timer delay here.
            let min_acceptable_delay = *max::<TimeDelta>(&elapsed.mul(2), DEFAULT_TIMER_DELAY_STATIC.p());
            let ideal_delay = *max::<TimeDelta>(&elapsed.mul(3), DEFAULT_TIMER_DELAY_STATIC.p());
            let max_acceptable_delay = *max::<TimeDelta>(&elapsed.mul(4), DEFAULT_TIMER_DELAY_STATIC.p());
            if (*this).m_timer_delay_in_seconds < TimeDelta::in_seconds_f(&raw const min_acceptable_delay)
                || (*this).m_timer_delay_in_seconds > TimeDelta::in_seconds_f(&raw const max_acceptable_delay)
            {
                // The existing timer's speed is not very close to ideal, so cancel it and
                // start a new timer.
                let object = V8InspectorImpl::client(V8InspectorSessionImpl::inspector((*this).m_session));
                ((**(object as *const *const V8InspectorClientVtable)).cancel_timer)(object, this as *mut rt::c_void);
                (*this).m_timer_delay_in_seconds = TimeDelta::in_seconds_f(&raw const ideal_delay);
                let object_2 = V8InspectorImpl::client(V8InspectorSessionImpl::inspector((*this).m_session));
                ((**(object_2 as *const *const V8InspectorClientVtable)).start_repeating_timer)(
                    object_2,
                    (*this).m_timer_delay_in_seconds,
                    Some(Self::on_timer_c),
                    this as *mut rt::c_void,
                );
            }
        }
    }

    pub unsafe fn start_tracking_heap_objects_internal(this: *mut Self, track_allocations: bool) {
        HeapProfiler::start_tracking_heap_objects(Isolate::get_heap_profiler((*this).m_isolate), track_allocations);
        if !(*this).m_has_timer {
            (*this).m_has_timer = true;
            (*this).m_timer_delay_in_seconds = TimeDelta::in_seconds_f(DEFAULT_TIMER_DELAY_STATIC.p());
            let object = V8InspectorImpl::client(V8InspectorSessionImpl::inspector((*this).m_session));
            ((**(object as *const *const V8InspectorClientVtable)).start_repeating_timer)(
                object,
                (*this).m_timer_delay_in_seconds,
                Some(Self::on_timer_c),
                this as *mut rt::c_void,
            );
        }
    }

    pub unsafe fn stop_tracking_heap_objects_internal(this: *mut Self) {
        if (*this).m_has_timer {
            let object = V8InspectorImpl::client(V8InspectorSessionImpl::inspector((*this).m_session));
            ((**(object as *const *const V8InspectorClientVtable)).cancel_timer)(object, this as *mut rt::c_void);
            (*this).m_has_timer = false;
        }
        HeapProfiler::stop_tracking_heap_objects(Isolate::get_heap_profiler((*this).m_isolate));
        {
            rt::temp!(t, String16);
            DictionaryValue::set_boolean(
                (*this).m_state,
                {
                    String16::construct_from_str(t.p(), HEAP_OBJECTS_TRACKING_ENABLED.p() as *const i8);
                    t.live()
                },
                false,
            );
        }
        {
            rt::temp!(t, String16);
            DictionaryValue::set_boolean(
                (*this).m_state,
                {
                    String16::construct_from_str(t.p(), ALLOCATION_TRACKING_ENABLED.p() as *const i8);
                    t.live()
                },
                false,
            );
        }
    }
}

impl V8HeapProfilerAgentImpl {
    pub unsafe fn get_sampling_profile(
        ret: *mut DispatchResponse,
        this: *mut Self,
        profile: *mut unique_ptr<SamplingHeapProfile, default_delete<SamplingHeapProfile>>,
    ) {
        let profiler = Isolate::get_heap_profiler((*this).m_isolate);
        // Need a scope as v8::AllocationProfile contains Local handles.
        let _scope = rt::scoped(HandleScope::new((*this).m_isolate));
        rt::scoped!(unique_ptr<AllocationProfile, default_delete<AllocationProfile>>, v8_profile = unique_ptr::<AllocationProfile, default_delete<AllocationProfile>>::with_p(HeapProfiler::get_allocation_profile(profiler)));
        if !v8_profile.to_bool() {
            DispatchResponse::server_error(
                ret,
                &mut rt::scoped(string::with_s(
                    c"V8 sampling heap profiler was not started.".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
            );
            return;
        }
        let object = v8_profile.arrow();
        let root: *mut AllocationProfileNode =
            ((**(object as *const *const AllocationProfileVtable)).get_root_node)(object);
        rt::scoped!(unique_ptr<VectorSamplingHeapProfileSample, default_delete<VectorSamplingHeapProfileSample>>, samples = make_unique::<VectorSamplingHeapProfileSample, unique_ptr<VectorSamplingHeapProfileSample, default_delete<VectorSamplingHeapProfileSample>>>(VectorSamplingHeapProfileSample::new()));
        let object_2 = v8_profile.arrow();
        let range: *const vector<AllocationProfileSample, allocator<AllocationProfileSample>> =
            ((**(object_2 as *const *const AllocationProfileVtable)).get_samples)(object_2);
        for sample in rt::each(
            vector::<AllocationProfileSample, allocator<AllocationProfileSample>>::begin(range).__i,
            vector::<AllocationProfileSample, allocator<AllocationProfileSample>>::end(range).__i,
        ) {
            VectorSamplingHeapProfileSample::emplace_back_10::<
                *mut unique_ptr<SamplingHeapProfileSample, default_delete<SamplingHeapProfileSample>>,
            >(
                samples.arrow(),
                &mut rt::scoped(SamplingHeapProfileSampleBuilder::<14>::build(
                    SamplingHeapProfileSampleBuilder::<6>::set_ordinal(
                        SamplingHeapProfileSampleBuilder::<2>::set_node_id(
                            SamplingHeapProfileSampleBuilder::<0>::set_size(
                                &mut rt::scoped(SamplingHeapProfileSample::create()).0,
                                (*sample).size.wrapping_mul((*sample).count as usize) as f64,
                            ),
                            (*sample).node_id as i32,
                        ),
                        (*sample).sample_id as f64,
                    ),
                ))
                .0,
            );
        }
        unique_ptr::<SamplingHeapProfile, default_delete<SamplingHeapProfile>>::assign_move::<(), (), ()>(profile, &mut rt::scoped(SamplingHeapProfileBuilder::<6>::build(SamplingHeapProfileBuilder::<2>::set_samples(SamplingHeapProfileBuilder::<0>::set_head(&mut rt::scoped(SamplingHeapProfile::create()).0, build_samping_heap_profile_node((*this).m_isolate, root)), unique_ptr::<VectorSamplingHeapProfileSample, default_delete<VectorSamplingHeapProfileSample>>::new_move(&raw mut samples)))).0);
        DispatchResponse::success(ret);
    }
}
