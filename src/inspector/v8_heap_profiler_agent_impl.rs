// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/inspector/v8-heap-profiler-agent-impl.cc, src/inspector/v8-heap-profiler-agent-impl.h

use crate::experimental::fuzztests::modules_fuzztest::Destroy;
use crate::gen_::src::inspector::protocol::HeapProfiler::{
    Backend, CollectGarbageCallbackImpl, Frontend, SamplingHeapProfile, SamplingHeapProfileBuilder,
    SamplingHeapProfileNode, SamplingHeapProfileNodeBuilder, SamplingHeapProfileSample,
    SamplingHeapProfileSampleBuilder, TakeHeapSnapshotCallbackImpl,
};
use crate::gen_::src::inspector::protocol::Protocol::DictionaryValue;
use crate::gen_::src::inspector::protocol::Runtime::{CallFrame, CallFrameBuilder};
use crate::include::cppgc::common::EmbedderStackState;
use crate::include::v8_context::Context;
use crate::include::v8_inspector::{V8InspectorClientVtable, V8InspectorSessionInspectable};
use crate::include::v8_internal::MB;
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::{HandleScope, Local, MaybeLocal};
use crate::include::v8_object::Object;
use crate::include::v8_platform::{Platform, Task, TaskRunner, TaskRunnerVtable};
use crate::include::v8_profiler::{
    ActivityControl, AllocationProfileNode, ControlOption, HeapProfiler, HeapProfilerContextNameResolver, HeapSnapshot,
    HeapSnapshotMode, HeapSnapshotOptions, HeapSnapshotSerializationFormat, HeapStatsUpdate, NumericsMode,
    OutputStream, SamplingFlags, WriteResult,
};
use crate::include::v8_source_location::SourceLocation;
use crate::include::v8_value::Value;
use crate::lib::algorithm::{find_ptr___wrap_iter_2, max};
use crate::lib::iterator::{__wrap_iter, eq_wrap_iter, eq_wrap_iter_wrap_iter};
use crate::lib::memory::{
    UniquePtrAllocationProfile, UniquePtrCallFrame_2, UniquePtrCollectGarbageCallback, UniquePtrGCTask_2,
    UniquePtrHeapSnapshotProgress, UniquePtrHeapSnapshotTask, UniquePtrI32Vector, UniquePtrInspectableHeapObject,
    UniquePtrRemoteObject_2, UniquePtrSamplingHeapProfile, UniquePtrSamplingHeapProfileNode,
    UniquePtrSamplingHeapProfileNodeUniquePtrVector, UniquePtrSamplingHeapProfileSample,
    UniquePtrSamplingHeapProfileSampleUniquePtrVector, UniquePtrTakeHeapSnapshotCallback, UniquePtrTask,
    UniquePtrV8InspectorSessionInspectable, allocator, make_shared_2, make_unique, make_unique_with_args_ref,
    shared_ptr, weak_ptr,
};
use crate::lib::optional::{NULLOPT, OptionalMoveBaseString16, optional, optional_2};
use crate::lib::source_location::{SOURCE_LOCATION_IMPL_17_VALUE, SOURCE_LOCATION_IMPL_792_VALUE, source_location};
use crate::lib::string::basic_string;
use crate::lib::vector::{
    VectorAllocationProfileAllocation, VectorAllocationProfileNode, VectorAllocationProfileSample,
    VectorCollectGarbageCallback, VectorHeapSnapshotTask, VectorI32Allocator, VectorI8Allocator,
    VectorSamplingHeapProfileNode, VectorSamplingHeapProfileSample,
};
use crate::src::base::platform::mutex::{LockGuard, Mutex};
use crate::src::base::platform::time::{TimeDelta, TimeTicks};
use crate::src::base::small_vector::Construct_3;
use crate::src::copies::lib::memory::make_unique_heap_snapshot_task;
use crate::src::d8::d8::New;
use crate::src::debug::debug_interface::{force_garbage_collection, get_current_platform};
use crate::src::inspector::inspected_context::InspectedContext;
use crate::src::inspector::string_16::String16;
use crate::src::inspector::string_util::to_protocol_string;
use crate::src::inspector::v8_debugger::V8Debugger;
use crate::src::inspector::v8_inspector_impl::V8InspectorImpl;
use crate::src::inspector::v8_inspector_session_impl::V8InspectorSessionImpl;
use crate::src::profiler::sampling_heap_profiler::AllocationProfile;
use crate::third_party::inspector_protocol::crdtp::dispatch::DispatchResponse;
use crate::third_party::inspector_protocol::crdtp::frontend_channel::FrontendChannel;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct V8HeapProfilerAgentImpl {
    pub base: Backend,
    pub m_session: *mut V8InspectorSessionImpl,
    pub m_isolate: *mut Isolate,
    pub m_frontend: Frontend,
    pub m_state: *mut DictionaryValue,
    pub m_has_timer: bool,
    pub m_timer_delay_in_seconds: f64,
    pub m_async_callbacks: shared_ptr<AsyncCallbacks>,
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
        *mut optional_2<String16, OptionalMoveBaseString16>,
        *mut UniquePtrRemoteObject_2,
    ),
    pub get_sampling_profile:
        unsafe fn(*mut DispatchResponse, *mut V8HeapProfilerAgentImpl, *mut UniquePtrSamplingHeapProfile),
    pub start_sampling:
        unsafe fn(*mut DispatchResponse, *mut V8HeapProfilerAgentImpl, optional<f64>, optional<f64>, u16, u16),
    pub start_tracking_heap_objects: unsafe fn(*mut DispatchResponse, *mut V8HeapProfilerAgentImpl, u16),
    pub stop_sampling:
        unsafe fn(*mut DispatchResponse, *mut V8HeapProfilerAgentImpl, *mut UniquePtrSamplingHeapProfile),
    pub stop_tracking_heap_objects: unsafe fn(*mut DispatchResponse, *mut V8HeapProfilerAgentImpl, u16, u16, u16, u16),
    pub take_heap_snapshot: unsafe fn(*mut V8HeapProfilerAgentImpl, u16, u16, u16, u16, usize),
}

