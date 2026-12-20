// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/inspector/v8-heap-profiler-agent-impl.cc, src/inspector/v8-heap-profiler-agent-impl.h

use crate::gen_::src::inspector::protocol::HeapProfiler::{
    Backend, CollectGarbageCallbackImpl, Frontend, SamplingHeapProfile, SamplingHeapProfileNode,
    SamplingHeapProfileNode_SamplingHeapProfileNodeBuilder, SamplingHeapProfileSample,
    SamplingHeapProfileSample_SamplingHeapProfileSampleBuilder, SamplingHeapProfile_SamplingHeapProfileBuilder,
    TakeHeapSnapshotCallbackImpl,
};
use crate::gen_::src::inspector::protocol::Protocol::DictionaryValue;
use crate::gen_::src::inspector::protocol::Runtime::{CallFrame, CallFrame_CallFrameBuilder};
use crate::include::cppgc::common::{EmbedderStackState, embedder_stack_state};
use crate::include::v8_context::Context;
use crate::include::v8_inspector::{V8InspectorClient_vtable, V8InspectorSession_Inspectable};
use crate::include::v8_internal::MB;
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::{HandleScope, Local, MaybeLocal};
use crate::include::v8_object::Object;
use crate::include::v8_platform::{Platform, Task, TaskRunner, TaskRunner_vtable};
use crate::include::v8_profiler::{
    ActivityControl, ActivityControl_ControlOption, AllocationProfile_Node, HeapProfiler,
    HeapProfiler_ContextNameResolver, HeapProfiler_HeapSnapshotOptions, HeapProfiler_SamplingFlags, HeapSnapshot,
    HeapStatsUpdate, OutputStream, OutputStream_WriteResult, heap_profiler_heap_snapshot_mode,
    heap_profiler_numerics_mode,
};
use crate::include::v8_source_location::SourceLocation;
use crate::include::v8_value::Value;
use crate::lib::__algorithm::find::__Cr_find_T_T_T_232_a6d55;
use crate::lib::__algorithm::max::max_TimeDelta;
use crate::lib::__iterator::wrap_iter::{__Cr_op_eq_T_T_1f82b, __Cr_op_eq_T_T_bc68b, __wrap_iter};
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::shared_ptr::{shared_ptr, weak_ptr};
use crate::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_CallFrame_2b440, __Cr_unique_ptr_Inspectable_231ba, __Cr_unique_ptr_RemoteObject_46b3c,
    __Cr_unique_ptr_Task_abff1, make_unique_T_712, unique_ptr_13db, unique_ptr_AllocationProfile,
    unique_ptr_CollectGarbageCallback, unique_ptr_HeapSnapshotProgress, unique_ptr_InspectableHeapObject,
    unique_ptr_SamplingHeapProfile, unique_ptr_SamplingHeapProfileNode, unique_ptr_TakeHeapSnapshotCallback,
    unique_ptr_c51f, unique_ptr_vector_i32,
};
use crate::lib::__optional::nullopt_t::nullopt;
use crate::lib::__optional::optional::{__Cr_optional_15d95, __Cr_optional_695cf, __optional_move_base_String16_0};
use crate::lib::__vector::vector::{
    __Cr_vector_Allocation_53012, __Cr_vector_Node_ptr_71f02, vector_002f, vector_3a74, vector_HeapSnapshotTask_ptr,
    vector_Sample, vector_c41a, vector_i32, vector_i8,
};
use crate::lib::source_location::{
    __Cr_source_location___impl_value_11aa1, __Cr_source_location___impl_value_32ff1, source_location,
};
use crate::lib::string::basic_string;
use crate::src::base::platform::mutex::{LockGuard, Mutex};
use crate::src::base::platform::time::{TimeDelta, TimeTicks};
use crate::src::copies::lib::__memory::shared_ptr::make_shared_AsyncCallbacks_0;
use crate::src::copies::lib::__memory::unique_ptr::{make_unique_GCTask_94a7, make_unique_HeapSnapshotTask_e8db};
use crate::src::debug::debug_interface::{ForceGarbageCollection, GetCurrentPlatform};
use crate::src::inspector::inspected_context::InspectedContext;
use crate::src::inspector::string_16::String16;
use crate::src::inspector::string_util::toProtocolString;
use crate::src::inspector::v8_debugger::V8Debugger;
use crate::src::inspector::v8_inspector_impl::V8InspectorImpl;
use crate::src::inspector::v8_inspector_session_impl::V8InspectorSessionImpl;
use crate::src::profiler::sampling_heap_profiler::AllocationProfile;
use crate::third_party::inspector_protocol::crdtp::dispatch::DispatchResponse;
use crate::third_party::inspector_protocol::crdtp::frontend_channel::FrontendChannel;

pub static heapProfilerEnabled: rt::Const<[i8; 20]> = rt::Const::new(rt::chars(b"heapProfilerEnabled"));

pub static heapObjectsTrackingEnabled: rt::Const<[i8; 27]> = rt::Const::new(rt::chars(b"heapObjectsTrackingEnabled"));

pub static allocationTrackingEnabled_: rt::Const<[i8; 26]> = rt::Const::new(rt::chars(b"allocationTrackingEnabled"));

pub static samplingHeapProfilerEnabled: rt::Const<[i8; 28]> = rt::Const::new(rt::chars(b"samplingHeapProfilerEnabled"));

pub static samplingHeapProfilerInterval: rt::Const<[i8; 29]> =
    rt::Const::new(rt::chars(b"samplingHeapProfilerInterval"));

pub static samplingHeapProfilerStackDepth: rt::Const<[i8; 31]> =
    rt::Const::new(rt::chars(b"samplingHeapProfilerStackDepth"));

pub static samplingHeapProfilerFlags: rt::Const<[i8; 26]> = rt::Const::new(rt::chars(b"samplingHeapProfilerFlags"));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapSnapshotProgress {
    pub base: ActivityControl,
    pub m_frontend: *mut Frontend,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapSnapshotProgress_vtable {
    pub destroy: unsafe fn(*mut HeapSnapshotProgress),
    pub delete: unsafe fn(*mut HeapSnapshotProgress),
    pub ReportProgressValue: unsafe fn(*mut HeapSnapshotProgress, u32, u32) -> ActivityControl_ControlOption,
}

pub static HeapSnapshotProgress_VTABLE: rt::Const<(rt::VTable<HeapSnapshotProgress_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: HeapSnapshotProgress_vtable {
            destroy: HeapSnapshotProgress::dtor,
            delete: |p0| unsafe {
                HeapSnapshotProgress::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            ReportProgressValue: HeapSnapshotProgress::ReportProgressValue,
        },
    },));

