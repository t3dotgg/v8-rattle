// Copyright 2016 The Chromium Authors
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From gen/src/inspector/protocol/Profiler.cpp, gen/src/inspector/protocol/Profiler.h

use crate::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_CallFrame_2b440, unique_ptr_61b4, unique_ptr_CoverageRange, unique_ptr_DeferredMessage,
    unique_ptr_DomainDispatcher, unique_ptr_FunctionCoverage, unique_ptr_Location, unique_ptr_PositionTickInfo,
    unique_ptr_Profile, unique_ptr_ProfileNode, unique_ptr_ScriptCoverage, unique_ptr_Serializable, unique_ptr_d8fe,
    unique_ptr_vector_i32, unique_ptr_vector_unique_ptr_CoverageRange, unique_ptr_vector_unique_ptr_ProfileNode,
    unique_ptr_vector_unique_ptr_ScriptCoverage,
};
use crate::lib::__optional::optional::{__Cr_optional_15d95, __Cr_optional_695cf, __optional_move_base_String16_0};
use crate::lib::__utility::pair::pair_span_const_u8_member;
use crate::lib::__vector::vector::{
    vector_JsType, vector_pair_span_const_u8_member, vector_pair_span_const_u8_span_const_u8,
};
use crate::lib::initializer_list::initializer_list;
use crate::lib::span::__Cr_span_af3c9;
use crate::src::copies::lib::__memory::unique_ptr::__Cr_make_unique_DomainDispatcherImpl_0_FrontendChannel_ptr_Backend_ptr_712_b12b2;
use crate::src::inspector::string_16::String16;
use crate::src::inspector::string_util::ProtocolTypeTraits_String16;
use crate::src::inspector::v8_profiler_agent_impl::V8ProfilerAgentImpl;
use crate::third_party::inspector_protocol::crdtp::cbor::EncodeIndefiniteLengthMapStart;
use crate::third_party::inspector_protocol::crdtp::dispatch::{
    CreateNotification, DispatchResponse, Dispatchable, DomainDispatcher, DomainDispatcher_WeakPtr, UberDispatcher,
};
use crate::third_party::inspector_protocol::crdtp::find_by_first::FindByFirst_T;
use crate::third_party::inspector_protocol::crdtp::frontend_channel::{FrontendChannel, FrontendChannel_vtable};
use crate::third_party::inspector_protocol::crdtp::protocol_core::{
    ContainerSerializer, DeferredMessage, DeferredMessage_vtable, DeserializableProtocolObject, DeserializerDescriptor,
    DeserializerDescriptor_Field, DeserializerState, ObjectSerializer, ProtocolObject, ProtocolTypeTraits_bool,
    ProtocolTypeTraits_f64, ProtocolTypeTraits_i32, ProtocolTypeTraits_optional_String16,
    v8_crdtp_ProtocolTypeTraits_2f2eb, v8_crdtp_ProtocolTypeTraits_3c3e5, v8_crdtp_ProtocolTypeTraits_f0d27,
};
use crate::third_party::inspector_protocol::crdtp::serializable::Serializable;
use crate::third_party::inspector_protocol::crdtp::span::{MakeSpan, SpanFrom};

// ------------- Enum values from types.

pub static Metainfo_domainName: rt::Const<[i8; 9]> = rt::Const::new(rt::chars(b"Profiler"));

pub static Metainfo_commandPrefix: rt::Const<[i8; 10]> = rt::Const::new(rt::chars(b"Profiler."));

pub static Metainfo_version: rt::Const<[i8; 4]> = rt::Const::new(rt::chars(b"1.3"));

pub static ProfileNode_deserializer_descriptor_fields: rt::Const<[DeserializerDescriptor_Field; 6]> = rt::Const::new([
    DeserializerDescriptor_Field {
        name: __Cr_span_af3c9::<i8, *const i8> {
            __data_: c"callFrame".as_ptr(),
            __size_: 9,
            _of: std::marker::PhantomData,
        },
        is_optional: false,
        deserializer: Some(ProfileNode_deserializer_descriptor_Lambda_30::__invoke),
    },
    DeserializerDescriptor_Field {
        name: __Cr_span_af3c9::<i8, *const i8> {
            __data_: c"children".as_ptr(),
            __size_: 8,
            _of: std::marker::PhantomData,
        },
        is_optional: true,
        deserializer: Some(ProfileNode_deserializer_descriptor_Lambda_31::__invoke),
    },
    DeserializerDescriptor_Field {
        name: __Cr_span_af3c9::<i8, *const i8> {
            __data_: c"deoptReason".as_ptr(),
            __size_: 11,
            _of: std::marker::PhantomData,
        },
        is_optional: true,
        deserializer: Some(ProfileNode_deserializer_descriptor_Lambda_32::__invoke),
    },
    DeserializerDescriptor_Field {
        name: __Cr_span_af3c9::<i8, *const i8> {
            __data_: c"hitCount".as_ptr(),
            __size_: 8,
            _of: std::marker::PhantomData,
        },
        is_optional: true,
        deserializer: Some(ProfileNode_deserializer_descriptor_Lambda_33::__invoke),
    },
    DeserializerDescriptor_Field {
        name: __Cr_span_af3c9::<i8, *const i8> { __data_: c"id".as_ptr(), __size_: 2, _of: std::marker::PhantomData },
        is_optional: false,
        deserializer: Some(ProfileNode_deserializer_descriptor_Lambda_34::__invoke),
    },
    DeserializerDescriptor_Field {
        name: __Cr_span_af3c9::<i8, *const i8> {
            __data_: c"positionTicks".as_ptr(),
            __size_: 13,
            _of: std::marker::PhantomData,
        },
        is_optional: true,
        deserializer: Some(ProfileNode_deserializer_descriptor_Lambda_35::__invoke),
    },
]);