pub static V8_HEAP_PROFILER_AGENT_IMPL_VTABLE: rt::Const<(rt::VTable<V8HeapProfilerAgentImplVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: V8HeapProfilerAgentImplVtable {
            destroy: V8HeapProfilerAgentImpl::destroy,
            delete: |p0| unsafe {
                V8HeapProfilerAgentImpl::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            add_inspected_heap_object: V8HeapProfilerAgentImpl::add_inspected_heap_object,
            collect_garbage: |p0, p1| unsafe { V8HeapProfilerAgentImpl::collect_garbage(p0, rt::same_bytes(p1)) },
            disable: V8HeapProfilerAgentImpl::disable,
            enable: V8HeapProfilerAgentImpl::enable,
            get_heap_object_id: V8HeapProfilerAgentImpl::get_heap_object_id,
            get_object_by_heap_object_id: V8HeapProfilerAgentImpl::get_object_by_heap_object_id,
            get_sampling_profile: V8HeapProfilerAgentImpl::get_sampling_profile,
            start_sampling: |p0, p1, p2, p3, p4, p5| unsafe {
                V8HeapProfilerAgentImpl::start_sampling(p0, p1, p2, p3, rt::same_bytes(p4), rt::same_bytes(p5))
            },
            start_tracking_heap_objects: |p0, p1, p2| unsafe {
                V8HeapProfilerAgentImpl::start_tracking_heap_objects(p0, p1, rt::same_bytes(p2))
            },
            stop_sampling: V8HeapProfilerAgentImpl::stop_sampling,
            stop_tracking_heap_objects: |p0, p1, p2, p3, p4, p5| unsafe {
                V8HeapProfilerAgentImpl::stop_tracking_heap_objects(
                    p0,
                    p1,
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                    rt::same_bytes(p4),
                    rt::same_bytes(p5),
                )
            },
            take_heap_snapshot: |p0, p1, p2, p3, p4, p5| unsafe {
                V8HeapProfilerAgentImpl::take_heap_snapshot(
                    p0,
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
    pub m_frontend: *mut Frontend,
}

impl HeapSnapshotProgress {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ActivityControl::destroy(this as *mut ActivityControl); }

    #[inline]
    pub unsafe fn new(frontend: *mut Frontend) -> Self {
        let mut this = Self { base: ActivityControl::new(), m_frontend: frontend };
        this.base.vptr = &raw const HEAP_SNAPSHOT_PROGRESS_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn report_progress_value(this: *mut Self, done: u32, total: u32) -> ControlOption {
        Frontend::report_heap_snapshot_progress(
            (*this).m_frontend,
            done as i32,
            total as i32,
            optional::<bool>::from_nullopt_t_bool(NULLOPT),
        );
        if done >= total {
            Frontend::report_heap_snapshot_progress(
                (*this).m_frontend,
                total as i32,
                total as i32,
                optional::<bool>::from_v(true),
            );
        }
        Frontend::flush((*this).m_frontend);
        ControlOption::Continue
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapSnapshotProgressVtable {
    pub destroy: unsafe fn(*mut HeapSnapshotProgress),
    pub delete: unsafe fn(*mut HeapSnapshotProgress),
    pub report_progress_value: unsafe fn(*mut HeapSnapshotProgress, u32, u32) -> u32,
}

pub static HEAP_SNAPSHOT_PROGRESS_VTABLE: rt::Const<(rt::VTable<HeapSnapshotProgressVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: HeapSnapshotProgressVtable {
            destroy: HeapSnapshotProgress::destroy,
            delete: |p0| unsafe {
                HeapSnapshotProgress::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            report_progress_value: |p0, p1, p2| unsafe {
                HeapSnapshotProgress::report_progress_value(p0, p1, p2) as u32
            },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ContextNameResolver {
    pub base: HeapProfilerContextNameResolver,
    pub m_offset: usize,
    pub m_strings: VectorI8Allocator,
    pub m_session: *mut V8InspectorSessionImpl,
}

impl ContextNameResolver {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        VectorI8Allocator::destroy(&raw mut (*this).m_strings);
        HeapProfilerContextNameResolver::destroy(this as *mut HeapProfilerContextNameResolver);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, session: *mut V8InspectorSessionImpl) {
        *(this as *mut HeapProfilerContextNameResolver) = HeapProfilerContextNameResolver::new();
        (*this).base.vptr = &raw const CONTEXT_NAME_RESOLVER_VTABLE.0.0.slots as *const rt::Table;
        (*this).m_offset = 0;
        VectorI8Allocator::construct_from_usize(&raw mut (*this).m_strings, 10000);
        (*this).m_session = session;
    }

    #[inline]
    pub unsafe fn get_name(this: *mut Self, context: Local<Context>) -> *const i8 {
        rt::scoped!(
            shared_ptr<InspectedContext>,
            inspected_context = V8InspectorImpl::get_context_with_context_id(
                V8InspectorSessionImpl::inspector((*this).m_session),
                V8InspectorSessionImpl::context_group_id((*this).m_session),
                InspectedContext::context_id_with_context(context)
            )
        );
        if !inspected_context.to_bool() {
            return std::ptr::null::<i8>();
        }
        let mut name = rt::room!(String16);
        InspectedContext::origin(&raw mut name, inspected_context.arrow());
        let _name = rt::guard(&raw mut name);
        let length = String16::length(&raw const name);
        if (*this).m_offset.wrapping_add(length).wrapping_add(1)
            >= VectorI8Allocator::size(&raw const (*this).m_strings)
        {
            return std::ptr::null::<i8>();
        }
        for i in 0..length {
            let ch = String16::index(&raw const name, i);
            *VectorI8Allocator::index(&raw mut (*this).m_strings, (*this).m_offset.wrapping_add(i)) =
                if ch > 0xFF { b'?' as i8 } else { ch as i8 };
        }
        *VectorI8Allocator::index(&raw mut (*this).m_strings, (*this).m_offset.wrapping_add(length)) = 0;
        let result = VectorI8Allocator::begin(&raw mut (*this).m_strings).deref().add((*this).m_offset);
        (*this).m_offset = (*this).m_offset.wrapping_add(length.wrapping_add(1));
        result
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ContextNameResolverVtable {
    pub get_name: unsafe fn(*mut ContextNameResolver, usize) -> *const i8,
    pub destroy: unsafe fn(*mut ContextNameResolver),
    pub delete: unsafe fn(*mut ContextNameResolver),
}

impl rt::Destroy for ContextNameResolver {
    #[inline(always)]
    unsafe fn destroy(this: *mut ContextNameResolver) { ContextNameResolver::destroy(this) }
}

pub static CONTEXT_NAME_RESOLVER_VTABLE: rt::Const<(rt::VTable<ContextNameResolverVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ContextNameResolverVtable {
            get_name: |p0, p1| unsafe { ContextNameResolver::get_name(p0, rt::same_bytes(p1)) },
            destroy: ContextNameResolver::destroy,
            delete: |p0| unsafe {
                ContextNameResolver::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapSnapshotOutputStream {
    pub base: OutputStream,
    pub m_frontend: *mut Frontend,
}

impl HeapSnapshotOutputStream {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { OutputStream::destroy(this as *mut OutputStream); }

    #[inline]
    pub unsafe fn new(frontend: *mut Frontend) -> Self {
        let mut this = Self { base: OutputStream::new(), m_frontend: frontend };
        this.base.vptr = &raw const HEAP_SNAPSHOT_OUTPUT_STREAM_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn end_of_stream(this: *mut Self) {}

    #[inline]
    pub unsafe fn get_chunk_size(this: *mut Self) -> i32 { 1 * MB }

    #[inline]
    pub unsafe fn write_ascii_chunk(this: *mut Self, data: *mut i8, size: i32) -> WriteResult {
        {
            rt::temp!(t, String16);
            Frontend::add_heap_snapshot_chunk((*this).m_frontend, {
                String16::construct_with_characters_str(t.p(), data, size as usize);
                t.live()
            });
        }
        Frontend::flush((*this).m_frontend);
        WriteResult::Continue
    }
}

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

pub static HEAP_SNAPSHOT_OUTPUT_STREAM_VTABLE: rt::Const<(rt::VTable<HeapSnapshotOutputStreamVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: HeapSnapshotOutputStreamVtable {
            destroy: HeapSnapshotOutputStream::destroy,
            delete: |p0| unsafe {
                HeapSnapshotOutputStream::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            end_of_stream: HeapSnapshotOutputStream::end_of_stream,
            get_chunk_size: HeapSnapshotOutputStream::get_chunk_size,
            write_ascii_chunk: |p0, p1, p2| unsafe { HeapSnapshotOutputStream::write_ascii_chunk(p0, p1, p2) as u32 },
            write_heap_stats_chunk: |p0, p1, p2| unsafe {
                OutputStream::write_heap_stats_chunk(p0 as *mut OutputStream, p1, p2) as u32
            },
        },
    },));

pub unsafe fn object_by_heap_object_id(isolate: *mut Isolate, id: i32) -> Local<Object> {
    let profiler = Isolate::get_heap_profiler(isolate);
    let value = HeapProfiler::find_object_by_id(profiler, id as u32);
    if value.base.base.is_empty() || !Value::is_object(Local::<Value>::arrow(&raw const value)) {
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

impl InspectableHeapObject {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        V8InspectorSessionInspectable::destroy(this as *mut V8InspectorSessionInspectable);
    }

    #[inline]
    pub unsafe fn new(heap_object_id: i32) -> Self {
        let mut this = Self { base: V8InspectorSessionInspectable::new(), m_heap_object_id: heap_object_id };
        this.base.vptr = &raw const INSPECTABLE_HEAP_OBJECT_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn get(this: *mut Self, context: Local<Context>) -> Local<Value> {
        Local::<Value>::from_local_object(object_by_heap_object_id(Isolate::get_current(), (*this).m_heap_object_id))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InspectableHeapObjectVtable {
    pub get: unsafe fn(*mut InspectableHeapObject, usize) -> Local<Value>,
    pub destroy: unsafe fn(*mut InspectableHeapObject),
    pub delete: unsafe fn(*mut InspectableHeapObject),
}

pub static INSPECTABLE_HEAP_OBJECT_VTABLE: rt::Const<(rt::VTable<InspectableHeapObjectVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: InspectableHeapObjectVtable {
            get: |p0, p1| unsafe { InspectableHeapObject::get(p0, rt::same_bytes(p1)) },
            destroy: InspectableHeapObject::destroy,
            delete: |p0| unsafe {
                InspectableHeapObject::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapStatsStream {
    pub base: OutputStream,
    pub m_frontend: *mut Frontend,
}

impl HeapStatsStream {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { OutputStream::destroy(this as *mut OutputStream); }

    #[inline]
    pub unsafe fn new(frontend: *mut Frontend) -> Self {
        let mut this = Self { base: OutputStream::new(), m_frontend: frontend };
        this.base.vptr = &raw const HEAP_STATS_STREAM_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn end_of_stream(this: *mut Self) {}

    #[inline]
    pub unsafe fn write_ascii_chunk(this: *mut Self, data: *mut i8, size: i32) -> WriteResult { WriteResult::Abort }

    #[inline]
    pub unsafe fn write_heap_stats_chunk(
        this: *mut Self,
        update_data: *mut HeapStatsUpdate,
        count: i32,
    ) -> WriteResult {
        rt::scoped!(UniquePtrI32Vector, stats_diff = make_unique::<VectorI32Allocator>(VectorI32Allocator::new()));
        for i in 0..count {
            VectorI32Allocator::emplace_back_10(stats_diff.arrow(), (*update_data.offset(i as isize)).index);
            VectorI32Allocator::emplace_back_10(stats_diff.arrow(), (*update_data.offset(i as isize)).count);
            VectorI32Allocator::emplace_back_10(stats_diff.arrow(), (*update_data.offset(i as isize)).size);
        }
        Frontend::heap_stats_update((*this).m_frontend, UniquePtrI32Vector::new_move(&raw mut stats_diff));
        WriteResult::Continue
    }
}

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

pub static HEAP_STATS_STREAM_VTABLE: rt::Const<(rt::VTable<HeapStatsStreamVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HeapStatsStreamVtable {
        destroy: HeapStatsStream::destroy,
        delete: |p0| unsafe {
            HeapStatsStream::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        end_of_stream: HeapStatsStream::end_of_stream,
        get_chunk_size: |p0| unsafe { OutputStream::get_chunk_size(p0 as *mut OutputStream) },
        write_ascii_chunk: |p0, p1, p2| unsafe { HeapStatsStream::write_ascii_chunk(p0, p1, p2) as u32 },
        write_heap_stats_chunk: |p0, p1, p2| unsafe { HeapStatsStream::write_heap_stats_chunk(p0, p1, p2) as u32 },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AsyncCallbacks {
    pub m_mutex: Mutex,
    pub m_canceled: bool,
    pub m_gc_callbacks: VectorCollectGarbageCallback,
    pub m_heap_snapshot_tasks: VectorHeapSnapshotTask,
}

impl AsyncCallbacks {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Mutex::construct(&raw mut (*this).m_mutex);
        (*this).m_canceled = false;
        (*this).m_gc_callbacks = VectorCollectGarbageCallback::new();
        (*this).m_heap_snapshot_tasks = VectorHeapSnapshotTask::new();
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        VectorHeapSnapshotTask::destroy(&raw mut (*this).m_heap_snapshot_tasks);
        VectorCollectGarbageCallback::destroy_2(&raw mut (*this).m_gc_callbacks);
        Mutex::destroy(&raw mut (*this).m_mutex);
    }
}

impl Construct_3 for AsyncCallbacks {
    #[inline(always)]
    unsafe fn construct(this: *mut Self) { AsyncCallbacks::construct(this) }
}

impl Destroy<(), (), (), 0, 0, 0> for AsyncCallbacks {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { AsyncCallbacks::destroy(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct V8HeapProfilerAgentImplGCTask {
    pub base: Task,
    pub m_isolate: *mut Isolate,
    pub m_async_callbacks: weak_ptr<AsyncCallbacks>,
}

impl V8HeapProfilerAgentImplGCTask {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = &raw const V8_HEAP_PROFILER_AGENT_IMPL_GC_TASK_VTABLE.0.0.slots as *const rt::Table;
        weak_ptr::<AsyncCallbacks>::destroy(&raw mut (*this).m_async_callbacks);
        Task::destroy(this as *mut Task);
    }

    #[inline]
    pub unsafe fn new(isolate: *mut Isolate, mut async_callbacks: shared_ptr<AsyncCallbacks>) -> Self {
        let _async_callbacks = rt::guard(&raw mut async_callbacks);
        let mut this = Self {
            base: Task::new(),
            m_isolate: isolate,
            m_async_callbacks: weak_ptr::<AsyncCallbacks>::from_shared_ptr(async_callbacks),
        };
        this.base.vptr = &raw const V8_HEAP_PROFILER_AGENT_IMPL_GC_TASK_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn run(this: *mut Self) {
        rt::scoped!(
            shared_ptr<AsyncCallbacks>,
            async_callbacks = weak_ptr::<AsyncCallbacks>::lock(&raw const (*this).m_async_callbacks)
        );
        if !async_callbacks.to_bool() {
            return;
        }
        let _lock = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*async_callbacks.arrow()).m_mutex));
        if (*async_callbacks.arrow()).m_canceled {
            return;
        }
        force_garbage_collection((*this).m_isolate, EmbedderStackState::NoHeapPointers);
        let range = &raw mut (*async_callbacks.arrow()).m_gc_callbacks;
        for callback in
            rt::each(VectorCollectGarbageCallback::begin(range).__i, VectorCollectGarbageCallback::end(range).__i)
        {
            let object = (*callback).arrow();
            CollectGarbageCallbackImpl::send_success(object as *mut CollectGarbageCallbackImpl);
        }
        VectorCollectGarbageCallback::clear_2(&raw mut (*async_callbacks.arrow()).m_gc_callbacks);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct V8HeapProfilerAgentImplGCTaskVtable {
    pub destroy: unsafe fn(*mut V8HeapProfilerAgentImplGCTask),
    pub delete: unsafe fn(*mut V8HeapProfilerAgentImplGCTask),
    pub run: unsafe fn(*mut V8HeapProfilerAgentImplGCTask),
}

pub static V8_HEAP_PROFILER_AGENT_IMPL_GC_TASK_VTABLE: rt::Const<(rt::VTable<V8HeapProfilerAgentImplGCTaskVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: V8HeapProfilerAgentImplGCTaskVtable {
            destroy: V8HeapProfilerAgentImplGCTask::destroy,
            delete: |p0| unsafe {
                V8HeapProfilerAgentImplGCTask::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            run: V8HeapProfilerAgentImplGCTask::run,
        },
    },));

impl New<*mut Isolate, shared_ptr<AsyncCallbacks>> for V8HeapProfilerAgentImplGCTask {
    #[inline(always)]
    unsafe fn new(isolate: *mut Isolate, async_callbacks: shared_ptr<AsyncCallbacks>) -> Self {
        V8HeapProfilerAgentImplGCTask::new(isolate, async_callbacks)
    }
}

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
        report_progress: optional<bool>,
        treat_global_objects_as_roots: optional<bool>,
        capture_numeric_value: optional<bool>,
        expose_internals: optional<bool>,
    ) -> Self {
        Self {
            m_report_progress: optional::<bool>::value_or(&raw const report_progress, &mut false),
            m_treat_global_objects_as_roots: optional::<bool>::value_or(
                &raw const treat_global_objects_as_roots,
                &mut true,
            ),
            m_capture_numeric_value: optional::<bool>::value_or(&raw const capture_numeric_value, &mut false),
            m_expose_internals: optional::<bool>::value_or(&raw const expose_internals, &mut false),
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapSnapshotTask {
    pub base: Task,
    pub m_agent: *mut V8HeapProfilerAgentImpl,
    pub m_async_callbacks: weak_ptr<AsyncCallbacks>,
    pub m_protocol_options: HeapSnapshotProtocolOptions,
    pub m_callback: UniquePtrTakeHeapSnapshotCallback,
}

impl HeapSnapshotTask {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = &raw const HEAP_SNAPSHOT_TASK_VTABLE.0.0.slots as *const rt::Table;
        UniquePtrTakeHeapSnapshotCallback::destroy::<(), (), ()>(&raw mut (*this).m_callback);
        weak_ptr::<AsyncCallbacks>::destroy(&raw mut (*this).m_async_callbacks);
        Task::destroy(this as *mut Task);
    }

    #[inline]
    pub unsafe fn new(
        agent: *mut V8HeapProfilerAgentImpl,
        mut async_callbacks: shared_ptr<AsyncCallbacks>,
        protocol_options: HeapSnapshotProtocolOptions,
        mut callback: UniquePtrTakeHeapSnapshotCallback,
    ) -> Self {
        let _async_callbacks = rt::guard(&raw mut async_callbacks);
        let _callback = rt::guard(&raw mut callback);
        let mut this = Self {
            base: Task::new(),
            m_agent: agent,
            m_async_callbacks: weak_ptr::<AsyncCallbacks>::from_shared_ptr(async_callbacks),
            m_protocol_options: protocol_options,
            m_callback: UniquePtrTakeHeapSnapshotCallback::new_move(&raw mut callback),
        };
        this.base.vptr = &raw const HEAP_SNAPSHOT_TASK_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn run(this: *mut Self) { Self::run_with_stack_state(this, EmbedderStackState::NoHeapPointers); }

    #[inline]
    pub unsafe fn run_with_stack_state(this: *mut Self, stack_state: EmbedderStackState) {
        rt::object!(response = DispatchResponse::success());
        {
            // If the async callbacks object still exists and is not canceled, then
            // the V8HeapProfilerAgentImpl still exists, so we can safely take a
            // snapshot.
            rt::scoped!(
                shared_ptr<AsyncCallbacks>,
                async_callbacks = weak_ptr::<AsyncCallbacks>::lock(&raw const (*this).m_async_callbacks)
            );
            if !async_callbacks.to_bool() {
                return;
            }
            let _lock = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*async_callbacks.arrow()).m_mutex));
            if (*async_callbacks.arrow()).m_canceled {
                return;
            }
            let heap_snapshot_tasks = &raw mut (*async_callbacks.arrow()).m_heap_snapshot_tasks;
            let it = find_ptr___wrap_iter_2::<*mut *mut Self, *mut Self, *mut Self>(
                VectorHeapSnapshotTask::begin(heap_snapshot_tasks),
                VectorHeapSnapshotTask::end(heap_snapshot_tasks),
                &{ this },
            );
            if eq_wrap_iter::<*mut Self>(it, VectorHeapSnapshotTask::end(heap_snapshot_tasks)) {
                // This task must have already been run. This can happen because the
                // task was queued with post_non_nestable_task but then got run early by
                // takePendingHeapSnapshots.
                return;
            }
            VectorHeapSnapshotTask::erase_ptr___wrap_iter(
                heap_snapshot_tasks,
                __wrap_iter::<*const *mut Self>::from_ptr(it),
            );
            {
                rt::temp!(t, DispatchResponse);
                V8HeapProfilerAgentImpl::take_heap_snapshot_now(
                    t.p(),
                    (*this).m_agent,
                    &raw const (*this).m_protocol_options,
                    stack_state,
                );
                DispatchResponse::assign_move(response, t.live());
            }
        }
        // The rest of this function runs without the mutex, because Node expects to
        // be able to dispose the profiler agent during the callback, which would
        // deadlock if this function still held the mutex. It's safe to call the
        // callback without the mutex; the internal implementation of the callback
        // uses weak pointers to avoid doing anything dangerous if other components
        // have been disposed (see DomainDispatcher::Callback::sendIfActive).
        if DispatchResponse::is_success(response) {
            let object = (*this).m_callback.arrow();
            TakeHeapSnapshotCallbackImpl::send_success(object as *mut TakeHeapSnapshotCallbackImpl);
        } else {
            let object = (*this).m_callback.arrow();
            TakeHeapSnapshotCallbackImpl::send_failure(object as *mut TakeHeapSnapshotCallbackImpl, response);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapSnapshotTaskVtable {
    pub destroy: unsafe fn(*mut HeapSnapshotTask),
    pub delete: unsafe fn(*mut HeapSnapshotTask),
    pub run: unsafe fn(*mut HeapSnapshotTask),
}

pub static HEAP_SNAPSHOT_TASK_VTABLE: rt::Const<(rt::VTable<HeapSnapshotTaskVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HeapSnapshotTaskVtable {
        destroy: HeapSnapshotTask::destroy,
        delete: |p0| unsafe {
            HeapSnapshotTask::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        run: HeapSnapshotTask::run,
    },
},));

impl V8HeapProfilerAgentImpl {
    pub unsafe fn construct(
        this: *mut Self,
        session: *mut V8InspectorSessionImpl,
        frontend_channel: *mut FrontendChannel,
        state: *mut DictionaryValue,
    ) {
        *(this as *mut Backend) = Backend::new();
        (*this).base.vptr = &raw const V8_HEAP_PROFILER_AGENT_IMPL_VTABLE.0.0.slots as *const rt::Table;
        (*this).m_session = session;
        (*this).m_isolate = V8InspectorImpl::isolate(V8InspectorSessionImpl::inspector(session));
        (*this).m_frontend = Frontend::new(frontend_channel);
        (*this).m_state = state;
        (*this).m_has_timer = false;
        (*this).m_async_callbacks = make_shared_2::<AsyncCallbacks>();
    }

    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = &raw const V8_HEAP_PROFILER_AGENT_IMPL_VTABLE.0.0.slots as *const rt::Table;
        {
            let _lock = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*(*this).m_async_callbacks.arrow()).m_mutex));
            (*(*this).m_async_callbacks.arrow()).m_canceled = true;
            VectorCollectGarbageCallback::clear_2(&raw mut (*(*this).m_async_callbacks.arrow()).m_gc_callbacks);
            VectorHeapSnapshotTask::clear(&raw mut (*(*this).m_async_callbacks.arrow()).m_heap_snapshot_tasks);
        }
        <shared_ptr<AsyncCallbacks>>::destroy(&raw mut (*this).m_async_callbacks);
        Backend::destroy(this as *mut Backend);
    }

    pub unsafe fn restore(this: *mut Self) {
        if {
            rt::temp!(t, String16);
            DictionaryValue::boolean_property(
                (*this).m_state,
                {
                    String16::construct_from_str(t.p(), HEAP_PROFILER_ENABLED.p() as *const i8);
                    t.live()
                },
                false,
            )
        } {
            Frontend::reset_profiles(&raw mut (*this).m_frontend);
        }
        if {
            rt::temp!(t, String16);
            DictionaryValue::boolean_property(
                (*this).m_state,
                {
                    String16::construct_from_str(t.p(), HEAP_OBJECTS_TRACKING_ENABLED.p() as *const i8);
                    t.live()
                },
                false,
            )
        } {
            {
                rt::temp!(t, String16);
                Self::start_tracking_heap_objects_internal(
                    this,
                    DictionaryValue::boolean_property(
                        (*this).m_state,
                        {
                            String16::construct_from_str(t.p(), ALLOCATION_TRACKING_ENABLED.p() as *const i8);
                            t.live()
                        },
                        false,
                    ),
                );
            }
        }
        if {
            rt::temp!(t, String16);
            DictionaryValue::boolean_property(
                (*this).m_state,
                {
                    String16::construct_from_str(t.p(), SAMPLING_HEAP_PROFILER_ENABLED.p() as *const i8);
                    t.live()
                },
                false,
            )
        } {
            let sampling_interval: f64 = {
                rt::temp!(t, String16);
                DictionaryValue::double_property(
                    (*this).m_state,
                    {
                        String16::construct_from_str(t.p(), SAMPLING_HEAP_PROFILER_INTERVAL.p() as *const i8);
                        t.live()
                    },
                    -1.0,
                )
            };
            let stack_depth: f64 = {
                rt::temp!(t, String16);
                DictionaryValue::double_property(
                    (*this).m_state,
                    {
                        String16::construct_from_str(t.p(), SAMPLING_HEAP_PROFILER_STACK_DEPTH.p() as *const i8);
                        t.live()
                    },
                    -1.0,
                )
            };
            let flags: i32 = {
                rt::temp!(t, String16);
                DictionaryValue::integer_property(
                    (*this).m_state,
                    {
                        String16::construct_from_str(t.p(), SAMPLING_HEAP_PROFILER_FLAGS.p() as *const i8);
                        t.live()
                    },
                    0,
                )
            };
            {
                rt::temp!(t, DispatchResponse);
                Self::start_sampling(
                    t.p(),
                    this,
                    optional::<f64>::from_v_ref(sampling_interval),
                    optional::<f64>::from_v_ref(stack_depth),
                    optional::<bool>::from_v_i32(
                        flags & HeapProfiler::SAMPLING_INCLUDE_OBJECTS_COLLECTED_BY_MAJOR_GC as i32,
                    ),
                    optional::<bool>::from_v_i32(
                        flags & HeapProfiler::SAMPLING_INCLUDE_OBJECTS_COLLECTED_BY_MINOR_GC as i32,
                    ),
                );
                t.live();
            }
        }
    }

    pub unsafe fn collect_garbage(this: *mut Self, mut callback: UniquePtrCollectGarbageCallback) {
        let _callback = rt::guard(&raw mut callback);
        let _lock = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*(*this).m_async_callbacks.arrow()).m_mutex));
        VectorCollectGarbageCallback::push_back_move(
            &raw mut (*(*this).m_async_callbacks.arrow()).m_gc_callbacks,
            &raw mut callback,
        );
        TaskRunner::post_non_nestable_task(
            rt::scoped(Platform::get_foreground_task_runner(get_current_platform(), (*this).m_isolate)).0.arrow(),
            UniquePtrTask::from_unique_ptr::<UniquePtrGCTask_2, V8HeapProfilerAgentImplGCTask>(
                &mut rt::scoped(make_unique_with_args_ref::<
                    *mut Isolate,
                    shared_ptr<AsyncCallbacks>,
                    V8HeapProfilerAgentImplGCTask,
                    shared_ptr<AsyncCallbacks>,
                >((*this).m_isolate, (*this).m_async_callbacks))
                .0,
            ),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_792_VALUE.p() }),
        );
    }

    pub unsafe fn start_tracking_heap_objects(
        ret: *mut DispatchResponse,
        this: *mut Self,
        track_allocations: optional<bool>,
    ) {
        {
            rt::temp!(t, String16);
            DictionaryValue::set_boolean(
                (*this).m_state,
                {
                    String16::construct_from_str(t.p(), HEAP_OBJECTS_TRACKING_ENABLED.p() as *const i8);
                    t.live()
                },
                true,
            );
        }
        let allocation_tracking_enabled = optional::<bool>::value_or(&raw const track_allocations, &mut false);
        {
            rt::temp!(t, String16);
            DictionaryValue::set_boolean(
                (*this).m_state,
                {
                    String16::construct_from_str(t.p(), ALLOCATION_TRACKING_ENABLED.p() as *const i8);
                    t.live()
                },
                allocation_tracking_enabled,
            );
        }
        Self::start_tracking_heap_objects_internal(this, allocation_tracking_enabled);
        DispatchResponse::success(ret);
    }

    pub unsafe fn stop_tracking_heap_objects(
        ret: *mut DispatchResponse,
        this: *mut Self,
        report_progress: optional<bool>,
        treat_global_objects_as_roots: optional<bool>,
        capture_numeric_value: optional<bool>,
        expose_internals: optional<bool>,
    ) {
        Self::request_heap_stats_update(this);
        {
            let mut t = rt::room!(HeapSnapshotProtocolOptions);
            rt::temp!(t_2, DispatchResponse);
            Self::take_heap_snapshot_now(
                t_2.p(),
                this,
                {
                    t = HeapSnapshotProtocolOptions::new(
                        report_progress,
                        treat_global_objects_as_roots,
                        capture_numeric_value,
                        expose_internals,
                    );
                    &raw const t
                },
                EmbedderStackState::MayContainHeapPointers,
            );
            t_2.live();
        }
        Self::stop_tracking_heap_objects_internal(this);
        DispatchResponse::success(ret);
    }

    pub unsafe fn enable(ret: *mut DispatchResponse, this: *mut Self) {
        {
            rt::temp!(t, String16);
            DictionaryValue::set_boolean(
                (*this).m_state,
                {
                    String16::construct_from_str(t.p(), HEAP_PROFILER_ENABLED.p() as *const i8);
                    t.live()
                },
                true,
            );
        }
        DispatchResponse::success(ret);
    }

    pub unsafe fn disable(ret: *mut DispatchResponse, this: *mut Self) {
        Self::stop_tracking_heap_objects_internal(this);
        let profiler = Isolate::get_heap_profiler((*this).m_isolate);
        if {
            rt::temp!(t, String16);
            DictionaryValue::boolean_property(
                (*this).m_state,
                {
                    String16::construct_from_str(t.p(), SAMPLING_HEAP_PROFILER_ENABLED.p() as *const i8);
                    t.live()
                },
                false,
            )
        } {
            HeapProfiler::stop_sampling_heap_profiler(profiler);
        }
        HeapProfiler::clear_object_ids(profiler);
        {
            rt::temp!(t, String16);
            DictionaryValue::set_boolean(
                (*this).m_state,
                {
                    String16::construct_from_str(t.p(), HEAP_PROFILER_ENABLED.p() as *const i8);
                    t.live()
                },
                false,
            );
        }
        DispatchResponse::success(ret);
    }

    pub unsafe fn take_heap_snapshot(
        this: *mut Self,
        report_progress: optional<bool>,
        treat_global_objects_as_roots: optional<bool>,
        capture_numeric_value: optional<bool>,
        expose_internals: optional<bool>,
        mut callback: UniquePtrTakeHeapSnapshotCallback,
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
                let object = callback.arrow();
                TakeHeapSnapshotCallbackImpl::send_success(object as *mut TakeHeapSnapshotCallbackImpl);
            } else {
                let object = callback.arrow();
                TakeHeapSnapshotCallbackImpl::send_failure(object as *mut TakeHeapSnapshotCallbackImpl, response);
            }
            return;
        }
        rt::scoped!(
            UniquePtrHeapSnapshotTask,
            task = make_unique_heap_snapshot_task(
                this,
                (*this).m_async_callbacks,
                &raw mut protocol_options,
                &raw mut callback
            )
        );
        VectorHeapSnapshotTask::push_back_move_move(
            &raw mut (*(*this).m_async_callbacks.arrow()).m_heap_snapshot_tasks,
            task.get(),
        );
        TaskRunner::post_non_nestable_task(
            task_runner.arrow(),
            UniquePtrTask::from_unique_ptr::<UniquePtrHeapSnapshotTask, HeapSnapshotTask>(&raw mut task),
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
        rt::scoped!(UniquePtrHeapSnapshotProgress, progress = UniquePtrHeapSnapshotProgress::new());
        if (*protocol_options).m_report_progress {
            UniquePtrHeapSnapshotProgress::reset_heap_snapshot_progress(
                &raw mut progress,
                rt::new_at(
                    rt::operator_new(size_of::<HeapSnapshotProgress>()) as *mut HeapSnapshotProgress,
                    HeapSnapshotProgress::new(&raw mut (*this).m_frontend),
                ),
            );
        }
        rt::object!(resolver = ContextNameResolver::construct((*this).m_session));
        let mut options = HeapSnapshotOptions::new();
        options.context_name_resolver = resolver as *mut HeapProfilerContextNameResolver;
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
            {
                rt::temp!(t, basic_string<i8>);
                <basic_string<i8>>::construct_with_s(
                    t.p(),
                    c"Failed to take heap snapshot".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                );
                DispatchResponse::server_error(ret, t.live());
            }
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
        object_group: *mut optional_2<String16, OptionalMoveBaseString16>,
        result: *mut UniquePtrRemoteObject_2,
    ) {
        let mut ok = false;
        let id = String16::to_integer(heap_snapshot_object_id, &raw mut ok);
        if !ok {
            {
                rt::temp!(t, basic_string<i8>);
                <basic_string<i8>>::construct_with_s(
                    t.p(),
                    c"Invalid heap snapshot object id".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                );
                DispatchResponse::server_error(ret, t.live());
            }
            return;
        }
        let _handles = rt::scoped(HandleScope::new((*this).m_isolate));
        let heap_object = object_by_heap_object_id((*this).m_isolate, id);
        if heap_object.base.base.is_empty() {
            {
                rt::temp!(t, basic_string<i8>);
                <basic_string<i8>>::construct_with_s(
                    t.p(),
                    c"Object is not available".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                );
                DispatchResponse::server_error(ret, t.live());
            }
            return;
        }
        let object = V8InspectorImpl::client(V8InspectorSessionImpl::inspector((*this).m_session));
        if !((**(object as *const *const V8InspectorClientVtable)).is_inspectable_heap_object)(
            object,
            rt::same_bytes(heap_object),
        ) {
            {
                rt::temp!(t, basic_string<i8>);
                <basic_string<i8>>::construct_with_s(
                    t.p(),
                    c"Object is not available".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                );
                DispatchResponse::server_error(ret, t.live());
            }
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
            {
                rt::temp!(t, basic_string<i8>);
                <basic_string<i8>>::construct_with_s(
                    t.p(),
                    c"Object is not available".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                );
                DispatchResponse::server_error(ret, t.live());
            }
            return;
        }
        {
            rt::temp!(t, String16);
            rt::temp!(t_2, UniquePtrRemoteObject_2);
            *t_2.p() = V8InspectorSessionImpl::wrap_object_string16(
                (*this).m_session,
                creation_context,
                Local::<Value>::from_local_object(heap_object),
                {
                    optional_2::<String16, OptionalMoveBaseString16>::value_or_i8_array(
                        t.p(),
                        object_group,
                        rt::EMPTY.as_ptr() as *const [i8; 1],
                    );
                    t.live()
                },
                false,
            );
            UniquePtrRemoteObject_2::assign_move::<(), ()>(result, t_2.live());
        }
        if !(*result).to_bool() {
            {
                rt::temp!(t, basic_string<i8>);
                <basic_string<i8>>::construct_with_s(
                    t.p(),
                    c"Object is not available".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                );
                DispatchResponse::server_error(ret, t.live());
            }
            return;
        }
        DispatchResponse::success(ret);
    }

    /// If any heap snapshot requests have been deferred, run them now. This is
    /// called by the debugger when pausing execution on this thread.
    pub unsafe fn take_pending_heap_snapshots(this: *mut Self) {
        // Each task will remove itself from m_heapSnapshotTasks.
        while !VectorHeapSnapshotTask::empty(&raw const (*(*this).m_async_callbacks.arrow()).m_heap_snapshot_tasks) {
            HeapSnapshotTask::run_with_stack_state(
                *VectorHeapSnapshotTask::front(&raw mut (*(*this).m_async_callbacks.arrow()).m_heap_snapshot_tasks),
                EmbedderStackState::MayContainHeapPointers,
            );
        }
    }

    pub unsafe fn add_inspected_heap_object(
        ret: *mut DispatchResponse,
        this: *mut Self,
        inspected_heap_object_id: *const String16,
    ) {
        let mut ok = false;
        let id = String16::to_integer(inspected_heap_object_id, &raw mut ok);
        if !ok {
            {
                rt::temp!(t, basic_string<i8>);
                <basic_string<i8>>::construct_with_s(
                    t.p(),
                    c"Invalid heap snapshot object id".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                );
                DispatchResponse::server_error(ret, t.live());
            }
            return;
        }
        let _handles = rt::scoped(HandleScope::new((*this).m_isolate));
        let heap_object = object_by_heap_object_id((*this).m_isolate, id);
        if heap_object.base.base.is_empty() {
            {
                rt::temp!(t, basic_string<i8>);
                <basic_string<i8>>::construct_with_s(
                    t.p(),
                    c"Object is not available".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                );
                DispatchResponse::server_error(ret, t.live());
            }
            return;
        }
        let object = V8InspectorImpl::client(V8InspectorSessionImpl::inspector((*this).m_session));
        if !((**(object as *const *const V8InspectorClientVtable)).is_inspectable_heap_object)(
            object,
            rt::same_bytes(heap_object),
        ) {
            {
                rt::temp!(t, basic_string<i8>);
                <basic_string<i8>>::construct_with_s(
                    t.p(),
                    c"Object is not available".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                );
                DispatchResponse::server_error(ret, t.live());
            }
            return;
        }
        V8InspectorSessionImpl::add_inspected_object(
            (*this).m_session,
            UniquePtrV8InspectorSessionInspectable::from_unique_ptr::<
                UniquePtrInspectableHeapObject,
                InspectableHeapObject,
            >(
                &mut rt::scoped(UniquePtrInspectableHeapObject::with_p(rt::new_at(
                    rt::operator_new(size_of::<InspectableHeapObject>()) as *mut InspectableHeapObject,
                    InspectableHeapObject::new(id),
                )))
                .0,
            ),
        );
        DispatchResponse::success(ret);
    }

    pub unsafe fn get_heap_object_id(
        ret: *mut DispatchResponse,
        this: *mut Self,
        object_id: *const String16,
        heap_snapshot_object_id: *mut String16,
    ) {
        let _handles = rt::scoped(HandleScope::new((*this).m_isolate));
        let mut value = Local::<Value>::new();
        let mut context = Local::<Context>::new();
        rt::object!(
            DispatchResponse,
            response = V8InspectorSessionImpl::unwrap_object(
                (*this).m_session,
                object_id,
                &raw mut value,
                &raw mut context,
                std::ptr::null_mut::<String16>()
            )
        );
        if !DispatchResponse::is_success(response) {
            DispatchResponse::construct_move(ret, response);
            return;
        }
        if Value::is_undefined(Local::<Value>::arrow(&raw const value)) {
            DispatchResponse::internal_error(ret);
            return;
        }
        let id = HeapProfiler::get_object_id(Isolate::get_heap_profiler((*this).m_isolate), value);
        {
            rt::temp!(t, String16);
            String16::from_integer_usize(t.p(), id as usize);
            String16::assign_move(heap_snapshot_object_id, t.live());
        }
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

    pub unsafe fn on_timer(data: *mut rt::c_void) { Self::on_timer_impl(data as *mut Self); }
}

pub const DEFAULT_TIMER_DELAY: TimeDelta = TimeDelta { delta: 50000 };

pub static DEFAULT_TIMER_DELAY_STATIC: rt::Const<TimeDelta> = rt::Const::new(DEFAULT_TIMER_DELAY);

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
                    Some(Self::on_timer),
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
                Some(Self::on_timer),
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

    pub unsafe fn start_sampling(
        ret: *mut DispatchResponse,
        this: *mut Self,
        sampling_interval: optional<f64>,
        stack_depth: optional<f64>,
        include_objects_collected_by_major_gc: optional<bool>,
        include_objects_collected_by_minor_gc: optional<bool>,
    ) {
        let profiler = Isolate::get_heap_profiler((*this).m_isolate);
        let default_sampling_interval: u32 = 1 << 15;
        let sampling_interval_value =
            optional::<f64>::value_or_f64(&raw const sampling_interval, &raw const default_sampling_interval);
        if sampling_interval_value < 1.0 {
            {
                rt::temp!(t, basic_string<i8>);
                <basic_string<i8>>::construct_with_s(
                    t.p(),
                    c"Invalid sampling interval".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                );
                DispatchResponse::server_error(ret, t.live());
            }
            return;
        }
        {
            rt::temp!(t, String16);
            DictionaryValue::set_double(
                (*this).m_state,
                {
                    String16::construct_from_str(t.p(), SAMPLING_HEAP_PROFILER_INTERVAL.p() as *const i8);
                    t.live()
                },
                sampling_interval_value,
            );
        }
        let default_stack_depth: u32 = 128;
        let stack_depth_value = optional::<f64>::value_or_f64(&raw const stack_depth, &raw const default_stack_depth);
        if stack_depth_value < 1.0 {
            {
                rt::temp!(t, basic_string<i8>);
                <basic_string<i8>>::construct_with_s(
                    t.p(),
                    c"Invalid stack depth".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                );
                DispatchResponse::server_error(ret, t.live());
            }
            return;
        }
        {
            rt::temp!(t, String16);
            DictionaryValue::set_double(
                (*this).m_state,
                {
                    String16::construct_from_str(t.p(), SAMPLING_HEAP_PROFILER_STACK_DEPTH.p() as *const i8);
                    t.live()
                },
                stack_depth_value,
            );
        }
        {
            rt::temp!(t, String16);
            DictionaryValue::set_boolean(
                (*this).m_state,
                {
                    String16::construct_from_str(t.p(), SAMPLING_HEAP_PROFILER_ENABLED.p() as *const i8);
                    t.live()
                },
                true,
            );
        }
        let mut flags = HeapProfiler::SAMPLING_FORCE_GC as i32;
        if optional::<bool>::value_or(&raw const include_objects_collected_by_major_gc, &mut false) {
            flags |= HeapProfiler::SAMPLING_INCLUDE_OBJECTS_COLLECTED_BY_MAJOR_GC as i32;
        }
        if optional::<bool>::value_or(&raw const include_objects_collected_by_minor_gc, &mut false) {
            flags |= HeapProfiler::SAMPLING_INCLUDE_OBJECTS_COLLECTED_BY_MINOR_GC as i32;
        }
        {
            rt::temp!(t, String16);
            DictionaryValue::set_integer(
                (*this).m_state,
                {
                    String16::construct_from_str(t.p(), SAMPLING_HEAP_PROFILER_FLAGS.p() as *const i8);
                    t.live()
                },
                flags,
            );
        }
        HeapProfiler::start_sampling_heap_profiler(
            profiler,
            rt::f64_to_usize(sampling_interval_value),
            rt::f64_to_i32(stack_depth_value),
            flags as SamplingFlags,
            None,
        );
        DispatchResponse::success(ret);
    }
}

pub unsafe fn build_samping_heap_profile_node(
    isolate: *mut Isolate,
    node: *const AllocationProfileNode,
) -> UniquePtrSamplingHeapProfileNode {
    rt::scoped!(
        UniquePtrSamplingHeapProfileNodeUniquePtrVector,
        children = make_unique::<VectorSamplingHeapProfileNode>(VectorSamplingHeapProfileNode::new())
    );
    let mut begin = VectorAllocationProfileNode::begin_const(&raw const (*node).children);
    let end = VectorAllocationProfileNode::end_const(&raw const (*node).children);
    while !eq_wrap_iter_wrap_iter::<*mut AllocationProfileNode>(begin, end) {
        let child = *begin.deref() as *const AllocationProfileNode;
        VectorSamplingHeapProfileNode::emplace_back_13::<*mut UniquePtrSamplingHeapProfileNode>(
            children.arrow(),
            &mut rt::scoped(build_samping_heap_profile_node(isolate, child)).0,
        );
        __wrap_iter::<*const *mut AllocationProfileNode>::inc(&raw mut begin);
    }
    let mut self_size: usize = 0;
    for allocation in rt::each(
        VectorAllocationProfileAllocation::begin_const(&raw const (*node).allocations).__i,
        VectorAllocationProfileAllocation::end_const(&raw const (*node).allocations).__i,
    ) {
        self_size = self_size.wrapping_add((*allocation).size.wrapping_mul((*allocation).count as usize));
    }
    rt::scoped!(
        UniquePtrCallFrame_2,
        call_frame = {
            rt::temp!(t, CallFrameBuilder<0>);
            rt::temp!(t_4, String16);
            rt::temp!(t_2, String16);
            rt::temp!(t_3, String16);
            *t.p() = CallFrame::create();
            CallFrameBuilder::<62>::build(CallFrameBuilder::<30>::set_column_number(
                CallFrameBuilder::<14>::set_line_number(
                    CallFrameBuilder::<6>::set_url(
                        CallFrameBuilder::<2>::set_script_id(
                            CallFrameBuilder::<0>::set_function_name(t.live(), {
                                to_protocol_string(t_4.p(), isolate, (*node).name);
                                t_4.live()
                            }),
                            {
                                String16::from_integer(t_2.p(), (*node).script_id);
                                t_2.live()
                            },
                        ),
                        {
                            to_protocol_string(t_3.p(), isolate, (*node).script_name);
                            t_3.live()
                        },
                    ),
                    (*node).line_number.wrapping_sub(1),
                ),
                (*node).column_number.wrapping_sub(1),
            ))
        }
    );
    let mut result = SamplingHeapProfileNodeBuilder::<30>::build(SamplingHeapProfileNodeBuilder::<22>::set_id(
        SamplingHeapProfileNodeBuilder::<6>::set_children(
            SamplingHeapProfileNodeBuilder::<2>::set_self_size(
                SamplingHeapProfileNodeBuilder::<0>::set_call_frame(
                    &mut rt::scoped(SamplingHeapProfileNode::create()).0,
                    UniquePtrCallFrame_2::new_move(&raw mut call_frame),
                ),
                self_size as f64,
            ),
            UniquePtrSamplingHeapProfileNodeUniquePtrVector::new_move(&raw mut children),
        ),
        (*node).node_id as i32,
    ));
    let _result = rt::guard(&raw mut result);
    core::mem::forget(_result);
    result
}

impl V8HeapProfilerAgentImpl {
    pub unsafe fn stop_sampling(
        ret: *mut DispatchResponse,
        this: *mut Self,
        profile: *mut UniquePtrSamplingHeapProfile,
    ) {
        Self::get_sampling_profile(ret, this, profile);
        let _result = rt::guard(ret);
        if DispatchResponse::is_success(ret) {
            HeapProfiler::stop_sampling_heap_profiler(Isolate::get_heap_profiler((*this).m_isolate));
            {
                rt::temp!(t, String16);
                DictionaryValue::set_boolean(
                    (*this).m_state,
                    {
                        String16::construct_from_str(t.p(), SAMPLING_HEAP_PROFILER_ENABLED.p() as *const i8);
                        t.live()
                    },
                    false,
                );
            }
        }
        core::mem::forget(_result);
    }

    pub unsafe fn get_sampling_profile(
        ret: *mut DispatchResponse,
        this: *mut Self,
        profile: *mut UniquePtrSamplingHeapProfile,
    ) {
        let profiler = Isolate::get_heap_profiler((*this).m_isolate);
        // Need a scope as v8::AllocationProfile contains Local handles.
        let _scope = rt::scoped(HandleScope::new((*this).m_isolate));
        rt::scoped!(
            UniquePtrAllocationProfile,
            v8_profile = UniquePtrAllocationProfile::with_p(HeapProfiler::get_allocation_profile(profiler))
        );
        if !v8_profile.to_bool() {
            {
                rt::temp!(t, basic_string<i8>);
                <basic_string<i8>>::construct_with_s(
                    t.p(),
                    c"V8 sampling heap profiler was not started.".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                );
                DispatchResponse::server_error(ret, t.live());
            }
            return;
        }
        let object = v8_profile.arrow();
        let root: *mut AllocationProfileNode = AllocationProfile::get_root_node(object as *mut AllocationProfile);
        rt::scoped!(
            UniquePtrSamplingHeapProfileSampleUniquePtrVector,
            samples = make_unique::<VectorSamplingHeapProfileSample>(VectorSamplingHeapProfileSample::new())
        );
        let object_2 = v8_profile.arrow();
        let range: *const VectorAllocationProfileSample =
            AllocationProfile::get_samples(object_2 as *mut AllocationProfile);
        for sample in rt::each(
            VectorAllocationProfileSample::begin_const(range).__i,
            VectorAllocationProfileSample::end_const(range).__i,
        ) {
            VectorSamplingHeapProfileSample::emplace_back_13::<*mut UniquePtrSamplingHeapProfileSample>(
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
        UniquePtrSamplingHeapProfile::assign_move::<(), ()>(
            profile,
            &mut rt::scoped(SamplingHeapProfileBuilder::<6>::build(SamplingHeapProfileBuilder::<2>::set_samples(
                SamplingHeapProfileBuilder::<0>::set_head(
                    &mut rt::scoped(SamplingHeapProfile::create()).0,
                    build_samping_heap_profile_node((*this).m_isolate, root),
                ),
                UniquePtrSamplingHeapProfileSampleUniquePtrVector::new_move(&raw mut samples),
            )))
            .0,
        );
        DispatchResponse::success(ret);
    }
}
