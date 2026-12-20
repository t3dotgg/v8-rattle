// Copyright 2016 The Chromium Authors
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From gen/src/inspector/protocol/HeapProfiler.cpp, gen/src/inspector/protocol/HeapProfiler.h

use crate::src::copies::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_CallFrame_2b440, __Cr_unique_ptr_RemoteObject_46b3c, make_unique_07cb, make_unique_0c9d,
    make_unique_ab55, unique_ptr_13db, unique_ptr_CollectGarbageCallback, unique_ptr_DeferredMessage,
    unique_ptr_DomainDispatcher, unique_ptr_SamplingHeapProfile, unique_ptr_SamplingHeapProfileNode,
    unique_ptr_SamplingHeapProfileSample, unique_ptr_Serializable, unique_ptr_TakeHeapSnapshotCallback,
    unique_ptr_WeakPtr, unique_ptr_c51f, unique_ptr_vector_i32,
};
use crate::src::copies::lib::__optional::optional::{optional_String16, optional_bool, optional_f64};
use crate::src::copies::lib::__utility::pair::__Cr_pair_span_const_u8_member_f376f;
use crate::src::copies::lib::__vector::vector::{
    __Cr_vector_pair_span_const_u8_member_78729, vector_pair_span_const_u8_span_const_u8, vector_u8,
};
use crate::src::copies::lib::initializer_list::std__initializer_list_pair_span_const_u8_member_7e808;
use crate::src::copies::lib::span::{span_const_i8, span_const_u8};
use crate::src::inspector::string_16::String16;
use crate::src::inspector::string_util::ProtocolTypeTraits_String16;
use crate::src::inspector::v8_heap_profiler_agent_impl::V8HeapProfilerAgentImpl;
use crate::third_party::inspector_protocol::crdtp::cbor::EncodeIndefiniteLengthMapStart;
use crate::third_party::inspector_protocol::crdtp::dispatch::{
    CreateNotification, DispatchResponse, Dispatchable, DomainDispatcher, DomainDispatcher_Callback,
    DomainDispatcher_Callback_vtable, DomainDispatcher_WeakPtr, UberDispatcher,
};
use crate::third_party::inspector_protocol::crdtp::find_by_first::v8_crdtp_FindByFirst_member_vector_pair_span_const_u8_member_ref_span_const_c4952;
use crate::third_party::inspector_protocol::crdtp::frontend_channel::{FrontendChannel, FrontendChannel_vtable};
use crate::third_party::inspector_protocol::crdtp::protocol_core::{
    ContainerSerializer, DeferredMessage, DeferredMessage_vtable,
    DeserializableProtocolObject_addInspectedHeapObjectParams, DeserializableProtocolObject_getHeapObjectIdParams,
    DeserializableProtocolObject_getObjectByHeapObjectIdParams, DeserializableProtocolObject_startSamplingParams,
    DeserializableProtocolObject_startTrackingHeapObjectsParams,
    DeserializableProtocolObject_stopTrackingHeapObjectsParams, DeserializableProtocolObject_takeHeapSnapshotParams,
    DeserializerDescriptor, DeserializerDescriptor_Field, DeserializerState, ObjectSerializer,
    ProtocolObject_SamplingHeapProfile, ProtocolObject_SamplingHeapProfileNode,
    ProtocolObject_SamplingHeapProfileSample, ProtocolTypeTraits_303f, ProtocolTypeTraits_797c,
    ProtocolTypeTraits_894b, ProtocolTypeTraits_f64, ProtocolTypeTraits_i32, ProtocolTypeTraits_optional_String16,
    ProtocolTypeTraits_optional_bool, ProtocolTypeTraits_optional_f64,
    v8_crdtp_ProtocolTypeTraits_unique_ptr_CallFrame_0e5b0,
};
use crate::third_party::inspector_protocol::crdtp::serializable::Serializable;
use crate::third_party::inspector_protocol::crdtp::span::{
    MakeSpan_10, MakeSpan_12, MakeSpan_17, MakeSpan_21, MakeSpan_3, MakeSpan_5, MakeSpan_6, MakeSpan_7, MakeSpan_8,
    MakeSpan_9, SpanFrom,
};

pub static Metainfo_domainName: rt::Const<[i8; 13]> = rt::Const::new(rt::chars(b"HeapProfiler"));

pub static Metainfo_commandPrefix: rt::Const<[i8; 14]> = rt::Const::new(rt::chars(b"HeapProfiler."));

pub static Metainfo_version: rt::Const<[i8; 4]> = rt::Const::new(rt::chars(b"1.3"));

pub static SamplingHeapProfileNode_deserializer_descriptor_fields: rt::Const<[DeserializerDescriptor_Field; 4]> =
    rt::Const::new([
        DeserializerDescriptor_Field {
            name: span_const_i8 { __data_: c"callFrame".as_ptr(), __size_: 9 },
            is_optional: false,
            deserializer: Some(SamplingHeapProfileNode_deserializer_descriptor_Lambda_31::__invoke),
        },
        DeserializerDescriptor_Field {
            name: span_const_i8 { __data_: c"children".as_ptr(), __size_: 8 },
            is_optional: false,
            deserializer: Some(SamplingHeapProfileNode_deserializer_descriptor_Lambda_32::__invoke),
        },
        DeserializerDescriptor_Field {
            name: span_const_i8 { __data_: c"id".as_ptr(), __size_: 2 },
            is_optional: false,
            deserializer: Some(SamplingHeapProfileNode_deserializer_descriptor_Lambda_33::__invoke),
        },
        DeserializerDescriptor_Field {
            name: span_const_i8 { __data_: c"selfSize".as_ptr(), __size_: 8 },
            is_optional: false,
            deserializer: Some(SamplingHeapProfileNode_deserializer_descriptor_Lambda_34::__invoke),
        },
    ]);

impl SamplingHeapProfileNode {
    pub unsafe fn deserializer_descriptor() -> *const DeserializerDescriptor {
        if SamplingHeapProfileNode_deserializer_descriptor_s_desc_guard.begin() {
            DeserializerDescriptor::ctor(
                SamplingHeapProfileNode_deserializer_descriptor_s_desc.start(),
                SamplingHeapProfileNode_deserializer_descriptor_fields.p() as *const DeserializerDescriptor_Field,
                size_of::<[DeserializerDescriptor_Field; 4]>() / size_of::<DeserializerDescriptor_Field>(),
            );
            SamplingHeapProfileNode_deserializer_descriptor_s_desc_guard.end();
        }
        SamplingHeapProfileNode_deserializer_descriptor_s_desc.p()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SamplingHeapProfileNode_deserializer_descriptor_Lambda_31 {
    pub _empty: u8,
}

impl SamplingHeapProfileNode_deserializer_descriptor_Lambda_31 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        v8_crdtp_ProtocolTypeTraits_unique_ptr_CallFrame_0e5b0::Deserialize(
            __state,
            &raw mut (*(__obj as *mut SamplingHeapProfileNode)).m_callFrame,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SamplingHeapProfileNode_deserializer_descriptor_Lambda_32 {
    pub _empty: u8,
}

impl SamplingHeapProfileNode_deserializer_descriptor_Lambda_32 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraits_894b::Deserialize(__state, &raw mut (*(__obj as *mut SamplingHeapProfileNode)).m_children)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SamplingHeapProfileNode_deserializer_descriptor_Lambda_33 {
    pub _empty: u8,
}

impl SamplingHeapProfileNode_deserializer_descriptor_Lambda_33 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraits_i32::Deserialize(__state, &raw mut (*(__obj as *mut SamplingHeapProfileNode)).m_id)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SamplingHeapProfileNode_deserializer_descriptor_Lambda_34 {
    pub _empty: u8,
}

impl SamplingHeapProfileNode_deserializer_descriptor_Lambda_34 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraits_f64::Deserialize(__state, &raw mut (*(__obj as *mut SamplingHeapProfileNode)).m_selfSize)
    }
}

pub static SamplingHeapProfileNode_deserializer_descriptor_s_desc: rt::Late<DeserializerDescriptor> =
    rt::Late::zeroed();

pub static SamplingHeapProfileNode_deserializer_descriptor_s_desc_guard: rt::StaticGuard = rt::StaticGuard::new();

impl SamplingHeapProfileNode {
    pub unsafe fn AppendSerialized(this: *const Self, bytes: *mut vector_u8) {
        let mut serializer = rt::room!(ContainerSerializer);
        ContainerSerializer::ctor(&raw mut serializer, bytes, EncodeIndefiniteLengthMapStart());
        ContainerSerializer::AddField_CallFrame_unique_ptr_CallFrame_ref(
            &raw mut serializer,
            MakeSpan_10(c"callFrame".as_ptr() as *const [i8; 10]),
            (*this).m_callFrame,
        );
        ContainerSerializer::AddField_f64(
            &raw mut serializer,
            MakeSpan_9(c"selfSize".as_ptr() as *const [i8; 9]),
            &raw const (*this).m_selfSize,
        );
        ContainerSerializer::AddField_i32(
            &raw mut serializer,
            MakeSpan_3(c"id".as_ptr() as *const [i8; 3]),
            &raw const (*this).m_id,
        );
        ContainerSerializer::AddField_644b(
            &raw mut serializer,
            MakeSpan_9(c"children".as_ptr() as *const [i8; 9]),
            (*this).m_children,
        );
        ContainerSerializer::EncodeStop(&raw mut serializer);
    }
}

pub static SamplingHeapProfileSample_deserializer_descriptor_fields: rt::Const<[DeserializerDescriptor_Field; 3]> =
    rt::Const::new([
        DeserializerDescriptor_Field {
            name: span_const_i8 { __data_: c"nodeId".as_ptr(), __size_: 6 },
            is_optional: false,
            deserializer: Some(SamplingHeapProfileSample_deserializer_descriptor_Lambda_46::__invoke),
        },
        DeserializerDescriptor_Field {
            name: span_const_i8 { __data_: c"ordinal".as_ptr(), __size_: 7 },
            is_optional: false,
            deserializer: Some(SamplingHeapProfileSample_deserializer_descriptor_Lambda_47::__invoke),
        },
        DeserializerDescriptor_Field {
            name: span_const_i8 { __data_: c"size".as_ptr(), __size_: 4 },
            is_optional: false,
            deserializer: Some(SamplingHeapProfileSample_deserializer_descriptor_Lambda_48::__invoke),
        },
    ]);

impl SamplingHeapProfileSample {
    pub unsafe fn deserializer_descriptor() -> *const DeserializerDescriptor {
        if SamplingHeapProfileSample_deserializer_descriptor_s_desc_guard.begin() {
            DeserializerDescriptor::ctor(
                SamplingHeapProfileSample_deserializer_descriptor_s_desc.start(),
                SamplingHeapProfileSample_deserializer_descriptor_fields.p() as *const DeserializerDescriptor_Field,
                size_of::<[DeserializerDescriptor_Field; 3]>() / size_of::<DeserializerDescriptor_Field>(),
            );
            SamplingHeapProfileSample_deserializer_descriptor_s_desc_guard.end();
        }
        SamplingHeapProfileSample_deserializer_descriptor_s_desc.p()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SamplingHeapProfileSample_deserializer_descriptor_Lambda_46 {
    pub _empty: u8,
}

impl SamplingHeapProfileSample_deserializer_descriptor_Lambda_46 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraits_i32::Deserialize(__state, &raw mut (*(__obj as *mut SamplingHeapProfileSample)).m_nodeId)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SamplingHeapProfileSample_deserializer_descriptor_Lambda_47 {
    pub _empty: u8,
}

impl SamplingHeapProfileSample_deserializer_descriptor_Lambda_47 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraits_f64::Deserialize(__state, &raw mut (*(__obj as *mut SamplingHeapProfileSample)).m_ordinal)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SamplingHeapProfileSample_deserializer_descriptor_Lambda_48 {
    pub _empty: u8,
}

impl SamplingHeapProfileSample_deserializer_descriptor_Lambda_48 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraits_f64::Deserialize(__state, &raw mut (*(__obj as *mut SamplingHeapProfileSample)).m_size)
    }
}

pub static SamplingHeapProfileSample_deserializer_descriptor_s_desc: rt::Late<DeserializerDescriptor> =
    rt::Late::zeroed();

pub static SamplingHeapProfileSample_deserializer_descriptor_s_desc_guard: rt::StaticGuard = rt::StaticGuard::new();

impl SamplingHeapProfileSample {
    pub unsafe fn AppendSerialized(this: *const Self, bytes: *mut vector_u8) {
        let mut serializer = rt::room!(ContainerSerializer);
        ContainerSerializer::ctor(&raw mut serializer, bytes, EncodeIndefiniteLengthMapStart());
        ContainerSerializer::AddField_f64(
            &raw mut serializer,
            MakeSpan_5(c"size".as_ptr() as *const [i8; 5]),
            &raw const (*this).m_size,
        );
        ContainerSerializer::AddField_i32(
            &raw mut serializer,
            MakeSpan_7(c"nodeId".as_ptr() as *const [i8; 7]),
            &raw const (*this).m_nodeId,
        );
        ContainerSerializer::AddField_f64(
            &raw mut serializer,
            MakeSpan_8(c"ordinal".as_ptr() as *const [i8; 8]),
            &raw const (*this).m_ordinal,
        );
        ContainerSerializer::EncodeStop(&raw mut serializer);
    }
}

pub static SamplingHeapProfile_deserializer_descriptor_fields: rt::Const<[DeserializerDescriptor_Field; 2]> =
    rt::Const::new([
        DeserializerDescriptor_Field {
            name: span_const_i8 { __data_: c"head".as_ptr(), __size_: 4 },
            is_optional: false,
            deserializer: Some(SamplingHeapProfile_deserializer_descriptor_Lambda_59::__invoke),
        },
        DeserializerDescriptor_Field {
            name: span_const_i8 { __data_: c"samples".as_ptr(), __size_: 7 },
            is_optional: false,
            deserializer: Some(SamplingHeapProfile_deserializer_descriptor_Lambda_60::__invoke),
        },
    ]);

impl SamplingHeapProfile {
    pub unsafe fn deserializer_descriptor() -> *const DeserializerDescriptor {
        if SamplingHeapProfile_deserializer_descriptor_s_desc_guard.begin() {
            DeserializerDescriptor::ctor(
                SamplingHeapProfile_deserializer_descriptor_s_desc.start(),
                SamplingHeapProfile_deserializer_descriptor_fields.p() as *const DeserializerDescriptor_Field,
                size_of::<[DeserializerDescriptor_Field; 2]>() / size_of::<DeserializerDescriptor_Field>(),
            );
            SamplingHeapProfile_deserializer_descriptor_s_desc_guard.end();
        }
        SamplingHeapProfile_deserializer_descriptor_s_desc.p()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SamplingHeapProfile_deserializer_descriptor_Lambda_59 {
    pub _empty: u8,
}

impl SamplingHeapProfile_deserializer_descriptor_Lambda_59 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraits_303f::Deserialize(__state, &raw mut (*(__obj as *mut SamplingHeapProfile)).m_head)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SamplingHeapProfile_deserializer_descriptor_Lambda_60 {
    pub _empty: u8,
}

impl SamplingHeapProfile_deserializer_descriptor_Lambda_60 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraits_797c::Deserialize(__state, &raw mut (*(__obj as *mut SamplingHeapProfile)).m_samples)
    }
}

pub static SamplingHeapProfile_deserializer_descriptor_s_desc: rt::Late<DeserializerDescriptor> = rt::Late::zeroed();

pub static SamplingHeapProfile_deserializer_descriptor_s_desc_guard: rt::StaticGuard = rt::StaticGuard::new();

impl SamplingHeapProfile {
    pub unsafe fn AppendSerialized(this: *const Self, bytes: *mut vector_u8) {
        let mut serializer = rt::room!(ContainerSerializer);
        ContainerSerializer::ctor(&raw mut serializer, bytes, EncodeIndefiniteLengthMapStart());
        ContainerSerializer::AddField_SamplingHeapProfileNode_unique_ptr_SamplingHeapProfileNode_ref(
            &raw mut serializer,
            MakeSpan_5(c"head".as_ptr() as *const [i8; 5]),
            (*this).m_head,
        );
        ContainerSerializer::AddField_5022(
            &raw mut serializer,
            MakeSpan_8(c"samples".as_ptr() as *const [i8; 8]),
            (*this).m_samples,
        );
        ContainerSerializer::EncodeStop(&raw mut serializer);
    }
}

impl Frontend {
    pub unsafe fn addHeapSnapshotChunk(this: *mut Self, chunk: *const String16) {
        if (*this).frontend_channel_.is_null() {
            return;
        }
        let mut serializer = rt::room!(ObjectSerializer);
        ObjectSerializer::ctor(&raw mut serializer);
        let _serializer = rt::guard(&raw mut serializer);
        ObjectSerializer::AddField_String16(
            &raw mut serializer,
            MakeSpan_6(c"chunk".as_ptr() as *const [i8; 6]),
            chunk,
        );
        ((**((*this).frontend_channel_ as *const *const FrontendChannel_vtable)).SendProtocolNotification)(
            (*this).frontend_channel_,
            rt::same_bytes(CreateNotification(
                c"HeapProfiler.addHeapSnapshotChunk".as_ptr(),
                ObjectSerializer::Finish(&raw mut serializer),
            )),
        );
    }