impl HeapSnapshotProgress {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ActivityControl::dtor(this as *mut ActivityControl); }

    #[inline]
    pub unsafe fn new(frontend: *mut Frontend) -> Self {
        let mut this = Self { base: ActivityControl::new(), m_frontend: frontend };
        this.base.vptr = &raw const HeapSnapshotProgress_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn ReportProgressValue(this: *mut Self, done: u32, total: u32) -> ActivityControl_ControlOption {
        Frontend::reportHeapSnapshotProgress(
            (*this).m_frontend,
            done as i32,
            total as i32,
            __Cr_optional_15d95::<bool>::__Cr_new_nullopt_t_a7b26(nullopt),
        );
        if done >= total {
            Frontend::reportHeapSnapshotProgress(
                (*this).m_frontend,
                total as i32,
                total as i32,
                __Cr_optional_15d95::<bool>::__Cr_new_T_389_124fd(true),
            );
        }
        Frontend::flush((*this).m_frontend);
        ActivityControl::kContinue
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ContextNameResolver_vtable {
    pub GetName: unsafe fn(*mut ContextNameResolver, usize) -> *const i8,
    pub destroy: unsafe fn(*mut ContextNameResolver),
    pub delete: unsafe fn(*mut ContextNameResolver),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ContextNameResolver {
    pub base: HeapProfiler_ContextNameResolver,
    pub m_offset: usize,
    pub m_strings: vector_i8,
    pub m_session: *mut V8InspectorSessionImpl,
}

impl rt::Destroy for ContextNameResolver {
    #[inline(always)]
    unsafe fn destroy(this: *mut ContextNameResolver) { ContextNameResolver::dtor(this) }
}

pub static ContextNameResolver_VTABLE: rt::Const<(rt::VTable<ContextNameResolver_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ContextNameResolver_vtable {
            GetName: |p0, p1| unsafe { ContextNameResolver::GetName(p0, rt::same_bytes(p1)) },
            destroy: ContextNameResolver::dtor,
            delete: |p0| unsafe {
                ContextNameResolver::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
        },
    },));

impl ContextNameResolver {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        vector_i8::__Cr_dtor_6810b(&raw mut (*this).m_strings);
        HeapProfiler_ContextNameResolver::dtor(this as *mut HeapProfiler_ContextNameResolver);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, session: *mut V8InspectorSessionImpl) {
        *(this as *mut HeapProfiler_ContextNameResolver) = HeapProfiler_ContextNameResolver::new();
        (*this).base.vptr = &raw const ContextNameResolver_VTABLE.0.0.slots as *const rt::Table;
        (*this).m_offset = 0;
        vector_i8::__Cr_ctor_usize_791fc(&raw mut (*this).m_strings, 10000);
        (*this).m_session = session;
    }

    #[inline]
    pub unsafe fn GetName(this: *mut Self, context: Local<Context>) -> *const i8 {
        let mut inspected_context = V8InspectorImpl::getContext_i32(
            V8InspectorSessionImpl::inspector((*this).m_session),
            V8InspectorSessionImpl::contextGroupId((*this).m_session),
            InspectedContext::contextId_Local_Context(context),
        );
        let _inspected_context = rt::guard(&raw mut inspected_context);
        if !inspected_context.__Cr_to_bool_const_8afed() {
            return std::ptr::null::<i8>();
        }
        let mut name = rt::room!(String16);
        InspectedContext::origin(&raw mut name, inspected_context.op_arrow());
        let _name = rt::guard(&raw mut name);
        let length = String16::length(&raw const name);
        if (*this).m_offset.wrapping_add(length).wrapping_add(1) >= vector_i8::size(&raw const (*this).m_strings) {
            return std::ptr::null::<i8>();
        }
        for i in 0..length {
            let ch = String16::op_index(&raw const name, i);
            *vector_i8::op_index(&raw mut (*this).m_strings, (*this).m_offset.wrapping_add(i)) =
                if ch > 0xFF { b'?' as i8 } else { ch as i8 };
        }
        *vector_i8::op_index(&raw mut (*this).m_strings, (*this).m_offset.wrapping_add(length)) = 0;
        let result = vector_i8::begin(&raw mut (*this).m_strings).op_deref().add((*this).m_offset);
        (*this).m_offset = (*this).m_offset.wrapping_add(length.wrapping_add(1));
        result
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapSnapshotOutputStream {
    pub base: OutputStream,
    pub m_frontend: *mut Frontend,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapSnapshotOutputStream_vtable {
    pub destroy: unsafe fn(*mut HeapSnapshotOutputStream),
    pub delete: unsafe fn(*mut HeapSnapshotOutputStream),
    pub EndOfStream: unsafe fn(*mut HeapSnapshotOutputStream),
    pub GetChunkSize: unsafe fn(*mut HeapSnapshotOutputStream) -> i32,
    pub WriteAsciiChunk: unsafe fn(*mut HeapSnapshotOutputStream, *mut i8, i32) -> OutputStream_WriteResult,
    pub WriteHeapStatsChunk:
        unsafe fn(*mut HeapSnapshotOutputStream, *mut HeapStatsUpdate, i32) -> OutputStream_WriteResult,
}

pub static HeapSnapshotOutputStream_VTABLE: rt::Const<(rt::VTable<HeapSnapshotOutputStream_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: HeapSnapshotOutputStream_vtable {
            destroy: HeapSnapshotOutputStream::dtor,
            delete: |p0| unsafe {
                HeapSnapshotOutputStream::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            EndOfStream: HeapSnapshotOutputStream::EndOfStream,
            GetChunkSize: HeapSnapshotOutputStream::GetChunkSize,
            WriteAsciiChunk: HeapSnapshotOutputStream::WriteAsciiChunk,
            WriteHeapStatsChunk: |p0, p1, p2| unsafe {
                OutputStream::WriteHeapStatsChunk(p0 as *mut OutputStream, p1, p2)
            },
        },
    },));

impl HeapSnapshotOutputStream {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { OutputStream::dtor(this as *mut OutputStream); }

    #[inline]
    pub unsafe fn new(frontend: *mut Frontend) -> Self {
        let mut this = Self { base: OutputStream::new(), m_frontend: frontend };
        this.base.vptr = &raw const HeapSnapshotOutputStream_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn EndOfStream(this: *mut Self) {}

    #[inline]
    pub unsafe fn GetChunkSize(this: *mut Self) -> i32 { 1 * MB }

    #[inline]
    pub unsafe fn WriteAsciiChunk(this: *mut Self, data: *mut i8, size: i32) -> OutputStream_WriteResult {
        {
            rt::temp!(t_1, String16);
            Frontend::addHeapSnapshotChunk((*this).m_frontend, {
                String16::ctor_i8_ptr_usize(t_1.p(), data, size as usize);
                t_1.live()
            });
        }
        Frontend::flush((*this).m_frontend);
        OutputStream::kContinue
    }
}

pub unsafe fn objectByHeapObjectId(isolate: *mut Isolate, id: i32) -> Local<Object> {
    let profiler = Isolate::GetHeapProfiler(isolate);
    let value = HeapProfiler::FindObjectById(profiler, id as u32);
    if value.base.base.IsEmpty() || !Value::IsObject(Local::<Value>::op_arrow(&raw const value)) {
        return Local::<Object>::new();
    }
    value.v8_As_const_432_fa655::<Object>()
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InspectableHeapObject {
    pub base: V8InspectorSession_Inspectable,
    pub m_heapObjectId: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InspectableHeapObject_vtable {
    pub get: unsafe fn(*mut InspectableHeapObject, usize) -> Local<Value>,
    pub destroy: unsafe fn(*mut InspectableHeapObject),
    pub delete: unsafe fn(*mut InspectableHeapObject),
}

pub static InspectableHeapObject_VTABLE: rt::Const<(rt::VTable<InspectableHeapObject_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: InspectableHeapObject_vtable {
            get: |p0, p1| unsafe { InspectableHeapObject::get(p0, rt::same_bytes(p1)) },
            destroy: InspectableHeapObject::dtor,
            delete: |p0| unsafe {
                InspectableHeapObject::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
        },
    },));

impl InspectableHeapObject {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        V8InspectorSession_Inspectable::dtor(this as *mut V8InspectorSession_Inspectable);
    }

    #[inline]
    pub unsafe fn new(heapObjectId: i32) -> Self {
        let mut this = Self { base: V8InspectorSession_Inspectable::new(), m_heapObjectId: heapObjectId };
        this.base.vptr = &raw const InspectableHeapObject_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn get(this: *mut Self, context: Local<Context>) -> Local<Value> {
        Local::<Value>::new_T_373::<Object>(objectByHeapObjectId(Isolate::GetCurrent(), (*this).m_heapObjectId))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapStatsStream {
    pub base: OutputStream,
    pub m_frontend: *mut Frontend,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapStatsStream_vtable {
    pub destroy: unsafe fn(*mut HeapStatsStream),
    pub delete: unsafe fn(*mut HeapStatsStream),
    pub EndOfStream: unsafe fn(*mut HeapStatsStream),
    pub GetChunkSize: unsafe fn(*mut HeapStatsStream) -> i32,
    pub WriteAsciiChunk: unsafe fn(*mut HeapStatsStream, *mut i8, i32) -> OutputStream_WriteResult,
    pub WriteHeapStatsChunk: unsafe fn(*mut HeapStatsStream, *mut HeapStatsUpdate, i32) -> OutputStream_WriteResult,
}

pub static HeapStatsStream_VTABLE: rt::Const<(rt::VTable<HeapStatsStream_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HeapStatsStream_vtable {
        destroy: HeapStatsStream::dtor,
        delete: |p0| unsafe {
            HeapStatsStream::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        EndOfStream: HeapStatsStream::EndOfStream,
        GetChunkSize: |p0| unsafe { OutputStream::GetChunkSize(p0 as *mut OutputStream) },
        WriteAsciiChunk: HeapStatsStream::WriteAsciiChunk,
        WriteHeapStatsChunk: HeapStatsStream::WriteHeapStatsChunk,
    },
},));

impl HeapStatsStream {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { OutputStream::dtor(this as *mut OutputStream); }

    #[inline]
    pub unsafe fn new(frontend: *mut Frontend) -> Self {
        let mut this = Self { base: OutputStream::new(), m_frontend: frontend };
        this.base.vptr = &raw const HeapStatsStream_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn EndOfStream(this: *mut Self) {}

    #[inline]
    pub unsafe fn WriteAsciiChunk(this: *mut Self, data: *mut i8, size: i32) -> OutputStream_WriteResult {
        OutputStream::kAbort
    }

    #[inline]
    pub unsafe fn WriteHeapStatsChunk(
        this: *mut Self,
        updateData: *mut HeapStatsUpdate,
        count: i32,
    ) -> OutputStream_WriteResult {
        let mut statsDiff = make_unique_T_712::<vector_i32>(vector_i32::new());
        let _statsDiff = rt::guard(&raw mut statsDiff);
        for i in 0..count {
            vector_i32::emplace_back_u32_ref_1091(statsDiff.op_arrow(), (*updateData.offset(i as isize)).index);
            vector_i32::emplace_back_u32_ref_1091(statsDiff.op_arrow(), (*updateData.offset(i as isize)).count);
            vector_i32::emplace_back_u32_ref_1091(statsDiff.op_arrow(), (*updateData.offset(i as isize)).size);
        }
        Frontend::heapStatsUpdate((*this).m_frontend, unique_ptr_vector_i32::new(&raw mut statsDiff));
        OutputStream::kContinue
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct V8HeapProfilerAgentImpl_AsyncCallbacks {
    pub m_mutex: Mutex,
    pub m_canceled: bool,
    pub m_gcCallbacks: vector_3a74,
    pub m_heapSnapshotTasks: vector_HeapSnapshotTask_ptr,
}

impl V8HeapProfilerAgentImpl_AsyncCallbacks {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Mutex::ctor(&raw mut (*this).m_mutex);
        (*this).m_canceled = false;
        (*this).m_gcCallbacks = vector_3a74::new();
        (*this).m_heapSnapshotTasks = vector_HeapSnapshotTask_ptr::new();
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        vector_HeapSnapshotTask_ptr::__Cr_dtor_6810b(&raw mut (*this).m_heapSnapshotTasks);
        vector_3a74::__Cr_dtor_7af03(&raw mut (*this).m_gcCallbacks);
        Mutex::dtor(&raw mut (*this).m_mutex);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct V8HeapProfilerAgentImpl_GCTask {
    pub base: Task,
    pub m_isolate: *mut Isolate,
    pub m_asyncCallbacks: weak_ptr<V8HeapProfilerAgentImpl_AsyncCallbacks>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct V8HeapProfilerAgentImpl_GCTask_vtable {
    pub destroy: unsafe fn(*mut V8HeapProfilerAgentImpl_GCTask),
    pub delete: unsafe fn(*mut V8HeapProfilerAgentImpl_GCTask),
    pub Run: unsafe fn(*mut V8HeapProfilerAgentImpl_GCTask),
}

pub static V8HeapProfilerAgentImpl_GCTask_VTABLE: rt::Const<(rt::VTable<V8HeapProfilerAgentImpl_GCTask_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: V8HeapProfilerAgentImpl_GCTask_vtable {
            destroy: V8HeapProfilerAgentImpl_GCTask::dtor,
            delete: |p0| unsafe {
                V8HeapProfilerAgentImpl_GCTask::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            Run: V8HeapProfilerAgentImpl_GCTask::Run,
        },
    },));

impl V8HeapProfilerAgentImpl_GCTask {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.vptr = &raw const V8HeapProfilerAgentImpl_GCTask_VTABLE.0.0.slots as *const rt::Table;
        weak_ptr::<V8HeapProfilerAgentImpl_AsyncCallbacks>::dtor(&raw mut (*this).m_asyncCallbacks);
        Task::dtor(this as *mut Task);
    }

    #[inline]
    pub unsafe fn new(
        isolate: *mut Isolate,
        mut asyncCallbacks: shared_ptr<V8HeapProfilerAgentImpl_AsyncCallbacks>,
    ) -> Self {
        let _asyncCallbacks = rt::guard(&raw mut asyncCallbacks);
        let mut this = Self {
            base: Task::new(),
            m_isolate: isolate,
            m_asyncCallbacks: weak_ptr::<V8HeapProfilerAgentImpl_AsyncCallbacks>::new_T_1172(asyncCallbacks),
        };
        this.base.vptr = &raw const V8HeapProfilerAgentImpl_GCTask_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn Run(this: *mut Self) {
        let mut asyncCallbacks =
            weak_ptr::<V8HeapProfilerAgentImpl_AsyncCallbacks>::lock(&raw const (*this).m_asyncCallbacks);
        let _asyncCallbacks = rt::guard(&raw mut asyncCallbacks);
        if !asyncCallbacks.__Cr_to_bool_const_8afed() {
            return;
        }
        let _lock = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*asyncCallbacks.op_arrow()).m_mutex));
        if (*asyncCallbacks.op_arrow()).m_canceled {
            return;
        }
        ForceGarbageCollection((*this).m_isolate, embedder_stack_state::kNoHeapPointers);
        let range_1 = &raw mut (*asyncCallbacks.op_arrow()).m_gcCallbacks;
        for callback in rt::each(vector_3a74::begin(range_1).__i_, vector_3a74::end(range_1).__i_) {
            let this_1 = (*callback).op_arrow();
            CollectGarbageCallbackImpl::sendSuccess(this_1 as *mut CollectGarbageCallbackImpl);
        }
        vector_3a74::__Cr_clear_de2e5(&raw mut (*asyncCallbacks.op_arrow()).m_gcCallbacks);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct V8HeapProfilerAgentImpl_HeapSnapshotProtocolOptions {
    pub m_reportProgress: bool,
    pub m_treatGlobalObjectsAsRoots: bool,
    pub m_captureNumericValue: bool,
    pub m_exposeInternals: bool,
}

impl V8HeapProfilerAgentImpl_HeapSnapshotProtocolOptions {
    #[inline]
    pub unsafe fn new(
        reportProgress: __Cr_optional_15d95<bool>,
        treatGlobalObjectsAsRoots: __Cr_optional_15d95<bool>,
        captureNumericValue: __Cr_optional_15d95<bool>,
        exposeInternals: __Cr_optional_15d95<bool>,
    ) -> Self {
        Self {
            m_reportProgress: __Cr_optional_15d95::<bool>::value_or_const(&raw const reportProgress, &mut false),
            m_treatGlobalObjectsAsRoots: __Cr_optional_15d95::<bool>::value_or_const(
                &raw const treatGlobalObjectsAsRoots,
                &mut true,
            ),
            m_captureNumericValue: __Cr_optional_15d95::<bool>::value_or_const(
                &raw const captureNumericValue,
                &mut false,
            ),
            m_exposeInternals: __Cr_optional_15d95::<bool>::value_or_const(&raw const exposeInternals, &mut false),
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct V8HeapProfilerAgentImpl_HeapSnapshotTask {
    pub base: Task,
    pub m_agent: *mut V8HeapProfilerAgentImpl,
    pub m_asyncCallbacks: weak_ptr<V8HeapProfilerAgentImpl_AsyncCallbacks>,
    pub m_protocolOptions: V8HeapProfilerAgentImpl_HeapSnapshotProtocolOptions,
    pub m_callback: unique_ptr_TakeHeapSnapshotCallback,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct V8HeapProfilerAgentImpl_HeapSnapshotTask_vtable {
    pub destroy: unsafe fn(*mut V8HeapProfilerAgentImpl_HeapSnapshotTask),
    pub delete: unsafe fn(*mut V8HeapProfilerAgentImpl_HeapSnapshotTask),
    pub Run: unsafe fn(*mut V8HeapProfilerAgentImpl_HeapSnapshotTask),
}

pub static V8HeapProfilerAgentImpl_HeapSnapshotTask_VTABLE: rt::Const<(
    rt::VTable<V8HeapProfilerAgentImpl_HeapSnapshotTask_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: V8HeapProfilerAgentImpl_HeapSnapshotTask_vtable {
        destroy: V8HeapProfilerAgentImpl_HeapSnapshotTask::dtor,
        delete: |p0| unsafe {
            V8HeapProfilerAgentImpl_HeapSnapshotTask::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        Run: V8HeapProfilerAgentImpl_HeapSnapshotTask::Run,
    },
},));

impl V8HeapProfilerAgentImpl_HeapSnapshotTask {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.vptr = &raw const V8HeapProfilerAgentImpl_HeapSnapshotTask_VTABLE.0.0.slots as *const rt::Table;
        unique_ptr_TakeHeapSnapshotCallback::__Cr_dtor_290d8(&raw mut (*this).m_callback);
        weak_ptr::<V8HeapProfilerAgentImpl_AsyncCallbacks>::dtor(&raw mut (*this).m_asyncCallbacks);
        Task::dtor(this as *mut Task);
    }

    #[inline]
    pub unsafe fn new(
        agent: *mut V8HeapProfilerAgentImpl,
        mut asyncCallbacks: shared_ptr<V8HeapProfilerAgentImpl_AsyncCallbacks>,
        protocolOptions: V8HeapProfilerAgentImpl_HeapSnapshotProtocolOptions,
        mut callback: unique_ptr_TakeHeapSnapshotCallback,
    ) -> Self {
        let _asyncCallbacks = rt::guard(&raw mut asyncCallbacks);
        let _callback = rt::guard(&raw mut callback);
        let mut this = Self {
            base: Task::new(),
            m_agent: agent,
            m_asyncCallbacks: weak_ptr::<V8HeapProfilerAgentImpl_AsyncCallbacks>::new_T_1172(asyncCallbacks),
            m_protocolOptions: protocolOptions,
            m_callback: unique_ptr_TakeHeapSnapshotCallback::new(&raw mut callback),
        };
        this.base.vptr = &raw const V8HeapProfilerAgentImpl_HeapSnapshotTask_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn Run(this: *mut Self) { Self::Run_EmbedderStackState(this, embedder_stack_state::kNoHeapPointers); }

    #[inline]
    pub unsafe fn Run_EmbedderStackState(this: *mut Self, stackState: EmbedderStackState) {
        rt::local!(response, DispatchResponse);
        DispatchResponse::Success(response);
        let _response = rt::guard(response);
        {
            // If the async callbacks object still exists and is not canceled, then
            // the V8HeapProfilerAgentImpl still exists, so we can safely take a
            // snapshot.
            let mut asyncCallbacks =
                weak_ptr::<V8HeapProfilerAgentImpl_AsyncCallbacks>::lock(&raw const (*this).m_asyncCallbacks);
            let _asyncCallbacks = rt::guard(&raw mut asyncCallbacks);
            if !asyncCallbacks.__Cr_to_bool_const_8afed() {
                return;
            }
            let _lock = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*asyncCallbacks.op_arrow()).m_mutex));
            if (*asyncCallbacks.op_arrow()).m_canceled {
                return;
            }
            let heapSnapshotTasks = &raw mut (*asyncCallbacks.op_arrow()).m_heapSnapshotTasks;
            let it = __Cr_find_T_T_T_232_a6d55::<Self>(
                vector_HeapSnapshotTask_ptr::begin(heapSnapshotTasks),
                vector_HeapSnapshotTask_ptr::end(heapSnapshotTasks),
                &{ this },
            );
            if __Cr_op_eq_T_T_bc68b::<*mut Self>(it, vector_HeapSnapshotTask_ptr::end(heapSnapshotTasks)) {
                // This task must have already been run. This can happen because the
                // task was queued with PostNonNestableTask but then got run early by
                // takePendingHeapSnapshots.
                return;
            }
            vector_HeapSnapshotTask_ptr::__Cr_erase_T_95407(
                heapSnapshotTasks,
                __wrap_iter::<*const *mut Self>::new_T_56(it),
            );
            {
                rt::temp!(t_1, DispatchResponse);
                V8HeapProfilerAgentImpl::takeHeapSnapshotNow(
                    t_1.p(),
                    (*this).m_agent,
                    &raw const (*this).m_protocolOptions,
                    stackState,
                );
                DispatchResponse::op_assign(response, t_1.live());
            }
        }
        // The rest of this function runs without the mutex, because Node expects to
        // be able to dispose the profiler agent during the callback, which would
        // deadlock if this function still held the mutex. It's safe to call the
        // callback without the mutex; the internal implementation of the callback
        // uses weak pointers to avoid doing anything dangerous if other components
        // have been disposed (see DomainDispatcher::Callback::sendIfActive).
        if DispatchResponse::IsSuccess(response) {
            let this_2 = (*this).m_callback.op_arrow();
            TakeHeapSnapshotCallbackImpl::sendSuccess(this_2 as *mut TakeHeapSnapshotCallbackImpl);
        } else {
            let this_3 = (*this).m_callback.op_arrow();
            TakeHeapSnapshotCallbackImpl::sendFailure(this_3 as *mut TakeHeapSnapshotCallbackImpl, response);
        }
    }
}

impl V8HeapProfilerAgentImpl {
    pub unsafe fn ctor(
        this: *mut Self,
        session: *mut V8InspectorSessionImpl,
        frontendChannel: *mut FrontendChannel,
        state: *mut DictionaryValue,
    ) {
        *(this as *mut Backend) = Backend::new();
        (*this).base.vptr = &raw const V8HeapProfilerAgentImpl_VTABLE.0.0.slots as *const rt::Table;
        (*this).m_session = session;
        (*this).m_isolate = V8InspectorImpl::isolate(V8InspectorSessionImpl::inspector(session));
        (*this).m_frontend = Frontend::new(frontendChannel);
        (*this).m_state = state;
        (*this).m_hasTimer = false;
        (*this).m_asyncCallbacks = make_shared_AsyncCallbacks_0();
    }

    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.vptr = &raw const V8HeapProfilerAgentImpl_VTABLE.0.0.slots as *const rt::Table;
        {
            let _lock = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*(*this).m_asyncCallbacks.op_arrow()).m_mutex));
            (*(*this).m_asyncCallbacks.op_arrow()).m_canceled = true;
            vector_3a74::__Cr_clear_de2e5(&raw mut (*(*this).m_asyncCallbacks.op_arrow()).m_gcCallbacks);
            vector_HeapSnapshotTask_ptr::__Cr_clear_b473f(
                &raw mut (*(*this).m_asyncCallbacks.op_arrow()).m_heapSnapshotTasks,
            );
        }
        <shared_ptr<V8HeapProfilerAgentImpl_AsyncCallbacks>>::dtor(&raw mut (*this).m_asyncCallbacks);
        Backend::dtor(this as *mut Backend);
    }

    pub unsafe fn restore(this: *mut Self) {
        if {
            rt::temp!(t_1, String16);
            DictionaryValue::booleanProperty(
                (*this).m_state,
                {
                    String16::ctor_i8_ptr(t_1.p(), heapProfilerEnabled.p() as *const i8);
                    t_1.live()
                },
                false,
            )
        } {
            Frontend::resetProfiles(&raw mut (*this).m_frontend);
        }
        if {
            rt::temp!(t_2, String16);
            DictionaryValue::booleanProperty(
                (*this).m_state,
                {
                    String16::ctor_i8_ptr(t_2.p(), heapObjectsTrackingEnabled.p() as *const i8);
                    t_2.live()
                },
                false,
            )
        } {
            {
                rt::temp!(t_3, String16);
                Self::startTrackingHeapObjectsInternal(
                    this,
                    DictionaryValue::booleanProperty(
                        (*this).m_state,
                        {
                            String16::ctor_i8_ptr(t_3.p(), allocationTrackingEnabled_.p() as *const i8);
                            t_3.live()
                        },
                        false,
                    ),
                );
            }
        }
        if {
            rt::temp!(t_4, String16);
            DictionaryValue::booleanProperty(
                (*this).m_state,
                {
                    String16::ctor_i8_ptr(t_4.p(), samplingHeapProfilerEnabled.p() as *const i8);
                    t_4.live()
                },
                false,
            )
        } {
            let samplingInterval: f64 = {
                rt::temp!(t_5, String16);
                DictionaryValue::doubleProperty(
                    (*this).m_state,
                    {
                        String16::ctor_i8_ptr(t_5.p(), samplingHeapProfilerInterval.p() as *const i8);
                        t_5.live()
                    },
                    -1.0,
                )
            };
            let stackDepth: f64 = {
                rt::temp!(t_6, String16);
                DictionaryValue::doubleProperty(
                    (*this).m_state,
                    {
                        String16::ctor_i8_ptr(t_6.p(), samplingHeapProfilerStackDepth.p() as *const i8);
                        t_6.live()
                    },
                    -1.0,
                )
            };
            let flags: i32 = {
                rt::temp!(t_7, String16);
                DictionaryValue::integerProperty(
                    (*this).m_state,
                    {
                        String16::ctor_i8_ptr(t_7.p(), samplingHeapProfilerFlags.p() as *const i8);
                        t_7.live()
                    },
                    0,
                )
            };
            {
                rt::temp!(t_8, DispatchResponse);
                Self::startSampling(
                    t_8.p(),
                    this,
                    __Cr_optional_15d95::<f64>::__Cr_new_T_389_124fd(samplingInterval),
                    __Cr_optional_15d95::<f64>::__Cr_new_T_389_124fd(stackDepth),
                    __Cr_optional_15d95::<bool>::__Cr_new_i32_0_i32_ref_389_0bb8a(
                        flags & HeapProfiler::kSamplingIncludeObjectsCollectedByMajorGC as i32,
                    ),
                    __Cr_optional_15d95::<bool>::__Cr_new_i32_0_i32_ref_389_0bb8a(
                        flags & HeapProfiler::kSamplingIncludeObjectsCollectedByMinorGC as i32,
                    ),
                );
                t_8.live();
            }
        }
    }

    pub unsafe fn collectGarbage(this: *mut Self, mut callback: unique_ptr_CollectGarbageCallback) {
        let _callback = rt::guard(&raw mut callback);
        let _lock = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*(*this).m_asyncCallbacks.op_arrow()).m_mutex));
        vector_3a74::__Cr_push_back_T_73067(
            &raw mut (*(*this).m_asyncCallbacks.op_arrow()).m_gcCallbacks,
            &raw mut callback,
        );
        TaskRunner::PostNonNestableTask(
            rt::scoped(Platform::GetForegroundTaskRunner(GetCurrentPlatform(), (*this).m_isolate)).0.op_arrow(),
            __Cr_unique_ptr_Task_abff1::__Cr_new_T_192_5224d::<V8HeapProfilerAgentImpl_GCTask>(
                &mut rt::scoped(make_unique_GCTask_94a7((*this).m_isolate, (*this).m_asyncCallbacks)).0,
            ),
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_32ff1.p() }),
        );
    }

    pub unsafe fn startTrackingHeapObjects(
        ret: *mut DispatchResponse,
        this: *mut Self,
        trackAllocations: __Cr_optional_15d95<bool>,
    ) {
        {
            rt::temp!(t_1, String16);
            DictionaryValue::setBoolean(
                (*this).m_state,
                {
                    String16::ctor_i8_ptr(t_1.p(), heapObjectsTrackingEnabled.p() as *const i8);
                    t_1.live()
                },
                true,
            );
        }
        let allocationTrackingEnabled =
            __Cr_optional_15d95::<bool>::value_or_const(&raw const trackAllocations, &mut false);
        {
            rt::temp!(t_2, String16);
            DictionaryValue::setBoolean(
                (*this).m_state,
                {
                    String16::ctor_i8_ptr(t_2.p(), allocationTrackingEnabled_.p() as *const i8);
                    t_2.live()
                },
                allocationTrackingEnabled,
            );
        }
        Self::startTrackingHeapObjectsInternal(this, allocationTrackingEnabled);
        DispatchResponse::Success(ret);
    }

    pub unsafe fn stopTrackingHeapObjects(
        ret: *mut DispatchResponse,
        this: *mut Self,
        reportProgress: __Cr_optional_15d95<bool>,
        treatGlobalObjectsAsRoots: __Cr_optional_15d95<bool>,
        captureNumericValue: __Cr_optional_15d95<bool>,
        exposeInternals: __Cr_optional_15d95<bool>,
    ) {
        Self::requestHeapStatsUpdate(this);
        {
            let mut t_2 = rt::room!(V8HeapProfilerAgentImpl_HeapSnapshotProtocolOptions);
            rt::temp!(t_1, DispatchResponse);
            Self::takeHeapSnapshotNow(
                t_1.p(),
                this,
                {
                    t_2 = V8HeapProfilerAgentImpl_HeapSnapshotProtocolOptions::new(
                        reportProgress,
                        treatGlobalObjectsAsRoots,
                        captureNumericValue,
                        exposeInternals,
                    );
                    &raw const t_2
                },
                embedder_stack_state::kMayContainHeapPointers,
            );
            t_1.live();
        }
        Self::stopTrackingHeapObjectsInternal(this);
        DispatchResponse::Success(ret);
    }

    pub unsafe fn enable(ret: *mut DispatchResponse, this: *mut Self) {
        {
            rt::temp!(t_1, String16);
            DictionaryValue::setBoolean(
                (*this).m_state,
                {
                    String16::ctor_i8_ptr(t_1.p(), heapProfilerEnabled.p() as *const i8);
                    t_1.live()
                },
                true,
            );
        }
        DispatchResponse::Success(ret);
    }

    pub unsafe fn disable(ret: *mut DispatchResponse, this: *mut Self) {
        Self::stopTrackingHeapObjectsInternal(this);
        let profiler = Isolate::GetHeapProfiler((*this).m_isolate);
        if {
            rt::temp!(t_1, String16);
            DictionaryValue::booleanProperty(
                (*this).m_state,
                {
                    String16::ctor_i8_ptr(t_1.p(), samplingHeapProfilerEnabled.p() as *const i8);
                    t_1.live()
                },
                false,
            )
        } {
            HeapProfiler::StopSamplingHeapProfiler(profiler);
        }
        HeapProfiler::ClearObjectIds(profiler);
        {
            rt::temp!(t_2, String16);
            DictionaryValue::setBoolean(
                (*this).m_state,
                {
                    String16::ctor_i8_ptr(t_2.p(), heapProfilerEnabled.p() as *const i8);
                    t_2.live()
                },
                false,
            );
        }
        DispatchResponse::Success(ret);
    }

    pub unsafe fn takeHeapSnapshot(
        this: *mut Self,
        reportProgress: __Cr_optional_15d95<bool>,
        treatGlobalObjectsAsRoots: __Cr_optional_15d95<bool>,
        captureNumericValue: __Cr_optional_15d95<bool>,
        exposeInternals: __Cr_optional_15d95<bool>,
        mut callback: unique_ptr_TakeHeapSnapshotCallback,
    ) {
        let _callback = rt::guard(&raw mut callback);
        let mut protocolOptions = V8HeapProfilerAgentImpl_HeapSnapshotProtocolOptions::new(
            reportProgress,
            treatGlobalObjectsAsRoots,
            captureNumericValue,
            exposeInternals,
        );
        let mut task_runner = Platform::GetForegroundTaskRunner(GetCurrentPlatform(), (*this).m_isolate);
        let _task_runner = rt::guard(&raw mut task_runner);
        // Heap snapshots can be more accurate if we wait until the stack is empty and
        // run the garbage collector without conservative stack scanning, as done in
        // V8HeapProfilerAgentImpl::collectGarbage. However, heap snapshots can also
        // be requested while paused in the debugger, in which case the snapshot must
        // be taken immediately with conservative stack scanning enabled.
        if V8Debugger::isPaused(V8InspectorImpl::debugger(V8InspectorSessionImpl::inspector((*this).m_session)))
            || !{
                let this_1 = task_runner.op_arrow() as *const TaskRunner;
                ((**(this_1 as *const *const TaskRunner_vtable)).NonNestableTasksEnabled)(this_1)
            }
        {
            rt::local!(response, DispatchResponse);
            Self::takeHeapSnapshotNow(
                response,
                this,
                &raw const protocolOptions,
                embedder_stack_state::kMayContainHeapPointers,
            );
            let _response = rt::guard(response);
            if DispatchResponse::IsSuccess(response) {
                let this_2 = callback.op_arrow();
                TakeHeapSnapshotCallbackImpl::sendSuccess(this_2 as *mut TakeHeapSnapshotCallbackImpl);
            } else {
                let this_3 = callback.op_arrow();
                TakeHeapSnapshotCallbackImpl::sendFailure(this_3 as *mut TakeHeapSnapshotCallbackImpl, response);
            }
            return;
        }
        let mut task = make_unique_HeapSnapshotTask_e8db(
            this,
            (*this).m_asyncCallbacks,
            &raw mut protocolOptions,
            &raw mut callback,
        );
        let _task = rt::guard(&raw mut task);
        vector_HeapSnapshotTask_ptr::__Cr_push_back_T_780bf(
            &raw mut (*(*this).m_asyncCallbacks.op_arrow()).m_heapSnapshotTasks,
            task.get(),
        );
        TaskRunner::PostNonNestableTask(
            task_runner.op_arrow(),
            __Cr_unique_ptr_Task_abff1::__Cr_new_T_192_5224d::<V8HeapProfilerAgentImpl_HeapSnapshotTask>(&raw mut task),
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_11aa1.p() }),
        );
    }

    pub unsafe fn takeHeapSnapshotNow(
        ret: *mut DispatchResponse,
        this: *mut Self,
        protocolOptions: *const V8HeapProfilerAgentImpl_HeapSnapshotProtocolOptions,
        stackState: EmbedderStackState,
    ) {
        let profiler = Isolate::GetHeapProfiler((*this).m_isolate);
        let mut progress = unique_ptr_HeapSnapshotProgress::new_157();
        let _progress = rt::guard(&raw mut progress);
        if (*protocolOptions).m_reportProgress {
            unique_ptr_HeapSnapshotProgress::reset_HeapSnapshotProgress_ptr(
                &raw mut progress,
                rt::new_at(
                    rt::operator_new(size_of::<HeapSnapshotProgress>()) as *mut HeapSnapshotProgress,
                    HeapSnapshotProgress::new(&raw mut (*this).m_frontend),
                ),
            );
        }
        rt::local!(resolver, ContextNameResolver);
        ContextNameResolver::ctor(resolver, (*this).m_session);
        let _resolver = rt::guard(resolver);
        let mut options = HeapProfiler_HeapSnapshotOptions::new();
        options.context_name_resolver = resolver as *mut HeapProfiler_ContextNameResolver;
        options.control = progress.get() as *mut ActivityControl;
        // Not treating global objects as roots results into exposing
        // internals.
        options.snapshot_mode =
            if (*protocolOptions).m_exposeInternals || !(*protocolOptions).m_treatGlobalObjectsAsRoots {
                heap_profiler_heap_snapshot_mode::kExposeInternals
            } else {
                heap_profiler_heap_snapshot_mode::kRegular
            };
        options.numerics_mode = if (*protocolOptions).m_captureNumericValue {
            heap_profiler_numerics_mode::kExposeNumericValues
        } else {
            heap_profiler_numerics_mode::kHideNumericValues
        };
        options.stack_state = stackState;
        let snapshot = HeapProfiler::TakeHeapSnapshot(profiler, &raw const options);
        if snapshot.is_null() {
            {
                rt::temp!(t_2, basic_string<i8>);
                <basic_string<i8>>::ctor_0(
                    t_2.p(),
                    c"Failed to take heap snapshot".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                );
                DispatchResponse::ServerError(ret, t_2.live());
            }
            return;
        }
        let mut stream = HeapSnapshotOutputStream::new(&raw mut (*this).m_frontend);
        HeapSnapshot::Serialize(snapshot, &raw mut stream as *mut OutputStream, HeapSnapshot::kJSON);
        HeapSnapshot::Delete(snapshot as *mut HeapSnapshot);
        DispatchResponse::Success(ret);
    }

    pub unsafe fn getObjectByHeapObjectId(
        ret: *mut DispatchResponse,
        this: *mut Self,
        heapSnapshotObjectId: *const String16,
        objectGroup: *mut __Cr_optional_695cf<String16, __optional_move_base_String16_0>,
        result: *mut __Cr_unique_ptr_RemoteObject_46b3c,
    ) {
        let mut ok = false;
        let id = String16::toInteger(heapSnapshotObjectId, &raw mut ok);
        if !ok {
            {
                rt::temp!(t_1, basic_string<i8>);
                <basic_string<i8>>::ctor_0(
                    t_1.p(),
                    c"Invalid heap snapshot object id".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                );
                DispatchResponse::ServerError(ret, t_1.live());
            }
            return;
        }
        let _handles = rt::scoped(HandleScope::new((*this).m_isolate));
        let heapObject = objectByHeapObjectId((*this).m_isolate, id);
        if heapObject.base.base.IsEmpty() {
            {
                rt::temp!(t_2, basic_string<i8>);
                <basic_string<i8>>::ctor_0(t_2.p(), c"Object is not available".as_ptr(), rt::zeroed!(allocator<i8>));
                DispatchResponse::ServerError(ret, t_2.live());
            }
            return;
        }
        let this_3 = V8InspectorImpl::client(V8InspectorSessionImpl::inspector((*this).m_session));
        if !((**(this_3 as *const *const V8InspectorClient_vtable)).isInspectableHeapObject)(
            this_3,
            rt::same_bytes(heapObject),
        ) {
            {
                rt::temp!(t_4, basic_string<i8>);
                <basic_string<i8>>::ctor_0(t_4.p(), c"Object is not available".as_ptr(), rt::zeroed!(allocator<i8>));
                DispatchResponse::ServerError(ret, t_4.live());
            }
            return;
        }
        let mut creationContext = Local::<Context>::new();
        if !MaybeLocal::<Context>::v8_ToLocal_T_const_756_2b9e9(
            &Object::GetCreationContext_Isolate_ptr(
                Local::<Object>::op_arrow(&raw const heapObject),
                (*this).m_isolate,
            ),
            &raw mut creationContext,
        ) {
            {
                rt::temp!(t_5, basic_string<i8>);
                <basic_string<i8>>::ctor_0(t_5.p(), c"Object is not available".as_ptr(), rt::zeroed!(allocator<i8>));
                DispatchResponse::ServerError(ret, t_5.live());
            }
            return;
        }
        {
            rt::temp!(t_6, String16);
            rt::temp!(t_7, __Cr_unique_ptr_RemoteObject_46b3c);
            *t_7.p() = V8InspectorSessionImpl::wrapObject_String16_ref(
                (*this).m_session,
                creationContext,
                Local::<Value>::new_T_373::<Object>(heapObject),
                {
                    __Cr_optional_695cf::<String16, __optional_move_base_String16_0>::__Cr_value_or_i8_array_ref_i8_array_ref_const_557_8a477(t_6.p(), objectGroup, rt::EMPTY.as_ptr() as *const [i8; 1]);
                    t_6.live()
                },
                false,
            );
            __Cr_unique_ptr_RemoteObject_46b3c::op_assign_unique_ptr_RemoteObject_ref(result, t_7.live());
        }
        if !(*result).to_bool() {
            {
                rt::temp!(t_8, basic_string<i8>);
                <basic_string<i8>>::ctor_0(t_8.p(), c"Object is not available".as_ptr(), rt::zeroed!(allocator<i8>));
                DispatchResponse::ServerError(ret, t_8.live());
            }
            return;
        }
        DispatchResponse::Success(ret);
    }

    /// If any heap snapshot requests have been deferred, run them now. This is
    /// called by the debugger when pausing execution on this thread.
    pub unsafe fn takePendingHeapSnapshots(this: *mut Self) {
        // Each task will remove itself from m_heapSnapshotTasks.
        while !vector_HeapSnapshotTask_ptr::empty(&raw const (*(*this).m_asyncCallbacks.op_arrow()).m_heapSnapshotTasks)
        {
            V8HeapProfilerAgentImpl_HeapSnapshotTask::Run_EmbedderStackState(
                *vector_HeapSnapshotTask_ptr::front(
                    &raw mut (*(*this).m_asyncCallbacks.op_arrow()).m_heapSnapshotTasks,
                ),
                embedder_stack_state::kMayContainHeapPointers,
            );
        }
    }

    pub unsafe fn addInspectedHeapObject(
        ret: *mut DispatchResponse,
        this: *mut Self,
        inspectedHeapObjectId: *const String16,
    ) {
        let mut ok = false;
        let id = String16::toInteger(inspectedHeapObjectId, &raw mut ok);
        if !ok {
            {
                rt::temp!(t_1, basic_string<i8>);
                <basic_string<i8>>::ctor_0(
                    t_1.p(),
                    c"Invalid heap snapshot object id".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                );
                DispatchResponse::ServerError(ret, t_1.live());
            }
            return;
        }
        let _handles = rt::scoped(HandleScope::new((*this).m_isolate));
        let heapObject = objectByHeapObjectId((*this).m_isolate, id);
        if heapObject.base.base.IsEmpty() {
            {
                rt::temp!(t_2, basic_string<i8>);
                <basic_string<i8>>::ctor_0(t_2.p(), c"Object is not available".as_ptr(), rt::zeroed!(allocator<i8>));
                DispatchResponse::ServerError(ret, t_2.live());
            }
            return;
        }
        let this_3 = V8InspectorImpl::client(V8InspectorSessionImpl::inspector((*this).m_session));
        if !((**(this_3 as *const *const V8InspectorClient_vtable)).isInspectableHeapObject)(
            this_3,
            rt::same_bytes(heapObject),
        ) {
            {
                rt::temp!(t_4, basic_string<i8>);
                <basic_string<i8>>::ctor_0(t_4.p(), c"Object is not available".as_ptr(), rt::zeroed!(allocator<i8>));
                DispatchResponse::ServerError(ret, t_4.live());
            }
            return;
        }
        V8InspectorSessionImpl::addInspectedObject(
            (*this).m_session,
            __Cr_unique_ptr_Inspectable_231ba::__Cr_new_T_192_5224d::<InspectableHeapObject>(
                &mut rt::scoped(unique_ptr_InspectableHeapObject::new_165(rt::new_at(
                    rt::operator_new(size_of::<InspectableHeapObject>()) as *mut InspectableHeapObject,
                    InspectableHeapObject::new(id),
                )))
                .0,
            ),
        );
        DispatchResponse::Success(ret);
    }

    pub unsafe fn getHeapObjectId(
        ret: *mut DispatchResponse,
        this: *mut Self,
        objectId: *const String16,
        heapSnapshotObjectId: *mut String16,
    ) {
        let _handles = rt::scoped(HandleScope::new((*this).m_isolate));
        let mut value = Local::<Value>::new();
        let mut context = Local::<Context>::new();
        rt::local!(response, DispatchResponse);
        V8InspectorSessionImpl::unwrapObject(
            response,
            (*this).m_session,
            objectId,
            &raw mut value,
            &raw mut context,
            std::ptr::null_mut::<String16>(),
        );
        let _response = rt::guard(response);
        if !DispatchResponse::IsSuccess(response) {
            DispatchResponse::v8_crdtp_ctor_DispatchResponse_ref_c1dd8(ret, response);
            return;
        }
        if Value::IsUndefined(Local::<Value>::op_arrow(&raw const value)) {
            DispatchResponse::InternalError(ret);
            return;
        }
        let id = HeapProfiler::GetObjectId_Local_Value(Isolate::GetHeapProfiler((*this).m_isolate), value);
        {
            rt::temp!(t_1, String16);
            String16::fromInteger_usize(t_1.p(), id as usize);
            String16::v8_inspector_op_assign_String16_ref_3cee2(heapSnapshotObjectId, t_1.live());
        }
        DispatchResponse::Success(ret);
    }

    pub unsafe fn requestHeapStatsUpdate(this: *mut Self) {
        let mut stream = HeapStatsStream::new(&raw mut (*this).m_frontend);
        let lastSeenObjectId = HeapProfiler::GetHeapStats(
            Isolate::GetHeapProfiler((*this).m_isolate),
            &raw mut stream as *mut OutputStream,
            std::ptr::null_mut::<isize>(),
        );
        let this_1 = V8InspectorImpl::client(V8InspectorSessionImpl::inspector((*this).m_session));
        Frontend::lastSeenObjectId(
            &raw mut (*this).m_frontend,
            lastSeenObjectId as i32,
            ((**(this_1 as *const *const V8InspectorClient_vtable)).currentTimeMS)(this_1),
        );
    }

    pub unsafe fn onTimer(data: *mut rt::c_void) { Self::onTimerImpl(data as *mut Self); }
}