impl ProfileNode {
    pub unsafe fn deserializer_descriptor() -> *const DeserializerDescriptor {
        if ProfileNode_deserializer_descriptor_s_desc_guard.begin() {
            DeserializerDescriptor::ctor(
                ProfileNode_deserializer_descriptor_s_desc.start(),
                ProfileNode_deserializer_descriptor_fields.p() as *const DeserializerDescriptor_Field,
                size_of::<[DeserializerDescriptor_Field; 6]>() / size_of::<DeserializerDescriptor_Field>(),
            );
            ProfileNode_deserializer_descriptor_s_desc_guard.end();
        }
        ProfileNode_deserializer_descriptor_s_desc.p()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProfileNode_deserializer_descriptor_Lambda_30 {
    pub _empty: u8,
}

impl ProfileNode_deserializer_descriptor_Lambda_30 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        v8_crdtp_ProtocolTypeTraits_3c3e5::<__Cr_unique_ptr_CallFrame_2b440>::Deserialize_unique_ptr_CallFrame_ptr(
            __state,
            &raw mut (*(__obj as *mut ProfileNode)).m_callFrame,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProfileNode_deserializer_descriptor_Lambda_31 {
    pub _empty: u8,
}

impl ProfileNode_deserializer_descriptor_Lambda_31 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        v8_crdtp_ProtocolTypeTraits_f0d27::<unique_ptr_vector_i32>::Deserialize_unique_ptr_vector_i32_ptr(
            __state,
            &raw mut (*(__obj as *mut ProfileNode)).m_children,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProfileNode_deserializer_descriptor_Lambda_32 {
    pub _empty: u8,
}

impl ProfileNode_deserializer_descriptor_Lambda_32 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraits_optional_String16::Deserialize_optional_String16_ptr(
            __state,
            &raw mut (*(__obj as *mut ProfileNode)).m_deoptReason,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProfileNode_deserializer_descriptor_Lambda_33 {
    pub _empty: u8,
}

impl ProfileNode_deserializer_descriptor_Lambda_33 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        v8_crdtp_ProtocolTypeTraits_2f2eb::<__Cr_optional_15d95<i32>>::Deserialize_optional_i32_ptr(
            __state,
            &raw mut (*(__obj as *mut ProfileNode)).m_hitCount,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProfileNode_deserializer_descriptor_Lambda_34 {
    pub _empty: u8,
}

impl ProfileNode_deserializer_descriptor_Lambda_34 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraits_i32::Deserialize(__state, &raw mut (*(__obj as *mut ProfileNode)).m_id)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProfileNode_deserializer_descriptor_Lambda_35 {
    pub _empty: u8,
}

impl ProfileNode_deserializer_descriptor_Lambda_35 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        v8_crdtp_ProtocolTypeTraits_f0d27::<unique_ptr_61b4>::Deserialize_unique_ptr_61b4_ptr(
            __state,
            &raw mut (*(__obj as *mut ProfileNode)).m_positionTicks,
        )
    }
}

pub static ProfileNode_deserializer_descriptor_s_desc: rt::Late<DeserializerDescriptor> = rt::Late::zeroed();

pub static ProfileNode_deserializer_descriptor_s_desc_guard: rt::StaticGuard = rt::StaticGuard::new();

impl ProfileNode {
    pub unsafe fn AppendSerialized(this: *const Self, bytes: *mut vector_JsType) {
        rt::local!(serializer, ContainerSerializer);
        ContainerSerializer::ctor(serializer, bytes, EncodeIndefiniteLengthMapStart());
        ContainerSerializer::AddField_i32(
            serializer,
            MakeSpan::<3>(c"id".as_ptr() as *const [i8; 3]),
            &raw const (*this).m_id,
        );
        ContainerSerializer::AddField_CallFrame_unique_ptr_CallFrame_ref(
            serializer,
            MakeSpan::<10>(c"callFrame".as_ptr() as *const [i8; 10]),
            (*this).m_callFrame,
        );
        ContainerSerializer::AddField_i32_optional_i32_ref(
            serializer,
            MakeSpan::<9>(c"hitCount".as_ptr() as *const [i8; 9]),
            &raw const (*this).m_hitCount,
        );
        ContainerSerializer::AddField_vector_i32_unique_ptr_vector_i32_ref(
            serializer,
            MakeSpan::<9>(c"children".as_ptr() as *const [i8; 9]),
            (*this).m_children,
        );
        ContainerSerializer::AddField_String16_optional_String16_ref(
            serializer,
            MakeSpan::<12>(c"deoptReason".as_ptr() as *const [i8; 12]),
            &raw const (*this).m_deoptReason,
        );
        ContainerSerializer::AddField_7202(
            serializer,
            MakeSpan::<14>(c"positionTicks".as_ptr() as *const [i8; 14]),
            (*this).m_positionTicks,
        );
        ContainerSerializer::EncodeStop(serializer);
    }
}

pub static Profile_deserializer_descriptor_fields: rt::Const<[DeserializerDescriptor_Field; 5]> = rt::Const::new([
    DeserializerDescriptor_Field {
        name: __Cr_span_af3c9::<i8, *const i8> {
            __data_: c"endTime".as_ptr(),
            __size_: 7,
            _of: std::marker::PhantomData,
        },
        is_optional: false,
        deserializer: Some(Profile_deserializer_descriptor_Lambda_49::__invoke),
    },
    DeserializerDescriptor_Field {
        name: __Cr_span_af3c9::<i8, *const i8> {
            __data_: c"nodes".as_ptr(),
            __size_: 5,
            _of: std::marker::PhantomData,
        },
        is_optional: false,
        deserializer: Some(Profile_deserializer_descriptor_Lambda_50::__invoke),
    },
    DeserializerDescriptor_Field {
        name: __Cr_span_af3c9::<i8, *const i8> {
            __data_: c"samples".as_ptr(),
            __size_: 7,
            _of: std::marker::PhantomData,
        },
        is_optional: true,
        deserializer: Some(Profile_deserializer_descriptor_Lambda_51::__invoke),
    },
    DeserializerDescriptor_Field {
        name: __Cr_span_af3c9::<i8, *const i8> {
            __data_: c"startTime".as_ptr(),
            __size_: 9,
            _of: std::marker::PhantomData,
        },
        is_optional: false,
        deserializer: Some(Profile_deserializer_descriptor_Lambda_52::__invoke),
    },
    DeserializerDescriptor_Field {
        name: __Cr_span_af3c9::<i8, *const i8> {
            __data_: c"timeDeltas".as_ptr(),
            __size_: 10,
            _of: std::marker::PhantomData,
        },
        is_optional: true,
        deserializer: Some(Profile_deserializer_descriptor_Lambda_53::__invoke),
    },
]);

impl Profile {
    pub unsafe fn deserializer_descriptor() -> *const DeserializerDescriptor {
        if Profile_deserializer_descriptor_s_desc_guard.begin() {
            DeserializerDescriptor::ctor(
                Profile_deserializer_descriptor_s_desc.start(),
                Profile_deserializer_descriptor_fields.p() as *const DeserializerDescriptor_Field,
                size_of::<[DeserializerDescriptor_Field; 5]>() / size_of::<DeserializerDescriptor_Field>(),
            );
            Profile_deserializer_descriptor_s_desc_guard.end();
        }
        Profile_deserializer_descriptor_s_desc.p()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Profile_deserializer_descriptor_Lambda_49 {
    pub _empty: u8,
}

impl Profile_deserializer_descriptor_Lambda_49 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraits_f64::Deserialize(__state, &raw mut (*(__obj as *mut Profile)).m_endTime)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Profile_deserializer_descriptor_Lambda_50 {
    pub _empty: u8,
}

impl Profile_deserializer_descriptor_Lambda_50 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        v8_crdtp_ProtocolTypeTraits_f0d27::<unique_ptr_vector_unique_ptr_ProfileNode>::Deserialize_unique_ptr_vector_unique_ptr_ProfileNode_ptr(__state, &raw mut (*(__obj as *mut Profile)).m_nodes)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Profile_deserializer_descriptor_Lambda_51 {
    pub _empty: u8,
}

impl Profile_deserializer_descriptor_Lambda_51 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        v8_crdtp_ProtocolTypeTraits_f0d27::<unique_ptr_vector_i32>::Deserialize_unique_ptr_vector_i32_ptr(
            __state,
            &raw mut (*(__obj as *mut Profile)).m_samples,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Profile_deserializer_descriptor_Lambda_52 {
    pub _empty: u8,
}

impl Profile_deserializer_descriptor_Lambda_52 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraits_f64::Deserialize(__state, &raw mut (*(__obj as *mut Profile)).m_startTime)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Profile_deserializer_descriptor_Lambda_53 {
    pub _empty: u8,
}

impl Profile_deserializer_descriptor_Lambda_53 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        v8_crdtp_ProtocolTypeTraits_f0d27::<unique_ptr_vector_i32>::Deserialize_unique_ptr_vector_i32_ptr(
            __state,
            &raw mut (*(__obj as *mut Profile)).m_timeDeltas,
        )
    }
}

pub static Profile_deserializer_descriptor_s_desc: rt::Late<DeserializerDescriptor> = rt::Late::zeroed();

pub static Profile_deserializer_descriptor_s_desc_guard: rt::StaticGuard = rt::StaticGuard::new();

impl Profile {
    pub unsafe fn AppendSerialized(this: *const Self, bytes: *mut vector_JsType) {
        rt::local!(serializer, ContainerSerializer);
        ContainerSerializer::ctor(serializer, bytes, EncodeIndefiniteLengthMapStart());
        ContainerSerializer::AddField_vector_unique_ptr_ProfileNode_unique_ptr_vector_unique_ptr_ProfileNode_ref(
            serializer,
            MakeSpan::<6>(c"nodes".as_ptr() as *const [i8; 6]),
            (*this).m_nodes,
        );
        ContainerSerializer::AddField_f64(
            serializer,
            MakeSpan::<10>(c"startTime".as_ptr() as *const [i8; 10]),
            &raw const (*this).m_startTime,
        );
        ContainerSerializer::AddField_f64(
            serializer,
            MakeSpan::<8>(c"endTime".as_ptr() as *const [i8; 8]),
            &raw const (*this).m_endTime,
        );
        ContainerSerializer::AddField_vector_i32_unique_ptr_vector_i32_ref(
            serializer,
            MakeSpan::<8>(c"samples".as_ptr() as *const [i8; 8]),
            (*this).m_samples,
        );
        ContainerSerializer::AddField_vector_i32_unique_ptr_vector_i32_ref(
            serializer,
            MakeSpan::<11>(c"timeDeltas".as_ptr() as *const [i8; 11]),
            (*this).m_timeDeltas,
        );
        ContainerSerializer::EncodeStop(serializer);
    }
}

pub static PositionTickInfo_deserializer_descriptor_fields: rt::Const<[DeserializerDescriptor_Field; 2]> =
    rt::Const::new([
        DeserializerDescriptor_Field {
            name: __Cr_span_af3c9::<i8, *const i8> {
                __data_: c"line".as_ptr(),
                __size_: 4,
                _of: std::marker::PhantomData,
            },
            is_optional: false,
            deserializer: Some(PositionTickInfo_deserializer_descriptor_Lambda_66::__invoke),
        },
        DeserializerDescriptor_Field {
            name: __Cr_span_af3c9::<i8, *const i8> {
                __data_: c"ticks".as_ptr(),
                __size_: 5,
                _of: std::marker::PhantomData,
            },
            is_optional: false,
            deserializer: Some(PositionTickInfo_deserializer_descriptor_Lambda_67::__invoke),
        },
    ]);

impl PositionTickInfo {
    pub unsafe fn deserializer_descriptor() -> *const DeserializerDescriptor {
        if PositionTickInfo_deserializer_descriptor_s_desc_guard.begin() {
            DeserializerDescriptor::ctor(
                PositionTickInfo_deserializer_descriptor_s_desc.start(),
                PositionTickInfo_deserializer_descriptor_fields.p() as *const DeserializerDescriptor_Field,
                size_of::<[DeserializerDescriptor_Field; 2]>() / size_of::<DeserializerDescriptor_Field>(),
            );
            PositionTickInfo_deserializer_descriptor_s_desc_guard.end();
        }
        PositionTickInfo_deserializer_descriptor_s_desc.p()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PositionTickInfo_deserializer_descriptor_Lambda_66 {
    pub _empty: u8,
}

impl PositionTickInfo_deserializer_descriptor_Lambda_66 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraits_i32::Deserialize(__state, &raw mut (*(__obj as *mut PositionTickInfo)).m_line)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PositionTickInfo_deserializer_descriptor_Lambda_67 {
    pub _empty: u8,
}

impl PositionTickInfo_deserializer_descriptor_Lambda_67 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraits_i32::Deserialize(__state, &raw mut (*(__obj as *mut PositionTickInfo)).m_ticks)
    }
}

pub static PositionTickInfo_deserializer_descriptor_s_desc: rt::Late<DeserializerDescriptor> = rt::Late::zeroed();

pub static PositionTickInfo_deserializer_descriptor_s_desc_guard: rt::StaticGuard = rt::StaticGuard::new();

impl PositionTickInfo {
    pub unsafe fn AppendSerialized(this: *const Self, bytes: *mut vector_JsType) {
        rt::local!(serializer, ContainerSerializer);
        ContainerSerializer::ctor(serializer, bytes, EncodeIndefiniteLengthMapStart());
        ContainerSerializer::AddField_i32(
            serializer,
            MakeSpan::<5>(c"line".as_ptr() as *const [i8; 5]),
            &raw const (*this).m_line,
        );
        ContainerSerializer::AddField_i32(
            serializer,
            MakeSpan::<6>(c"ticks".as_ptr() as *const [i8; 6]),
            &raw const (*this).m_ticks,
        );
        ContainerSerializer::EncodeStop(serializer);
    }
}

pub static CoverageRange_deserializer_descriptor_fields: rt::Const<[DeserializerDescriptor_Field; 3]> =
    rt::Const::new([
        DeserializerDescriptor_Field {
            name: __Cr_span_af3c9::<i8, *const i8> {
                __data_: c"count".as_ptr(),
                __size_: 5,
                _of: std::marker::PhantomData,
            },
            is_optional: false,
            deserializer: Some(CoverageRange_deserializer_descriptor_Lambda_77::__invoke),
        },
        DeserializerDescriptor_Field {
            name: __Cr_span_af3c9::<i8, *const i8> {
                __data_: c"endOffset".as_ptr(),
                __size_: 9,
                _of: std::marker::PhantomData,
            },
            is_optional: false,
            deserializer: Some(CoverageRange_deserializer_descriptor_Lambda_78::__invoke),
        },
        DeserializerDescriptor_Field {
            name: __Cr_span_af3c9::<i8, *const i8> {
                __data_: c"startOffset".as_ptr(),
                __size_: 11,
                _of: std::marker::PhantomData,
            },
            is_optional: false,
            deserializer: Some(CoverageRange_deserializer_descriptor_Lambda_79::__invoke),
        },
    ]);

impl CoverageRange {
    pub unsafe fn deserializer_descriptor() -> *const DeserializerDescriptor {
        if CoverageRange_deserializer_descriptor_s_desc_guard.begin() {
            DeserializerDescriptor::ctor(
                CoverageRange_deserializer_descriptor_s_desc.start(),
                CoverageRange_deserializer_descriptor_fields.p() as *const DeserializerDescriptor_Field,
                size_of::<[DeserializerDescriptor_Field; 3]>() / size_of::<DeserializerDescriptor_Field>(),
            );
            CoverageRange_deserializer_descriptor_s_desc_guard.end();
        }
        CoverageRange_deserializer_descriptor_s_desc.p()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CoverageRange_deserializer_descriptor_Lambda_77 {
    pub _empty: u8,
}

impl CoverageRange_deserializer_descriptor_Lambda_77 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraits_i32::Deserialize(__state, &raw mut (*(__obj as *mut CoverageRange)).m_count)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CoverageRange_deserializer_descriptor_Lambda_78 {
    pub _empty: u8,
}

impl CoverageRange_deserializer_descriptor_Lambda_78 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraits_i32::Deserialize(__state, &raw mut (*(__obj as *mut CoverageRange)).m_endOffset)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CoverageRange_deserializer_descriptor_Lambda_79 {
    pub _empty: u8,
}

impl CoverageRange_deserializer_descriptor_Lambda_79 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraits_i32::Deserialize(__state, &raw mut (*(__obj as *mut CoverageRange)).m_startOffset)
    }
}

pub static CoverageRange_deserializer_descriptor_s_desc: rt::Late<DeserializerDescriptor> = rt::Late::zeroed();

pub static CoverageRange_deserializer_descriptor_s_desc_guard: rt::StaticGuard = rt::StaticGuard::new();

impl CoverageRange {
    pub unsafe fn AppendSerialized(this: *const Self, bytes: *mut vector_JsType) {
        rt::local!(serializer, ContainerSerializer);
        ContainerSerializer::ctor(serializer, bytes, EncodeIndefiniteLengthMapStart());
        ContainerSerializer::AddField_i32(
            serializer,
            MakeSpan::<12>(c"startOffset".as_ptr() as *const [i8; 12]),
            &raw const (*this).m_startOffset,
        );
        ContainerSerializer::AddField_i32(
            serializer,
            MakeSpan::<10>(c"endOffset".as_ptr() as *const [i8; 10]),
            &raw const (*this).m_endOffset,
        );
        ContainerSerializer::AddField_i32(
            serializer,
            MakeSpan::<6>(c"count".as_ptr() as *const [i8; 6]),
            &raw const (*this).m_count,
        );
        ContainerSerializer::EncodeStop(serializer);
    }
}

pub static FunctionCoverage_deserializer_descriptor_fields: rt::Const<[DeserializerDescriptor_Field; 3]> =
    rt::Const::new([
        DeserializerDescriptor_Field {
            name: __Cr_span_af3c9::<i8, *const i8> {
                __data_: c"functionName".as_ptr(),
                __size_: 12,
                _of: std::marker::PhantomData,
            },
            is_optional: false,
            deserializer: Some(FunctionCoverage_deserializer_descriptor_Lambda_90::__invoke),
        },
        DeserializerDescriptor_Field {
            name: __Cr_span_af3c9::<i8, *const i8> {
                __data_: c"isBlockCoverage".as_ptr(),
                __size_: 15,
                _of: std::marker::PhantomData,
            },
            is_optional: false,
            deserializer: Some(FunctionCoverage_deserializer_descriptor_Lambda_91::__invoke),
        },
        DeserializerDescriptor_Field {
            name: __Cr_span_af3c9::<i8, *const i8> {
                __data_: c"ranges".as_ptr(),
                __size_: 6,
                _of: std::marker::PhantomData,
            },
            is_optional: false,
            deserializer: Some(FunctionCoverage_deserializer_descriptor_Lambda_92::__invoke),
        },
    ]);

impl FunctionCoverage {
    pub unsafe fn deserializer_descriptor() -> *const DeserializerDescriptor {
        if FunctionCoverage_deserializer_descriptor_s_desc_guard.begin() {
            DeserializerDescriptor::ctor(
                FunctionCoverage_deserializer_descriptor_s_desc.start(),
                FunctionCoverage_deserializer_descriptor_fields.p() as *const DeserializerDescriptor_Field,
                size_of::<[DeserializerDescriptor_Field; 3]>() / size_of::<DeserializerDescriptor_Field>(),
            );
            FunctionCoverage_deserializer_descriptor_s_desc_guard.end();
        }
        FunctionCoverage_deserializer_descriptor_s_desc.p()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FunctionCoverage_deserializer_descriptor_Lambda_90 {
    pub _empty: u8,
}

impl FunctionCoverage_deserializer_descriptor_Lambda_90 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraits_String16::Deserialize(__state, &raw mut (*(__obj as *mut FunctionCoverage)).m_functionName)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FunctionCoverage_deserializer_descriptor_Lambda_91 {
    pub _empty: u8,
}

impl FunctionCoverage_deserializer_descriptor_Lambda_91 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraits_bool::Deserialize(__state, &raw mut (*(__obj as *mut FunctionCoverage)).m_isBlockCoverage)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FunctionCoverage_deserializer_descriptor_Lambda_92 {
    pub _empty: u8,
}

impl FunctionCoverage_deserializer_descriptor_Lambda_92 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        v8_crdtp_ProtocolTypeTraits_f0d27::<unique_ptr_vector_unique_ptr_CoverageRange>::Deserialize_unique_ptr_vector_unique_ptr_CoverageRange_ptr(__state, &raw mut (*(__obj as *mut FunctionCoverage)).m_ranges)
    }
}

pub static FunctionCoverage_deserializer_descriptor_s_desc: rt::Late<DeserializerDescriptor> = rt::Late::zeroed();

pub static FunctionCoverage_deserializer_descriptor_s_desc_guard: rt::StaticGuard = rt::StaticGuard::new();

impl FunctionCoverage {
    pub unsafe fn AppendSerialized(this: *const Self, bytes: *mut vector_JsType) {
        rt::local!(serializer, ContainerSerializer);
        ContainerSerializer::ctor(serializer, bytes, EncodeIndefiniteLengthMapStart());
        ContainerSerializer::AddField_String16(
            serializer,
            MakeSpan::<13>(c"functionName".as_ptr() as *const [i8; 13]),
            &raw const (*this).m_functionName,
        );
        ContainerSerializer::AddField_vector_unique_ptr_CoverageRange_unique_ptr_vector_unique_ptr_CoverageRange_ref(
            serializer,
            MakeSpan::<7>(c"ranges".as_ptr() as *const [i8; 7]),
            (*this).m_ranges,
        );
        ContainerSerializer::AddField_bool(
            serializer,
            MakeSpan::<16>(c"isBlockCoverage".as_ptr() as *const [i8; 16]),
            &raw const (*this).m_isBlockCoverage,
        );
        ContainerSerializer::EncodeStop(serializer);
    }
}

pub static ScriptCoverage_deserializer_descriptor_fields: rt::Const<[DeserializerDescriptor_Field; 3]> =
    rt::Const::new([
        DeserializerDescriptor_Field {
            name: __Cr_span_af3c9::<i8, *const i8> {
                __data_: c"functions".as_ptr(),
                __size_: 9,
                _of: std::marker::PhantomData,
            },
            is_optional: false,
            deserializer: Some(ScriptCoverage_deserializer_descriptor_Lambda_103::__invoke),
        },
        DeserializerDescriptor_Field {
            name: __Cr_span_af3c9::<i8, *const i8> {
                __data_: c"scriptId".as_ptr(),
                __size_: 8,
                _of: std::marker::PhantomData,
            },
            is_optional: false,
            deserializer: Some(ScriptCoverage_deserializer_descriptor_Lambda_104::__invoke),
        },
        DeserializerDescriptor_Field {
            name: __Cr_span_af3c9::<i8, *const i8> {
                __data_: c"url".as_ptr(),
                __size_: 3,
                _of: std::marker::PhantomData,
            },
            is_optional: false,
            deserializer: Some(ScriptCoverage_deserializer_descriptor_Lambda_105::__invoke),
        },
    ]);

impl ScriptCoverage {
    pub unsafe fn deserializer_descriptor() -> *const DeserializerDescriptor {
        if ScriptCoverage_deserializer_descriptor_s_desc_guard.begin() {
            DeserializerDescriptor::ctor(
                ScriptCoverage_deserializer_descriptor_s_desc.start(),
                ScriptCoverage_deserializer_descriptor_fields.p() as *const DeserializerDescriptor_Field,
                size_of::<[DeserializerDescriptor_Field; 3]>() / size_of::<DeserializerDescriptor_Field>(),
            );
            ScriptCoverage_deserializer_descriptor_s_desc_guard.end();
        }
        ScriptCoverage_deserializer_descriptor_s_desc.p()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScriptCoverage_deserializer_descriptor_Lambda_103 {
    pub _empty: u8,
}

impl ScriptCoverage_deserializer_descriptor_Lambda_103 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        v8_crdtp_ProtocolTypeTraits_f0d27::<unique_ptr_d8fe>::Deserialize_unique_ptr_d8fe_ptr(
            __state,
            &raw mut (*(__obj as *mut ScriptCoverage)).m_functions,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScriptCoverage_deserializer_descriptor_Lambda_104 {
    pub _empty: u8,
}

impl ScriptCoverage_deserializer_descriptor_Lambda_104 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraits_String16::Deserialize(__state, &raw mut (*(__obj as *mut ScriptCoverage)).m_scriptId)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScriptCoverage_deserializer_descriptor_Lambda_105 {
    pub _empty: u8,
}

impl ScriptCoverage_deserializer_descriptor_Lambda_105 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraits_String16::Deserialize(__state, &raw mut (*(__obj as *mut ScriptCoverage)).m_url)
    }
}

pub static ScriptCoverage_deserializer_descriptor_s_desc: rt::Late<DeserializerDescriptor> = rt::Late::zeroed();

pub static ScriptCoverage_deserializer_descriptor_s_desc_guard: rt::StaticGuard = rt::StaticGuard::new();

impl ScriptCoverage {
    pub unsafe fn AppendSerialized(this: *const Self, bytes: *mut vector_JsType) {
        rt::local!(serializer, ContainerSerializer);
        ContainerSerializer::ctor(serializer, bytes, EncodeIndefiniteLengthMapStart());
        ContainerSerializer::AddField_String16(
            serializer,
            MakeSpan::<9>(c"scriptId".as_ptr() as *const [i8; 9]),
            &raw const (*this).m_scriptId,
        );
        ContainerSerializer::AddField_String16(
            serializer,
            MakeSpan::<4>(c"url".as_ptr() as *const [i8; 4]),
            &raw const (*this).m_url,
        );
        ContainerSerializer::AddField_7608(
            serializer,
            MakeSpan::<10>(c"functions".as_ptr() as *const [i8; 10]),
            (*this).m_functions,
        );
        ContainerSerializer::EncodeStop(serializer);
    }
}

impl Frontend {
    // ------------- Enum values from params.

    // ------------- Frontend notifications.

    pub unsafe fn consoleProfileFinished(
        this: *mut Self,
        id: *const String16,
        mut location: unique_ptr_Location,
        mut profile: unique_ptr_Profile,
        title: *mut __Cr_optional_695cf<String16, __optional_move_base_String16_0>,
    ) {
        let _location = rt::guard(&raw mut location);
        let _profile = rt::guard(&raw mut profile);
        if (*this).frontend_channel_.is_null() {
            return;
        }
        rt::local!(serializer, ObjectSerializer);
        ObjectSerializer::ctor(serializer);
        let _serializer = rt::guard(serializer);
        ObjectSerializer::AddField_String16(serializer, MakeSpan::<3>(c"id".as_ptr() as *const [i8; 3]), id);
        ObjectSerializer::AddField_unique_ptr_Location(
            serializer,
            MakeSpan::<9>(c"location".as_ptr() as *const [i8; 9]),
            location,
        );
        ObjectSerializer::AddField_unique_ptr_Profile(
            serializer,
            MakeSpan::<8>(c"profile".as_ptr() as *const [i8; 8]),
            profile,
        );
        ObjectSerializer::AddField_optional_String16(
            serializer,
            MakeSpan::<6>(c"title".as_ptr() as *const [i8; 6]),
            title,
        );
        ((**((*this).frontend_channel_ as *const *const FrontendChannel_vtable)).SendProtocolNotification)(
            (*this).frontend_channel_,
            rt::same_bytes(CreateNotification(
                c"Profiler.consoleProfileFinished".as_ptr(),
                ObjectSerializer::Finish(serializer),
            )),
        );
    }

    pub unsafe fn consoleProfileStarted(
        this: *mut Self,
        id: *const String16,
        mut location: unique_ptr_Location,
        title: *mut __Cr_optional_695cf<String16, __optional_move_base_String16_0>,
    ) {
        let _location = rt::guard(&raw mut location);
        if (*this).frontend_channel_.is_null() {
            return;
        }
        rt::local!(serializer, ObjectSerializer);
        ObjectSerializer::ctor(serializer);
        let _serializer = rt::guard(serializer);
        ObjectSerializer::AddField_String16(serializer, MakeSpan::<3>(c"id".as_ptr() as *const [i8; 3]), id);
        ObjectSerializer::AddField_unique_ptr_Location(
            serializer,
            MakeSpan::<9>(c"location".as_ptr() as *const [i8; 9]),
            location,
        );
        ObjectSerializer::AddField_optional_String16(
            serializer,
            MakeSpan::<6>(c"title".as_ptr() as *const [i8; 6]),
            title,
        );
        ((**((*this).frontend_channel_ as *const *const FrontendChannel_vtable)).SendProtocolNotification)(
            (*this).frontend_channel_,
            rt::same_bytes(CreateNotification(
                c"Profiler.consoleProfileStarted".as_ptr(),
                ObjectSerializer::Finish(serializer),
            )),
        );
    }

    pub unsafe fn preciseCoverageDeltaUpdate(
        this: *mut Self,
        timestamp: f64,
        occasion: *const String16,
        mut result: unique_ptr_vector_unique_ptr_ScriptCoverage,
    ) {
        let _result = rt::guard(&raw mut result);
        if (*this).frontend_channel_.is_null() {
            return;
        }
        rt::local!(serializer, ObjectSerializer);
        ObjectSerializer::ctor(serializer);
        let _serializer = rt::guard(serializer);
        ObjectSerializer::AddField_f64(
            serializer,
            MakeSpan::<10>(c"timestamp".as_ptr() as *const [i8; 10]),
            &raw const timestamp,
        );
        ObjectSerializer::AddField_String16(
            serializer,
            MakeSpan::<9>(c"occasion".as_ptr() as *const [i8; 9]),
            occasion,
        );
        ObjectSerializer::AddField_a764(serializer, MakeSpan::<7>(c"result".as_ptr() as *const [i8; 7]), result);
        ((**((*this).frontend_channel_ as *const *const FrontendChannel_vtable)).SendProtocolNotification)(
            (*this).frontend_channel_,
            rt::same_bytes(CreateNotification(
                c"Profiler.preciseCoverageDeltaUpdate".as_ptr(),
                ObjectSerializer::Finish(serializer),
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

// --------------------- Dispatcher.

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
    pub Dispatch: unsafe fn(*mut DomainDispatcherImpl, __Cr_span_af3c9<u8, *const u8>, *mut Dispatchable) -> bool,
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

/// This helper method with a static map of command methods (instance methods
/// of DomainDispatcherImpl declared just above) by their name is used immediately below,
/// in the DomainDispatcherImpl::Dispatch method.
pub unsafe fn CommandByName(command_name: __Cr_span_af3c9<u8, *const u8>) -> rt::MemberFn {
    if CommandByName_commands_guard.begin() {
        *CommandByName_commands.p() = CommandByName_Lambda::call(&CommandByName_Lambda { _empty: 0 });
        CommandByName_commands_guard.end();
    }
    FindByFirst_T::<rt::MemberFn>(*CommandByName_commands.p(), command_name, rt::zeroed!(rt::MemberFn))
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommandByName_Lambda {
    pub _empty: u8,
}

pub static CommandByName_commands: rt::Global<*mut vector_pair_span_const_u8_member> = rt::Global::zeroed();

pub static CommandByName_commands_guard: rt::StaticGuard = rt::StaticGuard::new();

impl CommandByName_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) -> *mut vector_pair_span_const_u8_member {
        let commands =
            rt::operator_new(size_of::<vector_pair_span_const_u8_member>()) as *mut vector_pair_span_const_u8_member;
        vector_pair_span_const_u8_member::__Cr_ctor_T_05a4d(
            commands,
            initializer_list::<pair_span_const_u8_member> {
                __begin_: &[
                    pair_span_const_u8_member::__Cr_new_T_T_155_eb143(
                        SpanFrom(c"disable".as_ptr()),
                        &mut rt::MemberFn::new(
                            DomainDispatcherImpl::disable as unsafe fn(*mut DomainDispatcherImpl, *mut Dispatchable),
                        ),
                    ),
                    pair_span_const_u8_member::__Cr_new_T_T_155_eb143(
                        SpanFrom(c"enable".as_ptr()),
                        &mut rt::MemberFn::new(
                            DomainDispatcherImpl::enable as unsafe fn(*mut DomainDispatcherImpl, *mut Dispatchable),
                        ),
                    ),
                    pair_span_const_u8_member::__Cr_new_T_T_155_eb143(
                        SpanFrom(c"getBestEffortCoverage".as_ptr()),
                        &mut rt::MemberFn::new(
                            DomainDispatcherImpl::getBestEffortCoverage
                                as unsafe fn(*mut DomainDispatcherImpl, *mut Dispatchable),
                        ),
                    ),
                    pair_span_const_u8_member::__Cr_new_T_T_155_eb143(
                        SpanFrom(c"setSamplingInterval".as_ptr()),
                        &mut rt::MemberFn::new(
                            DomainDispatcherImpl::setSamplingInterval
                                as unsafe fn(*mut DomainDispatcherImpl, *mut Dispatchable),
                        ),
                    ),
                    pair_span_const_u8_member::__Cr_new_T_T_155_eb143(
                        SpanFrom(c"start".as_ptr()),
                        &mut rt::MemberFn::new(
                            DomainDispatcherImpl::start as unsafe fn(*mut DomainDispatcherImpl, *mut Dispatchable),
                        ),
                    ),
                    pair_span_const_u8_member::__Cr_new_T_T_155_eb143(
                        SpanFrom(c"startPreciseCoverage".as_ptr()),
                        &mut rt::MemberFn::new(
                            DomainDispatcherImpl::startPreciseCoverage
                                as unsafe fn(*mut DomainDispatcherImpl, *mut Dispatchable),
                        ),
                    ),
                    pair_span_const_u8_member::__Cr_new_T_T_155_eb143(
                        SpanFrom(c"stop".as_ptr()),
                        &mut rt::MemberFn::new(
                            DomainDispatcherImpl::stop as unsafe fn(*mut DomainDispatcherImpl, *mut Dispatchable),
                        ),
                    ),
                    pair_span_const_u8_member::__Cr_new_T_T_155_eb143(
                        SpanFrom(c"stopPreciseCoverage".as_ptr()),
                        &mut rt::MemberFn::new(
                            DomainDispatcherImpl::stopPreciseCoverage
                                as unsafe fn(*mut DomainDispatcherImpl, *mut Dispatchable),
                        ),
                    ),
                    pair_span_const_u8_member::__Cr_new_T_T_155_eb143(
                        SpanFrom(c"takePreciseCoverage".as_ptr()),
                        &mut rt::MemberFn::new(
                            DomainDispatcherImpl::takePreciseCoverage
                                as unsafe fn(*mut DomainDispatcherImpl, *mut Dispatchable),
                        ),
                    ),
                ] as *const [pair_span_const_u8_member; 9]
                    as *const pair_span_const_u8_member,
                __size_: 9,
            },
        );
        commands
    }
}

impl DomainDispatcherImpl {
    pub unsafe fn Dispatch(
        this: *mut Self,
        command_name: __Cr_span_af3c9<u8, *const u8>,
        dispatchable: *mut Dispatchable,
    ) -> bool {
        let handler = CommandByName(command_name);
        if !handler.is_some() {
            return false;
        }
        handler.get::<unsafe fn(*mut Self, *mut Dispatchable), _>(this)(handler.adjust(this), dispatchable);
        true
    }

    pub unsafe fn disable(this: *mut Self, dispatchable: *mut Dispatchable) {
        // Prepare input parameters.

        let mut weak = DomainDispatcher::weakPtr(this as *mut DomainDispatcher);
        let _weak = rt::guard(&raw mut weak);
        rt::local!(response, DispatchResponse);
        V8ProfilerAgentImpl::disable(response, (*this).m_backend as *mut V8ProfilerAgentImpl);
        let _response = rt::guard(response);
        if DispatchResponse::IsFallThrough(response) {
            Dispatchable::DispatchFallThrough(dispatchable, DispatchResponse::Message(response));
            return;
        }
        if !DomainDispatcher_WeakPtr::get(weak.op_arrow()).is_null() {
            DomainDispatcher::sendResponse(
                DomainDispatcher_WeakPtr::get(weak.op_arrow()),
                Dispatchable::CallId(dispatchable),
                response,
                unique_ptr_Serializable::new_mutrtcvoid(std::ptr::null_mut::<rt::c_void>()),
            );
        }
    }

    pub unsafe fn enable(this: *mut Self, dispatchable: *mut Dispatchable) {
        // Prepare input parameters.

        let mut weak = DomainDispatcher::weakPtr(this as *mut DomainDispatcher);
        let _weak = rt::guard(&raw mut weak);
        rt::local!(response, DispatchResponse);
        V8ProfilerAgentImpl::enable(response, (*this).m_backend as *mut V8ProfilerAgentImpl);
        let _response = rt::guard(response);
        if DispatchResponse::IsFallThrough(response) {
            Dispatchable::DispatchFallThrough(dispatchable, DispatchResponse::Message(response));
            return;
        }
        if !DomainDispatcher_WeakPtr::get(weak.op_arrow()).is_null() {
            DomainDispatcher::sendResponse(
                DomainDispatcher_WeakPtr::get(weak.op_arrow()),
                Dispatchable::CallId(dispatchable),
                response,
                unique_ptr_Serializable::new_mutrtcvoid(std::ptr::null_mut::<rt::c_void>()),
            );
        }
    }

    pub unsafe fn getBestEffortCoverage(this: *mut Self, dispatchable: *mut Dispatchable) {
        // Prepare input parameters.
        // Declare output parameters.
        let mut out_result = unique_ptr_vector_unique_ptr_ScriptCoverage::new_157();
        let _out_result = rt::guard(&raw mut out_result);
        let mut weak = DomainDispatcher::weakPtr(this as *mut DomainDispatcher);
        let _weak = rt::guard(&raw mut weak);
        rt::local!(response, DispatchResponse);
        V8ProfilerAgentImpl::getBestEffortCoverage(
            response,
            (*this).m_backend as *mut V8ProfilerAgentImpl,
            &raw mut out_result,
        );
        let _response = rt::guard(response);
        if DispatchResponse::IsFallThrough(response) {
            Dispatchable::DispatchFallThrough(dispatchable, DispatchResponse::Message(response));
            return;
        }
        if !DomainDispatcher_WeakPtr::get(weak.op_arrow()).is_null() {
            let mut result = unique_ptr_Serializable::new_157();
            let _result = rt::guard(&raw mut result);
            if DispatchResponse::IsSuccess(response) {
                rt::local!(serializer, ObjectSerializer);
                ObjectSerializer::ctor(serializer);
                let _serializer = rt::guard(serializer);
                ObjectSerializer::AddField_a764(
                    serializer,
                    MakeSpan::<7>(c"result".as_ptr() as *const [i8; 7]),
                    out_result,
                );
                unique_ptr_Serializable::op_assign_unique_ptr_Serializable_ref(
                    &raw mut result,
                    &mut rt::scoped(ObjectSerializer::Finish(serializer)).0,
                );
            } else {
                unique_ptr_Serializable::op_assign_unique_ptr_Serializable_ref(
                    &raw mut result,
                    &mut rt::scoped(Serializable::From(&mut rt::scoped(vector_JsType::new()).0)).0,
                );
            }
            DomainDispatcher::sendResponse(
                DomainDispatcher_WeakPtr::get(weak.op_arrow()),
                Dispatchable::CallId(dispatchable),
                response,
                unique_ptr_Serializable::new(&raw mut result),
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct setSamplingIntervalParams {
    pub interval: i32,
}

pub static setSamplingIntervalParams_deserializer_descriptor_fields: rt::Const<[DeserializerDescriptor_Field; 1]> =
    rt::Const::new([DeserializerDescriptor_Field {
        name: __Cr_span_af3c9::<i8, *const i8> {
            __data_: c"interval".as_ptr(),
            __size_: 8,
            _of: std::marker::PhantomData,
        },
        is_optional: false,
        deserializer: Some(setSamplingIntervalParams_deserializer_descriptor_Lambda::__invoke),
    }]);

impl setSamplingIntervalParams {
    pub unsafe fn deserializer_descriptor() -> *const DeserializerDescriptor {
        if setSamplingIntervalParams_deserializer_descriptor_s_desc_guard.begin() {
            DeserializerDescriptor::ctor(
                setSamplingIntervalParams_deserializer_descriptor_s_desc.start(),
                setSamplingIntervalParams_deserializer_descriptor_fields.p() as *const DeserializerDescriptor_Field,
                size_of::<[DeserializerDescriptor_Field; 1]>() / size_of::<DeserializerDescriptor_Field>(),
            );
            setSamplingIntervalParams_deserializer_descriptor_s_desc_guard.end();
        }
        setSamplingIntervalParams_deserializer_descriptor_s_desc.p()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct setSamplingIntervalParams_deserializer_descriptor_Lambda {
    pub _empty: u8,
}

impl setSamplingIntervalParams_deserializer_descriptor_Lambda {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraits_i32::Deserialize(__state, &raw mut (*(__obj as *mut setSamplingIntervalParams)).interval)
    }
}

pub static setSamplingIntervalParams_deserializer_descriptor_s_desc: rt::Late<DeserializerDescriptor> =
    rt::Late::zeroed();

pub static setSamplingIntervalParams_deserializer_descriptor_s_desc_guard: rt::StaticGuard = rt::StaticGuard::new();

impl DomainDispatcherImpl {
    pub unsafe fn setSamplingInterval(this: *mut Self, dispatchable: *mut Dispatchable) {
        // Prepare input parameters.
        rt::local!(deserializer, DeserializerState);
        {
            rt::temp!(t_2, unique_ptr_DeferredMessage);
            *t_2.p() = DeferredMessage::FromSpan(Dispatchable::Params(dispatchable));
            let this_1 = (*t_2.live()).op_arrow() as *const DeferredMessage;
            ((**(this_1 as *const *const DeferredMessage_vtable)).MakeDeserializer)(deserializer, this_1);
        }
        let _deserializer = rt::guard(deserializer);
        let mut params = rt::room!(setSamplingIntervalParams);
        if !DeserializableProtocolObject::<setSamplingIntervalParams>::Deserialize_setSamplingIntervalParams_ptr(
            deserializer,
            &raw mut params,
        ) {
            DomainDispatcher::ReportInvalidParams(this as *mut DomainDispatcher, dispatchable, deserializer);
            return;
        }
        let mut weak = DomainDispatcher::weakPtr(this as *mut DomainDispatcher);
        let _weak = rt::guard(&raw mut weak);
        rt::local!(response, DispatchResponse);
        V8ProfilerAgentImpl::setSamplingInterval(
            response,
            (*this).m_backend as *mut V8ProfilerAgentImpl,
            params.interval,
        );
        let _response = rt::guard(response);
        if DispatchResponse::IsFallThrough(response) {
            Dispatchable::DispatchFallThrough(dispatchable, DispatchResponse::Message(response));
            return;
        }
        if !DomainDispatcher_WeakPtr::get(weak.op_arrow()).is_null() {
            DomainDispatcher::sendResponse(
                DomainDispatcher_WeakPtr::get(weak.op_arrow()),
                Dispatchable::CallId(dispatchable),
                response,
                unique_ptr_Serializable::new_mutrtcvoid(std::ptr::null_mut::<rt::c_void>()),
            );
        }
    }

    pub unsafe fn start(this: *mut Self, dispatchable: *mut Dispatchable) {
        // Prepare input parameters.

        let mut weak = DomainDispatcher::weakPtr(this as *mut DomainDispatcher);
        let _weak = rt::guard(&raw mut weak);
        rt::local!(response, DispatchResponse);
        V8ProfilerAgentImpl::start(response, (*this).m_backend as *mut V8ProfilerAgentImpl);
        let _response = rt::guard(response);
        if DispatchResponse::IsFallThrough(response) {
            Dispatchable::DispatchFallThrough(dispatchable, DispatchResponse::Message(response));
            return;
        }
        if !DomainDispatcher_WeakPtr::get(weak.op_arrow()).is_null() {
            DomainDispatcher::sendResponse(
                DomainDispatcher_WeakPtr::get(weak.op_arrow()),
                Dispatchable::CallId(dispatchable),
                response,
                unique_ptr_Serializable::new_mutrtcvoid(std::ptr::null_mut::<rt::c_void>()),
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct startPreciseCoverageParams {
    pub callCount: __Cr_optional_15d95<bool>,
    pub detailed: __Cr_optional_15d95<bool>,
    pub allowTriggeredUpdates: __Cr_optional_15d95<bool>,
}

impl startPreciseCoverageParams {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            callCount: __Cr_optional_15d95::<bool>::__Cr_new_0dd15(),
            detailed: __Cr_optional_15d95::<bool>::__Cr_new_0dd15(),
            allowTriggeredUpdates: __Cr_optional_15d95::<bool>::__Cr_new_0dd15(),
        }
    }
}

pub static startPreciseCoverageParams_deserializer_descriptor_fields: rt::Const<[DeserializerDescriptor_Field; 3]> =
    rt::Const::new([
        DeserializerDescriptor_Field {
            name: __Cr_span_af3c9::<i8, *const i8> {
                __data_: c"allowTriggeredUpdates".as_ptr(),
                __size_: 21,
                _of: std::marker::PhantomData,
            },
            is_optional: true,
            deserializer: Some(startPreciseCoverageParams_deserializer_descriptor_Lambda_385::__invoke),
        },
        DeserializerDescriptor_Field {
            name: __Cr_span_af3c9::<i8, *const i8> {
                __data_: c"callCount".as_ptr(),
                __size_: 9,
                _of: std::marker::PhantomData,
            },
            is_optional: true,
            deserializer: Some(startPreciseCoverageParams_deserializer_descriptor_Lambda_386::__invoke),
        },
        DeserializerDescriptor_Field {
            name: __Cr_span_af3c9::<i8, *const i8> {
                __data_: c"detailed".as_ptr(),
                __size_: 8,
                _of: std::marker::PhantomData,
            },
            is_optional: true,
            deserializer: Some(startPreciseCoverageParams_deserializer_descriptor_Lambda_387::__invoke),
        },
    ]);

impl startPreciseCoverageParams {
    pub unsafe fn deserializer_descriptor() -> *const DeserializerDescriptor {
        if startPreciseCoverageParams_deserializer_descriptor_s_desc_guard.begin() {
            DeserializerDescriptor::ctor(
                startPreciseCoverageParams_deserializer_descriptor_s_desc.start(),
                startPreciseCoverageParams_deserializer_descriptor_fields.p() as *const DeserializerDescriptor_Field,
                size_of::<[DeserializerDescriptor_Field; 3]>() / size_of::<DeserializerDescriptor_Field>(),
            );
            startPreciseCoverageParams_deserializer_descriptor_s_desc_guard.end();
        }
        startPreciseCoverageParams_deserializer_descriptor_s_desc.p()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct startPreciseCoverageParams_deserializer_descriptor_Lambda_385 {
    pub _empty: u8,
}

impl startPreciseCoverageParams_deserializer_descriptor_Lambda_385 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        v8_crdtp_ProtocolTypeTraits_2f2eb::<__Cr_optional_15d95<bool>>::Deserialize_optional_bool_ptr(
            __state,
            &raw mut (*(__obj as *mut startPreciseCoverageParams)).allowTriggeredUpdates,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct startPreciseCoverageParams_deserializer_descriptor_Lambda_386 {
    pub _empty: u8,
}

impl startPreciseCoverageParams_deserializer_descriptor_Lambda_386 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        v8_crdtp_ProtocolTypeTraits_2f2eb::<__Cr_optional_15d95<bool>>::Deserialize_optional_bool_ptr(
            __state,
            &raw mut (*(__obj as *mut startPreciseCoverageParams)).callCount,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct startPreciseCoverageParams_deserializer_descriptor_Lambda_387 {
    pub _empty: u8,
}

impl startPreciseCoverageParams_deserializer_descriptor_Lambda_387 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        v8_crdtp_ProtocolTypeTraits_2f2eb::<__Cr_optional_15d95<bool>>::Deserialize_optional_bool_ptr(
            __state,
            &raw mut (*(__obj as *mut startPreciseCoverageParams)).detailed,
        )
    }
}

pub static startPreciseCoverageParams_deserializer_descriptor_s_desc: rt::Late<DeserializerDescriptor> =
    rt::Late::zeroed();

pub static startPreciseCoverageParams_deserializer_descriptor_s_desc_guard: rt::StaticGuard = rt::StaticGuard::new();

impl DomainDispatcherImpl {
    pub unsafe fn startPreciseCoverage(this: *mut Self, dispatchable: *mut Dispatchable) {
        // Prepare input parameters.
        rt::local!(deserializer, DeserializerState);
        {
            rt::temp!(t_2, unique_ptr_DeferredMessage);
            *t_2.p() = DeferredMessage::FromSpan(Dispatchable::Params(dispatchable));
            let this_1 = (*t_2.live()).op_arrow() as *const DeferredMessage;
            ((**(this_1 as *const *const DeferredMessage_vtable)).MakeDeserializer)(deserializer, this_1);
        }
        let _deserializer = rt::guard(deserializer);
        let mut params = startPreciseCoverageParams::new();
        if !DeserializableProtocolObject::<startPreciseCoverageParams>::Deserialize_startPreciseCoverageParams_ptr(
            deserializer,
            &raw mut params,
        ) {
            DomainDispatcher::ReportInvalidParams(this as *mut DomainDispatcher, dispatchable, deserializer);
            return;
        }
        // Declare output parameters.
        let mut out_timestamp = 0.0f64;
        let mut weak = DomainDispatcher::weakPtr(this as *mut DomainDispatcher);
        let _weak = rt::guard(&raw mut weak);
        rt::local!(response, DispatchResponse);
        V8ProfilerAgentImpl::startPreciseCoverage(
            response,
            (*this).m_backend as *mut V8ProfilerAgentImpl,
            params.callCount,
            params.detailed,
            params.allowTriggeredUpdates,
            &raw mut out_timestamp,
        );
        let _response = rt::guard(response);
        if DispatchResponse::IsFallThrough(response) {
            Dispatchable::DispatchFallThrough(dispatchable, DispatchResponse::Message(response));
            return;
        }
        if !DomainDispatcher_WeakPtr::get(weak.op_arrow()).is_null() {
            let mut result = unique_ptr_Serializable::new_157();
            let _result = rt::guard(&raw mut result);
            if DispatchResponse::IsSuccess(response) {
                rt::local!(serializer, ObjectSerializer);
                ObjectSerializer::ctor(serializer);
                let _serializer = rt::guard(serializer);
                ObjectSerializer::AddField_f64(
                    serializer,
                    MakeSpan::<10>(c"timestamp".as_ptr() as *const [i8; 10]),
                    &raw const out_timestamp,
                );
                unique_ptr_Serializable::op_assign_unique_ptr_Serializable_ref(
                    &raw mut result,
                    &mut rt::scoped(ObjectSerializer::Finish(serializer)).0,
                );
            } else {
                unique_ptr_Serializable::op_assign_unique_ptr_Serializable_ref(
                    &raw mut result,
                    &mut rt::scoped(Serializable::From(&mut rt::scoped(vector_JsType::new()).0)).0,
                );
            }
            DomainDispatcher::sendResponse(
                DomainDispatcher_WeakPtr::get(weak.op_arrow()),
                Dispatchable::CallId(dispatchable),
                response,
                unique_ptr_Serializable::new(&raw mut result),
            );
        }
    }

    pub unsafe fn stop(this: *mut Self, dispatchable: *mut Dispatchable) {
        // Prepare input parameters.
        // Declare output parameters.
        let mut out_profile = unique_ptr_Profile::new_157();
        let _out_profile = rt::guard(&raw mut out_profile);
        let mut weak = DomainDispatcher::weakPtr(this as *mut DomainDispatcher);
        let _weak = rt::guard(&raw mut weak);
        rt::local!(response, DispatchResponse);
        V8ProfilerAgentImpl::stop(response, (*this).m_backend as *mut V8ProfilerAgentImpl, &raw mut out_profile);
        let _response = rt::guard(response);
        if DispatchResponse::IsFallThrough(response) {
            Dispatchable::DispatchFallThrough(dispatchable, DispatchResponse::Message(response));
            return;
        }
        if !DomainDispatcher_WeakPtr::get(weak.op_arrow()).is_null() {
            let mut result = unique_ptr_Serializable::new_157();
            let _result = rt::guard(&raw mut result);
            if DispatchResponse::IsSuccess(response) {
                rt::local!(serializer, ObjectSerializer);
                ObjectSerializer::ctor(serializer);
                let _serializer = rt::guard(serializer);
                ObjectSerializer::AddField_unique_ptr_Profile(
                    serializer,
                    MakeSpan::<8>(c"profile".as_ptr() as *const [i8; 8]),
                    out_profile,
                );
                unique_ptr_Serializable::op_assign_unique_ptr_Serializable_ref(
                    &raw mut result,
                    &mut rt::scoped(ObjectSerializer::Finish(serializer)).0,
                );
            } else {
                unique_ptr_Serializable::op_assign_unique_ptr_Serializable_ref(
                    &raw mut result,
                    &mut rt::scoped(Serializable::From(&mut rt::scoped(vector_JsType::new()).0)).0,
                );
            }
            DomainDispatcher::sendResponse(
                DomainDispatcher_WeakPtr::get(weak.op_arrow()),
                Dispatchable::CallId(dispatchable),
                response,
                unique_ptr_Serializable::new(&raw mut result),
            );
        }
    }

    pub unsafe fn stopPreciseCoverage(this: *mut Self, dispatchable: *mut Dispatchable) {
        // Prepare input parameters.

        let mut weak = DomainDispatcher::weakPtr(this as *mut DomainDispatcher);
        let _weak = rt::guard(&raw mut weak);
        rt::local!(response, DispatchResponse);
        V8ProfilerAgentImpl::stopPreciseCoverage(response, (*this).m_backend as *mut V8ProfilerAgentImpl);
        let _response = rt::guard(response);
        if DispatchResponse::IsFallThrough(response) {
            Dispatchable::DispatchFallThrough(dispatchable, DispatchResponse::Message(response));
            return;
        }
        if !DomainDispatcher_WeakPtr::get(weak.op_arrow()).is_null() {
            DomainDispatcher::sendResponse(
                DomainDispatcher_WeakPtr::get(weak.op_arrow()),
                Dispatchable::CallId(dispatchable),
                response,
                unique_ptr_Serializable::new_mutrtcvoid(std::ptr::null_mut::<rt::c_void>()),
            );
        }
    }

    pub unsafe fn takePreciseCoverage(this: *mut Self, dispatchable: *mut Dispatchable) {
        // Prepare input parameters.
        // Declare output parameters.
        let mut out_result = unique_ptr_vector_unique_ptr_ScriptCoverage::new_157();
        let _out_result = rt::guard(&raw mut out_result);
        let mut out_timestamp = 0.0f64;
        let mut weak = DomainDispatcher::weakPtr(this as *mut DomainDispatcher);
        let _weak = rt::guard(&raw mut weak);
        rt::local!(response, DispatchResponse);
        V8ProfilerAgentImpl::takePreciseCoverage(
            response,
            (*this).m_backend as *mut V8ProfilerAgentImpl,
            &raw mut out_result,
            &raw mut out_timestamp,
        );
        let _response = rt::guard(response);
        if DispatchResponse::IsFallThrough(response) {
            Dispatchable::DispatchFallThrough(dispatchable, DispatchResponse::Message(response));
            return;
        }
        if !DomainDispatcher_WeakPtr::get(weak.op_arrow()).is_null() {
            let mut result = unique_ptr_Serializable::new_157();
            let _result = rt::guard(&raw mut result);
            if DispatchResponse::IsSuccess(response) {
                rt::local!(serializer, ObjectSerializer);
                ObjectSerializer::ctor(serializer);
                let _serializer = rt::guard(serializer);
                ObjectSerializer::AddField_a764(
                    serializer,
                    MakeSpan::<7>(c"result".as_ptr() as *const [i8; 7]),
                    out_result,
                );
                ObjectSerializer::AddField_f64(
                    serializer,
                    MakeSpan::<10>(c"timestamp".as_ptr() as *const [i8; 10]),
                    &raw const out_timestamp,
                );
                unique_ptr_Serializable::op_assign_unique_ptr_Serializable_ref(
                    &raw mut result,
                    &mut rt::scoped(ObjectSerializer::Finish(serializer)).0,
                );
            } else {
                unique_ptr_Serializable::op_assign_unique_ptr_Serializable_ref(
                    &raw mut result,
                    &mut rt::scoped(Serializable::From(&mut rt::scoped(vector_JsType::new()).0)).0,
                );
            }
            DomainDispatcher::sendResponse(
                DomainDispatcher_WeakPtr::get(weak.op_arrow()),
                Dispatchable::CallId(dispatchable),
                response,
                unique_ptr_Serializable::new(&raw mut result),
            );
        }
    }
}

/// This helper method (with a static map of redirects) is used from Dispatcher::wire
/// immediately below.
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
        let redirects = rt::new_at(
            rt::operator_new(size_of::<vector_pair_span_const_u8_span_const_u8>())
                as *mut vector_pair_span_const_u8_span_const_u8,
            vector_pair_span_const_u8_span_const_u8::new(),
        );
        redirects
    }
}

impl Dispatcher {
    pub unsafe fn wire(uber: *mut UberDispatcher, backend: *mut Backend) {
        let mut dispatcher = __Cr_make_unique_DomainDispatcherImpl_0_FrontendChannel_ptr_Backend_ptr_712_b12b2(
            UberDispatcher::channel(uber),
            backend,
        );
        let _dispatcher = rt::guard(&raw mut dispatcher);
        UberDispatcher::WireBackend(
            uber,
            SpanFrom(c"Profiler".as_ptr()),
            SortedRedirects(),
            unique_ptr_DomainDispatcher::__Cr_new_T_192_5224d::<DomainDispatcherImpl>(&raw mut dispatcher),
        );
    }
}

// ------------- Forward and enum declarations.

// ------------- Type and builder declarations.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProfileNode_vtable {
    pub AppendSerialized: unsafe fn(*const ProfileNode, *mut vector_JsType),
    pub destroy: unsafe fn(*mut ProfileNode),
    pub delete: unsafe fn(*mut ProfileNode),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProfileNode {
    pub base: ProtocolObject<ProfileNode>,
    pub m_id: i32,
    pub m_callFrame: __Cr_unique_ptr_CallFrame_2b440,
    pub m_hitCount: __Cr_optional_15d95<i32>,
    pub m_children: unique_ptr_vector_i32,
    pub m_deoptReason: __Cr_optional_695cf<String16, __optional_move_base_String16_0>,
    pub m_positionTicks: unique_ptr_61b4,
}

pub static ProfileNode_VTABLE: rt::Const<(rt::VTable<ProfileNode_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ProfileNode_vtable {
        AppendSerialized: ProfileNode::AppendSerialized,
        destroy: ProfileNode::dtor,
        delete: |p0| unsafe {
            ProfileNode::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProfileNode_ProfileNodeBuilder<const STATE: i32> {
    pub m_result: unique_ptr_ProfileNode,
}

impl rt::Destroy for ProfileNode_ProfileNodeBuilder<0> {
    #[inline(always)]
    unsafe fn destroy(this: *mut ProfileNode_ProfileNodeBuilder<0>) { ProfileNode_ProfileNodeBuilder::<0>::dtor(this) }
}

impl ProfileNode_ProfileNodeBuilder<0> {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { unique_ptr_ProfileNode::__Cr_dtor_a7a1a(&raw mut (*this).m_result); }

    #[inline]
    pub unsafe fn new() -> Self {
        let p_1 = rt::operator_new(size_of::<ProfileNode>()) as *mut ProfileNode;
        ProfileNode::ctor(p_1);
        Self { m_result: unique_ptr_ProfileNode::new_165(p_1) }
    }

    /// Defined below
    #[inline]
    pub unsafe fn setCallFrame(
        this: *mut Self,
        mut value: __Cr_unique_ptr_CallFrame_2b440,
    ) -> *mut ProfileNode_ProfileNodeBuilder<4> {
        let _value = rt::guard(&raw mut value);
        ProfileNode::setCallFrame((*this).m_result.op_arrow(), __Cr_unique_ptr_CallFrame_2b440::new(&raw mut value));
        Self::castState::<4>(this)
    }
}

impl ProfileNode_ProfileNodeBuilder<6> {
    #[inline]
    pub unsafe fn build(this: *mut Self) -> unique_ptr_ProfileNode {
        unique_ptr_ProfileNode::new(&raw mut (*this).m_result)
    }
}

impl<const STATE: i32> ProfileNode_ProfileNodeBuilder<STATE> {
    #[inline]
    pub unsafe fn castState<const N: i32>(this: *mut Self) -> *mut ProfileNode_ProfileNodeBuilder<N> {
        this as *mut ProfileNode_ProfileNodeBuilder<N>
    }
}

impl ProfileNode {
    #[inline]
    pub unsafe fn create() -> ProfileNode_ProfileNodeBuilder<0> { ProfileNode_ProfileNodeBuilder::<0>::new() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Profile_vtable {
    pub AppendSerialized: unsafe fn(*const Profile, *mut vector_JsType),
    pub destroy: unsafe fn(*mut Profile),
    pub delete: unsafe fn(*mut Profile),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Profile {
    pub base: ProtocolObject<Profile>,
    pub m_nodes: unique_ptr_vector_unique_ptr_ProfileNode,
    pub m_startTime: f64,
    pub m_endTime: f64,
    pub m_samples: unique_ptr_vector_i32,
    pub m_timeDeltas: unique_ptr_vector_i32,
}

pub static Profile_VTABLE: rt::Const<(rt::VTable<Profile_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: Profile_vtable {
        AppendSerialized: Profile::AppendSerialized,
        destroy: Profile::dtor,
        delete: |p0| unsafe {
            Profile::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Profile_ProfileBuilder<const STATE: i32> {
    pub m_result: unique_ptr_Profile,
}

impl rt::Destroy for Profile_ProfileBuilder<0> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Profile_ProfileBuilder<0>) { Profile_ProfileBuilder::<0>::dtor(this) }
}

impl Profile_ProfileBuilder<0> {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { unique_ptr_Profile::__Cr_dtor_8840c(&raw mut (*this).m_result); }

    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            m_result: unique_ptr_Profile::new_165(rt::new_at(
                rt::operator_new(size_of::<Profile>()) as *mut Profile,
                Profile::new(),
            )),
        }
    }

    /// Defined below
    #[inline]
    pub unsafe fn setNodes(
        this: *mut Self,
        mut value: unique_ptr_vector_unique_ptr_ProfileNode,
    ) -> *mut Profile_ProfileBuilder<2> {
        let _value = rt::guard(&raw mut value);
        Profile::setNodes((*this).m_result.op_arrow(), unique_ptr_vector_unique_ptr_ProfileNode::new(&raw mut value));
        Self::castState::<2>(this)
    }
}

impl Profile_ProfileBuilder<14> {
    #[inline]
    pub unsafe fn build(this: *mut Self) -> unique_ptr_Profile { unique_ptr_Profile::new(&raw mut (*this).m_result) }

    /// Defined below
    #[inline]
    pub unsafe fn setSamples(this: *mut Self, mut value: unique_ptr_vector_i32) -> *mut Self {
        let _value = rt::guard(&raw mut value);
        Profile::setSamples((*this).m_result.op_arrow(), unique_ptr_vector_i32::new(&raw mut value));
        this
    }

    /// Defined below
    #[inline]
    pub unsafe fn setTimeDeltas(this: *mut Self, mut value: unique_ptr_vector_i32) -> *mut Self {
        let _value = rt::guard(&raw mut value);
        Profile::setTimeDeltas((*this).m_result.op_arrow(), unique_ptr_vector_i32::new(&raw mut value));
        this
    }
}

impl<const STATE: i32> Profile_ProfileBuilder<STATE> {
    #[inline]
    pub unsafe fn castState<const N: i32>(this: *mut Self) -> *mut Profile_ProfileBuilder<N> {
        this as *mut Profile_ProfileBuilder<N>
    }
}

impl Profile {
    #[inline]
    pub unsafe fn create() -> Profile_ProfileBuilder<0> { Profile_ProfileBuilder::<0>::new() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PositionTickInfo_vtable {
    pub AppendSerialized: unsafe fn(*const PositionTickInfo, *mut vector_JsType),
    pub destroy: unsafe fn(*mut PositionTickInfo),
    pub delete: unsafe fn(*mut PositionTickInfo),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PositionTickInfo {
    pub base: ProtocolObject<PositionTickInfo>,
    pub m_line: i32,
    pub m_ticks: i32,
}

pub static PositionTickInfo_VTABLE: rt::Const<(rt::VTable<PositionTickInfo_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: PositionTickInfo_vtable {
        AppendSerialized: PositionTickInfo::AppendSerialized,
        destroy: PositionTickInfo::dtor,
        delete: |p0| unsafe {
            PositionTickInfo::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PositionTickInfo_PositionTickInfoBuilder<const STATE: i32> {
    pub m_result: unique_ptr_PositionTickInfo,
}

impl rt::Destroy for PositionTickInfo_PositionTickInfoBuilder<0> {
    #[inline(always)]
    unsafe fn destroy(this: *mut PositionTickInfo_PositionTickInfoBuilder<0>) {
        PositionTickInfo_PositionTickInfoBuilder::<0>::dtor(this)
    }
}

impl PositionTickInfo_PositionTickInfoBuilder<0> {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { unique_ptr_PositionTickInfo::__Cr_dtor_a7a8e(&raw mut (*this).m_result); }

    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            m_result: unique_ptr_PositionTickInfo::new_165(rt::new_at(
                rt::operator_new(size_of::<PositionTickInfo>()) as *mut PositionTickInfo,
                PositionTickInfo::new(),
            )),
        }
    }

    /// Defined below
    #[inline]
    pub unsafe fn setLine(this: *mut Self, value: i32) -> *mut PositionTickInfo_PositionTickInfoBuilder<2> {
        PositionTickInfo::setLine((*this).m_result.op_arrow(), value);
        Self::castState::<2>(this)
    }
}

impl PositionTickInfo_PositionTickInfoBuilder<6> {
    #[inline]
    pub unsafe fn build(this: *mut Self) -> unique_ptr_PositionTickInfo {
        unique_ptr_PositionTickInfo::new(&raw mut (*this).m_result)
    }
}

impl<const STATE: i32> PositionTickInfo_PositionTickInfoBuilder<STATE> {
    #[inline]
    pub unsafe fn castState<const N: i32>(this: *mut Self) -> *mut PositionTickInfo_PositionTickInfoBuilder<N> {
        this as *mut PositionTickInfo_PositionTickInfoBuilder<N>
    }
}

impl PositionTickInfo {
    #[inline]
    pub unsafe fn create() -> PositionTickInfo_PositionTickInfoBuilder<0> {
        PositionTickInfo_PositionTickInfoBuilder::<0>::new()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CoverageRange_vtable {
    pub AppendSerialized: unsafe fn(*const CoverageRange, *mut vector_JsType),
    pub destroy: unsafe fn(*mut CoverageRange),
    pub delete: unsafe fn(*mut CoverageRange),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CoverageRange {
    pub base: ProtocolObject<CoverageRange>,
    pub m_startOffset: i32,
    pub m_endOffset: i32,
    pub m_count: i32,
}

pub static CoverageRange_VTABLE: rt::Const<(rt::VTable<CoverageRange_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CoverageRange_vtable {
        AppendSerialized: CoverageRange::AppendSerialized,
        destroy: CoverageRange::dtor,
        delete: |p0| unsafe {
            CoverageRange::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CoverageRange_CoverageRangeBuilder<const STATE: i32> {
    pub m_result: unique_ptr_CoverageRange,
}

impl rt::Destroy for CoverageRange_CoverageRangeBuilder<0> {
    #[inline(always)]
    unsafe fn destroy(this: *mut CoverageRange_CoverageRangeBuilder<0>) {
        CoverageRange_CoverageRangeBuilder::<0>::dtor(this)
    }
}

impl CoverageRange_CoverageRangeBuilder<0> {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { unique_ptr_CoverageRange::__Cr_dtor_bd60a(&raw mut (*this).m_result); }

    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            m_result: unique_ptr_CoverageRange::new_165(rt::new_at(
                rt::operator_new(size_of::<CoverageRange>()) as *mut CoverageRange,
                CoverageRange::new(),
            )),
        }
    }

    /// Defined below
    #[inline]
    pub unsafe fn setStartOffset(this: *mut Self, value: i32) -> *mut CoverageRange_CoverageRangeBuilder<2> {
        CoverageRange::setStartOffset((*this).m_result.op_arrow(), value);
        Self::castState::<2>(this)
    }
}

impl CoverageRange_CoverageRangeBuilder<14> {
    #[inline]
    pub unsafe fn build(this: *mut Self) -> unique_ptr_CoverageRange {
        unique_ptr_CoverageRange::new(&raw mut (*this).m_result)
    }
}

impl<const STATE: i32> CoverageRange_CoverageRangeBuilder<STATE> {
    #[inline]
    pub unsafe fn castState<const N: i32>(this: *mut Self) -> *mut CoverageRange_CoverageRangeBuilder<N> {
        this as *mut CoverageRange_CoverageRangeBuilder<N>
    }
}

impl CoverageRange {
    #[inline]
    pub unsafe fn create() -> CoverageRange_CoverageRangeBuilder<0> { CoverageRange_CoverageRangeBuilder::<0>::new() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FunctionCoverage_vtable {
    pub AppendSerialized: unsafe fn(*const FunctionCoverage, *mut vector_JsType),
    pub destroy: unsafe fn(*mut FunctionCoverage),
    pub delete: unsafe fn(*mut FunctionCoverage),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FunctionCoverage {
    pub base: ProtocolObject<FunctionCoverage>,
    pub m_functionName: String16,
    pub m_ranges: unique_ptr_vector_unique_ptr_CoverageRange,
    pub m_isBlockCoverage: bool,
}

pub static FunctionCoverage_VTABLE: rt::Const<(rt::VTable<FunctionCoverage_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FunctionCoverage_vtable {
        AppendSerialized: FunctionCoverage::AppendSerialized,
        destroy: FunctionCoverage::dtor,
        delete: |p0| unsafe {
            FunctionCoverage::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FunctionCoverage_FunctionCoverageBuilder<const STATE: i32> {
    pub m_result: unique_ptr_FunctionCoverage,
}

impl rt::Destroy for FunctionCoverage_FunctionCoverageBuilder<0> {
    #[inline(always)]
    unsafe fn destroy(this: *mut FunctionCoverage_FunctionCoverageBuilder<0>) {
        FunctionCoverage_FunctionCoverageBuilder::<0>::dtor(this)
    }
}

impl FunctionCoverage_FunctionCoverageBuilder<0> {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { unique_ptr_FunctionCoverage::__Cr_dtor_ebb7b(&raw mut (*this).m_result); }

    #[inline]
    pub unsafe fn new() -> Self {
        let p_1 = rt::operator_new(size_of::<FunctionCoverage>()) as *mut FunctionCoverage;
        FunctionCoverage::ctor(p_1);
        Self { m_result: unique_ptr_FunctionCoverage::new_165(p_1) }
    }

    /// Defined below
    #[inline]
    pub unsafe fn setFunctionName(
        this: *mut Self,
        value: *const String16,
    ) -> *mut FunctionCoverage_FunctionCoverageBuilder<2> {
        FunctionCoverage::setFunctionName((*this).m_result.op_arrow(), value);
        Self::castState::<2>(this)
    }
}

impl FunctionCoverage_FunctionCoverageBuilder<14> {
    #[inline]
    pub unsafe fn build(this: *mut Self) -> unique_ptr_FunctionCoverage {
        unique_ptr_FunctionCoverage::new(&raw mut (*this).m_result)
    }
}

impl<const STATE: i32> FunctionCoverage_FunctionCoverageBuilder<STATE> {
    #[inline]
    pub unsafe fn castState<const N: i32>(this: *mut Self) -> *mut FunctionCoverage_FunctionCoverageBuilder<N> {
        this as *mut FunctionCoverage_FunctionCoverageBuilder<N>
    }
}

impl FunctionCoverage {
    #[inline]
    pub unsafe fn create() -> FunctionCoverage_FunctionCoverageBuilder<0> {
        FunctionCoverage_FunctionCoverageBuilder::<0>::new()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScriptCoverage_vtable {
    pub AppendSerialized: unsafe fn(*const ScriptCoverage, *mut vector_JsType),
    pub destroy: unsafe fn(*mut ScriptCoverage),
    pub delete: unsafe fn(*mut ScriptCoverage),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScriptCoverage {
    pub base: ProtocolObject<ScriptCoverage>,
    pub m_scriptId: String16,
    pub m_url: String16,
    pub m_functions: unique_ptr_d8fe,
}

pub static ScriptCoverage_VTABLE: rt::Const<(rt::VTable<ScriptCoverage_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ScriptCoverage_vtable {
        AppendSerialized: ScriptCoverage::AppendSerialized,
        destroy: ScriptCoverage::dtor,
        delete: |p0| unsafe {
            ScriptCoverage::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScriptCoverage_ScriptCoverageBuilder<const STATE: i32> {
    pub m_result: unique_ptr_ScriptCoverage,
}

impl rt::Destroy for ScriptCoverage_ScriptCoverageBuilder<0> {
    #[inline(always)]
    unsafe fn destroy(this: *mut ScriptCoverage_ScriptCoverageBuilder<0>) {
        ScriptCoverage_ScriptCoverageBuilder::<0>::dtor(this)
    }
}

impl ScriptCoverage_ScriptCoverageBuilder<0> {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { unique_ptr_ScriptCoverage::__Cr_dtor_4c9bf(&raw mut (*this).m_result); }

    #[inline]
    pub unsafe fn new() -> Self {
        let p_1 = rt::operator_new(size_of::<ScriptCoverage>()) as *mut ScriptCoverage;
        ScriptCoverage::ctor(p_1);
        Self { m_result: unique_ptr_ScriptCoverage::new_165(p_1) }
    }

    /// Defined below
    #[inline]
    pub unsafe fn setScriptId(this: *mut Self, value: *const String16) -> *mut ScriptCoverage_ScriptCoverageBuilder<2> {
        ScriptCoverage::setScriptId((*this).m_result.op_arrow(), value);
        Self::castState::<2>(this)
    }
}

impl ScriptCoverage_ScriptCoverageBuilder<14> {
    #[inline]
    pub unsafe fn build(this: *mut Self) -> unique_ptr_ScriptCoverage {
        unique_ptr_ScriptCoverage::new(&raw mut (*this).m_result)
    }
}

impl<const STATE: i32> ScriptCoverage_ScriptCoverageBuilder<STATE> {
    #[inline]
    pub unsafe fn castState<const N: i32>(this: *mut Self) -> *mut ScriptCoverage_ScriptCoverageBuilder<N> {
        this as *mut ScriptCoverage_ScriptCoverageBuilder<N>
    }
}

impl ScriptCoverage {
    #[inline]
    pub unsafe fn create() -> ScriptCoverage_ScriptCoverageBuilder<0> {
        ScriptCoverage_ScriptCoverageBuilder::<0>::new()
    }
}

impl ProfileNode {
    /// Defined below
    /// ------------- Type and builder method definitions.
    ///
    /// These methods separate from the type declaration because of
    /// https://github.com/llvm/llvm-project/issues/59966. The DevTools protocol has
    /// mutually recursive types, so we cannot simply reorder the types.
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.base.vptr = &raw const ProfileNode_VTABLE.0.0.slots as *const rt::Table;
        unique_ptr_61b4::__Cr_dtor_6f595(&raw mut (*this).m_positionTicks);
        __Cr_optional_695cf::<String16, __optional_move_base_String16_0>::__Cr_dtor_62a34(
            &raw mut (*this).m_deoptReason,
        );
        unique_ptr_vector_i32::__Cr_dtor_deea1(&raw mut (*this).m_children);
        __Cr_unique_ptr_CallFrame_2b440::__Cr_dtor_de40d(&raw mut (*this).m_callFrame);
        ProtocolObject::<Self>::v8_crdtp_dtor_5c483(this as *mut ProtocolObject<Self>);
    }

    /// Defined below
    #[inline]
    pub unsafe fn setId(this: *mut Self, value: i32) { (*this).m_id = value; }

    /// Defined below
    #[inline]
    pub unsafe fn setCallFrame(this: *mut Self, mut value: __Cr_unique_ptr_CallFrame_2b440) {
        let _value = rt::guard(&raw mut value);
        __Cr_unique_ptr_CallFrame_2b440::op_assign_unique_ptr_CallFrame_ref(
            &raw mut (*this).m_callFrame,
            &raw mut value,
        );
    }

    /// Defined below
    #[inline]
    pub unsafe fn setHitCount(this: *mut Self, value: i32) {
        (*this).m_hitCount = __Cr_optional_15d95::<i32>::__Cr_new_T_389_124fd(value);
    }

    /// Defined below
    #[inline]
    pub unsafe fn setChildren(this: *mut Self, mut value: unique_ptr_vector_i32) {
        let _value = rt::guard(&raw mut value);
        unique_ptr_vector_i32::op_assign_unique_ptr_vector_i32_ref(&raw mut (*this).m_children, &raw mut value);
    }

    /// Defined below
    #[inline]
    pub unsafe fn setDeoptReason(this: *mut Self, value: *const String16) {
        __Cr_optional_695cf::<String16, __optional_move_base_String16_0>::__Cr_op_assign_String16_ref_0_String16_ref_444_cf981(&raw mut (*this).m_deoptReason, value);
    }

    /// Defined below
    #[inline]
    pub unsafe fn setPositionTicks(this: *mut Self, mut value: unique_ptr_61b4) {
        let _value = rt::guard(&raw mut value);
        unique_ptr_61b4::op_assign_unique_ptr_61b4_ref(&raw mut (*this).m_positionTicks, &raw mut value);
    }
}

impl ProfileNode_ProfileNodeBuilder<4> {
    /// Defined below
    #[inline]
    pub unsafe fn setId(this: *mut Self, value: i32) -> *mut ProfileNode_ProfileNodeBuilder<6> {
        ProfileNode::setId((*this).m_result.op_arrow(), value);
        Self::castState::<6>(this)
    }

    /// Defined below
    #[inline]
    pub unsafe fn setHitCount(this: *mut Self, value: i32) -> *mut Self {
        ProfileNode::setHitCount((*this).m_result.op_arrow(), value);
        this
    }
}

impl ProfileNode {
    /// Defined below
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        *(this as *mut ProtocolObject<Self>) = ProtocolObject::<Self>::v8_crdtp_new_ed798();
        (*this).base.base.vptr = &raw const ProfileNode_VTABLE.0.0.slots as *const rt::Table;
        (*this).m_callFrame = __Cr_unique_ptr_CallFrame_2b440::new_157();
        (*this).m_hitCount = __Cr_optional_15d95::<i32>::__Cr_new_fc009();
        (*this).m_children = unique_ptr_vector_i32::new_157();
        (*this).m_deoptReason = __Cr_optional_695cf::<String16, __optional_move_base_String16_0>::__Cr_new_5e35f();
        (*this).m_positionTicks = unique_ptr_61b4::new_157();
        (*this).m_id = 0;
    }
}

impl Profile {
    /// Defined below
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.base.vptr = &raw const Profile_VTABLE.0.0.slots as *const rt::Table;
        unique_ptr_vector_i32::__Cr_dtor_deea1(&raw mut (*this).m_timeDeltas);
        unique_ptr_vector_i32::__Cr_dtor_deea1(&raw mut (*this).m_samples);
        unique_ptr_vector_unique_ptr_ProfileNode::__Cr_dtor_bcbb6(&raw mut (*this).m_nodes);
        ProtocolObject::<Self>::v8_crdtp_dtor_5b04a(this as *mut ProtocolObject<Self>);
    }

    /// Defined below
    #[inline]
    pub unsafe fn setNodes(this: *mut Self, mut value: unique_ptr_vector_unique_ptr_ProfileNode) {
        let _value = rt::guard(&raw mut value);
        unique_ptr_vector_unique_ptr_ProfileNode::op_assign_unique_ptr_vector_unique_ptr_ProfileNode_ref(
            &raw mut (*this).m_nodes,
            &raw mut value,
        );
    }

    /// Defined below
    #[inline]
    pub unsafe fn setStartTime(this: *mut Self, value: f64) { (*this).m_startTime = value; }

    /// Defined below
    #[inline]
    pub unsafe fn setEndTime(this: *mut Self, value: f64) { (*this).m_endTime = value; }

    /// Defined below
    #[inline]
    pub unsafe fn setSamples(this: *mut Self, mut value: unique_ptr_vector_i32) {
        let _value = rt::guard(&raw mut value);
        unique_ptr_vector_i32::op_assign_unique_ptr_vector_i32_ref(&raw mut (*this).m_samples, &raw mut value);
    }

    /// Defined below
    #[inline]
    pub unsafe fn setTimeDeltas(this: *mut Self, mut value: unique_ptr_vector_i32) {
        let _value = rt::guard(&raw mut value);
        unique_ptr_vector_i32::op_assign_unique_ptr_vector_i32_ref(&raw mut (*this).m_timeDeltas, &raw mut value);
    }
}

impl Profile_ProfileBuilder<2> {
    /// Defined below
    #[inline]
    pub unsafe fn setStartTime(this: *mut Self, value: f64) -> *mut Profile_ProfileBuilder<6> {
        Profile::setStartTime((*this).m_result.op_arrow(), value);
        Self::castState::<6>(this)
    }
}

impl Profile_ProfileBuilder<6> {
    /// Defined below
    #[inline]
    pub unsafe fn setEndTime(this: *mut Self, value: f64) -> *mut Profile_ProfileBuilder<14> {
        Profile::setEndTime((*this).m_result.op_arrow(), value);
        Self::castState::<14>(this)
    }
}

impl Profile {
    /// Defined below
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self {
            base: ProtocolObject::<Self>::v8_crdtp_new_30d13(),
            m_nodes: unique_ptr_vector_unique_ptr_ProfileNode::new_157(),
            m_startTime: 0.0,
            m_endTime: 0.0,
            m_samples: unique_ptr_vector_i32::new_157(),
            m_timeDeltas: unique_ptr_vector_i32::new_157(),
        };
        this.base.base.vptr = &raw const Profile_VTABLE.0.0.slots as *const rt::Table;
        this.m_startTime = 0.0;
        this.m_endTime = 0.0;
        this
    }
}

impl PositionTickInfo {
    /// Defined below
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        ProtocolObject::<Self>::v8_crdtp_dtor_2f726(this as *mut ProtocolObject<Self>);
    }

    /// Defined below
    #[inline]
    pub unsafe fn setLine(this: *mut Self, value: i32) { (*this).m_line = value; }

    /// Defined below
    #[inline]
    pub unsafe fn setTicks(this: *mut Self, value: i32) { (*this).m_ticks = value; }
}

impl PositionTickInfo_PositionTickInfoBuilder<2> {
    /// Defined below
    #[inline]
    pub unsafe fn setTicks(this: *mut Self, value: i32) -> *mut PositionTickInfo_PositionTickInfoBuilder<6> {
        PositionTickInfo::setTicks((*this).m_result.op_arrow(), value);
        Self::castState::<6>(this)
    }
}

impl PositionTickInfo {
    /// Defined below
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: ProtocolObject::<Self>::v8_crdtp_new_34d0b(), m_line: 0, m_ticks: 0 };
        this.base.base.vptr = &raw const PositionTickInfo_VTABLE.0.0.slots as *const rt::Table;
        this.m_line = 0;
        this.m_ticks = 0;
        this
    }
}

impl CoverageRange {
    /// Defined below
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        ProtocolObject::<Self>::v8_crdtp_dtor_e10cb(this as *mut ProtocolObject<Self>);
    }

    /// Defined below
    #[inline]
    pub unsafe fn setStartOffset(this: *mut Self, value: i32) { (*this).m_startOffset = value; }

    /// Defined below
    #[inline]
    pub unsafe fn setEndOffset(this: *mut Self, value: i32) { (*this).m_endOffset = value; }

    /// Defined below
    #[inline]
    pub unsafe fn setCount(this: *mut Self, value: i32) { (*this).m_count = value; }
}

impl CoverageRange_CoverageRangeBuilder<2> {
    /// Defined below
    #[inline]
    pub unsafe fn setEndOffset(this: *mut Self, value: i32) -> *mut CoverageRange_CoverageRangeBuilder<6> {
        CoverageRange::setEndOffset((*this).m_result.op_arrow(), value);
        Self::castState::<6>(this)
    }
}

impl CoverageRange_CoverageRangeBuilder<6> {
    /// Defined below
    #[inline]
    pub unsafe fn setCount(this: *mut Self, value: i32) -> *mut CoverageRange_CoverageRangeBuilder<14> {
        CoverageRange::setCount((*this).m_result.op_arrow(), value);
        Self::castState::<14>(this)
    }
}

impl CoverageRange {
    /// Defined below
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this =
            Self { base: ProtocolObject::<Self>::v8_crdtp_new_b52d5(), m_startOffset: 0, m_endOffset: 0, m_count: 0 };
        this.base.base.vptr = &raw const CoverageRange_VTABLE.0.0.slots as *const rt::Table;
        this.m_startOffset = 0;
        this.m_endOffset = 0;
        this.m_count = 0;
        this
    }
}

impl FunctionCoverage {
    /// Defined below
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.base.vptr = &raw const FunctionCoverage_VTABLE.0.0.slots as *const rt::Table;
        unique_ptr_vector_unique_ptr_CoverageRange::__Cr_dtor_706a5(&raw mut (*this).m_ranges);
        String16::dtor(&raw mut (*this).m_functionName);
        ProtocolObject::<Self>::v8_crdtp_dtor_95ba6(this as *mut ProtocolObject<Self>);
    }

    /// Defined below
    #[inline]
    pub unsafe fn setFunctionName(this: *mut Self, value: *const String16) {
        String16::v8_inspector_op_assign_String16_ref_1bcf5(&raw mut (*this).m_functionName, value);
    }

    /// Defined below
    #[inline]
    pub unsafe fn setRanges(this: *mut Self, mut value: unique_ptr_vector_unique_ptr_CoverageRange) {
        let _value = rt::guard(&raw mut value);
        unique_ptr_vector_unique_ptr_CoverageRange::op_assign_unique_ptr_vector_unique_ptr_CoverageRange_ref(
            &raw mut (*this).m_ranges,
            &raw mut value,
        );
    }

    /// Defined below
    #[inline]
    pub unsafe fn setIsBlockCoverage(this: *mut Self, value: bool) { (*this).m_isBlockCoverage = value; }
}

impl FunctionCoverage_FunctionCoverageBuilder<2> {
    /// Defined below
    #[inline]
    pub unsafe fn setRanges(
        this: *mut Self,
        mut value: unique_ptr_vector_unique_ptr_CoverageRange,
    ) -> *mut FunctionCoverage_FunctionCoverageBuilder<6> {
        let _value = rt::guard(&raw mut value);
        FunctionCoverage::setRanges(
            (*this).m_result.op_arrow(),
            unique_ptr_vector_unique_ptr_CoverageRange::new(&raw mut value),
        );
        Self::castState::<6>(this)
    }
}

impl FunctionCoverage_FunctionCoverageBuilder<6> {
    /// Defined below
    #[inline]
    pub unsafe fn setIsBlockCoverage(
        this: *mut Self,
        value: bool,
    ) -> *mut FunctionCoverage_FunctionCoverageBuilder<14> {
        FunctionCoverage::setIsBlockCoverage((*this).m_result.op_arrow(), value);
        Self::castState::<14>(this)
    }
}

impl FunctionCoverage {
    /// Defined below
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        *(this as *mut ProtocolObject<Self>) = ProtocolObject::<Self>::v8_crdtp_new_d98bb();
        (*this).base.base.vptr = &raw const FunctionCoverage_VTABLE.0.0.slots as *const rt::Table;
        String16::ctor(&raw mut (*this).m_functionName);
        (*this).m_ranges = unique_ptr_vector_unique_ptr_CoverageRange::new_157();
        (*this).m_isBlockCoverage = false;
    }
}

impl ScriptCoverage {
    /// Defined below
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.base.vptr = &raw const ScriptCoverage_VTABLE.0.0.slots as *const rt::Table;
        unique_ptr_d8fe::__Cr_dtor_d52ec(&raw mut (*this).m_functions);
        String16::dtor(&raw mut (*this).m_url);
        String16::dtor(&raw mut (*this).m_scriptId);
        ProtocolObject::<Self>::v8_crdtp_dtor_e55a1(this as *mut ProtocolObject<Self>);
    }

    /// Defined below
    #[inline]
    pub unsafe fn setScriptId(this: *mut Self, value: *const String16) {
        String16::v8_inspector_op_assign_String16_ref_1bcf5(&raw mut (*this).m_scriptId, value);
    }

    /// Defined below
    #[inline]
    pub unsafe fn setUrl(this: *mut Self, value: *const String16) {
        String16::v8_inspector_op_assign_String16_ref_1bcf5(&raw mut (*this).m_url, value);
    }

    /// Defined below
    #[inline]
    pub unsafe fn setFunctions(this: *mut Self, mut value: unique_ptr_d8fe) {
        let _value = rt::guard(&raw mut value);
        unique_ptr_d8fe::op_assign_unique_ptr_d8fe_ref(&raw mut (*this).m_functions, &raw mut value);
    }
}

impl ScriptCoverage_ScriptCoverageBuilder<2> {
    /// Defined below
    #[inline]
    pub unsafe fn setUrl(this: *mut Self, value: *const String16) -> *mut ScriptCoverage_ScriptCoverageBuilder<6> {
        ScriptCoverage::setUrl((*this).m_result.op_arrow(), value);
        Self::castState::<6>(this)
    }
}

impl ScriptCoverage_ScriptCoverageBuilder<6> {
    /// Defined below
    #[inline]
    pub unsafe fn setFunctions(
        this: *mut Self,
        mut value: unique_ptr_d8fe,
    ) -> *mut ScriptCoverage_ScriptCoverageBuilder<14> {
        let _value = rt::guard(&raw mut value);
        ScriptCoverage::setFunctions((*this).m_result.op_arrow(), unique_ptr_d8fe::new(&raw mut value));
        Self::castState::<14>(this)
    }
}

impl ScriptCoverage {
    /// Defined below
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        *(this as *mut ProtocolObject<Self>) = ProtocolObject::<Self>::v8_crdtp_new_3c479();
        (*this).base.base.vptr = &raw const ScriptCoverage_VTABLE.0.0.slots as *const rt::Table;
        String16::ctor(&raw mut (*this).m_scriptId);
        String16::ctor(&raw mut (*this).m_url);
        (*this).m_functions = unique_ptr_d8fe::new_157();
    }
}

// ------------- Backend interface.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Backend_vtable {
    pub destroy: unsafe fn(*mut Backend),
    pub delete: unsafe fn(*mut Backend),
    pub disable: unsafe fn(*mut DispatchResponse, *mut Backend),
    pub enable: unsafe fn(*mut DispatchResponse, *mut Backend),
    pub getBestEffortCoverage:
        unsafe fn(*mut DispatchResponse, *mut Backend, *mut unique_ptr_vector_unique_ptr_ScriptCoverage),
    pub setSamplingInterval: unsafe fn(*mut DispatchResponse, *mut Backend, i32),
    pub start: unsafe fn(*mut DispatchResponse, *mut Backend),
    pub startPreciseCoverage: unsafe fn(*mut DispatchResponse, *mut Backend, u16, u16, u16, *mut f64),
    pub stop: unsafe fn(*mut DispatchResponse, *mut Backend, *mut unique_ptr_Profile),
    pub stopPreciseCoverage: unsafe fn(*mut DispatchResponse, *mut Backend),
    pub takePreciseCoverage:
        unsafe fn(*mut DispatchResponse, *mut Backend, *mut unique_ptr_vector_unique_ptr_ScriptCoverage, *mut f64),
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
        disable: |p0, p1| rt::pure_virtual(),
        enable: |p0, p1| rt::pure_virtual(),
        getBestEffortCoverage: |p0, p1, p2| rt::pure_virtual(),
        setSamplingInterval: |p0, p1, p2| rt::pure_virtual(),
        start: |p0, p1| rt::pure_virtual(),
        startPreciseCoverage: |p0, p1, p2, p3, p4, p5| rt::pure_virtual(),
        stop: |p0, p1, p2| rt::pure_virtual(),
        stopPreciseCoverage: |p0, p1| rt::pure_virtual(),
        takePreciseCoverage: |p0, p1, p2, p3| rt::pure_virtual(),
    },
},));

impl Backend {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: &raw const Backend_VTABLE.0.0.slots as *const rt::Table } }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {}
}

// ------------- Frontend interface.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Frontend {
    pub frontend_channel_: *mut FrontendChannel,
}

impl Frontend {
    #[inline]
    pub unsafe fn new(frontend_channel: *mut FrontendChannel) -> Self { Self { frontend_channel_: frontend_channel } }
}

// ------------- Dispatcher.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Dispatcher {
    pub _empty: u8,
}
