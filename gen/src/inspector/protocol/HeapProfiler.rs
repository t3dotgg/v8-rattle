// Copyright 2016 The Chromium Authors
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From gen/src/inspector/protocol/HeapProfiler.cpp, gen/src/inspector/protocol/HeapProfiler.h

use std::ptr;
use crate::gen_::src::inspector::protocol::Runtime::{CallFrame, RemoteObject};
use crate::lib::initializer_list::initializer_list;
use crate::lib::memory::{UniquePtrI32VectorDefaultDelete, allocator, default_delete, unique_ptr};
use crate::lib::optional::{OptionalString16, optional_2};
use crate::lib::span::span;
use crate::lib::utility::pair;
use crate::lib::vector::{
    VectorSamplingHeapProfileNode, VectorSamplingHeapProfileSample, VectorU8PairMember, VectorU8PairU8, vector,
};
use crate::src::copies::lib::memory::{
    make_unique_domain_dispatcher_impl_3, make_unique_with_args_collect_garbage_callback_impl,
    make_unique_with_args_take_heap_snapshot_callback_impl,
};
use crate::src::inspector::string_16::String16;
use crate::src::inspector::string_util::ProtocolTypeTraitsString16;
use crate::src::inspector::v8_heap_profiler_agent_impl::V8HeapProfilerAgentImpl;
use crate::third_party::inspector_protocol::crdtp::cbor::encode_indefinite_length_map_start;
use crate::third_party::inspector_protocol::crdtp::dispatch::{
    DispatchResponse, Dispatchable, DomainDispatcher, DomainDispatcherCallback, DomainDispatcherCallbackVtable,
    UberDispatcher, WeakPtr, create_notification,
};
use crate::third_party::inspector_protocol::crdtp::find_by_first::find_by_first_with_default_value;
use crate::third_party::inspector_protocol::crdtp::frontend_channel::FrontendChannel;
use crate::third_party::inspector_protocol::crdtp::protocol_core::{
    AppendSerialized, ContainerSerializer, DeferredMessage, DeserializableProtocolObject, DeserializerDescriptor,
    DeserializerDescriptorField, DeserializerDescriptor_2, DeserializerState, New, ObjectSerializer, ProtocolObject,
    ProtocolTypeTraits, ProtocolTypeTraitsBool, ProtocolTypeTraitsF64, ProtocolTypeTraitsI32,
    ProtocolTypeTraitsOptional, ProtocolTypeTraitsUniquePtr, ProtocolTypeTraitsUniquePtrVectorUniquePtr,
    ProtocolTypeTraitsVector,
};
use crate::third_party::inspector_protocol::crdtp::serializable::Serializable;
use crate::third_party::inspector_protocol::crdtp::span::{make_span, span_from};
use rt::offset_of;
use rt::{Place as _, Ptr, Text as _};

// ------------- Forward and enum declarations.

// ------------- Type and builder declarations.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SamplingHeapProfileNode {
    pub base: ProtocolObject<SamplingHeapProfileNode>,
    pub m_call_frame: unique_ptr<CallFrame, default_delete<CallFrame>>,
    pub m_self_size: f64,
    pub m_id: i32,
    pub m_children: unique_ptr<VectorSamplingHeapProfileNode, default_delete<VectorSamplingHeapProfileNode>>,
}

rt::derives!(SamplingHeapProfileNode, base: ProtocolObject<SamplingHeapProfileNode>);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SamplingHeapProfileNodeBuilder<const STATE: i32> {
    pub m_result: unique_ptr<SamplingHeapProfileNode, default_delete<SamplingHeapProfileNode>>,
}

impl SamplingHeapProfileNodeBuilder<30> {
    #[inline]
    pub unsafe fn build(&self) -> unique_ptr<SamplingHeapProfileNode, default_delete<SamplingHeapProfileNode>> {
        unique_ptr::new_move(self.m_result.p())
    }
}

impl SamplingHeapProfileNodeBuilder<0> {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            m_result: unique_ptr::with_ptr(rt::new_at(
                rt::operator_new(size_of::<SamplingHeapProfileNode>()).cast::<SamplingHeapProfileNode>(),
                SamplingHeapProfileNode::new(),
            )),
        }
    }

    #[inline]
    pub unsafe fn destroy(&self) { self.m_result.destroy::<(), (), (), ()>(); }

    /// Defined below
    #[inline]
    pub unsafe fn set_call_frame(
        &self,
        mut value: unique_ptr<CallFrame, default_delete<CallFrame>>,
    ) -> Ptr<SamplingHeapProfileNodeBuilder<2>> {
        let _value = rt::guard(value.p());
        self.m_result.set_call_frame(unique_ptr::new_move(value.p()));
        self.cast_state::<2>()
    }
}

impl<const STATE: i32> SamplingHeapProfileNodeBuilder<STATE> {
    #[inline]
    pub unsafe fn cast_state<const N: i32>(&self) -> Ptr<SamplingHeapProfileNodeBuilder<N>> { self.p().cast() }
}

impl rt::Destroy for SamplingHeapProfileNodeBuilder<0> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SamplingHeapProfileNodeBuilder<0>) {
        SamplingHeapProfileNodeBuilder::<0>::destroy(&*this)
    }
}

impl SamplingHeapProfileNode {
    #[inline]
    pub unsafe fn create() -> SamplingHeapProfileNodeBuilder<0> { SamplingHeapProfileNodeBuilder::<0>::new() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SamplingHeapProfileNodeVtable {
    pub append_serialized: unsafe fn(*const SamplingHeapProfileNode, *mut vector<u8, allocator<u8>>),
    pub destroy: unsafe fn(*mut SamplingHeapProfileNode),
    pub delete: unsafe fn(*mut SamplingHeapProfileNode),
}

pub static SAMPLING_HEAP_PROFILE_NODE_VTABLE: rt::Const<(rt::VTable<SamplingHeapProfileNodeVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: SamplingHeapProfileNodeVtable {
            append_serialized: |p0, p1| unsafe { (*p0).append_serialized(Ptr::new(p1)) },
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SamplingHeapProfileSample {
    pub base: ProtocolObject<SamplingHeapProfileSample>,
    pub m_size: f64,
    pub m_node_id: i32,
    pub m_ordinal: f64,
}

rt::derives!(SamplingHeapProfileSample, base: ProtocolObject<SamplingHeapProfileSample>);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SamplingHeapProfileSampleBuilder<const STATE: i32> {
    pub m_result: unique_ptr<SamplingHeapProfileSample, default_delete<SamplingHeapProfileSample>>,
}

impl SamplingHeapProfileSampleBuilder<14> {
    #[inline]
    pub unsafe fn build(&self) -> unique_ptr<SamplingHeapProfileSample, default_delete<SamplingHeapProfileSample>> {
        unique_ptr::new_move(self.m_result.p())
    }
}

impl SamplingHeapProfileSampleBuilder<0> {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            m_result: unique_ptr::with_ptr(rt::new_at(
                rt::operator_new(size_of::<SamplingHeapProfileSample>()).cast::<SamplingHeapProfileSample>(),
                SamplingHeapProfileSample::new(),
            )),
        }
    }

    #[inline]
    pub unsafe fn destroy(&self) { self.m_result.destroy::<(), (), (), ()>(); }

    /// Defined below
    #[inline]
    pub unsafe fn set_size(&self, value: f64) -> Ptr<SamplingHeapProfileSampleBuilder<2>> {
        self.m_result.set_size(value);
        self.cast_state::<2>()
    }
}

impl<const STATE: i32> SamplingHeapProfileSampleBuilder<STATE> {
    #[inline]
    pub unsafe fn cast_state<const N: i32>(&self) -> Ptr<SamplingHeapProfileSampleBuilder<N>> { self.p().cast() }
}

impl rt::Destroy for SamplingHeapProfileSampleBuilder<0> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SamplingHeapProfileSampleBuilder<0>) {
        SamplingHeapProfileSampleBuilder::<0>::destroy(&*this)
    }
}

impl SamplingHeapProfileSample {
    #[inline]
    pub unsafe fn create() -> SamplingHeapProfileSampleBuilder<0> { SamplingHeapProfileSampleBuilder::<0>::new() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SamplingHeapProfileSampleVtable {
    pub append_serialized: unsafe fn(*const SamplingHeapProfileSample, *mut vector<u8, allocator<u8>>),
    pub destroy: unsafe fn(*mut SamplingHeapProfileSample),
    pub delete: unsafe fn(*mut SamplingHeapProfileSample),
}

pub static SAMPLING_HEAP_PROFILE_SAMPLE_VTABLE: rt::Const<(rt::VTable<SamplingHeapProfileSampleVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: SamplingHeapProfileSampleVtable {
            append_serialized: |p0, p1| unsafe { (*p0).append_serialized(Ptr::new(p1)) },
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SamplingHeapProfile {
    pub base: ProtocolObject<SamplingHeapProfile>,
    pub m_head: unique_ptr<SamplingHeapProfileNode, default_delete<SamplingHeapProfileNode>>,
    pub m_samples: unique_ptr<VectorSamplingHeapProfileSample, default_delete<VectorSamplingHeapProfileSample>>,
}

rt::derives!(SamplingHeapProfile, base: ProtocolObject<SamplingHeapProfile>);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SamplingHeapProfileBuilder<const STATE: i32> {
    pub m_result: unique_ptr<SamplingHeapProfile, default_delete<SamplingHeapProfile>>,
}

impl SamplingHeapProfileBuilder<6> {
    #[inline]
    pub unsafe fn build(&self) -> unique_ptr<SamplingHeapProfile, default_delete<SamplingHeapProfile>> {
        unique_ptr::new_move(self.m_result.p())
    }
}

impl SamplingHeapProfileBuilder<0> {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            m_result: unique_ptr::with_ptr(rt::new_at(
                rt::operator_new(size_of::<SamplingHeapProfile>()).cast::<SamplingHeapProfile>(),
                SamplingHeapProfile::new(),
            )),
        }
    }

    #[inline]
    pub unsafe fn destroy(&self) { self.m_result.destroy::<(), (), (), ()>(); }

    /// Defined below
    #[inline]
    pub unsafe fn set_head(
        &self,
        mut value: unique_ptr<SamplingHeapProfileNode, default_delete<SamplingHeapProfileNode>>,
    ) -> Ptr<SamplingHeapProfileBuilder<2>> {
        let _value = rt::guard(value.p());
        self.m_result.set_head(unique_ptr::new_move(value.p()));
        self.cast_state::<2>()
    }
}

impl<const STATE: i32> SamplingHeapProfileBuilder<STATE> {
    #[inline]
    pub unsafe fn cast_state<const N: i32>(&self) -> Ptr<SamplingHeapProfileBuilder<N>> { self.p().cast() }
}

impl rt::Destroy for SamplingHeapProfileBuilder<0> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SamplingHeapProfileBuilder<0>) { SamplingHeapProfileBuilder::<0>::destroy(&*this) }
}

impl SamplingHeapProfile {
    #[inline]
    pub unsafe fn create() -> SamplingHeapProfileBuilder<0> { SamplingHeapProfileBuilder::<0>::new() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SamplingHeapProfileVtable {
    pub append_serialized: unsafe fn(*const SamplingHeapProfile, *mut vector<u8, allocator<u8>>),
    pub destroy: unsafe fn(*mut SamplingHeapProfile),
    pub delete: unsafe fn(*mut SamplingHeapProfile),
}

pub static SAMPLING_HEAP_PROFILE_VTABLE: rt::Const<(rt::VTable<SamplingHeapProfileVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: SamplingHeapProfileVtable {
            append_serialized: |p0, p1| unsafe { (*p0).append_serialized(Ptr::new(p1)) },
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
        },
    },));

impl SamplingHeapProfileNode {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<SamplingHeapProfileNodeVtable>>()).delete)(self.p().raw()) }

    /// Defined below
    /// ------------- Type and builder method definitions.
    ///
    /// These methods separate from the type declaration because of
    /// https://github.com/llvm/llvm-project/issues/59966. The DevTools protocol has
    /// mutually recursive types, so we cannot simply reorder the types.
    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(SAMPLING_HEAP_PROFILE_NODE_VTABLE));
        self.m_children.destroy::<(), (), (), ()>();
        self.m_call_frame.destroy::<(), (), (), ()>();
        ProtocolObject::<Self>::destroy(self);
    }

    /// Defined below
    #[inline]
    pub unsafe fn set_call_frame(&self, mut value: unique_ptr<CallFrame, default_delete<CallFrame>>) {
        let _value = rt::guard(value.p());
        self.m_call_frame.assign_move::<(), (), ()>(value.p());
    }

    /// Defined below
    #[inline]
    pub unsafe fn set_self_size(&self, value: f64) { self.m().m_self_size = value; }

    /// Defined below
    #[inline]
    pub unsafe fn set_id(&self, value: i32) { self.m().m_id = value; }

    /// Defined below
    #[inline]
    pub unsafe fn set_children(
        &self,
        mut value: unique_ptr<VectorSamplingHeapProfileNode, default_delete<VectorSamplingHeapProfileNode>>,
    ) {
        let _value = rt::guard(value.p());
        self.m_children.assign_move::<(), (), ()>(value.p());
    }
}

impl SamplingHeapProfileNodeBuilder<2> {
    /// Defined below
    #[inline]
    pub unsafe fn set_self_size(&self, value: f64) -> Ptr<SamplingHeapProfileNodeBuilder<6>> {
        self.m_result.set_self_size(value);
        self.cast_state::<6>()
    }
}