pub const kDefaultTimerDelay: TimeDelta = TimeDelta { delta_: 50000 };

pub static kDefaultTimerDelay_: rt::Const<TimeDelta> = rt::Const::new(kDefaultTimerDelay);

impl V8HeapProfilerAgentImpl {
    pub unsafe fn onTimerImpl(this: *mut Self) {
        let start = TimeTicks::Now();
        Self::requestHeapStatsUpdate(this);
        let elapsed = TimeTicks::Now().base.op_sub_TimeTicks(start);
        if (*this).m_hasTimer {
            // requestHeapStatsUpdate can take a long time on large heaps. To ensure
            // that there is still some time for the thread to make progress on running
            // JavaScript or doing other useful work, we'll adjust the timer delay here.
            let minAcceptableDelay = *max_TimeDelta(&elapsed.op_mul(2), kDefaultTimerDelay_.p());
            let idealDelay = *max_TimeDelta(&elapsed.op_mul(3), kDefaultTimerDelay_.p());
            let maxAcceptableDelay = *max_TimeDelta(&elapsed.op_mul(4), kDefaultTimerDelay_.p());
            if (*this).m_timerDelayInSeconds < TimeDelta::InSecondsF(&raw const minAcceptableDelay)
                || (*this).m_timerDelayInSeconds > TimeDelta::InSecondsF(&raw const maxAcceptableDelay)
            {
                // The existing timer's speed is not very close to ideal, so cancel it and
                // start a new timer.
                let this_1 = V8InspectorImpl::client(V8InspectorSessionImpl::inspector((*this).m_session));
                ((**(this_1 as *const *const V8InspectorClient_vtable)).cancelTimer)(this_1, this as *mut rt::c_void);
                (*this).m_timerDelayInSeconds = TimeDelta::InSecondsF(&raw const idealDelay);
                let this_2 = V8InspectorImpl::client(V8InspectorSessionImpl::inspector((*this).m_session));
                ((**(this_2 as *const *const V8InspectorClient_vtable)).startRepeatingTimer)(
                    this_2,
                    (*this).m_timerDelayInSeconds,
                    Some(Self::onTimer),
                    this as *mut rt::c_void,
                );
            }
        }
    }