    pub unsafe fn heapStatsUpdate(this: *mut Self, mut statsUpdate: unique_ptr_vector_i32) {
        let _statsUpdate = rt::guard(&raw mut statsUpdate);
        if (*this).frontend_channel_.is_null() {
            return;
        }
        let mut serializer = rt::room!(ObjectSerializer);
        ObjectSerializer::ctor(&raw mut serializer);
        let _serializer = rt::guard(&raw mut serializer);
        ObjectSerializer::AddField_unique_ptr_vector_i32(
            &raw mut serializer,
            MakeSpan_12(c"statsUpdate".as_ptr() as *const [i8; 12]),
            statsUpdate,
        );
        ((**((*this).frontend_channel_ as *const *const FrontendChannel_vtable)).SendProtocolNotification)(
            (*this).frontend_channel_,
            rt::same_bytes(CreateNotification(
                c"HeapProfiler.heapStatsUpdate".as_ptr(),
                ObjectSerializer::Finish(&raw mut serializer),
            )),
        );
    }

    pub unsafe fn lastSeenObjectId(this: *mut Self, lastSeenObjectId: i32, timestamp: f64) {
        if (*this).frontend_channel_.is_null() {
            return;
        }
        let mut serializer = rt::room!(ObjectSerializer);
        ObjectSerializer::ctor(&raw mut serializer);
        let _serializer = rt::guard(&raw mut serializer);
        ObjectSerializer::AddField_i32(
            &raw mut serializer,
            MakeSpan_17(c"lastSeenObjectId".as_ptr() as *const [i8; 17]),
            &raw const lastSeenObjectId,
        );
        ObjectSerializer::AddField_f64(
            &raw mut serializer,
            MakeSpan_10(c"timestamp".as_ptr() as *const [i8; 10]),
            &raw const timestamp,
        );
        ((**((*this).frontend_channel_ as *const *const FrontendChannel_vtable)).SendProtocolNotification)(
            (*this).frontend_channel_,
            rt::same_bytes(CreateNotification(
                c"HeapProfiler.lastSeenObjectId".as_ptr(),
                ObjectSerializer::Finish(&raw mut serializer),
            )),
        );
    }

    pub unsafe fn reportHeapSnapshotProgress(this: *mut Self, done: i32, total: i32, finished: optional_bool) {
        if (*this).frontend_channel_.is_null() {
            return;
        }
        let mut serializer = rt::room!(ObjectSerializer);
        ObjectSerializer::ctor(&raw mut serializer);
        let _serializer = rt::guard(&raw mut serializer);
        ObjectSerializer::AddField_i32(
            &raw mut serializer,
            MakeSpan_5(c"done".as_ptr() as *const [i8; 5]),
            &raw const done,
        );
        ObjectSerializer::AddField_i32(
            &raw mut serializer,
            MakeSpan_6(c"total".as_ptr() as *const [i8; 6]),
            &raw const total,
        );
        ObjectSerializer::AddField_optional_bool(
            &raw mut serializer,
            MakeSpan_9(c"finished".as_ptr() as *const [i8; 9]),
            &raw const finished,
        );
        ((**((*this).frontend_channel_ as *const *const FrontendChannel_vtable)).SendProtocolNotification)(
            (*this).frontend_channel_,
            rt::same_bytes(CreateNotification(
                c"HeapProfiler.reportHeapSnapshotProgress".as_ptr(),
                ObjectSerializer::Finish(&raw mut serializer),
            )),
        );
    }

    pub unsafe fn resetProfiles(this: *mut Self) {
        if (*this).frontend_channel_.is_null() {
            return;
        }
        ((**((*this).frontend_channel_ as *const *const FrontendChannel_vtable)).SendProtocolNotification)(
            (*this).frontend_channel_,
            rt::same_bytes(CreateNotification(
                c"HeapProfiler.resetProfiles".as_ptr(),
                unique_ptr_Serializable::new_default_delete_Serializable_0_mutrtcvoid(
                    std::ptr::null_mut::<rt::c_void>(),
                ),
            )),
        );
    }

    pub unsafe fn flush(this: *mut Self) {
        ((**((*this).frontend_channel_ as *const *const FrontendChannel_vtable)).FlushProtocolNotifications)(
            (*this).frontend_channel_,
        );
    }

