// Copyright 2016 The Chromium Authors
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From gen/src/inspector/protocol/HeapProfiler.cpp, gen/src/inspector/protocol/HeapProfiler.h

use crate::gen_::src::inspector::protocol::Runtime::{CallFrame, RemoteObject};
use crate::lib::initializer_list::InitializerListU8;
use crate::lib::memory::{
    ConstructWithBackendImpl, ConstructWithFrontendChannel, Delete, UniquePtrI32VectorDefaultDelete, allocator,
    default_delete, make_unique_frontend_channel, make_unique_with_args_dispatchable, unique_ptr,
};
use crate::lib::optional::{OptionalString16, optional};
use crate::lib::span::span;
use crate::lib::utility::{PairU8SpanU8, pair};
use crate::lib::vector::{VectorSamplingHeapProfileNode, VectorSamplingHeapProfileSample, VectorU8Pair, vector};
use crate::src::inspector::string_16::String16;
use crate::src::inspector::string_util::ProtocolTypeTraitsString16;
use crate::src::inspector::v8_heap_profiler_agent_impl::V8HeapProfilerAgentImpl;
use crate::third_party::inspector_protocol::crdtp::cbor::encode_indefinite_length_map_start;
use crate::third_party::inspector_protocol::crdtp::dispatch::{
    DispatchResponse, Dispatchable, DomainDispatcher, DomainDispatcherCallback, DomainDispatcherCallbackVtable,
    UberDispatcher, WeakPtr, create_notification,
};
use crate::third_party::inspector_protocol::crdtp::find_by_first::find_by_first_with_default_value_member_3;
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SamplingHeapProfileNodeBuilder<const STATE: i32> {
    pub m_result: unique_ptr<SamplingHeapProfileNode, default_delete<SamplingHeapProfileNode>>,
}

impl SamplingHeapProfileNodeBuilder<30> {
    #[inline]
    pub unsafe fn build(
        this: *mut Self,
    ) -> unique_ptr<SamplingHeapProfileNode, default_delete<SamplingHeapProfileNode>> {
        unique_ptr::<SamplingHeapProfileNode, default_delete<SamplingHeapProfileNode>>::new_move(
            &raw mut (*this).m_result,
        )
    }
}

impl SamplingHeapProfileNodeBuilder<0> {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            m_result: unique_ptr::<SamplingHeapProfileNode, default_delete<SamplingHeapProfileNode>>::with_p(
                rt::new_at(
                    rt::operator_new(size_of::<SamplingHeapProfileNode>()) as *mut SamplingHeapProfileNode,
                    SamplingHeapProfileNode::new(),
                ),
            ),
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        unique_ptr::<SamplingHeapProfileNode, default_delete<SamplingHeapProfileNode>>::destroy::<(), (), ()>(
            &raw mut (*this).m_result,
        );
    }

    /// Defined below
    #[inline]
    pub unsafe fn set_call_frame(
        this: *mut Self,
        mut value: unique_ptr<CallFrame, default_delete<CallFrame>>,
    ) -> *mut SamplingHeapProfileNodeBuilder<2> {
        let _value = rt::guard(&raw mut value);
        SamplingHeapProfileNode::set_call_frame(
            (*this).m_result.arrow(),
            unique_ptr::<CallFrame, default_delete<CallFrame>>::new_move(&raw mut value),
        );
        Self::cast_state::<2>(this)
    }
}

impl<const STATE: i32> SamplingHeapProfileNodeBuilder<STATE> {
    #[inline]
    pub unsafe fn cast_state<const N: i32>(this: *mut Self) -> *mut SamplingHeapProfileNodeBuilder<N> {
        this as *mut SamplingHeapProfileNodeBuilder<N>
    }
}

impl rt::Destroy for SamplingHeapProfileNodeBuilder<0> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SamplingHeapProfileNodeBuilder<0>) {
        SamplingHeapProfileNodeBuilder::<0>::destroy(this)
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
        type_info: std::ptr::null(),
        slots: SamplingHeapProfileNodeVtable {
            append_serialized: SamplingHeapProfileNode::append_serialized,
            destroy: SamplingHeapProfileNode::destroy,
            delete: |p0| unsafe {
                SamplingHeapProfileNode::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SamplingHeapProfileSampleBuilder<const STATE: i32> {
    pub m_result: unique_ptr<SamplingHeapProfileSample, default_delete<SamplingHeapProfileSample>>,
}

impl SamplingHeapProfileSampleBuilder<14> {
    #[inline]
    pub unsafe fn build(
        this: *mut Self,
    ) -> unique_ptr<SamplingHeapProfileSample, default_delete<SamplingHeapProfileSample>> {
        unique_ptr::<SamplingHeapProfileSample, default_delete<SamplingHeapProfileSample>>::new_move(
            &raw mut (*this).m_result,
        )
    }
}

impl SamplingHeapProfileSampleBuilder<0> {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            m_result: unique_ptr::<SamplingHeapProfileSample, default_delete<SamplingHeapProfileSample>>::with_p(
                rt::new_at(
                    rt::operator_new(size_of::<SamplingHeapProfileSample>()) as *mut SamplingHeapProfileSample,
                    SamplingHeapProfileSample::new(),
                ),
            ),
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        unique_ptr::<SamplingHeapProfileSample, default_delete<SamplingHeapProfileSample>>::destroy::<(), (), ()>(
            &raw mut (*this).m_result,
        );
    }

    /// Defined below
    #[inline]
    pub unsafe fn set_size(this: *mut Self, value: f64) -> *mut SamplingHeapProfileSampleBuilder<2> {
        SamplingHeapProfileSample::set_size((*this).m_result.arrow(), value);
        Self::cast_state::<2>(this)
    }
}

impl<const STATE: i32> SamplingHeapProfileSampleBuilder<STATE> {
    #[inline]
    pub unsafe fn cast_state<const N: i32>(this: *mut Self) -> *mut SamplingHeapProfileSampleBuilder<N> {
        this as *mut SamplingHeapProfileSampleBuilder<N>
    }
}

impl rt::Destroy for SamplingHeapProfileSampleBuilder<0> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SamplingHeapProfileSampleBuilder<0>) {
        SamplingHeapProfileSampleBuilder::<0>::destroy(this)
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
        type_info: std::ptr::null(),
        slots: SamplingHeapProfileSampleVtable {
            append_serialized: SamplingHeapProfileSample::append_serialized,
            destroy: SamplingHeapProfileSample::destroy,
            delete: |p0| unsafe {
                SamplingHeapProfileSample::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SamplingHeapProfileBuilder<const STATE: i32> {
    pub m_result: unique_ptr<SamplingHeapProfile, default_delete<SamplingHeapProfile>>,
}

impl SamplingHeapProfileBuilder<6> {
    #[inline]
    pub unsafe fn build(this: *mut Self) -> unique_ptr<SamplingHeapProfile, default_delete<SamplingHeapProfile>> {
        unique_ptr::<SamplingHeapProfile, default_delete<SamplingHeapProfile>>::new_move(&raw mut (*this).m_result)
    }
}

impl SamplingHeapProfileBuilder<0> {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            m_result: unique_ptr::<SamplingHeapProfile, default_delete<SamplingHeapProfile>>::with_p(rt::new_at(
                rt::operator_new(size_of::<SamplingHeapProfile>()) as *mut SamplingHeapProfile,
                SamplingHeapProfile::new(),
            )),
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        unique_ptr::<SamplingHeapProfile, default_delete<SamplingHeapProfile>>::destroy::<(), (), ()>(
            &raw mut (*this).m_result,
        );
    }

    /// Defined below
    #[inline]
    pub unsafe fn set_head(
        this: *mut Self,
        mut value: unique_ptr<SamplingHeapProfileNode, default_delete<SamplingHeapProfileNode>>,
    ) -> *mut SamplingHeapProfileBuilder<2> {
        let _value = rt::guard(&raw mut value);
        SamplingHeapProfile::set_head(
            (*this).m_result.arrow(),
            unique_ptr::<SamplingHeapProfileNode, default_delete<SamplingHeapProfileNode>>::new_move(&raw mut value),
        );
        Self::cast_state::<2>(this)
    }
}

impl<const STATE: i32> SamplingHeapProfileBuilder<STATE> {
    #[inline]
    pub unsafe fn cast_state<const N: i32>(this: *mut Self) -> *mut SamplingHeapProfileBuilder<N> {
        this as *mut SamplingHeapProfileBuilder<N>
    }
}

impl rt::Destroy for SamplingHeapProfileBuilder<0> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SamplingHeapProfileBuilder<0>) { SamplingHeapProfileBuilder::<0>::destroy(this) }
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
        type_info: std::ptr::null(),
        slots: SamplingHeapProfileVtable {
            append_serialized: SamplingHeapProfile::append_serialized,
            destroy: SamplingHeapProfile::destroy,
            delete: |p0| unsafe {
                SamplingHeapProfile::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
        },
    },));

impl SamplingHeapProfileNode {
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const SamplingHeapProfileNodeVtable)).delete)(this) }

    /// Defined below
    /// ------------- Type and builder method definitions.
    ///
    /// These methods separate from the type declaration because of
    /// https://github.com/llvm/llvm-project/issues/59966. The DevTools protocol has
    /// mutually recursive types, so we cannot simply reorder the types.
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.base.vptr = rt::table!(SAMPLING_HEAP_PROFILE_NODE_VTABLE);
        unique_ptr::<VectorSamplingHeapProfileNode, default_delete<VectorSamplingHeapProfileNode>>::destroy_4(
            &raw mut (*this).m_children,
        );
        unique_ptr::<CallFrame, default_delete<CallFrame>>::destroy::<(), (), ()>(&raw mut (*this).m_call_frame);
        ProtocolObject::<Self>::destroy(this as *mut ProtocolObject<Self>);
    }
}

rt::forward!(SamplingHeapProfileNode as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

impl SamplingHeapProfileNode {
    /// Defined below
    #[inline]
    pub unsafe fn set_call_frame(this: *mut Self, mut value: unique_ptr<CallFrame, default_delete<CallFrame>>) {
        let _value = rt::guard(&raw mut value);
        unique_ptr::<CallFrame, default_delete<CallFrame>>::assign_move::<(), (), ()>(
            &raw mut (*this).m_call_frame,
            &raw mut value,
        );
    }

    /// Defined below
    #[inline]
    pub unsafe fn set_self_size(this: *mut Self, value: f64) { (*this).m_self_size = value; }

    /// Defined below
    #[inline]
    pub unsafe fn set_id(this: *mut Self, value: i32) { (*this).m_id = value; }

    /// Defined below
    #[inline]
    pub unsafe fn set_children(
        this: *mut Self,
        mut value: unique_ptr<VectorSamplingHeapProfileNode, default_delete<VectorSamplingHeapProfileNode>>,
    ) {
        let _value = rt::guard(&raw mut value);
        unique_ptr::<VectorSamplingHeapProfileNode, default_delete<VectorSamplingHeapProfileNode>>::assign_move_vector(
            &raw mut (*this).m_children,
            &raw mut value,
        );
    }
}

impl SamplingHeapProfileNodeBuilder<2> {
    /// Defined below
    #[inline]
    pub unsafe fn set_self_size(this: *mut Self, value: f64) -> *mut SamplingHeapProfileNodeBuilder<6> {
        SamplingHeapProfileNode::set_self_size((*this).m_result.arrow(), value);
        Self::cast_state::<6>(this)
    }
}

impl SamplingHeapProfileNodeBuilder<22> {
    /// Defined below
    #[inline]
    pub unsafe fn set_id(this: *mut Self, value: i32) -> *mut SamplingHeapProfileNodeBuilder<30> {
        SamplingHeapProfileNode::set_id((*this).m_result.arrow(), value);
        Self::cast_state::<30>(this)
    }
}

impl SamplingHeapProfileNodeBuilder<6> {
    /// Defined below
    #[inline]
    pub unsafe fn set_children(
        this: *mut Self,
        mut value: unique_ptr<VectorSamplingHeapProfileNode, default_delete<VectorSamplingHeapProfileNode>>,
    ) -> *mut SamplingHeapProfileNodeBuilder<22> {
        let _value = rt::guard(&raw mut value);
        SamplingHeapProfileNode::set_children(
            (*this).m_result.arrow(),
            unique_ptr::<VectorSamplingHeapProfileNode, default_delete<VectorSamplingHeapProfileNode>>::new_move(
                &raw mut value,
            ),
        );
        Self::cast_state::<22>(this)
    }
}

impl SamplingHeapProfileNode {
    /// Defined below
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self {
            base: ProtocolObject::<Self>::new(),
            m_call_frame: unique_ptr::<CallFrame, default_delete<CallFrame>>::new(),
            m_self_size: 0.0,
            m_id: 0,
            m_children: unique_ptr::<VectorSamplingHeapProfileNode, default_delete<VectorSamplingHeapProfileNode>>::new(
            ),
        };
        this.base.base.vptr = rt::table!(SAMPLING_HEAP_PROFILE_NODE_VTABLE);
        this.m_self_size = 0.0;
        this.m_id = 0;
        this
    }
}