    pub unsafe fn startTrackingHeapObjectsInternal(this: *mut Self, trackAllocations: bool) {
        HeapProfiler::StartTrackingHeapObjects(Isolate::GetHeapProfiler((*this).m_isolate), trackAllocations);
        if !(*this).m_hasTimer {
            (*this).m_hasTimer = true;
            (*this).m_timerDelayInSeconds = TimeDelta::InSecondsF(kDefaultTimerDelay_.p());
            let this_1 = V8InspectorImpl::client(V8InspectorSessionImpl::inspector((*this).m_session));
            ((**(this_1 as *const *const V8InspectorClient_vtable)).startRepeatingTimer)(
                this_1,
                (*this).m_timerDelayInSeconds,
                Some(Self::onTimer),
                this as *mut rt::c_void,
            );
        }
    }

    pub unsafe fn stopTrackingHeapObjectsInternal(this: *mut Self) {
        if (*this).m_hasTimer {
            let this_1 = V8InspectorImpl::client(V8InspectorSessionImpl::inspector((*this).m_session));
            ((**(this_1 as *const *const V8InspectorClient_vtable)).cancelTimer)(this_1, this as *mut rt::c_void);
            (*this).m_hasTimer = false;
        }
        HeapProfiler::StopTrackingHeapObjects(Isolate::GetHeapProfiler((*this).m_isolate));
        {
            rt::temp!(t_2, String16);
            DictionaryValue::setBoolean(
                (*this).m_state,
                {
                    String16::ctor_i8_ptr(t_2.p(), heapObjectsTrackingEnabled.p() as *const i8);
                    t_2.live()
                },
                false,
            );
        }
        {
            rt::temp!(t_3, String16);
            DictionaryValue::setBoolean(
                (*this).m_state,
                {
                    String16::ctor_i8_ptr(t_3.p(), allocationTrackingEnabled_.p() as *const i8);
                    t_3.live()
                },
                false,
            );
        }
    }

