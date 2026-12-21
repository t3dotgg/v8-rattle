// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/inspector/v8-heap-profiler-agent-impl.cc, src/inspector/v8-heap-profiler-agent-impl.h

use crate::gen_::src::inspector::protocol::HeapProfiler::{
    Backend, CollectGarbageCallback, CollectGarbageCallbackImpl, Frontend, SamplingHeapProfile,
    SamplingHeapProfileNode, SamplingHeapProfileSample, TakeHeapSnapshotCallback, TakeHeapSnapshotCallbackImpl,
};
use crate::gen_::src::inspector::protocol::Protocol::DictionaryValue;
use crate::gen_::src::inspector::protocol::Runtime::{CallFrame, CallFrameBuilder, RemoteObject};
use crate::include::cppgc::common::EmbedderStackState;
use crate::include::v8_context::Context;
use crate::include::v8_inspector::V8InspectorSessionInspectable;
use crate::include::v8_internal::MB;
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::{HandleScope, Local};
use crate::include::v8_object::Object;
use crate::include::v8_platform::{Task, TaskRunner};
use crate::include::v8_profiler::{
    ActivityControl, AllocationProfile, AllocationProfileNode, ControlOption, HeapProfiler,
    HeapProfilerContextNameResolver, HeapSnapshotMode, HeapSnapshotOptions, HeapSnapshotSerializationFormat,
    HeapStatsUpdate, NumericsMode, OutputStream, SamplingFlags, WriteResult,
};
use crate::include::v8_source_location::SourceLocation;
use crate::include::v8_value::Value;
use crate::lib::algorithm::{find_wrap_iter, max};
use crate::lib::iterator::{__wrap_iter, eq_wrap_iter};
use crate::lib::memory::{
    NewWithIsolateAndToken, UniquePtrI32VectorDefaultDelete, allocator, default_delete, make_shared, make_unique,
    make_unique_with_args_ref, shared_ptr, unique_ptr, weak_ptr,
};
use crate::lib::optional::{NULLOPT, OptionalString16, optional_2};
use crate::lib::source_location::{SOURCE_LOCATION_IMPL_316_VALUE, SOURCE_LOCATION_IMPL_462_VALUE, source_location};
use crate::lib::string::string;
use crate::lib::vector::{
    VectorCollectGarbageCallback, VectorSamplingHeapProfileNode, VectorSamplingHeapProfileSample, vector,
};
use crate::src::base::platform::mutex::{Mutex, MutexGuard};
use crate::src::base::platform::time::{TimeDelta, TimeTicks};
use crate::src::copies::lib::memory::make_unique_with_args_heap_snapshot_task;
use crate::src::debug::debug_interface::{force_garbage_collection, get_current_platform};
use crate::src::inspector::inspected_context::InspectedContext;
use crate::src::inspector::string_16::String16;
use crate::src::inspector::string_util::to_protocol_string;
use crate::src::inspector::v8_inspector_session_impl::V8InspectorSessionImpl;
use crate::third_party::inspector_protocol::crdtp::dispatch::DispatchResponse;
use crate::third_party::inspector_protocol::crdtp::frontend_channel::FrontendChannel;
use rt::{Place as _, Ptr, Text as _};
use std::ptr;
#[cfg(not(feature = "libv8.so"))]
use crate::src::profiler::sampling_heap_profiler;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct V8HeapProfilerAgentImpl {
    pub base: Backend,
    pub m_session: Ptr<V8InspectorSessionImpl>,
    pub m_isolate: Ptr<Isolate>,
    pub m_frontend: Frontend,
    pub m_state: Ptr<DictionaryValue>,
    pub m_has_timer: bool,
    pub m_timer_delay_in_seconds: f64,
    pub m_async_callbacks: shared_ptr<AsyncCallbacks>,
}

rt::derives!(V8HeapProfilerAgentImpl, base: Backend);

impl V8HeapProfilerAgentImpl {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<V8HeapProfilerAgentImplVtable>>()).delete)(self.p().raw()) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct V8HeapProfilerAgentImplVtable {
    pub destroy: unsafe fn(*mut V8HeapProfilerAgentImpl),
    pub delete: unsafe fn(*mut V8HeapProfilerAgentImpl),
    pub add_inspected_heap_object: unsafe fn(*mut DispatchResponse, *mut V8HeapProfilerAgentImpl, *const String16),
    pub collect_garbage: unsafe fn(*mut V8HeapProfilerAgentImpl, usize),
    pub disable: unsafe fn(*mut DispatchResponse, *mut V8HeapProfilerAgentImpl),
    pub enable: unsafe fn(*mut DispatchResponse, *mut V8HeapProfilerAgentImpl),
    pub get_heap_object_id:
        unsafe fn(*mut DispatchResponse, *mut V8HeapProfilerAgentImpl, *const String16, *mut String16),
    pub get_object_by_heap_object_id: unsafe fn(
        *mut DispatchResponse,
        *mut V8HeapProfilerAgentImpl,
        *const String16,
        *mut OptionalString16,
        *mut unique_ptr<RemoteObject, default_delete<RemoteObject>>,
    ),
    pub get_sampling_profile: unsafe fn(
        *mut DispatchResponse,
        *mut V8HeapProfilerAgentImpl,
        *mut unique_ptr<SamplingHeapProfile, default_delete<SamplingHeapProfile>>,
    ),
    pub start_sampling:
        unsafe fn(*mut DispatchResponse, *mut V8HeapProfilerAgentImpl, optional_2<f64>, optional_2<f64>, u16, u16),
    pub start_tracking_heap_objects: unsafe fn(*mut DispatchResponse, *mut V8HeapProfilerAgentImpl, u16),
    pub stop_sampling: unsafe fn(
        *mut DispatchResponse,
        *mut V8HeapProfilerAgentImpl,
        *mut unique_ptr<SamplingHeapProfile, default_delete<SamplingHeapProfile>>,
    ),
    pub stop_tracking_heap_objects: unsafe fn(*mut DispatchResponse, *mut V8HeapProfilerAgentImpl, u16, u16, u16, u16),
    pub take_heap_snapshot: unsafe fn(*mut V8HeapProfilerAgentImpl, u16, u16, u16, u16, usize),
}