rt::forward!(SamplingHeapProfileNode as New: new() -> Self = Self::new);

impl SamplingHeapProfileSample {
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const SamplingHeapProfileSampleVtable)).delete)(this) }

    /// Defined below
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ProtocolObject::<Self>::destroy(this as *mut ProtocolObject<Self>); }
}

rt::forward!(SamplingHeapProfileSample as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

impl SamplingHeapProfileSample {
    /// Defined below
    #[inline]
    pub unsafe fn set_size(this: *mut Self, value: f64) { (*this).m_size = value; }

    /// Defined below
    #[inline]
    pub unsafe fn set_node_id(this: *mut Self, value: i32) { (*this).m_node_id = value; }

    /// Defined below
    #[inline]
    pub unsafe fn set_ordinal(this: *mut Self, value: f64) { (*this).m_ordinal = value; }
}

impl SamplingHeapProfileSampleBuilder<2> {
    /// Defined below
    #[inline]
    pub unsafe fn set_node_id(this: *mut Self, value: i32) -> *mut SamplingHeapProfileSampleBuilder<6> {
        SamplingHeapProfileSample::set_node_id((*this).m_result.arrow(), value);
        Self::cast_state::<6>(this)
    }
}

impl SamplingHeapProfileSampleBuilder<6> {
    /// Defined below
    #[inline]
    pub unsafe fn set_ordinal(this: *mut Self, value: f64) -> *mut SamplingHeapProfileSampleBuilder<14> {
        SamplingHeapProfileSample::set_ordinal((*this).m_result.arrow(), value);
        Self::cast_state::<14>(this)
    }
}

impl SamplingHeapProfileSample {
    /// Defined below
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: ProtocolObject::<Self>::new(), m_size: 0.0, m_node_id: 0, m_ordinal: 0.0 };
        this.base.base.vptr = rt::table!(SAMPLING_HEAP_PROFILE_SAMPLE_VTABLE);
        this.m_size = 0.0;
        this.m_node_id = 0;
        this.m_ordinal = 0.0;
        this
    }
}

rt::forward!(SamplingHeapProfileSample as New: new() -> Self = Self::new);

impl SamplingHeapProfile {
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const SamplingHeapProfileVtable)).delete)(this) }

    /// Defined below
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.base.vptr = rt::table!(SAMPLING_HEAP_PROFILE_VTABLE);
        unique_ptr::<VectorSamplingHeapProfileSample, default_delete<VectorSamplingHeapProfileSample>>::destroy_4(
            &raw mut (*this).m_samples,
        );
        unique_ptr::<SamplingHeapProfileNode, default_delete<SamplingHeapProfileNode>>::destroy::<(), (), ()>(
            &raw mut (*this).m_head,
        );
        ProtocolObject::<Self>::destroy(this as *mut ProtocolObject<Self>);
    }
}

rt::forward!(SamplingHeapProfile as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

impl SamplingHeapProfile {
    /// Defined below
    #[inline]
    pub unsafe fn set_head(
        this: *mut Self,
        mut value: unique_ptr<SamplingHeapProfileNode, default_delete<SamplingHeapProfileNode>>,
    ) {
        let _value = rt::guard(&raw mut value);
        unique_ptr::<SamplingHeapProfileNode, default_delete<SamplingHeapProfileNode>>::assign_move::<(), (), ()>(
            &raw mut (*this).m_head,
            &raw mut value,
        );
    }

    /// Defined below
    #[inline]
    pub unsafe fn set_samples(
        this: *mut Self,
        mut value: unique_ptr<VectorSamplingHeapProfileSample, default_delete<VectorSamplingHeapProfileSample>>,
    ) {
        let _value = rt::guard(&raw mut value);
        unique_ptr::<VectorSamplingHeapProfileSample, default_delete<VectorSamplingHeapProfileSample>>::assign_move_vector(&raw mut (*this).m_samples, &raw mut value);
    }
}

impl SamplingHeapProfileBuilder<2> {
    /// Defined below
    #[inline]
    pub unsafe fn set_samples(
        this: *mut Self,
        mut value: unique_ptr<VectorSamplingHeapProfileSample, default_delete<VectorSamplingHeapProfileSample>>,
    ) -> *mut SamplingHeapProfileBuilder<6> {
        let _value = rt::guard(&raw mut value);
        SamplingHeapProfile::set_samples(
            (*this).m_result.arrow(),
            unique_ptr::<VectorSamplingHeapProfileSample, default_delete<VectorSamplingHeapProfileSample>>::new_move(
                &raw mut value,
            ),
        );
        Self::cast_state::<6>(this)
    }
}

impl SamplingHeapProfile {
    /// Defined below
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self {
            base: ProtocolObject::<Self>::new(),
            m_head: unique_ptr::<SamplingHeapProfileNode, default_delete<SamplingHeapProfileNode>>::new(),
            m_samples:
                unique_ptr::<VectorSamplingHeapProfileSample, default_delete<VectorSamplingHeapProfileSample>>::new(),
        };
        this.base.base.vptr = rt::table!(SAMPLING_HEAP_PROFILE_VTABLE);
        this
    }
}

// ------------- Backend interface.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Backend {
    pub vptr: *const rt::Table,
}

impl Backend {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: rt::table!(BACKEND_VTABLE) } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CollectGarbageCallback {
    pub vptr: *const rt::Table,
}

impl CollectGarbageCallback {
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const CollectGarbageCallbackVtable)).delete)(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {}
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
    pub vptr: *const rt::Table,
}

impl TakeHeapSnapshotCallback {
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const TakeHeapSnapshotCallbackVtable)).delete)(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {}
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
    pub unsafe fn destroy(this: *mut Self) {}
}

impl CollectGarbageCallback {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: rt::table!(COLLECT_GARBAGE_CALLBACK_VTABLE) } }
}

pub static COLLECT_GARBAGE_CALLBACK_VTABLE: rt::Const<(rt::VTable<CollectGarbageCallbackVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: CollectGarbageCallbackVtable {
            send_success: |p0| rt::pure_virtual(),
            send_failure: |p0, p1| rt::pure_virtual(),
            fall_through: |p0| rt::pure_virtual(),
            destroy: CollectGarbageCallback::destroy,
            delete: |p0| unsafe {
                CollectGarbageCallback::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
        },
    },));

impl TakeHeapSnapshotCallback {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: rt::table!(TAKE_HEAP_SNAPSHOT_CALLBACK_VTABLE) } }
}