    pub unsafe fn sendRawNotification(this: *mut Self, mut notification: unique_ptr_Serializable) {
        let _notification = rt::guard(&raw mut notification);
        ((**((*this).frontend_channel_ as *const *const FrontendChannel_vtable)).SendProtocolNotification)(
            (*this).frontend_channel_,
            rt::same_bytes(unique_ptr_Serializable::new(&raw mut notification)),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DomainDispatcherImpl {
    pub base: DomainDispatcher,
    pub m_backend: *mut Backend,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DomainDispatcherImpl_vtable {
    pub destroy: unsafe fn(*mut DomainDispatcherImpl),
    pub delete: unsafe fn(*mut DomainDispatcherImpl),
    pub Dispatch: unsafe fn(*mut DomainDispatcherImpl, span_const_u8, *mut Dispatchable) -> bool,
}

pub static DomainDispatcherImpl_VTABLE: rt::Const<(rt::VTable<DomainDispatcherImpl_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: DomainDispatcherImpl_vtable {
            destroy: DomainDispatcherImpl::dtor,
            delete: |p0| unsafe {
                DomainDispatcherImpl::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            Dispatch: DomainDispatcherImpl::Dispatch,
        },
    },));

impl DomainDispatcherImpl {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, frontendChannel: *mut FrontendChannel, backend: *mut Backend) {
        DomainDispatcher::ctor(this as *mut DomainDispatcher, frontendChannel);
        (*this).base.vptr = &raw const DomainDispatcherImpl_VTABLE.0.0.slots as *const rt::Table;
        (*this).m_backend = backend;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { DomainDispatcher::dtor(this as *mut DomainDispatcher); }
}

// This helper method with a static map of command methods (instance methods
// of DomainDispatcherImpl declared just above) by their name is used immediately below,
// in the DomainDispatcherImpl::Dispatch method.
pub unsafe fn CommandByName(command_name: span_const_u8) -> rt::MemberFn {
    if CommandByName_commands_guard.begin() {
        *CommandByName_commands.p() = CommandByName_Lambda::call(&CommandByName_Lambda { _empty: 0 });
        CommandByName_commands_guard.end();
    }
    v8_crdtp_FindByFirst_member_vector_pair_span_const_u8_member_ref_span_const_c4952(
        *CommandByName_commands.p(),
        command_name,
        rt::zeroed!(rt::MemberFn),
    )
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommandByName_Lambda {
    pub _empty: u8,
}

pub static CommandByName_commands: rt::Global<*mut __Cr_vector_pair_span_const_u8_member_78729> = rt::Global::zeroed();

pub static CommandByName_commands_guard: rt::StaticGuard = rt::StaticGuard::new();

impl CommandByName_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) -> *mut __Cr_vector_pair_span_const_u8_member_78729 {
        let commands: *mut __Cr_vector_pair_span_const_u8_member_78729 = {
            let mut t_2 = rt::room!(rt::MemberFn);
            let mut t_3 = rt::room!(rt::MemberFn);
            let mut t_4 = rt::room!(rt::MemberFn);
            let mut t_5 = rt::room!(rt::MemberFn);
            let mut t_6 = rt::room!(rt::MemberFn);
            let mut t_7 = rt::room!(rt::MemberFn);
            let mut t_8 = rt::room!(rt::MemberFn);
            let mut t_9 = rt::room!(rt::MemberFn);
            let mut t_10 = rt::room!(rt::MemberFn);
            let mut t_11 = rt::room!(rt::MemberFn);
            let mut t_12 = rt::room!(rt::MemberFn);
            let mut t_13 = rt::room!(rt::MemberFn);
            let p_1 = rt::operator_new(size_of::<__Cr_vector_pair_span_const_u8_member_78729>())
                as *mut __Cr_vector_pair_span_const_u8_member_78729;
            let t_14: [__Cr_pair_span_const_u8_member_f376f; 12] = [
                __Cr_pair_span_const_u8_member_f376f::new_span_const_u8_member_0(
                    SpanFrom(c"addInspectedHeapObject".as_ptr()),
                    {
                        t_2 = rt::MemberFn::new(
                            DomainDispatcherImpl::addInspectedHeapObject
                                as unsafe fn(*mut DomainDispatcherImpl, *mut Dispatchable),
                        );
                        &raw mut t_2
                    },
                ),
                __Cr_pair_span_const_u8_member_f376f::new_span_const_u8_member_0(
                    SpanFrom(c"collectGarbage".as_ptr()),
                    {
                        t_3 = rt::MemberFn::new(
                            DomainDispatcherImpl::collectGarbage
                                as unsafe fn(*mut DomainDispatcherImpl, *mut Dispatchable),
                        );
                        &raw mut t_3
                    },
                ),
                __Cr_pair_span_const_u8_member_f376f::new_span_const_u8_member_0(SpanFrom(c"disable".as_ptr()), {
                    t_4 = rt::MemberFn::new(
                        DomainDispatcherImpl::disable as unsafe fn(*mut DomainDispatcherImpl, *mut Dispatchable),
                    );
                    &raw mut t_4
                }),
                __Cr_pair_span_const_u8_member_f376f::new_span_const_u8_member_0(SpanFrom(c"enable".as_ptr()), {
                    t_5 = rt::MemberFn::new(
                        DomainDispatcherImpl::enable as unsafe fn(*mut DomainDispatcherImpl, *mut Dispatchable),
                    );
                    &raw mut t_5
                }),
                __Cr_pair_span_const_u8_member_f376f::new_span_const_u8_member_0(
                    SpanFrom(c"getHeapObjectId".as_ptr()),
                    {
                        t_6 = rt::MemberFn::new(
                            DomainDispatcherImpl::getHeapObjectId
                                as unsafe fn(*mut DomainDispatcherImpl, *mut Dispatchable),
                        );
                        &raw mut t_6
                    },
                ),
                __Cr_pair_span_const_u8_member_f376f::new_span_const_u8_member_0(
                    SpanFrom(c"getObjectByHeapObjectId".as_ptr()),
                    {
                        t_7 = rt::MemberFn::new(
                            DomainDispatcherImpl::getObjectByHeapObjectId
                                as unsafe fn(*mut DomainDispatcherImpl, *mut Dispatchable),
                        );
                        &raw mut t_7
                    },
                ),
                __Cr_pair_span_const_u8_member_f376f::new_span_const_u8_member_0(
                    SpanFrom(c"getSamplingProfile".as_ptr()),
                    {
                        t_8 = rt::MemberFn::new(
                            DomainDispatcherImpl::getSamplingProfile
                                as unsafe fn(*mut DomainDispatcherImpl, *mut Dispatchable),
                        );
                        &raw mut t_8
                    },
                ),
                __Cr_pair_span_const_u8_member_f376f::new_span_const_u8_member_0(
                    SpanFrom(c"startSampling".as_ptr()),
                    {
                        t_9 = rt::MemberFn::new(
                            DomainDispatcherImpl::startSampling
                                as unsafe fn(*mut DomainDispatcherImpl, *mut Dispatchable),
                        );
                        &raw mut t_9
                    },
                ),
                __Cr_pair_span_const_u8_member_f376f::new_span_const_u8_member_0(
                    SpanFrom(c"startTrackingHeapObjects".as_ptr()),
                    {
                        t_10 = rt::MemberFn::new(
                            DomainDispatcherImpl::startTrackingHeapObjects
                                as unsafe fn(*mut DomainDispatcherImpl, *mut Dispatchable),
                        );
                        &raw mut t_10
                    },
                ),
                __Cr_pair_span_const_u8_member_f376f::new_span_const_u8_member_0(SpanFrom(c"stopSampling".as_ptr()), {
                    t_11 = rt::MemberFn::new(
                        DomainDispatcherImpl::stopSampling as unsafe fn(*mut DomainDispatcherImpl, *mut Dispatchable),
                    );
                    &raw mut t_11
                }),
                __Cr_pair_span_const_u8_member_f376f::new_span_const_u8_member_0(
                    SpanFrom(c"stopTrackingHeapObjects".as_ptr()),
                    {
                        t_12 = rt::MemberFn::new(
                            DomainDispatcherImpl::stopTrackingHeapObjects
                                as unsafe fn(*mut DomainDispatcherImpl, *mut Dispatchable),
                        );
                        &raw mut t_12
                    },
                ),
                __Cr_pair_span_const_u8_member_f376f::new_span_const_u8_member_0(
                    SpanFrom(c"takeHeapSnapshot".as_ptr()),
                    {
                        t_13 = rt::MemberFn::new(
                            DomainDispatcherImpl::takeHeapSnapshot
                                as unsafe fn(*mut DomainDispatcherImpl, *mut Dispatchable),
                        );
                        &raw mut t_13
                    },
                ),
            ];
            __Cr_vector_pair_span_const_u8_member_78729::ctor(
                p_1,
                std__initializer_list_pair_span_const_u8_member_7e808 {
                    __begin_: &raw const t_14 as *const __Cr_pair_span_const_u8_member_f376f,
                    __size_: 12,
                },
            );
            p_1
        };
        commands
    }
}

impl DomainDispatcherImpl {
    pub unsafe fn Dispatch(this: *mut Self, command_name: span_const_u8, dispatchable: *mut Dispatchable) -> bool {
        let handler = CommandByName(command_name);
        if !handler.is_some() {
            return false;
        }
        handler.get::<unsafe fn(*mut Self, *mut Dispatchable), _>(this)(handler.adjust(this), dispatchable);
        true
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct addInspectedHeapObjectParams {
    pub heapObjectId: String16,
}

impl rt::Destroy for addInspectedHeapObjectParams {
    #[inline(always)]
    unsafe fn destroy(this: *mut addInspectedHeapObjectParams) { addInspectedHeapObjectParams::dtor(this) }
}

impl addInspectedHeapObjectParams {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) { String16::ctor(&raw mut (*this).heapObjectId); }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { String16::dtor(&raw mut (*this).heapObjectId); }
}

pub static addInspectedHeapObjectParams_deserializer_descriptor_fields: rt::Const<[DeserializerDescriptor_Field; 1]> =
    rt::Const::new([DeserializerDescriptor_Field {
        name: span_const_i8 { __data_: c"heapObjectId".as_ptr(), __size_: 12 },
        is_optional: false,
        deserializer: Some(addInspectedHeapObjectParams_deserializer_descriptor_Lambda::__invoke),
    }]);

impl addInspectedHeapObjectParams {
    pub unsafe fn deserializer_descriptor() -> *const DeserializerDescriptor {
        if addInspectedHeapObjectParams_deserializer_descriptor_s_desc_guard.begin() {
            DeserializerDescriptor::ctor(
                addInspectedHeapObjectParams_deserializer_descriptor_s_desc.start(),
                addInspectedHeapObjectParams_deserializer_descriptor_fields.p() as *const DeserializerDescriptor_Field,
                size_of::<[DeserializerDescriptor_Field; 1]>() / size_of::<DeserializerDescriptor_Field>(),
            );
            addInspectedHeapObjectParams_deserializer_descriptor_s_desc_guard.end();
        }
        addInspectedHeapObjectParams_deserializer_descriptor_s_desc.p()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct addInspectedHeapObjectParams_deserializer_descriptor_Lambda {
    pub _empty: u8,
}

impl addInspectedHeapObjectParams_deserializer_descriptor_Lambda {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraits_String16::Deserialize(
            __state,
            &raw mut (*(__obj as *mut addInspectedHeapObjectParams)).heapObjectId,
        )
    }
}

pub static addInspectedHeapObjectParams_deserializer_descriptor_s_desc: rt::Late<DeserializerDescriptor> =
    rt::Late::zeroed();

pub static addInspectedHeapObjectParams_deserializer_descriptor_s_desc_guard: rt::StaticGuard = rt::StaticGuard::new();

impl DomainDispatcherImpl {
    pub unsafe fn addInspectedHeapObject(this: *mut Self, dispatchable: *mut Dispatchable) {
        // Prepare input parameters.
        rt::large!(deserializer, DeserializerState);
        {
            rt::temp!(t_2, unique_ptr_DeferredMessage);
            *t_2.p() = DeferredMessage::FromSpan(Dispatchable::Params(dispatchable));
            let this_1 = (*t_2.live()).op_arrow() as *const DeferredMessage;
            ((**(this_1 as *const *const DeferredMessage_vtable)).MakeDeserializer)(deserializer, this_1);
        }
        let _deserializer = rt::guard(deserializer);
        let mut params = rt::room!(addInspectedHeapObjectParams);
        addInspectedHeapObjectParams::ctor(&raw mut params);
        let _params = rt::guard(&raw mut params);
        if !DeserializableProtocolObject_addInspectedHeapObjectParams::Deserialize(deserializer, &raw mut params) {
            DomainDispatcher::ReportInvalidParams(this as *mut DomainDispatcher, dispatchable, deserializer);
            return;
        }
        let mut weak = DomainDispatcher::weakPtr(this as *mut DomainDispatcher);
        let _weak = rt::guard(&raw mut weak);
        let mut response = rt::room!(DispatchResponse);
        V8HeapProfilerAgentImpl::addInspectedHeapObject(
            &raw mut response,
            (*this).m_backend as *mut V8HeapProfilerAgentImpl,
            &raw const params.heapObjectId,
        );
        let _response = rt::guard(&raw mut response);
        if DispatchResponse::IsFallThrough(&raw const response) {
            Dispatchable::DispatchFallThrough(dispatchable, DispatchResponse::Message(&raw const response));
            return;
        }
        if !DomainDispatcher_WeakPtr::get(weak.op_arrow()).is_null() {
            DomainDispatcher::sendResponse(
                DomainDispatcher_WeakPtr::get(weak.op_arrow()),
                Dispatchable::CallId(dispatchable),
                &raw const response,
                unique_ptr_Serializable::new_default_delete_Serializable_0_mutrtcvoid(
                    std::ptr::null_mut::<rt::c_void>(),
                ),
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CollectGarbageCallbackImpl {
    pub base_CollectGarbageCallback: Backend_CollectGarbageCallback,
    pub base_Callback: DomainDispatcher_Callback,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CollectGarbageCallbackImpl_vtable {
    pub sendSuccess: unsafe fn(*mut CollectGarbageCallbackImpl),
    pub sendFailure: unsafe fn(*mut CollectGarbageCallbackImpl, *const DispatchResponse),
    pub fallThrough: unsafe fn(*mut CollectGarbageCallbackImpl),
    pub destroy: unsafe fn(*mut CollectGarbageCallbackImpl),
    pub delete: unsafe fn(*mut CollectGarbageCallbackImpl),
}

pub static CollectGarbageCallbackImpl_VTABLE: rt::Const<(
    rt::VTable<CollectGarbageCallbackImpl_vtable>,
    rt::VTable<DomainDispatcher_Callback_vtable>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: CollectGarbageCallbackImpl_vtable {
            sendSuccess: CollectGarbageCallbackImpl::sendSuccess,
            sendFailure: CollectGarbageCallbackImpl::sendFailure,
            fallThrough: CollectGarbageCallbackImpl::fallThrough,
            destroy: CollectGarbageCallbackImpl::dtor,
            delete: |p0| unsafe {
                CollectGarbageCallbackImpl::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
        },
    },
    rt::VTable {
        offset_to_top: -8,
        type_info: std::ptr::null(),
        slots: DomainDispatcher_Callback_vtable {
            destroy: |p0| unsafe {
                CollectGarbageCallbackImpl::dtor((p0 as *mut u8).sub(8) as *mut CollectGarbageCallbackImpl)
            },
            delete: |p0| unsafe {
                CollectGarbageCallbackImpl::dtor((p0 as *mut u8).sub(8) as *mut CollectGarbageCallbackImpl);
                rt::operator_delete((p0 as *mut u8).sub(8) as *mut rt::c_void);
            },
        },
    },
));

impl CollectGarbageCallbackImpl {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        DomainDispatcher_Callback::dtor(&raw mut (*this).base_Callback);
        Backend_CollectGarbageCallback::dtor(this as *mut Backend_CollectGarbageCallback);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, mut backendImpl: unique_ptr_WeakPtr, dispatchable: *mut Dispatchable) {
        let _backendImpl = rt::guard(&raw mut backendImpl);
        *(this as *mut Backend_CollectGarbageCallback) = Backend_CollectGarbageCallback::new();
        DomainDispatcher_Callback::ctor(
            &raw mut (*this).base_Callback,
            unique_ptr_WeakPtr::new(&raw mut backendImpl),
            dispatchable,
        );
        (*this).base_CollectGarbageCallback.vptr =
            &raw const CollectGarbageCallbackImpl_VTABLE.0.0.slots as *const rt::Table;
        (*this).base_Callback.vptr = &raw const CollectGarbageCallbackImpl_VTABLE.0.1.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn sendSuccess(this: *mut Self) {
        let mut serializer = rt::room!(ObjectSerializer);
        ObjectSerializer::ctor(&raw mut serializer);
        let _serializer = rt::guard(&raw mut serializer);
        {
            rt::temp!(t_1, DispatchResponse);
            DomainDispatcher_Callback::sendIfActive(
                &raw mut (*this).base_Callback,
                ObjectSerializer::Finish(&raw mut serializer),
                {
                    DispatchResponse::Success(t_1.p());
                    t_1.live()
                },
            );
        }
    }

    #[inline]
    pub unsafe fn fallThrough(this: *mut Self) {
        DomainDispatcher_Callback::fallThroughIfActive(&raw mut (*this).base_Callback);
    }

    #[inline]
    pub unsafe fn sendFailure(this: *mut Self, response: *const DispatchResponse) {
        DomainDispatcher_Callback::sendIfActive(
            &raw mut (*this).base_Callback,
            unique_ptr_Serializable::new_default_delete_Serializable_0_mutrtcvoid(std::ptr::null_mut::<rt::c_void>()),
            response,
        );
    }
}

impl DomainDispatcherImpl {
    pub unsafe fn collectGarbage(this: *mut Self, dispatchable: *mut Dispatchable) {
        V8HeapProfilerAgentImpl::collectGarbage(
            (*this).m_backend as *mut V8HeapProfilerAgentImpl,
            unique_ptr_CollectGarbageCallback::new_e05e(
                &mut rt::scoped(make_unique_0c9d(
                    &mut rt::scoped(DomainDispatcher::weakPtr(this as *mut DomainDispatcher)).0,
                    dispatchable,
                ))
                .0,
            ),
        );
    }

    pub unsafe fn disable(this: *mut Self, dispatchable: *mut Dispatchable) {
        let mut weak = DomainDispatcher::weakPtr(this as *mut DomainDispatcher);
        let _weak = rt::guard(&raw mut weak);
        let mut response = rt::room!(DispatchResponse);
        V8HeapProfilerAgentImpl::disable(&raw mut response, (*this).m_backend as *mut V8HeapProfilerAgentImpl);
        let _response = rt::guard(&raw mut response);
        if DispatchResponse::IsFallThrough(&raw const response) {
            Dispatchable::DispatchFallThrough(dispatchable, DispatchResponse::Message(&raw const response));
            return;
        }
        if !DomainDispatcher_WeakPtr::get(weak.op_arrow()).is_null() {
            DomainDispatcher::sendResponse(
                DomainDispatcher_WeakPtr::get(weak.op_arrow()),
                Dispatchable::CallId(dispatchable),
                &raw const response,
                unique_ptr_Serializable::new_default_delete_Serializable_0_mutrtcvoid(
                    std::ptr::null_mut::<rt::c_void>(),
                ),
            );
        }
    }

    pub unsafe fn enable(this: *mut Self, dispatchable: *mut Dispatchable) {
        let mut weak = DomainDispatcher::weakPtr(this as *mut DomainDispatcher);
        let _weak = rt::guard(&raw mut weak);
        let mut response = rt::room!(DispatchResponse);
        V8HeapProfilerAgentImpl::enable(&raw mut response, (*this).m_backend as *mut V8HeapProfilerAgentImpl);
        let _response = rt::guard(&raw mut response);
        if DispatchResponse::IsFallThrough(&raw const response) {
            Dispatchable::DispatchFallThrough(dispatchable, DispatchResponse::Message(&raw const response));
            return;
        }
        if !DomainDispatcher_WeakPtr::get(weak.op_arrow()).is_null() {
            DomainDispatcher::sendResponse(
                DomainDispatcher_WeakPtr::get(weak.op_arrow()),
                Dispatchable::CallId(dispatchable),
                &raw const response,
                unique_ptr_Serializable::new_default_delete_Serializable_0_mutrtcvoid(
                    std::ptr::null_mut::<rt::c_void>(),
                ),
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct getHeapObjectIdParams {
    pub objectId: String16,
}

impl rt::Destroy for getHeapObjectIdParams {
    #[inline(always)]
    unsafe fn destroy(this: *mut getHeapObjectIdParams) { getHeapObjectIdParams::dtor(this) }
}

impl getHeapObjectIdParams {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) { String16::ctor(&raw mut (*this).objectId); }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { String16::dtor(&raw mut (*this).objectId); }
}

pub static getHeapObjectIdParams_deserializer_descriptor_fields: rt::Const<[DeserializerDescriptor_Field; 1]> =
    rt::Const::new([DeserializerDescriptor_Field {
        name: span_const_i8 { __data_: c"objectId".as_ptr(), __size_: 8 },
        is_optional: false,
        deserializer: Some(getHeapObjectIdParams_deserializer_descriptor_Lambda::__invoke),
    }]);

impl getHeapObjectIdParams {
    pub unsafe fn deserializer_descriptor() -> *const DeserializerDescriptor {
        if getHeapObjectIdParams_deserializer_descriptor_s_desc_guard.begin() {
            DeserializerDescriptor::ctor(
                getHeapObjectIdParams_deserializer_descriptor_s_desc.start(),
                getHeapObjectIdParams_deserializer_descriptor_fields.p() as *const DeserializerDescriptor_Field,
                size_of::<[DeserializerDescriptor_Field; 1]>() / size_of::<DeserializerDescriptor_Field>(),
            );
            getHeapObjectIdParams_deserializer_descriptor_s_desc_guard.end();
        }
        getHeapObjectIdParams_deserializer_descriptor_s_desc.p()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct getHeapObjectIdParams_deserializer_descriptor_Lambda {
    pub _empty: u8,
}

impl getHeapObjectIdParams_deserializer_descriptor_Lambda {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraits_String16::Deserialize(__state, &raw mut (*(__obj as *mut getHeapObjectIdParams)).objectId)
    }
}

pub static getHeapObjectIdParams_deserializer_descriptor_s_desc: rt::Late<DeserializerDescriptor> = rt::Late::zeroed();

pub static getHeapObjectIdParams_deserializer_descriptor_s_desc_guard: rt::StaticGuard = rt::StaticGuard::new();

impl DomainDispatcherImpl {
    pub unsafe fn getHeapObjectId(this: *mut Self, dispatchable: *mut Dispatchable) {
        // Prepare input parameters.
        rt::large!(deserializer, DeserializerState);
        {
            rt::temp!(t_2, unique_ptr_DeferredMessage);
            *t_2.p() = DeferredMessage::FromSpan(Dispatchable::Params(dispatchable));
            let this_1 = (*t_2.live()).op_arrow() as *const DeferredMessage;
            ((**(this_1 as *const *const DeferredMessage_vtable)).MakeDeserializer)(deserializer, this_1);
        }
        let _deserializer = rt::guard(deserializer);
        let mut params = rt::room!(getHeapObjectIdParams);
        getHeapObjectIdParams::ctor(&raw mut params);
        let _params = rt::guard(&raw mut params);
        if !DeserializableProtocolObject_getHeapObjectIdParams::Deserialize(deserializer, &raw mut params) {
            DomainDispatcher::ReportInvalidParams(this as *mut DomainDispatcher, dispatchable, deserializer);
            return;
        }
        // Declare output parameters.
        let mut out_heapSnapshotObjectId = rt::room!(String16);
        String16::ctor(&raw mut out_heapSnapshotObjectId);
        let _out_heapSnapshotObjectId = rt::guard(&raw mut out_heapSnapshotObjectId);
        let mut weak = DomainDispatcher::weakPtr(this as *mut DomainDispatcher);
        let _weak = rt::guard(&raw mut weak);
        let mut response = rt::room!(DispatchResponse);
        V8HeapProfilerAgentImpl::getHeapObjectId(
            &raw mut response,
            (*this).m_backend as *mut V8HeapProfilerAgentImpl,
            &raw const params.objectId,
            &raw mut out_heapSnapshotObjectId,
        );
        let _response = rt::guard(&raw mut response);
        if DispatchResponse::IsFallThrough(&raw const response) {
            Dispatchable::DispatchFallThrough(dispatchable, DispatchResponse::Message(&raw const response));
            return;
        }
        if !DomainDispatcher_WeakPtr::get(weak.op_arrow()).is_null() {
            let mut result = unique_ptr_Serializable::new_default_delete_Serializable_0();
            let _result = rt::guard(&raw mut result);
            if DispatchResponse::IsSuccess(&raw const response) {
                let mut serializer = rt::room!(ObjectSerializer);
                ObjectSerializer::ctor(&raw mut serializer);
                let _serializer = rt::guard(&raw mut serializer);
                ObjectSerializer::AddField_String16(
                    &raw mut serializer,
                    MakeSpan_21(c"heapSnapshotObjectId".as_ptr() as *const [i8; 21]),
                    &raw const out_heapSnapshotObjectId,
                );
                unique_ptr_Serializable::op_assign(
                    &raw mut result,
                    &mut rt::scoped(ObjectSerializer::Finish(&raw mut serializer)).0,
                );
            } else {
                unique_ptr_Serializable::op_assign(
                    &raw mut result,
                    &mut rt::scoped(Serializable::From(&mut rt::scoped(vector_u8::new()).0)).0,
                );
            }
            DomainDispatcher::sendResponse(
                DomainDispatcher_WeakPtr::get(weak.op_arrow()),
                Dispatchable::CallId(dispatchable),
                &raw const response,
                unique_ptr_Serializable::new(&raw mut result),
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct getObjectByHeapObjectIdParams {
    pub objectId: String16,
    pub objectGroup: optional_String16,
}

impl rt::Destroy for getObjectByHeapObjectIdParams {
    #[inline(always)]
    unsafe fn destroy(this: *mut getObjectByHeapObjectIdParams) { getObjectByHeapObjectIdParams::dtor(this) }
}

impl getObjectByHeapObjectIdParams {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        String16::ctor(&raw mut (*this).objectId);
        (*this).objectGroup = optional_String16::new();
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        optional_String16::dtor(&raw mut (*this).objectGroup);
        String16::dtor(&raw mut (*this).objectId);
    }
}

pub static getObjectByHeapObjectIdParams_deserializer_descriptor_fields: rt::Const<[DeserializerDescriptor_Field; 2]> =
    rt::Const::new([
        DeserializerDescriptor_Field {
            name: span_const_i8 { __data_: c"objectGroup".as_ptr(), __size_: 11 },
            is_optional: true,
            deserializer: Some(getObjectByHeapObjectIdParams_deserializer_descriptor_Lambda_394::__invoke),
        },
        DeserializerDescriptor_Field {
            name: span_const_i8 { __data_: c"objectId".as_ptr(), __size_: 8 },
            is_optional: false,
            deserializer: Some(getObjectByHeapObjectIdParams_deserializer_descriptor_Lambda_395::__invoke),
        },
    ]);

impl getObjectByHeapObjectIdParams {
    pub unsafe fn deserializer_descriptor() -> *const DeserializerDescriptor {
        if getObjectByHeapObjectIdParams_deserializer_descriptor_s_desc_guard.begin() {
            DeserializerDescriptor::ctor(
                getObjectByHeapObjectIdParams_deserializer_descriptor_s_desc.start(),
                getObjectByHeapObjectIdParams_deserializer_descriptor_fields.p() as *const DeserializerDescriptor_Field,
                size_of::<[DeserializerDescriptor_Field; 2]>() / size_of::<DeserializerDescriptor_Field>(),
            );
            getObjectByHeapObjectIdParams_deserializer_descriptor_s_desc_guard.end();
        }
        getObjectByHeapObjectIdParams_deserializer_descriptor_s_desc.p()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct getObjectByHeapObjectIdParams_deserializer_descriptor_Lambda_394 {
    pub _empty: u8,
}

impl getObjectByHeapObjectIdParams_deserializer_descriptor_Lambda_394 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraits_optional_String16::Deserialize(
            __state,
            &raw mut (*(__obj as *mut getObjectByHeapObjectIdParams)).objectGroup,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct getObjectByHeapObjectIdParams_deserializer_descriptor_Lambda_395 {
    pub _empty: u8,
}

impl getObjectByHeapObjectIdParams_deserializer_descriptor_Lambda_395 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraits_String16::Deserialize(
            __state,
            &raw mut (*(__obj as *mut getObjectByHeapObjectIdParams)).objectId,
        )
    }
}

pub static getObjectByHeapObjectIdParams_deserializer_descriptor_s_desc: rt::Late<DeserializerDescriptor> =
    rt::Late::zeroed();

pub static getObjectByHeapObjectIdParams_deserializer_descriptor_s_desc_guard: rt::StaticGuard = rt::StaticGuard::new();

impl DomainDispatcherImpl {
    pub unsafe fn getObjectByHeapObjectId(this: *mut Self, dispatchable: *mut Dispatchable) {
        // Prepare input parameters.
        rt::large!(deserializer, DeserializerState);
        {
            rt::temp!(t_2, unique_ptr_DeferredMessage);
            *t_2.p() = DeferredMessage::FromSpan(Dispatchable::Params(dispatchable));
            let this_1 = (*t_2.live()).op_arrow() as *const DeferredMessage;
            ((**(this_1 as *const *const DeferredMessage_vtable)).MakeDeserializer)(deserializer, this_1);
        }
        let _deserializer = rt::guard(deserializer);
        let mut params = rt::room!(getObjectByHeapObjectIdParams);
        getObjectByHeapObjectIdParams::ctor(&raw mut params);
        let _params = rt::guard(&raw mut params);
        if !DeserializableProtocolObject_getObjectByHeapObjectIdParams::Deserialize(deserializer, &raw mut params) {
            DomainDispatcher::ReportInvalidParams(this as *mut DomainDispatcher, dispatchable, deserializer);
            return;
        }
        // Declare output parameters.
        let mut out_result = __Cr_unique_ptr_RemoteObject_46b3c::new_default_delete_RemoteObject_0();
        let _out_result = rt::guard(&raw mut out_result);
        let mut weak = DomainDispatcher::weakPtr(this as *mut DomainDispatcher);
        let _weak = rt::guard(&raw mut weak);
        let mut response = rt::room!(DispatchResponse);
        {
            rt::temp!(t_3, optional_String16);
            V8HeapProfilerAgentImpl::getObjectByHeapObjectId(
                &raw mut response,
                (*this).m_backend as *mut V8HeapProfilerAgentImpl,
                &raw const params.objectId,
                {
                    optional_String16::ctor(t_3.p(), &raw mut params.objectGroup);
                    t_3.live()
                },
                &raw mut out_result,
            );
        }
        let _response = rt::guard(&raw mut response);
        if DispatchResponse::IsFallThrough(&raw const response) {
            Dispatchable::DispatchFallThrough(dispatchable, DispatchResponse::Message(&raw const response));
            return;
        }
        if !DomainDispatcher_WeakPtr::get(weak.op_arrow()).is_null() {
            let mut result = unique_ptr_Serializable::new_default_delete_Serializable_0();
            let _result = rt::guard(&raw mut result);
            if DispatchResponse::IsSuccess(&raw const response) {
                let mut serializer = rt::room!(ObjectSerializer);
                ObjectSerializer::ctor(&raw mut serializer);
                let _serializer = rt::guard(&raw mut serializer);
                ObjectSerializer::AddField_unique_ptr_RemoteObject(
                    &raw mut serializer,
                    MakeSpan_7(c"result".as_ptr() as *const [i8; 7]),
                    out_result,
                );
                unique_ptr_Serializable::op_assign(
                    &raw mut result,
                    &mut rt::scoped(ObjectSerializer::Finish(&raw mut serializer)).0,
                );
            } else {
                unique_ptr_Serializable::op_assign(
                    &raw mut result,
                    &mut rt::scoped(Serializable::From(&mut rt::scoped(vector_u8::new()).0)).0,
                );
            }
            DomainDispatcher::sendResponse(
                DomainDispatcher_WeakPtr::get(weak.op_arrow()),
                Dispatchable::CallId(dispatchable),
                &raw const response,
                unique_ptr_Serializable::new(&raw mut result),
            );
        }
    }

    pub unsafe fn getSamplingProfile(this: *mut Self, dispatchable: *mut Dispatchable) {
        // Prepare input parameters.
        // Declare output parameters.
        let mut out_profile = unique_ptr_SamplingHeapProfile::new_d49a();
        let _out_profile = rt::guard(&raw mut out_profile);
        let mut weak = DomainDispatcher::weakPtr(this as *mut DomainDispatcher);
        let _weak = rt::guard(&raw mut weak);
        let mut response = rt::room!(DispatchResponse);
        V8HeapProfilerAgentImpl::getSamplingProfile(
            &raw mut response,
            (*this).m_backend as *mut V8HeapProfilerAgentImpl,
            &raw mut out_profile,
        );
        let _response = rt::guard(&raw mut response);
        if DispatchResponse::IsFallThrough(&raw const response) {
            Dispatchable::DispatchFallThrough(dispatchable, DispatchResponse::Message(&raw const response));
            return;
        }
        if !DomainDispatcher_WeakPtr::get(weak.op_arrow()).is_null() {
            let mut result = unique_ptr_Serializable::new_default_delete_Serializable_0();
            let _result = rt::guard(&raw mut result);
            if DispatchResponse::IsSuccess(&raw const response) {
                let mut serializer = rt::room!(ObjectSerializer);
                ObjectSerializer::ctor(&raw mut serializer);
                let _serializer = rt::guard(&raw mut serializer);
                ObjectSerializer::AddField_unique_ptr_SamplingHeapProfile(
                    &raw mut serializer,
                    MakeSpan_8(c"profile".as_ptr() as *const [i8; 8]),
                    out_profile,
                );
                unique_ptr_Serializable::op_assign(
                    &raw mut result,
                    &mut rt::scoped(ObjectSerializer::Finish(&raw mut serializer)).0,
                );
            } else {
                unique_ptr_Serializable::op_assign(
                    &raw mut result,
                    &mut rt::scoped(Serializable::From(&mut rt::scoped(vector_u8::new()).0)).0,
                );
            }
            DomainDispatcher::sendResponse(
                DomainDispatcher_WeakPtr::get(weak.op_arrow()),
                Dispatchable::CallId(dispatchable),
                &raw const response,
                unique_ptr_Serializable::new(&raw mut result),
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct startSamplingParams {
    pub samplingInterval: optional_f64,
    pub stackDepth: optional_f64,
    pub includeObjectsCollectedByMajorGC: optional_bool,
    pub includeObjectsCollectedByMinorGC: optional_bool,
}

impl startSamplingParams {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            samplingInterval: optional_f64::new(),
            stackDepth: optional_f64::new(),
            includeObjectsCollectedByMajorGC: optional_bool::new(),
            includeObjectsCollectedByMinorGC: optional_bool::new(),
        }
    }
}

pub static startSamplingParams_deserializer_descriptor_fields: rt::Const<[DeserializerDescriptor_Field; 4]> =
    rt::Const::new([
        DeserializerDescriptor_Field {
            name: span_const_i8 { __data_: c"includeObjectsCollectedByMajorGC".as_ptr(), __size_: 32 },
            is_optional: true,
            deserializer: Some(startSamplingParams_deserializer_descriptor_Lambda_474::__invoke),
        },
        DeserializerDescriptor_Field {
            name: span_const_i8 { __data_: c"includeObjectsCollectedByMinorGC".as_ptr(), __size_: 32 },
            is_optional: true,
            deserializer: Some(startSamplingParams_deserializer_descriptor_Lambda_475::__invoke),
        },
        DeserializerDescriptor_Field {
            name: span_const_i8 { __data_: c"samplingInterval".as_ptr(), __size_: 16 },
            is_optional: true,
            deserializer: Some(startSamplingParams_deserializer_descriptor_Lambda_476::__invoke),
        },
        DeserializerDescriptor_Field {
            name: span_const_i8 { __data_: c"stackDepth".as_ptr(), __size_: 10 },
            is_optional: true,
            deserializer: Some(startSamplingParams_deserializer_descriptor_Lambda_477::__invoke),
        },
    ]);

impl startSamplingParams {
    pub unsafe fn deserializer_descriptor() -> *const DeserializerDescriptor {
        if startSamplingParams_deserializer_descriptor_s_desc_guard.begin() {
            DeserializerDescriptor::ctor(
                startSamplingParams_deserializer_descriptor_s_desc.start(),
                startSamplingParams_deserializer_descriptor_fields.p() as *const DeserializerDescriptor_Field,
                size_of::<[DeserializerDescriptor_Field; 4]>() / size_of::<DeserializerDescriptor_Field>(),
            );
            startSamplingParams_deserializer_descriptor_s_desc_guard.end();
        }
        startSamplingParams_deserializer_descriptor_s_desc.p()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct startSamplingParams_deserializer_descriptor_Lambda_474 {
    pub _empty: u8,
}

impl startSamplingParams_deserializer_descriptor_Lambda_474 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraits_optional_bool::Deserialize(
            __state,
            &raw mut (*(__obj as *mut startSamplingParams)).includeObjectsCollectedByMajorGC,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct startSamplingParams_deserializer_descriptor_Lambda_475 {
    pub _empty: u8,
}

impl startSamplingParams_deserializer_descriptor_Lambda_475 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraits_optional_bool::Deserialize(
            __state,
            &raw mut (*(__obj as *mut startSamplingParams)).includeObjectsCollectedByMinorGC,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct startSamplingParams_deserializer_descriptor_Lambda_476 {
    pub _empty: u8,
}

impl startSamplingParams_deserializer_descriptor_Lambda_476 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraits_optional_f64::Deserialize(
            __state,
            &raw mut (*(__obj as *mut startSamplingParams)).samplingInterval,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct startSamplingParams_deserializer_descriptor_Lambda_477 {
    pub _empty: u8,
}

impl startSamplingParams_deserializer_descriptor_Lambda_477 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraits_optional_f64::Deserialize(
            __state,
            &raw mut (*(__obj as *mut startSamplingParams)).stackDepth,
        )
    }
}

pub static startSamplingParams_deserializer_descriptor_s_desc: rt::Late<DeserializerDescriptor> = rt::Late::zeroed();

pub static startSamplingParams_deserializer_descriptor_s_desc_guard: rt::StaticGuard = rt::StaticGuard::new();

impl DomainDispatcherImpl {
    pub unsafe fn startSampling(this: *mut Self, dispatchable: *mut Dispatchable) {
        // Prepare input parameters.
        rt::large!(deserializer, DeserializerState);
        {
            rt::temp!(t_2, unique_ptr_DeferredMessage);
            *t_2.p() = DeferredMessage::FromSpan(Dispatchable::Params(dispatchable));
            let this_1 = (*t_2.live()).op_arrow() as *const DeferredMessage;
            ((**(this_1 as *const *const DeferredMessage_vtable)).MakeDeserializer)(deserializer, this_1);
        }
        let _deserializer = rt::guard(deserializer);
        let mut params = startSamplingParams::new();
        if !DeserializableProtocolObject_startSamplingParams::Deserialize(deserializer, &raw mut params) {
            DomainDispatcher::ReportInvalidParams(this as *mut DomainDispatcher, dispatchable, deserializer);
            return;
        }
        let mut weak = DomainDispatcher::weakPtr(this as *mut DomainDispatcher);
        let _weak = rt::guard(&raw mut weak);
        let mut response = rt::room!(DispatchResponse);
        V8HeapProfilerAgentImpl::startSampling(
            &raw mut response,
            (*this).m_backend as *mut V8HeapProfilerAgentImpl,
            params.samplingInterval,
            params.stackDepth,
            params.includeObjectsCollectedByMajorGC,
            params.includeObjectsCollectedByMinorGC,
        );
        let _response = rt::guard(&raw mut response);
        if DispatchResponse::IsFallThrough(&raw const response) {
            Dispatchable::DispatchFallThrough(dispatchable, DispatchResponse::Message(&raw const response));
            return;
        }
        if !DomainDispatcher_WeakPtr::get(weak.op_arrow()).is_null() {
            DomainDispatcher::sendResponse(
                DomainDispatcher_WeakPtr::get(weak.op_arrow()),
                Dispatchable::CallId(dispatchable),
                &raw const response,
                unique_ptr_Serializable::new_default_delete_Serializable_0_mutrtcvoid(
                    std::ptr::null_mut::<rt::c_void>(),
                ),
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct startTrackingHeapObjectsParams {
    pub trackAllocations: optional_bool,
}

impl startTrackingHeapObjectsParams {
    #[inline]
    pub unsafe fn new() -> Self { Self { trackAllocations: optional_bool::new() } }
}

pub static startTrackingHeapObjectsParams_deserializer_descriptor_fields: rt::Const<[DeserializerDescriptor_Field; 1]> =
    rt::Const::new([DeserializerDescriptor_Field {
        name: span_const_i8 { __data_: c"trackAllocations".as_ptr(), __size_: 16 },
        is_optional: true,
        deserializer: Some(startTrackingHeapObjectsParams_deserializer_descriptor_Lambda::__invoke),
    }]);

impl startTrackingHeapObjectsParams {
    pub unsafe fn deserializer_descriptor() -> *const DeserializerDescriptor {
        if startTrackingHeapObjectsParams_deserializer_descriptor_s_desc_guard.begin() {
            DeserializerDescriptor::ctor(
                startTrackingHeapObjectsParams_deserializer_descriptor_s_desc.start(),
                startTrackingHeapObjectsParams_deserializer_descriptor_fields.p()
                    as *const DeserializerDescriptor_Field,
                size_of::<[DeserializerDescriptor_Field; 1]>() / size_of::<DeserializerDescriptor_Field>(),
            );
            startTrackingHeapObjectsParams_deserializer_descriptor_s_desc_guard.end();
        }
        startTrackingHeapObjectsParams_deserializer_descriptor_s_desc.p()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct startTrackingHeapObjectsParams_deserializer_descriptor_Lambda {
    pub _empty: u8,
}

impl startTrackingHeapObjectsParams_deserializer_descriptor_Lambda {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraits_optional_bool::Deserialize(
            __state,
            &raw mut (*(__obj as *mut startTrackingHeapObjectsParams)).trackAllocations,
        )
    }
}

pub static startTrackingHeapObjectsParams_deserializer_descriptor_s_desc: rt::Late<DeserializerDescriptor> =
    rt::Late::zeroed();

pub static startTrackingHeapObjectsParams_deserializer_descriptor_s_desc_guard: rt::StaticGuard =
    rt::StaticGuard::new();

impl DomainDispatcherImpl {
    pub unsafe fn startTrackingHeapObjects(this: *mut Self, dispatchable: *mut Dispatchable) {
        // Prepare input parameters.
        rt::large!(deserializer, DeserializerState);
        {
            rt::temp!(t_2, unique_ptr_DeferredMessage);
            *t_2.p() = DeferredMessage::FromSpan(Dispatchable::Params(dispatchable));
            let this_1 = (*t_2.live()).op_arrow() as *const DeferredMessage;
            ((**(this_1 as *const *const DeferredMessage_vtable)).MakeDeserializer)(deserializer, this_1);
        }
        let _deserializer = rt::guard(deserializer);
        let mut params = startTrackingHeapObjectsParams::new();
        if !DeserializableProtocolObject_startTrackingHeapObjectsParams::Deserialize(deserializer, &raw mut params) {
            DomainDispatcher::ReportInvalidParams(this as *mut DomainDispatcher, dispatchable, deserializer);
            return;
        }
        let mut weak = DomainDispatcher::weakPtr(this as *mut DomainDispatcher);
        let _weak = rt::guard(&raw mut weak);
        let mut response = rt::room!(DispatchResponse);
        V8HeapProfilerAgentImpl::startTrackingHeapObjects(
            &raw mut response,
            (*this).m_backend as *mut V8HeapProfilerAgentImpl,
            params.trackAllocations,
        );
        let _response = rt::guard(&raw mut response);
        if DispatchResponse::IsFallThrough(&raw const response) {
            Dispatchable::DispatchFallThrough(dispatchable, DispatchResponse::Message(&raw const response));
            return;
        }
        if !DomainDispatcher_WeakPtr::get(weak.op_arrow()).is_null() {
            DomainDispatcher::sendResponse(
                DomainDispatcher_WeakPtr::get(weak.op_arrow()),
                Dispatchable::CallId(dispatchable),
                &raw const response,
                unique_ptr_Serializable::new_default_delete_Serializable_0_mutrtcvoid(
                    std::ptr::null_mut::<rt::c_void>(),
                ),
            );
        }
    }

    pub unsafe fn stopSampling(this: *mut Self, dispatchable: *mut Dispatchable) {
        // Prepare input parameters.
        // Declare output parameters.
        let mut out_profile = unique_ptr_SamplingHeapProfile::new_d49a();
        let _out_profile = rt::guard(&raw mut out_profile);
        let mut weak = DomainDispatcher::weakPtr(this as *mut DomainDispatcher);
        let _weak = rt::guard(&raw mut weak);
        let mut response = rt::room!(DispatchResponse);
        V8HeapProfilerAgentImpl::stopSampling(
            &raw mut response,
            (*this).m_backend as *mut V8HeapProfilerAgentImpl,
            &raw mut out_profile,
        );
        let _response = rt::guard(&raw mut response);
        if DispatchResponse::IsFallThrough(&raw const response) {
            Dispatchable::DispatchFallThrough(dispatchable, DispatchResponse::Message(&raw const response));
            return;
        }
        if !DomainDispatcher_WeakPtr::get(weak.op_arrow()).is_null() {
            let mut result = unique_ptr_Serializable::new_default_delete_Serializable_0();
            let _result = rt::guard(&raw mut result);
            if DispatchResponse::IsSuccess(&raw const response) {
                let mut serializer = rt::room!(ObjectSerializer);
                ObjectSerializer::ctor(&raw mut serializer);
                let _serializer = rt::guard(&raw mut serializer);
                ObjectSerializer::AddField_unique_ptr_SamplingHeapProfile(
                    &raw mut serializer,
                    MakeSpan_8(c"profile".as_ptr() as *const [i8; 8]),
                    out_profile,
                );
                unique_ptr_Serializable::op_assign(
                    &raw mut result,
                    &mut rt::scoped(ObjectSerializer::Finish(&raw mut serializer)).0,
                );
            } else {
                unique_ptr_Serializable::op_assign(
                    &raw mut result,
                    &mut rt::scoped(Serializable::From(&mut rt::scoped(vector_u8::new()).0)).0,
                );
            }
            DomainDispatcher::sendResponse(
                DomainDispatcher_WeakPtr::get(weak.op_arrow()),
                Dispatchable::CallId(dispatchable),
                &raw const response,
                unique_ptr_Serializable::new(&raw mut result),
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct stopTrackingHeapObjectsParams {
    pub reportProgress: optional_bool,
    pub treatGlobalObjectsAsRoots: optional_bool,
    pub captureNumericValue: optional_bool,
    pub exposeInternals: optional_bool,
}

impl stopTrackingHeapObjectsParams {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            reportProgress: optional_bool::new(),
            treatGlobalObjectsAsRoots: optional_bool::new(),
            captureNumericValue: optional_bool::new(),
            exposeInternals: optional_bool::new(),
        }
    }
}

pub static stopTrackingHeapObjectsParams_deserializer_descriptor_fields: rt::Const<[DeserializerDescriptor_Field; 4]> =
    rt::Const::new([
        DeserializerDescriptor_Field {
            name: span_const_i8 { __data_: c"captureNumericValue".as_ptr(), __size_: 19 },
            is_optional: true,
            deserializer: Some(stopTrackingHeapObjectsParams_deserializer_descriptor_Lambda_579::__invoke),
        },
        DeserializerDescriptor_Field {
            name: span_const_i8 { __data_: c"exposeInternals".as_ptr(), __size_: 15 },
            is_optional: true,
            deserializer: Some(stopTrackingHeapObjectsParams_deserializer_descriptor_Lambda_580::__invoke),
        },
        DeserializerDescriptor_Field {
            name: span_const_i8 { __data_: c"reportProgress".as_ptr(), __size_: 14 },
            is_optional: true,
            deserializer: Some(stopTrackingHeapObjectsParams_deserializer_descriptor_Lambda_581::__invoke),
        },
        DeserializerDescriptor_Field {
            name: span_const_i8 { __data_: c"treatGlobalObjectsAsRoots".as_ptr(), __size_: 25 },
            is_optional: true,
            deserializer: Some(stopTrackingHeapObjectsParams_deserializer_descriptor_Lambda_582::__invoke),
        },
    ]);

impl stopTrackingHeapObjectsParams {
    pub unsafe fn deserializer_descriptor() -> *const DeserializerDescriptor {
        if stopTrackingHeapObjectsParams_deserializer_descriptor_s_desc_guard.begin() {
            DeserializerDescriptor::ctor(
                stopTrackingHeapObjectsParams_deserializer_descriptor_s_desc.start(),
                stopTrackingHeapObjectsParams_deserializer_descriptor_fields.p() as *const DeserializerDescriptor_Field,
                size_of::<[DeserializerDescriptor_Field; 4]>() / size_of::<DeserializerDescriptor_Field>(),
            );
            stopTrackingHeapObjectsParams_deserializer_descriptor_s_desc_guard.end();
        }
        stopTrackingHeapObjectsParams_deserializer_descriptor_s_desc.p()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct stopTrackingHeapObjectsParams_deserializer_descriptor_Lambda_579 {
    pub _empty: u8,
}

impl stopTrackingHeapObjectsParams_deserializer_descriptor_Lambda_579 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraits_optional_bool::Deserialize(
            __state,
            &raw mut (*(__obj as *mut stopTrackingHeapObjectsParams)).captureNumericValue,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct stopTrackingHeapObjectsParams_deserializer_descriptor_Lambda_580 {
    pub _empty: u8,
}

impl stopTrackingHeapObjectsParams_deserializer_descriptor_Lambda_580 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraits_optional_bool::Deserialize(
            __state,
            &raw mut (*(__obj as *mut stopTrackingHeapObjectsParams)).exposeInternals,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct stopTrackingHeapObjectsParams_deserializer_descriptor_Lambda_581 {
    pub _empty: u8,
}

impl stopTrackingHeapObjectsParams_deserializer_descriptor_Lambda_581 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraits_optional_bool::Deserialize(
            __state,
            &raw mut (*(__obj as *mut stopTrackingHeapObjectsParams)).reportProgress,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct stopTrackingHeapObjectsParams_deserializer_descriptor_Lambda_582 {
    pub _empty: u8,
}

impl stopTrackingHeapObjectsParams_deserializer_descriptor_Lambda_582 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraits_optional_bool::Deserialize(
            __state,
            &raw mut (*(__obj as *mut stopTrackingHeapObjectsParams)).treatGlobalObjectsAsRoots,
        )
    }
}

pub static stopTrackingHeapObjectsParams_deserializer_descriptor_s_desc: rt::Late<DeserializerDescriptor> =
    rt::Late::zeroed();

pub static stopTrackingHeapObjectsParams_deserializer_descriptor_s_desc_guard: rt::StaticGuard = rt::StaticGuard::new();

impl DomainDispatcherImpl {
    pub unsafe fn stopTrackingHeapObjects(this: *mut Self, dispatchable: *mut Dispatchable) {
        // Prepare input parameters.
        rt::large!(deserializer, DeserializerState);
        {
            rt::temp!(t_2, unique_ptr_DeferredMessage);
            *t_2.p() = DeferredMessage::FromSpan(Dispatchable::Params(dispatchable));
            let this_1 = (*t_2.live()).op_arrow() as *const DeferredMessage;
            ((**(this_1 as *const *const DeferredMessage_vtable)).MakeDeserializer)(deserializer, this_1);
        }
        let _deserializer = rt::guard(deserializer);
        let mut params = stopTrackingHeapObjectsParams::new();
        if !DeserializableProtocolObject_stopTrackingHeapObjectsParams::Deserialize(deserializer, &raw mut params) {
            DomainDispatcher::ReportInvalidParams(this as *mut DomainDispatcher, dispatchable, deserializer);
            return;
        }
        let mut weak = DomainDispatcher::weakPtr(this as *mut DomainDispatcher);
        let _weak = rt::guard(&raw mut weak);
        let mut response = rt::room!(DispatchResponse);
        V8HeapProfilerAgentImpl::stopTrackingHeapObjects(
            &raw mut response,
            (*this).m_backend as *mut V8HeapProfilerAgentImpl,
            params.reportProgress,
            params.treatGlobalObjectsAsRoots,
            params.captureNumericValue,
            params.exposeInternals,
        );
        let _response = rt::guard(&raw mut response);
        if DispatchResponse::IsFallThrough(&raw const response) {
            Dispatchable::DispatchFallThrough(dispatchable, DispatchResponse::Message(&raw const response));
            return;
        }
        if !DomainDispatcher_WeakPtr::get(weak.op_arrow()).is_null() {
            DomainDispatcher::sendResponse(
                DomainDispatcher_WeakPtr::get(weak.op_arrow()),
                Dispatchable::CallId(dispatchable),
                &raw const response,
                unique_ptr_Serializable::new_default_delete_Serializable_0_mutrtcvoid(
                    std::ptr::null_mut::<rt::c_void>(),
                ),
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TakeHeapSnapshotCallbackImpl {
    pub base_TakeHeapSnapshotCallback: Backend_TakeHeapSnapshotCallback,
    pub base_Callback: DomainDispatcher_Callback,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TakeHeapSnapshotCallbackImpl_vtable {
    pub sendSuccess: unsafe fn(*mut TakeHeapSnapshotCallbackImpl),
    pub sendFailure: unsafe fn(*mut TakeHeapSnapshotCallbackImpl, *const DispatchResponse),
    pub fallThrough: unsafe fn(*mut TakeHeapSnapshotCallbackImpl),
    pub destroy: unsafe fn(*mut TakeHeapSnapshotCallbackImpl),
    pub delete: unsafe fn(*mut TakeHeapSnapshotCallbackImpl),
}

pub static TakeHeapSnapshotCallbackImpl_VTABLE: rt::Const<(
    rt::VTable<TakeHeapSnapshotCallbackImpl_vtable>,
    rt::VTable<DomainDispatcher_Callback_vtable>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TakeHeapSnapshotCallbackImpl_vtable {
            sendSuccess: TakeHeapSnapshotCallbackImpl::sendSuccess,
            sendFailure: TakeHeapSnapshotCallbackImpl::sendFailure,
            fallThrough: TakeHeapSnapshotCallbackImpl::fallThrough,
            destroy: TakeHeapSnapshotCallbackImpl::dtor,
            delete: |p0| unsafe {
                TakeHeapSnapshotCallbackImpl::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
        },
    },
    rt::VTable {
        offset_to_top: -8,
        type_info: std::ptr::null(),
        slots: DomainDispatcher_Callback_vtable {
            destroy: |p0| unsafe {
                TakeHeapSnapshotCallbackImpl::dtor((p0 as *mut u8).sub(8) as *mut TakeHeapSnapshotCallbackImpl)
            },
            delete: |p0| unsafe {
                TakeHeapSnapshotCallbackImpl::dtor((p0 as *mut u8).sub(8) as *mut TakeHeapSnapshotCallbackImpl);
                rt::operator_delete((p0 as *mut u8).sub(8) as *mut rt::c_void);
            },
        },
    },
));

impl TakeHeapSnapshotCallbackImpl {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        DomainDispatcher_Callback::dtor(&raw mut (*this).base_Callback);
        Backend_TakeHeapSnapshotCallback::dtor(this as *mut Backend_TakeHeapSnapshotCallback);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, mut backendImpl: unique_ptr_WeakPtr, dispatchable: *mut Dispatchable) {
        let _backendImpl = rt::guard(&raw mut backendImpl);
        *(this as *mut Backend_TakeHeapSnapshotCallback) = Backend_TakeHeapSnapshotCallback::new();
        DomainDispatcher_Callback::ctor(
            &raw mut (*this).base_Callback,
            unique_ptr_WeakPtr::new(&raw mut backendImpl),
            dispatchable,
        );
        (*this).base_TakeHeapSnapshotCallback.vptr =
            &raw const TakeHeapSnapshotCallbackImpl_VTABLE.0.0.slots as *const rt::Table;
        (*this).base_Callback.vptr = &raw const TakeHeapSnapshotCallbackImpl_VTABLE.0.1.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn sendSuccess(this: *mut Self) {
        let mut serializer = rt::room!(ObjectSerializer);
        ObjectSerializer::ctor(&raw mut serializer);
        let _serializer = rt::guard(&raw mut serializer);
        {
            rt::temp!(t_1, DispatchResponse);
            DomainDispatcher_Callback::sendIfActive(
                &raw mut (*this).base_Callback,
                ObjectSerializer::Finish(&raw mut serializer),
                {
                    DispatchResponse::Success(t_1.p());
                    t_1.live()
                },
            );
        }
    }

    #[inline]
    pub unsafe fn fallThrough(this: *mut Self) {
        DomainDispatcher_Callback::fallThroughIfActive(&raw mut (*this).base_Callback);
    }

    #[inline]
    pub unsafe fn sendFailure(this: *mut Self, response: *const DispatchResponse) {
        DomainDispatcher_Callback::sendIfActive(
            &raw mut (*this).base_Callback,
            unique_ptr_Serializable::new_default_delete_Serializable_0_mutrtcvoid(std::ptr::null_mut::<rt::c_void>()),
            response,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct takeHeapSnapshotParams {
    pub reportProgress: optional_bool,
    pub treatGlobalObjectsAsRoots: optional_bool,
    pub captureNumericValue: optional_bool,
    pub exposeInternals: optional_bool,
}

impl takeHeapSnapshotParams {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            reportProgress: optional_bool::new(),
            treatGlobalObjectsAsRoots: optional_bool::new(),
            captureNumericValue: optional_bool::new(),
            exposeInternals: optional_bool::new(),
        }
    }
}

pub static takeHeapSnapshotParams_deserializer_descriptor_fields: rt::Const<[DeserializerDescriptor_Field; 4]> =
    rt::Const::new([
        DeserializerDescriptor_Field {
            name: span_const_i8 { __data_: c"captureNumericValue".as_ptr(), __size_: 19 },
            is_optional: true,
            deserializer: Some(takeHeapSnapshotParams_deserializer_descriptor_Lambda_642::__invoke),
        },
        DeserializerDescriptor_Field {
            name: span_const_i8 { __data_: c"exposeInternals".as_ptr(), __size_: 15 },
            is_optional: true,
            deserializer: Some(takeHeapSnapshotParams_deserializer_descriptor_Lambda_643::__invoke),
        },
        DeserializerDescriptor_Field {
            name: span_const_i8 { __data_: c"reportProgress".as_ptr(), __size_: 14 },
            is_optional: true,
            deserializer: Some(takeHeapSnapshotParams_deserializer_descriptor_Lambda_644::__invoke),
        },
        DeserializerDescriptor_Field {
            name: span_const_i8 { __data_: c"treatGlobalObjectsAsRoots".as_ptr(), __size_: 25 },
            is_optional: true,
            deserializer: Some(takeHeapSnapshotParams_deserializer_descriptor_Lambda_645::__invoke),
        },
    ]);

impl takeHeapSnapshotParams {
    pub unsafe fn deserializer_descriptor() -> *const DeserializerDescriptor {
        if takeHeapSnapshotParams_deserializer_descriptor_s_desc_guard.begin() {
            DeserializerDescriptor::ctor(
                takeHeapSnapshotParams_deserializer_descriptor_s_desc.start(),
                takeHeapSnapshotParams_deserializer_descriptor_fields.p() as *const DeserializerDescriptor_Field,
                size_of::<[DeserializerDescriptor_Field; 4]>() / size_of::<DeserializerDescriptor_Field>(),
            );
            takeHeapSnapshotParams_deserializer_descriptor_s_desc_guard.end();
        }
        takeHeapSnapshotParams_deserializer_descriptor_s_desc.p()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct takeHeapSnapshotParams_deserializer_descriptor_Lambda_642 {
    pub _empty: u8,
}

impl takeHeapSnapshotParams_deserializer_descriptor_Lambda_642 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraits_optional_bool::Deserialize(
            __state,
            &raw mut (*(__obj as *mut takeHeapSnapshotParams)).captureNumericValue,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct takeHeapSnapshotParams_deserializer_descriptor_Lambda_643 {
    pub _empty: u8,
}

impl takeHeapSnapshotParams_deserializer_descriptor_Lambda_643 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraits_optional_bool::Deserialize(
            __state,
            &raw mut (*(__obj as *mut takeHeapSnapshotParams)).exposeInternals,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct takeHeapSnapshotParams_deserializer_descriptor_Lambda_644 {
    pub _empty: u8,
}

impl takeHeapSnapshotParams_deserializer_descriptor_Lambda_644 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraits_optional_bool::Deserialize(
            __state,
            &raw mut (*(__obj as *mut takeHeapSnapshotParams)).reportProgress,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct takeHeapSnapshotParams_deserializer_descriptor_Lambda_645 {
    pub _empty: u8,
}

impl takeHeapSnapshotParams_deserializer_descriptor_Lambda_645 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraits_optional_bool::Deserialize(
            __state,
            &raw mut (*(__obj as *mut takeHeapSnapshotParams)).treatGlobalObjectsAsRoots,
        )
    }
}

pub static takeHeapSnapshotParams_deserializer_descriptor_s_desc: rt::Late<DeserializerDescriptor> = rt::Late::zeroed();

pub static takeHeapSnapshotParams_deserializer_descriptor_s_desc_guard: rt::StaticGuard = rt::StaticGuard::new();

impl DomainDispatcherImpl {
    pub unsafe fn takeHeapSnapshot(this: *mut Self, dispatchable: *mut Dispatchable) {
        // Prepare input parameters.
        rt::large!(deserializer, DeserializerState);
        {
            rt::temp!(t_2, unique_ptr_DeferredMessage);
            *t_2.p() = DeferredMessage::FromSpan(Dispatchable::Params(dispatchable));
            let this_1 = (*t_2.live()).op_arrow() as *const DeferredMessage;
            ((**(this_1 as *const *const DeferredMessage_vtable)).MakeDeserializer)(deserializer, this_1);
        }
        let _deserializer = rt::guard(deserializer);
        let mut params = takeHeapSnapshotParams::new();
        if !DeserializableProtocolObject_takeHeapSnapshotParams::Deserialize(deserializer, &raw mut params) {
            DomainDispatcher::ReportInvalidParams(this as *mut DomainDispatcher, dispatchable, deserializer);
            return;
        }
        V8HeapProfilerAgentImpl::takeHeapSnapshot(
            (*this).m_backend as *mut V8HeapProfilerAgentImpl,
            params.reportProgress,
            params.treatGlobalObjectsAsRoots,
            params.captureNumericValue,
            params.exposeInternals,
            unique_ptr_TakeHeapSnapshotCallback::new_8e31(
                &mut rt::scoped(make_unique_07cb(
                    &mut rt::scoped(DomainDispatcher::weakPtr(this as *mut DomainDispatcher)).0,
                    dispatchable,
                ))
                .0,
            ),
        );
    }
}

// This helper method (with a static map of redirects) is used from Dispatcher::wire
// immediately below.
pub unsafe fn SortedRedirects() -> *const vector_pair_span_const_u8_span_const_u8 {
    if SortedRedirects_redirects_guard.begin() {
        *SortedRedirects_redirects.p() = SortedRedirects_Lambda::call(&SortedRedirects_Lambda { _empty: 0 });
        SortedRedirects_redirects_guard.end();
    }
    *SortedRedirects_redirects.p()
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SortedRedirects_Lambda {
    pub _empty: u8,
}

pub static SortedRedirects_redirects: rt::Global<*mut vector_pair_span_const_u8_span_const_u8> = rt::Global::zeroed();

pub static SortedRedirects_redirects_guard: rt::StaticGuard = rt::StaticGuard::new();

impl SortedRedirects_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) -> *mut vector_pair_span_const_u8_span_const_u8 {
        let redirects: *mut vector_pair_span_const_u8_span_const_u8 = rt::new_at(
            rt::operator_new(size_of::<vector_pair_span_const_u8_span_const_u8>())
                as *mut vector_pair_span_const_u8_span_const_u8,
            vector_pair_span_const_u8_span_const_u8::new(),
        );
        redirects
    }
}

impl Dispatcher {
    // static
    pub unsafe fn wire(uber: *mut UberDispatcher, backend: *mut Backend) {
        let mut dispatcher = make_unique_ab55(UberDispatcher::channel(uber), backend);
        let _dispatcher = rt::guard(&raw mut dispatcher);
        UberDispatcher::WireBackend(
            uber,
            SpanFrom(c"HeapProfiler".as_ptr()),
            SortedRedirects(),
            unique_ptr_DomainDispatcher::new_c536(&raw mut dispatcher),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SamplingHeapProfileNode_vtable {
    pub AppendSerialized: unsafe fn(*const SamplingHeapProfileNode, *mut vector_u8),
    pub destroy: unsafe fn(*mut SamplingHeapProfileNode),
    pub delete: unsafe fn(*mut SamplingHeapProfileNode),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SamplingHeapProfileNode {
    pub base: ProtocolObject_SamplingHeapProfileNode,
    pub m_callFrame: __Cr_unique_ptr_CallFrame_2b440,
    pub m_selfSize: f64,
    pub m_id: i32,
    pub m_children: unique_ptr_13db,
}

pub static SamplingHeapProfileNode_VTABLE: rt::Const<(rt::VTable<SamplingHeapProfileNode_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: SamplingHeapProfileNode_vtable {
            AppendSerialized: SamplingHeapProfileNode::AppendSerialized,
            destroy: SamplingHeapProfileNode::dtor,
            delete: |p0| unsafe {
                SamplingHeapProfileNode::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SamplingHeapProfileNode_SamplingHeapProfileNodeBuilder_0 {
    pub m_result: unique_ptr_SamplingHeapProfileNode,
}

impl rt::Destroy for SamplingHeapProfileNode_SamplingHeapProfileNodeBuilder_0 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SamplingHeapProfileNode_SamplingHeapProfileNodeBuilder_0) {
        SamplingHeapProfileNode_SamplingHeapProfileNodeBuilder_0::dtor(this)
    }
}

impl SamplingHeapProfileNode_SamplingHeapProfileNodeBuilder_0 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { unique_ptr_SamplingHeapProfileNode::dtor(&raw mut (*this).m_result); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SamplingHeapProfileNode_SamplingHeapProfileNodeBuilder_22 {
    pub m_result: unique_ptr_SamplingHeapProfileNode,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SamplingHeapProfileNode_SamplingHeapProfileNodeBuilder_2 {
    pub m_result: unique_ptr_SamplingHeapProfileNode,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SamplingHeapProfileNode_SamplingHeapProfileNodeBuilder_30 {
    pub m_result: unique_ptr_SamplingHeapProfileNode,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SamplingHeapProfileNode_SamplingHeapProfileNodeBuilder_6 {
    pub m_result: unique_ptr_SamplingHeapProfileNode,
}

impl SamplingHeapProfileNode_SamplingHeapProfileNodeBuilder_30 {
    #[inline]
    pub unsafe fn build(this: *mut Self) -> unique_ptr_SamplingHeapProfileNode {
        unique_ptr_SamplingHeapProfileNode::new(&raw mut (*this).m_result)
    }
}

impl SamplingHeapProfileNode_SamplingHeapProfileNodeBuilder_0 {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            m_result: unique_ptr_SamplingHeapProfileNode::new_00b5(rt::new_at(
                rt::operator_new(size_of::<SamplingHeapProfileNode>()) as *mut SamplingHeapProfileNode,
                SamplingHeapProfileNode::new(),
            )),
        }
    }

    #[inline]
    pub unsafe fn castState_2(this: *mut Self) -> *mut SamplingHeapProfileNode_SamplingHeapProfileNodeBuilder_2 {
        this as *mut SamplingHeapProfileNode_SamplingHeapProfileNodeBuilder_2
    }
}

impl SamplingHeapProfileNode_SamplingHeapProfileNodeBuilder_22 {
    #[inline]
    pub unsafe fn castState_8(this: *mut Self) -> *mut SamplingHeapProfileNode_SamplingHeapProfileNodeBuilder_30 {
        this as *mut SamplingHeapProfileNode_SamplingHeapProfileNodeBuilder_30
    }
}

impl SamplingHeapProfileNode_SamplingHeapProfileNodeBuilder_2 {
    #[inline]
    pub unsafe fn castState_4(this: *mut Self) -> *mut SamplingHeapProfileNode_SamplingHeapProfileNodeBuilder_6 {
        this as *mut SamplingHeapProfileNode_SamplingHeapProfileNodeBuilder_6
    }
}

impl SamplingHeapProfileNode_SamplingHeapProfileNodeBuilder_6 {
    #[inline]
    pub unsafe fn castState_16(this: *mut Self) -> *mut SamplingHeapProfileNode_SamplingHeapProfileNodeBuilder_22 {
        this as *mut SamplingHeapProfileNode_SamplingHeapProfileNodeBuilder_22
    }
}

impl SamplingHeapProfileNode {
    #[inline]
    pub unsafe fn create() -> SamplingHeapProfileNode_SamplingHeapProfileNodeBuilder_0 {
        SamplingHeapProfileNode_SamplingHeapProfileNodeBuilder_0::new()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SamplingHeapProfileSample_vtable {
    pub AppendSerialized: unsafe fn(*const SamplingHeapProfileSample, *mut vector_u8),
    pub destroy: unsafe fn(*mut SamplingHeapProfileSample),
    pub delete: unsafe fn(*mut SamplingHeapProfileSample),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SamplingHeapProfileSample {
    pub base: ProtocolObject_SamplingHeapProfileSample,
    pub m_size: f64,
    pub m_nodeId: i32,
    pub m_ordinal: f64,
}

pub static SamplingHeapProfileSample_VTABLE: rt::Const<(rt::VTable<SamplingHeapProfileSample_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: SamplingHeapProfileSample_vtable {
            AppendSerialized: SamplingHeapProfileSample::AppendSerialized,
            destroy: SamplingHeapProfileSample::dtor,
            delete: |p0| unsafe {
                SamplingHeapProfileSample::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SamplingHeapProfileSample_SamplingHeapProfileSampleBuilder_0 {
    pub m_result: unique_ptr_SamplingHeapProfileSample,
}

impl rt::Destroy for SamplingHeapProfileSample_SamplingHeapProfileSampleBuilder_0 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SamplingHeapProfileSample_SamplingHeapProfileSampleBuilder_0) {
        SamplingHeapProfileSample_SamplingHeapProfileSampleBuilder_0::dtor(this)
    }
}

impl SamplingHeapProfileSample_SamplingHeapProfileSampleBuilder_0 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { unique_ptr_SamplingHeapProfileSample::dtor(&raw mut (*this).m_result); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SamplingHeapProfileSample_SamplingHeapProfileSampleBuilder_14 {
    pub m_result: unique_ptr_SamplingHeapProfileSample,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SamplingHeapProfileSample_SamplingHeapProfileSampleBuilder_2 {
    pub m_result: unique_ptr_SamplingHeapProfileSample,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SamplingHeapProfileSample_SamplingHeapProfileSampleBuilder_6 {
    pub m_result: unique_ptr_SamplingHeapProfileSample,
}

impl SamplingHeapProfileSample_SamplingHeapProfileSampleBuilder_14 {
    #[inline]
    pub unsafe fn build(this: *mut Self) -> unique_ptr_SamplingHeapProfileSample {
        unique_ptr_SamplingHeapProfileSample::new(&raw mut (*this).m_result)
    }
}

impl SamplingHeapProfileSample_SamplingHeapProfileSampleBuilder_0 {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            m_result: unique_ptr_SamplingHeapProfileSample::new_81c7(rt::new_at(
                rt::operator_new(size_of::<SamplingHeapProfileSample>()) as *mut SamplingHeapProfileSample,
                SamplingHeapProfileSample::new(),
            )),
        }
    }

    #[inline]
    pub unsafe fn castState_2(this: *mut Self) -> *mut SamplingHeapProfileSample_SamplingHeapProfileSampleBuilder_2 {
        this as *mut SamplingHeapProfileSample_SamplingHeapProfileSampleBuilder_2
    }
}

impl SamplingHeapProfileSample_SamplingHeapProfileSampleBuilder_2 {
    #[inline]
    pub unsafe fn castState_4(this: *mut Self) -> *mut SamplingHeapProfileSample_SamplingHeapProfileSampleBuilder_6 {
        this as *mut SamplingHeapProfileSample_SamplingHeapProfileSampleBuilder_6
    }
}

impl SamplingHeapProfileSample_SamplingHeapProfileSampleBuilder_6 {
    #[inline]
    pub unsafe fn castState_8(this: *mut Self) -> *mut SamplingHeapProfileSample_SamplingHeapProfileSampleBuilder_14 {
        this as *mut SamplingHeapProfileSample_SamplingHeapProfileSampleBuilder_14
    }
}

impl SamplingHeapProfileSample {
    #[inline]
    pub unsafe fn create() -> SamplingHeapProfileSample_SamplingHeapProfileSampleBuilder_0 {
        SamplingHeapProfileSample_SamplingHeapProfileSampleBuilder_0::new()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SamplingHeapProfile_vtable {
    pub AppendSerialized: unsafe fn(*const SamplingHeapProfile, *mut vector_u8),
    pub destroy: unsafe fn(*mut SamplingHeapProfile),
    pub delete: unsafe fn(*mut SamplingHeapProfile),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SamplingHeapProfile {
    pub base: ProtocolObject_SamplingHeapProfile,
    pub m_head: unique_ptr_SamplingHeapProfileNode,
    pub m_samples: unique_ptr_c51f,
}

pub static SamplingHeapProfile_VTABLE: rt::Const<(rt::VTable<SamplingHeapProfile_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: SamplingHeapProfile_vtable {
            AppendSerialized: SamplingHeapProfile::AppendSerialized,
            destroy: SamplingHeapProfile::dtor,
            delete: |p0| unsafe {
                SamplingHeapProfile::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SamplingHeapProfile_SamplingHeapProfileBuilder_0 {
    pub m_result: unique_ptr_SamplingHeapProfile,
}

impl rt::Destroy for SamplingHeapProfile_SamplingHeapProfileBuilder_0 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SamplingHeapProfile_SamplingHeapProfileBuilder_0) {
        SamplingHeapProfile_SamplingHeapProfileBuilder_0::dtor(this)
    }
}

impl SamplingHeapProfile_SamplingHeapProfileBuilder_0 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { unique_ptr_SamplingHeapProfile::dtor(&raw mut (*this).m_result); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SamplingHeapProfile_SamplingHeapProfileBuilder_2 {
    pub m_result: unique_ptr_SamplingHeapProfile,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SamplingHeapProfile_SamplingHeapProfileBuilder_6 {
    pub m_result: unique_ptr_SamplingHeapProfile,
}

impl SamplingHeapProfile_SamplingHeapProfileBuilder_6 {
    #[inline]
    pub unsafe fn build(this: *mut Self) -> unique_ptr_SamplingHeapProfile {
        unique_ptr_SamplingHeapProfile::new(&raw mut (*this).m_result)
    }
}

impl SamplingHeapProfile_SamplingHeapProfileBuilder_0 {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            m_result: unique_ptr_SamplingHeapProfile::new_caf1(rt::new_at(
                rt::operator_new(size_of::<SamplingHeapProfile>()) as *mut SamplingHeapProfile,
                SamplingHeapProfile::new(),
            )),
        }
    }

    #[inline]
    pub unsafe fn castState_2(this: *mut Self) -> *mut SamplingHeapProfile_SamplingHeapProfileBuilder_2 {
        this as *mut SamplingHeapProfile_SamplingHeapProfileBuilder_2
    }
}

impl SamplingHeapProfile_SamplingHeapProfileBuilder_2 {
    #[inline]
    pub unsafe fn castState_4(this: *mut Self) -> *mut SamplingHeapProfile_SamplingHeapProfileBuilder_6 {
        this as *mut SamplingHeapProfile_SamplingHeapProfileBuilder_6
    }
}

impl SamplingHeapProfile {
    #[inline]
    pub unsafe fn create() -> SamplingHeapProfile_SamplingHeapProfileBuilder_0 {
        SamplingHeapProfile_SamplingHeapProfileBuilder_0::new()
    }
}

impl SamplingHeapProfileNode {
    // ------------- Type and builder method definitions.
    //
    // These methods separate from the type declaration because of
    // https://github.com/llvm/llvm-project/issues/59966. The DevTools protocol has
    // mutually recursive types, so we cannot simply reorder the types.
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.base.vptr = &raw const SamplingHeapProfileNode_VTABLE.0.0.slots as *const rt::Table;
        unique_ptr_13db::dtor(&raw mut (*this).m_children);
        __Cr_unique_ptr_CallFrame_2b440::dtor(&raw mut (*this).m_callFrame);
        ProtocolObject_SamplingHeapProfileNode::dtor(this as *mut ProtocolObject_SamplingHeapProfileNode);
    }

    #[inline]
    pub unsafe fn setCallFrame(this: *mut Self, mut value: __Cr_unique_ptr_CallFrame_2b440) {
        let _value = rt::guard(&raw mut value);
        __Cr_unique_ptr_CallFrame_2b440::op_assign(&raw mut (*this).m_callFrame, &raw mut value);
    }

    #[inline]
    pub unsafe fn setSelfSize(this: *mut Self, value: f64) { (*this).m_selfSize = value; }

    #[inline]
    pub unsafe fn setId(this: *mut Self, value: i32) { (*this).m_id = value; }

    #[inline]
    pub unsafe fn setChildren(this: *mut Self, mut value: unique_ptr_13db) {
        let _value = rt::guard(&raw mut value);
        unique_ptr_13db::op_assign(&raw mut (*this).m_children, &raw mut value);
    }
}

impl SamplingHeapProfileNode_SamplingHeapProfileNodeBuilder_0 {
    #[inline]
    pub unsafe fn setCallFrame(
        this: *mut Self,
        mut value: __Cr_unique_ptr_CallFrame_2b440,
    ) -> *mut SamplingHeapProfileNode_SamplingHeapProfileNodeBuilder_2 {
        let _value = rt::guard(&raw mut value);
        SamplingHeapProfileNode::setCallFrame(
            (*this).m_result.op_arrow(),
            __Cr_unique_ptr_CallFrame_2b440::new(&raw mut value),
        );
        Self::castState_2(this)
    }
}

impl SamplingHeapProfileNode_SamplingHeapProfileNodeBuilder_2 {
    #[inline]
    pub unsafe fn setSelfSize(
        this: *mut Self,
        value: f64,
    ) -> *mut SamplingHeapProfileNode_SamplingHeapProfileNodeBuilder_6 {
        SamplingHeapProfileNode::setSelfSize((*this).m_result.op_arrow(), value);
        Self::castState_4(this)
    }
}

impl SamplingHeapProfileNode_SamplingHeapProfileNodeBuilder_22 {
    #[inline]
    pub unsafe fn setId(this: *mut Self, value: i32) -> *mut SamplingHeapProfileNode_SamplingHeapProfileNodeBuilder_30 {
        SamplingHeapProfileNode::setId((*this).m_result.op_arrow(), value);
        Self::castState_8(this)
    }
}

impl SamplingHeapProfileNode_SamplingHeapProfileNodeBuilder_6 {
    #[inline]
    pub unsafe fn setChildren(
        this: *mut Self,
        mut value: unique_ptr_13db,
    ) -> *mut SamplingHeapProfileNode_SamplingHeapProfileNodeBuilder_22 {
        let _value = rt::guard(&raw mut value);
        SamplingHeapProfileNode::setChildren((*this).m_result.op_arrow(), unique_ptr_13db::new(&raw mut value));
        Self::castState_16(this)
    }
}

impl SamplingHeapProfileNode {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self {
            base: ProtocolObject_SamplingHeapProfileNode::new(),
            m_callFrame: __Cr_unique_ptr_CallFrame_2b440::new_default_delete_CallFrame_0(),
            m_selfSize: 0.0,
            m_id: 0,
            m_children: unique_ptr_13db::new_bc34(),
        };
        this.base.base.vptr = &raw const SamplingHeapProfileNode_VTABLE.0.0.slots as *const rt::Table;
        this.m_selfSize = 0.0;
        this.m_id = 0;
        this
    }
}

impl SamplingHeapProfileSample {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        ProtocolObject_SamplingHeapProfileSample::dtor(this as *mut ProtocolObject_SamplingHeapProfileSample);
    }

    #[inline]
    pub unsafe fn setSize(this: *mut Self, value: f64) { (*this).m_size = value; }

    #[inline]
    pub unsafe fn setNodeId(this: *mut Self, value: i32) { (*this).m_nodeId = value; }

    #[inline]
    pub unsafe fn setOrdinal(this: *mut Self, value: f64) { (*this).m_ordinal = value; }
}

impl SamplingHeapProfileSample_SamplingHeapProfileSampleBuilder_0 {
    #[inline]
    pub unsafe fn setSize(
        this: *mut Self,
        value: f64,
    ) -> *mut SamplingHeapProfileSample_SamplingHeapProfileSampleBuilder_2 {
        SamplingHeapProfileSample::setSize((*this).m_result.op_arrow(), value);
        Self::castState_2(this)
    }
}

impl SamplingHeapProfileSample_SamplingHeapProfileSampleBuilder_2 {
    #[inline]
    pub unsafe fn setNodeId(
        this: *mut Self,
        value: i32,
    ) -> *mut SamplingHeapProfileSample_SamplingHeapProfileSampleBuilder_6 {
        SamplingHeapProfileSample::setNodeId((*this).m_result.op_arrow(), value);
        Self::castState_4(this)
    }
}

impl SamplingHeapProfileSample_SamplingHeapProfileSampleBuilder_6 {
    #[inline]
    pub unsafe fn setOrdinal(
        this: *mut Self,
        value: f64,
    ) -> *mut SamplingHeapProfileSample_SamplingHeapProfileSampleBuilder_14 {
        SamplingHeapProfileSample::setOrdinal((*this).m_result.op_arrow(), value);
        Self::castState_8(this)
    }
}

impl SamplingHeapProfileSample {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this =
            Self { base: ProtocolObject_SamplingHeapProfileSample::new(), m_size: 0.0, m_nodeId: 0, m_ordinal: 0.0 };
        this.base.base.vptr = &raw const SamplingHeapProfileSample_VTABLE.0.0.slots as *const rt::Table;
        this.m_size = 0.0;
        this.m_nodeId = 0;
        this.m_ordinal = 0.0;
        this
    }
}

impl SamplingHeapProfile {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.base.vptr = &raw const SamplingHeapProfile_VTABLE.0.0.slots as *const rt::Table;
        unique_ptr_c51f::dtor(&raw mut (*this).m_samples);
        unique_ptr_SamplingHeapProfileNode::dtor(&raw mut (*this).m_head);
        ProtocolObject_SamplingHeapProfile::dtor(this as *mut ProtocolObject_SamplingHeapProfile);
    }

    #[inline]
    pub unsafe fn setHead(this: *mut Self, mut value: unique_ptr_SamplingHeapProfileNode) {
        let _value = rt::guard(&raw mut value);
        unique_ptr_SamplingHeapProfileNode::op_assign(&raw mut (*this).m_head, &raw mut value);
    }

    #[inline]
    pub unsafe fn setSamples(this: *mut Self, mut value: unique_ptr_c51f) {
        let _value = rt::guard(&raw mut value);
        unique_ptr_c51f::op_assign(&raw mut (*this).m_samples, &raw mut value);
    }
}

impl SamplingHeapProfile_SamplingHeapProfileBuilder_0 {
    #[inline]
    pub unsafe fn setHead(
        this: *mut Self,
        mut value: unique_ptr_SamplingHeapProfileNode,
    ) -> *mut SamplingHeapProfile_SamplingHeapProfileBuilder_2 {
        let _value = rt::guard(&raw mut value);
        SamplingHeapProfile::setHead(
            (*this).m_result.op_arrow(),
            unique_ptr_SamplingHeapProfileNode::new(&raw mut value),
        );
        Self::castState_2(this)
    }
}

impl SamplingHeapProfile_SamplingHeapProfileBuilder_2 {
    #[inline]
    pub unsafe fn setSamples(
        this: *mut Self,
        mut value: unique_ptr_c51f,
    ) -> *mut SamplingHeapProfile_SamplingHeapProfileBuilder_6 {
        let _value = rt::guard(&raw mut value);
        SamplingHeapProfile::setSamples((*this).m_result.op_arrow(), unique_ptr_c51f::new(&raw mut value));
        Self::castState_4(this)
    }
}

impl SamplingHeapProfile {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self {
            base: ProtocolObject_SamplingHeapProfile::new(),
            m_head: unique_ptr_SamplingHeapProfileNode::new_9bbf(),
            m_samples: unique_ptr_c51f::new_a7d1(),
        };
        this.base.base.vptr = &raw const SamplingHeapProfile_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Backend_vtable {
    pub destroy: unsafe fn(*mut Backend),
    pub delete: unsafe fn(*mut Backend),
    pub addInspectedHeapObject: unsafe fn(*mut DispatchResponse, *mut Backend, *const String16),
    pub collectGarbage: unsafe fn(*mut Backend, usize),
    pub disable: unsafe fn(*mut DispatchResponse, *mut Backend),
    pub enable: unsafe fn(*mut DispatchResponse, *mut Backend),
    pub getHeapObjectId: unsafe fn(*mut DispatchResponse, *mut Backend, *const String16, *mut String16),
    pub getObjectByHeapObjectId: unsafe fn(
        *mut DispatchResponse,
        *mut Backend,
        *const String16,
        *mut optional_String16,
        *mut __Cr_unique_ptr_RemoteObject_46b3c,
    ),
    pub getSamplingProfile: unsafe fn(*mut DispatchResponse, *mut Backend, *mut unique_ptr_SamplingHeapProfile),
    pub startSampling: unsafe fn(*mut DispatchResponse, *mut Backend, optional_f64, optional_f64, u16, u16),
    pub startTrackingHeapObjects: unsafe fn(*mut DispatchResponse, *mut Backend, u16),
    pub stopSampling: unsafe fn(*mut DispatchResponse, *mut Backend, *mut unique_ptr_SamplingHeapProfile),
    pub stopTrackingHeapObjects: unsafe fn(*mut DispatchResponse, *mut Backend, u16, u16, u16, u16),
    pub takeHeapSnapshot: unsafe fn(*mut Backend, u16, u16, u16, u16, usize),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Backend {
    pub vptr: *const rt::Table,
}

pub static Backend_VTABLE: rt::Const<(rt::VTable<Backend_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: Backend_vtable {
        destroy: Backend::dtor,
        delete: |p0| unsafe {
            Backend::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        addInspectedHeapObject: |p0, p1, p2| rt::pure_virtual(),
        collectGarbage: |p0, p1| rt::pure_virtual(),
        disable: |p0, p1| rt::pure_virtual(),
        enable: |p0, p1| rt::pure_virtual(),
        getHeapObjectId: |p0, p1, p2, p3| rt::pure_virtual(),
        getObjectByHeapObjectId: |p0, p1, p2, p3, p4| rt::pure_virtual(),
        getSamplingProfile: |p0, p1, p2| rt::pure_virtual(),
        startSampling: |p0, p1, p2, p3, p4, p5| rt::pure_virtual(),
        startTrackingHeapObjects: |p0, p1, p2| rt::pure_virtual(),
        stopSampling: |p0, p1, p2| rt::pure_virtual(),
        stopTrackingHeapObjects: |p0, p1, p2, p3, p4, p5| rt::pure_virtual(),
        takeHeapSnapshot: |p0, p1, p2, p3, p4, p5| rt::pure_virtual(),
    },
},));

impl Backend {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: &raw const Backend_VTABLE.0.0.slots as *const rt::Table } }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {}
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Backend_CollectGarbageCallback_vtable {
    pub sendSuccess: unsafe fn(*mut Backend_CollectGarbageCallback),
    pub sendFailure: unsafe fn(*mut Backend_CollectGarbageCallback, *const DispatchResponse),
    pub fallThrough: unsafe fn(*mut Backend_CollectGarbageCallback),
    pub destroy: unsafe fn(*mut Backend_CollectGarbageCallback),
    pub delete: unsafe fn(*mut Backend_CollectGarbageCallback),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Backend_CollectGarbageCallback {
    pub vptr: *const rt::Table,
}

pub static Backend_CollectGarbageCallback_VTABLE: rt::Const<(rt::VTable<Backend_CollectGarbageCallback_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Backend_CollectGarbageCallback_vtable {
            sendSuccess: |p0| rt::pure_virtual(),
            sendFailure: |p0, p1| rt::pure_virtual(),
            fallThrough: |p0| rt::pure_virtual(),
            destroy: Backend_CollectGarbageCallback::dtor,
            delete: |p0| unsafe {
                Backend_CollectGarbageCallback::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
        },
    },));

impl Backend_CollectGarbageCallback {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { vptr: &raw const Backend_CollectGarbageCallback_VTABLE.0.0.slots as *const rt::Table }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {}
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Backend_TakeHeapSnapshotCallback_vtable {
    pub sendSuccess: unsafe fn(*mut Backend_TakeHeapSnapshotCallback),
    pub sendFailure: unsafe fn(*mut Backend_TakeHeapSnapshotCallback, *const DispatchResponse),
    pub fallThrough: unsafe fn(*mut Backend_TakeHeapSnapshotCallback),
    pub destroy: unsafe fn(*mut Backend_TakeHeapSnapshotCallback),
    pub delete: unsafe fn(*mut Backend_TakeHeapSnapshotCallback),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Backend_TakeHeapSnapshotCallback {
    pub vptr: *const rt::Table,
}

pub static Backend_TakeHeapSnapshotCallback_VTABLE: rt::Const<(rt::VTable<Backend_TakeHeapSnapshotCallback_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Backend_TakeHeapSnapshotCallback_vtable {
            sendSuccess: |p0| rt::pure_virtual(),
            sendFailure: |p0, p1| rt::pure_virtual(),
            fallThrough: |p0| rt::pure_virtual(),
            destroy: Backend_TakeHeapSnapshotCallback::dtor,
            delete: |p0| unsafe {
                Backend_TakeHeapSnapshotCallback::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
        },
    },));

impl Backend_TakeHeapSnapshotCallback {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { vptr: &raw const Backend_TakeHeapSnapshotCallback_VTABLE.0.0.slots as *const rt::Table }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {}
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Frontend {
    pub frontend_channel_: *mut FrontendChannel,
}

impl Frontend {
    #[inline]
    pub unsafe fn new(frontend_channel: *mut FrontendChannel) -> Self { Self { frontend_channel_: frontend_channel } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Dispatcher {
    pub _empty: u8,
}