    pub unsafe fn startSampling(
        ret: *mut DispatchResponse,
        this: *mut Self,
        samplingInterval: __Cr_optional_15d95<f64>,
        stackDepth: __Cr_optional_15d95<f64>,
        includeObjectsCollectedByMajorGC: __Cr_optional_15d95<bool>,
        includeObjectsCollectedByMinorGC: __Cr_optional_15d95<bool>,
    ) {
        let profiler = Isolate::GetHeapProfiler((*this).m_isolate);
        let defaultSamplingInterval: u32 = 1 << 15;
        let samplingIntervalValue = __Cr_optional_15d95::<f64>::value_or_u32_ref_const(
            &raw const samplingInterval,
            &raw const defaultSamplingInterval,
        );
        if samplingIntervalValue < 1.0 {
            {
                rt::temp!(t_1, basic_string<i8>);
                <basic_string<i8>>::ctor_0(t_1.p(), c"Invalid sampling interval".as_ptr(), rt::zeroed!(allocator<i8>));
                DispatchResponse::ServerError(ret, t_1.live());
            }
            return;
        }
        {
            rt::temp!(t_2, String16);
            DictionaryValue::setDouble(
                (*this).m_state,
                {
                    String16::ctor_i8_ptr(t_2.p(), samplingHeapProfilerInterval.p() as *const i8);
                    t_2.live()
                },
                samplingIntervalValue,
            );
        }
        let defaultStackDepth: u32 = 128;
        let stackDepthValue =
            __Cr_optional_15d95::<f64>::value_or_u32_ref_const(&raw const stackDepth, &raw const defaultStackDepth);
        if stackDepthValue < 1.0 {
            {
                rt::temp!(t_3, basic_string<i8>);
                <basic_string<i8>>::ctor_0(t_3.p(), c"Invalid stack depth".as_ptr(), rt::zeroed!(allocator<i8>));
                DispatchResponse::ServerError(ret, t_3.live());
            }
            return;
        }
        {
            rt::temp!(t_4, String16);
            DictionaryValue::setDouble(
                (*this).m_state,
                {
                    String16::ctor_i8_ptr(t_4.p(), samplingHeapProfilerStackDepth.p() as *const i8);
                    t_4.live()
                },
                stackDepthValue,
            );
        }
        {
            rt::temp!(t_5, String16);
            DictionaryValue::setBoolean(
                (*this).m_state,
                {
                    String16::ctor_i8_ptr(t_5.p(), samplingHeapProfilerEnabled.p() as *const i8);
                    t_5.live()
                },
                true,
            );
        }
        let mut flags = HeapProfiler::kSamplingForceGC as i32;
        if __Cr_optional_15d95::<bool>::value_or_const(&raw const includeObjectsCollectedByMajorGC, &mut false) {
            flags |= HeapProfiler::kSamplingIncludeObjectsCollectedByMajorGC as i32;
        }
        if __Cr_optional_15d95::<bool>::value_or_const(&raw const includeObjectsCollectedByMinorGC, &mut false) {
            flags |= HeapProfiler::kSamplingIncludeObjectsCollectedByMinorGC as i32;
        }
        {
            rt::temp!(t_6, String16);
            DictionaryValue::setInteger(
                (*this).m_state,
                {
                    String16::ctor_i8_ptr(t_6.p(), samplingHeapProfilerFlags.p() as *const i8);
                    t_6.live()
                },
                flags,
            );
        }
        HeapProfiler::StartSamplingHeapProfiler(
            profiler,
            rt::f64_to_usize(samplingIntervalValue),
            rt::f64_to_i32(stackDepthValue),
            flags as HeapProfiler_SamplingFlags,
            None,
        );
        DispatchResponse::Success(ret);
    }
}