pub static TAKE_HEAP_SNAPSHOT_CALLBACK_VTABLE: rt::Const<(rt::VTable<TakeHeapSnapshotCallbackVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TakeHeapSnapshotCallbackVtable {
            send_success: |p0| rt::pure_virtual(),
            send_failure: |p0, p1| rt::pure_virtual(),
            fall_through: |p0| rt::pure_virtual(),
            destroy: TakeHeapSnapshotCallback::destroy,
            delete: |p0| unsafe {
                TakeHeapSnapshotCallback::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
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
    pub start_sampling: unsafe fn(*mut DispatchResponse, *mut Backend, optional<f64>, optional<f64>, u16, u16),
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
    type_info: std::ptr::null(),
    slots: BackendVtable {
        destroy: Backend::destroy,
        delete: |p0| unsafe {
            Backend::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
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

rt::forward!(CollectGarbageCallback as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);
rt::forward!(TakeHeapSnapshotCallback as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

// ------------- Frontend interface.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Frontend {
    pub frontend_channel: *mut FrontendChannel,
}

impl Frontend {
    #[inline]
    pub unsafe fn new(frontend_channel: *mut FrontendChannel) -> Self { Self { frontend_channel } }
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
    pub unsafe fn deserializer_descriptor() -> *const DeserializerDescriptor {
        if S_DESC_GUARD.begin() {
            DeserializerDescriptor::construct(
                S_DESC.start(),
                DESERIALIZER_DESCRIPTOR_FIELDS.p() as *const DeserializerDescriptorField,
                rt::len(DESERIALIZER_DESCRIPTOR_FIELDS.p()),
            );
            S_DESC_GUARD.end();
        }
        S_DESC.p()
    }
}

rt::forward!(SamplingHeapProfileNode as DeserializerDescriptor_2: deserializer_descriptor() -> *const DeserializerDescriptor = Self::deserializer_descriptor);

pub static DESERIALIZER_DESCRIPTOR_FIELDS: rt::Const<[DeserializerDescriptorField; 4]> = rt::Const::new([
    DeserializerDescriptorField {
        name: span::<i8, *const i8> { __data: c"callFrame".as_ptr(), __size: 9, _of: std::marker::PhantomData },
        is_optional: false,
        deserializer: Some(SamplingHeapProfileNodeDeserializerDescriptorClosure_3::__invoke),
    },
    DeserializerDescriptorField {
        name: span::<i8, *const i8> { __data: c"children".as_ptr(), __size: 8, _of: std::marker::PhantomData },
        is_optional: false,
        deserializer: Some(SamplingHeapProfileNodeDeserializerDescriptorClosure_4::__invoke),
    },
    DeserializerDescriptorField {
        name: span::<i8, *const i8> { __data: c"id".as_ptr(), __size: 2, _of: std::marker::PhantomData },
        is_optional: false,
        deserializer: Some(SamplingHeapProfileNodeDeserializerDescriptorClosure::__invoke),
    },
    DeserializerDescriptorField {
        name: span::<i8, *const i8> { __data: c"selfSize".as_ptr(), __size: 8, _of: std::marker::PhantomData },
        is_optional: false,
        deserializer: Some(SamplingHeapProfileNodeDeserializerDescriptorClosure_2::__invoke),
    },
]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SamplingHeapProfileNodeDeserializerDescriptorClosure_3 {
    pub _empty: u8,
}

impl SamplingHeapProfileNodeDeserializerDescriptorClosure_3 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraitsUniquePtr::<unique_ptr<CallFrame, default_delete<CallFrame>>>::deserialize_2(
            __state,
            &raw mut (*(__obj as *mut SamplingHeapProfileNode)).m_call_frame,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SamplingHeapProfileNodeDeserializerDescriptorClosure_4 {
    pub _empty: u8,
}

impl SamplingHeapProfileNodeDeserializerDescriptorClosure_4 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraitsUniquePtrVectorUniquePtr::<
            unique_ptr<VectorSamplingHeapProfileNode, default_delete<VectorSamplingHeapProfileNode>>,
        >::deserialize(__state, &raw mut (*(__obj as *mut SamplingHeapProfileNode)).m_children)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SamplingHeapProfileNodeDeserializerDescriptorClosure {
    pub _empty: u8,
}

impl SamplingHeapProfileNodeDeserializerDescriptorClosure {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraitsI32::deserialize(__state, &raw mut (*(__obj as *mut SamplingHeapProfileNode)).m_id)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SamplingHeapProfileNodeDeserializerDescriptorClosure_2 {
    pub _empty: u8,
}

impl SamplingHeapProfileNodeDeserializerDescriptorClosure_2 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraitsF64::deserialize(__state, &raw mut (*(__obj as *mut SamplingHeapProfileNode)).m_self_size)
    }
}

pub static S_DESC: rt::Late<DeserializerDescriptor> = rt::Late::zeroed();

pub static S_DESC_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl SamplingHeapProfileNode {
    pub unsafe fn append_serialized(this: *const Self, bytes: *mut vector<u8, allocator<u8>>) {
        rt::local!(serializer = ContainerSerializer::construct(bytes, encode_indefinite_length_map_start()));
        ContainerSerializer::add_field_unique_ptr::<CallFrame, ProtocolTypeTraits<CallFrame>>(
            serializer,
            make_span::<10>(rt::literal(b"callFrame\0")),
            (*this).m_call_frame,
        );
        ContainerSerializer::add_field::<f64, ProtocolTypeTraitsF64>(
            serializer,
            make_span::<9>(rt::literal(b"selfSize\0")),
            &raw const (*this).m_self_size,
        );
        ContainerSerializer::add_field::<i32, ProtocolTypeTraitsI32>(
            serializer,
            make_span::<3>(rt::literal(b"id\0")),
            &raw const (*this).m_id,
        );
        ContainerSerializer::add_field_unique_ptr::<
            VectorSamplingHeapProfileNode,
            ProtocolTypeTraitsVector<VectorSamplingHeapProfileNode>,
        >(serializer, make_span::<9>(rt::literal(b"children\0")), (*this).m_children);
        ContainerSerializer::encode_stop(serializer);
    }
}

rt::forward!(SamplingHeapProfileNode as AppendSerialized: append_serialized(this: *const Self, bytes: *mut vector<u8, allocator<u8>>) = Self::append_serialized);

impl SamplingHeapProfileSample {
    pub unsafe fn deserializer_descriptor() -> *const DeserializerDescriptor {
        if DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.begin() {
            DeserializerDescriptor::construct(
                DESERIALIZER_DESCRIPTOR_S_DESC.start(),
                SAMPLING_HEAP_PROFILE_SAMPLE_DESERIALIZER_DESCRIPTOR_FIELDS.p() as *const DeserializerDescriptorField,
                rt::len(SAMPLING_HEAP_PROFILE_SAMPLE_DESERIALIZER_DESCRIPTOR_FIELDS.p()),
            );
            DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.end();
        }
        DESERIALIZER_DESCRIPTOR_S_DESC.p()
    }
}

rt::forward!(SamplingHeapProfileSample as DeserializerDescriptor_2: deserializer_descriptor() -> *const DeserializerDescriptor = Self::deserializer_descriptor);

pub static SAMPLING_HEAP_PROFILE_SAMPLE_DESERIALIZER_DESCRIPTOR_FIELDS: rt::Const<[DeserializerDescriptorField; 3]> =
    rt::Const::new([
        DeserializerDescriptorField {
            name: span::<i8, *const i8> { __data: c"nodeId".as_ptr(), __size: 6, _of: std::marker::PhantomData },
            is_optional: false,
            deserializer: Some(SamplingHeapProfileSampleDeserializerDescriptorClosure::__invoke),
        },
        DeserializerDescriptorField {
            name: span::<i8, *const i8> { __data: c"ordinal".as_ptr(), __size: 7, _of: std::marker::PhantomData },
            is_optional: false,
            deserializer: Some(SamplingHeapProfileSampleDeserializerDescriptorClosure_2::__invoke),
        },
        DeserializerDescriptorField {
            name: span::<i8, *const i8> { __data: c"size".as_ptr(), __size: 4, _of: std::marker::PhantomData },
            is_optional: false,
            deserializer: Some(SamplingHeapProfileSampleDeserializerDescriptorClosure_3::__invoke),
        },
    ]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SamplingHeapProfileSampleDeserializerDescriptorClosure {
    pub _empty: u8,
}

impl SamplingHeapProfileSampleDeserializerDescriptorClosure {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraitsI32::deserialize(__state, &raw mut (*(__obj as *mut SamplingHeapProfileSample)).m_node_id)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SamplingHeapProfileSampleDeserializerDescriptorClosure_2 {
    pub _empty: u8,
}

impl SamplingHeapProfileSampleDeserializerDescriptorClosure_2 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraitsF64::deserialize(__state, &raw mut (*(__obj as *mut SamplingHeapProfileSample)).m_ordinal)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SamplingHeapProfileSampleDeserializerDescriptorClosure_3 {
    pub _empty: u8,
}

impl SamplingHeapProfileSampleDeserializerDescriptorClosure_3 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraitsF64::deserialize(__state, &raw mut (*(__obj as *mut SamplingHeapProfileSample)).m_size)
    }
}

pub static DESERIALIZER_DESCRIPTOR_S_DESC: rt::Late<DeserializerDescriptor> = rt::Late::zeroed();

pub static DESERIALIZER_DESCRIPTOR_S_DESC_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl SamplingHeapProfileSample {
    pub unsafe fn append_serialized(this: *const Self, bytes: *mut vector<u8, allocator<u8>>) {
        rt::local!(serializer = ContainerSerializer::construct(bytes, encode_indefinite_length_map_start()));
        ContainerSerializer::add_field::<f64, ProtocolTypeTraitsF64>(
            serializer,
            make_span::<5>(rt::literal(b"size\0")),
            &raw const (*this).m_size,
        );
        ContainerSerializer::add_field::<i32, ProtocolTypeTraitsI32>(
            serializer,
            make_span::<7>(rt::literal(b"nodeId\0")),
            &raw const (*this).m_node_id,
        );
        ContainerSerializer::add_field::<f64, ProtocolTypeTraitsF64>(
            serializer,
            make_span::<8>(rt::literal(b"ordinal\0")),
            &raw const (*this).m_ordinal,
        );
        ContainerSerializer::encode_stop(serializer);
    }
}

rt::forward!(SamplingHeapProfileSample as AppendSerialized: append_serialized(this: *const Self, bytes: *mut vector<u8, allocator<u8>>) = Self::append_serialized);

impl SamplingHeapProfile {
    pub unsafe fn deserializer_descriptor() -> *const DeserializerDescriptor {
        if SAMPLING_HEAP_PROFILE_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.begin() {
            DeserializerDescriptor::construct(
                SAMPLING_HEAP_PROFILE_DESERIALIZER_DESCRIPTOR_S_DESC.start(),
                SAMPLING_HEAP_PROFILE_DESERIALIZER_DESCRIPTOR_FIELDS.p() as *const DeserializerDescriptorField,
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
            name: span::<i8, *const i8> { __data: c"head".as_ptr(), __size: 4, _of: std::marker::PhantomData },
            is_optional: false,
            deserializer: Some(SamplingHeapProfileDeserializerDescriptorClosure::__invoke),
        },
        DeserializerDescriptorField {
            name: span::<i8, *const i8> { __data: c"samples".as_ptr(), __size: 7, _of: std::marker::PhantomData },
            is_optional: false,
            deserializer: Some(SamplingHeapProfileDeserializerDescriptorClosure_2::__invoke),
        },
    ]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SamplingHeapProfileDeserializerDescriptorClosure {
    pub _empty: u8,
}

impl SamplingHeapProfileDeserializerDescriptorClosure {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraitsUniquePtr::<unique_ptr<SamplingHeapProfileNode, default_delete<SamplingHeapProfileNode>>>::deserialize(__state, &raw mut (*(__obj as *mut SamplingHeapProfile)).m_head)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SamplingHeapProfileDeserializerDescriptorClosure_2 {
    pub _empty: u8,
}

impl SamplingHeapProfileDeserializerDescriptorClosure_2 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraitsUniquePtrVectorUniquePtr::<
            unique_ptr<VectorSamplingHeapProfileSample, default_delete<VectorSamplingHeapProfileSample>>,
        >::deserialize(__state, &raw mut (*(__obj as *mut SamplingHeapProfile)).m_samples)
    }
}

pub static SAMPLING_HEAP_PROFILE_DESERIALIZER_DESCRIPTOR_S_DESC: rt::Late<DeserializerDescriptor> = rt::Late::zeroed();

pub static SAMPLING_HEAP_PROFILE_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl SamplingHeapProfile {
    pub unsafe fn append_serialized(this: *const Self, bytes: *mut vector<u8, allocator<u8>>) {
        rt::local!(serializer = ContainerSerializer::construct(bytes, encode_indefinite_length_map_start()));
        ContainerSerializer::add_field_unique_ptr::<SamplingHeapProfileNode, ProtocolTypeTraits<SamplingHeapProfileNode>>(
            serializer,
            make_span::<5>(rt::literal(b"head\0")),
            (*this).m_head,
        );
        ContainerSerializer::add_field_unique_ptr::<
            VectorSamplingHeapProfileSample,
            ProtocolTypeTraitsVector<VectorSamplingHeapProfileSample>,
        >(serializer, make_span::<8>(rt::literal(b"samples\0")), (*this).m_samples);
        ContainerSerializer::encode_stop(serializer);
    }
}

rt::forward!(SamplingHeapProfile as AppendSerialized: append_serialized(this: *const Self, bytes: *mut vector<u8, allocator<u8>>) = Self::append_serialized);

impl Frontend {
    // ------------- Enum values from params.

    // ------------- Frontend notifications.

    pub unsafe fn add_heap_snapshot_chunk(this: *mut Self, chunk: *const String16) {
        if (*this).frontend_channel.is_null() {
            return;
        }
        rt::object!(serializer = ObjectSerializer::construct());
        ObjectSerializer::add_field::<*const String16, String16, ProtocolTypeTraitsString16>(
            serializer,
            make_span::<6>(rt::literal(b"chunk\0")),
            chunk,
        );
        FrontendChannel::send_protocol_notification(
            (*this).frontend_channel,
            create_notification(c"HeapProfiler.addHeapSnapshotChunk".as_ptr(), ObjectSerializer::finish(serializer)),
        );
    }

    pub unsafe fn heap_stats_update(this: *mut Self, mut stats_update: UniquePtrI32VectorDefaultDelete) {
        let _stats_update = rt::guard(&raw mut stats_update);
        if (*this).frontend_channel.is_null() {
            return;
        }
        rt::object!(serializer = ObjectSerializer::construct());
        ObjectSerializer::add_field::<
            UniquePtrI32VectorDefaultDelete,
            vector<i32, allocator<i32>>,
            ProtocolTypeTraitsVector<vector<i32, allocator<i32>>>,
        >(serializer, make_span::<12>(rt::literal(b"statsUpdate\0")), stats_update);
        FrontendChannel::send_protocol_notification(
            (*this).frontend_channel,
            create_notification(c"HeapProfiler.heapStatsUpdate".as_ptr(), ObjectSerializer::finish(serializer)),
        );
    }

    pub unsafe fn last_seen_object_id(this: *mut Self, last_seen_object_id: i32, timestamp: f64) {
        if (*this).frontend_channel.is_null() {
            return;
        }
        rt::object!(serializer = ObjectSerializer::construct());
        ObjectSerializer::add_field_2::<i32, ProtocolTypeTraitsI32>(
            serializer,
            make_span::<17>(rt::literal(b"lastSeenObjectId\0")),
            &raw const last_seen_object_id,
        );
        ObjectSerializer::add_field_2::<f64, ProtocolTypeTraitsF64>(
            serializer,
            make_span::<10>(rt::literal(b"timestamp\0")),
            &raw const timestamp,
        );
        FrontendChannel::send_protocol_notification(
            (*this).frontend_channel,
            create_notification(c"HeapProfiler.lastSeenObjectId".as_ptr(), ObjectSerializer::finish(serializer)),
        );
    }

    pub unsafe fn report_heap_snapshot_progress(this: *mut Self, done: i32, total: i32, finished: optional<bool>) {
        if (*this).frontend_channel.is_null() {
            return;
        }
        rt::object!(serializer = ObjectSerializer::construct());
        ObjectSerializer::add_field_2::<i32, ProtocolTypeTraitsI32>(
            serializer,
            make_span::<5>(rt::literal(b"done\0")),
            &raw const done,
        );
        ObjectSerializer::add_field_2::<i32, ProtocolTypeTraitsI32>(
            serializer,
            make_span::<6>(rt::literal(b"total\0")),
            &raw const total,
        );
        ObjectSerializer::add_field_optional::<bool, ProtocolTypeTraitsBool>(
            serializer,
            make_span::<9>(rt::literal(b"finished\0")),
            &raw const finished,
        );
        FrontendChannel::send_protocol_notification(
            (*this).frontend_channel,
            create_notification(
                c"HeapProfiler.reportHeapSnapshotProgress".as_ptr(),
                ObjectSerializer::finish(serializer),
            ),
        );
    }

    pub unsafe fn reset_profiles(this: *mut Self) {
        if (*this).frontend_channel.is_null() {
            return;
        }
        FrontendChannel::send_protocol_notification(
            (*this).frontend_channel,
            create_notification(
                c"HeapProfiler.resetProfiles".as_ptr(),
                unique_ptr::<Serializable, default_delete<Serializable>>::from_mutrtcvoid(std::ptr::null_mut::<
                    rt::c_void,
                >()),
            ),
        );
    }

    pub unsafe fn flush(this: *mut Self) { FrontendChannel::flush_protocol_notifications((*this).frontend_channel); }

    pub unsafe fn send_raw_notification(
        this: *mut Self,
        mut notification: unique_ptr<Serializable, default_delete<Serializable>>,
    ) {
        let _notification = rt::guard(&raw mut notification);
        FrontendChannel::send_protocol_notification(
            (*this).frontend_channel,
            unique_ptr::<Serializable, default_delete<Serializable>>::new_move(&raw mut notification),
        );
    }
}

// --------------------- Dispatcher.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DomainDispatcherImpl {
    pub base: DomainDispatcher,
    pub m_backend: *mut Backend,
}

impl DomainDispatcherImpl {
    #[inline]
    pub unsafe fn construct(this: *mut Self, frontend_channel: *mut FrontendChannel, backend: *mut Backend) {
        DomainDispatcher::construct(this as *mut DomainDispatcher, frontend_channel);
        (*this).base.vptr = rt::table!(DOMAIN_DISPATCHER_IMPL_VTABLE);
        (*this).m_backend = backend;
    }

    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const DomainDispatcherImplVtable)).delete)(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { DomainDispatcher::destroy(this as *mut DomainDispatcher); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DomainDispatcherImplVtable {
    pub destroy: unsafe fn(*mut DomainDispatcherImpl),
    pub delete: unsafe fn(*mut DomainDispatcherImpl),
    pub dispatch: unsafe fn(*mut DomainDispatcherImpl, span<u8, *const u8>, *mut Dispatchable) -> bool,
}

pub static DOMAIN_DISPATCHER_IMPL_VTABLE: rt::Const<(rt::VTable<DomainDispatcherImplVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: DomainDispatcherImplVtable {
            destroy: DomainDispatcherImpl::destroy,
            delete: |p0| unsafe {
                DomainDispatcherImpl::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            dispatch: DomainDispatcherImpl::dispatch,
        },
    },));

rt::forward!(DomainDispatcherImpl as ConstructWithFrontendChannel<Backend>: construct(this: *mut Self, frontend_channel: *mut FrontendChannel, backend: *mut Backend) = Self::construct);
rt::forward!(DomainDispatcherImpl as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

/// This helper method with a static map of command methods (instance methods
/// of DomainDispatcherImpl declared just above) by their name is used immediately below,
/// in the DomainDispatcherImpl::dispatch method.
pub unsafe fn command_by_name(command_name: span<u8, *const u8>) -> rt::MemberFn {
    if COMMAND_BY_NAME_COMMANDS_GUARD.begin() {
        let commands = rt::new_at(
            rt::operator_new(size_of::<VectorU8Pair>()) as *mut VectorU8Pair,
            VectorU8Pair::from_initializer_list_initializer_list_5(InitializerListU8::of(&[
                pair::<span<u8, *const u8>, rt::MemberFn>::with_u1_2(
                    span_from(c"addInspectedHeapObject".as_ptr()),
                    &mut rt::MemberFn::new(
                        DomainDispatcherImpl::add_inspected_heap_object
                            as unsafe fn(*mut DomainDispatcherImpl, *mut Dispatchable),
                    ),
                ),
                pair::<span<u8, *const u8>, rt::MemberFn>::with_u1_2(
                    span_from(c"collectGarbage".as_ptr()),
                    &mut rt::MemberFn::new(
                        DomainDispatcherImpl::collect_garbage
                            as unsafe fn(*mut DomainDispatcherImpl, *mut Dispatchable),
                    ),
                ),
                pair::<span<u8, *const u8>, rt::MemberFn>::with_u1_2(
                    span_from(c"disable".as_ptr()),
                    &mut rt::MemberFn::new(
                        DomainDispatcherImpl::disable as unsafe fn(*mut DomainDispatcherImpl, *mut Dispatchable),
                    ),
                ),
                pair::<span<u8, *const u8>, rt::MemberFn>::with_u1_2(
                    span_from(c"enable".as_ptr()),
                    &mut rt::MemberFn::new(
                        DomainDispatcherImpl::enable as unsafe fn(*mut DomainDispatcherImpl, *mut Dispatchable),
                    ),
                ),
                pair::<span<u8, *const u8>, rt::MemberFn>::with_u1_2(
                    span_from(c"getHeapObjectId".as_ptr()),
                    &mut rt::MemberFn::new(
                        DomainDispatcherImpl::get_heap_object_id
                            as unsafe fn(*mut DomainDispatcherImpl, *mut Dispatchable),
                    ),
                ),
                pair::<span<u8, *const u8>, rt::MemberFn>::with_u1_2(
                    span_from(c"getObjectByHeapObjectId".as_ptr()),
                    &mut rt::MemberFn::new(
                        DomainDispatcherImpl::get_object_by_heap_object_id
                            as unsafe fn(*mut DomainDispatcherImpl, *mut Dispatchable),
                    ),
                ),
                pair::<span<u8, *const u8>, rt::MemberFn>::with_u1_2(
                    span_from(c"getSamplingProfile".as_ptr()),
                    &mut rt::MemberFn::new(
                        DomainDispatcherImpl::get_sampling_profile
                            as unsafe fn(*mut DomainDispatcherImpl, *mut Dispatchable),
                    ),
                ),
                pair::<span<u8, *const u8>, rt::MemberFn>::with_u1_2(
                    span_from(c"startSampling".as_ptr()),
                    &mut rt::MemberFn::new(
                        DomainDispatcherImpl::start_sampling as unsafe fn(*mut DomainDispatcherImpl, *mut Dispatchable),
                    ),
                ),
                pair::<span<u8, *const u8>, rt::MemberFn>::with_u1_2(
                    span_from(c"startTrackingHeapObjects".as_ptr()),
                    &mut rt::MemberFn::new(
                        DomainDispatcherImpl::start_tracking_heap_objects
                            as unsafe fn(*mut DomainDispatcherImpl, *mut Dispatchable),
                    ),
                ),
                pair::<span<u8, *const u8>, rt::MemberFn>::with_u1_2(
                    span_from(c"stopSampling".as_ptr()),
                    &mut rt::MemberFn::new(
                        DomainDispatcherImpl::stop_sampling as unsafe fn(*mut DomainDispatcherImpl, *mut Dispatchable),
                    ),
                ),
                pair::<span<u8, *const u8>, rt::MemberFn>::with_u1_2(
                    span_from(c"stopTrackingHeapObjects".as_ptr()),
                    &mut rt::MemberFn::new(
                        DomainDispatcherImpl::stop_tracking_heap_objects
                            as unsafe fn(*mut DomainDispatcherImpl, *mut Dispatchable),
                    ),
                ),
                pair::<span<u8, *const u8>, rt::MemberFn>::with_u1_2(
                    span_from(c"takeHeapSnapshot".as_ptr()),
                    &mut rt::MemberFn::new(
                        DomainDispatcherImpl::take_heap_snapshot
                            as unsafe fn(*mut DomainDispatcherImpl, *mut Dispatchable),
                    ),
                ),
            ])),
        );
        *COMMAND_BY_NAME_COMMANDS.p() = commands;
        COMMAND_BY_NAME_COMMANDS_GUARD.end();
    }
    find_by_first_with_default_value_member_3(*COMMAND_BY_NAME_COMMANDS.p(), command_name, rt::zeroed!(rt::MemberFn))
}

pub static COMMAND_BY_NAME_COMMANDS: rt::Global<*mut VectorU8Pair> = rt::Global::zeroed();

pub static COMMAND_BY_NAME_COMMANDS_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl DomainDispatcherImpl {
    pub unsafe fn dispatch(
        this: *mut Self,
        command_name: span<u8, *const u8>,
        dispatchable: *mut Dispatchable,
    ) -> bool {
        let handler = command_by_name(command_name);
        if handler.is_none() {
            return false;
        }
        handler.get::<unsafe fn(*mut Self, *mut Dispatchable), _>(this)(handler.adjust(this), dispatchable);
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
    pub unsafe fn destroy(this: *mut Self) { String16::destroy(&raw mut (*this).heap_object_id); }
}

impl rt::Destroy for AddInspectedHeapObjectParams {
    #[inline(always)]
    unsafe fn destroy(this: *mut AddInspectedHeapObjectParams) { AddInspectedHeapObjectParams::destroy(this) }
}

impl AddInspectedHeapObjectParams {
    pub unsafe fn deserializer_descriptor() -> *const DeserializerDescriptor {
        if ADD_INSPECTED_HEAP_OBJECT_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.begin() {
            DeserializerDescriptor::construct(
                ADD_INSPECTED_HEAP_OBJECT_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC.start(),
                ADD_INSPECTED_HEAP_OBJECT_PARAMS_DESERIALIZER_DESCRIPTOR_FIELDS.p()
                    as *const DeserializerDescriptorField,
                rt::len(ADD_INSPECTED_HEAP_OBJECT_PARAMS_DESERIALIZER_DESCRIPTOR_FIELDS.p()),
            );
            ADD_INSPECTED_HEAP_OBJECT_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.end();
        }
        ADD_INSPECTED_HEAP_OBJECT_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC.p()
    }
}

rt::forward!(AddInspectedHeapObjectParams as DeserializerDescriptor_2: deserializer_descriptor() -> *const DeserializerDescriptor = Self::deserializer_descriptor);

pub static ADD_INSPECTED_HEAP_OBJECT_PARAMS_DESERIALIZER_DESCRIPTOR_FIELDS: rt::Const<
    [DeserializerDescriptorField; 1],
> = rt::Const::new([DeserializerDescriptorField {
    name: span::<i8, *const i8> { __data: c"heapObjectId".as_ptr(), __size: 12, _of: std::marker::PhantomData },
    is_optional: false,
    deserializer: Some(AddInspectedHeapObjectParamsDeserializerDescriptorClosure::__invoke),
}]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AddInspectedHeapObjectParamsDeserializerDescriptorClosure {
    pub _empty: u8,
}

impl AddInspectedHeapObjectParamsDeserializerDescriptorClosure {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraitsString16::deserialize(
            __state,
            &raw mut (*(__obj as *mut AddInspectedHeapObjectParams)).heap_object_id,
        )
    }
}

pub static ADD_INSPECTED_HEAP_OBJECT_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC: rt::Late<DeserializerDescriptor> =
    rt::Late::zeroed();

pub static ADD_INSPECTED_HEAP_OBJECT_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD: rt::StaticGuard =
    rt::StaticGuard::new();

impl DomainDispatcherImpl {
    pub unsafe fn add_inspected_heap_object(this: *mut Self, dispatchable: *mut Dispatchable) {
        // Prepare input parameters.
        rt::local!(deserializer, DeserializerState);
        DeferredMessage::make_deserializer(
            deserializer,
            rt::scoped(DeferredMessage::from_span(Dispatchable::params(dispatchable))).0.arrow(),
        );
        let _deserializer = rt::guard(deserializer);
        rt::scoped!(AddInspectedHeapObjectParams, params = AddInspectedHeapObjectParams::new());
        if !DeserializableProtocolObject::<AddInspectedHeapObjectParams>::deserialize_with_value(
            deserializer,
            &raw mut params,
        ) {
            DomainDispatcher::report_invalid_params(this as *mut DomainDispatcher, dispatchable, deserializer);
            return;
        }
        rt::scoped!(unique_ptr<WeakPtr, default_delete<WeakPtr>>, weak = DomainDispatcher::weak_ptr(this as *mut DomainDispatcher));
        rt::local!(response, DispatchResponse);
        V8HeapProfilerAgentImpl::add_inspected_heap_object(
            response,
            (*this).m_backend as *mut V8HeapProfilerAgentImpl,
            &raw const params.heap_object_id,
        );
        let _response = rt::guard(response);
        if DispatchResponse::is_fall_through(response) {
            Dispatchable::dispatch_fall_through(dispatchable, DispatchResponse::message(response));
            return;
        }
        if !WeakPtr::get(weak.arrow()).is_null() {
            DomainDispatcher::send_response(
                WeakPtr::get(weak.arrow()),
                Dispatchable::call_id(dispatchable),
                response,
                unique_ptr::<Serializable, default_delete<Serializable>>::from_mutrtcvoid(std::ptr::null_mut::<
                    rt::c_void,
                >()),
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

impl CollectGarbageCallbackImpl {
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) {
        ((**(this as *const *const CollectGarbageCallbackImplVtable)).delete)(this)
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        DomainDispatcherCallback::destroy(rt::base_after::<CollectGarbageCallback, _, _>(this));
        CollectGarbageCallback::destroy(this as *mut CollectGarbageCallback);
    }
}

rt::forward!(CollectGarbageCallbackImpl as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

impl CollectGarbageCallbackImpl {
    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        mut backend_impl: unique_ptr<WeakPtr, default_delete<WeakPtr>>,
        dispatchable: *mut Dispatchable,
    ) {
        let _backend_impl = rt::guard(&raw mut backend_impl);
        *(this as *mut CollectGarbageCallback) = CollectGarbageCallback::new();
        DomainDispatcherCallback::construct(
            rt::base_after::<CollectGarbageCallback, _, _>(this),
            unique_ptr::<WeakPtr, default_delete<WeakPtr>>::new_move(&raw mut backend_impl),
            dispatchable,
        );
        (*this).base_collect_garbage_callback.vptr = rt::table!(COLLECT_GARBAGE_CALLBACK_IMPL_VTABLE);
        (*this).base_callback.vptr = rt::table!(COLLECT_GARBAGE_CALLBACK_IMPL_VTABLE, 1);
    }

    #[inline]
    pub unsafe fn send_success(this: *mut Self) {
        rt::object!(serializer = ObjectSerializer::construct());
        {
            rt::temp!(t, DispatchResponse);
            DomainDispatcherCallback::send_if_active(
                rt::base_after::<CollectGarbageCallback, _, _>(this),
                ObjectSerializer::finish(serializer),
                {
                    DispatchResponse::success(t.p());
                    t.live()
                },
            );
        }
    }

    #[inline]
    pub unsafe fn fall_through(this: *mut Self) {
        DomainDispatcherCallback::fall_through_if_active(rt::base_after::<CollectGarbageCallback, _, _>(this));
    }

    #[inline]
    pub unsafe fn send_failure(this: *mut Self, response: *const DispatchResponse) {
        DomainDispatcherCallback::send_if_active(
            rt::base_after::<CollectGarbageCallback, _, _>(this),
            unique_ptr::<Serializable, default_delete<Serializable>>::from_mutrtcvoid(
                std::ptr::null_mut::<rt::c_void>(),
            ),
            response,
        );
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
        type_info: std::ptr::null(),
        slots: CollectGarbageCallbackImplVtable {
            send_success: CollectGarbageCallbackImpl::send_success,
            send_failure: CollectGarbageCallbackImpl::send_failure,
            fall_through: CollectGarbageCallbackImpl::fall_through,
            destroy: CollectGarbageCallbackImpl::destroy,
            delete: |p0| unsafe {
                CollectGarbageCallbackImpl::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(CollectGarbageCallbackImpl, base_callback) as isize),
        type_info: std::ptr::null(),
        slots: DomainDispatcherCallbackVtable {
            destroy: |p0| unsafe {
                CollectGarbageCallbackImpl::destroy(
                    (p0 as *mut u8).sub(offset_of!(CollectGarbageCallbackImpl, base_callback))
                        as *mut CollectGarbageCallbackImpl,
                )
            },
            delete: |p0| unsafe {
                CollectGarbageCallbackImpl::destroy(
                    (p0 as *mut u8).sub(offset_of!(CollectGarbageCallbackImpl, base_callback))
                        as *mut CollectGarbageCallbackImpl,
                );
                rt::operator_delete(
                    (p0 as *mut u8).sub(offset_of!(CollectGarbageCallbackImpl, base_callback)) as *mut rt::c_void
                );
            },
        },
    },
));

rt::forward!(CollectGarbageCallbackImpl as ConstructWithBackendImpl: construct(this: *mut Self, backend_impl: unique_ptr<WeakPtr, default_delete<WeakPtr>>, dispatchable: *mut Dispatchable) = Self::construct);

impl DomainDispatcherImpl {
    pub unsafe fn collect_garbage(this: *mut Self, dispatchable: *mut Dispatchable) {
        // Prepare input parameters.

        V8HeapProfilerAgentImpl::collect_garbage(
            (*this).m_backend as *mut V8HeapProfilerAgentImpl,
            unique_ptr::<CollectGarbageCallback, default_delete<CollectGarbageCallback>>::from_unique_ptr::<
                unique_ptr<CollectGarbageCallbackImpl, default_delete<CollectGarbageCallbackImpl>>,
                CollectGarbageCallbackImpl,
            >(
                &mut rt::scoped(make_unique_with_args_dispatchable::<CollectGarbageCallbackImpl>(
                    &mut rt::scoped(DomainDispatcher::weak_ptr(this as *mut DomainDispatcher)).0,
                    dispatchable,
                ))
                .0,
            ),
        );
    }

    pub unsafe fn disable(this: *mut Self, dispatchable: *mut Dispatchable) {
        // Prepare input parameters.

        rt::scoped!(unique_ptr<WeakPtr, default_delete<WeakPtr>>, weak = DomainDispatcher::weak_ptr(this as *mut DomainDispatcher));
        rt::local!(response, DispatchResponse);
        V8HeapProfilerAgentImpl::disable(response, (*this).m_backend as *mut V8HeapProfilerAgentImpl);
        let _response = rt::guard(response);
        if DispatchResponse::is_fall_through(response) {
            Dispatchable::dispatch_fall_through(dispatchable, DispatchResponse::message(response));
            return;
        }
        if !WeakPtr::get(weak.arrow()).is_null() {
            DomainDispatcher::send_response(
                WeakPtr::get(weak.arrow()),
                Dispatchable::call_id(dispatchable),
                response,
                unique_ptr::<Serializable, default_delete<Serializable>>::from_mutrtcvoid(std::ptr::null_mut::<
                    rt::c_void,
                >()),
            );
        }
    }

    pub unsafe fn enable(this: *mut Self, dispatchable: *mut Dispatchable) {
        // Prepare input parameters.

        rt::scoped!(unique_ptr<WeakPtr, default_delete<WeakPtr>>, weak = DomainDispatcher::weak_ptr(this as *mut DomainDispatcher));
        rt::local!(response, DispatchResponse);
        V8HeapProfilerAgentImpl::enable(response, (*this).m_backend as *mut V8HeapProfilerAgentImpl);
        let _response = rt::guard(response);
        if DispatchResponse::is_fall_through(response) {
            Dispatchable::dispatch_fall_through(dispatchable, DispatchResponse::message(response));
            return;
        }
        if !WeakPtr::get(weak.arrow()).is_null() {
            DomainDispatcher::send_response(
                WeakPtr::get(weak.arrow()),
                Dispatchable::call_id(dispatchable),
                response,
                unique_ptr::<Serializable, default_delete<Serializable>>::from_mutrtcvoid(std::ptr::null_mut::<
                    rt::c_void,
                >()),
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
    pub unsafe fn destroy(this: *mut Self) { String16::destroy(&raw mut (*this).object_id); }
}

impl rt::Destroy for GetHeapObjectIdParams {
    #[inline(always)]
    unsafe fn destroy(this: *mut GetHeapObjectIdParams) { GetHeapObjectIdParams::destroy(this) }
}

impl GetHeapObjectIdParams {
    pub unsafe fn deserializer_descriptor() -> *const DeserializerDescriptor {
        if GET_HEAP_OBJECT_ID_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.begin() {
            DeserializerDescriptor::construct(
                GET_HEAP_OBJECT_ID_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC.start(),
                GET_HEAP_OBJECT_ID_PARAMS_DESERIALIZER_DESCRIPTOR_FIELDS.p() as *const DeserializerDescriptorField,
                rt::len(GET_HEAP_OBJECT_ID_PARAMS_DESERIALIZER_DESCRIPTOR_FIELDS.p()),
            );
            GET_HEAP_OBJECT_ID_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.end();
        }
        GET_HEAP_OBJECT_ID_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC.p()
    }
}

rt::forward!(GetHeapObjectIdParams as DeserializerDescriptor_2: deserializer_descriptor() -> *const DeserializerDescriptor = Self::deserializer_descriptor);

pub static GET_HEAP_OBJECT_ID_PARAMS_DESERIALIZER_DESCRIPTOR_FIELDS: rt::Const<[DeserializerDescriptorField; 1]> =
    rt::Const::new([DeserializerDescriptorField {
        name: span::<i8, *const i8> { __data: c"objectId".as_ptr(), __size: 8, _of: std::marker::PhantomData },
        is_optional: false,
        deserializer: Some(GetHeapObjectIdParamsDeserializerDescriptorClosure::__invoke),
    }]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GetHeapObjectIdParamsDeserializerDescriptorClosure {
    pub _empty: u8,
}

impl GetHeapObjectIdParamsDeserializerDescriptorClosure {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraitsString16::deserialize(__state, &raw mut (*(__obj as *mut GetHeapObjectIdParams)).object_id)
    }
}

pub static GET_HEAP_OBJECT_ID_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC: rt::Late<DeserializerDescriptor> =
    rt::Late::zeroed();

pub static GET_HEAP_OBJECT_ID_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl DomainDispatcherImpl {
    pub unsafe fn get_heap_object_id(this: *mut Self, dispatchable: *mut Dispatchable) {
        // Prepare input parameters.
        rt::local!(deserializer, DeserializerState);
        DeferredMessage::make_deserializer(
            deserializer,
            rt::scoped(DeferredMessage::from_span(Dispatchable::params(dispatchable))).0.arrow(),
        );
        let _deserializer = rt::guard(deserializer);
        rt::scoped!(GetHeapObjectIdParams, params = GetHeapObjectIdParams::new());
        if !DeserializableProtocolObject::<GetHeapObjectIdParams>::deserialize_with_value(deserializer, &raw mut params)
        {
            DomainDispatcher::report_invalid_params(this as *mut DomainDispatcher, dispatchable, deserializer);
            return;
        }
        // Declare output parameters.
        rt::scoped!(String16, out_heap_snapshot_object_id = String16::new());
        rt::scoped!(unique_ptr<WeakPtr, default_delete<WeakPtr>>, weak = DomainDispatcher::weak_ptr(this as *mut DomainDispatcher));
        rt::local!(response, DispatchResponse);
        V8HeapProfilerAgentImpl::get_heap_object_id(
            response,
            (*this).m_backend as *mut V8HeapProfilerAgentImpl,
            &raw const params.object_id,
            &raw mut out_heap_snapshot_object_id,
        );
        let _response = rt::guard(response);
        if DispatchResponse::is_fall_through(response) {
            Dispatchable::dispatch_fall_through(dispatchable, DispatchResponse::message(response));
            return;
        }
        if !WeakPtr::get(weak.arrow()).is_null() {
            rt::scoped!(unique_ptr<Serializable, default_delete<Serializable>>, result = unique_ptr::<Serializable, default_delete<Serializable>>::new());
            if DispatchResponse::is_success(response) {
                rt::object!(serializer = ObjectSerializer::construct());
                ObjectSerializer::add_field::<*const String16, String16, ProtocolTypeTraitsString16>(
                    serializer,
                    make_span::<21>(rt::literal(b"heapSnapshotObjectId\0")),
                    &raw const out_heap_snapshot_object_id,
                );
                unique_ptr::<Serializable, default_delete<Serializable>>::assign_move::<(), (), ()>(
                    &raw mut result,
                    &mut rt::scoped(ObjectSerializer::finish(serializer)).0,
                );
            } else {
                unique_ptr::<Serializable, default_delete<Serializable>>::assign_move::<(), (), ()>(
                    &raw mut result,
                    &mut rt::scoped(Serializable::from(&mut rt::scoped(vector::<u8, allocator<u8>>::new()).0)).0,
                );
            }
            DomainDispatcher::send_response(
                WeakPtr::get(weak.arrow()),
                Dispatchable::call_id(dispatchable),
                response,
                unique_ptr::<Serializable, default_delete<Serializable>>::new_move(&raw mut result),
            );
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
    pub unsafe fn destroy(this: *mut Self) {
        OptionalString16::destroy(&raw mut (*this).object_group);
        String16::destroy(&raw mut (*this).object_id);
    }
}

impl rt::Destroy for GetObjectByHeapObjectIdParams {
    #[inline(always)]
    unsafe fn destroy(this: *mut GetObjectByHeapObjectIdParams) { GetObjectByHeapObjectIdParams::destroy(this) }
}

impl GetObjectByHeapObjectIdParams {
    pub unsafe fn deserializer_descriptor() -> *const DeserializerDescriptor {
        if GET_OBJECT_BY_HEAP_OBJECT_ID_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.begin() {
            DeserializerDescriptor::construct(
                GET_OBJECT_BY_HEAP_OBJECT_ID_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC.start(),
                GET_OBJECT_BY_HEAP_OBJECT_ID_PARAMS_DESERIALIZER_DESCRIPTOR_FIELDS.p()
                    as *const DeserializerDescriptorField,
                rt::len(GET_OBJECT_BY_HEAP_OBJECT_ID_PARAMS_DESERIALIZER_DESCRIPTOR_FIELDS.p()),
            );
            GET_OBJECT_BY_HEAP_OBJECT_ID_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.end();
        }
        GET_OBJECT_BY_HEAP_OBJECT_ID_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC.p()
    }
}

rt::forward!(GetObjectByHeapObjectIdParams as DeserializerDescriptor_2: deserializer_descriptor() -> *const DeserializerDescriptor = Self::deserializer_descriptor);

pub static GET_OBJECT_BY_HEAP_OBJECT_ID_PARAMS_DESERIALIZER_DESCRIPTOR_FIELDS: rt::Const<
    [DeserializerDescriptorField; 2],
> = rt::Const::new([
    DeserializerDescriptorField {
        name: span::<i8, *const i8> { __data: c"objectGroup".as_ptr(), __size: 11, _of: std::marker::PhantomData },
        is_optional: true,
        deserializer: Some(GetObjectByHeapObjectIdParamsDeserializerDescriptorClosure_2::__invoke),
    },
    DeserializerDescriptorField {
        name: span::<i8, *const i8> { __data: c"objectId".as_ptr(), __size: 8, _of: std::marker::PhantomData },
        is_optional: false,
        deserializer: Some(GetObjectByHeapObjectIdParamsDeserializerDescriptorClosure::__invoke),
    },
]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GetObjectByHeapObjectIdParamsDeserializerDescriptorClosure_2 {
    pub _empty: u8,
}

impl GetObjectByHeapObjectIdParamsDeserializerDescriptorClosure_2 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraitsOptional::<OptionalString16>::deserialize(
            __state,
            &raw mut (*(__obj as *mut GetObjectByHeapObjectIdParams)).object_group,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GetObjectByHeapObjectIdParamsDeserializerDescriptorClosure {
    pub _empty: u8,
}

impl GetObjectByHeapObjectIdParamsDeserializerDescriptorClosure {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraitsString16::deserialize(
            __state,
            &raw mut (*(__obj as *mut GetObjectByHeapObjectIdParams)).object_id,
        )
    }
}

pub static GET_OBJECT_BY_HEAP_OBJECT_ID_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC: rt::Late<DeserializerDescriptor> =
    rt::Late::zeroed();

pub static GET_OBJECT_BY_HEAP_OBJECT_ID_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD: rt::StaticGuard =
    rt::StaticGuard::new();

impl DomainDispatcherImpl {
    pub unsafe fn get_object_by_heap_object_id(this: *mut Self, dispatchable: *mut Dispatchable) {
        // Prepare input parameters.
        rt::local!(deserializer, DeserializerState);
        DeferredMessage::make_deserializer(
            deserializer,
            rt::scoped(DeferredMessage::from_span(Dispatchable::params(dispatchable))).0.arrow(),
        );
        let _deserializer = rt::guard(deserializer);
        rt::scoped!(GetObjectByHeapObjectIdParams, params = GetObjectByHeapObjectIdParams::new());
        if !DeserializableProtocolObject::<GetObjectByHeapObjectIdParams>::deserialize_with_value(
            deserializer,
            &raw mut params,
        ) {
            DomainDispatcher::report_invalid_params(this as *mut DomainDispatcher, dispatchable, deserializer);
            return;
        }
        // Declare output parameters.
        rt::scoped!(unique_ptr<RemoteObject, default_delete<RemoteObject>>, out_result = unique_ptr::<RemoteObject, default_delete<RemoteObject>>::new());
        rt::scoped!(unique_ptr<WeakPtr, default_delete<WeakPtr>>, weak = DomainDispatcher::weak_ptr(this as *mut DomainDispatcher));
        rt::local!(response, DispatchResponse);
        {
            rt::temp!(t, OptionalString16);
            V8HeapProfilerAgentImpl::get_object_by_heap_object_id(
                response,
                (*this).m_backend as *mut V8HeapProfilerAgentImpl,
                &raw const params.object_id,
                {
                    OptionalString16::construct_move(t.p(), &raw mut params.object_group);
                    t.live()
                },
                &raw mut out_result,
            );
        }
        let _response = rt::guard(response);
        if DispatchResponse::is_fall_through(response) {
            Dispatchable::dispatch_fall_through(dispatchable, DispatchResponse::message(response));
            return;
        }
        if !WeakPtr::get(weak.arrow()).is_null() {
            rt::scoped!(unique_ptr<Serializable, default_delete<Serializable>>, result = unique_ptr::<Serializable, default_delete<Serializable>>::new());
            if DispatchResponse::is_success(response) {
                rt::object!(serializer = ObjectSerializer::construct());
                ObjectSerializer::add_field::<
                    unique_ptr<RemoteObject, default_delete<RemoteObject>>,
                    RemoteObject,
                    ProtocolTypeTraits<RemoteObject>,
                >(serializer, make_span::<7>(rt::literal(b"result\0")), out_result);
                unique_ptr::<Serializable, default_delete<Serializable>>::assign_move::<(), (), ()>(
                    &raw mut result,
                    &mut rt::scoped(ObjectSerializer::finish(serializer)).0,
                );
            } else {
                unique_ptr::<Serializable, default_delete<Serializable>>::assign_move::<(), (), ()>(
                    &raw mut result,
                    &mut rt::scoped(Serializable::from(&mut rt::scoped(vector::<u8, allocator<u8>>::new()).0)).0,
                );
            }
            DomainDispatcher::send_response(
                WeakPtr::get(weak.arrow()),
                Dispatchable::call_id(dispatchable),
                response,
                unique_ptr::<Serializable, default_delete<Serializable>>::new_move(&raw mut result),
            );
        }
    }

    pub unsafe fn get_sampling_profile(this: *mut Self, dispatchable: *mut Dispatchable) {
        // Prepare input parameters.
        // Declare output parameters.
        rt::scoped!(unique_ptr<SamplingHeapProfile, default_delete<SamplingHeapProfile>>, out_profile = unique_ptr::<SamplingHeapProfile, default_delete<SamplingHeapProfile>>::new());
        rt::scoped!(unique_ptr<WeakPtr, default_delete<WeakPtr>>, weak = DomainDispatcher::weak_ptr(this as *mut DomainDispatcher));
        rt::local!(response, DispatchResponse);
        V8HeapProfilerAgentImpl::get_sampling_profile(
            response,
            (*this).m_backend as *mut V8HeapProfilerAgentImpl,
            &raw mut out_profile,
        );
        let _response = rt::guard(response);
        if DispatchResponse::is_fall_through(response) {
            Dispatchable::dispatch_fall_through(dispatchable, DispatchResponse::message(response));
            return;
        }
        if !WeakPtr::get(weak.arrow()).is_null() {
            rt::scoped!(unique_ptr<Serializable, default_delete<Serializable>>, result = unique_ptr::<Serializable, default_delete<Serializable>>::new());
            if DispatchResponse::is_success(response) {
                rt::object!(serializer = ObjectSerializer::construct());
                ObjectSerializer::add_field::<
                    unique_ptr<SamplingHeapProfile, default_delete<SamplingHeapProfile>>,
                    SamplingHeapProfile,
                    ProtocolTypeTraits<SamplingHeapProfile>,
                >(serializer, make_span::<8>(rt::literal(b"profile\0")), out_profile);
                unique_ptr::<Serializable, default_delete<Serializable>>::assign_move::<(), (), ()>(
                    &raw mut result,
                    &mut rt::scoped(ObjectSerializer::finish(serializer)).0,
                );
            } else {
                unique_ptr::<Serializable, default_delete<Serializable>>::assign_move::<(), (), ()>(
                    &raw mut result,
                    &mut rt::scoped(Serializable::from(&mut rt::scoped(vector::<u8, allocator<u8>>::new()).0)).0,
                );
            }
            DomainDispatcher::send_response(
                WeakPtr::get(weak.arrow()),
                Dispatchable::call_id(dispatchable),
                response,
                unique_ptr::<Serializable, default_delete<Serializable>>::new_move(&raw mut result),
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StartSamplingParams {
    pub sampling_interval: optional<f64>,
    pub stack_depth: optional<f64>,
    pub include_objects_collected_by_major_gc: optional<bool>,
    pub include_objects_collected_by_minor_gc: optional<bool>,
}

impl StartSamplingParams {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            sampling_interval: optional::<f64>::new_f64(),
            stack_depth: optional::<f64>::new_f64(),
            include_objects_collected_by_major_gc: optional::<bool>::new_bool(),
            include_objects_collected_by_minor_gc: optional::<bool>::new_bool(),
        }
    }

    pub unsafe fn deserializer_descriptor() -> *const DeserializerDescriptor {
        if START_SAMPLING_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.begin() {
            DeserializerDescriptor::construct(
                START_SAMPLING_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC.start(),
                START_SAMPLING_PARAMS_DESERIALIZER_DESCRIPTOR_FIELDS.p() as *const DeserializerDescriptorField,
                rt::len(START_SAMPLING_PARAMS_DESERIALIZER_DESCRIPTOR_FIELDS.p()),
            );
            START_SAMPLING_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.end();
        }
        START_SAMPLING_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC.p()
    }
}

rt::forward!(StartSamplingParams as DeserializerDescriptor_2: deserializer_descriptor() -> *const DeserializerDescriptor = Self::deserializer_descriptor);

pub static START_SAMPLING_PARAMS_DESERIALIZER_DESCRIPTOR_FIELDS: rt::Const<[DeserializerDescriptorField; 4]> =
    rt::Const::new([
        DeserializerDescriptorField {
            name: span::<i8, *const i8> {
                __data: c"includeObjectsCollectedByMajorGC".as_ptr(),
                __size: 32,
                _of: std::marker::PhantomData,
            },
            is_optional: true,
            deserializer: Some(StartSamplingParamsDeserializerDescriptorClosure::__invoke),
        },
        DeserializerDescriptorField {
            name: span::<i8, *const i8> {
                __data: c"includeObjectsCollectedByMinorGC".as_ptr(),
                __size: 32,
                _of: std::marker::PhantomData,
            },
            is_optional: true,
            deserializer: Some(StartSamplingParamsDeserializerDescriptorClosure_2::__invoke),
        },
        DeserializerDescriptorField {
            name: span::<i8, *const i8> {
                __data: c"samplingInterval".as_ptr(),
                __size: 16,
                _of: std::marker::PhantomData,
            },
            is_optional: true,
            deserializer: Some(StartSamplingParamsDeserializerDescriptorClosure_3::__invoke),
        },
        DeserializerDescriptorField {
            name: span::<i8, *const i8> { __data: c"stackDepth".as_ptr(), __size: 10, _of: std::marker::PhantomData },
            is_optional: true,
            deserializer: Some(StartSamplingParamsDeserializerDescriptorClosure_4::__invoke),
        },
    ]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StartSamplingParamsDeserializerDescriptorClosure {
    pub _empty: u8,
}

impl StartSamplingParamsDeserializerDescriptorClosure {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraitsOptional::<optional<bool>>::deserialize(
            __state,
            &raw mut (*(__obj as *mut StartSamplingParams)).include_objects_collected_by_major_gc,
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
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraitsOptional::<optional<bool>>::deserialize(
            __state,
            &raw mut (*(__obj as *mut StartSamplingParams)).include_objects_collected_by_minor_gc,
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
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraitsOptional::<optional<f64>>::deserialize(
            __state,
            &raw mut (*(__obj as *mut StartSamplingParams)).sampling_interval,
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
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraitsOptional::<optional<f64>>::deserialize(
            __state,
            &raw mut (*(__obj as *mut StartSamplingParams)).stack_depth,
        )
    }
}

pub static START_SAMPLING_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC: rt::Late<DeserializerDescriptor> = rt::Late::zeroed();

pub static START_SAMPLING_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl DomainDispatcherImpl {
    pub unsafe fn start_sampling(this: *mut Self, dispatchable: *mut Dispatchable) {
        // Prepare input parameters.
        rt::local!(deserializer, DeserializerState);
        DeferredMessage::make_deserializer(
            deserializer,
            rt::scoped(DeferredMessage::from_span(Dispatchable::params(dispatchable))).0.arrow(),
        );
        let _deserializer = rt::guard(deserializer);
        let mut params = StartSamplingParams::new();
        if !DeserializableProtocolObject::<StartSamplingParams>::deserialize_with_value(deserializer, &raw mut params) {
            DomainDispatcher::report_invalid_params(this as *mut DomainDispatcher, dispatchable, deserializer);
            return;
        }
        rt::scoped!(unique_ptr<WeakPtr, default_delete<WeakPtr>>, weak = DomainDispatcher::weak_ptr(this as *mut DomainDispatcher));
        rt::local!(response, DispatchResponse);
        V8HeapProfilerAgentImpl::start_sampling(
            response,
            (*this).m_backend as *mut V8HeapProfilerAgentImpl,
            params.sampling_interval,
            params.stack_depth,
            params.include_objects_collected_by_major_gc,
            params.include_objects_collected_by_minor_gc,
        );
        let _response = rt::guard(response);
        if DispatchResponse::is_fall_through(response) {
            Dispatchable::dispatch_fall_through(dispatchable, DispatchResponse::message(response));
            return;
        }
        if !WeakPtr::get(weak.arrow()).is_null() {
            DomainDispatcher::send_response(
                WeakPtr::get(weak.arrow()),
                Dispatchable::call_id(dispatchable),
                response,
                unique_ptr::<Serializable, default_delete<Serializable>>::from_mutrtcvoid(std::ptr::null_mut::<
                    rt::c_void,
                >()),
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StartTrackingHeapObjectsParams {
    pub track_allocations: optional<bool>,
}

impl StartTrackingHeapObjectsParams {
    #[inline]
    pub unsafe fn new() -> Self { Self { track_allocations: optional::<bool>::new_bool() } }

    pub unsafe fn deserializer_descriptor() -> *const DeserializerDescriptor {
        if START_TRACKING_HEAP_OBJECTS_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.begin() {
            DeserializerDescriptor::construct(
                START_TRACKING_HEAP_OBJECTS_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC.start(),
                START_TRACKING_HEAP_OBJECTS_PARAMS_DESERIALIZER_DESCRIPTOR_FIELDS.p()
                    as *const DeserializerDescriptorField,
                rt::len(START_TRACKING_HEAP_OBJECTS_PARAMS_DESERIALIZER_DESCRIPTOR_FIELDS.p()),
            );
            START_TRACKING_HEAP_OBJECTS_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.end();
        }
        START_TRACKING_HEAP_OBJECTS_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC.p()
    }
}

rt::forward!(StartTrackingHeapObjectsParams as DeserializerDescriptor_2: deserializer_descriptor() -> *const DeserializerDescriptor = Self::deserializer_descriptor);

pub static START_TRACKING_HEAP_OBJECTS_PARAMS_DESERIALIZER_DESCRIPTOR_FIELDS: rt::Const<
    [DeserializerDescriptorField; 1],
> = rt::Const::new([DeserializerDescriptorField {
    name: span::<i8, *const i8> { __data: c"trackAllocations".as_ptr(), __size: 16, _of: std::marker::PhantomData },
    is_optional: true,
    deserializer: Some(StartTrackingHeapObjectsParamsDeserializerDescriptorClosure::__invoke),
}]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StartTrackingHeapObjectsParamsDeserializerDescriptorClosure {
    pub _empty: u8,
}

impl StartTrackingHeapObjectsParamsDeserializerDescriptorClosure {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraitsOptional::<optional<bool>>::deserialize(
            __state,
            &raw mut (*(__obj as *mut StartTrackingHeapObjectsParams)).track_allocations,
        )
    }
}

pub static START_TRACKING_HEAP_OBJECTS_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC: rt::Late<DeserializerDescriptor> =
    rt::Late::zeroed();

pub static START_TRACKING_HEAP_OBJECTS_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD: rt::StaticGuard =
    rt::StaticGuard::new();

impl DomainDispatcherImpl {
    pub unsafe fn start_tracking_heap_objects(this: *mut Self, dispatchable: *mut Dispatchable) {
        // Prepare input parameters.
        rt::local!(deserializer, DeserializerState);
        DeferredMessage::make_deserializer(
            deserializer,
            rt::scoped(DeferredMessage::from_span(Dispatchable::params(dispatchable))).0.arrow(),
        );
        let _deserializer = rt::guard(deserializer);
        let mut params = StartTrackingHeapObjectsParams::new();
        if !DeserializableProtocolObject::<StartTrackingHeapObjectsParams>::deserialize_with_value(
            deserializer,
            &raw mut params,
        ) {
            DomainDispatcher::report_invalid_params(this as *mut DomainDispatcher, dispatchable, deserializer);
            return;
        }
        rt::scoped!(unique_ptr<WeakPtr, default_delete<WeakPtr>>, weak = DomainDispatcher::weak_ptr(this as *mut DomainDispatcher));
        rt::local!(response, DispatchResponse);
        V8HeapProfilerAgentImpl::start_tracking_heap_objects(
            response,
            (*this).m_backend as *mut V8HeapProfilerAgentImpl,
            params.track_allocations,
        );
        let _response = rt::guard(response);
        if DispatchResponse::is_fall_through(response) {
            Dispatchable::dispatch_fall_through(dispatchable, DispatchResponse::message(response));
            return;
        }
        if !WeakPtr::get(weak.arrow()).is_null() {
            DomainDispatcher::send_response(
                WeakPtr::get(weak.arrow()),
                Dispatchable::call_id(dispatchable),
                response,
                unique_ptr::<Serializable, default_delete<Serializable>>::from_mutrtcvoid(std::ptr::null_mut::<
                    rt::c_void,
                >()),
            );
        }
    }

    pub unsafe fn stop_sampling(this: *mut Self, dispatchable: *mut Dispatchable) {
        // Prepare input parameters.
        // Declare output parameters.
        rt::scoped!(unique_ptr<SamplingHeapProfile, default_delete<SamplingHeapProfile>>, out_profile = unique_ptr::<SamplingHeapProfile, default_delete<SamplingHeapProfile>>::new());
        rt::scoped!(unique_ptr<WeakPtr, default_delete<WeakPtr>>, weak = DomainDispatcher::weak_ptr(this as *mut DomainDispatcher));
        rt::local!(response, DispatchResponse);
        V8HeapProfilerAgentImpl::stop_sampling(
            response,
            (*this).m_backend as *mut V8HeapProfilerAgentImpl,
            &raw mut out_profile,
        );
        let _response = rt::guard(response);
        if DispatchResponse::is_fall_through(response) {
            Dispatchable::dispatch_fall_through(dispatchable, DispatchResponse::message(response));
            return;
        }
        if !WeakPtr::get(weak.arrow()).is_null() {
            rt::scoped!(unique_ptr<Serializable, default_delete<Serializable>>, result = unique_ptr::<Serializable, default_delete<Serializable>>::new());
            if DispatchResponse::is_success(response) {
                rt::object!(serializer = ObjectSerializer::construct());
                ObjectSerializer::add_field::<
                    unique_ptr<SamplingHeapProfile, default_delete<SamplingHeapProfile>>,
                    SamplingHeapProfile,
                    ProtocolTypeTraits<SamplingHeapProfile>,
                >(serializer, make_span::<8>(rt::literal(b"profile\0")), out_profile);
                unique_ptr::<Serializable, default_delete<Serializable>>::assign_move::<(), (), ()>(
                    &raw mut result,
                    &mut rt::scoped(ObjectSerializer::finish(serializer)).0,
                );
            } else {
                unique_ptr::<Serializable, default_delete<Serializable>>::assign_move::<(), (), ()>(
                    &raw mut result,
                    &mut rt::scoped(Serializable::from(&mut rt::scoped(vector::<u8, allocator<u8>>::new()).0)).0,
                );
            }
            DomainDispatcher::send_response(
                WeakPtr::get(weak.arrow()),
                Dispatchable::call_id(dispatchable),
                response,
                unique_ptr::<Serializable, default_delete<Serializable>>::new_move(&raw mut result),
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StopTrackingHeapObjectsParams {
    pub report_progress: optional<bool>,
    pub treat_global_objects_as_roots: optional<bool>,
    pub capture_numeric_value: optional<bool>,
    pub expose_internals: optional<bool>,
}

impl StopTrackingHeapObjectsParams {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            report_progress: optional::<bool>::new_bool(),
            treat_global_objects_as_roots: optional::<bool>::new_bool(),
            capture_numeric_value: optional::<bool>::new_bool(),
            expose_internals: optional::<bool>::new_bool(),
        }
    }

    pub unsafe fn deserializer_descriptor() -> *const DeserializerDescriptor {
        if STOP_TRACKING_HEAP_OBJECTS_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.begin() {
            DeserializerDescriptor::construct(
                STOP_TRACKING_HEAP_OBJECTS_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC.start(),
                STOP_TRACKING_HEAP_OBJECTS_PARAMS_DESERIALIZER_DESCRIPTOR_FIELDS.p()
                    as *const DeserializerDescriptorField,
                rt::len(STOP_TRACKING_HEAP_OBJECTS_PARAMS_DESERIALIZER_DESCRIPTOR_FIELDS.p()),
            );
            STOP_TRACKING_HEAP_OBJECTS_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.end();
        }
        STOP_TRACKING_HEAP_OBJECTS_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC.p()
    }
}

rt::forward!(StopTrackingHeapObjectsParams as DeserializerDescriptor_2: deserializer_descriptor() -> *const DeserializerDescriptor = Self::deserializer_descriptor);

pub static STOP_TRACKING_HEAP_OBJECTS_PARAMS_DESERIALIZER_DESCRIPTOR_FIELDS: rt::Const<
    [DeserializerDescriptorField; 4],
> = rt::Const::new([
    DeserializerDescriptorField {
        name: span::<i8, *const i8> {
            __data: c"captureNumericValue".as_ptr(),
            __size: 19,
            _of: std::marker::PhantomData,
        },
        is_optional: true,
        deserializer: Some(StopTrackingHeapObjectsParamsDeserializerDescriptorClosure::__invoke),
    },
    DeserializerDescriptorField {
        name: span::<i8, *const i8> { __data: c"exposeInternals".as_ptr(), __size: 15, _of: std::marker::PhantomData },
        is_optional: true,
        deserializer: Some(StopTrackingHeapObjectsParamsDeserializerDescriptorClosure_2::__invoke),
    },
    DeserializerDescriptorField {
        name: span::<i8, *const i8> { __data: c"reportProgress".as_ptr(), __size: 14, _of: std::marker::PhantomData },
        is_optional: true,
        deserializer: Some(StopTrackingHeapObjectsParamsDeserializerDescriptorClosure_3::__invoke),
    },
    DeserializerDescriptorField {
        name: span::<i8, *const i8> {
            __data: c"treatGlobalObjectsAsRoots".as_ptr(),
            __size: 25,
            _of: std::marker::PhantomData,
        },
        is_optional: true,
        deserializer: Some(StopTrackingHeapObjectsParamsDeserializerDescriptorClosure_4::__invoke),
    },
]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StopTrackingHeapObjectsParamsDeserializerDescriptorClosure {
    pub _empty: u8,
}

impl StopTrackingHeapObjectsParamsDeserializerDescriptorClosure {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraitsOptional::<optional<bool>>::deserialize(
            __state,
            &raw mut (*(__obj as *mut StopTrackingHeapObjectsParams)).capture_numeric_value,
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
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraitsOptional::<optional<bool>>::deserialize(
            __state,
            &raw mut (*(__obj as *mut StopTrackingHeapObjectsParams)).expose_internals,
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
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraitsOptional::<optional<bool>>::deserialize(
            __state,
            &raw mut (*(__obj as *mut StopTrackingHeapObjectsParams)).report_progress,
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
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraitsOptional::<optional<bool>>::deserialize(
            __state,
            &raw mut (*(__obj as *mut StopTrackingHeapObjectsParams)).treat_global_objects_as_roots,
        )
    }
}

pub static STOP_TRACKING_HEAP_OBJECTS_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC: rt::Late<DeserializerDescriptor> =
    rt::Late::zeroed();

pub static STOP_TRACKING_HEAP_OBJECTS_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD: rt::StaticGuard =
    rt::StaticGuard::new();

impl DomainDispatcherImpl {
    pub unsafe fn stop_tracking_heap_objects(this: *mut Self, dispatchable: *mut Dispatchable) {
        // Prepare input parameters.
        rt::local!(deserializer, DeserializerState);
        DeferredMessage::make_deserializer(
            deserializer,
            rt::scoped(DeferredMessage::from_span(Dispatchable::params(dispatchable))).0.arrow(),
        );
        let _deserializer = rt::guard(deserializer);
        let mut params = StopTrackingHeapObjectsParams::new();
        if !DeserializableProtocolObject::<StopTrackingHeapObjectsParams>::deserialize_with_value(
            deserializer,
            &raw mut params,
        ) {
            DomainDispatcher::report_invalid_params(this as *mut DomainDispatcher, dispatchable, deserializer);
            return;
        }
        rt::scoped!(unique_ptr<WeakPtr, default_delete<WeakPtr>>, weak = DomainDispatcher::weak_ptr(this as *mut DomainDispatcher));
        rt::local!(response, DispatchResponse);
        V8HeapProfilerAgentImpl::stop_tracking_heap_objects(
            response,
            (*this).m_backend as *mut V8HeapProfilerAgentImpl,
            params.report_progress,
            params.treat_global_objects_as_roots,
            params.capture_numeric_value,
            params.expose_internals,
        );
        let _response = rt::guard(response);
        if DispatchResponse::is_fall_through(response) {
            Dispatchable::dispatch_fall_through(dispatchable, DispatchResponse::message(response));
            return;
        }
        if !WeakPtr::get(weak.arrow()).is_null() {
            DomainDispatcher::send_response(
                WeakPtr::get(weak.arrow()),
                Dispatchable::call_id(dispatchable),
                response,
                unique_ptr::<Serializable, default_delete<Serializable>>::from_mutrtcvoid(std::ptr::null_mut::<
                    rt::c_void,
                >()),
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

impl TakeHeapSnapshotCallbackImpl {
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) {
        ((**(this as *const *const TakeHeapSnapshotCallbackImplVtable)).delete)(this)
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        DomainDispatcherCallback::destroy(rt::base_after::<TakeHeapSnapshotCallback, _, _>(this));
        TakeHeapSnapshotCallback::destroy(this as *mut TakeHeapSnapshotCallback);
    }
}

rt::forward!(TakeHeapSnapshotCallbackImpl as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

impl TakeHeapSnapshotCallbackImpl {
    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        mut backend_impl: unique_ptr<WeakPtr, default_delete<WeakPtr>>,
        dispatchable: *mut Dispatchable,
    ) {
        let _backend_impl = rt::guard(&raw mut backend_impl);
        *(this as *mut TakeHeapSnapshotCallback) = TakeHeapSnapshotCallback::new();
        DomainDispatcherCallback::construct(
            rt::base_after::<TakeHeapSnapshotCallback, _, _>(this),
            unique_ptr::<WeakPtr, default_delete<WeakPtr>>::new_move(&raw mut backend_impl),
            dispatchable,
        );
        (*this).base_take_heap_snapshot_callback.vptr = rt::table!(TAKE_HEAP_SNAPSHOT_CALLBACK_IMPL_VTABLE);
        (*this).base_callback.vptr = rt::table!(TAKE_HEAP_SNAPSHOT_CALLBACK_IMPL_VTABLE, 1);
    }

    #[inline]
    pub unsafe fn send_success(this: *mut Self) {
        rt::object!(serializer = ObjectSerializer::construct());
        {
            rt::temp!(t, DispatchResponse);
            DomainDispatcherCallback::send_if_active(
                rt::base_after::<TakeHeapSnapshotCallback, _, _>(this),
                ObjectSerializer::finish(serializer),
                {
                    DispatchResponse::success(t.p());
                    t.live()
                },
            );
        }
    }

    #[inline]
    pub unsafe fn fall_through(this: *mut Self) {
        DomainDispatcherCallback::fall_through_if_active(rt::base_after::<TakeHeapSnapshotCallback, _, _>(this));
    }

    #[inline]
    pub unsafe fn send_failure(this: *mut Self, response: *const DispatchResponse) {
        DomainDispatcherCallback::send_if_active(
            rt::base_after::<TakeHeapSnapshotCallback, _, _>(this),
            unique_ptr::<Serializable, default_delete<Serializable>>::from_mutrtcvoid(
                std::ptr::null_mut::<rt::c_void>(),
            ),
            response,
        );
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
        type_info: std::ptr::null(),
        slots: TakeHeapSnapshotCallbackImplVtable {
            send_success: TakeHeapSnapshotCallbackImpl::send_success,
            send_failure: TakeHeapSnapshotCallbackImpl::send_failure,
            fall_through: TakeHeapSnapshotCallbackImpl::fall_through,
            destroy: TakeHeapSnapshotCallbackImpl::destroy,
            delete: |p0| unsafe {
                TakeHeapSnapshotCallbackImpl::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(TakeHeapSnapshotCallbackImpl, base_callback) as isize),
        type_info: std::ptr::null(),
        slots: DomainDispatcherCallbackVtable {
            destroy: |p0| unsafe {
                TakeHeapSnapshotCallbackImpl::destroy(
                    (p0 as *mut u8).sub(offset_of!(TakeHeapSnapshotCallbackImpl, base_callback))
                        as *mut TakeHeapSnapshotCallbackImpl,
                )
            },
            delete: |p0| unsafe {
                TakeHeapSnapshotCallbackImpl::destroy(
                    (p0 as *mut u8).sub(offset_of!(TakeHeapSnapshotCallbackImpl, base_callback))
                        as *mut TakeHeapSnapshotCallbackImpl,
                );
                rt::operator_delete(
                    (p0 as *mut u8).sub(offset_of!(TakeHeapSnapshotCallbackImpl, base_callback)) as *mut rt::c_void
                );
            },
        },
    },
));

rt::forward!(TakeHeapSnapshotCallbackImpl as ConstructWithBackendImpl: construct(this: *mut Self, backend_impl: unique_ptr<WeakPtr, default_delete<WeakPtr>>, dispatchable: *mut Dispatchable) = Self::construct);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TakeHeapSnapshotParams {
    pub report_progress: optional<bool>,
    pub treat_global_objects_as_roots: optional<bool>,
    pub capture_numeric_value: optional<bool>,
    pub expose_internals: optional<bool>,
}

impl TakeHeapSnapshotParams {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            report_progress: optional::<bool>::new_bool(),
            treat_global_objects_as_roots: optional::<bool>::new_bool(),
            capture_numeric_value: optional::<bool>::new_bool(),
            expose_internals: optional::<bool>::new_bool(),
        }
    }

    pub unsafe fn deserializer_descriptor() -> *const DeserializerDescriptor {
        if TAKE_HEAP_SNAPSHOT_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.begin() {
            DeserializerDescriptor::construct(
                TAKE_HEAP_SNAPSHOT_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC.start(),
                TAKE_HEAP_SNAPSHOT_PARAMS_DESERIALIZER_DESCRIPTOR_FIELDS.p() as *const DeserializerDescriptorField,
                rt::len(TAKE_HEAP_SNAPSHOT_PARAMS_DESERIALIZER_DESCRIPTOR_FIELDS.p()),
            );
            TAKE_HEAP_SNAPSHOT_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.end();
        }
        TAKE_HEAP_SNAPSHOT_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC.p()
    }
}

rt::forward!(TakeHeapSnapshotParams as DeserializerDescriptor_2: deserializer_descriptor() -> *const DeserializerDescriptor = Self::deserializer_descriptor);

pub static TAKE_HEAP_SNAPSHOT_PARAMS_DESERIALIZER_DESCRIPTOR_FIELDS: rt::Const<[DeserializerDescriptorField; 4]> =
    rt::Const::new([
        DeserializerDescriptorField {
            name: span::<i8, *const i8> {
                __data: c"captureNumericValue".as_ptr(),
                __size: 19,
                _of: std::marker::PhantomData,
            },
            is_optional: true,
            deserializer: Some(TakeHeapSnapshotParamsDeserializerDescriptorClosure::__invoke),
        },
        DeserializerDescriptorField {
            name: span::<i8, *const i8> {
                __data: c"exposeInternals".as_ptr(),
                __size: 15,
                _of: std::marker::PhantomData,
            },
            is_optional: true,
            deserializer: Some(TakeHeapSnapshotParamsDeserializerDescriptorClosure_2::__invoke),
        },
        DeserializerDescriptorField {
            name: span::<i8, *const i8> {
                __data: c"reportProgress".as_ptr(),
                __size: 14,
                _of: std::marker::PhantomData,
            },
            is_optional: true,
            deserializer: Some(TakeHeapSnapshotParamsDeserializerDescriptorClosure_3::__invoke),
        },
        DeserializerDescriptorField {
            name: span::<i8, *const i8> {
                __data: c"treatGlobalObjectsAsRoots".as_ptr(),
                __size: 25,
                _of: std::marker::PhantomData,
            },
            is_optional: true,
            deserializer: Some(TakeHeapSnapshotParamsDeserializerDescriptorClosure_4::__invoke),
        },
    ]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TakeHeapSnapshotParamsDeserializerDescriptorClosure {
    pub _empty: u8,
}

impl TakeHeapSnapshotParamsDeserializerDescriptorClosure {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraitsOptional::<optional<bool>>::deserialize(
            __state,
            &raw mut (*(__obj as *mut TakeHeapSnapshotParams)).capture_numeric_value,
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
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraitsOptional::<optional<bool>>::deserialize(
            __state,
            &raw mut (*(__obj as *mut TakeHeapSnapshotParams)).expose_internals,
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
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraitsOptional::<optional<bool>>::deserialize(
            __state,
            &raw mut (*(__obj as *mut TakeHeapSnapshotParams)).report_progress,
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
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraitsOptional::<optional<bool>>::deserialize(
            __state,
            &raw mut (*(__obj as *mut TakeHeapSnapshotParams)).treat_global_objects_as_roots,
        )
    }
}

pub static TAKE_HEAP_SNAPSHOT_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC: rt::Late<DeserializerDescriptor> =
    rt::Late::zeroed();

pub static TAKE_HEAP_SNAPSHOT_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl DomainDispatcherImpl {
    pub unsafe fn take_heap_snapshot(this: *mut Self, dispatchable: *mut Dispatchable) {
        // Prepare input parameters.
        rt::local!(deserializer, DeserializerState);
        DeferredMessage::make_deserializer(
            deserializer,
            rt::scoped(DeferredMessage::from_span(Dispatchable::params(dispatchable))).0.arrow(),
        );
        let _deserializer = rt::guard(deserializer);
        let mut params = TakeHeapSnapshotParams::new();
        if !DeserializableProtocolObject::<TakeHeapSnapshotParams>::deserialize_with_value(
            deserializer,
            &raw mut params,
        ) {
            DomainDispatcher::report_invalid_params(this as *mut DomainDispatcher, dispatchable, deserializer);
            return;
        }
        V8HeapProfilerAgentImpl::take_heap_snapshot(
            (*this).m_backend as *mut V8HeapProfilerAgentImpl,
            params.report_progress,
            params.treat_global_objects_as_roots,
            params.capture_numeric_value,
            params.expose_internals,
            unique_ptr::<TakeHeapSnapshotCallback, default_delete<TakeHeapSnapshotCallback>>::from_unique_ptr::<
                unique_ptr<TakeHeapSnapshotCallbackImpl, default_delete<TakeHeapSnapshotCallbackImpl>>,
                TakeHeapSnapshotCallbackImpl,
            >(
                &mut rt::scoped(make_unique_with_args_dispatchable::<TakeHeapSnapshotCallbackImpl>(
                    &mut rt::scoped(DomainDispatcher::weak_ptr(this as *mut DomainDispatcher)).0,
                    dispatchable,
                ))
                .0,
            ),
        );
    }
}

/// This helper method (with a static map of redirects) is used from Dispatcher::wire
/// immediately below.
pub unsafe fn sorted_redirects() -> *const vector<PairU8SpanU8, allocator<PairU8SpanU8>> {
    if SORTED_REDIRECTS_REDIRECTS_GUARD.begin() {
        let redirects = rt::new_at(
            rt::operator_new(size_of::<vector<PairU8SpanU8, allocator<PairU8SpanU8>>>())
                as *mut vector<PairU8SpanU8, allocator<PairU8SpanU8>>,
            vector::<PairU8SpanU8, allocator<PairU8SpanU8>>::new(),
        );
        *SORTED_REDIRECTS_REDIRECTS.p() = redirects;
        SORTED_REDIRECTS_REDIRECTS_GUARD.end();
    }
    *SORTED_REDIRECTS_REDIRECTS.p()
}

pub static SORTED_REDIRECTS_REDIRECTS: rt::Global<*mut vector<PairU8SpanU8, allocator<PairU8SpanU8>>> =
    rt::Global::zeroed();

pub static SORTED_REDIRECTS_REDIRECTS_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl Dispatcher {
    pub unsafe fn wire(uber: *mut UberDispatcher, backend: *mut Backend) {
        rt::scoped!(unique_ptr<DomainDispatcherImpl, default_delete<DomainDispatcherImpl>>, dispatcher = make_unique_frontend_channel::<Backend, DomainDispatcherImpl>(UberDispatcher::channel(uber), backend));
        UberDispatcher::wire_backend(
            uber,
            span_from(c"HeapProfiler".as_ptr()),
            sorted_redirects(),
            unique_ptr::<DomainDispatcher, default_delete<DomainDispatcher>>::from_unique_ptr::<
                unique_ptr<DomainDispatcherImpl, default_delete<DomainDispatcherImpl>>,
                DomainDispatcherImpl,
            >(&raw mut dispatcher),
        );
    }
}