impl SamplingHeapProfileNodeBuilder<22> {
    /// Defined below
    #[inline]
    pub unsafe fn set_id(&self, value: i32) -> Ptr<SamplingHeapProfileNodeBuilder<30>> {
        self.m_result.set_id(value);
        self.cast_state::<30>()
    }
}

impl SamplingHeapProfileNodeBuilder<6> {
    /// Defined below
    #[inline]
    pub unsafe fn set_children(
        &self,
        mut value: unique_ptr<VectorSamplingHeapProfileNode, default_delete<VectorSamplingHeapProfileNode>>,
    ) -> Ptr<SamplingHeapProfileNodeBuilder<22>> {
        let _value = rt::guard(value.p());
        self.m_result.set_children(unique_ptr::new_move(value.p()));
        self.cast_state::<22>()
    }
}

impl SamplingHeapProfileNode {
    /// Defined below
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self {
            base: ProtocolObject::<Self>::new(),
            m_call_frame: unique_ptr::new(),
            m_self_size: 0.0,
            m_id: 0,
            m_children: unique_ptr::new(),
        };
        this.vptr = Ptr::new(rt::table!(SAMPLING_HEAP_PROFILE_NODE_VTABLE));
        this.m_self_size = 0.0;
        this.m_id = 0;
        this
    }
}

rt::forward!(SamplingHeapProfileNode as New: new() -> Self = Self::new);

impl SamplingHeapProfileSample {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<SamplingHeapProfileSampleVtable>>()).delete)(self.p().raw()) }

    /// Defined below
    #[inline]
    pub unsafe fn destroy(&self) { ProtocolObject::<Self>::destroy(self); }

    /// Defined below
    #[inline]
    pub unsafe fn set_size(&self, value: f64) { self.m().m_size = value; }

    /// Defined below
    #[inline]
    pub unsafe fn set_node_id(&self, value: i32) { self.m().m_node_id = value; }

    /// Defined below
    #[inline]
    pub unsafe fn set_ordinal(&self, value: f64) { self.m().m_ordinal = value; }
}

impl SamplingHeapProfileSampleBuilder<2> {
    /// Defined below
    #[inline]
    pub unsafe fn set_node_id(&self, value: i32) -> Ptr<SamplingHeapProfileSampleBuilder<6>> {
        self.m_result.set_node_id(value);
        self.cast_state::<6>()
    }
}

impl SamplingHeapProfileSampleBuilder<6> {
    /// Defined below
    #[inline]
    pub unsafe fn set_ordinal(&self, value: f64) -> Ptr<SamplingHeapProfileSampleBuilder<14>> {
        self.m_result.set_ordinal(value);
        self.cast_state::<14>()
    }
}

impl SamplingHeapProfileSample {
    /// Defined below
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: ProtocolObject::<Self>::new(), m_size: 0.0, m_node_id: 0, m_ordinal: 0.0 };
        this.vptr = Ptr::new(rt::table!(SAMPLING_HEAP_PROFILE_SAMPLE_VTABLE));
        this.m_size = 0.0;
        this.m_node_id = 0;
        this.m_ordinal = 0.0;
        this
    }
}

rt::forward!(SamplingHeapProfileSample as New: new() -> Self = Self::new);

impl SamplingHeapProfile {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<SamplingHeapProfileVtable>>()).delete)(self.p().raw()) }

    /// Defined below
    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(SAMPLING_HEAP_PROFILE_VTABLE));
        self.m_samples.destroy::<(), (), (), ()>();
        self.m_head.destroy::<(), (), (), ()>();
        ProtocolObject::<Self>::destroy(self);
    }

    /// Defined below
    #[inline]
    pub unsafe fn set_head(
        &self,
        mut value: unique_ptr<SamplingHeapProfileNode, default_delete<SamplingHeapProfileNode>>,
    ) {
        let _value = rt::guard(value.p());
        self.m_head.assign_move::<(), (), ()>(value.p());
    }

    /// Defined below
    #[inline]
    pub unsafe fn set_samples(
        &self,
        mut value: unique_ptr<VectorSamplingHeapProfileSample, default_delete<VectorSamplingHeapProfileSample>>,
    ) {
        let _value = rt::guard(value.p());
        self.m_samples.assign_move::<(), (), ()>(value.p());
    }
}

impl SamplingHeapProfileBuilder<2> {
    /// Defined below
    #[inline]
    pub unsafe fn set_samples(
        &self,
        mut value: unique_ptr<VectorSamplingHeapProfileSample, default_delete<VectorSamplingHeapProfileSample>>,
    ) -> Ptr<SamplingHeapProfileBuilder<6>> {
        let _value = rt::guard(value.p());
        self.m_result.set_samples(unique_ptr::new_move(value.p()));
        self.cast_state::<6>()
    }
}

impl SamplingHeapProfile {
    /// Defined below
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this =
            Self { base: ProtocolObject::<Self>::new(), m_head: unique_ptr::new(), m_samples: unique_ptr::new() };
        this.vptr = Ptr::new(rt::table!(SAMPLING_HEAP_PROFILE_VTABLE));
        this
    }
}

// ------------- Backend interface.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Backend {
    pub vptr: Ptr<rt::Table>,
}

impl Backend {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: Ptr::new(rt::table!(BACKEND_VTABLE)) } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CollectGarbageCallback {
    pub vptr: Ptr<rt::Table>,
}

impl CollectGarbageCallback {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<CollectGarbageCallbackVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) {}
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CollectGarbageCallbackVtable {
    pub send_success: unsafe fn(*mut CollectGarbageCallback),
    pub send_failure: unsafe fn(*mut CollectGarbageCallback, *const DispatchResponse),
    pub fall_through: unsafe fn(*mut CollectGarbageCallback),
    pub destroy: unsafe fn(*mut CollectGarbageCallback),
    pub delete: unsafe fn(*mut CollectGarbageCallback),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TakeHeapSnapshotCallback {
    pub vptr: Ptr<rt::Table>,
}

impl TakeHeapSnapshotCallback {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<TakeHeapSnapshotCallbackVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) {}
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TakeHeapSnapshotCallbackVtable {
    pub send_success: unsafe fn(*mut TakeHeapSnapshotCallback),
    pub send_failure: unsafe fn(*mut TakeHeapSnapshotCallback, *const DispatchResponse),
    pub fall_through: unsafe fn(*mut TakeHeapSnapshotCallback),
    pub destroy: unsafe fn(*mut TakeHeapSnapshotCallback),
    pub delete: unsafe fn(*mut TakeHeapSnapshotCallback),
}

impl Backend {
    #[inline]
    pub unsafe fn destroy(&self) {}
}

impl CollectGarbageCallback {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: Ptr::new(rt::table!(COLLECT_GARBAGE_CALLBACK_VTABLE)) } }
}

pub static COLLECT_GARBAGE_CALLBACK_VTABLE: rt::Const<(rt::VTable<CollectGarbageCallbackVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: CollectGarbageCallbackVtable {
            send_success: |p0| rt::pure_virtual(),
            send_failure: |p0, p1| rt::pure_virtual(),
            fall_through: |p0| rt::pure_virtual(),
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
        },
    },));

impl TakeHeapSnapshotCallback {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: Ptr::new(rt::table!(TAKE_HEAP_SNAPSHOT_CALLBACK_VTABLE)) } }
}

pub static TAKE_HEAP_SNAPSHOT_CALLBACK_VTABLE: rt::Const<(rt::VTable<TakeHeapSnapshotCallbackVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: TakeHeapSnapshotCallbackVtable {
            send_success: |p0| rt::pure_virtual(),
            send_failure: |p0, p1| rt::pure_virtual(),
            fall_through: |p0| rt::pure_virtual(),
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BackendVtable {
    pub destroy: unsafe fn(*mut Backend),
    pub delete: unsafe fn(*mut Backend),
    pub add_inspected_heap_object: unsafe fn(*mut DispatchResponse, *mut Backend, *const String16),
    pub collect_garbage: unsafe fn(*mut Backend, usize),
    pub disable: unsafe fn(*mut DispatchResponse, *mut Backend),
    pub enable: unsafe fn(*mut DispatchResponse, *mut Backend),
    pub get_heap_object_id: unsafe fn(*mut DispatchResponse, *mut Backend, *const String16, *mut String16),
    pub get_object_by_heap_object_id: unsafe fn(
        *mut DispatchResponse,
        *mut Backend,
        *const String16,
        *mut OptionalString16,
        *mut unique_ptr<RemoteObject, default_delete<RemoteObject>>,
    ),
    pub get_sampling_profile: unsafe fn(
        *mut DispatchResponse,
        *mut Backend,
        *mut unique_ptr<SamplingHeapProfile, default_delete<SamplingHeapProfile>>,
    ),
    pub start_sampling: unsafe fn(*mut DispatchResponse, *mut Backend, optional_2<f64>, optional_2<f64>, u16, u16),
    pub start_tracking_heap_objects: unsafe fn(*mut DispatchResponse, *mut Backend, u16),
    pub stop_sampling: unsafe fn(
        *mut DispatchResponse,
        *mut Backend,
        *mut unique_ptr<SamplingHeapProfile, default_delete<SamplingHeapProfile>>,
    ),
    pub stop_tracking_heap_objects: unsafe fn(*mut DispatchResponse, *mut Backend, u16, u16, u16, u16),
    pub take_heap_snapshot: unsafe fn(*mut Backend, u16, u16, u16, u16, usize),
}

pub static BACKEND_VTABLE: rt::Const<(rt::VTable<BackendVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: BackendVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        add_inspected_heap_object: |p0, p1, p2| rt::pure_virtual(),
        collect_garbage: |p0, p1| rt::pure_virtual(),
        disable: |p0, p1| rt::pure_virtual(),
        enable: |p0, p1| rt::pure_virtual(),
        get_heap_object_id: |p0, p1, p2, p3| rt::pure_virtual(),
        get_object_by_heap_object_id: |p0, p1, p2, p3, p4| rt::pure_virtual(),
        get_sampling_profile: |p0, p1, p2| rt::pure_virtual(),
        start_sampling: |p0, p1, p2, p3, p4, p5| rt::pure_virtual(),
        start_tracking_heap_objects: |p0, p1, p2| rt::pure_virtual(),
        stop_sampling: |p0, p1, p2| rt::pure_virtual(),
        stop_tracking_heap_objects: |p0, p1, p2, p3, p4, p5| rt::pure_virtual(),
        take_heap_snapshot: |p0, p1, p2, p3, p4, p5| rt::pure_virtual(),
    },
},));

// ------------- Frontend interface.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Frontend {
    pub frontend_channel: Ptr<FrontendChannel>,
}

impl Frontend {
    #[inline]
    pub unsafe fn new(frontend_channel: Ptr<FrontendChannel>) -> Self { Self { frontend_channel } }
}

// ------------- Dispatcher.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Dispatcher {
    pub _empty: u8,
}

// ------------- Enum values from types.

pub static DOMAIN_NAME: rt::Const<[i8; 13]> = rt::Const::new(rt::chars(b"HeapProfiler"));

pub static COMMAND_PREFIX: rt::Const<[i8; 14]> = rt::Const::new(rt::chars(b"HeapProfiler."));

pub static METAINFO_VERSION: rt::Const<[i8; 4]> = rt::Const::new(rt::chars(b"1.3"));

impl SamplingHeapProfileNode {
    pub unsafe fn deserializer_descriptor() -> Ptr<DeserializerDescriptor> {
        if S_DESC_GUARD.begin() {
            S_DESC
                .start()
                .construct(DESERIALIZER_DESCRIPTOR_FIELDS.p().cast(), rt::len(DESERIALIZER_DESCRIPTOR_FIELDS.p()));
            S_DESC_GUARD.end();
        }
        S_DESC.p()
    }
}

rt::forward!(SamplingHeapProfileNode as DeserializerDescriptor_2: deserializer_descriptor() -> Ptr<DeserializerDescriptor> = Self::deserializer_descriptor);