pub unsafe fn buildSampingHeapProfileNode(
    isolate: *mut Isolate,
    node: *const AllocationProfile_Node,
) -> unique_ptr_SamplingHeapProfileNode {
    let mut children = make_unique_T_712::<vector_002f>(vector_002f::new());
    let _children = rt::guard(&raw mut children);
    let mut begin_1 = __Cr_vector_Node_ptr_71f02::begin_const(&raw const (*node).children);
    let end_1 = __Cr_vector_Node_ptr_71f02::end_const(&raw const (*node).children);
    while !__Cr_op_eq_T_T_1f82b::<*mut AllocationProfile_Node>(begin_1, end_1) {
        let child = *begin_1.op_deref() as *const AllocationProfile_Node;
        vector_002f::__Cr_emplace_back_T_1091_e9251(
            children.op_arrow(),
            &mut rt::scoped(buildSampingHeapProfileNode(isolate, child)).0,
        );
        __wrap_iter::<*const *mut AllocationProfile_Node>::__Cr_op_inc_9f5ff(&raw mut begin_1);
    }
    let mut selfSize: usize = 0;
    for allocation in rt::each(
        __Cr_vector_Allocation_53012::begin_const(&raw const (*node).allocations).__i_,
        __Cr_vector_Allocation_53012::end_const(&raw const (*node).allocations).__i_,
    ) {
        selfSize = selfSize.wrapping_add((*allocation).size.wrapping_mul((*allocation).count as usize));
    }
    let mut callFrame: __Cr_unique_ptr_CallFrame_2b440 = {
        rt::temp!(t_4, CallFrame_CallFrameBuilder<0>);
        rt::temp!(t_1, String16);
        rt::temp!(t_2, String16);
        rt::temp!(t_3, String16);
        *t_4.p() = CallFrame::create();
        CallFrame_CallFrameBuilder::<62>::build(CallFrame_CallFrameBuilder::<30>::setColumnNumber(
            CallFrame_CallFrameBuilder::<14>::setLineNumber(
                CallFrame_CallFrameBuilder::<6>::setUrl(
                    CallFrame_CallFrameBuilder::<2>::setScriptId(
                        CallFrame_CallFrameBuilder::<0>::setFunctionName(t_4.live(), {
                            toProtocolString(t_1.p(), isolate, (*node).name);
                            t_1.live()
                        }),
                        {
                            String16::fromInteger(t_2.p(), (*node).script_id);
                            t_2.live()
                        },
                    ),
                    {
                        toProtocolString(t_3.p(), isolate, (*node).script_name);
                        t_3.live()
                    },
                ),
                (*node).line_number.wrapping_sub(1),
            ),
            (*node).column_number.wrapping_sub(1),
        ))
    };
    let _callFrame = rt::guard(&raw mut callFrame);
    let mut result = SamplingHeapProfileNode_SamplingHeapProfileNodeBuilder::<30>::build(
        SamplingHeapProfileNode_SamplingHeapProfileNodeBuilder::<22>::setId(
            SamplingHeapProfileNode_SamplingHeapProfileNodeBuilder::<6>::setChildren(
                SamplingHeapProfileNode_SamplingHeapProfileNodeBuilder::<2>::setSelfSize(
                    SamplingHeapProfileNode_SamplingHeapProfileNodeBuilder::<0>::setCallFrame(
                        &mut rt::scoped(SamplingHeapProfileNode::create()).0,
                        __Cr_unique_ptr_CallFrame_2b440::new(&raw mut callFrame),
                    ),
                    selfSize as f64,
                ),
                unique_ptr_13db::new(&raw mut children),
            ),
            (*node).node_id as i32,
        ),
    );
    let _result = rt::guard(&raw mut result);
    core::mem::forget(_result);
    result
}