pub static V8_HEAP_PROFILER_AGENT_IMPL_VTABLE: rt::Const<(rt::VTable<V8HeapProfilerAgentImplVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: V8HeapProfilerAgentImplVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            add_inspected_heap_object: |p0, p1, p2| unsafe {
                (*p1).add_inspected_heap_object(Ptr::new(p0), Ptr::new(p2))
            },
            collect_garbage: |p0, p1| unsafe { (*p0).collect_garbage(rt::same_bytes(p1)) },
            disable: |p0, p1| unsafe { (*p1).disable(Ptr::new(p0)) },
            enable: |p0, p1| unsafe { (*p1).enable(Ptr::new(p0)) },
            get_heap_object_id: |p0, p1, p2, p3| unsafe {
                (*p1).get_heap_object_id(Ptr::new(p0), Ptr::new(p2), Ptr::new(p3))
            },
            get_object_by_heap_object_id: |p0, p1, p2, p3, p4| unsafe {
                (*p1).get_object_by_heap_object_id(Ptr::new(p0), Ptr::new(p2), Ptr::new(p3), Ptr::new(p4))
            },
            get_sampling_profile: |p0, p1, p2| unsafe { (*p1).get_sampling_profile(Ptr::new(p0), Ptr::new(p2)) },
            start_sampling: |p0, p1, p2, p3, p4, p5| unsafe {
                (*p1).start_sampling(Ptr::new(p0), p2, p3, rt::same_bytes(p4), rt::same_bytes(p5))
            },
            start_tracking_heap_objects: |p0, p1, p2| unsafe {
                (*p1).start_tracking_heap_objects(Ptr::new(p0), rt::same_bytes(p2))
            },
            stop_sampling: |p0, p1, p2| unsafe { (*p1).stop_sampling(Ptr::new(p0), Ptr::new(p2)) },
            stop_tracking_heap_objects: |p0, p1, p2, p3, p4, p5| unsafe {
                (*p1).stop_tracking_heap_objects(
                    Ptr::new(p0),
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                    rt::same_bytes(p4),
                    rt::same_bytes(p5),
                )
            },
            take_heap_snapshot: |p0, p1, p2, p3, p4, p5| unsafe {
                (*p0).take_heap_snapshot(
                    rt::same_bytes(p1),
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                    rt::same_bytes(p4),
                    rt::same_bytes(p5),
                )
            },
        },
    },));

pub static HEAP_PROFILER_ENABLED: rt::Const<[i8; 20]> = rt::Const::new(rt::chars(b"heapProfilerEnabled"));

pub static HEAP_OBJECTS_TRACKING_ENABLED: rt::Const<[i8; 27]> =
    rt::Const::new(rt::chars(b"heapObjectsTrackingEnabled"));

pub static ALLOCATION_TRACKING_ENABLED: rt::Const<[i8; 26]> = rt::Const::new(rt::chars(b"allocationTrackingEnabled"));

pub static SAMPLING_HEAP_PROFILER_ENABLED: rt::Const<[i8; 28]> =
    rt::Const::new(rt::chars(b"samplingHeapProfilerEnabled"));

pub static SAMPLING_HEAP_PROFILER_INTERVAL: rt::Const<[i8; 29]> =
    rt::Const::new(rt::chars(b"samplingHeapProfilerInterval"));

pub static SAMPLING_HEAP_PROFILER_STACK_DEPTH: rt::Const<[i8; 31]> =
    rt::Const::new(rt::chars(b"samplingHeapProfilerStackDepth"));

pub static SAMPLING_HEAP_PROFILER_FLAGS: rt::Const<[i8; 26]> = rt::Const::new(rt::chars(b"samplingHeapProfilerFlags"));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapSnapshotProgress {
    pub base: ActivityControl,
    pub m_frontend: Ptr<Frontend>,
}

rt::derives!(HeapSnapshotProgress, base: ActivityControl);