pub static DESERIALIZER_DESCRIPTOR_FIELDS: rt::Const<[DeserializerDescriptorField; 4]> = rt::Const::new([
    DeserializerDescriptorField {
        name: span::<i8> { __data: Ptr::new(c"callFrame".as_ptr()), __size: 9 },
        is_optional: false,
        deserializer: Some(SamplingHeapProfileNodeDeserializerDescriptorClosure::__invoke_plain),
    },
    DeserializerDescriptorField {
        name: span::<i8> { __data: Ptr::new(c"children".as_ptr()), __size: 8 },
        is_optional: false,
        deserializer: Some(SamplingHeapProfileNodeDeserializerDescriptorClosure_2::__invoke_plain),
    },
    DeserializerDescriptorField {
        name: span::<i8> { __data: Ptr::new(c"id".as_ptr()), __size: 2 },
        is_optional: false,
        deserializer: Some(SamplingHeapProfileNodeDeserializerDescriptorClosure_3::__invoke_plain),
    },
    DeserializerDescriptorField {
        name: span::<i8> { __data: Ptr::new(c"selfSize".as_ptr()), __size: 8 },
        is_optional: false,
        deserializer: Some(SamplingHeapProfileNodeDeserializerDescriptorClosure_4::__invoke_plain),
    },
]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SamplingHeapProfileNodeDeserializerDescriptorClosure {
    pub _empty: u8,
}

impl SamplingHeapProfileNodeDeserializerDescriptorClosure {
    #[inline]
    pub unsafe fn __invoke(__state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        rt::zeroed!(Self).call(__state, __obj)
    }

    pub unsafe fn __invoke_plain(p0: *mut DeserializerState, p1: *mut rt::c_void) -> bool {
        Self::__invoke(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn call(&self, __state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        ProtocolTypeTraitsUniquePtr::<unique_ptr<CallFrame, default_delete<CallFrame>>>::deserialize(
            __state,
            __obj.cast::<SamplingHeapProfileNode>().m_call_frame.p(),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SamplingHeapProfileNodeDeserializerDescriptorClosure_2 {
    pub _empty: u8,
}

impl SamplingHeapProfileNodeDeserializerDescriptorClosure_2 {
    #[inline]
    pub unsafe fn __invoke(__state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        rt::zeroed!(Self).call(__state, __obj)
    }

    pub unsafe fn __invoke_plain(p0: *mut DeserializerState, p1: *mut rt::c_void) -> bool {
        Self::__invoke(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn call(&self, __state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        ProtocolTypeTraitsUniquePtrVectorUniquePtr::<
            unique_ptr<VectorSamplingHeapProfileNode, default_delete<VectorSamplingHeapProfileNode>>,
        >::deserialize(__state, __obj.cast::<SamplingHeapProfileNode>().m_children.p())
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SamplingHeapProfileNodeDeserializerDescriptorClosure_3 {
    pub _empty: u8,
}

impl SamplingHeapProfileNodeDeserializerDescriptorClosure_3 {
    #[inline]
    pub unsafe fn __invoke(__state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        rt::zeroed!(Self).call(__state, __obj)
    }

    pub unsafe fn __invoke_plain(p0: *mut DeserializerState, p1: *mut rt::c_void) -> bool {
        Self::__invoke(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn call(&self, __state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        ProtocolTypeTraitsI32::deserialize(__state, __obj.cast::<SamplingHeapProfileNode>().m_id.p())
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SamplingHeapProfileNodeDeserializerDescriptorClosure_4 {
    pub _empty: u8,
}

impl SamplingHeapProfileNodeDeserializerDescriptorClosure_4 {
    #[inline]
    pub unsafe fn __invoke(__state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        rt::zeroed!(Self).call(__state, __obj)
    }

    pub unsafe fn __invoke_plain(p0: *mut DeserializerState, p1: *mut rt::c_void) -> bool {
        Self::__invoke(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn call(&self, __state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        ProtocolTypeTraitsF64::deserialize(__state, __obj.cast::<SamplingHeapProfileNode>().m_self_size.p())
    }
}

pub static S_DESC: rt::Late<DeserializerDescriptor> = rt::Late::zeroed();

pub static S_DESC_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl SamplingHeapProfileNode {
    pub unsafe fn append_serialized(&self, bytes: Ptr<vector<u8, allocator<u8>>>) {
        rt::local!(serializer = ContainerSerializer::construct(bytes, encode_indefinite_length_map_start()));
        serializer.add_field_unique_ptr::<_, ProtocolTypeTraits<CallFrame>>(
            make_span::<10>(Ptr::new(rt::literal(b"callFrame\0"))),
            self.m_call_frame,
        );
        serializer.add_field_2::<_, ProtocolTypeTraitsF64>(
            make_span::<9>(Ptr::new(rt::literal(b"selfSize\0"))),
            self.m_self_size.p(),
        );
        serializer
            .add_field_2::<_, ProtocolTypeTraitsI32>(make_span::<3>(Ptr::new(rt::literal(b"id\0"))), self.m_id.p());
        serializer.add_field_unique_ptr::<_, ProtocolTypeTraitsVector<VectorSamplingHeapProfileNode>>(
            make_span::<9>(Ptr::new(rt::literal(b"children\0"))),
            self.m_children,
        );
        serializer.encode_stop();
    }
}

rt::forward!(SamplingHeapProfileNode as AppendSerialized: append_serialized(&self, bytes: Ptr<vector<u8, allocator<u8>>>) = Self::append_serialized);

impl SamplingHeapProfileSample {
    pub unsafe fn deserializer_descriptor() -> Ptr<DeserializerDescriptor> {
        if DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.begin() {
            DESERIALIZER_DESCRIPTOR_S_DESC.start().construct(
                SAMPLING_HEAP_PROFILE_SAMPLE_DESERIALIZER_DESCRIPTOR_FIELDS.p().cast(),
                rt::len(SAMPLING_HEAP_PROFILE_SAMPLE_DESERIALIZER_DESCRIPTOR_FIELDS.p()),
            );
            DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.end();
        }
        DESERIALIZER_DESCRIPTOR_S_DESC.p()
    }
}

rt::forward!(SamplingHeapProfileSample as DeserializerDescriptor_2: deserializer_descriptor() -> Ptr<DeserializerDescriptor> = Self::deserializer_descriptor);

pub static SAMPLING_HEAP_PROFILE_SAMPLE_DESERIALIZER_DESCRIPTOR_FIELDS: rt::Const<[DeserializerDescriptorField; 3]> =
    rt::Const::new([
        DeserializerDescriptorField {
            name: span::<i8> { __data: Ptr::new(c"nodeId".as_ptr()), __size: 6 },
            is_optional: false,
            deserializer: Some(SamplingHeapProfileSampleDeserializerDescriptorClosure::__invoke_plain),
        },
        DeserializerDescriptorField {
            name: span::<i8> { __data: Ptr::new(c"ordinal".as_ptr()), __size: 7 },
            is_optional: false,
            deserializer: Some(SamplingHeapProfileSampleDeserializerDescriptorClosure_2::__invoke_plain),
        },
        DeserializerDescriptorField {
            name: span::<i8> { __data: Ptr::new(c"size".as_ptr()), __size: 4 },
            is_optional: false,
            deserializer: Some(SamplingHeapProfileSampleDeserializerDescriptorClosure_3::__invoke_plain),
        },
    ]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SamplingHeapProfileSampleDeserializerDescriptorClosure {
    pub _empty: u8,
}

impl SamplingHeapProfileSampleDeserializerDescriptorClosure {
    #[inline]
    pub unsafe fn __invoke(__state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        rt::zeroed!(Self).call(__state, __obj)
    }

    pub unsafe fn __invoke_plain(p0: *mut DeserializerState, p1: *mut rt::c_void) -> bool {
        Self::__invoke(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn call(&self, __state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        ProtocolTypeTraitsI32::deserialize(__state, __obj.cast::<SamplingHeapProfileSample>().m_node_id.p())
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SamplingHeapProfileSampleDeserializerDescriptorClosure_2 {
    pub _empty: u8,
}

impl SamplingHeapProfileSampleDeserializerDescriptorClosure_2 {
    #[inline]
    pub unsafe fn __invoke(__state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        rt::zeroed!(Self).call(__state, __obj)
    }

    pub unsafe fn __invoke_plain(p0: *mut DeserializerState, p1: *mut rt::c_void) -> bool {
        Self::__invoke(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn call(&self, __state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        ProtocolTypeTraitsF64::deserialize(__state, __obj.cast::<SamplingHeapProfileSample>().m_ordinal.p())
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SamplingHeapProfileSampleDeserializerDescriptorClosure_3 {
    pub _empty: u8,
}

impl SamplingHeapProfileSampleDeserializerDescriptorClosure_3 {
    #[inline]
    pub unsafe fn __invoke(__state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        rt::zeroed!(Self).call(__state, __obj)
    }

    pub unsafe fn __invoke_plain(p0: *mut DeserializerState, p1: *mut rt::c_void) -> bool {
        Self::__invoke(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn call(&self, __state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        ProtocolTypeTraitsF64::deserialize(__state, __obj.cast::<SamplingHeapProfileSample>().m_size.p())
    }
}

pub static DESERIALIZER_DESCRIPTOR_S_DESC: rt::Late<DeserializerDescriptor> = rt::Late::zeroed();

pub static DESERIALIZER_DESCRIPTOR_S_DESC_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl SamplingHeapProfileSample {
    pub unsafe fn append_serialized(&self, bytes: Ptr<vector<u8, allocator<u8>>>) {
        rt::local!(serializer = ContainerSerializer::construct(bytes, encode_indefinite_length_map_start()));
        serializer
            .add_field_2::<_, ProtocolTypeTraitsF64>(make_span::<5>(Ptr::new(rt::literal(b"size\0"))), self.m_size.p());
        serializer.add_field_2::<_, ProtocolTypeTraitsI32>(
            make_span::<7>(Ptr::new(rt::literal(b"nodeId\0"))),
            self.m_node_id.p(),
        );
        serializer.add_field_2::<_, ProtocolTypeTraitsF64>(
            make_span::<8>(Ptr::new(rt::literal(b"ordinal\0"))),
            self.m_ordinal.p(),
        );
        serializer.encode_stop();
    }
}

rt::forward!(SamplingHeapProfileSample as AppendSerialized: append_serialized(&self, bytes: Ptr<vector<u8, allocator<u8>>>) = Self::append_serialized);

impl SamplingHeapProfile {
    pub unsafe fn deserializer_descriptor() -> Ptr<DeserializerDescriptor> {
        if SAMPLING_HEAP_PROFILE_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.begin() {
            SAMPLING_HEAP_PROFILE_DESERIALIZER_DESCRIPTOR_S_DESC.start().construct(
                SAMPLING_HEAP_PROFILE_DESERIALIZER_DESCRIPTOR_FIELDS.p().cast(),
                rt::len(SAMPLING_HEAP_PROFILE_DESERIALIZER_DESCRIPTOR_FIELDS.p()),
            );
            SAMPLING_HEAP_PROFILE_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.end();
        }
        SAMPLING_HEAP_PROFILE_DESERIALIZER_DESCRIPTOR_S_DESC.p()
    }
}

pub static SAMPLING_HEAP_PROFILE_DESERIALIZER_DESCRIPTOR_FIELDS: rt::Const<[DeserializerDescriptorField; 2]> =
    rt::Const::new([
        DeserializerDescriptorField {
            name: span::<i8> { __data: Ptr::new(c"head".as_ptr()), __size: 4 },
            is_optional: false,
            deserializer: Some(SamplingHeapProfileDeserializerDescriptorClosure::__invoke_plain),
        },
        DeserializerDescriptorField {
            name: span::<i8> { __data: Ptr::new(c"samples".as_ptr()), __size: 7 },
            is_optional: false,
            deserializer: Some(SamplingHeapProfileDeserializerDescriptorClosure_2::__invoke_plain),
        },
    ]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SamplingHeapProfileDeserializerDescriptorClosure {
    pub _empty: u8,
}

impl SamplingHeapProfileDeserializerDescriptorClosure {
    #[inline]
    pub unsafe fn __invoke(__state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        rt::zeroed!(Self).call(__state, __obj)
    }

    pub unsafe fn __invoke_plain(p0: *mut DeserializerState, p1: *mut rt::c_void) -> bool {
        Self::__invoke(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn call(&self, __state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        ProtocolTypeTraitsUniquePtr::<unique_ptr<SamplingHeapProfileNode, default_delete<SamplingHeapProfileNode>>>::deserialize(__state, __obj.cast::<SamplingHeapProfile>().m_head.p())
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SamplingHeapProfileDeserializerDescriptorClosure_2 {
    pub _empty: u8,
}

impl SamplingHeapProfileDeserializerDescriptorClosure_2 {
    #[inline]
    pub unsafe fn __invoke(__state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        rt::zeroed!(Self).call(__state, __obj)
    }

    pub unsafe fn __invoke_plain(p0: *mut DeserializerState, p1: *mut rt::c_void) -> bool {
        Self::__invoke(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn call(&self, __state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        ProtocolTypeTraitsUniquePtrVectorUniquePtr::<
            unique_ptr<VectorSamplingHeapProfileSample, default_delete<VectorSamplingHeapProfileSample>>,
        >::deserialize(__state, __obj.cast::<SamplingHeapProfile>().m_samples.p())
    }
}

pub static SAMPLING_HEAP_PROFILE_DESERIALIZER_DESCRIPTOR_S_DESC: rt::Late<DeserializerDescriptor> = rt::Late::zeroed();

pub static SAMPLING_HEAP_PROFILE_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl SamplingHeapProfile {
    pub unsafe fn append_serialized(&self, bytes: Ptr<vector<u8, allocator<u8>>>) {
        rt::local!(serializer = ContainerSerializer::construct(bytes, encode_indefinite_length_map_start()));
        serializer.add_field_unique_ptr::<_, ProtocolTypeTraits<SamplingHeapProfileNode>>(
            make_span::<5>(Ptr::new(rt::literal(b"head\0"))),
            self.m_head,
        );
        serializer.add_field_unique_ptr::<_, ProtocolTypeTraitsVector<VectorSamplingHeapProfileSample>>(
            make_span::<8>(Ptr::new(rt::literal(b"samples\0"))),
            self.m_samples,
        );
        serializer.encode_stop();
    }
}

rt::forward!(SamplingHeapProfile as AppendSerialized: append_serialized(&self, bytes: Ptr<vector<u8, allocator<u8>>>) = Self::append_serialized);

impl Frontend {
    // ------------- Enum values from params.

    // ------------- Frontend notifications.

    pub unsafe fn add_heap_snapshot_chunk(&self, chunk: Ptr<String16>) {
        if self.frontend_channel.is_null() {
            return;
        }
        rt::object!(serializer = ObjectSerializer::construct());
        serializer
            .add_field::<_, _, ProtocolTypeTraitsString16>(make_span::<6>(Ptr::new(rt::literal(b"chunk\0"))), chunk);
        self.frontend_channel.send_protocol_notification(create_notification(
            c"HeapProfiler.addHeapSnapshotChunk".p(),
            serializer.finish(),
        ));
    }

    pub unsafe fn heap_stats_update(&self, mut stats_update: UniquePtrI32VectorDefaultDelete) {
        let _stats_update = rt::guard(stats_update.p());
        if self.frontend_channel.is_null() {
            return;
        }
        rt::object!(serializer = ObjectSerializer::construct());
        serializer.add_field::<_, _, ProtocolTypeTraitsVector<vector<i32, allocator<i32>>>>(
            make_span::<12>(Ptr::new(rt::literal(b"statsUpdate\0"))),
            stats_update,
        );
        self.frontend_channel
            .send_protocol_notification(create_notification(c"HeapProfiler.heapStatsUpdate".p(), serializer.finish()));
    }

    pub unsafe fn last_seen_object_id(&self, last_seen_object_id: i32, timestamp: f64) {
        if self.frontend_channel.is_null() {
            return;
        }
        rt::object!(serializer = ObjectSerializer::construct());
        serializer.add_field_2::<_, ProtocolTypeTraitsI32>(
            make_span::<17>(Ptr::new(rt::literal(b"lastSeenObjectId\0"))),
            last_seen_object_id.p(),
        );
        serializer.add_field_2::<_, ProtocolTypeTraitsF64>(
            make_span::<10>(Ptr::new(rt::literal(b"timestamp\0"))),
            timestamp.p(),
        );
        self.frontend_channel
            .send_protocol_notification(create_notification(c"HeapProfiler.lastSeenObjectId".p(), serializer.finish()));
    }

    pub unsafe fn report_heap_snapshot_progress(&self, done: i32, total: i32, finished: optional_2<bool>) {
        if self.frontend_channel.is_null() {
            return;
        }
        rt::object!(serializer = ObjectSerializer::construct());
        serializer.add_field_2::<_, ProtocolTypeTraitsI32>(make_span::<5>(Ptr::new(rt::literal(b"done\0"))), done.p());
        serializer
            .add_field_2::<_, ProtocolTypeTraitsI32>(make_span::<6>(Ptr::new(rt::literal(b"total\0"))), total.p());
        serializer.add_field_optional::<_, ProtocolTypeTraitsBool>(
            make_span::<9>(Ptr::new(rt::literal(b"finished\0"))),
            finished.p(),
        );
        self.frontend_channel.send_protocol_notification(create_notification(
            c"HeapProfiler.reportHeapSnapshotProgress".p(),
            serializer.finish(),
        ));
    }

    pub unsafe fn reset_profiles(&self) {
        if self.frontend_channel.is_null() {
            return;
        }
        self.frontend_channel.send_protocol_notification(create_notification(
            c"HeapProfiler.resetProfiles".p(),
            unique_ptr::from_ptrrtcvoid(Ptr::null()),
        ));
    }

    pub unsafe fn flush(&self) { self.frontend_channel.flush_protocol_notifications(); }

    pub unsafe fn send_raw_notification(
        &self,
        mut notification: unique_ptr<Serializable, default_delete<Serializable>>,
    ) {
        let _notification = rt::guard(notification.p());
        self.frontend_channel.send_protocol_notification(unique_ptr::new_move(notification.p()));
    }
}

// --------------------- Dispatcher.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DomainDispatcherImpl {
    pub base: DomainDispatcher,
    pub m_backend: Ptr<Backend>,
}

rt::derives!(DomainDispatcherImpl, base: DomainDispatcher);

impl DomainDispatcherImpl {
    #[inline]
    pub unsafe fn construct(&self, frontend_channel: Ptr<FrontendChannel>, backend: Ptr<Backend>) {
        DomainDispatcher::construct(self, frontend_channel);
        self.m().vptr = Ptr::new(rt::table!(DOMAIN_DISPATCHER_IMPL_VTABLE));
        self.m().m_backend = backend;
    }

    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<DomainDispatcherImplVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) { DomainDispatcher::destroy(self); }

    pub unsafe fn add_inspected_heap_object_plain(p0: *mut Self, p1: *mut Dispatchable) {
        (*p0).add_inspected_heap_object(Ptr::new(p1))
    }

    pub unsafe fn collect_garbage_plain(p0: *mut Self, p1: *mut Dispatchable) { (*p0).collect_garbage(Ptr::new(p1)) }

    pub unsafe fn disable_plain(p0: *mut Self, p1: *mut Dispatchable) { (*p0).disable(Ptr::new(p1)) }

    pub unsafe fn enable_plain(p0: *mut Self, p1: *mut Dispatchable) { (*p0).enable(Ptr::new(p1)) }

    pub unsafe fn get_heap_object_id_plain(p0: *mut Self, p1: *mut Dispatchable) {
        (*p0).get_heap_object_id(Ptr::new(p1))
    }

    pub unsafe fn get_object_by_heap_object_id_plain(p0: *mut Self, p1: *mut Dispatchable) {
        (*p0).get_object_by_heap_object_id(Ptr::new(p1))
    }

    pub unsafe fn get_sampling_profile_plain(p0: *mut Self, p1: *mut Dispatchable) {
        (*p0).get_sampling_profile(Ptr::new(p1))
    }

    pub unsafe fn start_sampling_plain(p0: *mut Self, p1: *mut Dispatchable) { (*p0).start_sampling(Ptr::new(p1)) }

    pub unsafe fn start_tracking_heap_objects_plain(p0: *mut Self, p1: *mut Dispatchable) {
        (*p0).start_tracking_heap_objects(Ptr::new(p1))
    }

    pub unsafe fn stop_sampling_plain(p0: *mut Self, p1: *mut Dispatchable) { (*p0).stop_sampling(Ptr::new(p1)) }

    pub unsafe fn stop_tracking_heap_objects_plain(p0: *mut Self, p1: *mut Dispatchable) {
        (*p0).stop_tracking_heap_objects(Ptr::new(p1))
    }

    pub unsafe fn take_heap_snapshot_plain(p0: *mut Self, p1: *mut Dispatchable) {
        (*p0).take_heap_snapshot(Ptr::new(p1))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DomainDispatcherImplVtable {
    pub destroy: unsafe fn(*mut DomainDispatcherImpl),
    pub delete: unsafe fn(*mut DomainDispatcherImpl),
    pub dispatch: unsafe fn(*mut DomainDispatcherImpl, span<u8>, *mut Dispatchable) -> bool,
}

pub static DOMAIN_DISPATCHER_IMPL_VTABLE: rt::Const<(rt::VTable<DomainDispatcherImplVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: DomainDispatcherImplVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            dispatch: |p0, p1, p2| unsafe { (*p0).dispatch(p1, Ptr::new(p2)) },
        },
    },));

/// This helper method with a static map of command methods (instance methods
/// of DomainDispatcherImpl declared just above) by their name is used immediately below,
/// in the DomainDispatcherImpl::dispatch method.
pub unsafe fn command_by_name(command_name: span<u8>) -> rt::MemberFn {
    if COMMAND_BY_NAME_COMMANDS_GUARD.begin() {
        let commands = rt::new_at(
            rt::operator_new(size_of::<VectorU8PairMember>()).cast::<VectorU8PairMember>(),
            VectorU8PairMember::from_initializer_list_initializer_list(initializer_list::of(&[
                pair::<span<u8>, rt::MemberFn>::with_u1_2(
                    span_from(c"addInspectedHeapObject".p()),
                    Ptr::to(&mut rt::MemberFn::new(
                        DomainDispatcherImpl::add_inspected_heap_object_plain
                            as unsafe fn(*mut DomainDispatcherImpl, *mut Dispatchable),
                    )),
                ),
                pair::<span<u8>, rt::MemberFn>::with_u1_2(
                    span_from(c"collectGarbage".p()),
                    Ptr::to(&mut rt::MemberFn::new(
                        DomainDispatcherImpl::collect_garbage_plain
                            as unsafe fn(*mut DomainDispatcherImpl, *mut Dispatchable),
                    )),
                ),
                pair::<span<u8>, rt::MemberFn>::with_u1_2(
                    span_from(c"disable".p()),
                    Ptr::to(&mut rt::MemberFn::new(
                        DomainDispatcherImpl::disable_plain as unsafe fn(*mut DomainDispatcherImpl, *mut Dispatchable),
                    )),
                ),
                pair::<span<u8>, rt::MemberFn>::with_u1_2(
                    span_from(c"enable".p()),
                    Ptr::to(&mut rt::MemberFn::new(
                        DomainDispatcherImpl::enable_plain as unsafe fn(*mut DomainDispatcherImpl, *mut Dispatchable),
                    )),
                ),
                pair::<span<u8>, rt::MemberFn>::with_u1_2(
                    span_from(c"getHeapObjectId".p()),
                    Ptr::to(&mut rt::MemberFn::new(
                        DomainDispatcherImpl::get_heap_object_id_plain
                            as unsafe fn(*mut DomainDispatcherImpl, *mut Dispatchable),
                    )),
                ),
                pair::<span<u8>, rt::MemberFn>::with_u1_2(
                    span_from(c"getObjectByHeapObjectId".p()),
                    Ptr::to(&mut rt::MemberFn::new(
                        DomainDispatcherImpl::get_object_by_heap_object_id_plain
                            as unsafe fn(*mut DomainDispatcherImpl, *mut Dispatchable),
                    )),
                ),
                pair::<span<u8>, rt::MemberFn>::with_u1_2(
                    span_from(c"getSamplingProfile".p()),
                    Ptr::to(&mut rt::MemberFn::new(
                        DomainDispatcherImpl::get_sampling_profile_plain
                            as unsafe fn(*mut DomainDispatcherImpl, *mut Dispatchable),
                    )),
                ),
                pair::<span<u8>, rt::MemberFn>::with_u1_2(
                    span_from(c"startSampling".p()),
                    Ptr::to(&mut rt::MemberFn::new(
                        DomainDispatcherImpl::start_sampling_plain
                            as unsafe fn(*mut DomainDispatcherImpl, *mut Dispatchable),
                    )),
                ),
                pair::<span<u8>, rt::MemberFn>::with_u1_2(
                    span_from(c"startTrackingHeapObjects".p()),
                    Ptr::to(&mut rt::MemberFn::new(
                        DomainDispatcherImpl::start_tracking_heap_objects_plain
                            as unsafe fn(*mut DomainDispatcherImpl, *mut Dispatchable),
                    )),
                ),
                pair::<span<u8>, rt::MemberFn>::with_u1_2(
                    span_from(c"stopSampling".p()),
                    Ptr::to(&mut rt::MemberFn::new(
                        DomainDispatcherImpl::stop_sampling_plain
                            as unsafe fn(*mut DomainDispatcherImpl, *mut Dispatchable),
                    )),
                ),
                pair::<span<u8>, rt::MemberFn>::with_u1_2(
                    span_from(c"stopTrackingHeapObjects".p()),
                    Ptr::to(&mut rt::MemberFn::new(
                        DomainDispatcherImpl::stop_tracking_heap_objects_plain
                            as unsafe fn(*mut DomainDispatcherImpl, *mut Dispatchable),
                    )),
                ),
                pair::<span<u8>, rt::MemberFn>::with_u1_2(
                    span_from(c"takeHeapSnapshot".p()),
                    Ptr::to(&mut rt::MemberFn::new(
                        DomainDispatcherImpl::take_heap_snapshot_plain
                            as unsafe fn(*mut DomainDispatcherImpl, *mut Dispatchable),
                    )),
                ),
            ])),
        );
        *COMMAND_BY_NAME_COMMANDS.p().m() = commands;
        COMMAND_BY_NAME_COMMANDS_GUARD.end();
    }
    find_by_first_with_default_value::<rt::MemberFn>(
        *COMMAND_BY_NAME_COMMANDS.p(),
        command_name,
        rt::zeroed!(rt::MemberFn),
    )
}

pub static COMMAND_BY_NAME_COMMANDS: rt::Global<Ptr<VectorU8PairMember>> = rt::Global::zeroed();

pub static COMMAND_BY_NAME_COMMANDS_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl DomainDispatcherImpl {
    pub unsafe fn dispatch(&self, command_name: span<u8>, dispatchable: Ptr<Dispatchable>) -> bool {
        let handler = command_by_name(command_name);
        if handler.is_none() {
            return false;
        }
        handler.get::<unsafe fn(*mut Self, *mut Dispatchable), _>(self.p())(
            handler.adjust(self.p()).raw(),
            dispatchable.raw(),
        );
        true
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AddInspectedHeapObjectParams {
    pub heap_object_id: String16,
}

impl AddInspectedHeapObjectParams {
    #[inline]
    pub unsafe fn new() -> Self { Self { heap_object_id: String16::new() } }

    #[inline]
    pub unsafe fn destroy(&self) { self.heap_object_id.destroy(); }
}

impl rt::Destroy for AddInspectedHeapObjectParams {
    #[inline(always)]
    unsafe fn destroy(this: *mut AddInspectedHeapObjectParams) { AddInspectedHeapObjectParams::destroy(&*this) }
}

impl AddInspectedHeapObjectParams {
    pub unsafe fn deserializer_descriptor() -> Ptr<DeserializerDescriptor> {
        if ADD_INSPECTED_HEAP_OBJECT_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.begin() {
            ADD_INSPECTED_HEAP_OBJECT_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC.start().construct(
                ADD_INSPECTED_HEAP_OBJECT_PARAMS_DESERIALIZER_DESCRIPTOR_FIELDS.p().cast(),
                rt::len(ADD_INSPECTED_HEAP_OBJECT_PARAMS_DESERIALIZER_DESCRIPTOR_FIELDS.p()),
            );
            ADD_INSPECTED_HEAP_OBJECT_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.end();
        }
        ADD_INSPECTED_HEAP_OBJECT_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC.p()
    }
}

rt::forward!(AddInspectedHeapObjectParams as DeserializerDescriptor_2: deserializer_descriptor() -> Ptr<DeserializerDescriptor> = Self::deserializer_descriptor);

pub static ADD_INSPECTED_HEAP_OBJECT_PARAMS_DESERIALIZER_DESCRIPTOR_FIELDS: rt::Const<
    [DeserializerDescriptorField; 1],
> = rt::Const::new([DeserializerDescriptorField {
    name: span::<i8> { __data: Ptr::new(c"heapObjectId".as_ptr()), __size: 12 },
    is_optional: false,
    deserializer: Some(AddInspectedHeapObjectParamsDeserializerDescriptorClosure::__invoke_plain),
}]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AddInspectedHeapObjectParamsDeserializerDescriptorClosure {
    pub _empty: u8,
}

impl AddInspectedHeapObjectParamsDeserializerDescriptorClosure {
    #[inline]
    pub unsafe fn __invoke(__state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        rt::zeroed!(Self).call(__state, __obj)
    }

    pub unsafe fn __invoke_plain(p0: *mut DeserializerState, p1: *mut rt::c_void) -> bool {
        Self::__invoke(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn call(&self, __state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        ProtocolTypeTraitsString16::deserialize(
            __state,
            __obj.cast::<AddInspectedHeapObjectParams>().heap_object_id.p(),
        )
    }
}

pub static ADD_INSPECTED_HEAP_OBJECT_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC: rt::Late<DeserializerDescriptor> =
    rt::Late::zeroed();

pub static ADD_INSPECTED_HEAP_OBJECT_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD: rt::StaticGuard =
    rt::StaticGuard::new();

impl DomainDispatcherImpl {
    pub unsafe fn add_inspected_heap_object(&self, dispatchable: Ptr<Dispatchable>) {
        // Prepare input parameters.
        rt::local!(deserializer, DeserializerState);
        rt::scoped(DeferredMessage::from_span(dispatchable.params())).0.make_deserializer(deserializer);
        let _deserializer = rt::guard(deserializer);
        rt::scoped!(AddInspectedHeapObjectParams, params = AddInspectedHeapObjectParams::new());
        if !DeserializableProtocolObject::deserialize_with_value(deserializer, params.p()) {
            self.report_invalid_params(dispatchable, deserializer);
            return;
        }
        rt::scoped!(unique_ptr<WeakPtr, default_delete<WeakPtr>>, weak = self.weak_ptr());
        rt::local!(response, DispatchResponse);
        self.m_backend.cast::<V8HeapProfilerAgentImpl>().add_inspected_heap_object(response, params.heap_object_id.p());
        let _response = rt::guard(response);
        if response.is_fall_through() {
            dispatchable.dispatch_fall_through(response.message());
            return;
        }
        if !weak.arrow().get().is_null() {
            weak.arrow().get().send_response(
                dispatchable.call_id(),
                response,
                unique_ptr::from_ptrrtcvoid(Ptr::null()),
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CollectGarbageCallbackImpl {
    pub base_collect_garbage_callback: CollectGarbageCallback,
    pub base_callback: DomainDispatcherCallback,
}

rt::derives!(CollectGarbageCallbackImpl, base_collect_garbage_callback: CollectGarbageCallback);

impl CollectGarbageCallbackImpl {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<CollectGarbageCallbackImplVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) {
        rt::base_after!(self.p(), CollectGarbageCallback, DomainDispatcherCallback).destroy();
        CollectGarbageCallback::destroy(self);
    }

    #[inline]
    pub unsafe fn construct(
        &self,
        mut backend_impl: unique_ptr<WeakPtr, default_delete<WeakPtr>>,
        dispatchable: Ptr<Dispatchable>,
    ) {
        let _backend_impl = rt::guard(backend_impl.p());
        *self.p().cast::<CollectGarbageCallback>().m() = CollectGarbageCallback::new();
        rt::base_after!(self.p(), CollectGarbageCallback, DomainDispatcherCallback)
            .construct(unique_ptr::new_move(backend_impl.p()), dispatchable);
        self.m().vptr = Ptr::new(rt::table!(COLLECT_GARBAGE_CALLBACK_IMPL_VTABLE));
        self.m().base_callback.vptr = Ptr::new(rt::table!(COLLECT_GARBAGE_CALLBACK_IMPL_VTABLE, 1));
    }

    #[inline]
    pub unsafe fn send_success(&self) {
        rt::object!(serializer = ObjectSerializer::construct());
        rt::temp!(t, DispatchResponse);
        rt::base_after!(self.p(), CollectGarbageCallback, DomainDispatcherCallback).send_if_active(
            serializer.finish(),
            {
                DispatchResponse::success(t.p());
                t.live()
            },
        );
    }

    #[inline]
    pub unsafe fn fall_through(&self) {
        rt::base_after!(self.p(), CollectGarbageCallback, DomainDispatcherCallback).fall_through_if_active();
    }

    #[inline]
    pub unsafe fn send_failure(&self, response: Ptr<DispatchResponse>) {
        rt::dcheck!(response.is_error());
        rt::base_after!(self.p(), CollectGarbageCallback, DomainDispatcherCallback)
            .send_if_active(unique_ptr::from_ptrrtcvoid(Ptr::null()), response);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CollectGarbageCallbackImplVtable {
    pub send_success: unsafe fn(*mut CollectGarbageCallbackImpl),
    pub send_failure: unsafe fn(*mut CollectGarbageCallbackImpl, *const DispatchResponse),
    pub fall_through: unsafe fn(*mut CollectGarbageCallbackImpl),
    pub destroy: unsafe fn(*mut CollectGarbageCallbackImpl),
    pub delete: unsafe fn(*mut CollectGarbageCallbackImpl),
}

pub static COLLECT_GARBAGE_CALLBACK_IMPL_VTABLE: rt::Const<(
    rt::VTable<CollectGarbageCallbackImplVtable>,
    rt::VTable<DomainDispatcherCallbackVtable>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: CollectGarbageCallbackImplVtable {
            send_success: |p0| unsafe { (*p0).send_success() },
            send_failure: |p0, p1| unsafe { (*p0).send_failure(Ptr::new(p1)) },
            fall_through: |p0| unsafe { (*p0).fall_through() },
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(CollectGarbageCallbackImpl, base_callback) as isize),
        type_info: ptr::null(),
        slots: DomainDispatcherCallbackVtable {
            destroy: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(CollectGarbageCallbackImpl, base_callback))
                    .cast::<CollectGarbageCallbackImpl>()
                    .destroy()
            },
            delete: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(CollectGarbageCallbackImpl, base_callback))
                    .cast::<CollectGarbageCallbackImpl>()
                    .destroy();
                rt::operator_delete(
                    Ptr::new(p0 as *mut u8)
                        .sub(offset_of!(CollectGarbageCallbackImpl, base_callback))
                        .cast::<rt::c_void>(),
                );
            },
        },
    },
));

impl DomainDispatcherImpl {
    pub unsafe fn collect_garbage(&self, dispatchable: Ptr<Dispatchable>) {
        // Prepare input parameters.

        self.m_backend.cast::<V8HeapProfilerAgentImpl>().collect_garbage(unique_ptr::<
            CollectGarbageCallback,
            default_delete<CollectGarbageCallback>,
        >::from_unique_ptr(Ptr::to(
            &mut rt::scoped(make_unique_with_args_collect_garbage_callback_impl(
                Ptr::to(&mut rt::scoped(self.weak_ptr()).0),
                dispatchable,
            ))
            .0,
        )));
    }

    pub unsafe fn disable(&self, dispatchable: Ptr<Dispatchable>) {
        // Prepare input parameters.

        rt::scoped!(unique_ptr<WeakPtr, default_delete<WeakPtr>>, weak = self.weak_ptr());
        rt::local!(response, DispatchResponse);
        self.m_backend.cast::<V8HeapProfilerAgentImpl>().disable(response);
        let _response = rt::guard(response);
        if response.is_fall_through() {
            dispatchable.dispatch_fall_through(response.message());
            return;
        }
        if !weak.arrow().get().is_null() {
            weak.arrow().get().send_response(
                dispatchable.call_id(),
                response,
                unique_ptr::from_ptrrtcvoid(Ptr::null()),
            );
        }
    }

    pub unsafe fn enable(&self, dispatchable: Ptr<Dispatchable>) {
        // Prepare input parameters.

        rt::scoped!(unique_ptr<WeakPtr, default_delete<WeakPtr>>, weak = self.weak_ptr());
        rt::local!(response, DispatchResponse);
        self.m_backend.cast::<V8HeapProfilerAgentImpl>().enable(response);
        let _response = rt::guard(response);
        if response.is_fall_through() {
            dispatchable.dispatch_fall_through(response.message());
            return;
        }
        if !weak.arrow().get().is_null() {
            weak.arrow().get().send_response(
                dispatchable.call_id(),
                response,
                unique_ptr::from_ptrrtcvoid(Ptr::null()),
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GetHeapObjectIdParams {
    pub object_id: String16,
}

impl GetHeapObjectIdParams {
    #[inline]
    pub unsafe fn new() -> Self { Self { object_id: String16::new() } }

    #[inline]
    pub unsafe fn destroy(&self) { self.object_id.destroy(); }
}

impl rt::Destroy for GetHeapObjectIdParams {
    #[inline(always)]
    unsafe fn destroy(this: *mut GetHeapObjectIdParams) { GetHeapObjectIdParams::destroy(&*this) }
}

impl GetHeapObjectIdParams {
    pub unsafe fn deserializer_descriptor() -> Ptr<DeserializerDescriptor> {
        if GET_HEAP_OBJECT_ID_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.begin() {
            GET_HEAP_OBJECT_ID_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC.start().construct(
                GET_HEAP_OBJECT_ID_PARAMS_DESERIALIZER_DESCRIPTOR_FIELDS.p().cast(),
                rt::len(GET_HEAP_OBJECT_ID_PARAMS_DESERIALIZER_DESCRIPTOR_FIELDS.p()),
            );
            GET_HEAP_OBJECT_ID_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.end();
        }
        GET_HEAP_OBJECT_ID_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC.p()
    }
}

rt::forward!(GetHeapObjectIdParams as DeserializerDescriptor_2: deserializer_descriptor() -> Ptr<DeserializerDescriptor> = Self::deserializer_descriptor);

pub static GET_HEAP_OBJECT_ID_PARAMS_DESERIALIZER_DESCRIPTOR_FIELDS: rt::Const<[DeserializerDescriptorField; 1]> =
    rt::Const::new([DeserializerDescriptorField {
        name: span::<i8> { __data: Ptr::new(c"objectId".as_ptr()), __size: 8 },
        is_optional: false,
        deserializer: Some(GetHeapObjectIdParamsDeserializerDescriptorClosure::__invoke_plain),
    }]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GetHeapObjectIdParamsDeserializerDescriptorClosure {
    pub _empty: u8,
}

impl GetHeapObjectIdParamsDeserializerDescriptorClosure {
    #[inline]
    pub unsafe fn __invoke(__state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        rt::zeroed!(Self).call(__state, __obj)
    }

    pub unsafe fn __invoke_plain(p0: *mut DeserializerState, p1: *mut rt::c_void) -> bool {
        Self::__invoke(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn call(&self, __state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        ProtocolTypeTraitsString16::deserialize(__state, __obj.cast::<GetHeapObjectIdParams>().object_id.p())
    }
}

pub static GET_HEAP_OBJECT_ID_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC: rt::Late<DeserializerDescriptor> =
    rt::Late::zeroed();

pub static GET_HEAP_OBJECT_ID_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl DomainDispatcherImpl {
    pub unsafe fn get_heap_object_id(&self, dispatchable: Ptr<Dispatchable>) {
        // Prepare input parameters.
        rt::local!(deserializer, DeserializerState);
        rt::scoped(DeferredMessage::from_span(dispatchable.params())).0.make_deserializer(deserializer);
        let _deserializer = rt::guard(deserializer);
        rt::scoped!(GetHeapObjectIdParams, params = GetHeapObjectIdParams::new());
        if !DeserializableProtocolObject::deserialize_with_value(deserializer, params.p()) {
            self.report_invalid_params(dispatchable, deserializer);
            return;
        }
        // Declare output parameters.
        rt::scoped!(String16, out_heap_snapshot_object_id = String16::new());
        rt::scoped!(unique_ptr<WeakPtr, default_delete<WeakPtr>>, weak = self.weak_ptr());
        rt::local!(response, DispatchResponse);
        self.m_backend.cast::<V8HeapProfilerAgentImpl>().get_heap_object_id(
            response,
            params.object_id.p(),
            out_heap_snapshot_object_id.p(),
        );
        let _response = rt::guard(response);
        if response.is_fall_through() {
            dispatchable.dispatch_fall_through(response.message());
            return;
        }
        if !weak.arrow().get().is_null() {
            rt::scoped!(unique_ptr<Serializable, default_delete<Serializable>>, result = unique_ptr::<Serializable, default_delete<Serializable>>::new());
            if response.is_success() {
                rt::object!(serializer = ObjectSerializer::construct());
                serializer.add_field::<_, _, ProtocolTypeTraitsString16>(
                    make_span::<21>(Ptr::new(rt::literal(b"heapSnapshotObjectId\0"))),
                    out_heap_snapshot_object_id.p(),
                );
                result.assign_move::<(), (), ()>(Ptr::to(&mut rt::scoped(serializer.finish()).0));
            } else {
                result.assign_move::<(), (), ()>(Ptr::to(
                    &mut rt::scoped(Serializable::from(Ptr::to(&mut rt::scoped(vector::<u8, allocator<u8>>::new()).0)))
                        .0,
                ));
            }
            weak.arrow().get().send_response(dispatchable.call_id(), response, unique_ptr::new_move(result.p()));
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GetObjectByHeapObjectIdParams {
    pub object_id: String16,
    pub object_group: OptionalString16,
}

impl GetObjectByHeapObjectIdParams {
    #[inline]
    pub unsafe fn new() -> Self { Self { object_id: String16::new(), object_group: OptionalString16::new() } }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.object_group.destroy();
        self.object_id.destroy();
    }
}

impl rt::Destroy for GetObjectByHeapObjectIdParams {
    #[inline(always)]
    unsafe fn destroy(this: *mut GetObjectByHeapObjectIdParams) { GetObjectByHeapObjectIdParams::destroy(&*this) }
}

impl GetObjectByHeapObjectIdParams {
    pub unsafe fn deserializer_descriptor() -> Ptr<DeserializerDescriptor> {
        if GET_OBJECT_BY_HEAP_OBJECT_ID_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.begin() {
            GET_OBJECT_BY_HEAP_OBJECT_ID_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC.start().construct(
                GET_OBJECT_BY_HEAP_OBJECT_ID_PARAMS_DESERIALIZER_DESCRIPTOR_FIELDS.p().cast(),
                rt::len(GET_OBJECT_BY_HEAP_OBJECT_ID_PARAMS_DESERIALIZER_DESCRIPTOR_FIELDS.p()),
            );
            GET_OBJECT_BY_HEAP_OBJECT_ID_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.end();
        }
        GET_OBJECT_BY_HEAP_OBJECT_ID_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC.p()
    }
}

rt::forward!(GetObjectByHeapObjectIdParams as DeserializerDescriptor_2: deserializer_descriptor() -> Ptr<DeserializerDescriptor> = Self::deserializer_descriptor);

pub static GET_OBJECT_BY_HEAP_OBJECT_ID_PARAMS_DESERIALIZER_DESCRIPTOR_FIELDS: rt::Const<
    [DeserializerDescriptorField; 2],
> = rt::Const::new([
    DeserializerDescriptorField {
        name: span::<i8> { __data: Ptr::new(c"objectGroup".as_ptr()), __size: 11 },
        is_optional: true,
        deserializer: Some(GetObjectByHeapObjectIdParamsDeserializerDescriptorClosure::__invoke_plain),
    },
    DeserializerDescriptorField {
        name: span::<i8> { __data: Ptr::new(c"objectId".as_ptr()), __size: 8 },
        is_optional: false,
        deserializer: Some(GetObjectByHeapObjectIdParamsDeserializerDescriptorClosure_2::__invoke_plain),
    },
]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GetObjectByHeapObjectIdParamsDeserializerDescriptorClosure {
    pub _empty: u8,
}

impl GetObjectByHeapObjectIdParamsDeserializerDescriptorClosure {
    #[inline]
    pub unsafe fn __invoke(__state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        rt::zeroed!(Self).call(__state, __obj)
    }

    pub unsafe fn __invoke_plain(p0: *mut DeserializerState, p1: *mut rt::c_void) -> bool {
        Self::__invoke(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn call(&self, __state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        ProtocolTypeTraitsOptional::<OptionalString16>::deserialize(
            __state,
            __obj.cast::<GetObjectByHeapObjectIdParams>().object_group.p(),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GetObjectByHeapObjectIdParamsDeserializerDescriptorClosure_2 {
    pub _empty: u8,
}

impl GetObjectByHeapObjectIdParamsDeserializerDescriptorClosure_2 {
    #[inline]
    pub unsafe fn __invoke(__state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        rt::zeroed!(Self).call(__state, __obj)
    }

    pub unsafe fn __invoke_plain(p0: *mut DeserializerState, p1: *mut rt::c_void) -> bool {
        Self::__invoke(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn call(&self, __state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        ProtocolTypeTraitsString16::deserialize(__state, __obj.cast::<GetObjectByHeapObjectIdParams>().object_id.p())
    }
}

pub static GET_OBJECT_BY_HEAP_OBJECT_ID_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC: rt::Late<DeserializerDescriptor> =
    rt::Late::zeroed();

pub static GET_OBJECT_BY_HEAP_OBJECT_ID_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD: rt::StaticGuard =
    rt::StaticGuard::new();

impl DomainDispatcherImpl {
    pub unsafe fn get_object_by_heap_object_id(&self, dispatchable: Ptr<Dispatchable>) {
        // Prepare input parameters.
        rt::local!(deserializer, DeserializerState);
        rt::scoped(DeferredMessage::from_span(dispatchable.params())).0.make_deserializer(deserializer);
        let _deserializer = rt::guard(deserializer);
        rt::scoped!(GetObjectByHeapObjectIdParams, params = GetObjectByHeapObjectIdParams::new());
        if !DeserializableProtocolObject::deserialize_with_value(deserializer, params.p()) {
            self.report_invalid_params(dispatchable, deserializer);
            return;
        }
        // Declare output parameters.
        rt::scoped!(unique_ptr<RemoteObject, default_delete<RemoteObject>>, out_result = unique_ptr::<RemoteObject, default_delete<RemoteObject>>::new());
        rt::scoped!(unique_ptr<WeakPtr, default_delete<WeakPtr>>, weak = self.weak_ptr());
        rt::local!(response, DispatchResponse);
        {
            let m_backend = self.m_backend;
            rt::object!(t = OptionalString16::construct_move(params.object_group.p()));
            m_backend.cast::<V8HeapProfilerAgentImpl>().get_object_by_heap_object_id(
                response,
                params.object_id.p(),
                t,
                out_result.p(),
            );
        }
        let _response = rt::guard(response);
        if response.is_fall_through() {
            dispatchable.dispatch_fall_through(response.message());
            return;
        }
        if !weak.arrow().get().is_null() {
            rt::scoped!(unique_ptr<Serializable, default_delete<Serializable>>, result = unique_ptr::<Serializable, default_delete<Serializable>>::new());
            if response.is_success() {
                rt::object!(serializer = ObjectSerializer::construct());
                serializer.add_field::<_, _, ProtocolTypeTraits<RemoteObject>>(
                    make_span::<7>(Ptr::new(rt::literal(b"result\0"))),
                    out_result,
                );
                result.assign_move::<(), (), ()>(Ptr::to(&mut rt::scoped(serializer.finish()).0));
            } else {
                result.assign_move::<(), (), ()>(Ptr::to(
                    &mut rt::scoped(Serializable::from(Ptr::to(&mut rt::scoped(vector::<u8, allocator<u8>>::new()).0)))
                        .0,
                ));
            }
            weak.arrow().get().send_response(dispatchable.call_id(), response, unique_ptr::new_move(result.p()));
        }
    }

    pub unsafe fn get_sampling_profile(&self, dispatchable: Ptr<Dispatchable>) {
        // Prepare input parameters.
        // Declare output parameters.
        rt::scoped!(unique_ptr<SamplingHeapProfile, default_delete<SamplingHeapProfile>>, out_profile = unique_ptr::<SamplingHeapProfile, default_delete<SamplingHeapProfile>>::new());
        rt::scoped!(unique_ptr<WeakPtr, default_delete<WeakPtr>>, weak = self.weak_ptr());
        rt::local!(response, DispatchResponse);
        self.m_backend.cast::<V8HeapProfilerAgentImpl>().get_sampling_profile(response, out_profile.p());
        let _response = rt::guard(response);
        if response.is_fall_through() {
            dispatchable.dispatch_fall_through(response.message());
            return;
        }
        if !weak.arrow().get().is_null() {
            rt::scoped!(unique_ptr<Serializable, default_delete<Serializable>>, result = unique_ptr::<Serializable, default_delete<Serializable>>::new());
            if response.is_success() {
                rt::object!(serializer = ObjectSerializer::construct());
                serializer.add_field::<_, _, ProtocolTypeTraits<SamplingHeapProfile>>(
                    make_span::<8>(Ptr::new(rt::literal(b"profile\0"))),
                    out_profile,
                );
                result.assign_move::<(), (), ()>(Ptr::to(&mut rt::scoped(serializer.finish()).0));
            } else {
                result.assign_move::<(), (), ()>(Ptr::to(
                    &mut rt::scoped(Serializable::from(Ptr::to(&mut rt::scoped(vector::<u8, allocator<u8>>::new()).0)))
                        .0,
                ));
            }
            weak.arrow().get().send_response(dispatchable.call_id(), response, unique_ptr::new_move(result.p()));
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StartSamplingParams {
    pub sampling_interval: optional_2<f64>,
    pub stack_depth: optional_2<f64>,
    pub include_objects_collected_by_major_gc: optional_2<bool>,
    pub include_objects_collected_by_minor_gc: optional_2<bool>,
}

impl StartSamplingParams {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            sampling_interval: optional_2::new(),
            stack_depth: optional_2::new(),
            include_objects_collected_by_major_gc: optional_2::new(),
            include_objects_collected_by_minor_gc: optional_2::new(),
        }
    }

    pub unsafe fn deserializer_descriptor() -> Ptr<DeserializerDescriptor> {
        if START_SAMPLING_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.begin() {
            START_SAMPLING_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC.start().construct(
                START_SAMPLING_PARAMS_DESERIALIZER_DESCRIPTOR_FIELDS.p().cast(),
                rt::len(START_SAMPLING_PARAMS_DESERIALIZER_DESCRIPTOR_FIELDS.p()),
            );
            START_SAMPLING_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.end();
        }
        START_SAMPLING_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC.p()
    }
}

rt::forward!(StartSamplingParams as DeserializerDescriptor_2: deserializer_descriptor() -> Ptr<DeserializerDescriptor> = Self::deserializer_descriptor);

pub static START_SAMPLING_PARAMS_DESERIALIZER_DESCRIPTOR_FIELDS: rt::Const<[DeserializerDescriptorField; 4]> =
    rt::Const::new([
        DeserializerDescriptorField {
            name: span::<i8> { __data: Ptr::new(c"includeObjectsCollectedByMajorGC".as_ptr()), __size: 32 },
            is_optional: true,
            deserializer: Some(StartSamplingParamsDeserializerDescriptorClosure::__invoke_plain),
        },
        DeserializerDescriptorField {
            name: span::<i8> { __data: Ptr::new(c"includeObjectsCollectedByMinorGC".as_ptr()), __size: 32 },
            is_optional: true,
            deserializer: Some(StartSamplingParamsDeserializerDescriptorClosure_2::__invoke_plain),
        },
        DeserializerDescriptorField {
            name: span::<i8> { __data: Ptr::new(c"samplingInterval".as_ptr()), __size: 16 },
            is_optional: true,
            deserializer: Some(StartSamplingParamsDeserializerDescriptorClosure_3::__invoke_plain),
        },
        DeserializerDescriptorField {
            name: span::<i8> { __data: Ptr::new(c"stackDepth".as_ptr()), __size: 10 },
            is_optional: true,
            deserializer: Some(StartSamplingParamsDeserializerDescriptorClosure_4::__invoke_plain),
        },
    ]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StartSamplingParamsDeserializerDescriptorClosure {
    pub _empty: u8,
}

impl StartSamplingParamsDeserializerDescriptorClosure {
    #[inline]
    pub unsafe fn __invoke(__state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        rt::zeroed!(Self).call(__state, __obj)
    }

    pub unsafe fn __invoke_plain(p0: *mut DeserializerState, p1: *mut rt::c_void) -> bool {
        Self::__invoke(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn call(&self, __state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        ProtocolTypeTraitsOptional::<optional_2<bool>>::deserialize(
            __state,
            __obj.cast::<StartSamplingParams>().include_objects_collected_by_major_gc.p(),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StartSamplingParamsDeserializerDescriptorClosure_2 {
    pub _empty: u8,
}

impl StartSamplingParamsDeserializerDescriptorClosure_2 {
    #[inline]
    pub unsafe fn __invoke(__state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        rt::zeroed!(Self).call(__state, __obj)
    }

    pub unsafe fn __invoke_plain(p0: *mut DeserializerState, p1: *mut rt::c_void) -> bool {
        Self::__invoke(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn call(&self, __state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        ProtocolTypeTraitsOptional::<optional_2<bool>>::deserialize(
            __state,
            __obj.cast::<StartSamplingParams>().include_objects_collected_by_minor_gc.p(),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StartSamplingParamsDeserializerDescriptorClosure_3 {
    pub _empty: u8,
}

impl StartSamplingParamsDeserializerDescriptorClosure_3 {
    #[inline]
    pub unsafe fn __invoke(__state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        rt::zeroed!(Self).call(__state, __obj)
    }

    pub unsafe fn __invoke_plain(p0: *mut DeserializerState, p1: *mut rt::c_void) -> bool {
        Self::__invoke(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn call(&self, __state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        ProtocolTypeTraitsOptional::<optional_2<f64>>::deserialize(
            __state,
            __obj.cast::<StartSamplingParams>().sampling_interval.p(),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StartSamplingParamsDeserializerDescriptorClosure_4 {
    pub _empty: u8,
}

impl StartSamplingParamsDeserializerDescriptorClosure_4 {
    #[inline]
    pub unsafe fn __invoke(__state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        rt::zeroed!(Self).call(__state, __obj)
    }

    pub unsafe fn __invoke_plain(p0: *mut DeserializerState, p1: *mut rt::c_void) -> bool {
        Self::__invoke(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn call(&self, __state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        ProtocolTypeTraitsOptional::<optional_2<f64>>::deserialize(
            __state,
            __obj.cast::<StartSamplingParams>().stack_depth.p(),
        )
    }
}

pub static START_SAMPLING_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC: rt::Late<DeserializerDescriptor> = rt::Late::zeroed();

pub static START_SAMPLING_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl DomainDispatcherImpl {
    pub unsafe fn start_sampling(&self, dispatchable: Ptr<Dispatchable>) {
        // Prepare input parameters.
        rt::local!(deserializer, DeserializerState);
        rt::scoped(DeferredMessage::from_span(dispatchable.params())).0.make_deserializer(deserializer);
        let _deserializer = rt::guard(deserializer);
        let mut params = StartSamplingParams::new();
        if !DeserializableProtocolObject::deserialize_with_value(deserializer, params.p()) {
            self.report_invalid_params(dispatchable, deserializer);
            return;
        }
        rt::scoped!(unique_ptr<WeakPtr, default_delete<WeakPtr>>, weak = self.weak_ptr());
        rt::local!(response, DispatchResponse);
        self.m_backend.cast::<V8HeapProfilerAgentImpl>().start_sampling(
            response,
            params.sampling_interval,
            params.stack_depth,
            params.include_objects_collected_by_major_gc,
            params.include_objects_collected_by_minor_gc,
        );
        let _response = rt::guard(response);
        if response.is_fall_through() {
            dispatchable.dispatch_fall_through(response.message());
            return;
        }
        if !weak.arrow().get().is_null() {
            weak.arrow().get().send_response(
                dispatchable.call_id(),
                response,
                unique_ptr::from_ptrrtcvoid(Ptr::null()),
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StartTrackingHeapObjectsParams {
    pub track_allocations: optional_2<bool>,
}

impl StartTrackingHeapObjectsParams {
    #[inline]
    pub unsafe fn new() -> Self { Self { track_allocations: optional_2::new() } }

    pub unsafe fn deserializer_descriptor() -> Ptr<DeserializerDescriptor> {
        if START_TRACKING_HEAP_OBJECTS_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.begin() {
            START_TRACKING_HEAP_OBJECTS_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC.start().construct(
                START_TRACKING_HEAP_OBJECTS_PARAMS_DESERIALIZER_DESCRIPTOR_FIELDS.p().cast(),
                rt::len(START_TRACKING_HEAP_OBJECTS_PARAMS_DESERIALIZER_DESCRIPTOR_FIELDS.p()),
            );
            START_TRACKING_HEAP_OBJECTS_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.end();
        }
        START_TRACKING_HEAP_OBJECTS_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC.p()
    }
}

rt::forward!(StartTrackingHeapObjectsParams as DeserializerDescriptor_2: deserializer_descriptor() -> Ptr<DeserializerDescriptor> = Self::deserializer_descriptor);

pub static START_TRACKING_HEAP_OBJECTS_PARAMS_DESERIALIZER_DESCRIPTOR_FIELDS: rt::Const<
    [DeserializerDescriptorField; 1],
> = rt::Const::new([DeserializerDescriptorField {
    name: span::<i8> { __data: Ptr::new(c"trackAllocations".as_ptr()), __size: 16 },
    is_optional: true,
    deserializer: Some(StartTrackingHeapObjectsParamsDeserializerDescriptorClosure::__invoke_plain),
}]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StartTrackingHeapObjectsParamsDeserializerDescriptorClosure {
    pub _empty: u8,
}

impl StartTrackingHeapObjectsParamsDeserializerDescriptorClosure {
    #[inline]
    pub unsafe fn __invoke(__state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        rt::zeroed!(Self).call(__state, __obj)
    }

    pub unsafe fn __invoke_plain(p0: *mut DeserializerState, p1: *mut rt::c_void) -> bool {
        Self::__invoke(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn call(&self, __state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        ProtocolTypeTraitsOptional::<optional_2<bool>>::deserialize(
            __state,
            __obj.cast::<StartTrackingHeapObjectsParams>().track_allocations.p(),
        )
    }
}

pub static START_TRACKING_HEAP_OBJECTS_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC: rt::Late<DeserializerDescriptor> =
    rt::Late::zeroed();

pub static START_TRACKING_HEAP_OBJECTS_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD: rt::StaticGuard =
    rt::StaticGuard::new();

impl DomainDispatcherImpl {
    pub unsafe fn start_tracking_heap_objects(&self, dispatchable: Ptr<Dispatchable>) {
        // Prepare input parameters.
        rt::local!(deserializer, DeserializerState);
        rt::scoped(DeferredMessage::from_span(dispatchable.params())).0.make_deserializer(deserializer);
        let _deserializer = rt::guard(deserializer);
        let mut params = StartTrackingHeapObjectsParams::new();
        if !DeserializableProtocolObject::deserialize_with_value(deserializer, params.p()) {
            self.report_invalid_params(dispatchable, deserializer);
            return;
        }
        rt::scoped!(unique_ptr<WeakPtr, default_delete<WeakPtr>>, weak = self.weak_ptr());
        rt::local!(response, DispatchResponse);
        self.m_backend
            .cast::<V8HeapProfilerAgentImpl>()
            .start_tracking_heap_objects(response, params.track_allocations);
        let _response = rt::guard(response);
        if response.is_fall_through() {
            dispatchable.dispatch_fall_through(response.message());
            return;
        }
        if !weak.arrow().get().is_null() {
            weak.arrow().get().send_response(
                dispatchable.call_id(),
                response,
                unique_ptr::from_ptrrtcvoid(Ptr::null()),
            );
        }
    }

    pub unsafe fn stop_sampling(&self, dispatchable: Ptr<Dispatchable>) {
        // Prepare input parameters.
        // Declare output parameters.
        rt::scoped!(unique_ptr<SamplingHeapProfile, default_delete<SamplingHeapProfile>>, out_profile = unique_ptr::<SamplingHeapProfile, default_delete<SamplingHeapProfile>>::new());
        rt::scoped!(unique_ptr<WeakPtr, default_delete<WeakPtr>>, weak = self.weak_ptr());
        rt::local!(response, DispatchResponse);
        self.m_backend.cast::<V8HeapProfilerAgentImpl>().stop_sampling(response, out_profile.p());
        let _response = rt::guard(response);
        if response.is_fall_through() {
            dispatchable.dispatch_fall_through(response.message());
            return;
        }
        if !weak.arrow().get().is_null() {
            rt::scoped!(unique_ptr<Serializable, default_delete<Serializable>>, result = unique_ptr::<Serializable, default_delete<Serializable>>::new());
            if response.is_success() {
                rt::object!(serializer = ObjectSerializer::construct());
                serializer.add_field::<_, _, ProtocolTypeTraits<SamplingHeapProfile>>(
                    make_span::<8>(Ptr::new(rt::literal(b"profile\0"))),
                    out_profile,
                );
                result.assign_move::<(), (), ()>(Ptr::to(&mut rt::scoped(serializer.finish()).0));
            } else {
                result.assign_move::<(), (), ()>(Ptr::to(
                    &mut rt::scoped(Serializable::from(Ptr::to(&mut rt::scoped(vector::<u8, allocator<u8>>::new()).0)))
                        .0,
                ));
            }
            weak.arrow().get().send_response(dispatchable.call_id(), response, unique_ptr::new_move(result.p()));
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StopTrackingHeapObjectsParams {
    pub report_progress: optional_2<bool>,
    pub treat_global_objects_as_roots: optional_2<bool>,
    pub capture_numeric_value: optional_2<bool>,
    pub expose_internals: optional_2<bool>,
}

impl StopTrackingHeapObjectsParams {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            report_progress: optional_2::new(),
            treat_global_objects_as_roots: optional_2::new(),
            capture_numeric_value: optional_2::new(),
            expose_internals: optional_2::new(),
        }
    }

    pub unsafe fn deserializer_descriptor() -> Ptr<DeserializerDescriptor> {
        if STOP_TRACKING_HEAP_OBJECTS_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.begin() {
            STOP_TRACKING_HEAP_OBJECTS_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC.start().construct(
                STOP_TRACKING_HEAP_OBJECTS_PARAMS_DESERIALIZER_DESCRIPTOR_FIELDS.p().cast(),
                rt::len(STOP_TRACKING_HEAP_OBJECTS_PARAMS_DESERIALIZER_DESCRIPTOR_FIELDS.p()),
            );
            STOP_TRACKING_HEAP_OBJECTS_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.end();
        }
        STOP_TRACKING_HEAP_OBJECTS_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC.p()
    }
}

rt::forward!(StopTrackingHeapObjectsParams as DeserializerDescriptor_2: deserializer_descriptor() -> Ptr<DeserializerDescriptor> = Self::deserializer_descriptor);

pub static STOP_TRACKING_HEAP_OBJECTS_PARAMS_DESERIALIZER_DESCRIPTOR_FIELDS: rt::Const<
    [DeserializerDescriptorField; 4],
> = rt::Const::new([
    DeserializerDescriptorField {
        name: span::<i8> { __data: Ptr::new(c"captureNumericValue".as_ptr()), __size: 19 },
        is_optional: true,
        deserializer: Some(StopTrackingHeapObjectsParamsDeserializerDescriptorClosure::__invoke_plain),
    },
    DeserializerDescriptorField {
        name: span::<i8> { __data: Ptr::new(c"exposeInternals".as_ptr()), __size: 15 },
        is_optional: true,
        deserializer: Some(StopTrackingHeapObjectsParamsDeserializerDescriptorClosure_2::__invoke_plain),
    },
    DeserializerDescriptorField {
        name: span::<i8> { __data: Ptr::new(c"reportProgress".as_ptr()), __size: 14 },
        is_optional: true,
        deserializer: Some(StopTrackingHeapObjectsParamsDeserializerDescriptorClosure_3::__invoke_plain),
    },
    DeserializerDescriptorField {
        name: span::<i8> { __data: Ptr::new(c"treatGlobalObjectsAsRoots".as_ptr()), __size: 25 },
        is_optional: true,
        deserializer: Some(StopTrackingHeapObjectsParamsDeserializerDescriptorClosure_4::__invoke_plain),
    },
]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StopTrackingHeapObjectsParamsDeserializerDescriptorClosure {
    pub _empty: u8,
}

impl StopTrackingHeapObjectsParamsDeserializerDescriptorClosure {
    #[inline]
    pub unsafe fn __invoke(__state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        rt::zeroed!(Self).call(__state, __obj)
    }

    pub unsafe fn __invoke_plain(p0: *mut DeserializerState, p1: *mut rt::c_void) -> bool {
        Self::__invoke(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn call(&self, __state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        ProtocolTypeTraitsOptional::<optional_2<bool>>::deserialize(
            __state,
            __obj.cast::<StopTrackingHeapObjectsParams>().capture_numeric_value.p(),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StopTrackingHeapObjectsParamsDeserializerDescriptorClosure_2 {
    pub _empty: u8,
}

impl StopTrackingHeapObjectsParamsDeserializerDescriptorClosure_2 {
    #[inline]
    pub unsafe fn __invoke(__state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        rt::zeroed!(Self).call(__state, __obj)
    }

    pub unsafe fn __invoke_plain(p0: *mut DeserializerState, p1: *mut rt::c_void) -> bool {
        Self::__invoke(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn call(&self, __state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        ProtocolTypeTraitsOptional::<optional_2<bool>>::deserialize(
            __state,
            __obj.cast::<StopTrackingHeapObjectsParams>().expose_internals.p(),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StopTrackingHeapObjectsParamsDeserializerDescriptorClosure_3 {
    pub _empty: u8,
}

impl StopTrackingHeapObjectsParamsDeserializerDescriptorClosure_3 {
    #[inline]
    pub unsafe fn __invoke(__state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        rt::zeroed!(Self).call(__state, __obj)
    }

    pub unsafe fn __invoke_plain(p0: *mut DeserializerState, p1: *mut rt::c_void) -> bool {
        Self::__invoke(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn call(&self, __state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        ProtocolTypeTraitsOptional::<optional_2<bool>>::deserialize(
            __state,
            __obj.cast::<StopTrackingHeapObjectsParams>().report_progress.p(),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StopTrackingHeapObjectsParamsDeserializerDescriptorClosure_4 {
    pub _empty: u8,
}

impl StopTrackingHeapObjectsParamsDeserializerDescriptorClosure_4 {
    #[inline]
    pub unsafe fn __invoke(__state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        rt::zeroed!(Self).call(__state, __obj)
    }

    pub unsafe fn __invoke_plain(p0: *mut DeserializerState, p1: *mut rt::c_void) -> bool {
        Self::__invoke(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn call(&self, __state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        ProtocolTypeTraitsOptional::<optional_2<bool>>::deserialize(
            __state,
            __obj.cast::<StopTrackingHeapObjectsParams>().treat_global_objects_as_roots.p(),
        )
    }
}

pub static STOP_TRACKING_HEAP_OBJECTS_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC: rt::Late<DeserializerDescriptor> =
    rt::Late::zeroed();

pub static STOP_TRACKING_HEAP_OBJECTS_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD: rt::StaticGuard =
    rt::StaticGuard::new();

impl DomainDispatcherImpl {
    pub unsafe fn stop_tracking_heap_objects(&self, dispatchable: Ptr<Dispatchable>) {
        // Prepare input parameters.
        rt::local!(deserializer, DeserializerState);
        rt::scoped(DeferredMessage::from_span(dispatchable.params())).0.make_deserializer(deserializer);
        let _deserializer = rt::guard(deserializer);
        let mut params = StopTrackingHeapObjectsParams::new();
        if !DeserializableProtocolObject::deserialize_with_value(deserializer, params.p()) {
            self.report_invalid_params(dispatchable, deserializer);
            return;
        }
        rt::scoped!(unique_ptr<WeakPtr, default_delete<WeakPtr>>, weak = self.weak_ptr());
        rt::local!(response, DispatchResponse);
        self.m_backend.cast::<V8HeapProfilerAgentImpl>().stop_tracking_heap_objects(
            response,
            params.report_progress,
            params.treat_global_objects_as_roots,
            params.capture_numeric_value,
            params.expose_internals,
        );
        let _response = rt::guard(response);
        if response.is_fall_through() {
            dispatchable.dispatch_fall_through(response.message());
            return;
        }
        if !weak.arrow().get().is_null() {
            weak.arrow().get().send_response(
                dispatchable.call_id(),
                response,
                unique_ptr::from_ptrrtcvoid(Ptr::null()),
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TakeHeapSnapshotCallbackImpl {
    pub base_take_heap_snapshot_callback: TakeHeapSnapshotCallback,
    pub base_callback: DomainDispatcherCallback,
}

rt::derives!(TakeHeapSnapshotCallbackImpl, base_take_heap_snapshot_callback: TakeHeapSnapshotCallback);

impl TakeHeapSnapshotCallbackImpl {
    #[inline(always)]
    pub unsafe fn delete(&self) {
        ((*self.p().cast::<Ptr<TakeHeapSnapshotCallbackImplVtable>>()).delete)(self.p().raw())
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        rt::base_after!(self.p(), TakeHeapSnapshotCallback, DomainDispatcherCallback).destroy();
        TakeHeapSnapshotCallback::destroy(self);
    }

    #[inline]
    pub unsafe fn construct(
        &self,
        mut backend_impl: unique_ptr<WeakPtr, default_delete<WeakPtr>>,
        dispatchable: Ptr<Dispatchable>,
    ) {
        let _backend_impl = rt::guard(backend_impl.p());
        *self.p().cast::<TakeHeapSnapshotCallback>().m() = TakeHeapSnapshotCallback::new();
        rt::base_after!(self.p(), TakeHeapSnapshotCallback, DomainDispatcherCallback)
            .construct(unique_ptr::new_move(backend_impl.p()), dispatchable);
        self.m().vptr = Ptr::new(rt::table!(TAKE_HEAP_SNAPSHOT_CALLBACK_IMPL_VTABLE));
        self.m().base_callback.vptr = Ptr::new(rt::table!(TAKE_HEAP_SNAPSHOT_CALLBACK_IMPL_VTABLE, 1));
    }

    #[inline]
    pub unsafe fn send_success(&self) {
        rt::object!(serializer = ObjectSerializer::construct());
        rt::temp!(t, DispatchResponse);
        rt::base_after!(self.p(), TakeHeapSnapshotCallback, DomainDispatcherCallback).send_if_active(
            serializer.finish(),
            {
                DispatchResponse::success(t.p());
                t.live()
            },
        );
    }

    #[inline]
    pub unsafe fn fall_through(&self) {
        rt::base_after!(self.p(), TakeHeapSnapshotCallback, DomainDispatcherCallback).fall_through_if_active();
    }

    #[inline]
    pub unsafe fn send_failure(&self, response: Ptr<DispatchResponse>) {
        rt::dcheck!(response.is_error());
        rt::base_after!(self.p(), TakeHeapSnapshotCallback, DomainDispatcherCallback)
            .send_if_active(unique_ptr::from_ptrrtcvoid(Ptr::null()), response);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TakeHeapSnapshotCallbackImplVtable {
    pub send_success: unsafe fn(*mut TakeHeapSnapshotCallbackImpl),
    pub send_failure: unsafe fn(*mut TakeHeapSnapshotCallbackImpl, *const DispatchResponse),
    pub fall_through: unsafe fn(*mut TakeHeapSnapshotCallbackImpl),
    pub destroy: unsafe fn(*mut TakeHeapSnapshotCallbackImpl),
    pub delete: unsafe fn(*mut TakeHeapSnapshotCallbackImpl),
}

pub static TAKE_HEAP_SNAPSHOT_CALLBACK_IMPL_VTABLE: rt::Const<(
    rt::VTable<TakeHeapSnapshotCallbackImplVtable>,
    rt::VTable<DomainDispatcherCallbackVtable>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: TakeHeapSnapshotCallbackImplVtable {
            send_success: |p0| unsafe { (*p0).send_success() },
            send_failure: |p0, p1| unsafe { (*p0).send_failure(Ptr::new(p1)) },
            fall_through: |p0| unsafe { (*p0).fall_through() },
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(TakeHeapSnapshotCallbackImpl, base_callback) as isize),
        type_info: ptr::null(),
        slots: DomainDispatcherCallbackVtable {
            destroy: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(TakeHeapSnapshotCallbackImpl, base_callback))
                    .cast::<TakeHeapSnapshotCallbackImpl>()
                    .destroy()
            },
            delete: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(TakeHeapSnapshotCallbackImpl, base_callback))
                    .cast::<TakeHeapSnapshotCallbackImpl>()
                    .destroy();
                rt::operator_delete(
                    Ptr::new(p0 as *mut u8)
                        .sub(offset_of!(TakeHeapSnapshotCallbackImpl, base_callback))
                        .cast::<rt::c_void>(),
                );
            },
        },
    },
));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TakeHeapSnapshotParams {
    pub report_progress: optional_2<bool>,
    pub treat_global_objects_as_roots: optional_2<bool>,
    pub capture_numeric_value: optional_2<bool>,
    pub expose_internals: optional_2<bool>,
}

impl TakeHeapSnapshotParams {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            report_progress: optional_2::new(),
            treat_global_objects_as_roots: optional_2::new(),
            capture_numeric_value: optional_2::new(),
            expose_internals: optional_2::new(),
        }
    }

    pub unsafe fn deserializer_descriptor() -> Ptr<DeserializerDescriptor> {
        if TAKE_HEAP_SNAPSHOT_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.begin() {
            TAKE_HEAP_SNAPSHOT_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC.start().construct(
                TAKE_HEAP_SNAPSHOT_PARAMS_DESERIALIZER_DESCRIPTOR_FIELDS.p().cast(),
                rt::len(TAKE_HEAP_SNAPSHOT_PARAMS_DESERIALIZER_DESCRIPTOR_FIELDS.p()),
            );
            TAKE_HEAP_SNAPSHOT_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.end();
        }
        TAKE_HEAP_SNAPSHOT_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC.p()
    }
}

rt::forward!(TakeHeapSnapshotParams as DeserializerDescriptor_2: deserializer_descriptor() -> Ptr<DeserializerDescriptor> = Self::deserializer_descriptor);

pub static TAKE_HEAP_SNAPSHOT_PARAMS_DESERIALIZER_DESCRIPTOR_FIELDS: rt::Const<[DeserializerDescriptorField; 4]> =
    rt::Const::new([
        DeserializerDescriptorField {
            name: span::<i8> { __data: Ptr::new(c"captureNumericValue".as_ptr()), __size: 19 },
            is_optional: true,
            deserializer: Some(TakeHeapSnapshotParamsDeserializerDescriptorClosure::__invoke_plain),
        },
        DeserializerDescriptorField {
            name: span::<i8> { __data: Ptr::new(c"exposeInternals".as_ptr()), __size: 15 },
            is_optional: true,
            deserializer: Some(TakeHeapSnapshotParamsDeserializerDescriptorClosure_2::__invoke_plain),
        },
        DeserializerDescriptorField {
            name: span::<i8> { __data: Ptr::new(c"reportProgress".as_ptr()), __size: 14 },
            is_optional: true,
            deserializer: Some(TakeHeapSnapshotParamsDeserializerDescriptorClosure_3::__invoke_plain),
        },
        DeserializerDescriptorField {
            name: span::<i8> { __data: Ptr::new(c"treatGlobalObjectsAsRoots".as_ptr()), __size: 25 },
            is_optional: true,
            deserializer: Some(TakeHeapSnapshotParamsDeserializerDescriptorClosure_4::__invoke_plain),
        },
    ]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TakeHeapSnapshotParamsDeserializerDescriptorClosure {
    pub _empty: u8,
}

impl TakeHeapSnapshotParamsDeserializerDescriptorClosure {
    #[inline]
    pub unsafe fn __invoke(__state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        rt::zeroed!(Self).call(__state, __obj)
    }

    pub unsafe fn __invoke_plain(p0: *mut DeserializerState, p1: *mut rt::c_void) -> bool {
        Self::__invoke(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn call(&self, __state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        ProtocolTypeTraitsOptional::<optional_2<bool>>::deserialize(
            __state,
            __obj.cast::<TakeHeapSnapshotParams>().capture_numeric_value.p(),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TakeHeapSnapshotParamsDeserializerDescriptorClosure_2 {
    pub _empty: u8,
}

impl TakeHeapSnapshotParamsDeserializerDescriptorClosure_2 {
    #[inline]
    pub unsafe fn __invoke(__state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        rt::zeroed!(Self).call(__state, __obj)
    }

    pub unsafe fn __invoke_plain(p0: *mut DeserializerState, p1: *mut rt::c_void) -> bool {
        Self::__invoke(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn call(&self, __state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        ProtocolTypeTraitsOptional::<optional_2<bool>>::deserialize(
            __state,
            __obj.cast::<TakeHeapSnapshotParams>().expose_internals.p(),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TakeHeapSnapshotParamsDeserializerDescriptorClosure_3 {
    pub _empty: u8,
}

impl TakeHeapSnapshotParamsDeserializerDescriptorClosure_3 {
    #[inline]
    pub unsafe fn __invoke(__state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        rt::zeroed!(Self).call(__state, __obj)
    }

    pub unsafe fn __invoke_plain(p0: *mut DeserializerState, p1: *mut rt::c_void) -> bool {
        Self::__invoke(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn call(&self, __state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        ProtocolTypeTraitsOptional::<optional_2<bool>>::deserialize(
            __state,
            __obj.cast::<TakeHeapSnapshotParams>().report_progress.p(),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TakeHeapSnapshotParamsDeserializerDescriptorClosure_4 {
    pub _empty: u8,
}

impl TakeHeapSnapshotParamsDeserializerDescriptorClosure_4 {
    #[inline]
    pub unsafe fn __invoke(__state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        rt::zeroed!(Self).call(__state, __obj)
    }

    pub unsafe fn __invoke_plain(p0: *mut DeserializerState, p1: *mut rt::c_void) -> bool {
        Self::__invoke(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn call(&self, __state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        ProtocolTypeTraitsOptional::<optional_2<bool>>::deserialize(
            __state,
            __obj.cast::<TakeHeapSnapshotParams>().treat_global_objects_as_roots.p(),
        )
    }
}

pub static TAKE_HEAP_SNAPSHOT_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC: rt::Late<DeserializerDescriptor> =
    rt::Late::zeroed();

pub static TAKE_HEAP_SNAPSHOT_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl DomainDispatcherImpl {
    pub unsafe fn take_heap_snapshot(&self, dispatchable: Ptr<Dispatchable>) {
        // Prepare input parameters.
        rt::local!(deserializer, DeserializerState);
        rt::scoped(DeferredMessage::from_span(dispatchable.params())).0.make_deserializer(deserializer);
        let _deserializer = rt::guard(deserializer);
        let mut params = TakeHeapSnapshotParams::new();
        if !DeserializableProtocolObject::deserialize_with_value(deserializer, params.p()) {
            self.report_invalid_params(dispatchable, deserializer);
            return;
        }
        self.m_backend.cast::<V8HeapProfilerAgentImpl>().take_heap_snapshot(
            params.report_progress,
            params.treat_global_objects_as_roots,
            params.capture_numeric_value,
            params.expose_internals,
            unique_ptr::<TakeHeapSnapshotCallback, default_delete<TakeHeapSnapshotCallback>>::from_unique_ptr(Ptr::to(
                &mut rt::scoped(make_unique_with_args_take_heap_snapshot_callback_impl(
                    Ptr::to(&mut rt::scoped(self.weak_ptr()).0),
                    dispatchable,
                ))
                .0,
            )),
        );
    }
}

/// This helper method (with a static map of redirects) is used from Dispatcher::wire
/// immediately below.
pub unsafe fn sorted_redirects() -> Ptr<VectorU8PairU8> {
    if SORTED_REDIRECTS_REDIRECTS_GUARD.begin() {
        let redirects =
            rt::new_at(rt::operator_new(size_of::<VectorU8PairU8>()).cast::<VectorU8PairU8>(), VectorU8PairU8::new());
        *SORTED_REDIRECTS_REDIRECTS.p().m() = redirects;
        SORTED_REDIRECTS_REDIRECTS_GUARD.end();
    }
    *SORTED_REDIRECTS_REDIRECTS.p()
}

pub static SORTED_REDIRECTS_REDIRECTS: rt::Global<Ptr<VectorU8PairU8>> = rt::Global::zeroed();

pub static SORTED_REDIRECTS_REDIRECTS_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl Dispatcher {
    pub unsafe fn wire(uber: Ptr<UberDispatcher>, backend: Ptr<Backend>) {
        rt::scoped!(unique_ptr<DomainDispatcherImpl, default_delete<DomainDispatcherImpl>>, dispatcher = make_unique_domain_dispatcher_impl_3(uber.channel(), backend));
        uber.wire_backend(
            span_from(c"HeapProfiler".p()),
            sorted_redirects(),
            unique_ptr::<DomainDispatcher, default_delete<DomainDispatcher>>::from_unique_ptr(dispatcher.p()),
        );
    }
}