impl V8HeapProfilerAgentImpl {
    pub unsafe fn stopSampling(
        ret: *mut DispatchResponse,
        this: *mut Self,
        profile: *mut unique_ptr_SamplingHeapProfile,
    ) {
        Self::getSamplingProfile(ret, this, profile);
        let _result = rt::guard(ret);
        if DispatchResponse::IsSuccess(ret) {
            HeapProfiler::StopSamplingHeapProfiler(Isolate::GetHeapProfiler((*this).m_isolate));
            {
                rt::temp!(t_1, String16);
                DictionaryValue::setBoolean(
                    (*this).m_state,
                    {
                        String16::ctor_i8_ptr(t_1.p(), samplingHeapProfilerEnabled.p() as *const i8);
                        t_1.live()
                    },
                    false,
                );
            }
        }
        core::mem::forget(_result);
    }

    pub unsafe fn getSamplingProfile(
        ret: *mut DispatchResponse,
        this: *mut Self,
        profile: *mut unique_ptr_SamplingHeapProfile,
    ) {
        let profiler = Isolate::GetHeapProfiler((*this).m_isolate);
        // Need a scope as v8::AllocationProfile contains Local handles.
        let _scope = rt::scoped(HandleScope::new((*this).m_isolate));
        let mut v8Profile = unique_ptr_AllocationProfile::new_165(HeapProfiler::GetAllocationProfile(profiler));
        let _v8Profile = rt::guard(&raw mut v8Profile);
        if !v8Profile.to_bool() {
            {
                rt::temp!(t_1, basic_string<i8>);
                <basic_string<i8>>::ctor_0(
                    t_1.p(),
                    c"V8 sampling heap profiler was not started.".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                );
                DispatchResponse::ServerError(ret, t_1.live());
            }
            return;
        }
        let this_2 = v8Profile.op_arrow();
        let root: *mut AllocationProfile_Node = AllocationProfile::GetRootNode(this_2 as *mut AllocationProfile);
        let mut samples = make_unique_T_712::<vector_c41a>(vector_c41a::new());
        let _samples = rt::guard(&raw mut samples);
        let this_3 = v8Profile.op_arrow();
        let range_1: *const vector_Sample = AllocationProfile::GetSamples(this_3 as *mut AllocationProfile);
        for sample in rt::each(vector_Sample::begin_const(range_1).__i_, vector_Sample::end_const(range_1).__i_) {
            vector_c41a::__Cr_emplace_back_T_1091_e9251(
                samples.op_arrow(),
                &mut rt::scoped(SamplingHeapProfileSample_SamplingHeapProfileSampleBuilder::<14>::build(
                    SamplingHeapProfileSample_SamplingHeapProfileSampleBuilder::<6>::setOrdinal(
                        SamplingHeapProfileSample_SamplingHeapProfileSampleBuilder::<2>::setNodeId(
                            SamplingHeapProfileSample_SamplingHeapProfileSampleBuilder::<0>::setSize(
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
        unique_ptr_SamplingHeapProfile::op_assign_unique_ptr_SamplingHeapProfile_ref(
            profile,
            &mut rt::scoped(SamplingHeapProfile_SamplingHeapProfileBuilder::<6>::build(
                SamplingHeapProfile_SamplingHeapProfileBuilder::<2>::setSamples(
                    SamplingHeapProfile_SamplingHeapProfileBuilder::<0>::setHead(
                        &mut rt::scoped(SamplingHeapProfile::create()).0,
                        buildSampingHeapProfileNode((*this).m_isolate, root),
                    ),
                    unique_ptr_c51f::new(&raw mut samples),
                ),
            ))
            .0,
        );
        DispatchResponse::Success(ret);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct V8HeapProfilerAgentImpl {
    pub base: Backend,
    pub m_session: *mut V8InspectorSessionImpl,
    pub m_isolate: *mut Isolate,
    pub m_frontend: Frontend,
    pub m_state: *mut DictionaryValue,
    pub m_hasTimer: bool,
    pub m_timerDelayInSeconds: f64,
    pub m_asyncCallbacks: shared_ptr<V8HeapProfilerAgentImpl_AsyncCallbacks>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct V8HeapProfilerAgentImpl_vtable {
    pub destroy: unsafe fn(*mut V8HeapProfilerAgentImpl),
    pub delete: unsafe fn(*mut V8HeapProfilerAgentImpl),
    pub addInspectedHeapObject: unsafe fn(*mut DispatchResponse, *mut V8HeapProfilerAgentImpl, *const String16),
    pub collectGarbage: unsafe fn(*mut V8HeapProfilerAgentImpl, usize),
    pub disable: unsafe fn(*mut DispatchResponse, *mut V8HeapProfilerAgentImpl),
    pub enable: unsafe fn(*mut DispatchResponse, *mut V8HeapProfilerAgentImpl),
    pub getHeapObjectId: unsafe fn(*mut DispatchResponse, *mut V8HeapProfilerAgentImpl, *const String16, *mut String16),
    pub getObjectByHeapObjectId: unsafe fn(
        *mut DispatchResponse,
        *mut V8HeapProfilerAgentImpl,
        *const String16,
        *mut __Cr_optional_695cf<String16, __optional_move_base_String16_0>,
        *mut __Cr_unique_ptr_RemoteObject_46b3c,
    ),
    pub getSamplingProfile:
        unsafe fn(*mut DispatchResponse, *mut V8HeapProfilerAgentImpl, *mut unique_ptr_SamplingHeapProfile),
    pub startSampling: unsafe fn(
        *mut DispatchResponse,
        *mut V8HeapProfilerAgentImpl,
        __Cr_optional_15d95<f64>,
        __Cr_optional_15d95<f64>,
        u16,
        u16,
    ),
    pub startTrackingHeapObjects: unsafe fn(*mut DispatchResponse, *mut V8HeapProfilerAgentImpl, u16),
    pub stopSampling:
        unsafe fn(*mut DispatchResponse, *mut V8HeapProfilerAgentImpl, *mut unique_ptr_SamplingHeapProfile),
    pub stopTrackingHeapObjects: unsafe fn(*mut DispatchResponse, *mut V8HeapProfilerAgentImpl, u16, u16, u16, u16),
    pub takeHeapSnapshot: unsafe fn(*mut V8HeapProfilerAgentImpl, u16, u16, u16, u16, usize),
}

pub static V8HeapProfilerAgentImpl_VTABLE: rt::Const<(rt::VTable<V8HeapProfilerAgentImpl_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: V8HeapProfilerAgentImpl_vtable {
            destroy: V8HeapProfilerAgentImpl::dtor,
            delete: |p0| unsafe {
                V8HeapProfilerAgentImpl::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            addInspectedHeapObject: V8HeapProfilerAgentImpl::addInspectedHeapObject,
            collectGarbage: |p0, p1| unsafe { V8HeapProfilerAgentImpl::collectGarbage(p0, rt::same_bytes(p1)) },
            disable: V8HeapProfilerAgentImpl::disable,
            enable: V8HeapProfilerAgentImpl::enable,
            getHeapObjectId: V8HeapProfilerAgentImpl::getHeapObjectId,
            getObjectByHeapObjectId: V8HeapProfilerAgentImpl::getObjectByHeapObjectId,
            getSamplingProfile: V8HeapProfilerAgentImpl::getSamplingProfile,
            startSampling: |p0, p1, p2, p3, p4, p5| unsafe {
                V8HeapProfilerAgentImpl::startSampling(p0, p1, p2, p3, rt::same_bytes(p4), rt::same_bytes(p5))
            },
            startTrackingHeapObjects: |p0, p1, p2| unsafe {
                V8HeapProfilerAgentImpl::startTrackingHeapObjects(p0, p1, rt::same_bytes(p2))
            },
            stopSampling: V8HeapProfilerAgentImpl::stopSampling,
            stopTrackingHeapObjects: |p0, p1, p2, p3, p4, p5| unsafe {
                V8HeapProfilerAgentImpl::stopTrackingHeapObjects(
                    p0,
                    p1,
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                    rt::same_bytes(p4),
                    rt::same_bytes(p5),
                )
            },
            takeHeapSnapshot: |p0, p1, p2, p3, p4, p5| unsafe {
                V8HeapProfilerAgentImpl::takeHeapSnapshot(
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