impl HeapSnapshotProgress {
    #[cfg(not(feature = "libv8.so"))]
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<HeapSnapshotProgressVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) { ActivityControl::destroy(self); }

    #[inline]
    pub unsafe fn new(frontend: Ptr<Frontend>) -> Self {
        let mut this = Self { base: ActivityControl::new(), m_frontend: frontend };
        this.vptr = Ptr::new(rt::table!(HEAP_SNAPSHOT_PROGRESS_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn report_progress_value(&self, done: u32, total: u32) -> ControlOption {
        self.m_frontend.report_heap_snapshot_progress(done as i32, total as i32, optional_2::from_nullopt_t(NULLOPT));
        if done >= total {
            self.m_frontend.report_heap_snapshot_progress(total as i32, total as i32, optional_2::from_value(true));
        }
        self.m_frontend.flush();
        ControlOption::Continue
    }
}

#[cfg(not(feature = "libv8.so"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapSnapshotProgressVtable {
    pub destroy: unsafe fn(*mut HeapSnapshotProgress),
    pub delete: unsafe fn(*mut HeapSnapshotProgress),
    pub report_progress_value: unsafe fn(*mut HeapSnapshotProgress, u32, u32) -> u32,
}

#[cfg(not(feature = "libv8.so"))]
pub static HEAP_SNAPSHOT_PROGRESS_VTABLE: rt::Const<(rt::VTable<HeapSnapshotProgressVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: HeapSnapshotProgressVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            report_progress_value: |p0, p1, p2| unsafe { (*p0).report_progress_value(p1, p2) as u32 },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ContextNameResolver {
    pub base: HeapProfilerContextNameResolver,
    pub m_offset: usize,
    pub m_strings: vector<i8, allocator<i8>>,
    pub m_session: Ptr<V8InspectorSessionImpl>,
}

rt::derives!(ContextNameResolver, base: HeapProfilerContextNameResolver);

impl ContextNameResolver {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.m_strings.destroy();
        HeapProfilerContextNameResolver::destroy(self);
    }

    #[inline]
    pub unsafe fn new(session: Ptr<V8InspectorSessionImpl>) -> Self {
        let mut this = Self {
            base: HeapProfilerContextNameResolver::new(),
            m_offset: 0,
            m_strings: vector::<i8, allocator<i8>>::with_n(10000),
            m_session: session,
        };
        this.vptr = Ptr::new(rt::table!(CONTEXT_NAME_RESOLVER_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn get_name(&self, context: Local<Context>) -> Ptr<i8> {
        rt::scoped!(
            shared_ptr<InspectedContext>,
            inspected_context = self.m_session.inspector().get_context_with_context_id(
                self.m_session.context_group_id(),
                InspectedContext::context_id_with_context(context)
            )
        );
        if !inspected_context.to_bool() {
            return Ptr::null();
        }
        rt::object!(String16, mut name = inspected_context.origin());
        let length = name.length();
        if self.m_offset.wrapping_add(length).wrapping_add(1) >= self.m_strings.size() {
            return Ptr::null();
        }
        for i in 0..length {
            let ch = name.index(i);
            *self.m_strings.index_mut(self.m_offset.wrapping_add(i)).m() =
                if ch > 0xFF { b'?' as i8 } else { ch as i8 };
        }
        *self.m_strings.index_mut(self.m_offset.wrapping_add(length)).m() = 0;
        let result = self.m_strings.begin_mut().deref().add(self.m_offset);
        self.m().m_offset = self.m_offset.wrapping_add(length.wrapping_add(1));
        result
    }
}

#[cfg(not(feature = "libv8.so"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ContextNameResolverVtable {
    pub get_name: unsafe fn(*mut ContextNameResolver, usize) -> *const i8,
    pub destroy: unsafe fn(*mut ContextNameResolver),
    pub delete: unsafe fn(*mut ContextNameResolver),
}

impl rt::Destroy for ContextNameResolver {
    #[inline(always)]
    unsafe fn destroy(this: *mut ContextNameResolver) { ContextNameResolver::destroy(&*this) }
}

#[cfg(not(feature = "libv8.so"))]
pub static CONTEXT_NAME_RESOLVER_VTABLE: rt::Const<(rt::VTable<ContextNameResolverVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: ContextNameResolverVtable {
            get_name: |p0, p1| unsafe { (*p0).get_name(rt::same_bytes(p1)).raw() as *const i8 },
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapSnapshotOutputStream {
    pub base: OutputStream,
    pub m_frontend: Ptr<Frontend>,
}

rt::derives!(HeapSnapshotOutputStream, base: OutputStream);

impl HeapSnapshotOutputStream {
    #[inline]
    pub unsafe fn destroy(&self) { OutputStream::destroy(self); }

    #[inline]
    pub unsafe fn new(frontend: Ptr<Frontend>) -> Self {
        let mut this = Self { base: OutputStream::new(), m_frontend: frontend };
        this.vptr = Ptr::new(rt::table!(HEAP_SNAPSHOT_OUTPUT_STREAM_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn end_of_stream(&self) {}

    #[inline]
    pub unsafe fn get_chunk_size(&self) -> i32 { 1 * MB }

    #[inline]
    pub unsafe fn write_ascii_chunk(&self, data: Ptr<i8>, size: i32) -> WriteResult {
        {
            rt::temp!(t, String16);
            self.m_frontend.add_heap_snapshot_chunk({
                t.p().construct_str(data, size as usize);
                t.live()
            });
        }
        self.m_frontend.flush();
        WriteResult::Continue
    }
}

#[cfg(not(feature = "libv8.so"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapSnapshotOutputStreamVtable {
    pub destroy: unsafe fn(*mut HeapSnapshotOutputStream),
    pub delete: unsafe fn(*mut HeapSnapshotOutputStream),
    pub end_of_stream: unsafe fn(*mut HeapSnapshotOutputStream),
    pub get_chunk_size: unsafe fn(*mut HeapSnapshotOutputStream) -> i32,
    pub write_ascii_chunk: unsafe fn(*mut HeapSnapshotOutputStream, *mut i8, i32) -> u32,
    pub write_heap_stats_chunk: unsafe fn(*mut HeapSnapshotOutputStream, *mut HeapStatsUpdate, i32) -> u32,
}

#[cfg(not(feature = "libv8.so"))]
pub static HEAP_SNAPSHOT_OUTPUT_STREAM_VTABLE: rt::Const<(rt::VTable<HeapSnapshotOutputStreamVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: HeapSnapshotOutputStreamVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            end_of_stream: |p0| unsafe { (*p0).end_of_stream() },
            get_chunk_size: |p0| unsafe { (*p0).get_chunk_size() },
            write_ascii_chunk: |p0, p1, p2| unsafe { (*p0).write_ascii_chunk(Ptr::new(p1), p2) as u32 },
            write_heap_stats_chunk: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut OutputStream).write_heap_stats_chunk(Ptr::new(p1), p2) as u32
            },
        },
    },));

pub unsafe fn object_by_heap_object_id(isolate: Ptr<Isolate>, id: i32) -> Local<Object> {
    let profiler = isolate.get_heap_profiler();
    let value = profiler.find_object_by_id(id as u32);
    if value.base.is_empty() || !value.is_object() {
        return Local::new();
    }
    value.as_()
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InspectableHeapObject {
    pub base: V8InspectorSessionInspectable,
    pub m_heap_object_id: i32,
}

rt::derives!(InspectableHeapObject, base: V8InspectorSessionInspectable);

impl InspectableHeapObject {
    #[cfg(not(feature = "libv8.so"))]
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<InspectableHeapObjectVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) { V8InspectorSessionInspectable::destroy(self); }

    #[inline]
    pub unsafe fn new(heap_object_id: i32) -> Self {
        let mut this = Self { base: V8InspectorSessionInspectable::new(), m_heap_object_id: heap_object_id };
        this.vptr = Ptr::new(rt::table!(INSPECTABLE_HEAP_OBJECT_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn get(&self, context: Local<Context>) -> Local<Value> {
        Local::from_local_object(object_by_heap_object_id(Isolate::get_current(), self.m_heap_object_id))
    }
}

#[cfg(not(feature = "libv8.so"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct InspectableHeapObjectVtable {
    pub get: unsafe fn(*mut InspectableHeapObject, usize) -> Local<Value>,
    pub destroy: unsafe fn(*mut InspectableHeapObject),
    pub delete: unsafe fn(*mut InspectableHeapObject),
}

#[cfg(not(feature = "libv8.so"))]
pub static INSPECTABLE_HEAP_OBJECT_VTABLE: rt::Const<(rt::VTable<InspectableHeapObjectVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: InspectableHeapObjectVtable {
            get: |p0, p1| unsafe { (*p0).get(rt::same_bytes(p1)) },
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapStatsStream {
    pub base: OutputStream,
    pub m_frontend: Ptr<Frontend>,
}

rt::derives!(HeapStatsStream, base: OutputStream);

impl HeapStatsStream {
    #[inline]
    pub unsafe fn destroy(&self) { OutputStream::destroy(self); }

    #[inline]
    pub unsafe fn new(frontend: Ptr<Frontend>) -> Self {
        let mut this = Self { base: OutputStream::new(), m_frontend: frontend };
        this.vptr = Ptr::new(rt::table!(HEAP_STATS_STREAM_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn end_of_stream(&self) {}

    #[inline]
    // DCHECK(false);
    pub unsafe fn write_ascii_chunk(&self, data: Ptr<i8>, size: i32) -> WriteResult { WriteResult::Abort }

    #[inline]
    pub unsafe fn write_heap_stats_chunk(&self, update_data: Ptr<HeapStatsUpdate>, count: i32) -> WriteResult {
        rt::dcheck!(count > 0);
        rt::scoped!(
            UniquePtrI32VectorDefaultDelete,
            stats_diff = make_unique::<_, UniquePtrI32VectorDefaultDelete>(vector::<i32, allocator<i32>>::new())
        );
        for i in 0..count {
            stats_diff.arrow().emplace_back_with_arg::<Ptr<u32>, _>(update_data.offset(i as isize).index);
            stats_diff.arrow().emplace_back_with_arg::<Ptr<u32>, _>(update_data.offset(i as isize).count);
            stats_diff.arrow().emplace_back_with_arg::<Ptr<u32>, _>(update_data.offset(i as isize).size);
        }
        self.m_frontend.heap_stats_update(UniquePtrI32VectorDefaultDelete::new_move(stats_diff.p()));
        WriteResult::Continue
    }
}

#[cfg(not(feature = "libv8.so"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapStatsStreamVtable {
    pub destroy: unsafe fn(*mut HeapStatsStream),
    pub delete: unsafe fn(*mut HeapStatsStream),
    pub end_of_stream: unsafe fn(*mut HeapStatsStream),
    pub get_chunk_size: unsafe fn(*mut HeapStatsStream) -> i32,
    pub write_ascii_chunk: unsafe fn(*mut HeapStatsStream, *mut i8, i32) -> u32,
    pub write_heap_stats_chunk: unsafe fn(*mut HeapStatsStream, *mut HeapStatsUpdate, i32) -> u32,
}

#[cfg(not(feature = "libv8.so"))]
pub static HEAP_STATS_STREAM_VTABLE: rt::Const<(rt::VTable<HeapStatsStreamVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: HeapStatsStreamVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        end_of_stream: |p0| unsafe { (*p0).end_of_stream() },
        get_chunk_size: |p0| unsafe { Ptr::new(p0 as *mut OutputStream).get_chunk_size() },
        write_ascii_chunk: |p0, p1, p2| unsafe { (*p0).write_ascii_chunk(Ptr::new(p1), p2) as u32 },
        write_heap_stats_chunk: |p0, p1, p2| unsafe { (*p0).write_heap_stats_chunk(Ptr::new(p1), p2) as u32 },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AsyncCallbacks {
    pub m_mutex: Mutex,
    pub m_canceled: bool,
    pub m_gc_callbacks: VectorCollectGarbageCallback,
    pub m_heap_snapshot_tasks: vector<Ptr<HeapSnapshotTask>, allocator<Ptr<HeapSnapshotTask>>>,
}

impl AsyncCallbacks {
    #[inline]
    pub unsafe fn construct(&self) {
        self.m_mutex.construct();
        self.m().m_canceled = false;
        self.m().m_gc_callbacks = VectorCollectGarbageCallback::new();
        self.m().m_heap_snapshot_tasks = vector::<Ptr<HeapSnapshotTask>, allocator<Ptr<HeapSnapshotTask>>>::new();
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m_heap_snapshot_tasks.destroy();
        self.m_gc_callbacks.destroy_2();
        self.m_mutex.destroy();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct V8HeapProfilerAgentImplGCTask {
    pub base: Task,
    pub m_isolate: Ptr<Isolate>,
    pub m_async_callbacks: weak_ptr<AsyncCallbacks>,
}

rt::derives!(V8HeapProfilerAgentImplGCTask, base: Task);

impl V8HeapProfilerAgentImplGCTask {
    #[cfg(not(feature = "libv8.so"))]
    #[inline(always)]
    pub unsafe fn delete(&self) {
        ((*self.p().cast::<Ptr<V8HeapProfilerAgentImplGCTaskVtable>>()).delete)(self.p().raw())
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(V8_HEAP_PROFILER_AGENT_IMPL_GC_TASK_VTABLE));
        self.m_async_callbacks.destroy();
        Task::destroy(self);
    }

    #[inline]
    pub unsafe fn new(isolate: Ptr<Isolate>, mut async_callbacks: shared_ptr<AsyncCallbacks>) -> Self {
        let _async_callbacks = rt::guard(async_callbacks.p());
        let mut this = Self {
            base: Task::new(),
            m_isolate: isolate,
            m_async_callbacks: weak_ptr::from_shared_ptr(async_callbacks),
        };
        this.vptr = Ptr::new(rt::table!(V8_HEAP_PROFILER_AGENT_IMPL_GC_TASK_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn run(&self) {
        rt::scoped!(shared_ptr<AsyncCallbacks>, async_callbacks = self.m_async_callbacks.lock());
        if !async_callbacks.to_bool() {
            return;
        }
        let _lock = rt::scoped(MutexGuard::new(async_callbacks.m_mutex.p()));
        if async_callbacks.m_canceled {
            return;
        }
        force_garbage_collection(self.m_isolate, EmbedderStackState::NoHeapPointers);
        let range = async_callbacks.m_gc_callbacks.p();
        for callback in rt::each(range.begin_mut().__i, range.end_mut().__i) {
            callback.arrow().cast::<CollectGarbageCallbackImpl>().send_success();
        }
        async_callbacks.m_gc_callbacks.clear_2();
    }
}

#[cfg(not(feature = "libv8.so"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct V8HeapProfilerAgentImplGCTaskVtable {
    pub destroy: unsafe fn(*mut V8HeapProfilerAgentImplGCTask),
    pub delete: unsafe fn(*mut V8HeapProfilerAgentImplGCTask),
    pub run: unsafe fn(*mut V8HeapProfilerAgentImplGCTask),
}

#[cfg(not(feature = "libv8.so"))]
pub static V8_HEAP_PROFILER_AGENT_IMPL_GC_TASK_VTABLE: rt::Const<(rt::VTable<V8HeapProfilerAgentImplGCTaskVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: V8HeapProfilerAgentImplGCTaskVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            run: |p0| unsafe { (*p0).run() },
        },
    },));

rt::forward!(V8HeapProfilerAgentImplGCTask as NewWithIsolateAndToken<Ptr<Isolate>, shared_ptr<AsyncCallbacks>>: new(isolate: Ptr<Isolate>, async_callbacks: shared_ptr<AsyncCallbacks>) -> Self = Self::new);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapSnapshotProtocolOptions {
    pub m_report_progress: bool,
    pub m_treat_global_objects_as_roots: bool,
    pub m_capture_numeric_value: bool,
    pub m_expose_internals: bool,
}

impl HeapSnapshotProtocolOptions {
    #[inline]
    pub unsafe fn new(
        report_progress: optional_2<bool>,
        treat_global_objects_as_roots: optional_2<bool>,
        capture_numeric_value: optional_2<bool>,
        expose_internals: optional_2<bool>,
    ) -> Self {
        Self {
            m_report_progress: report_progress.value_or(Ptr::to(&mut false)),
            m_treat_global_objects_as_roots: treat_global_objects_as_roots.value_or(Ptr::to(&mut true)),
            m_capture_numeric_value: capture_numeric_value.value_or(Ptr::to(&mut false)),
            m_expose_internals: expose_internals.value_or(Ptr::to(&mut false)),
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapSnapshotTask {
    pub base: Task,
    pub m_agent: Ptr<V8HeapProfilerAgentImpl>,
    pub m_async_callbacks: weak_ptr<AsyncCallbacks>,
    pub m_protocol_options: HeapSnapshotProtocolOptions,
    pub m_callback: unique_ptr<TakeHeapSnapshotCallback, default_delete<TakeHeapSnapshotCallback>>,
}

rt::derives!(HeapSnapshotTask, base: Task);

impl HeapSnapshotTask {
    #[cfg(not(feature = "libv8.so"))]
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<HeapSnapshotTaskVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(HEAP_SNAPSHOT_TASK_VTABLE));
        self.m_callback.destroy::<(), (), (), ()>();
        self.m_async_callbacks.destroy();
        Task::destroy(self);
    }

    #[inline]
    pub unsafe fn new(
        agent: Ptr<V8HeapProfilerAgentImpl>,
        mut async_callbacks: shared_ptr<AsyncCallbacks>,
        protocol_options: HeapSnapshotProtocolOptions,
        mut callback: unique_ptr<TakeHeapSnapshotCallback, default_delete<TakeHeapSnapshotCallback>>,
    ) -> Self {
        let _async_callbacks = rt::guard(async_callbacks.p());
        let _callback = rt::guard(callback.p());
        let mut this = Self {
            base: Task::new(),
            m_agent: agent,
            m_async_callbacks: weak_ptr::from_shared_ptr(async_callbacks),
            m_protocol_options: protocol_options,
            m_callback: unique_ptr::new_move(callback.p()),
        };
        this.vptr = Ptr::new(rt::table!(HEAP_SNAPSHOT_TASK_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn run(&self) { self.run_with_stack_state(EmbedderStackState::NoHeapPointers); }

    #[inline]
    pub unsafe fn run_with_stack_state(&self, stack_state: EmbedderStackState) {
        rt::object!(response = DispatchResponse::success());
        {
            // If the async callbacks object still exists and is not canceled, then
            // the V8HeapProfilerAgentImpl still exists, so we can safely take a
            // snapshot.
            rt::scoped!(shared_ptr<AsyncCallbacks>, async_callbacks = self.m_async_callbacks.lock());
            if !async_callbacks.to_bool() {
                return;
            }
            let _lock = rt::scoped(MutexGuard::new(async_callbacks.m_mutex.p()));
            if async_callbacks.m_canceled {
                return;
            }
            let heap_snapshot_tasks = async_callbacks.m_heap_snapshot_tasks.p();
            let it = find_wrap_iter::<_, Ptr<Ptr<Self>>, *mut Self>(
                heap_snapshot_tasks.begin_mut(),
                heap_snapshot_tasks.end_mut(),
                Ptr::to(&mut { self.p() }),
            );
            if eq_wrap_iter(it, heap_snapshot_tasks.end_mut()) {
                // This task must have already been run. This can happen because the
                // task was queued with post_non_nestable_task but then got run early by
                // takePendingHeapSnapshots.
                return;
            }
            heap_snapshot_tasks.erase_ptr(__wrap_iter::from_ptr(it));
            rt::object!(
                DispatchResponse,
                t = self.m_agent.take_heap_snapshot_now(self.m_protocol_options.p(), stack_state)
            );
            response.assign_move(t);
        }
        // The rest of this function runs without the mutex, because Node expects to
        // be able to dispose the profiler agent during the callback, which would
        // deadlock if this function still held the mutex. It's safe to call the
        // callback without the mutex; the internal implementation of the callback
        // uses weak pointers to avoid doing anything dangerous if other components
        // have been disposed (see DomainDispatcher::Callback::sendIfActive).
        if response.is_success() {
            self.m_callback.arrow().cast::<TakeHeapSnapshotCallbackImpl>().send_success();
        } else {
            self.m_callback.arrow().cast::<TakeHeapSnapshotCallbackImpl>().send_failure(response);
        }
    }
}

#[cfg(not(feature = "libv8.so"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapSnapshotTaskVtable {
    pub destroy: unsafe fn(*mut HeapSnapshotTask),
    pub delete: unsafe fn(*mut HeapSnapshotTask),
    pub run: unsafe fn(*mut HeapSnapshotTask),
}

#[cfg(not(feature = "libv8.so"))]
pub static HEAP_SNAPSHOT_TASK_VTABLE: rt::Const<(rt::VTable<HeapSnapshotTaskVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: HeapSnapshotTaskVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        run: |p0| unsafe { (*p0).run() },
    },
},));

impl V8HeapProfilerAgentImpl {
    pub unsafe fn construct(
        &self,
        session: Ptr<V8InspectorSessionImpl>,
        frontend_channel: Ptr<FrontendChannel>,
        state: Ptr<DictionaryValue>,
    ) {
        *self.p().cast::<Backend>().m() = Backend::new();
        self.m().vptr = Ptr::new(rt::table!(V8_HEAP_PROFILER_AGENT_IMPL_VTABLE));
        self.m().m_session = session;
        self.m().m_isolate = session.inspector().isolate();
        self.m().m_frontend = Frontend::new(frontend_channel);
        self.m().m_state = state;
        self.m().m_has_timer = false;
        self.m().m_async_callbacks = make_shared::<AsyncCallbacks>();
    }

    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(V8_HEAP_PROFILER_AGENT_IMPL_VTABLE));
        {
            let _lock = rt::scoped(MutexGuard::new(self.m_async_callbacks.m_mutex.p()));
            self.m_async_callbacks.m().m_canceled = true;
            self.m_async_callbacks.m_gc_callbacks.clear_2();
            self.m_async_callbacks.m_heap_snapshot_tasks.clear();
        }
        self.m_async_callbacks.destroy();
        Backend::destroy(self);
    }

    pub unsafe fn restore(&self) {
        if {
            rt::temp!(t, String16);
            self.m_state.boolean_property(
                {
                    t.p().construct_from_str(HEAP_PROFILER_ENABLED.p().cast());
                    t.live()
                },
                false,
            )
        } {
            self.m_frontend.reset_profiles();
        }
        if {
            rt::temp!(t, String16);
            self.m_state.boolean_property(
                {
                    t.p().construct_from_str(HEAP_OBJECTS_TRACKING_ENABLED.p().cast());
                    t.live()
                },
                false,
            )
        } {
            rt::temp!(t, String16);
            self.start_tracking_heap_objects_internal(self.m_state.boolean_property(
                {
                    t.p().construct_from_str(ALLOCATION_TRACKING_ENABLED.p().cast());
                    t.live()
                },
                false,
            ));
        }
        if {
            rt::temp!(t, String16);
            self.m_state.boolean_property(
                {
                    t.p().construct_from_str(SAMPLING_HEAP_PROFILER_ENABLED.p().cast());
                    t.live()
                },
                false,
            )
        } {
            let sampling_interval: f64 = {
                rt::temp!(t, String16);
                self.m_state.double_property(
                    {
                        t.p().construct_from_str(SAMPLING_HEAP_PROFILER_INTERVAL.p().cast());
                        t.live()
                    },
                    -1.0,
                )
            };
            rt::dcheck!(sampling_interval >= 0.0);
            let stack_depth: f64 = {
                rt::temp!(t, String16);
                self.m_state.double_property(
                    {
                        t.p().construct_from_str(SAMPLING_HEAP_PROFILER_STACK_DEPTH.p().cast());
                        t.live()
                    },
                    -1.0,
                )
            };
            rt::dcheck!(stack_depth >= 0.0);
            let flags: i32 = {
                rt::temp!(t, String16);
                self.m_state.integer_property(
                    {
                        t.p().construct_from_str(SAMPLING_HEAP_PROFILER_FLAGS.p().cast());
                        t.live()
                    },
                    0,
                )
            };
            rt::temp!(t, DispatchResponse);
            self.start_sampling(
                t.p(),
                optional_2::from_value_2(sampling_interval),
                optional_2::from_value_2(stack_depth),
                optional_2::<bool>::from_value_i32(
                    flags & HeapProfiler::SAMPLING_INCLUDE_OBJECTS_COLLECTED_BY_MAJOR_GC as i32,
                ),
                optional_2::<bool>::from_value_i32(
                    flags & HeapProfiler::SAMPLING_INCLUDE_OBJECTS_COLLECTED_BY_MINOR_GC as i32,
                ),
            );
            t.live();
        }
    }

    pub unsafe fn collect_garbage(
        &self,
        mut callback: unique_ptr<CollectGarbageCallback, default_delete<CollectGarbageCallback>>,
    ) {
        let _callback = rt::guard(callback.p());
        let _lock = rt::scoped(MutexGuard::new(self.m_async_callbacks.m_mutex.p()));
        self.m_async_callbacks.m_gc_callbacks.push_back(callback.p());
        rt::scoped(get_current_platform().get_foreground_task_runner(self.m_isolate)).0.post_non_nestable_task(
            unique_ptr::<Task, default_delete<Task>>::from_unique_ptr(Ptr::to(
                &mut rt::scoped(make_unique_with_args_ref::<
                    V8HeapProfilerAgentImplGCTask,
                    _,
                    _,
                    shared_ptr<AsyncCallbacks>,
                >(self.m_isolate, self.m_async_callbacks))
                .0,
            )),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_462_VALUE.p() }),
        );
    }

    pub unsafe fn start_tracking_heap_objects(&self, ret: Ptr<DispatchResponse>, track_allocations: optional_2<bool>) {
        {
            rt::temp!(t, String16);
            self.m_state.set_boolean(
                {
                    t.p().construct_from_str(HEAP_OBJECTS_TRACKING_ENABLED.p().cast());
                    t.live()
                },
                true,
            );
        }
        let allocation_tracking_enabled = track_allocations.value_or(Ptr::to(&mut false));
        {
            rt::temp!(t, String16);
            self.m_state.set_boolean(
                {
                    t.p().construct_from_str(ALLOCATION_TRACKING_ENABLED.p().cast());
                    t.live()
                },
                allocation_tracking_enabled,
            );
        }
        self.start_tracking_heap_objects_internal(allocation_tracking_enabled);
        DispatchResponse::success(ret);
    }

    pub unsafe fn stop_tracking_heap_objects(
        &self,
        ret: Ptr<DispatchResponse>,
        report_progress: optional_2<bool>,
        treat_global_objects_as_roots: optional_2<bool>,
        capture_numeric_value: optional_2<bool>,
        expose_internals: optional_2<bool>,
    ) {
        self.request_heap_stats_update();
        {
            let mut t = rt::room!(HeapSnapshotProtocolOptions);
            rt::object!(
                DispatchResponse,
                t_2 = self.take_heap_snapshot_now(
                    {
                        t = HeapSnapshotProtocolOptions::new(
                            report_progress,
                            treat_global_objects_as_roots,
                            capture_numeric_value,
                            expose_internals,
                        );
                        t.p()
                    },
                    EmbedderStackState::MayContainHeapPointers
                )
            );
        }
        self.stop_tracking_heap_objects_internal();
        DispatchResponse::success(ret);
    }

    pub unsafe fn enable(&self, ret: Ptr<DispatchResponse>) {
        {
            rt::temp!(t, String16);
            self.m_state.set_boolean(
                {
                    t.p().construct_from_str(HEAP_PROFILER_ENABLED.p().cast());
                    t.live()
                },
                true,
            );
        }
        DispatchResponse::success(ret);
    }

    pub unsafe fn disable(&self, ret: Ptr<DispatchResponse>) {
        self.stop_tracking_heap_objects_internal();
        let profiler = self.m_isolate.get_heap_profiler();
        rt::dcheck!(!profiler.is_null());
        if {
            rt::temp!(t, String16);
            self.m_state.boolean_property(
                {
                    t.p().construct_from_str(SAMPLING_HEAP_PROFILER_ENABLED.p().cast());
                    t.live()
                },
                false,
            )
        } {
            profiler.stop_sampling_heap_profiler();
        }
        profiler.clear_object_ids();
        {
            rt::temp!(t, String16);
            self.m_state.set_boolean(
                {
                    t.p().construct_from_str(HEAP_PROFILER_ENABLED.p().cast());
                    t.live()
                },
                false,
            );
        }
        DispatchResponse::success(ret);
    }

    #[cfg(not(feature = "libv8.so"))]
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
        if self.m_session.inspector().debugger().is_paused() || !task_runner.dyn_non_nestable_tasks_enabled() {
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

    pub unsafe fn take_heap_snapshot_now(
        &self,
        ret: Ptr<DispatchResponse>,
        protocol_options: Ptr<HeapSnapshotProtocolOptions>,
        stack_state: EmbedderStackState,
    ) {
        let profiler = self.m_isolate.get_heap_profiler();
        rt::dcheck!(!profiler.is_null());
        rt::scoped!(unique_ptr<HeapSnapshotProgress, default_delete<HeapSnapshotProgress>>, progress = unique_ptr::<HeapSnapshotProgress, default_delete<HeapSnapshotProgress>>::new());
        if protocol_options.m_report_progress {
            progress.reset::<(), (), (), ()>(rt::new_at(
                rt::operator_new(size_of::<HeapSnapshotProgress>()).cast::<HeapSnapshotProgress>(),
                HeapSnapshotProgress::new(self.m_frontend.p()),
            ));
        }
        rt::scoped!(ContextNameResolver, resolver = ContextNameResolver::new(self.m_session));
        let mut options = HeapSnapshotOptions::new();
        options.context_name_resolver = resolver.p().cast();
        options.control = progress.get().cast();
        // Not treating global objects as roots results into exposing
        // internals.
        options.snapshot_mode =
            if protocol_options.m_expose_internals || !protocol_options.m_treat_global_objects_as_roots {
                HeapSnapshotMode::ExposeInternals
            } else {
                HeapSnapshotMode::Regular
            };
        options.numerics_mode = if protocol_options.m_capture_numeric_value {
            NumericsMode::ExposeNumericValues
        } else {
            NumericsMode::HideNumericValues
        };
        options.stack_state = stack_state;
        let snapshot = profiler.take_heap_snapshot(options.p());
        if snapshot.is_null() {
            DispatchResponse::server_error(
                ret,
                Ptr::to(
                    &mut rt::scoped(string::with_value(
                        c"Failed to take heap snapshot".p(),
                        rt::zeroed!(allocator<i8>),
                    ))
                    .0,
                ),
            );
            return;
        }
        let mut stream = HeapSnapshotOutputStream::new(self.m_frontend.p());
        snapshot.serialize(stream.p().cast(), HeapSnapshotSerializationFormat::JSON);
        snapshot.delete();
        DispatchResponse::success(ret);
    }

    #[cfg(not(feature = "libv8.so"))]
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
        if !self.m_session.inspector().client().dyn_is_inspectable_heap_object(heap_object) {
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

    /// If any heap snapshot requests have been deferred, run them now. This is
    /// called by the debugger when pausing execution on this thread.
    pub unsafe fn take_pending_heap_snapshots(&self) {
        // Each task will remove itself from m_heapSnapshotTasks.
        while !self.m_async_callbacks.m_heap_snapshot_tasks.empty() {
            (*self.m_async_callbacks.m_heap_snapshot_tasks.front_mut())
                .run_with_stack_state(EmbedderStackState::MayContainHeapPointers);
        }
    }

    #[cfg(not(feature = "libv8.so"))]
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
        if !self.m_session.inspector().client().dyn_is_inspectable_heap_object(heap_object) {
            DispatchResponse::server_error(
                ret,
                Ptr::to(
                    &mut rt::scoped(string::with_value(c"Object is not available".p(), rt::zeroed!(allocator<i8>))).0,
                ),
            );
            return;
        }
        self.m_session.add_inspected_object(unique_ptr::<
            V8InspectorSessionInspectable,
            default_delete<V8InspectorSessionInspectable>,
        >::from_unique_ptr(Ptr::to(
            &mut rt::scoped(unique_ptr::<InspectableHeapObject, default_delete<InspectableHeapObject>>::with_ptr(
                rt::new_at(
                    rt::operator_new(size_of::<InspectableHeapObject>()).cast::<InspectableHeapObject>(),
                    InspectableHeapObject::new(id),
                ),
            ))
            .0,
        )));
        DispatchResponse::success(ret);
    }

    pub unsafe fn get_heap_object_id(
        &self,
        ret: Ptr<DispatchResponse>,
        object_id: Ptr<String16>,
        heap_snapshot_object_id: Ptr<String16>,
    ) {
        let _handles = rt::scoped(HandleScope::new(self.m_isolate));
        let mut value = Local::<Value>::new();
        let mut context = Local::<Context>::new();
        rt::object!(
            DispatchResponse,
            response = self.m_session.unwrap_object(object_id, value.p(), context.p(), Ptr::null())
        );
        if !response.is_success() {
            *ret.m() = DispatchResponse::new_move(response);
            return;
        }
        if value.is_undefined() {
            DispatchResponse::internal_error(ret);
            return;
        }
        let id = self.m_isolate.get_heap_profiler().get_object_id(value);
        {
            rt::object!(t = String16::from_integer_usize(id as usize));
            heap_snapshot_object_id.assign_move(t);
        }
        DispatchResponse::success(ret);
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn request_heap_stats_update(&self) {
        let mut stream = HeapStatsStream::new(self.m_frontend.p());
        let last_seen_object_id = self.m_isolate.get_heap_profiler().get_heap_stats(stream.p().cast(), Ptr::null());
        self.m_frontend
            .last_seen_object_id(last_seen_object_id as i32, self.m_session.inspector().client().dyn_current_time_ms());
    }

    pub unsafe fn on_timer(data: Ptr<rt::c_void>) { data.cast::<Self>().on_timer_impl(); }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn on_timer_plain(p0: *mut rt::c_void) { Self::on_timer(Ptr::new(p0)) }
}

pub const DEFAULT_TIMER_DELAY: TimeDelta = TimeDelta { delta: 50000 };

pub static DEFAULT_TIMER_DELAY_STATIC: rt::Const<TimeDelta> = rt::Const::new(DEFAULT_TIMER_DELAY);

impl V8HeapProfilerAgentImpl {
    #[cfg(not(feature = "libv8.so"))]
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
                self.m_session.inspector().client().dyn_cancel_timer(self.p().cast());
                self.m().m_timer_delay_in_seconds = ideal_delay.in_seconds_f();
                self.m_session.inspector().client().dyn_start_repeating_timer(
                    self.m_timer_delay_in_seconds,
                    Some(Self::on_timer_plain),
                    self.p().cast(),
                );
            }
        }
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn start_tracking_heap_objects_internal(&self, track_allocations: bool) {
        self.m_isolate.get_heap_profiler().start_tracking_heap_objects(track_allocations);
        if !self.m_has_timer {
            self.m().m_has_timer = true;
            self.m().m_timer_delay_in_seconds = DEFAULT_TIMER_DELAY_STATIC.p().in_seconds_f();
            self.m_session.inspector().client().dyn_start_repeating_timer(
                self.m_timer_delay_in_seconds,
                Some(Self::on_timer_plain),
                self.p().cast(),
            );
        }
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn stop_tracking_heap_objects_internal(&self) {
        if self.m_has_timer {
            self.m_session.inspector().client().dyn_cancel_timer(self.p().cast());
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

    pub unsafe fn start_sampling(
        &self,
        ret: Ptr<DispatchResponse>,
        sampling_interval: optional_2<f64>,
        stack_depth: optional_2<f64>,
        include_objects_collected_by_major_gc: optional_2<bool>,
        include_objects_collected_by_minor_gc: optional_2<bool>,
    ) {
        let profiler = self.m_isolate.get_heap_profiler();
        rt::dcheck!(!profiler.is_null());
        let default_sampling_interval: u32 = 1 << 15;
        let sampling_interval_value = sampling_interval.value_or_f64(default_sampling_interval.p());
        if sampling_interval_value < 1.0 {
            DispatchResponse::server_error(
                ret,
                Ptr::to(
                    &mut rt::scoped(string::with_value(c"Invalid sampling interval".p(), rt::zeroed!(allocator<i8>))).0,
                ),
            );
            return;
        }
        {
            rt::temp!(t, String16);
            self.m_state.set_double(
                {
                    t.p().construct_from_str(SAMPLING_HEAP_PROFILER_INTERVAL.p().cast());
                    t.live()
                },
                sampling_interval_value,
            );
        }
        let default_stack_depth: u32 = 128;
        let stack_depth_value = stack_depth.value_or_f64(default_stack_depth.p());
        if stack_depth_value < 1.0 {
            DispatchResponse::server_error(
                ret,
                Ptr::to(&mut rt::scoped(string::with_value(c"Invalid stack depth".p(), rt::zeroed!(allocator<i8>))).0),
            );
            return;
        }
        {
            rt::temp!(t, String16);
            self.m_state.set_double(
                {
                    t.p().construct_from_str(SAMPLING_HEAP_PROFILER_STACK_DEPTH.p().cast());
                    t.live()
                },
                stack_depth_value,
            );
        }
        {
            rt::temp!(t, String16);
            self.m_state.set_boolean(
                {
                    t.p().construct_from_str(SAMPLING_HEAP_PROFILER_ENABLED.p().cast());
                    t.live()
                },
                true,
            );
        }
        let mut flags = HeapProfiler::SAMPLING_FORCE_GC as i32;
        if include_objects_collected_by_major_gc.value_or(Ptr::to(&mut false)) {
            flags |= HeapProfiler::SAMPLING_INCLUDE_OBJECTS_COLLECTED_BY_MAJOR_GC as i32;
        }
        if include_objects_collected_by_minor_gc.value_or(Ptr::to(&mut false)) {
            flags |= HeapProfiler::SAMPLING_INCLUDE_OBJECTS_COLLECTED_BY_MINOR_GC as i32;
        }
        {
            rt::temp!(t, String16);
            self.m_state.set_integer(
                {
                    t.p().construct_from_str(SAMPLING_HEAP_PROFILER_FLAGS.p().cast());
                    t.live()
                },
                flags,
            );
        }
        profiler.start_sampling_heap_profiler(
            rt::f64_to_usize(sampling_interval_value),
            rt::f64_to_i32(stack_depth_value),
            flags as SamplingFlags,
            None,
        );
        DispatchResponse::success(ret);
    }
}

pub unsafe fn build_samping_heap_profile_node(
    isolate: Ptr<Isolate>,
    node: Ptr<AllocationProfileNode>,
) -> unique_ptr<SamplingHeapProfileNode, default_delete<SamplingHeapProfileNode>> {
    rt::scoped!(unique_ptr<VectorSamplingHeapProfileNode, default_delete<VectorSamplingHeapProfileNode>>, children = make_unique::<_, unique_ptr<VectorSamplingHeapProfileNode, default_delete<VectorSamplingHeapProfileNode>>>(VectorSamplingHeapProfileNode::new()));
    let begin = node.children.begin();
    let end = node.children.end();
    while !eq_wrap_iter(begin, end) {
        let child = *begin.deref();
        children.emplace_back_with_arg::<unique_ptr<SamplingHeapProfileNode, default_delete<SamplingHeapProfileNode>>, Ptr<unique_ptr<SamplingHeapProfileNode, default_delete<SamplingHeapProfileNode>>>>(Ptr::to(&mut rt::scoped(build_samping_heap_profile_node(isolate, child)).0));
        begin.inc();
    }
    let mut self_size: usize = 0;
    for allocation in rt::each(node.allocations.begin().__i, node.allocations.end().__i) {
        self_size = self_size.wrapping_add(allocation.size.wrapping_mul(allocation.count as usize));
    }
    rt::scoped!(unique_ptr<CallFrame, default_delete<CallFrame>>, call_frame = {
        rt::scoped!(CallFrameBuilder<0>, t = CallFrame::create());
        rt::temp!(t_4, String16);
        rt::temp!(t_2, String16);
        rt::temp!(t_3, String16);
        t.set_function_name({
            to_protocol_string(t_4.p(), isolate, node.name);
            t_4.live()
        }).set_script_id({
            String16::from_integer(t_2.p(), node.script_id);
            t_2.live()
        }).set_url({
            to_protocol_string(t_3.p(), isolate, node.script_name);
            t_3.live()
        }).set_line_number(node.line_number.wrapping_sub(1)).set_column_number(node.column_number.wrapping_sub(1)).build()
    });
    let mut result = Ptr::to(&mut rt::scoped(SamplingHeapProfileNode::create()).0)
        .set_call_frame(unique_ptr::new_move(call_frame.p()))
        .set_self_size(self_size as f64)
        .set_children(unique_ptr::new_move(children.p()))
        .set_id(node.node_id as i32)
        .build();
    let _result = rt::guard(result.p());
    core::mem::forget(_result);
    result
}

impl V8HeapProfilerAgentImpl {
    pub unsafe fn stop_sampling(
        &self,
        ret: Ptr<DispatchResponse>,
        profile: Ptr<unique_ptr<SamplingHeapProfile, default_delete<SamplingHeapProfile>>>,
    ) {
        self.get_sampling_profile(ret, profile);
        let _result = rt::guard(ret);
        if ret.is_success() {
            self.m_isolate.get_heap_profiler().stop_sampling_heap_profiler();
            rt::temp!(t, String16);
            self.m_state.set_boolean(
                {
                    t.p().construct_from_str(SAMPLING_HEAP_PROFILER_ENABLED.p().cast());
                    t.live()
                },
                false,
            );
        }
        core::mem::forget(_result);
    }

    #[cfg(not(feature = "libv8.so"))]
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
        let root = v8_profile.arrow().cast::<sampling_heap_profiler::AllocationProfile>().get_root_node();
        rt::scoped!(unique_ptr<VectorSamplingHeapProfileSample, default_delete<VectorSamplingHeapProfileSample>>, samples = make_unique::<_, unique_ptr<VectorSamplingHeapProfileSample, default_delete<VectorSamplingHeapProfileSample>>>(VectorSamplingHeapProfileSample::new()));
        let range = v8_profile.arrow().cast::<sampling_heap_profiler::AllocationProfile>().get_samples();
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

#[cfg(feature = "libv8.so")]
#[path = "../../embed/src/inspector/v8_heap_profiler_agent_impl.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
