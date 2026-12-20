// Copyright 2016 The Chromium Authors
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From gen/src/inspector/protocol/Debugger.cpp, gen/src/inspector/protocol/Debugger.h

use crate::lib::__optional::optional::optional_i32;
use crate::src::copies::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_CallFrame_bd9ae, __Cr_unique_ptr_RemoteObject_46b3c, __Cr_unique_ptr_SearchMatch_25ae3,
    __Cr_unique_ptr_SearchMatch_f5056, __Cr_unique_ptr_StackTraceId_8b5b0, __Cr_unique_ptr_StackTrace_d8333,
    __Cr_unique_ptr_vector_unique_ptr_CallFrame_9e100, make_unique_30e7, unique_ptr_4769, unique_ptr_BreakLocation,
    unique_ptr_CallArgument, unique_ptr_DebugSymbols, unique_ptr_DeferredMessage, unique_ptr_DictionaryValue,
    unique_ptr_DomainDispatcher, unique_ptr_ExceptionDetails, unique_ptr_Location, unique_ptr_ResolvedBreakpoint,
    unique_ptr_Scope, unique_ptr_ScriptPosition, unique_ptr_Serializable, unique_ptr_WasmDisassemblyChunk,
    unique_ptr_vector_String16, unique_ptr_vector_i32, unique_ptr_vector_unique_ptr_BreakLocation,
    unique_ptr_vector_unique_ptr_DebugSymbols, unique_ptr_vector_unique_ptr_Location,
    unique_ptr_vector_unique_ptr_LocationRange, unique_ptr_vector_unique_ptr_Scope,
    unique_ptr_vector_unique_ptr_ScriptPosition, unique_ptr_vector_unique_ptr_SearchMatch,
};
use crate::src::copies::lib::__optional::optional::{optional_Binary, optional_String16, optional_bool, optional_f64};
use crate::src::copies::lib::__utility::pair::__Cr_pair_span_const_u8_member_1a949;
use crate::src::copies::lib::__vector::vector::{
    __Cr_vector_pair_span_const_u8_member_061d2, vector_pair_span_const_u8_span_const_u8, vector_u8,
};
use crate::src::copies::lib::initializer_list::std__initializer_list_pair_span_const_u8_member_d6240;
use crate::src::copies::lib::span::{span_const_i8, span_const_u8};
use crate::src::inspector::string_16::String16;
use crate::src::inspector::string_util::{Binary, ConvertAssociatedData_String16, ProtocolTypeTraits_String16};
use crate::src::inspector::v8_debugger_agent_impl::V8DebuggerAgentImpl;
use crate::third_party::inspector_protocol::crdtp::cbor::EncodeIndefiniteLengthMapStart;
use crate::third_party::inspector_protocol::crdtp::dispatch::{
    CreateNotification, DispatchResponse, Dispatchable, DomainDispatcher, DomainDispatcher_WeakPtr, UberDispatcher,
};
use crate::third_party::inspector_protocol::crdtp::find_by_first::v8_crdtp_FindByFirst_member_vector_pair_span_const_u8_member_ref_span_const_f7bf6;
use crate::third_party::inspector_protocol::crdtp::frontend_channel::{FrontendChannel, FrontendChannel_vtable};
use crate::third_party::inspector_protocol::crdtp::protocol_core::{
    ContainerSerializer, DeferredMessage, DeferredMessage_vtable, DeserializableProtocolObject_0f86,
    DeserializableProtocolObject_25d6, DeserializableProtocolObject_60eb, DeserializableProtocolObject_SearchMatch,
    DeserializableProtocolObject_continueToLocationParams, DeserializableProtocolObject_disassembleWasmModuleParams,
    DeserializableProtocolObject_enableParams, DeserializableProtocolObject_evaluateOnCallFrameParams,
    DeserializableProtocolObject_getPossibleBreakpointsParams, DeserializableProtocolObject_getScriptSourceParams,
    DeserializableProtocolObject_getStackTraceParams, DeserializableProtocolObject_getWasmBytecodeParams,
    DeserializableProtocolObject_nextWasmDisassemblyChunkParams, DeserializableProtocolObject_pauseOnAsyncCallParams,
    DeserializableProtocolObject_removeBreakpointParams, DeserializableProtocolObject_restartFrameParams,
    DeserializableProtocolObject_resumeParams, DeserializableProtocolObject_searchInContentParams,
    DeserializableProtocolObject_setAsyncCallStackDepthParams, DeserializableProtocolObject_setBlackboxPatternsParams,
    DeserializableProtocolObject_setBlackboxedRangesParams, DeserializableProtocolObject_setBreakpointByUrlParams,
    DeserializableProtocolObject_setBreakpointParams, DeserializableProtocolObject_setBreakpointsActiveParams,
    DeserializableProtocolObject_setPauseOnExceptionsParams, DeserializableProtocolObject_setReturnValueParams,
    DeserializableProtocolObject_setScriptSourceParams, DeserializableProtocolObject_setSkipAllPausesParams,
    DeserializableProtocolObject_setVariableValueParams, DeserializableProtocolObject_stepIntoParams,
    DeserializableProtocolObject_stepOverParams, DeserializerDescriptor, DeserializerDescriptor_Field,
    DeserializerState, ObjectSerializer, ProtocolObject_BreakLocation, ProtocolObject_DebugSymbols,
    ProtocolObject_Location, ProtocolObject_LocationRange, ProtocolObject_ResolvedBreakpoint, ProtocolObject_Scope,
    ProtocolObject_ScriptPosition, ProtocolObject_SearchMatch, ProtocolObject_WasmDisassemblyChunk,
    ProtocolTypeTraits_70c1, ProtocolTypeTraits_8dc4, ProtocolTypeTraits_97b7, ProtocolTypeTraits_bool,
    ProtocolTypeTraits_f64, ProtocolTypeTraits_i32, ProtocolTypeTraits_optional_String16,
    ProtocolTypeTraits_optional_bool, ProtocolTypeTraits_optional_f64, ProtocolTypeTraits_optional_i32,
    ProtocolTypeTraits_unique_ptr_CallArgument, ProtocolTypeTraits_unique_ptr_Location,
    ProtocolTypeTraits_unique_ptr_RemoteObject, ProtocolTypeTraits_unique_ptr_ScriptPosition,
    ProtocolTypeTraits_unique_ptr_StackTraceId, ProtocolTypeTraits_unique_ptr_vector_String16,
    ProtocolTypeTraits_unique_ptr_vector_i32, v8_crdtp_ProtocolObject_CallFrame_b4d00,
};
use crate::third_party::inspector_protocol::crdtp::serializable::Serializable;
use crate::third_party::inspector_protocol::crdtp::span::{
    MakeSpan_10, MakeSpan_11, MakeSpan_12, MakeSpan_13, MakeSpan_14, MakeSpan_15, MakeSpan_16, MakeSpan_17,
    MakeSpan_18, MakeSpan_19, MakeSpan_20, MakeSpan_22, MakeSpan_24, MakeSpan_4, MakeSpan_5, MakeSpan_6, MakeSpan_7,
    MakeSpan_8, MakeSpan_9, SpanFrom,
};

pub static Metainfo_domainName: rt::Const<[i8; 9]> = rt::Const::new(rt::chars(b"Debugger"));

pub static Metainfo_commandPrefix: rt::Const<[i8; 10]> = rt::Const::new(rt::chars(b"Debugger."));

pub static Metainfo_version: rt::Const<[i8; 4]> = rt::Const::new(rt::chars(b"1.3"));

pub static Location_deserializer_descriptor_fields: rt::Const<[DeserializerDescriptor_Field; 3]> = rt::Const::new([
    DeserializerDescriptor_Field {
        name: span_const_i8 { __data_: c"columnNumber".as_ptr(), __size_: 12 },
        is_optional: true,
        deserializer: Some(Location_deserializer_descriptor_Lambda_32::__invoke),
    },
    DeserializerDescriptor_Field {
        name: span_const_i8 { __data_: c"lineNumber".as_ptr(), __size_: 10 },
        is_optional: false,
        deserializer: Some(Location_deserializer_descriptor_Lambda_33::__invoke),
    },
    DeserializerDescriptor_Field {
        name: span_const_i8 { __data_: c"scriptId".as_ptr(), __size_: 8 },
        is_optional: false,
        deserializer: Some(Location_deserializer_descriptor_Lambda_34::__invoke),
    },
]);

impl Location {
    pub unsafe fn deserializer_descriptor() -> *const DeserializerDescriptor {
        if Location_deserializer_descriptor_s_desc_guard.begin() {
            DeserializerDescriptor::ctor(
                Location_deserializer_descriptor_s_desc.start(),
                Location_deserializer_descriptor_fields.p() as *const DeserializerDescriptor_Field,
                size_of::<[DeserializerDescriptor_Field; 3]>() / size_of::<DeserializerDescriptor_Field>(),
            );
            Location_deserializer_descriptor_s_desc_guard.end();
        }
        Location_deserializer_descriptor_s_desc.p()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Location_deserializer_descriptor_Lambda_32 {
    pub _empty: u8,
}

impl Location_deserializer_descriptor_Lambda_32 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraits_optional_i32::Deserialize(__state, &raw mut (*(__obj as *mut Location)).m_columnNumber)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Location_deserializer_descriptor_Lambda_33 {
    pub _empty: u8,
}

impl Location_deserializer_descriptor_Lambda_33 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraits_i32::Deserialize(__state, &raw mut (*(__obj as *mut Location)).m_lineNumber)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Location_deserializer_descriptor_Lambda_34 {
    pub _empty: u8,
}

impl Location_deserializer_descriptor_Lambda_34 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraits_String16::Deserialize(__state, &raw mut (*(__obj as *mut Location)).m_scriptId)
    }
}

pub static Location_deserializer_descriptor_s_desc: rt::Late<DeserializerDescriptor> = rt::Late::zeroed();

pub static Location_deserializer_descriptor_s_desc_guard: rt::StaticGuard = rt::StaticGuard::new();

impl Location {
    pub unsafe fn AppendSerialized(this: *const Self, bytes: *mut vector_u8) {
        let mut serializer = rt::room!(ContainerSerializer);
        ContainerSerializer::ctor(&raw mut serializer, bytes, EncodeIndefiniteLengthMapStart());
        ContainerSerializer::AddField_String16(
            &raw mut serializer,
            MakeSpan_9(c"scriptId".as_ptr() as *const [i8; 9]),
            &raw const (*this).m_scriptId,
        );
        ContainerSerializer::AddField_i32(
            &raw mut serializer,
            MakeSpan_11(c"lineNumber".as_ptr() as *const [i8; 11]),
            &raw const (*this).m_lineNumber,
        );
        ContainerSerializer::AddField_i32_optional_i32_ref(
            &raw mut serializer,
            MakeSpan_13(c"columnNumber".as_ptr() as *const [i8; 13]),
            &raw const (*this).m_columnNumber,
        );
        ContainerSerializer::EncodeStop(&raw mut serializer);
    }
}

pub static ScriptPosition_deserializer_descriptor_fields: rt::Const<[DeserializerDescriptor_Field; 2]> =
    rt::Const::new([
        DeserializerDescriptor_Field {
            name: span_const_i8 { __data_: c"columnNumber".as_ptr(), __size_: 12 },
            is_optional: false,
            deserializer: Some(ScriptPosition_deserializer_descriptor_Lambda_45::__invoke),
        },
        DeserializerDescriptor_Field {
            name: span_const_i8 { __data_: c"lineNumber".as_ptr(), __size_: 10 },
            is_optional: false,
            deserializer: Some(ScriptPosition_deserializer_descriptor_Lambda_46::__invoke),
        },
    ]);

impl ScriptPosition {
    pub unsafe fn deserializer_descriptor() -> *const DeserializerDescriptor {
        if ScriptPosition_deserializer_descriptor_s_desc_guard.begin() {
            DeserializerDescriptor::ctor(
                ScriptPosition_deserializer_descriptor_s_desc.start(),
                ScriptPosition_deserializer_descriptor_fields.p() as *const DeserializerDescriptor_Field,
                size_of::<[DeserializerDescriptor_Field; 2]>() / size_of::<DeserializerDescriptor_Field>(),
            );
            ScriptPosition_deserializer_descriptor_s_desc_guard.end();
        }
        ScriptPosition_deserializer_descriptor_s_desc.p()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScriptPosition_deserializer_descriptor_Lambda_45 {
    pub _empty: u8,
}

impl ScriptPosition_deserializer_descriptor_Lambda_45 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraits_i32::Deserialize(__state, &raw mut (*(__obj as *mut ScriptPosition)).m_columnNumber)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScriptPosition_deserializer_descriptor_Lambda_46 {
    pub _empty: u8,
}

impl ScriptPosition_deserializer_descriptor_Lambda_46 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraits_i32::Deserialize(__state, &raw mut (*(__obj as *mut ScriptPosition)).m_lineNumber)
    }
}

pub static ScriptPosition_deserializer_descriptor_s_desc: rt::Late<DeserializerDescriptor> = rt::Late::zeroed();

pub static ScriptPosition_deserializer_descriptor_s_desc_guard: rt::StaticGuard = rt::StaticGuard::new();

impl ScriptPosition {
    pub unsafe fn AppendSerialized(this: *const Self, bytes: *mut vector_u8) {
        let mut serializer = rt::room!(ContainerSerializer);
        ContainerSerializer::ctor(&raw mut serializer, bytes, EncodeIndefiniteLengthMapStart());
        ContainerSerializer::AddField_i32(
            &raw mut serializer,
            MakeSpan_11(c"lineNumber".as_ptr() as *const [i8; 11]),
            &raw const (*this).m_lineNumber,
        );
        ContainerSerializer::AddField_i32(
            &raw mut serializer,
            MakeSpan_13(c"columnNumber".as_ptr() as *const [i8; 13]),
            &raw const (*this).m_columnNumber,
        );
        ContainerSerializer::EncodeStop(&raw mut serializer);
    }
}

pub static LocationRange_deserializer_descriptor_fields: rt::Const<[DeserializerDescriptor_Field; 3]> =
    rt::Const::new([
        DeserializerDescriptor_Field {
            name: span_const_i8 { __data_: c"end".as_ptr(), __size_: 3 },
            is_optional: false,
            deserializer: Some(LocationRange_deserializer_descriptor_Lambda_56::__invoke),
        },
        DeserializerDescriptor_Field {
            name: span_const_i8 { __data_: c"scriptId".as_ptr(), __size_: 8 },
            is_optional: false,
            deserializer: Some(LocationRange_deserializer_descriptor_Lambda_57::__invoke),
        },
        DeserializerDescriptor_Field {
            name: span_const_i8 { __data_: c"start".as_ptr(), __size_: 5 },
            is_optional: false,
            deserializer: Some(LocationRange_deserializer_descriptor_Lambda_58::__invoke),
        },
    ]);

impl LocationRange {
    pub unsafe fn deserializer_descriptor() -> *const DeserializerDescriptor {
        if LocationRange_deserializer_descriptor_s_desc_guard.begin() {
            DeserializerDescriptor::ctor(
                LocationRange_deserializer_descriptor_s_desc.start(),
                LocationRange_deserializer_descriptor_fields.p() as *const DeserializerDescriptor_Field,
                size_of::<[DeserializerDescriptor_Field; 3]>() / size_of::<DeserializerDescriptor_Field>(),
            );
            LocationRange_deserializer_descriptor_s_desc_guard.end();
        }
        LocationRange_deserializer_descriptor_s_desc.p()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LocationRange_deserializer_descriptor_Lambda_56 {
    pub _empty: u8,
}

impl LocationRange_deserializer_descriptor_Lambda_56 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraits_unique_ptr_ScriptPosition::Deserialize(
            __state,
            &raw mut (*(__obj as *mut LocationRange)).m_end,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LocationRange_deserializer_descriptor_Lambda_57 {
    pub _empty: u8,
}

impl LocationRange_deserializer_descriptor_Lambda_57 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraits_String16::Deserialize(__state, &raw mut (*(__obj as *mut LocationRange)).m_scriptId)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LocationRange_deserializer_descriptor_Lambda_58 {
    pub _empty: u8,
}

impl LocationRange_deserializer_descriptor_Lambda_58 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraits_unique_ptr_ScriptPosition::Deserialize(
            __state,
            &raw mut (*(__obj as *mut LocationRange)).m_start,
        )
    }
}

pub static LocationRange_deserializer_descriptor_s_desc: rt::Late<DeserializerDescriptor> = rt::Late::zeroed();

pub static LocationRange_deserializer_descriptor_s_desc_guard: rt::StaticGuard = rt::StaticGuard::new();

impl LocationRange {
    pub unsafe fn AppendSerialized(this: *const Self, bytes: *mut vector_u8) {
        let mut serializer = rt::room!(ContainerSerializer);
        ContainerSerializer::ctor(&raw mut serializer, bytes, EncodeIndefiniteLengthMapStart());
        ContainerSerializer::AddField_String16(
            &raw mut serializer,
            MakeSpan_9(c"scriptId".as_ptr() as *const [i8; 9]),
            &raw const (*this).m_scriptId,
        );
        ContainerSerializer::AddField_ScriptPosition_unique_ptr_ScriptPosition_ref(
            &raw mut serializer,
            MakeSpan_6(c"start".as_ptr() as *const [i8; 6]),
            (*this).m_start,
        );
        ContainerSerializer::AddField_ScriptPosition_unique_ptr_ScriptPosition_ref(
            &raw mut serializer,
            MakeSpan_4(c"end".as_ptr() as *const [i8; 4]),
            (*this).m_end,
        );
        ContainerSerializer::EncodeStop(&raw mut serializer);
    }
}

pub static CallFrame_deserializer_descriptor_fields: rt::Const<[DeserializerDescriptor_Field; 9]> = rt::Const::new([
    DeserializerDescriptor_Field {
        name: span_const_i8 { __data_: c"callFrameId".as_ptr(), __size_: 11 },
        is_optional: false,
        deserializer: Some(CallFrame_deserializer_descriptor_Lambda_69::__invoke),
    },
    DeserializerDescriptor_Field {
        name: span_const_i8 { __data_: c"canBeRestarted".as_ptr(), __size_: 14 },
        is_optional: true,
        deserializer: Some(CallFrame_deserializer_descriptor_Lambda_70::__invoke),
    },
    DeserializerDescriptor_Field {
        name: span_const_i8 { __data_: c"functionLocation".as_ptr(), __size_: 16 },
        is_optional: true,
        deserializer: Some(CallFrame_deserializer_descriptor_Lambda_71::__invoke),
    },
    DeserializerDescriptor_Field {
        name: span_const_i8 { __data_: c"functionName".as_ptr(), __size_: 12 },
        is_optional: false,
        deserializer: Some(CallFrame_deserializer_descriptor_Lambda_72::__invoke),
    },
    DeserializerDescriptor_Field {
        name: span_const_i8 { __data_: c"location".as_ptr(), __size_: 8 },
        is_optional: false,
        deserializer: Some(CallFrame_deserializer_descriptor_Lambda_73::__invoke),
    },
    DeserializerDescriptor_Field {
        name: span_const_i8 { __data_: c"returnValue".as_ptr(), __size_: 11 },
        is_optional: true,
        deserializer: Some(CallFrame_deserializer_descriptor_Lambda_74::__invoke),
    },
    DeserializerDescriptor_Field {
        name: span_const_i8 { __data_: c"scopeChain".as_ptr(), __size_: 10 },
        is_optional: false,
        deserializer: Some(CallFrame_deserializer_descriptor_Lambda_75::__invoke),
    },
    DeserializerDescriptor_Field {
        name: span_const_i8 { __data_: c"this".as_ptr(), __size_: 4 },
        is_optional: false,
        deserializer: Some(CallFrame_deserializer_descriptor_Lambda_76::__invoke),
    },
    DeserializerDescriptor_Field {
        name: span_const_i8 { __data_: c"url".as_ptr(), __size_: 3 },
        is_optional: false,
        deserializer: Some(CallFrame_deserializer_descriptor_Lambda_77::__invoke),
    },
]);

impl CallFrame {
    pub unsafe fn deserializer_descriptor() -> *const DeserializerDescriptor {
        if CallFrame_deserializer_descriptor_s_desc_guard.begin() {
            DeserializerDescriptor::ctor(
                CallFrame_deserializer_descriptor_s_desc.start(),
                CallFrame_deserializer_descriptor_fields.p() as *const DeserializerDescriptor_Field,
                size_of::<[DeserializerDescriptor_Field; 9]>() / size_of::<DeserializerDescriptor_Field>(),
            );
            CallFrame_deserializer_descriptor_s_desc_guard.end();
        }
        CallFrame_deserializer_descriptor_s_desc.p()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallFrame_deserializer_descriptor_Lambda_69 {
    pub _empty: u8,
}

impl CallFrame_deserializer_descriptor_Lambda_69 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraits_String16::Deserialize(__state, &raw mut (*(__obj as *mut CallFrame)).m_callFrameId)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallFrame_deserializer_descriptor_Lambda_70 {
    pub _empty: u8,
}

impl CallFrame_deserializer_descriptor_Lambda_70 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraits_optional_bool::Deserialize(__state, &raw mut (*(__obj as *mut CallFrame)).m_canBeRestarted)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallFrame_deserializer_descriptor_Lambda_71 {
    pub _empty: u8,
}

impl CallFrame_deserializer_descriptor_Lambda_71 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraits_unique_ptr_Location::Deserialize(
            __state,
            &raw mut (*(__obj as *mut CallFrame)).m_functionLocation,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallFrame_deserializer_descriptor_Lambda_72 {
    pub _empty: u8,
}

impl CallFrame_deserializer_descriptor_Lambda_72 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraits_String16::Deserialize(__state, &raw mut (*(__obj as *mut CallFrame)).m_functionName)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallFrame_deserializer_descriptor_Lambda_73 {
    pub _empty: u8,
}

impl CallFrame_deserializer_descriptor_Lambda_73 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraits_unique_ptr_Location::Deserialize(__state, &raw mut (*(__obj as *mut CallFrame)).m_location)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallFrame_deserializer_descriptor_Lambda_74 {
    pub _empty: u8,
}

impl CallFrame_deserializer_descriptor_Lambda_74 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraits_unique_ptr_RemoteObject::Deserialize(
            __state,
            &raw mut (*(__obj as *mut CallFrame)).m_returnValue,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallFrame_deserializer_descriptor_Lambda_75 {
    pub _empty: u8,
}

impl CallFrame_deserializer_descriptor_Lambda_75 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraits_97b7::Deserialize(__state, &raw mut (*(__obj as *mut CallFrame)).m_scopeChain)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallFrame_deserializer_descriptor_Lambda_76 {
    pub _empty: u8,
}

impl CallFrame_deserializer_descriptor_Lambda_76 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraits_unique_ptr_RemoteObject::Deserialize(__state, &raw mut (*(__obj as *mut CallFrame)).m_this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallFrame_deserializer_descriptor_Lambda_77 {
    pub _empty: u8,
}

impl CallFrame_deserializer_descriptor_Lambda_77 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraits_String16::Deserialize(__state, &raw mut (*(__obj as *mut CallFrame)).m_url)
    }
}

pub static CallFrame_deserializer_descriptor_s_desc: rt::Late<DeserializerDescriptor> = rt::Late::zeroed();

pub static CallFrame_deserializer_descriptor_s_desc_guard: rt::StaticGuard = rt::StaticGuard::new();

impl CallFrame {
    pub unsafe fn AppendSerialized(this: *const Self, bytes: *mut vector_u8) {
        let mut serializer = rt::room!(ContainerSerializer);
        ContainerSerializer::ctor(&raw mut serializer, bytes, EncodeIndefiniteLengthMapStart());
        ContainerSerializer::AddField_String16(
            &raw mut serializer,
            MakeSpan_12(c"callFrameId".as_ptr() as *const [i8; 12]),
            &raw const (*this).m_callFrameId,
        );
        ContainerSerializer::AddField_String16(
            &raw mut serializer,
            MakeSpan_13(c"functionName".as_ptr() as *const [i8; 13]),
            &raw const (*this).m_functionName,
        );
        ContainerSerializer::AddField_Location_unique_ptr_Location_ref(
            &raw mut serializer,
            MakeSpan_17(c"functionLocation".as_ptr() as *const [i8; 17]),
            (*this).m_functionLocation,
        );
        ContainerSerializer::AddField_Location_unique_ptr_Location_ref(
            &raw mut serializer,
            MakeSpan_9(c"location".as_ptr() as *const [i8; 9]),
            (*this).m_location,
        );
        ContainerSerializer::AddField_String16(
            &raw mut serializer,
            MakeSpan_4(c"url".as_ptr() as *const [i8; 4]),
            &raw const (*this).m_url,
        );
        ContainerSerializer::AddField_vector_unique_ptr_Scope_unique_ptr_vector_unique_ptr_Scope_ref(
            &raw mut serializer,
            MakeSpan_11(c"scopeChain".as_ptr() as *const [i8; 11]),
            (*this).m_scopeChain,
        );
        ContainerSerializer::AddField_RemoteObject_unique_ptr_RemoteObject_ref(
            &raw mut serializer,
            MakeSpan_5(c"this".as_ptr() as *const [i8; 5]),
            (*this).m_this,
        );
        ContainerSerializer::AddField_RemoteObject_unique_ptr_RemoteObject_ref(
            &raw mut serializer,
            MakeSpan_12(c"returnValue".as_ptr() as *const [i8; 12]),
            (*this).m_returnValue,
        );
        ContainerSerializer::AddField_bool_optional_bool_ref(
            &raw mut serializer,
            MakeSpan_15(c"canBeRestarted".as_ptr() as *const [i8; 15]),
            &raw const (*this).m_canBeRestarted,
        );
        ContainerSerializer::EncodeStop(&raw mut serializer);
    }
}

pub static Scope_TypeEnum_Global: rt::Global<*const i8> = rt::Global::new(c"global".as_ptr());

pub static Scope_TypeEnum_Local: rt::Global<*const i8> = rt::Global::new(c"local".as_ptr());

pub static Scope_TypeEnum_With: rt::Global<*const i8> = rt::Global::new(c"with".as_ptr());

pub static Scope_TypeEnum_Closure: rt::Global<*const i8> = rt::Global::new(c"closure".as_ptr());

pub static Scope_TypeEnum_Catch: rt::Global<*const i8> = rt::Global::new(c"catch".as_ptr());

pub static Scope_TypeEnum_Block: rt::Global<*const i8> = rt::Global::new(c"block".as_ptr());

pub static Scope_TypeEnum_Script: rt::Global<*const i8> = rt::Global::new(c"script".as_ptr());

pub static Scope_TypeEnum_Eval: rt::Global<*const i8> = rt::Global::new(c"eval".as_ptr());

pub static Scope_TypeEnum_Module: rt::Global<*const i8> = rt::Global::new(c"module".as_ptr());

pub static Scope_TypeEnum_WasmExpressionStack: rt::Global<*const i8> =
    rt::Global::new(c"wasm-expression-stack".as_ptr());

pub static Scope_EmptyReasonEnum_NoVariables: rt::Global<*const i8> = rt::Global::new(c"no-variables".as_ptr());

pub static Scope_EmptyReasonEnum_AllUnavailable: rt::Global<*const i8> = rt::Global::new(c"all-unavailable".as_ptr());

pub static Scope_deserializer_descriptor_fields: rt::Const<[DeserializerDescriptor_Field; 6]> = rt::Const::new([
    DeserializerDescriptor_Field {
        name: span_const_i8 { __data_: c"emptyReason".as_ptr(), __size_: 11 },
        is_optional: true,
        deserializer: Some(Scope_deserializer_descriptor_Lambda_108::__invoke),
    },
    DeserializerDescriptor_Field {
        name: span_const_i8 { __data_: c"endLocation".as_ptr(), __size_: 11 },
        is_optional: true,
        deserializer: Some(Scope_deserializer_descriptor_Lambda_109::__invoke),
    },
    DeserializerDescriptor_Field {
        name: span_const_i8 { __data_: c"name".as_ptr(), __size_: 4 },
        is_optional: true,
        deserializer: Some(Scope_deserializer_descriptor_Lambda_110::__invoke),
    },
    DeserializerDescriptor_Field {
        name: span_const_i8 { __data_: c"object".as_ptr(), __size_: 6 },
        is_optional: false,
        deserializer: Some(Scope_deserializer_descriptor_Lambda_111::__invoke),
    },
    DeserializerDescriptor_Field {
        name: span_const_i8 { __data_: c"startLocation".as_ptr(), __size_: 13 },
        is_optional: true,
        deserializer: Some(Scope_deserializer_descriptor_Lambda_112::__invoke),
    },
    DeserializerDescriptor_Field {
        name: span_const_i8 { __data_: c"type".as_ptr(), __size_: 4 },
        is_optional: false,
        deserializer: Some(Scope_deserializer_descriptor_Lambda_113::__invoke),
    },
]);

impl Scope {
    pub unsafe fn deserializer_descriptor() -> *const DeserializerDescriptor {
        if Scope_deserializer_descriptor_s_desc_guard.begin() {
            DeserializerDescriptor::ctor(
                Scope_deserializer_descriptor_s_desc.start(),
                Scope_deserializer_descriptor_fields.p() as *const DeserializerDescriptor_Field,
                size_of::<[DeserializerDescriptor_Field; 6]>() / size_of::<DeserializerDescriptor_Field>(),
            );
            Scope_deserializer_descriptor_s_desc_guard.end();
        }
        Scope_deserializer_descriptor_s_desc.p()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Scope_deserializer_descriptor_Lambda_108 {
    pub _empty: u8,
}

impl Scope_deserializer_descriptor_Lambda_108 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraits_optional_String16::Deserialize(__state, &raw mut (*(__obj as *mut Scope)).m_emptyReason)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Scope_deserializer_descriptor_Lambda_109 {
    pub _empty: u8,
}

impl Scope_deserializer_descriptor_Lambda_109 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraits_unique_ptr_Location::Deserialize(__state, &raw mut (*(__obj as *mut Scope)).m_endLocation)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Scope_deserializer_descriptor_Lambda_110 {
    pub _empty: u8,
}

impl Scope_deserializer_descriptor_Lambda_110 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraits_optional_String16::Deserialize(__state, &raw mut (*(__obj as *mut Scope)).m_name)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Scope_deserializer_descriptor_Lambda_111 {
    pub _empty: u8,
}

impl Scope_deserializer_descriptor_Lambda_111 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraits_unique_ptr_RemoteObject::Deserialize(__state, &raw mut (*(__obj as *mut Scope)).m_object)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Scope_deserializer_descriptor_Lambda_112 {
    pub _empty: u8,
}

impl Scope_deserializer_descriptor_Lambda_112 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraits_unique_ptr_Location::Deserialize(__state, &raw mut (*(__obj as *mut Scope)).m_startLocation)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Scope_deserializer_descriptor_Lambda_113 {
    pub _empty: u8,
}

impl Scope_deserializer_descriptor_Lambda_113 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraits_String16::Deserialize(__state, &raw mut (*(__obj as *mut Scope)).m_type)
    }
}

pub static Scope_deserializer_descriptor_s_desc: rt::Late<DeserializerDescriptor> = rt::Late::zeroed();

pub static Scope_deserializer_descriptor_s_desc_guard: rt::StaticGuard = rt::StaticGuard::new();

impl Scope {
    pub unsafe fn AppendSerialized(this: *const Self, bytes: *mut vector_u8) {
        let mut serializer = rt::room!(ContainerSerializer);
        ContainerSerializer::ctor(&raw mut serializer, bytes, EncodeIndefiniteLengthMapStart());
        ContainerSerializer::AddField_String16(
            &raw mut serializer,
            MakeSpan_5(c"type".as_ptr() as *const [i8; 5]),
            &raw const (*this).m_type,
        );
        ContainerSerializer::AddField_RemoteObject_unique_ptr_RemoteObject_ref(
            &raw mut serializer,
            MakeSpan_7(c"object".as_ptr() as *const [i8; 7]),
            (*this).m_object,
        );
        ContainerSerializer::AddField_String16_optional_String16_ref(
            &raw mut serializer,
            MakeSpan_5(c"name".as_ptr() as *const [i8; 5]),
            &raw const (*this).m_name,
        );
        ContainerSerializer::AddField_Location_unique_ptr_Location_ref(
            &raw mut serializer,
            MakeSpan_14(c"startLocation".as_ptr() as *const [i8; 14]),
            (*this).m_startLocation,
        );
        ContainerSerializer::AddField_Location_unique_ptr_Location_ref(
            &raw mut serializer,
            MakeSpan_12(c"endLocation".as_ptr() as *const [i8; 12]),
            (*this).m_endLocation,
        );
        ContainerSerializer::AddField_String16_optional_String16_ref(
            &raw mut serializer,
            MakeSpan_12(c"emptyReason".as_ptr() as *const [i8; 12]),
            &raw const (*this).m_emptyReason,
        );
        ContainerSerializer::EncodeStop(&raw mut serializer);
    }
}

pub static SearchMatch_deserializer_descriptor_fields: rt::Const<[DeserializerDescriptor_Field; 2]> = rt::Const::new([
    DeserializerDescriptor_Field {
        name: span_const_i8 { __data_: c"lineContent".as_ptr(), __size_: 11 },
        is_optional: false,
        deserializer: Some(SearchMatch_deserializer_descriptor_Lambda_127::__invoke),
    },
    DeserializerDescriptor_Field {
        name: span_const_i8 { __data_: c"lineNumber".as_ptr(), __size_: 10 },
        is_optional: false,
        deserializer: Some(SearchMatch_deserializer_descriptor_Lambda_128::__invoke),
    },
]);

impl SearchMatch {
    pub unsafe fn deserializer_descriptor() -> *const DeserializerDescriptor {
        if SearchMatch_deserializer_descriptor_s_desc_guard.begin() {
            DeserializerDescriptor::ctor(
                SearchMatch_deserializer_descriptor_s_desc.start(),
                SearchMatch_deserializer_descriptor_fields.p() as *const DeserializerDescriptor_Field,
                size_of::<[DeserializerDescriptor_Field; 2]>() / size_of::<DeserializerDescriptor_Field>(),
            );
            SearchMatch_deserializer_descriptor_s_desc_guard.end();
        }
        SearchMatch_deserializer_descriptor_s_desc.p()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SearchMatch_deserializer_descriptor_Lambda_127 {
    pub _empty: u8,
}

impl SearchMatch_deserializer_descriptor_Lambda_127 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraits_String16::Deserialize(__state, &raw mut (*(__obj as *mut SearchMatch)).m_lineContent)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SearchMatch_deserializer_descriptor_Lambda_128 {
    pub _empty: u8,
}

impl SearchMatch_deserializer_descriptor_Lambda_128 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraits_f64::Deserialize(__state, &raw mut (*(__obj as *mut SearchMatch)).m_lineNumber)
    }
}

pub static SearchMatch_deserializer_descriptor_s_desc: rt::Late<DeserializerDescriptor> = rt::Late::zeroed();

pub static SearchMatch_deserializer_descriptor_s_desc_guard: rt::StaticGuard = rt::StaticGuard::new();

impl SearchMatch {
    pub unsafe fn AppendSerialized(this: *const Self, bytes: *mut vector_u8) {
        let mut serializer = rt::room!(ContainerSerializer);
        ContainerSerializer::ctor(&raw mut serializer, bytes, EncodeIndefiniteLengthMapStart());
        ContainerSerializer::AddField_f64(
            &raw mut serializer,
            MakeSpan_11(c"lineNumber".as_ptr() as *const [i8; 11]),
            &raw const (*this).m_lineNumber,
        );
        ContainerSerializer::AddField_String16(
            &raw mut serializer,
            MakeSpan_12(c"lineContent".as_ptr() as *const [i8; 12]),
            &raw const (*this).m_lineContent,
        );
        ContainerSerializer::EncodeStop(&raw mut serializer);
    }
}

impl crate::gen_::include::inspector::Debugger::SearchMatch {
    // static
    pub unsafe fn fromBinary(data: *const u8, length: usize) -> __Cr_unique_ptr_SearchMatch_25ae3 {
        __Cr_unique_ptr_SearchMatch_25ae3::new_SearchMatch_5850(
            &mut rt::scoped(DeserializableProtocolObject_SearchMatch::FromBinary(data, length)).0,
        )
    }
}

pub static BreakLocation_TypeEnum_DebuggerStatement: rt::Global<*const i8> =
    rt::Global::new(c"debuggerStatement".as_ptr());

pub static BreakLocation_TypeEnum_Call: rt::Global<*const i8> = rt::Global::new(c"call".as_ptr());

pub static BreakLocation_TypeEnum_Return: rt::Global<*const i8> = rt::Global::new(c"return".as_ptr());

pub static BreakLocation_deserializer_descriptor_fields: rt::Const<[DeserializerDescriptor_Field; 4]> =
    rt::Const::new([
        DeserializerDescriptor_Field {
            name: span_const_i8 { __data_: c"columnNumber".as_ptr(), __size_: 12 },
            is_optional: true,
            deserializer: Some(BreakLocation_deserializer_descriptor_Lambda_147::__invoke),
        },
        DeserializerDescriptor_Field {
            name: span_const_i8 { __data_: c"lineNumber".as_ptr(), __size_: 10 },
            is_optional: false,
            deserializer: Some(BreakLocation_deserializer_descriptor_Lambda_148::__invoke),
        },
        DeserializerDescriptor_Field {
            name: span_const_i8 { __data_: c"scriptId".as_ptr(), __size_: 8 },
            is_optional: false,
            deserializer: Some(BreakLocation_deserializer_descriptor_Lambda_149::__invoke),
        },
        DeserializerDescriptor_Field {
            name: span_const_i8 { __data_: c"type".as_ptr(), __size_: 4 },
            is_optional: true,
            deserializer: Some(BreakLocation_deserializer_descriptor_Lambda_150::__invoke),
        },
    ]);

impl BreakLocation {
    pub unsafe fn deserializer_descriptor() -> *const DeserializerDescriptor {
        if BreakLocation_deserializer_descriptor_s_desc_guard.begin() {
            DeserializerDescriptor::ctor(
                BreakLocation_deserializer_descriptor_s_desc.start(),
                BreakLocation_deserializer_descriptor_fields.p() as *const DeserializerDescriptor_Field,
                size_of::<[DeserializerDescriptor_Field; 4]>() / size_of::<DeserializerDescriptor_Field>(),
            );
            BreakLocation_deserializer_descriptor_s_desc_guard.end();
        }
        BreakLocation_deserializer_descriptor_s_desc.p()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BreakLocation_deserializer_descriptor_Lambda_147 {
    pub _empty: u8,
}

impl BreakLocation_deserializer_descriptor_Lambda_147 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraits_optional_i32::Deserialize(__state, &raw mut (*(__obj as *mut BreakLocation)).m_columnNumber)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BreakLocation_deserializer_descriptor_Lambda_148 {
    pub _empty: u8,
}

impl BreakLocation_deserializer_descriptor_Lambda_148 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraits_i32::Deserialize(__state, &raw mut (*(__obj as *mut BreakLocation)).m_lineNumber)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BreakLocation_deserializer_descriptor_Lambda_149 {
    pub _empty: u8,
}

impl BreakLocation_deserializer_descriptor_Lambda_149 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraits_String16::Deserialize(__state, &raw mut (*(__obj as *mut BreakLocation)).m_scriptId)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BreakLocation_deserializer_descriptor_Lambda_150 {
    pub _empty: u8,
}

impl BreakLocation_deserializer_descriptor_Lambda_150 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraits_optional_String16::Deserialize(__state, &raw mut (*(__obj as *mut BreakLocation)).m_type)
    }
}

pub static BreakLocation_deserializer_descriptor_s_desc: rt::Late<DeserializerDescriptor> = rt::Late::zeroed();

pub static BreakLocation_deserializer_descriptor_s_desc_guard: rt::StaticGuard = rt::StaticGuard::new();

impl BreakLocation {
    pub unsafe fn AppendSerialized(this: *const Self, bytes: *mut vector_u8) {
        let mut serializer = rt::room!(ContainerSerializer);
        ContainerSerializer::ctor(&raw mut serializer, bytes, EncodeIndefiniteLengthMapStart());
        ContainerSerializer::AddField_String16(
            &raw mut serializer,
            MakeSpan_9(c"scriptId".as_ptr() as *const [i8; 9]),
            &raw const (*this).m_scriptId,
        );
        ContainerSerializer::AddField_i32(
            &raw mut serializer,
            MakeSpan_11(c"lineNumber".as_ptr() as *const [i8; 11]),
            &raw const (*this).m_lineNumber,
        );
        ContainerSerializer::AddField_i32_optional_i32_ref(
            &raw mut serializer,
            MakeSpan_13(c"columnNumber".as_ptr() as *const [i8; 13]),
            &raw const (*this).m_columnNumber,
        );
        ContainerSerializer::AddField_String16_optional_String16_ref(
            &raw mut serializer,
            MakeSpan_5(c"type".as_ptr() as *const [i8; 5]),
            &raw const (*this).m_type,
        );
        ContainerSerializer::EncodeStop(&raw mut serializer);
    }
}

pub static WasmDisassemblyChunk_deserializer_descriptor_fields: rt::Const<[DeserializerDescriptor_Field; 2]> =
    rt::Const::new([
        DeserializerDescriptor_Field {
            name: span_const_i8 { __data_: c"bytecodeOffsets".as_ptr(), __size_: 15 },
            is_optional: false,
            deserializer: Some(WasmDisassemblyChunk_deserializer_descriptor_Lambda_162::__invoke),
        },
        DeserializerDescriptor_Field {
            name: span_const_i8 { __data_: c"lines".as_ptr(), __size_: 5 },
            is_optional: false,
            deserializer: Some(WasmDisassemblyChunk_deserializer_descriptor_Lambda_163::__invoke),
        },
    ]);

impl WasmDisassemblyChunk {
    pub unsafe fn deserializer_descriptor() -> *const DeserializerDescriptor {
        if WasmDisassemblyChunk_deserializer_descriptor_s_desc_guard.begin() {
            DeserializerDescriptor::ctor(
                WasmDisassemblyChunk_deserializer_descriptor_s_desc.start(),
                WasmDisassemblyChunk_deserializer_descriptor_fields.p() as *const DeserializerDescriptor_Field,
                size_of::<[DeserializerDescriptor_Field; 2]>() / size_of::<DeserializerDescriptor_Field>(),
            );
            WasmDisassemblyChunk_deserializer_descriptor_s_desc_guard.end();
        }
        WasmDisassemblyChunk_deserializer_descriptor_s_desc.p()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmDisassemblyChunk_deserializer_descriptor_Lambda_162 {
    pub _empty: u8,
}

impl WasmDisassemblyChunk_deserializer_descriptor_Lambda_162 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraits_unique_ptr_vector_i32::Deserialize(
            __state,
            &raw mut (*(__obj as *mut WasmDisassemblyChunk)).m_bytecodeOffsets,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmDisassemblyChunk_deserializer_descriptor_Lambda_163 {
    pub _empty: u8,
}

impl WasmDisassemblyChunk_deserializer_descriptor_Lambda_163 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraits_unique_ptr_vector_String16::Deserialize(
            __state,
            &raw mut (*(__obj as *mut WasmDisassemblyChunk)).m_lines,
        )
    }
}

pub static WasmDisassemblyChunk_deserializer_descriptor_s_desc: rt::Late<DeserializerDescriptor> = rt::Late::zeroed();

pub static WasmDisassemblyChunk_deserializer_descriptor_s_desc_guard: rt::StaticGuard = rt::StaticGuard::new();

impl WasmDisassemblyChunk {
    pub unsafe fn AppendSerialized(this: *const Self, bytes: *mut vector_u8) {
        let mut serializer = rt::room!(ContainerSerializer);
        ContainerSerializer::ctor(&raw mut serializer, bytes, EncodeIndefiniteLengthMapStart());
        ContainerSerializer::AddField_vector_String16_unique_ptr_vector_String16_ref(
            &raw mut serializer,
            MakeSpan_6(c"lines".as_ptr() as *const [i8; 6]),
            (*this).m_lines,
        );
        ContainerSerializer::AddField_vector_i32_unique_ptr_vector_i32_ref(
            &raw mut serializer,
            MakeSpan_16(c"bytecodeOffsets".as_ptr() as *const [i8; 16]),
            (*this).m_bytecodeOffsets,
        );
        ContainerSerializer::EncodeStop(&raw mut serializer);
    }
}

pub static JavaScript: rt::Const<[i8; 11]> = rt::Const::new(rt::chars(b"JavaScript"));

pub static WebAssembly: rt::Const<[i8; 12]> = rt::Const::new(rt::chars(b"WebAssembly"));

pub static DebugSymbols_TypeEnum_SourceMap: rt::Global<*const i8> = rt::Global::new(c"SourceMap".as_ptr());

pub static DebugSymbols_TypeEnum_EmbeddedDWARF: rt::Global<*const i8> = rt::Global::new(c"EmbeddedDWARF".as_ptr());

pub static DebugSymbols_TypeEnum_ExternalDWARF: rt::Global<*const i8> = rt::Global::new(c"ExternalDWARF".as_ptr());

pub static DebugSymbols_deserializer_descriptor_fields: rt::Const<[DeserializerDescriptor_Field; 2]> =
    rt::Const::new([
        DeserializerDescriptor_Field {
            name: span_const_i8 { __data_: c"externalURL".as_ptr(), __size_: 11 },
            is_optional: true,
            deserializer: Some(DebugSymbols_deserializer_descriptor_Lambda_183::__invoke),
        },
        DeserializerDescriptor_Field {
            name: span_const_i8 { __data_: c"type".as_ptr(), __size_: 4 },
            is_optional: false,
            deserializer: Some(DebugSymbols_deserializer_descriptor_Lambda_184::__invoke),
        },
    ]);

impl DebugSymbols {
    pub unsafe fn deserializer_descriptor() -> *const DeserializerDescriptor {
        if DebugSymbols_deserializer_descriptor_s_desc_guard.begin() {
            DeserializerDescriptor::ctor(
                DebugSymbols_deserializer_descriptor_s_desc.start(),
                DebugSymbols_deserializer_descriptor_fields.p() as *const DeserializerDescriptor_Field,
                size_of::<[DeserializerDescriptor_Field; 2]>() / size_of::<DeserializerDescriptor_Field>(),
            );
            DebugSymbols_deserializer_descriptor_s_desc_guard.end();
        }
        DebugSymbols_deserializer_descriptor_s_desc.p()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DebugSymbols_deserializer_descriptor_Lambda_183 {
    pub _empty: u8,
}

impl DebugSymbols_deserializer_descriptor_Lambda_183 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraits_optional_String16::Deserialize(
            __state,
            &raw mut (*(__obj as *mut DebugSymbols)).m_externalURL,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DebugSymbols_deserializer_descriptor_Lambda_184 {
    pub _empty: u8,
}

impl DebugSymbols_deserializer_descriptor_Lambda_184 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraits_String16::Deserialize(__state, &raw mut (*(__obj as *mut DebugSymbols)).m_type)
    }
}

pub static DebugSymbols_deserializer_descriptor_s_desc: rt::Late<DeserializerDescriptor> = rt::Late::zeroed();

pub static DebugSymbols_deserializer_descriptor_s_desc_guard: rt::StaticGuard = rt::StaticGuard::new();

impl DebugSymbols {
    pub unsafe fn AppendSerialized(this: *const Self, bytes: *mut vector_u8) {
        let mut serializer = rt::room!(ContainerSerializer);
        ContainerSerializer::ctor(&raw mut serializer, bytes, EncodeIndefiniteLengthMapStart());
        ContainerSerializer::AddField_String16(
            &raw mut serializer,
            MakeSpan_5(c"type".as_ptr() as *const [i8; 5]),
            &raw const (*this).m_type,
        );
        ContainerSerializer::AddField_String16_optional_String16_ref(
            &raw mut serializer,
            MakeSpan_12(c"externalURL".as_ptr() as *const [i8; 12]),
            &raw const (*this).m_externalURL,
        );
        ContainerSerializer::EncodeStop(&raw mut serializer);
    }
}

pub static ResolvedBreakpoint_deserializer_descriptor_fields: rt::Const<[DeserializerDescriptor_Field; 2]> =
    rt::Const::new([
        DeserializerDescriptor_Field {
            name: span_const_i8 { __data_: c"breakpointId".as_ptr(), __size_: 12 },
            is_optional: false,
            deserializer: Some(ResolvedBreakpoint_deserializer_descriptor_Lambda_194::__invoke),
        },
        DeserializerDescriptor_Field {
            name: span_const_i8 { __data_: c"location".as_ptr(), __size_: 8 },
            is_optional: false,
            deserializer: Some(ResolvedBreakpoint_deserializer_descriptor_Lambda_195::__invoke),
        },
    ]);

impl ResolvedBreakpoint {
    pub unsafe fn deserializer_descriptor() -> *const DeserializerDescriptor {
        if ResolvedBreakpoint_deserializer_descriptor_s_desc_guard.begin() {
            DeserializerDescriptor::ctor(
                ResolvedBreakpoint_deserializer_descriptor_s_desc.start(),
                ResolvedBreakpoint_deserializer_descriptor_fields.p() as *const DeserializerDescriptor_Field,
                size_of::<[DeserializerDescriptor_Field; 2]>() / size_of::<DeserializerDescriptor_Field>(),
            );
            ResolvedBreakpoint_deserializer_descriptor_s_desc_guard.end();
        }
        ResolvedBreakpoint_deserializer_descriptor_s_desc.p()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ResolvedBreakpoint_deserializer_descriptor_Lambda_194 {
    pub _empty: u8,
}

impl ResolvedBreakpoint_deserializer_descriptor_Lambda_194 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraits_String16::Deserialize(__state, &raw mut (*(__obj as *mut ResolvedBreakpoint)).m_breakpointId)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ResolvedBreakpoint_deserializer_descriptor_Lambda_195 {
    pub _empty: u8,
}

impl ResolvedBreakpoint_deserializer_descriptor_Lambda_195 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraits_unique_ptr_Location::Deserialize(
            __state,
            &raw mut (*(__obj as *mut ResolvedBreakpoint)).m_location,
        )
    }
}

pub static ResolvedBreakpoint_deserializer_descriptor_s_desc: rt::Late<DeserializerDescriptor> = rt::Late::zeroed();

pub static ResolvedBreakpoint_deserializer_descriptor_s_desc_guard: rt::StaticGuard = rt::StaticGuard::new();

impl ResolvedBreakpoint {
    pub unsafe fn AppendSerialized(this: *const Self, bytes: *mut vector_u8) {
        let mut serializer = rt::room!(ContainerSerializer);
        ContainerSerializer::ctor(&raw mut serializer, bytes, EncodeIndefiniteLengthMapStart());
        ContainerSerializer::AddField_String16(
            &raw mut serializer,
            MakeSpan_13(c"breakpointId".as_ptr() as *const [i8; 13]),
            &raw const (*this).m_breakpointId,
        );
        ContainerSerializer::AddField_Location_unique_ptr_Location_ref(
            &raw mut serializer,
            MakeSpan_9(c"location".as_ptr() as *const [i8; 9]),
            (*this).m_location,
        );
        ContainerSerializer::EncodeStop(&raw mut serializer);
    }
}

pub static Any: rt::Global<*const i8> = rt::Global::new(c"any".as_ptr());

pub static Current: rt::Global<*const i8> = rt::Global::new(c"current".as_ptr());

pub static StepInto: rt::Global<*const i8> = rt::Global::new(c"StepInto".as_ptr());

pub static BeforeScriptExecution: rt::Global<*const i8> = rt::Global::new(c"beforeScriptExecution".as_ptr());

pub static BeforeScriptWithSourceMapExecution: rt::Global<*const i8> =
    rt::Global::new(c"beforeScriptWithSourceMapExecution".as_ptr());

pub static None_: rt::Global<*const i8> = rt::Global::new(c"none".as_ptr());

pub static Caught: rt::Global<*const i8> = rt::Global::new(c"caught".as_ptr());

pub static Uncaught: rt::Global<*const i8> = rt::Global::new(c"uncaught".as_ptr());

pub static All: rt::Global<*const i8> = rt::Global::new(c"all".as_ptr());

pub static Ok_: rt::Global<*const i8> = rt::Global::new(c"Ok".as_ptr());

pub static CompileError: rt::Global<*const i8> = rt::Global::new(c"CompileError".as_ptr());

pub static BlockedByActiveGenerator: rt::Global<*const i8> = rt::Global::new(c"BlockedByActiveGenerator".as_ptr());

pub static BlockedByActiveFunction: rt::Global<*const i8> = rt::Global::new(c"BlockedByActiveFunction".as_ptr());

pub static BlockedByTopLevelEsModuleChange: rt::Global<*const i8> =
    rt::Global::new(c"BlockedByTopLevelEsModuleChange".as_ptr());

pub static ReasonEnum_Ambiguous_6c9b2: rt::Global<*const i8> = rt::Global::new(c"ambiguous".as_ptr());

pub static ReasonEnum_Assert_f2262: rt::Global<*const i8> = rt::Global::new(c"assert".as_ptr());

pub static ReasonEnum_CSPViolation_2b320: rt::Global<*const i8> = rt::Global::new(c"CSPViolation".as_ptr());

pub static ReasonEnum_DebugCommand_0ae99: rt::Global<*const i8> = rt::Global::new(c"debugCommand".as_ptr());

pub static ReasonEnum_DOM_770cb: rt::Global<*const i8> = rt::Global::new(c"DOM".as_ptr());

pub static ReasonEnum_EventListener_b4382: rt::Global<*const i8> = rt::Global::new(c"EventListener".as_ptr());

pub static ReasonEnum_Exception_b69c9: rt::Global<*const i8> = rt::Global::new(c"exception".as_ptr());

pub static ReasonEnum_Instrumentation_766cc: rt::Global<*const i8> = rt::Global::new(c"instrumentation".as_ptr());

pub static ReasonEnum_OOM_249d2: rt::Global<*const i8> = rt::Global::new(c"OOM".as_ptr());

pub static ReasonEnum_Other_deda9: rt::Global<*const i8> = rt::Global::new(c"other".as_ptr());

pub static ReasonEnum_PromiseRejection_eb5fc: rt::Global<*const i8> = rt::Global::new(c"promiseRejection".as_ptr());

pub static ReasonEnum_XHR_93406: rt::Global<*const i8> = rt::Global::new(c"XHR".as_ptr());

pub static ReasonEnum_Step_011a1: rt::Global<*const i8> = rt::Global::new(c"step".as_ptr());

pub static ReasonEnum_Ambiguous_527ab: rt::Global<*const i8> = rt::Global::new(c"ambiguous".as_ptr());

pub static ReasonEnum_Assert_8b635: rt::Global<*const i8> = rt::Global::new(c"assert".as_ptr());

pub static ReasonEnum_CSPViolation_8471f: rt::Global<*const i8> = rt::Global::new(c"CSPViolation".as_ptr());

pub static ReasonEnum_DebugCommand_1f891: rt::Global<*const i8> = rt::Global::new(c"debugCommand".as_ptr());

pub static ReasonEnum_DOM_2c38f: rt::Global<*const i8> = rt::Global::new(c"DOM".as_ptr());

pub static ReasonEnum_EventListener_b9629: rt::Global<*const i8> = rt::Global::new(c"EventListener".as_ptr());

pub static ReasonEnum_Exception_05dc8: rt::Global<*const i8> = rt::Global::new(c"exception".as_ptr());

pub static ReasonEnum_Instrumentation_e8ac5: rt::Global<*const i8> = rt::Global::new(c"instrumentation".as_ptr());

pub static ReasonEnum_OOM_1e1dc: rt::Global<*const i8> = rt::Global::new(c"OOM".as_ptr());

pub static ReasonEnum_Other_c5155: rt::Global<*const i8> = rt::Global::new(c"other".as_ptr());

pub static ReasonEnum_PromiseRejection_c567a: rt::Global<*const i8> = rt::Global::new(c"promiseRejection".as_ptr());

pub static ReasonEnum_XHR_ef160: rt::Global<*const i8> = rt::Global::new(c"XHR".as_ptr());

pub static ReasonEnum_Step_34000: rt::Global<*const i8> = rt::Global::new(c"step".as_ptr());

impl Frontend {
    pub unsafe fn breakpointResolved(
        this: *mut Self,
        breakpointId: *const String16,
        mut location: unique_ptr_Location,
    ) {
        let _location = rt::guard(&raw mut location);
        if (*this).frontend_channel_.is_null() {
            return;
        }
        let mut serializer = rt::room!(ObjectSerializer);
        ObjectSerializer::ctor(&raw mut serializer);
        let _serializer = rt::guard(&raw mut serializer);
        ObjectSerializer::AddField_String16(
            &raw mut serializer,
            MakeSpan_13(c"breakpointId".as_ptr() as *const [i8; 13]),
            breakpointId,
        );
        ObjectSerializer::AddField_unique_ptr_Location(
            &raw mut serializer,
            MakeSpan_9(c"location".as_ptr() as *const [i8; 9]),
            location,
        );
        ((**((*this).frontend_channel_ as *const *const FrontendChannel_vtable)).SendProtocolNotification)(
            (*this).frontend_channel_,
            rt::same_bytes(CreateNotification(
                c"Debugger.breakpointResolved".as_ptr(),
                ObjectSerializer::Finish(&raw mut serializer),
            )),
        );
    }

    pub unsafe fn paused(
        this: *mut Self,
        mut callFrames: __Cr_unique_ptr_vector_unique_ptr_CallFrame_9e100,
        reason: *const String16,
        mut data: unique_ptr_DictionaryValue,
        mut hitBreakpoints: unique_ptr_vector_String16,
        mut asyncStackTrace: __Cr_unique_ptr_StackTrace_d8333,
        mut asyncStackTraceId: __Cr_unique_ptr_StackTraceId_8b5b0,
        mut asyncCallStackTraceId: __Cr_unique_ptr_StackTraceId_8b5b0,
    ) {
        let _callFrames = rt::guard(&raw mut callFrames);
        let _data = rt::guard(&raw mut data);
        let _hitBreakpoints = rt::guard(&raw mut hitBreakpoints);
        let _asyncStackTrace = rt::guard(&raw mut asyncStackTrace);
        let _asyncStackTraceId = rt::guard(&raw mut asyncStackTraceId);
        let _asyncCallStackTraceId = rt::guard(&raw mut asyncCallStackTraceId);
        if (*this).frontend_channel_.is_null() {
            return;
        }
        let mut serializer = rt::room!(ObjectSerializer);
        ObjectSerializer::ctor(&raw mut serializer);
        let _serializer = rt::guard(&raw mut serializer);
        ObjectSerializer::AddField_c5ef(
            &raw mut serializer,
            MakeSpan_11(c"callFrames".as_ptr() as *const [i8; 11]),
            callFrames,
        );
        ObjectSerializer::AddField_String16(
            &raw mut serializer,
            MakeSpan_7(c"reason".as_ptr() as *const [i8; 7]),
            reason,
        );
        ObjectSerializer::AddField_unique_ptr_DictionaryValue(
            &raw mut serializer,
            MakeSpan_5(c"data".as_ptr() as *const [i8; 5]),
            data,
        );
        ObjectSerializer::AddField_unique_ptr_vector_String16(
            &raw mut serializer,
            MakeSpan_15(c"hitBreakpoints".as_ptr() as *const [i8; 15]),
            hitBreakpoints,
        );
        ObjectSerializer::AddField_unique_ptr_StackTrace(
            &raw mut serializer,
            MakeSpan_16(c"asyncStackTrace".as_ptr() as *const [i8; 16]),
            asyncStackTrace,
        );
        ObjectSerializer::AddField_unique_ptr_StackTraceId(
            &raw mut serializer,
            MakeSpan_18(c"asyncStackTraceId".as_ptr() as *const [i8; 18]),
            asyncStackTraceId,
        );
        ObjectSerializer::AddField_unique_ptr_StackTraceId(
            &raw mut serializer,
            MakeSpan_22(c"asyncCallStackTraceId".as_ptr() as *const [i8; 22]),
            asyncCallStackTraceId,
        );
        ((**((*this).frontend_channel_ as *const *const FrontendChannel_vtable)).SendProtocolNotification)(
            (*this).frontend_channel_,
            rt::same_bytes(CreateNotification(
                c"Debugger.paused".as_ptr(),
                ObjectSerializer::Finish(&raw mut serializer),
            )),
        );
    }

    pub unsafe fn resumed(this: *mut Self) {
        if (*this).frontend_channel_.is_null() {
            return;
        }
        ((**((*this).frontend_channel_ as *const *const FrontendChannel_vtable)).SendProtocolNotification)(
            (*this).frontend_channel_,
            rt::same_bytes(CreateNotification(
                c"Debugger.resumed".as_ptr(),
                unique_ptr_Serializable::new_default_delete_Serializable_0_mutrtcvoid(
                    std::ptr::null_mut::<rt::c_void>(),
                ),
            )),
        );
    }

    pub unsafe fn scriptFailedToParse(
        this: *mut Self,
        scriptId: *const String16,
        url: *const String16,
        startLine: i32,
        startColumn: i32,
        endLine: i32,
        endColumn: i32,
        executionContextId: i32,
        hash: *const String16,
        buildId: *const String16,
        mut executionContextAuxData: unique_ptr_DictionaryValue,
        sourceMapURL: *mut optional_String16,
        hasSourceURL: optional_bool,
        isModule: optional_bool,
        length: optional_i32,
        mut stackTrace: __Cr_unique_ptr_StackTrace_d8333,
        codeOffset: optional_i32,
        scriptLanguage: *mut optional_String16,
        embedderName: *mut optional_String16,
    ) {
        let _executionContextAuxData = rt::guard(&raw mut executionContextAuxData);
        let _stackTrace = rt::guard(&raw mut stackTrace);
        if (*this).frontend_channel_.is_null() {
            return;
        }
        let mut serializer = rt::room!(ObjectSerializer);
        ObjectSerializer::ctor(&raw mut serializer);
        let _serializer = rt::guard(&raw mut serializer);
        ObjectSerializer::AddField_String16(
            &raw mut serializer,
            MakeSpan_9(c"scriptId".as_ptr() as *const [i8; 9]),
            scriptId,
        );
        ObjectSerializer::AddField_String16(&raw mut serializer, MakeSpan_4(c"url".as_ptr() as *const [i8; 4]), url);
        ObjectSerializer::AddField_i32(
            &raw mut serializer,
            MakeSpan_10(c"startLine".as_ptr() as *const [i8; 10]),
            &raw const startLine,
        );
        ObjectSerializer::AddField_i32(
            &raw mut serializer,
            MakeSpan_12(c"startColumn".as_ptr() as *const [i8; 12]),
            &raw const startColumn,
        );
        ObjectSerializer::AddField_i32(
            &raw mut serializer,
            MakeSpan_8(c"endLine".as_ptr() as *const [i8; 8]),
            &raw const endLine,
        );
        ObjectSerializer::AddField_i32(
            &raw mut serializer,
            MakeSpan_10(c"endColumn".as_ptr() as *const [i8; 10]),
            &raw const endColumn,
        );
        ObjectSerializer::AddField_i32(
            &raw mut serializer,
            MakeSpan_19(c"executionContextId".as_ptr() as *const [i8; 19]),
            &raw const executionContextId,
        );
        ObjectSerializer::AddField_String16(&raw mut serializer, MakeSpan_5(c"hash".as_ptr() as *const [i8; 5]), hash);
        ObjectSerializer::AddField_String16(
            &raw mut serializer,
            MakeSpan_8(c"buildId".as_ptr() as *const [i8; 8]),
            buildId,
        );
        ObjectSerializer::AddField_unique_ptr_DictionaryValue(
            &raw mut serializer,
            MakeSpan_24(c"executionContextAuxData".as_ptr() as *const [i8; 24]),
            executionContextAuxData,
        );
        ObjectSerializer::AddField_optional_String16(
            &raw mut serializer,
            MakeSpan_13(c"sourceMapURL".as_ptr() as *const [i8; 13]),
            sourceMapURL,
        );
        ObjectSerializer::AddField_optional_bool(
            &raw mut serializer,
            MakeSpan_13(c"hasSourceURL".as_ptr() as *const [i8; 13]),
            &raw const hasSourceURL,
        );
        ObjectSerializer::AddField_optional_bool(
            &raw mut serializer,
            MakeSpan_9(c"isModule".as_ptr() as *const [i8; 9]),
            &raw const isModule,
        );
        ObjectSerializer::AddField_optional_i32(
            &raw mut serializer,
            MakeSpan_7(c"length".as_ptr() as *const [i8; 7]),
            &raw const length,
        );
        ObjectSerializer::AddField_unique_ptr_StackTrace(
            &raw mut serializer,
            MakeSpan_11(c"stackTrace".as_ptr() as *const [i8; 11]),
            stackTrace,
        );
        ObjectSerializer::AddField_optional_i32(
            &raw mut serializer,
            MakeSpan_11(c"codeOffset".as_ptr() as *const [i8; 11]),
            &raw const codeOffset,
        );
        ObjectSerializer::AddField_optional_String16(
            &raw mut serializer,
            MakeSpan_15(c"scriptLanguage".as_ptr() as *const [i8; 15]),
            scriptLanguage,
        );
        ObjectSerializer::AddField_optional_String16(
            &raw mut serializer,
            MakeSpan_13(c"embedderName".as_ptr() as *const [i8; 13]),
            embedderName,
        );
        ((**((*this).frontend_channel_ as *const *const FrontendChannel_vtable)).SendProtocolNotification)(
            (*this).frontend_channel_,
            rt::same_bytes(CreateNotification(
                c"Debugger.scriptFailedToParse".as_ptr(),
                ObjectSerializer::Finish(&raw mut serializer),
            )),
        );
    }

    pub unsafe fn scriptParsed(
        this: *mut Self,
        scriptId: *const String16,
        url: *const String16,
        startLine: i32,
        startColumn: i32,
        endLine: i32,
        endColumn: i32,
        executionContextId: i32,
        hash: *const String16,
        buildId: *const String16,
        mut executionContextAuxData: unique_ptr_DictionaryValue,
        isLiveEdit: optional_bool,
        sourceMapURL: *mut optional_String16,
        hasSourceURL: optional_bool,
        isModule: optional_bool,
        length: optional_i32,
        mut stackTrace: __Cr_unique_ptr_StackTrace_d8333,
        codeOffset: optional_i32,
        scriptLanguage: *mut optional_String16,
        mut debugSymbols: unique_ptr_vector_unique_ptr_DebugSymbols,
        embedderName: *mut optional_String16,
        mut resolvedBreakpoints: unique_ptr_4769,
    ) {
        let _executionContextAuxData = rt::guard(&raw mut executionContextAuxData);
        let _stackTrace = rt::guard(&raw mut stackTrace);
        let _debugSymbols = rt::guard(&raw mut debugSymbols);
        let _resolvedBreakpoints = rt::guard(&raw mut resolvedBreakpoints);
        if (*this).frontend_channel_.is_null() {
            return;
        }
        let mut serializer = rt::room!(ObjectSerializer);
        ObjectSerializer::ctor(&raw mut serializer);
        let _serializer = rt::guard(&raw mut serializer);
        ObjectSerializer::AddField_String16(
            &raw mut serializer,
            MakeSpan_9(c"scriptId".as_ptr() as *const [i8; 9]),
            scriptId,
        );
        ObjectSerializer::AddField_String16(&raw mut serializer, MakeSpan_4(c"url".as_ptr() as *const [i8; 4]), url);
        ObjectSerializer::AddField_i32(
            &raw mut serializer,
            MakeSpan_10(c"startLine".as_ptr() as *const [i8; 10]),
            &raw const startLine,
        );
        ObjectSerializer::AddField_i32(
            &raw mut serializer,
            MakeSpan_12(c"startColumn".as_ptr() as *const [i8; 12]),
            &raw const startColumn,
        );
        ObjectSerializer::AddField_i32(
            &raw mut serializer,
            MakeSpan_8(c"endLine".as_ptr() as *const [i8; 8]),
            &raw const endLine,
        );
        ObjectSerializer::AddField_i32(
            &raw mut serializer,
            MakeSpan_10(c"endColumn".as_ptr() as *const [i8; 10]),
            &raw const endColumn,
        );
        ObjectSerializer::AddField_i32(
            &raw mut serializer,
            MakeSpan_19(c"executionContextId".as_ptr() as *const [i8; 19]),
            &raw const executionContextId,
        );
        ObjectSerializer::AddField_String16(&raw mut serializer, MakeSpan_5(c"hash".as_ptr() as *const [i8; 5]), hash);
        ObjectSerializer::AddField_String16(
            &raw mut serializer,
            MakeSpan_8(c"buildId".as_ptr() as *const [i8; 8]),
            buildId,
        );
        ObjectSerializer::AddField_unique_ptr_DictionaryValue(
            &raw mut serializer,
            MakeSpan_24(c"executionContextAuxData".as_ptr() as *const [i8; 24]),
            executionContextAuxData,
        );
        ObjectSerializer::AddField_optional_bool(
            &raw mut serializer,
            MakeSpan_11(c"isLiveEdit".as_ptr() as *const [i8; 11]),
            &raw const isLiveEdit,
        );
        ObjectSerializer::AddField_optional_String16(
            &raw mut serializer,
            MakeSpan_13(c"sourceMapURL".as_ptr() as *const [i8; 13]),
            sourceMapURL,
        );
        ObjectSerializer::AddField_optional_bool(
            &raw mut serializer,
            MakeSpan_13(c"hasSourceURL".as_ptr() as *const [i8; 13]),
            &raw const hasSourceURL,
        );
        ObjectSerializer::AddField_optional_bool(
            &raw mut serializer,
            MakeSpan_9(c"isModule".as_ptr() as *const [i8; 9]),
            &raw const isModule,
        );
        ObjectSerializer::AddField_optional_i32(
            &raw mut serializer,
            MakeSpan_7(c"length".as_ptr() as *const [i8; 7]),
            &raw const length,
        );
        ObjectSerializer::AddField_unique_ptr_StackTrace(
            &raw mut serializer,
            MakeSpan_11(c"stackTrace".as_ptr() as *const [i8; 11]),
            stackTrace,
        );
        ObjectSerializer::AddField_optional_i32(
            &raw mut serializer,
            MakeSpan_11(c"codeOffset".as_ptr() as *const [i8; 11]),
            &raw const codeOffset,
        );
        ObjectSerializer::AddField_optional_String16(
            &raw mut serializer,
            MakeSpan_15(c"scriptLanguage".as_ptr() as *const [i8; 15]),
            scriptLanguage,
        );
        ObjectSerializer::AddField_2fa0(
            &raw mut serializer,
            MakeSpan_13(c"debugSymbols".as_ptr() as *const [i8; 13]),
            debugSymbols,
        );
        ObjectSerializer::AddField_optional_String16(
            &raw mut serializer,
            MakeSpan_13(c"embedderName".as_ptr() as *const [i8; 13]),
            embedderName,
        );
        ObjectSerializer::AddField_54c4(
            &raw mut serializer,
            MakeSpan_20(c"resolvedBreakpoints".as_ptr() as *const [i8; 20]),
            resolvedBreakpoints,
        );
        ((**((*this).frontend_channel_ as *const *const FrontendChannel_vtable)).SendProtocolNotification)(
            (*this).frontend_channel_,
            rt::same_bytes(CreateNotification(
                c"Debugger.scriptParsed".as_ptr(),
                ObjectSerializer::Finish(&raw mut serializer),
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
    v8_crdtp_FindByFirst_member_vector_pair_span_const_u8_member_ref_span_const_f7bf6(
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

pub static CommandByName_commands: rt::Global<*mut __Cr_vector_pair_span_const_u8_member_061d2> = rt::Global::zeroed();

pub static CommandByName_commands_guard: rt::StaticGuard = rt::StaticGuard::new();

impl CommandByName_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) -> *mut __Cr_vector_pair_span_const_u8_member_061d2 {
        let commands: *mut __Cr_vector_pair_span_const_u8_member_061d2 = {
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
            let mut t_14 = rt::room!(rt::MemberFn);
            let mut t_15 = rt::room!(rt::MemberFn);
            let mut t_16 = rt::room!(rt::MemberFn);
            let mut t_17 = rt::room!(rt::MemberFn);
            let mut t_18 = rt::room!(rt::MemberFn);
            let mut t_19 = rt::room!(rt::MemberFn);
            let mut t_20 = rt::room!(rt::MemberFn);
            let mut t_21 = rt::room!(rt::MemberFn);
            let mut t_22 = rt::room!(rt::MemberFn);
            let mut t_23 = rt::room!(rt::MemberFn);
            let mut t_24 = rt::room!(rt::MemberFn);
            let mut t_25 = rt::room!(rt::MemberFn);
            let mut t_26 = rt::room!(rt::MemberFn);
            let mut t_27 = rt::room!(rt::MemberFn);
            let mut t_28 = rt::room!(rt::MemberFn);
            let mut t_29 = rt::room!(rt::MemberFn);
            let mut t_30 = rt::room!(rt::MemberFn);
            let mut t_31 = rt::room!(rt::MemberFn);
            let mut t_32 = rt::room!(rt::MemberFn);
            let mut t_33 = rt::room!(rt::MemberFn);
            let mut t_34 = rt::room!(rt::MemberFn);
            let p_1 = rt::operator_new(size_of::<__Cr_vector_pair_span_const_u8_member_061d2>())
                as *mut __Cr_vector_pair_span_const_u8_member_061d2;
            let t_35: [__Cr_pair_span_const_u8_member_1a949; 33] = [
                __Cr_pair_span_const_u8_member_1a949::new_span_const_u8_member_0(
                    SpanFrom(c"continueToLocation".as_ptr()),
                    {
                        t_2 = rt::MemberFn::new(
                            DomainDispatcherImpl::continueToLocation
                                as unsafe fn(*mut DomainDispatcherImpl, *mut Dispatchable),
                        );
                        &raw mut t_2
                    },
                ),
                __Cr_pair_span_const_u8_member_1a949::new_span_const_u8_member_0(SpanFrom(c"disable".as_ptr()), {
                    t_3 = rt::MemberFn::new(
                        DomainDispatcherImpl::disable as unsafe fn(*mut DomainDispatcherImpl, *mut Dispatchable),
                    );
                    &raw mut t_3
                }),
                __Cr_pair_span_const_u8_member_1a949::new_span_const_u8_member_0(
                    SpanFrom(c"disassembleWasmModule".as_ptr()),
                    {
                        t_4 = rt::MemberFn::new(
                            DomainDispatcherImpl::disassembleWasmModule
                                as unsafe fn(*mut DomainDispatcherImpl, *mut Dispatchable),
                        );
                        &raw mut t_4
                    },
                ),
                __Cr_pair_span_const_u8_member_1a949::new_span_const_u8_member_0(SpanFrom(c"enable".as_ptr()), {
                    t_5 = rt::MemberFn::new(
                        DomainDispatcherImpl::enable as unsafe fn(*mut DomainDispatcherImpl, *mut Dispatchable),
                    );
                    &raw mut t_5
                }),
                __Cr_pair_span_const_u8_member_1a949::new_span_const_u8_member_0(
                    SpanFrom(c"evaluateOnCallFrame".as_ptr()),
                    {
                        t_6 = rt::MemberFn::new(
                            DomainDispatcherImpl::evaluateOnCallFrame
                                as unsafe fn(*mut DomainDispatcherImpl, *mut Dispatchable),
                        );
                        &raw mut t_6
                    },
                ),
                __Cr_pair_span_const_u8_member_1a949::new_span_const_u8_member_0(
                    SpanFrom(c"getPossibleBreakpoints".as_ptr()),
                    {
                        t_7 = rt::MemberFn::new(
                            DomainDispatcherImpl::getPossibleBreakpoints
                                as unsafe fn(*mut DomainDispatcherImpl, *mut Dispatchable),
                        );
                        &raw mut t_7
                    },
                ),
                __Cr_pair_span_const_u8_member_1a949::new_span_const_u8_member_0(
                    SpanFrom(c"getScriptSource".as_ptr()),
                    {
                        t_8 = rt::MemberFn::new(
                            DomainDispatcherImpl::getScriptSource
                                as unsafe fn(*mut DomainDispatcherImpl, *mut Dispatchable),
                        );
                        &raw mut t_8
                    },
                ),
                __Cr_pair_span_const_u8_member_1a949::new_span_const_u8_member_0(
                    SpanFrom(c"getStackTrace".as_ptr()),
                    {
                        t_9 = rt::MemberFn::new(
                            DomainDispatcherImpl::getStackTrace
                                as unsafe fn(*mut DomainDispatcherImpl, *mut Dispatchable),
                        );
                        &raw mut t_9
                    },
                ),
                __Cr_pair_span_const_u8_member_1a949::new_span_const_u8_member_0(
                    SpanFrom(c"getWasmBytecode".as_ptr()),
                    {
                        t_10 = rt::MemberFn::new(
                            DomainDispatcherImpl::getWasmBytecode
                                as unsafe fn(*mut DomainDispatcherImpl, *mut Dispatchable),
                        );
                        &raw mut t_10
                    },
                ),
                __Cr_pair_span_const_u8_member_1a949::new_span_const_u8_member_0(
                    SpanFrom(c"nextWasmDisassemblyChunk".as_ptr()),
                    {
                        t_11 = rt::MemberFn::new(
                            DomainDispatcherImpl::nextWasmDisassemblyChunk
                                as unsafe fn(*mut DomainDispatcherImpl, *mut Dispatchable),
                        );
                        &raw mut t_11
                    },
                ),
                __Cr_pair_span_const_u8_member_1a949::new_span_const_u8_member_0(SpanFrom(c"pause".as_ptr()), {
                    t_12 = rt::MemberFn::new(
                        DomainDispatcherImpl::pause as unsafe fn(*mut DomainDispatcherImpl, *mut Dispatchable),
                    );
                    &raw mut t_12
                }),
                __Cr_pair_span_const_u8_member_1a949::new_span_const_u8_member_0(
                    SpanFrom(c"pauseOnAsyncCall".as_ptr()),
                    {
                        t_13 = rt::MemberFn::new(
                            DomainDispatcherImpl::pauseOnAsyncCall
                                as unsafe fn(*mut DomainDispatcherImpl, *mut Dispatchable),
                        );
                        &raw mut t_13
                    },
                ),
                __Cr_pair_span_const_u8_member_1a949::new_span_const_u8_member_0(
                    SpanFrom(c"removeBreakpoint".as_ptr()),
                    {
                        t_14 = rt::MemberFn::new(
                            DomainDispatcherImpl::removeBreakpoint
                                as unsafe fn(*mut DomainDispatcherImpl, *mut Dispatchable),
                        );
                        &raw mut t_14
                    },
                ),
                __Cr_pair_span_const_u8_member_1a949::new_span_const_u8_member_0(SpanFrom(c"restartFrame".as_ptr()), {
                    t_15 = rt::MemberFn::new(
                        DomainDispatcherImpl::restartFrame as unsafe fn(*mut DomainDispatcherImpl, *mut Dispatchable),
                    );
                    &raw mut t_15
                }),
                __Cr_pair_span_const_u8_member_1a949::new_span_const_u8_member_0(SpanFrom(c"resume".as_ptr()), {
                    t_16 = rt::MemberFn::new(
                        DomainDispatcherImpl::resume as unsafe fn(*mut DomainDispatcherImpl, *mut Dispatchable),
                    );
                    &raw mut t_16
                }),
                __Cr_pair_span_const_u8_member_1a949::new_span_const_u8_member_0(
                    SpanFrom(c"searchInContent".as_ptr()),
                    {
                        t_17 = rt::MemberFn::new(
                            DomainDispatcherImpl::searchInContent
                                as unsafe fn(*mut DomainDispatcherImpl, *mut Dispatchable),
                        );
                        &raw mut t_17
                    },
                ),
                __Cr_pair_span_const_u8_member_1a949::new_span_const_u8_member_0(
                    SpanFrom(c"setAsyncCallStackDepth".as_ptr()),
                    {
                        t_18 = rt::MemberFn::new(
                            DomainDispatcherImpl::setAsyncCallStackDepth
                                as unsafe fn(*mut DomainDispatcherImpl, *mut Dispatchable),
                        );
                        &raw mut t_18
                    },
                ),
                __Cr_pair_span_const_u8_member_1a949::new_span_const_u8_member_0(
                    SpanFrom(c"setBlackboxExecutionContexts".as_ptr()),
                    {
                        t_19 = rt::MemberFn::new(
                            DomainDispatcherImpl::setBlackboxExecutionContexts
                                as unsafe fn(*mut DomainDispatcherImpl, *mut Dispatchable),
                        );
                        &raw mut t_19
                    },
                ),
                __Cr_pair_span_const_u8_member_1a949::new_span_const_u8_member_0(
                    SpanFrom(c"setBlackboxPatterns".as_ptr()),
                    {
                        t_20 = rt::MemberFn::new(
                            DomainDispatcherImpl::setBlackboxPatterns
                                as unsafe fn(*mut DomainDispatcherImpl, *mut Dispatchable),
                        );
                        &raw mut t_20
                    },
                ),
                __Cr_pair_span_const_u8_member_1a949::new_span_const_u8_member_0(
                    SpanFrom(c"setBlackboxedRanges".as_ptr()),
                    {
                        t_21 = rt::MemberFn::new(
                            DomainDispatcherImpl::setBlackboxedRanges
                                as unsafe fn(*mut DomainDispatcherImpl, *mut Dispatchable),
                        );
                        &raw mut t_21
                    },
                ),
                __Cr_pair_span_const_u8_member_1a949::new_span_const_u8_member_0(
                    SpanFrom(c"setBreakpoint".as_ptr()),
                    {
                        t_22 = rt::MemberFn::new(
                            DomainDispatcherImpl::setBreakpoint
                                as unsafe fn(*mut DomainDispatcherImpl, *mut Dispatchable),
                        );
                        &raw mut t_22
                    },
                ),
                __Cr_pair_span_const_u8_member_1a949::new_span_const_u8_member_0(
                    SpanFrom(c"setBreakpointByUrl".as_ptr()),
                    {
                        t_23 = rt::MemberFn::new(
                            DomainDispatcherImpl::setBreakpointByUrl
                                as unsafe fn(*mut DomainDispatcherImpl, *mut Dispatchable),
                        );
                        &raw mut t_23
                    },
                ),
                __Cr_pair_span_const_u8_member_1a949::new_span_const_u8_member_0(
                    SpanFrom(c"setBreakpointOnFunctionCall".as_ptr()),
                    {
                        t_24 = rt::MemberFn::new(
                            DomainDispatcherImpl::setBreakpointOnFunctionCall
                                as unsafe fn(*mut DomainDispatcherImpl, *mut Dispatchable),
                        );
                        &raw mut t_24
                    },
                ),
                __Cr_pair_span_const_u8_member_1a949::new_span_const_u8_member_0(
                    SpanFrom(c"setBreakpointsActive".as_ptr()),
                    {
                        t_25 = rt::MemberFn::new(
                            DomainDispatcherImpl::setBreakpointsActive
                                as unsafe fn(*mut DomainDispatcherImpl, *mut Dispatchable),
                        );
                        &raw mut t_25
                    },
                ),
                __Cr_pair_span_const_u8_member_1a949::new_span_const_u8_member_0(
                    SpanFrom(c"setInstrumentationBreakpoint".as_ptr()),
                    {
                        t_26 = rt::MemberFn::new(
                            DomainDispatcherImpl::setInstrumentationBreakpoint
                                as unsafe fn(*mut DomainDispatcherImpl, *mut Dispatchable),
                        );
                        &raw mut t_26
                    },
                ),
                __Cr_pair_span_const_u8_member_1a949::new_span_const_u8_member_0(
                    SpanFrom(c"setPauseOnExceptions".as_ptr()),
                    {
                        t_27 = rt::MemberFn::new(
                            DomainDispatcherImpl::setPauseOnExceptions
                                as unsafe fn(*mut DomainDispatcherImpl, *mut Dispatchable),
                        );
                        &raw mut t_27
                    },
                ),
                __Cr_pair_span_const_u8_member_1a949::new_span_const_u8_member_0(
                    SpanFrom(c"setReturnValue".as_ptr()),
                    {
                        t_28 = rt::MemberFn::new(
                            DomainDispatcherImpl::setReturnValue
                                as unsafe fn(*mut DomainDispatcherImpl, *mut Dispatchable),
                        );
                        &raw mut t_28
                    },
                ),
                __Cr_pair_span_const_u8_member_1a949::new_span_const_u8_member_0(
                    SpanFrom(c"setScriptSource".as_ptr()),
                    {
                        t_29 = rt::MemberFn::new(
                            DomainDispatcherImpl::setScriptSource
                                as unsafe fn(*mut DomainDispatcherImpl, *mut Dispatchable),
                        );
                        &raw mut t_29
                    },
                ),
                __Cr_pair_span_const_u8_member_1a949::new_span_const_u8_member_0(
                    SpanFrom(c"setSkipAllPauses".as_ptr()),
                    {
                        t_30 = rt::MemberFn::new(
                            DomainDispatcherImpl::setSkipAllPauses
                                as unsafe fn(*mut DomainDispatcherImpl, *mut Dispatchable),
                        );
                        &raw mut t_30
                    },
                ),
                __Cr_pair_span_const_u8_member_1a949::new_span_const_u8_member_0(
                    SpanFrom(c"setVariableValue".as_ptr()),
                    {
                        t_31 = rt::MemberFn::new(
                            DomainDispatcherImpl::setVariableValue
                                as unsafe fn(*mut DomainDispatcherImpl, *mut Dispatchable),
                        );
                        &raw mut t_31
                    },
                ),
                __Cr_pair_span_const_u8_member_1a949::new_span_const_u8_member_0(SpanFrom(c"stepInto".as_ptr()), {
                    t_32 = rt::MemberFn::new(
                        DomainDispatcherImpl::stepInto as unsafe fn(*mut DomainDispatcherImpl, *mut Dispatchable),
                    );
                    &raw mut t_32
                }),
                __Cr_pair_span_const_u8_member_1a949::new_span_const_u8_member_0(SpanFrom(c"stepOut".as_ptr()), {
                    t_33 = rt::MemberFn::new(
                        DomainDispatcherImpl::stepOut as unsafe fn(*mut DomainDispatcherImpl, *mut Dispatchable),
                    );
                    &raw mut t_33
                }),
                __Cr_pair_span_const_u8_member_1a949::new_span_const_u8_member_0(SpanFrom(c"stepOver".as_ptr()), {
                    t_34 = rt::MemberFn::new(
                        DomainDispatcherImpl::stepOver as unsafe fn(*mut DomainDispatcherImpl, *mut Dispatchable),
                    );
                    &raw mut t_34
                }),
            ];
            __Cr_vector_pair_span_const_u8_member_061d2::ctor(
                p_1,
                std__initializer_list_pair_span_const_u8_member_d6240 {
                    __begin_: &raw const t_35 as *const __Cr_pair_span_const_u8_member_1a949,
                    __size_: 33,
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
pub struct continueToLocationParams {
    pub location: unique_ptr_Location,
    pub targetCallFrames: optional_String16,
}

impl rt::Destroy for continueToLocationParams {
    #[inline(always)]
    unsafe fn destroy(this: *mut continueToLocationParams) { continueToLocationParams::dtor(this) }
}

impl continueToLocationParams {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            location: unique_ptr_Location::new_default_delete_Location_0(),
            targetCallFrames: optional_String16::new(),
        }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        optional_String16::dtor(&raw mut (*this).targetCallFrames);
        unique_ptr_Location::dtor(&raw mut (*this).location);
    }
}

pub static continueToLocationParams_deserializer_descriptor_fields: rt::Const<[DeserializerDescriptor_Field; 2]> =
    rt::Const::new([
        DeserializerDescriptor_Field {
            name: span_const_i8 { __data_: c"location".as_ptr(), __size_: 8 },
            is_optional: false,
            deserializer: Some(continueToLocationParams_deserializer_descriptor_Lambda_598::__invoke),
        },
        DeserializerDescriptor_Field {
            name: span_const_i8 { __data_: c"targetCallFrames".as_ptr(), __size_: 16 },
            is_optional: true,
            deserializer: Some(continueToLocationParams_deserializer_descriptor_Lambda_599::__invoke),
        },
    ]);

impl continueToLocationParams {
    pub unsafe fn deserializer_descriptor() -> *const DeserializerDescriptor {
        if continueToLocationParams_deserializer_descriptor_s_desc_guard.begin() {
            DeserializerDescriptor::ctor(
                continueToLocationParams_deserializer_descriptor_s_desc.start(),
                continueToLocationParams_deserializer_descriptor_fields.p() as *const DeserializerDescriptor_Field,
                size_of::<[DeserializerDescriptor_Field; 2]>() / size_of::<DeserializerDescriptor_Field>(),
            );
            continueToLocationParams_deserializer_descriptor_s_desc_guard.end();
        }
        continueToLocationParams_deserializer_descriptor_s_desc.p()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct continueToLocationParams_deserializer_descriptor_Lambda_598 {
    pub _empty: u8,
}

impl continueToLocationParams_deserializer_descriptor_Lambda_598 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraits_unique_ptr_Location::Deserialize(
            __state,
            &raw mut (*(__obj as *mut continueToLocationParams)).location,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct continueToLocationParams_deserializer_descriptor_Lambda_599 {
    pub _empty: u8,
}

impl continueToLocationParams_deserializer_descriptor_Lambda_599 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraits_optional_String16::Deserialize(
            __state,
            &raw mut (*(__obj as *mut continueToLocationParams)).targetCallFrames,
        )
    }
}

pub static continueToLocationParams_deserializer_descriptor_s_desc: rt::Late<DeserializerDescriptor> =
    rt::Late::zeroed();

pub static continueToLocationParams_deserializer_descriptor_s_desc_guard: rt::StaticGuard = rt::StaticGuard::new();

impl DomainDispatcherImpl {
    pub unsafe fn continueToLocation(this: *mut Self, dispatchable: *mut Dispatchable) {
        // Prepare input parameters.
        rt::large!(deserializer, DeserializerState);
        {
            rt::temp!(t_2, unique_ptr_DeferredMessage);
            *t_2.p() = DeferredMessage::FromSpan(Dispatchable::Params(dispatchable));
            let this_1 = (*t_2.live()).op_arrow() as *const DeferredMessage;
            ((**(this_1 as *const *const DeferredMessage_vtable)).MakeDeserializer)(deserializer, this_1);
        }
        let _deserializer = rt::guard(deserializer);
        let mut params = continueToLocationParams::new();
        let _params = rt::guard(&raw mut params);
        if !DeserializableProtocolObject_continueToLocationParams::Deserialize(deserializer, &raw mut params) {
            DomainDispatcher::ReportInvalidParams(this as *mut DomainDispatcher, dispatchable, deserializer);
            return;
        }
        let mut weak = DomainDispatcher::weakPtr(this as *mut DomainDispatcher);
        let _weak = rt::guard(&raw mut weak);
        let mut response = rt::room!(DispatchResponse);
        {
            rt::temp!(t_3, optional_String16);
            V8DebuggerAgentImpl::continueToLocation(
                &raw mut response,
                (*this).m_backend as *mut V8DebuggerAgentImpl,
                unique_ptr_Location::new(&raw mut params.location),
                {
                    optional_String16::ctor(t_3.p(), &raw mut params.targetCallFrames);
                    t_3.live()
                },
            );
        }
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

    pub unsafe fn disable(this: *mut Self, dispatchable: *mut Dispatchable) {
        let mut weak = DomainDispatcher::weakPtr(this as *mut DomainDispatcher);
        let _weak = rt::guard(&raw mut weak);
        let mut response = rt::room!(DispatchResponse);
        V8DebuggerAgentImpl::disable(&raw mut response, (*this).m_backend as *mut V8DebuggerAgentImpl);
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
pub struct enableParams {
    pub maxScriptsCacheSize: optional_f64,
}

impl enableParams {
    #[inline]
    pub unsafe fn new() -> Self { Self { maxScriptsCacheSize: optional_f64::new() } }
}

pub static enableParams_deserializer_descriptor_fields: rt::Const<[DeserializerDescriptor_Field; 1]> =
    rt::Const::new([DeserializerDescriptor_Field {
        name: span_const_i8 { __data_: c"maxScriptsCacheSize".as_ptr(), __size_: 19 },
        is_optional: true,
        deserializer: Some(enableParams_deserializer_descriptor_Lambda::__invoke),
    }]);

impl enableParams {
    pub unsafe fn deserializer_descriptor() -> *const DeserializerDescriptor {
        if enableParams_deserializer_descriptor_s_desc_guard.begin() {
            DeserializerDescriptor::ctor(
                enableParams_deserializer_descriptor_s_desc.start(),
                enableParams_deserializer_descriptor_fields.p() as *const DeserializerDescriptor_Field,
                size_of::<[DeserializerDescriptor_Field; 1]>() / size_of::<DeserializerDescriptor_Field>(),
            );
            enableParams_deserializer_descriptor_s_desc_guard.end();
        }
        enableParams_deserializer_descriptor_s_desc.p()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct enableParams_deserializer_descriptor_Lambda {
    pub _empty: u8,
}

impl enableParams_deserializer_descriptor_Lambda {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraits_optional_f64::Deserialize(
            __state,
            &raw mut (*(__obj as *mut enableParams)).maxScriptsCacheSize,
        )
    }
}

pub static enableParams_deserializer_descriptor_s_desc: rt::Late<DeserializerDescriptor> = rt::Late::zeroed();

pub static enableParams_deserializer_descriptor_s_desc_guard: rt::StaticGuard = rt::StaticGuard::new();

impl DomainDispatcherImpl {
    pub unsafe fn enable(this: *mut Self, dispatchable: *mut Dispatchable) {
        // Prepare input parameters.
        rt::large!(deserializer, DeserializerState);
        {
            rt::temp!(t_2, unique_ptr_DeferredMessage);
            *t_2.p() = DeferredMessage::FromSpan(Dispatchable::Params(dispatchable));
            let this_1 = (*t_2.live()).op_arrow() as *const DeferredMessage;
            ((**(this_1 as *const *const DeferredMessage_vtable)).MakeDeserializer)(deserializer, this_1);
        }
        let _deserializer = rt::guard(deserializer);
        let mut params = enableParams::new();
        if !DeserializableProtocolObject_enableParams::Deserialize(deserializer, &raw mut params) {
            DomainDispatcher::ReportInvalidParams(this as *mut DomainDispatcher, dispatchable, deserializer);
            return;
        }
        // Declare output parameters.
        let mut out_debuggerId = rt::room!(String16);
        String16::ctor(&raw mut out_debuggerId);
        let _out_debuggerId = rt::guard(&raw mut out_debuggerId);
        let mut weak = DomainDispatcher::weakPtr(this as *mut DomainDispatcher);
        let _weak = rt::guard(&raw mut weak);
        let mut response = rt::room!(DispatchResponse);
        V8DebuggerAgentImpl::enable(
            &raw mut response,
            (*this).m_backend as *mut V8DebuggerAgentImpl,
            params.maxScriptsCacheSize,
            &raw mut out_debuggerId,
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
                    MakeSpan_11(c"debuggerId".as_ptr() as *const [i8; 11]),
                    &raw const out_debuggerId,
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
pub struct evaluateOnCallFrameParams {
    pub callFrameId: String16,
    pub expression: String16,
    pub objectGroup: optional_String16,
    pub includeCommandLineAPI: optional_bool,
    pub silent: optional_bool,
    pub returnByValue: optional_bool,
    pub generatePreview: optional_bool,
    pub throwOnSideEffect: optional_bool,
    pub timeout: optional_f64,
    pub scopeNumber: optional_i32,
}

impl rt::Destroy for evaluateOnCallFrameParams {
    #[inline(always)]
    unsafe fn destroy(this: *mut evaluateOnCallFrameParams) { evaluateOnCallFrameParams::dtor(this) }
}

impl evaluateOnCallFrameParams {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        String16::ctor(&raw mut (*this).callFrameId);
        String16::ctor(&raw mut (*this).expression);
        (*this).objectGroup = optional_String16::new();
        (*this).includeCommandLineAPI = optional_bool::new();
        (*this).silent = optional_bool::new();
        (*this).returnByValue = optional_bool::new();
        (*this).generatePreview = optional_bool::new();
        (*this).throwOnSideEffect = optional_bool::new();
        (*this).timeout = optional_f64::new();
        (*this).scopeNumber = optional_i32::__Cr_new_c1160();
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        optional_String16::dtor(&raw mut (*this).objectGroup);
        String16::dtor(&raw mut (*this).expression);
        String16::dtor(&raw mut (*this).callFrameId);
    }
}

pub static evaluateOnCallFrameParams_deserializer_descriptor_fields: rt::Const<[DeserializerDescriptor_Field; 10]> =
    rt::Const::new([
        DeserializerDescriptor_Field {
            name: span_const_i8 { __data_: c"callFrameId".as_ptr(), __size_: 11 },
            is_optional: false,
            deserializer: Some(evaluateOnCallFrameParams_deserializer_descriptor_Lambda_707::__invoke),
        },
        DeserializerDescriptor_Field {
            name: span_const_i8 { __data_: c"expression".as_ptr(), __size_: 10 },
            is_optional: false,
            deserializer: Some(evaluateOnCallFrameParams_deserializer_descriptor_Lambda_708::__invoke),
        },
        DeserializerDescriptor_Field {
            name: span_const_i8 { __data_: c"generatePreview".as_ptr(), __size_: 15 },
            is_optional: true,
            deserializer: Some(evaluateOnCallFrameParams_deserializer_descriptor_Lambda_709::__invoke),
        },
        DeserializerDescriptor_Field {
            name: span_const_i8 { __data_: c"includeCommandLineAPI".as_ptr(), __size_: 21 },
            is_optional: true,
            deserializer: Some(evaluateOnCallFrameParams_deserializer_descriptor_Lambda_710::__invoke),
        },
        DeserializerDescriptor_Field {
            name: span_const_i8 { __data_: c"objectGroup".as_ptr(), __size_: 11 },
            is_optional: true,
            deserializer: Some(evaluateOnCallFrameParams_deserializer_descriptor_Lambda_711::__invoke),
        },
        DeserializerDescriptor_Field {
            name: span_const_i8 { __data_: c"returnByValue".as_ptr(), __size_: 13 },
            is_optional: true,
            deserializer: Some(evaluateOnCallFrameParams_deserializer_descriptor_Lambda_712::__invoke),
        },
        DeserializerDescriptor_Field {
            name: span_const_i8 { __data_: c"scopeNumber".as_ptr(), __size_: 11 },
            is_optional: true,
            deserializer: Some(evaluateOnCallFrameParams_deserializer_descriptor_Lambda_713::__invoke),
        },
        DeserializerDescriptor_Field {
            name: span_const_i8 { __data_: c"silent".as_ptr(), __size_: 6 },
            is_optional: true,
            deserializer: Some(evaluateOnCallFrameParams_deserializer_descriptor_Lambda_714::__invoke),
        },
        DeserializerDescriptor_Field {
            name: span_const_i8 { __data_: c"throwOnSideEffect".as_ptr(), __size_: 17 },
            is_optional: true,
            deserializer: Some(evaluateOnCallFrameParams_deserializer_descriptor_Lambda_715::__invoke),
        },
        DeserializerDescriptor_Field {
            name: span_const_i8 { __data_: c"timeout".as_ptr(), __size_: 7 },
            is_optional: true,
            deserializer: Some(evaluateOnCallFrameParams_deserializer_descriptor_Lambda_716::__invoke),
        },
    ]);

impl evaluateOnCallFrameParams {
    pub unsafe fn deserializer_descriptor() -> *const DeserializerDescriptor {
        if evaluateOnCallFrameParams_deserializer_descriptor_s_desc_guard.begin() {
            DeserializerDescriptor::ctor(
                evaluateOnCallFrameParams_deserializer_descriptor_s_desc.start(),
                evaluateOnCallFrameParams_deserializer_descriptor_fields.p() as *const DeserializerDescriptor_Field,
                size_of::<[DeserializerDescriptor_Field; 10]>() / size_of::<DeserializerDescriptor_Field>(),
            );
            evaluateOnCallFrameParams_deserializer_descriptor_s_desc_guard.end();
        }
        evaluateOnCallFrameParams_deserializer_descriptor_s_desc.p()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct evaluateOnCallFrameParams_deserializer_descriptor_Lambda_707 {
    pub _empty: u8,
}

impl evaluateOnCallFrameParams_deserializer_descriptor_Lambda_707 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraits_String16::Deserialize(
            __state,
            &raw mut (*(__obj as *mut evaluateOnCallFrameParams)).callFrameId,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct evaluateOnCallFrameParams_deserializer_descriptor_Lambda_708 {
    pub _empty: u8,
}

impl evaluateOnCallFrameParams_deserializer_descriptor_Lambda_708 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraits_String16::Deserialize(
            __state,
            &raw mut (*(__obj as *mut evaluateOnCallFrameParams)).expression,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct evaluateOnCallFrameParams_deserializer_descriptor_Lambda_709 {
    pub _empty: u8,
}

impl evaluateOnCallFrameParams_deserializer_descriptor_Lambda_709 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraits_optional_bool::Deserialize(
            __state,
            &raw mut (*(__obj as *mut evaluateOnCallFrameParams)).generatePreview,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct evaluateOnCallFrameParams_deserializer_descriptor_Lambda_710 {
    pub _empty: u8,
}

impl evaluateOnCallFrameParams_deserializer_descriptor_Lambda_710 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraits_optional_bool::Deserialize(
            __state,
            &raw mut (*(__obj as *mut evaluateOnCallFrameParams)).includeCommandLineAPI,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct evaluateOnCallFrameParams_deserializer_descriptor_Lambda_711 {
    pub _empty: u8,
}

impl evaluateOnCallFrameParams_deserializer_descriptor_Lambda_711 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraits_optional_String16::Deserialize(
            __state,
            &raw mut (*(__obj as *mut evaluateOnCallFrameParams)).objectGroup,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct evaluateOnCallFrameParams_deserializer_descriptor_Lambda_712 {
    pub _empty: u8,
}

impl evaluateOnCallFrameParams_deserializer_descriptor_Lambda_712 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraits_optional_bool::Deserialize(
            __state,
            &raw mut (*(__obj as *mut evaluateOnCallFrameParams)).returnByValue,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct evaluateOnCallFrameParams_deserializer_descriptor_Lambda_713 {
    pub _empty: u8,
}

impl evaluateOnCallFrameParams_deserializer_descriptor_Lambda_713 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraits_optional_i32::Deserialize(
            __state,
            &raw mut (*(__obj as *mut evaluateOnCallFrameParams)).scopeNumber,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct evaluateOnCallFrameParams_deserializer_descriptor_Lambda_714 {
    pub _empty: u8,
}

impl evaluateOnCallFrameParams_deserializer_descriptor_Lambda_714 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraits_optional_bool::Deserialize(
            __state,
            &raw mut (*(__obj as *mut evaluateOnCallFrameParams)).silent,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct evaluateOnCallFrameParams_deserializer_descriptor_Lambda_715 {
    pub _empty: u8,
}

impl evaluateOnCallFrameParams_deserializer_descriptor_Lambda_715 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraits_optional_bool::Deserialize(
            __state,
            &raw mut (*(__obj as *mut evaluateOnCallFrameParams)).throwOnSideEffect,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct evaluateOnCallFrameParams_deserializer_descriptor_Lambda_716 {
    pub _empty: u8,
}

impl evaluateOnCallFrameParams_deserializer_descriptor_Lambda_716 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraits_optional_f64::Deserialize(
            __state,
            &raw mut (*(__obj as *mut evaluateOnCallFrameParams)).timeout,
        )
    }
}

pub static evaluateOnCallFrameParams_deserializer_descriptor_s_desc: rt::Late<DeserializerDescriptor> =
    rt::Late::zeroed();

pub static evaluateOnCallFrameParams_deserializer_descriptor_s_desc_guard: rt::StaticGuard = rt::StaticGuard::new();

impl DomainDispatcherImpl {
    pub unsafe fn evaluateOnCallFrame(this: *mut Self, dispatchable: *mut Dispatchable) {
        // Prepare input parameters.
        rt::large!(deserializer, DeserializerState);
        {
            rt::temp!(t_2, unique_ptr_DeferredMessage);
            *t_2.p() = DeferredMessage::FromSpan(Dispatchable::Params(dispatchable));
            let this_1 = (*t_2.live()).op_arrow() as *const DeferredMessage;
            ((**(this_1 as *const *const DeferredMessage_vtable)).MakeDeserializer)(deserializer, this_1);
        }
        let _deserializer = rt::guard(deserializer);
        rt::large!(params, evaluateOnCallFrameParams);
        evaluateOnCallFrameParams::ctor(params);
        let _params = rt::guard(params);
        if !DeserializableProtocolObject_evaluateOnCallFrameParams::Deserialize(deserializer, params) {
            DomainDispatcher::ReportInvalidParams(this as *mut DomainDispatcher, dispatchable, deserializer);
            return;
        }
        // Declare output parameters.
        let mut out_result = __Cr_unique_ptr_RemoteObject_46b3c::new_default_delete_RemoteObject_0();
        let _out_result = rt::guard(&raw mut out_result);
        let mut out_exceptionDetails = unique_ptr_ExceptionDetails::new_bd8e();
        let _out_exceptionDetails = rt::guard(&raw mut out_exceptionDetails);
        let mut weak = DomainDispatcher::weakPtr(this as *mut DomainDispatcher);
        let _weak = rt::guard(&raw mut weak);
        let mut response = rt::room!(DispatchResponse);
        {
            rt::temp!(t_3, optional_String16);
            V8DebuggerAgentImpl::evaluateOnCallFrame(
                &raw mut response,
                (*this).m_backend as *mut V8DebuggerAgentImpl,
                &raw const (*params).callFrameId,
                &raw const (*params).expression,
                {
                    optional_String16::ctor(t_3.p(), &raw mut (*params).objectGroup);
                    t_3.live()
                },
                (*params).includeCommandLineAPI,
                (*params).silent,
                (*params).returnByValue,
                (*params).generatePreview,
                (*params).throwOnSideEffect,
                (*params).timeout,
                (*params).scopeNumber,
                &raw mut out_result,
                &raw mut out_exceptionDetails,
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
                ObjectSerializer::AddField_unique_ptr_ExceptionDetails(
                    &raw mut serializer,
                    MakeSpan_17(c"exceptionDetails".as_ptr() as *const [i8; 17]),
                    out_exceptionDetails,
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
pub struct getPossibleBreakpointsParams {
    pub start: unique_ptr_Location,
    pub end: unique_ptr_Location,
    pub restrictToFunction: optional_bool,
}

impl rt::Destroy for getPossibleBreakpointsParams {
    #[inline(always)]
    unsafe fn destroy(this: *mut getPossibleBreakpointsParams) { getPossibleBreakpointsParams::dtor(this) }
}

impl getPossibleBreakpointsParams {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            start: unique_ptr_Location::new_default_delete_Location_0(),
            end: unique_ptr_Location::new_default_delete_Location_0(),
            restrictToFunction: optional_bool::new(),
        }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        unique_ptr_Location::dtor(&raw mut (*this).end);
        unique_ptr_Location::dtor(&raw mut (*this).start);
    }
}

pub static getPossibleBreakpointsParams_deserializer_descriptor_fields: rt::Const<[DeserializerDescriptor_Field; 3]> =
    rt::Const::new([
        DeserializerDescriptor_Field {
            name: span_const_i8 { __data_: c"end".as_ptr(), __size_: 3 },
            is_optional: true,
            deserializer: Some(getPossibleBreakpointsParams_deserializer_descriptor_Lambda_765::__invoke),
        },
        DeserializerDescriptor_Field {
            name: span_const_i8 { __data_: c"restrictToFunction".as_ptr(), __size_: 18 },
            is_optional: true,
            deserializer: Some(getPossibleBreakpointsParams_deserializer_descriptor_Lambda_766::__invoke),
        },
        DeserializerDescriptor_Field {
            name: span_const_i8 { __data_: c"start".as_ptr(), __size_: 5 },
            is_optional: false,
            deserializer: Some(getPossibleBreakpointsParams_deserializer_descriptor_Lambda_767::__invoke),
        },
    ]);

impl getPossibleBreakpointsParams {
    pub unsafe fn deserializer_descriptor() -> *const DeserializerDescriptor {
        if getPossibleBreakpointsParams_deserializer_descriptor_s_desc_guard.begin() {
            DeserializerDescriptor::ctor(
                getPossibleBreakpointsParams_deserializer_descriptor_s_desc.start(),
                getPossibleBreakpointsParams_deserializer_descriptor_fields.p() as *const DeserializerDescriptor_Field,
                size_of::<[DeserializerDescriptor_Field; 3]>() / size_of::<DeserializerDescriptor_Field>(),
            );
            getPossibleBreakpointsParams_deserializer_descriptor_s_desc_guard.end();
        }
        getPossibleBreakpointsParams_deserializer_descriptor_s_desc.p()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct getPossibleBreakpointsParams_deserializer_descriptor_Lambda_765 {
    pub _empty: u8,
}

impl getPossibleBreakpointsParams_deserializer_descriptor_Lambda_765 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraits_unique_ptr_Location::Deserialize(
            __state,
            &raw mut (*(__obj as *mut getPossibleBreakpointsParams)).end,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct getPossibleBreakpointsParams_deserializer_descriptor_Lambda_766 {
    pub _empty: u8,
}

impl getPossibleBreakpointsParams_deserializer_descriptor_Lambda_766 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraits_optional_bool::Deserialize(
            __state,
            &raw mut (*(__obj as *mut getPossibleBreakpointsParams)).restrictToFunction,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct getPossibleBreakpointsParams_deserializer_descriptor_Lambda_767 {
    pub _empty: u8,
}

impl getPossibleBreakpointsParams_deserializer_descriptor_Lambda_767 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraits_unique_ptr_Location::Deserialize(
            __state,
            &raw mut (*(__obj as *mut getPossibleBreakpointsParams)).start,
        )
    }
}

pub static getPossibleBreakpointsParams_deserializer_descriptor_s_desc: rt::Late<DeserializerDescriptor> =
    rt::Late::zeroed();

pub static getPossibleBreakpointsParams_deserializer_descriptor_s_desc_guard: rt::StaticGuard = rt::StaticGuard::new();

impl DomainDispatcherImpl {
    pub unsafe fn getPossibleBreakpoints(this: *mut Self, dispatchable: *mut Dispatchable) {
        // Prepare input parameters.
        rt::large!(deserializer, DeserializerState);
        {
            rt::temp!(t_2, unique_ptr_DeferredMessage);
            *t_2.p() = DeferredMessage::FromSpan(Dispatchable::Params(dispatchable));
            let this_1 = (*t_2.live()).op_arrow() as *const DeferredMessage;
            ((**(this_1 as *const *const DeferredMessage_vtable)).MakeDeserializer)(deserializer, this_1);
        }
        let _deserializer = rt::guard(deserializer);
        let mut params = getPossibleBreakpointsParams::new();
        let _params = rt::guard(&raw mut params);
        if !DeserializableProtocolObject_getPossibleBreakpointsParams::Deserialize(deserializer, &raw mut params) {
            DomainDispatcher::ReportInvalidParams(this as *mut DomainDispatcher, dispatchable, deserializer);
            return;
        }
        // Declare output parameters.
        let mut out_locations = unique_ptr_vector_unique_ptr_BreakLocation::new_be1c();
        let _out_locations = rt::guard(&raw mut out_locations);
        let mut weak = DomainDispatcher::weakPtr(this as *mut DomainDispatcher);
        let _weak = rt::guard(&raw mut weak);
        let mut response = rt::room!(DispatchResponse);
        V8DebuggerAgentImpl::getPossibleBreakpoints(
            &raw mut response,
            (*this).m_backend as *mut V8DebuggerAgentImpl,
            unique_ptr_Location::new(&raw mut params.start),
            unique_ptr_Location::new(&raw mut params.end),
            params.restrictToFunction,
            &raw mut out_locations,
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
                ObjectSerializer::AddField_86eb(
                    &raw mut serializer,
                    MakeSpan_10(c"locations".as_ptr() as *const [i8; 10]),
                    out_locations,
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
pub struct getScriptSourceParams {
    pub scriptId: String16,
}

impl rt::Destroy for getScriptSourceParams {
    #[inline(always)]
    unsafe fn destroy(this: *mut getScriptSourceParams) { getScriptSourceParams::dtor(this) }
}

impl getScriptSourceParams {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) { String16::ctor(&raw mut (*this).scriptId); }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { String16::dtor(&raw mut (*this).scriptId); }
}

pub static getScriptSourceParams_deserializer_descriptor_fields: rt::Const<[DeserializerDescriptor_Field; 1]> =
    rt::Const::new([DeserializerDescriptor_Field {
        name: span_const_i8 { __data_: c"scriptId".as_ptr(), __size_: 8 },
        is_optional: false,
        deserializer: Some(getScriptSourceParams_deserializer_descriptor_Lambda::__invoke),
    }]);

impl getScriptSourceParams {
    pub unsafe fn deserializer_descriptor() -> *const DeserializerDescriptor {
        if getScriptSourceParams_deserializer_descriptor_s_desc_guard.begin() {
            DeserializerDescriptor::ctor(
                getScriptSourceParams_deserializer_descriptor_s_desc.start(),
                getScriptSourceParams_deserializer_descriptor_fields.p() as *const DeserializerDescriptor_Field,
                size_of::<[DeserializerDescriptor_Field; 1]>() / size_of::<DeserializerDescriptor_Field>(),
            );
            getScriptSourceParams_deserializer_descriptor_s_desc_guard.end();
        }
        getScriptSourceParams_deserializer_descriptor_s_desc.p()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct getScriptSourceParams_deserializer_descriptor_Lambda {
    pub _empty: u8,
}

impl getScriptSourceParams_deserializer_descriptor_Lambda {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraits_String16::Deserialize(__state, &raw mut (*(__obj as *mut getScriptSourceParams)).scriptId)
    }
}

pub static getScriptSourceParams_deserializer_descriptor_s_desc: rt::Late<DeserializerDescriptor> = rt::Late::zeroed();

pub static getScriptSourceParams_deserializer_descriptor_s_desc_guard: rt::StaticGuard = rt::StaticGuard::new();

impl DomainDispatcherImpl {
    pub unsafe fn getScriptSource(this: *mut Self, dispatchable: *mut Dispatchable) {
        // Prepare input parameters.
        rt::large!(deserializer, DeserializerState);
        {
            rt::temp!(t_2, unique_ptr_DeferredMessage);
            *t_2.p() = DeferredMessage::FromSpan(Dispatchable::Params(dispatchable));
            let this_1 = (*t_2.live()).op_arrow() as *const DeferredMessage;
            ((**(this_1 as *const *const DeferredMessage_vtable)).MakeDeserializer)(deserializer, this_1);
        }
        let _deserializer = rt::guard(deserializer);
        let mut params = rt::room!(getScriptSourceParams);
        getScriptSourceParams::ctor(&raw mut params);
        let _params = rt::guard(&raw mut params);
        if !DeserializableProtocolObject_getScriptSourceParams::Deserialize(deserializer, &raw mut params) {
            DomainDispatcher::ReportInvalidParams(this as *mut DomainDispatcher, dispatchable, deserializer);
            return;
        }
        // Declare output parameters.
        let mut out_scriptSource = rt::room!(String16);
        String16::ctor(&raw mut out_scriptSource);
        let _out_scriptSource = rt::guard(&raw mut out_scriptSource);
        let mut out_bytecode = optional_Binary::new();
        let _out_bytecode = rt::guard(&raw mut out_bytecode);
        let mut weak = DomainDispatcher::weakPtr(this as *mut DomainDispatcher);
        let _weak = rt::guard(&raw mut weak);
        let mut response = rt::room!(DispatchResponse);
        V8DebuggerAgentImpl::getScriptSource(
            &raw mut response,
            (*this).m_backend as *mut V8DebuggerAgentImpl,
            &raw const params.scriptId,
            &raw mut out_scriptSource,
            &raw mut out_bytecode,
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
                    MakeSpan_13(c"scriptSource".as_ptr() as *const [i8; 13]),
                    &raw const out_scriptSource,
                );
                ObjectSerializer::AddField_optional_Binary(
                    &raw mut serializer,
                    MakeSpan_9(c"bytecode".as_ptr() as *const [i8; 9]),
                    &raw const out_bytecode,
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
pub struct disassembleWasmModuleParams {
    pub scriptId: String16,
}

impl rt::Destroy for disassembleWasmModuleParams {
    #[inline(always)]
    unsafe fn destroy(this: *mut disassembleWasmModuleParams) { disassembleWasmModuleParams::dtor(this) }
}

impl disassembleWasmModuleParams {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) { String16::ctor(&raw mut (*this).scriptId); }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { String16::dtor(&raw mut (*this).scriptId); }
}

pub static disassembleWasmModuleParams_deserializer_descriptor_fields: rt::Const<[DeserializerDescriptor_Field; 1]> =
    rt::Const::new([DeserializerDescriptor_Field {
        name: span_const_i8 { __data_: c"scriptId".as_ptr(), __size_: 8 },
        is_optional: false,
        deserializer: Some(disassembleWasmModuleParams_deserializer_descriptor_Lambda::__invoke),
    }]);

impl disassembleWasmModuleParams {
    pub unsafe fn deserializer_descriptor() -> *const DeserializerDescriptor {
        if disassembleWasmModuleParams_deserializer_descriptor_s_desc_guard.begin() {
            DeserializerDescriptor::ctor(
                disassembleWasmModuleParams_deserializer_descriptor_s_desc.start(),
                disassembleWasmModuleParams_deserializer_descriptor_fields.p() as *const DeserializerDescriptor_Field,
                size_of::<[DeserializerDescriptor_Field; 1]>() / size_of::<DeserializerDescriptor_Field>(),
            );
            disassembleWasmModuleParams_deserializer_descriptor_s_desc_guard.end();
        }
        disassembleWasmModuleParams_deserializer_descriptor_s_desc.p()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct disassembleWasmModuleParams_deserializer_descriptor_Lambda {
    pub _empty: u8,
}

impl disassembleWasmModuleParams_deserializer_descriptor_Lambda {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraits_String16::Deserialize(
            __state,
            &raw mut (*(__obj as *mut disassembleWasmModuleParams)).scriptId,
        )
    }
}

pub static disassembleWasmModuleParams_deserializer_descriptor_s_desc: rt::Late<DeserializerDescriptor> =
    rt::Late::zeroed();

pub static disassembleWasmModuleParams_deserializer_descriptor_s_desc_guard: rt::StaticGuard = rt::StaticGuard::new();

impl DomainDispatcherImpl {
    pub unsafe fn disassembleWasmModule(this: *mut Self, dispatchable: *mut Dispatchable) {
        // Prepare input parameters.
        rt::large!(deserializer, DeserializerState);
        {
            rt::temp!(t_2, unique_ptr_DeferredMessage);
            *t_2.p() = DeferredMessage::FromSpan(Dispatchable::Params(dispatchable));
            let this_1 = (*t_2.live()).op_arrow() as *const DeferredMessage;
            ((**(this_1 as *const *const DeferredMessage_vtable)).MakeDeserializer)(deserializer, this_1);
        }
        let _deserializer = rt::guard(deserializer);
        let mut params = rt::room!(disassembleWasmModuleParams);
        disassembleWasmModuleParams::ctor(&raw mut params);
        let _params = rt::guard(&raw mut params);
        if !DeserializableProtocolObject_disassembleWasmModuleParams::Deserialize(deserializer, &raw mut params) {
            DomainDispatcher::ReportInvalidParams(this as *mut DomainDispatcher, dispatchable, deserializer);
            return;
        }
        // Declare output parameters.
        let mut out_streamId = optional_String16::new();
        let _out_streamId = rt::guard(&raw mut out_streamId);
        let mut out_totalNumberOfLines: i32 = 0;
        let mut out_functionBodyOffsets = unique_ptr_vector_i32::new_default_delete_vector_i32_0();
        let _out_functionBodyOffsets = rt::guard(&raw mut out_functionBodyOffsets);
        let mut out_chunk = unique_ptr_WasmDisassemblyChunk::new_c700();
        let _out_chunk = rt::guard(&raw mut out_chunk);
        let mut weak = DomainDispatcher::weakPtr(this as *mut DomainDispatcher);
        let _weak = rt::guard(&raw mut weak);
        let mut response = rt::room!(DispatchResponse);
        V8DebuggerAgentImpl::disassembleWasmModule(
            &raw mut response,
            (*this).m_backend as *mut V8DebuggerAgentImpl,
            &raw const params.scriptId,
            &raw mut out_streamId,
            &raw mut out_totalNumberOfLines,
            &raw mut out_functionBodyOffsets,
            &raw mut out_chunk,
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
                ObjectSerializer::AddField_optional_String16(
                    &raw mut serializer,
                    MakeSpan_9(c"streamId".as_ptr() as *const [i8; 9]),
                    &raw const out_streamId,
                );
                ObjectSerializer::AddField_i32(
                    &raw mut serializer,
                    MakeSpan_19(c"totalNumberOfLines".as_ptr() as *const [i8; 19]),
                    &raw const out_totalNumberOfLines,
                );
                ObjectSerializer::AddField_unique_ptr_vector_i32(
                    &raw mut serializer,
                    MakeSpan_20(c"functionBodyOffsets".as_ptr() as *const [i8; 20]),
                    out_functionBodyOffsets,
                );
                ObjectSerializer::AddField_unique_ptr_WasmDisassemblyChunk(
                    &raw mut serializer,
                    MakeSpan_6(c"chunk".as_ptr() as *const [i8; 6]),
                    out_chunk,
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
pub struct nextWasmDisassemblyChunkParams {
    pub streamId: String16,
}

impl rt::Destroy for nextWasmDisassemblyChunkParams {
    #[inline(always)]
    unsafe fn destroy(this: *mut nextWasmDisassemblyChunkParams) { nextWasmDisassemblyChunkParams::dtor(this) }
}

impl nextWasmDisassemblyChunkParams {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) { String16::ctor(&raw mut (*this).streamId); }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { String16::dtor(&raw mut (*this).streamId); }
}

pub static nextWasmDisassemblyChunkParams_deserializer_descriptor_fields: rt::Const<[DeserializerDescriptor_Field; 1]> =
    rt::Const::new([DeserializerDescriptor_Field {
        name: span_const_i8 { __data_: c"streamId".as_ptr(), __size_: 8 },
        is_optional: false,
        deserializer: Some(nextWasmDisassemblyChunkParams_deserializer_descriptor_Lambda::__invoke),
    }]);

impl nextWasmDisassemblyChunkParams {
    pub unsafe fn deserializer_descriptor() -> *const DeserializerDescriptor {
        if nextWasmDisassemblyChunkParams_deserializer_descriptor_s_desc_guard.begin() {
            DeserializerDescriptor::ctor(
                nextWasmDisassemblyChunkParams_deserializer_descriptor_s_desc.start(),
                nextWasmDisassemblyChunkParams_deserializer_descriptor_fields.p()
                    as *const DeserializerDescriptor_Field,
                size_of::<[DeserializerDescriptor_Field; 1]>() / size_of::<DeserializerDescriptor_Field>(),
            );
            nextWasmDisassemblyChunkParams_deserializer_descriptor_s_desc_guard.end();
        }
        nextWasmDisassemblyChunkParams_deserializer_descriptor_s_desc.p()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct nextWasmDisassemblyChunkParams_deserializer_descriptor_Lambda {
    pub _empty: u8,
}

impl nextWasmDisassemblyChunkParams_deserializer_descriptor_Lambda {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraits_String16::Deserialize(
            __state,
            &raw mut (*(__obj as *mut nextWasmDisassemblyChunkParams)).streamId,
        )
    }
}

pub static nextWasmDisassemblyChunkParams_deserializer_descriptor_s_desc: rt::Late<DeserializerDescriptor> =
    rt::Late::zeroed();

pub static nextWasmDisassemblyChunkParams_deserializer_descriptor_s_desc_guard: rt::StaticGuard =
    rt::StaticGuard::new();

impl DomainDispatcherImpl {
    pub unsafe fn nextWasmDisassemblyChunk(this: *mut Self, dispatchable: *mut Dispatchable) {
        // Prepare input parameters.
        rt::large!(deserializer, DeserializerState);
        {
            rt::temp!(t_2, unique_ptr_DeferredMessage);
            *t_2.p() = DeferredMessage::FromSpan(Dispatchable::Params(dispatchable));
            let this_1 = (*t_2.live()).op_arrow() as *const DeferredMessage;
            ((**(this_1 as *const *const DeferredMessage_vtable)).MakeDeserializer)(deserializer, this_1);
        }
        let _deserializer = rt::guard(deserializer);
        let mut params = rt::room!(nextWasmDisassemblyChunkParams);
        nextWasmDisassemblyChunkParams::ctor(&raw mut params);
        let _params = rt::guard(&raw mut params);
        if !DeserializableProtocolObject_nextWasmDisassemblyChunkParams::Deserialize(deserializer, &raw mut params) {
            DomainDispatcher::ReportInvalidParams(this as *mut DomainDispatcher, dispatchable, deserializer);
            return;
        }
        // Declare output parameters.
        let mut out_chunk = unique_ptr_WasmDisassemblyChunk::new_c700();
        let _out_chunk = rt::guard(&raw mut out_chunk);
        let mut weak = DomainDispatcher::weakPtr(this as *mut DomainDispatcher);
        let _weak = rt::guard(&raw mut weak);
        let mut response = rt::room!(DispatchResponse);
        V8DebuggerAgentImpl::nextWasmDisassemblyChunk(
            &raw mut response,
            (*this).m_backend as *mut V8DebuggerAgentImpl,
            &raw const params.streamId,
            &raw mut out_chunk,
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
                ObjectSerializer::AddField_unique_ptr_WasmDisassemblyChunk(
                    &raw mut serializer,
                    MakeSpan_6(c"chunk".as_ptr() as *const [i8; 6]),
                    out_chunk,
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
pub struct getWasmBytecodeParams {
    pub scriptId: String16,
}

impl rt::Destroy for getWasmBytecodeParams {
    #[inline(always)]
    unsafe fn destroy(this: *mut getWasmBytecodeParams) { getWasmBytecodeParams::dtor(this) }
}

impl getWasmBytecodeParams {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) { String16::ctor(&raw mut (*this).scriptId); }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { String16::dtor(&raw mut (*this).scriptId); }
}

pub static getWasmBytecodeParams_deserializer_descriptor_fields: rt::Const<[DeserializerDescriptor_Field; 1]> =
    rt::Const::new([DeserializerDescriptor_Field {
        name: span_const_i8 { __data_: c"scriptId".as_ptr(), __size_: 8 },
        is_optional: false,
        deserializer: Some(getWasmBytecodeParams_deserializer_descriptor_Lambda::__invoke),
    }]);

impl getWasmBytecodeParams {
    pub unsafe fn deserializer_descriptor() -> *const DeserializerDescriptor {
        if getWasmBytecodeParams_deserializer_descriptor_s_desc_guard.begin() {
            DeserializerDescriptor::ctor(
                getWasmBytecodeParams_deserializer_descriptor_s_desc.start(),
                getWasmBytecodeParams_deserializer_descriptor_fields.p() as *const DeserializerDescriptor_Field,
                size_of::<[DeserializerDescriptor_Field; 1]>() / size_of::<DeserializerDescriptor_Field>(),
            );
            getWasmBytecodeParams_deserializer_descriptor_s_desc_guard.end();
        }
        getWasmBytecodeParams_deserializer_descriptor_s_desc.p()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct getWasmBytecodeParams_deserializer_descriptor_Lambda {
    pub _empty: u8,
}

impl getWasmBytecodeParams_deserializer_descriptor_Lambda {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraits_String16::Deserialize(__state, &raw mut (*(__obj as *mut getWasmBytecodeParams)).scriptId)
    }
}

pub static getWasmBytecodeParams_deserializer_descriptor_s_desc: rt::Late<DeserializerDescriptor> = rt::Late::zeroed();

pub static getWasmBytecodeParams_deserializer_descriptor_s_desc_guard: rt::StaticGuard = rt::StaticGuard::new();

impl DomainDispatcherImpl {
    pub unsafe fn getWasmBytecode(this: *mut Self, dispatchable: *mut Dispatchable) {
        // Prepare input parameters.
        rt::large!(deserializer, DeserializerState);
        {
            rt::temp!(t_2, unique_ptr_DeferredMessage);
            *t_2.p() = DeferredMessage::FromSpan(Dispatchable::Params(dispatchable));
            let this_1 = (*t_2.live()).op_arrow() as *const DeferredMessage;
            ((**(this_1 as *const *const DeferredMessage_vtable)).MakeDeserializer)(deserializer, this_1);
        }
        let _deserializer = rt::guard(deserializer);
        let mut params = rt::room!(getWasmBytecodeParams);
        getWasmBytecodeParams::ctor(&raw mut params);
        let _params = rt::guard(&raw mut params);
        if !DeserializableProtocolObject_getWasmBytecodeParams::Deserialize(deserializer, &raw mut params) {
            DomainDispatcher::ReportInvalidParams(this as *mut DomainDispatcher, dispatchable, deserializer);
            return;
        }
        // Declare output parameters.
        let mut out_bytecode = Binary::new();
        let _out_bytecode = rt::guard(&raw mut out_bytecode);
        let mut weak = DomainDispatcher::weakPtr(this as *mut DomainDispatcher);
        let _weak = rt::guard(&raw mut weak);
        let mut response = rt::room!(DispatchResponse);
        V8DebuggerAgentImpl::getWasmBytecode(
            &raw mut response,
            (*this).m_backend as *mut V8DebuggerAgentImpl,
            &raw const params.scriptId,
            &raw mut out_bytecode,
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
                ObjectSerializer::AddField_Binary(
                    &raw mut serializer,
                    MakeSpan_9(c"bytecode".as_ptr() as *const [i8; 9]),
                    &raw const out_bytecode,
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
pub struct getStackTraceParams {
    pub stackTraceId: __Cr_unique_ptr_StackTraceId_8b5b0,
}

impl rt::Destroy for getStackTraceParams {
    #[inline(always)]
    unsafe fn destroy(this: *mut getStackTraceParams) { getStackTraceParams::dtor(this) }
}

impl getStackTraceParams {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { stackTraceId: __Cr_unique_ptr_StackTraceId_8b5b0::new_default_delete_StackTraceId_0() }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_unique_ptr_StackTraceId_8b5b0::dtor(&raw mut (*this).stackTraceId); }
}

pub static getStackTraceParams_deserializer_descriptor_fields: rt::Const<[DeserializerDescriptor_Field; 1]> =
    rt::Const::new([DeserializerDescriptor_Field {
        name: span_const_i8 { __data_: c"stackTraceId".as_ptr(), __size_: 12 },
        is_optional: false,
        deserializer: Some(getStackTraceParams_deserializer_descriptor_Lambda::__invoke),
    }]);

impl getStackTraceParams {
    pub unsafe fn deserializer_descriptor() -> *const DeserializerDescriptor {
        if getStackTraceParams_deserializer_descriptor_s_desc_guard.begin() {
            DeserializerDescriptor::ctor(
                getStackTraceParams_deserializer_descriptor_s_desc.start(),
                getStackTraceParams_deserializer_descriptor_fields.p() as *const DeserializerDescriptor_Field,
                size_of::<[DeserializerDescriptor_Field; 1]>() / size_of::<DeserializerDescriptor_Field>(),
            );
            getStackTraceParams_deserializer_descriptor_s_desc_guard.end();
        }
        getStackTraceParams_deserializer_descriptor_s_desc.p()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct getStackTraceParams_deserializer_descriptor_Lambda {
    pub _empty: u8,
}

impl getStackTraceParams_deserializer_descriptor_Lambda {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraits_unique_ptr_StackTraceId::Deserialize(
            __state,
            &raw mut (*(__obj as *mut getStackTraceParams)).stackTraceId,
        )
    }
}

pub static getStackTraceParams_deserializer_descriptor_s_desc: rt::Late<DeserializerDescriptor> = rt::Late::zeroed();

pub static getStackTraceParams_deserializer_descriptor_s_desc_guard: rt::StaticGuard = rt::StaticGuard::new();

impl DomainDispatcherImpl {
    pub unsafe fn getStackTrace(this: *mut Self, dispatchable: *mut Dispatchable) {
        // Prepare input parameters.
        rt::large!(deserializer, DeserializerState);
        {
            rt::temp!(t_2, unique_ptr_DeferredMessage);
            *t_2.p() = DeferredMessage::FromSpan(Dispatchable::Params(dispatchable));
            let this_1 = (*t_2.live()).op_arrow() as *const DeferredMessage;
            ((**(this_1 as *const *const DeferredMessage_vtable)).MakeDeserializer)(deserializer, this_1);
        }
        let _deserializer = rt::guard(deserializer);
        let mut params = getStackTraceParams::new();
        let _params = rt::guard(&raw mut params);
        if !DeserializableProtocolObject_getStackTraceParams::Deserialize(deserializer, &raw mut params) {
            DomainDispatcher::ReportInvalidParams(this as *mut DomainDispatcher, dispatchable, deserializer);
            return;
        }
        // Declare output parameters.
        let mut out_stackTrace = __Cr_unique_ptr_StackTrace_d8333::new_default_delete_StackTrace_0();
        let _out_stackTrace = rt::guard(&raw mut out_stackTrace);
        let mut weak = DomainDispatcher::weakPtr(this as *mut DomainDispatcher);
        let _weak = rt::guard(&raw mut weak);
        let mut response = rt::room!(DispatchResponse);
        V8DebuggerAgentImpl::getStackTrace(
            &raw mut response,
            (*this).m_backend as *mut V8DebuggerAgentImpl,
            __Cr_unique_ptr_StackTraceId_8b5b0::new(&raw mut params.stackTraceId),
            &raw mut out_stackTrace,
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
                ObjectSerializer::AddField_unique_ptr_StackTrace(
                    &raw mut serializer,
                    MakeSpan_11(c"stackTrace".as_ptr() as *const [i8; 11]),
                    out_stackTrace,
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

    pub unsafe fn pause(this: *mut Self, dispatchable: *mut Dispatchable) {
        let mut weak = DomainDispatcher::weakPtr(this as *mut DomainDispatcher);
        let _weak = rt::guard(&raw mut weak);
        let mut response = rt::room!(DispatchResponse);
        V8DebuggerAgentImpl::pause(&raw mut response, (*this).m_backend as *mut V8DebuggerAgentImpl);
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
pub struct pauseOnAsyncCallParams {
    pub parentStackTraceId: __Cr_unique_ptr_StackTraceId_8b5b0,
}

impl rt::Destroy for pauseOnAsyncCallParams {
    #[inline(always)]
    unsafe fn destroy(this: *mut pauseOnAsyncCallParams) { pauseOnAsyncCallParams::dtor(this) }
}

impl pauseOnAsyncCallParams {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { parentStackTraceId: __Cr_unique_ptr_StackTraceId_8b5b0::new_default_delete_StackTraceId_0() }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __Cr_unique_ptr_StackTraceId_8b5b0::dtor(&raw mut (*this).parentStackTraceId);
    }
}

pub static pauseOnAsyncCallParams_deserializer_descriptor_fields: rt::Const<[DeserializerDescriptor_Field; 1]> =
    rt::Const::new([DeserializerDescriptor_Field {
        name: span_const_i8 { __data_: c"parentStackTraceId".as_ptr(), __size_: 18 },
        is_optional: false,
        deserializer: Some(pauseOnAsyncCallParams_deserializer_descriptor_Lambda::__invoke),
    }]);

impl pauseOnAsyncCallParams {
    pub unsafe fn deserializer_descriptor() -> *const DeserializerDescriptor {
        if pauseOnAsyncCallParams_deserializer_descriptor_s_desc_guard.begin() {
            DeserializerDescriptor::ctor(
                pauseOnAsyncCallParams_deserializer_descriptor_s_desc.start(),
                pauseOnAsyncCallParams_deserializer_descriptor_fields.p() as *const DeserializerDescriptor_Field,
                size_of::<[DeserializerDescriptor_Field; 1]>() / size_of::<DeserializerDescriptor_Field>(),
            );
            pauseOnAsyncCallParams_deserializer_descriptor_s_desc_guard.end();
        }
        pauseOnAsyncCallParams_deserializer_descriptor_s_desc.p()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pauseOnAsyncCallParams_deserializer_descriptor_Lambda {
    pub _empty: u8,
}

impl pauseOnAsyncCallParams_deserializer_descriptor_Lambda {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraits_unique_ptr_StackTraceId::Deserialize(
            __state,
            &raw mut (*(__obj as *mut pauseOnAsyncCallParams)).parentStackTraceId,
        )
    }
}

pub static pauseOnAsyncCallParams_deserializer_descriptor_s_desc: rt::Late<DeserializerDescriptor> = rt::Late::zeroed();

pub static pauseOnAsyncCallParams_deserializer_descriptor_s_desc_guard: rt::StaticGuard = rt::StaticGuard::new();

impl DomainDispatcherImpl {
    pub unsafe fn pauseOnAsyncCall(this: *mut Self, dispatchable: *mut Dispatchable) {
        // Prepare input parameters.
        rt::large!(deserializer, DeserializerState);
        {
            rt::temp!(t_2, unique_ptr_DeferredMessage);
            *t_2.p() = DeferredMessage::FromSpan(Dispatchable::Params(dispatchable));
            let this_1 = (*t_2.live()).op_arrow() as *const DeferredMessage;
            ((**(this_1 as *const *const DeferredMessage_vtable)).MakeDeserializer)(deserializer, this_1);
        }
        let _deserializer = rt::guard(deserializer);
        let mut params = pauseOnAsyncCallParams::new();
        let _params = rt::guard(&raw mut params);
        if !DeserializableProtocolObject_pauseOnAsyncCallParams::Deserialize(deserializer, &raw mut params) {
            DomainDispatcher::ReportInvalidParams(this as *mut DomainDispatcher, dispatchable, deserializer);
            return;
        }
        let mut weak = DomainDispatcher::weakPtr(this as *mut DomainDispatcher);
        let _weak = rt::guard(&raw mut weak);
        let mut response = rt::room!(DispatchResponse);
        V8DebuggerAgentImpl::pauseOnAsyncCall(
            &raw mut response,
            (*this).m_backend as *mut V8DebuggerAgentImpl,
            __Cr_unique_ptr_StackTraceId_8b5b0::new(&raw mut params.parentStackTraceId),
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
pub struct removeBreakpointParams {
    pub breakpointId: String16,
}

impl rt::Destroy for removeBreakpointParams {
    #[inline(always)]
    unsafe fn destroy(this: *mut removeBreakpointParams) { removeBreakpointParams::dtor(this) }
}

impl removeBreakpointParams {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) { String16::ctor(&raw mut (*this).breakpointId); }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { String16::dtor(&raw mut (*this).breakpointId); }
}

pub static removeBreakpointParams_deserializer_descriptor_fields: rt::Const<[DeserializerDescriptor_Field; 1]> =
    rt::Const::new([DeserializerDescriptor_Field {
        name: span_const_i8 { __data_: c"breakpointId".as_ptr(), __size_: 12 },
        is_optional: false,
        deserializer: Some(removeBreakpointParams_deserializer_descriptor_Lambda::__invoke),
    }]);

impl removeBreakpointParams {
    pub unsafe fn deserializer_descriptor() -> *const DeserializerDescriptor {
        if removeBreakpointParams_deserializer_descriptor_s_desc_guard.begin() {
            DeserializerDescriptor::ctor(
                removeBreakpointParams_deserializer_descriptor_s_desc.start(),
                removeBreakpointParams_deserializer_descriptor_fields.p() as *const DeserializerDescriptor_Field,
                size_of::<[DeserializerDescriptor_Field; 1]>() / size_of::<DeserializerDescriptor_Field>(),
            );
            removeBreakpointParams_deserializer_descriptor_s_desc_guard.end();
        }
        removeBreakpointParams_deserializer_descriptor_s_desc.p()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct removeBreakpointParams_deserializer_descriptor_Lambda {
    pub _empty: u8,
}

impl removeBreakpointParams_deserializer_descriptor_Lambda {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraits_String16::Deserialize(
            __state,
            &raw mut (*(__obj as *mut removeBreakpointParams)).breakpointId,
        )
    }
}

pub static removeBreakpointParams_deserializer_descriptor_s_desc: rt::Late<DeserializerDescriptor> = rt::Late::zeroed();

pub static removeBreakpointParams_deserializer_descriptor_s_desc_guard: rt::StaticGuard = rt::StaticGuard::new();

impl DomainDispatcherImpl {
    pub unsafe fn removeBreakpoint(this: *mut Self, dispatchable: *mut Dispatchable) {
        // Prepare input parameters.
        rt::large!(deserializer, DeserializerState);
        {
            rt::temp!(t_2, unique_ptr_DeferredMessage);
            *t_2.p() = DeferredMessage::FromSpan(Dispatchable::Params(dispatchable));
            let this_1 = (*t_2.live()).op_arrow() as *const DeferredMessage;
            ((**(this_1 as *const *const DeferredMessage_vtable)).MakeDeserializer)(deserializer, this_1);
        }
        let _deserializer = rt::guard(deserializer);
        let mut params = rt::room!(removeBreakpointParams);
        removeBreakpointParams::ctor(&raw mut params);
        let _params = rt::guard(&raw mut params);
        if !DeserializableProtocolObject_removeBreakpointParams::Deserialize(deserializer, &raw mut params) {
            DomainDispatcher::ReportInvalidParams(this as *mut DomainDispatcher, dispatchable, deserializer);
            return;
        }
        let mut weak = DomainDispatcher::weakPtr(this as *mut DomainDispatcher);
        let _weak = rt::guard(&raw mut weak);
        let mut response = rt::room!(DispatchResponse);
        V8DebuggerAgentImpl::removeBreakpoint(
            &raw mut response,
            (*this).m_backend as *mut V8DebuggerAgentImpl,
            &raw const params.breakpointId,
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
pub struct restartFrameParams {
    pub callFrameId: String16,
    pub mode: optional_String16,
}

impl rt::Destroy for restartFrameParams {
    #[inline(always)]
    unsafe fn destroy(this: *mut restartFrameParams) { restartFrameParams::dtor(this) }
}

impl restartFrameParams {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        String16::ctor(&raw mut (*this).callFrameId);
        (*this).mode = optional_String16::new();
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        optional_String16::dtor(&raw mut (*this).mode);
        String16::dtor(&raw mut (*this).callFrameId);
    }
}

pub static restartFrameParams_deserializer_descriptor_fields: rt::Const<[DeserializerDescriptor_Field; 2]> =
    rt::Const::new([
        DeserializerDescriptor_Field {
            name: span_const_i8 { __data_: c"callFrameId".as_ptr(), __size_: 11 },
            is_optional: false,
            deserializer: Some(restartFrameParams_deserializer_descriptor_Lambda_1134::__invoke),
        },
        DeserializerDescriptor_Field {
            name: span_const_i8 { __data_: c"mode".as_ptr(), __size_: 4 },
            is_optional: true,
            deserializer: Some(restartFrameParams_deserializer_descriptor_Lambda_1135::__invoke),
        },
    ]);

impl restartFrameParams {
    pub unsafe fn deserializer_descriptor() -> *const DeserializerDescriptor {
        if restartFrameParams_deserializer_descriptor_s_desc_guard.begin() {
            DeserializerDescriptor::ctor(
                restartFrameParams_deserializer_descriptor_s_desc.start(),
                restartFrameParams_deserializer_descriptor_fields.p() as *const DeserializerDescriptor_Field,
                size_of::<[DeserializerDescriptor_Field; 2]>() / size_of::<DeserializerDescriptor_Field>(),
            );
            restartFrameParams_deserializer_descriptor_s_desc_guard.end();
        }
        restartFrameParams_deserializer_descriptor_s_desc.p()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct restartFrameParams_deserializer_descriptor_Lambda_1134 {
    pub _empty: u8,
}

impl restartFrameParams_deserializer_descriptor_Lambda_1134 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraits_String16::Deserialize(__state, &raw mut (*(__obj as *mut restartFrameParams)).callFrameId)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct restartFrameParams_deserializer_descriptor_Lambda_1135 {
    pub _empty: u8,
}

impl restartFrameParams_deserializer_descriptor_Lambda_1135 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraits_optional_String16::Deserialize(__state, &raw mut (*(__obj as *mut restartFrameParams)).mode)
    }
}

pub static restartFrameParams_deserializer_descriptor_s_desc: rt::Late<DeserializerDescriptor> = rt::Late::zeroed();

pub static restartFrameParams_deserializer_descriptor_s_desc_guard: rt::StaticGuard = rt::StaticGuard::new();

impl DomainDispatcherImpl {
    pub unsafe fn restartFrame(this: *mut Self, dispatchable: *mut Dispatchable) {
        // Prepare input parameters.
        rt::large!(deserializer, DeserializerState);
        {
            rt::temp!(t_2, unique_ptr_DeferredMessage);
            *t_2.p() = DeferredMessage::FromSpan(Dispatchable::Params(dispatchable));
            let this_1 = (*t_2.live()).op_arrow() as *const DeferredMessage;
            ((**(this_1 as *const *const DeferredMessage_vtable)).MakeDeserializer)(deserializer, this_1);
        }
        let _deserializer = rt::guard(deserializer);
        let mut params = rt::room!(restartFrameParams);
        restartFrameParams::ctor(&raw mut params);
        let _params = rt::guard(&raw mut params);
        if !DeserializableProtocolObject_restartFrameParams::Deserialize(deserializer, &raw mut params) {
            DomainDispatcher::ReportInvalidParams(this as *mut DomainDispatcher, dispatchable, deserializer);
            return;
        }
        // Declare output parameters.
        let mut out_callFrames = __Cr_unique_ptr_vector_unique_ptr_CallFrame_9e100::new_1018();
        let _out_callFrames = rt::guard(&raw mut out_callFrames);
        let mut out_asyncStackTrace = __Cr_unique_ptr_StackTrace_d8333::new_default_delete_StackTrace_0();
        let _out_asyncStackTrace = rt::guard(&raw mut out_asyncStackTrace);
        let mut out_asyncStackTraceId = __Cr_unique_ptr_StackTraceId_8b5b0::new_default_delete_StackTraceId_0();
        let _out_asyncStackTraceId = rt::guard(&raw mut out_asyncStackTraceId);
        let mut weak = DomainDispatcher::weakPtr(this as *mut DomainDispatcher);
        let _weak = rt::guard(&raw mut weak);
        let mut response = rt::room!(DispatchResponse);
        {
            rt::temp!(t_3, optional_String16);
            V8DebuggerAgentImpl::restartFrame(
                &raw mut response,
                (*this).m_backend as *mut V8DebuggerAgentImpl,
                &raw const params.callFrameId,
                {
                    optional_String16::ctor(t_3.p(), &raw mut params.mode);
                    t_3.live()
                },
                &raw mut out_callFrames,
                &raw mut out_asyncStackTrace,
                &raw mut out_asyncStackTraceId,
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
                ObjectSerializer::AddField_c5ef(
                    &raw mut serializer,
                    MakeSpan_11(c"callFrames".as_ptr() as *const [i8; 11]),
                    out_callFrames,
                );
                ObjectSerializer::AddField_unique_ptr_StackTrace(
                    &raw mut serializer,
                    MakeSpan_16(c"asyncStackTrace".as_ptr() as *const [i8; 16]),
                    out_asyncStackTrace,
                );
                ObjectSerializer::AddField_unique_ptr_StackTraceId(
                    &raw mut serializer,
                    MakeSpan_18(c"asyncStackTraceId".as_ptr() as *const [i8; 18]),
                    out_asyncStackTraceId,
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
pub struct resumeParams {
    pub terminateOnResume: optional_bool,
}

impl resumeParams {
    #[inline]
    pub unsafe fn new() -> Self { Self { terminateOnResume: optional_bool::new() } }
}

pub static resumeParams_deserializer_descriptor_fields: rt::Const<[DeserializerDescriptor_Field; 1]> =
    rt::Const::new([DeserializerDescriptor_Field {
        name: span_const_i8 { __data_: c"terminateOnResume".as_ptr(), __size_: 17 },
        is_optional: true,
        deserializer: Some(resumeParams_deserializer_descriptor_Lambda::__invoke),
    }]);

impl resumeParams {
    pub unsafe fn deserializer_descriptor() -> *const DeserializerDescriptor {
        if resumeParams_deserializer_descriptor_s_desc_guard.begin() {
            DeserializerDescriptor::ctor(
                resumeParams_deserializer_descriptor_s_desc.start(),
                resumeParams_deserializer_descriptor_fields.p() as *const DeserializerDescriptor_Field,
                size_of::<[DeserializerDescriptor_Field; 1]>() / size_of::<DeserializerDescriptor_Field>(),
            );
            resumeParams_deserializer_descriptor_s_desc_guard.end();
        }
        resumeParams_deserializer_descriptor_s_desc.p()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct resumeParams_deserializer_descriptor_Lambda {
    pub _empty: u8,
}

impl resumeParams_deserializer_descriptor_Lambda {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraits_optional_bool::Deserialize(
            __state,
            &raw mut (*(__obj as *mut resumeParams)).terminateOnResume,
        )
    }
}

pub static resumeParams_deserializer_descriptor_s_desc: rt::Late<DeserializerDescriptor> = rt::Late::zeroed();

pub static resumeParams_deserializer_descriptor_s_desc_guard: rt::StaticGuard = rt::StaticGuard::new();

impl DomainDispatcherImpl {
    pub unsafe fn resume(this: *mut Self, dispatchable: *mut Dispatchable) {
        // Prepare input parameters.
        rt::large!(deserializer, DeserializerState);
        {
            rt::temp!(t_2, unique_ptr_DeferredMessage);
            *t_2.p() = DeferredMessage::FromSpan(Dispatchable::Params(dispatchable));
            let this_1 = (*t_2.live()).op_arrow() as *const DeferredMessage;
            ((**(this_1 as *const *const DeferredMessage_vtable)).MakeDeserializer)(deserializer, this_1);
        }
        let _deserializer = rt::guard(deserializer);
        let mut params = resumeParams::new();
        if !DeserializableProtocolObject_resumeParams::Deserialize(deserializer, &raw mut params) {
            DomainDispatcher::ReportInvalidParams(this as *mut DomainDispatcher, dispatchable, deserializer);
            return;
        }
        let mut weak = DomainDispatcher::weakPtr(this as *mut DomainDispatcher);
        let _weak = rt::guard(&raw mut weak);
        let mut response = rt::room!(DispatchResponse);
        V8DebuggerAgentImpl::resume(
            &raw mut response,
            (*this).m_backend as *mut V8DebuggerAgentImpl,
            params.terminateOnResume,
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
pub struct searchInContentParams {
    pub scriptId: String16,
    pub query: String16,
    pub caseSensitive: optional_bool,
    pub isRegex: optional_bool,
}

impl rt::Destroy for searchInContentParams {
    #[inline(always)]
    unsafe fn destroy(this: *mut searchInContentParams) { searchInContentParams::dtor(this) }
}

impl searchInContentParams {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        String16::ctor(&raw mut (*this).scriptId);
        String16::ctor(&raw mut (*this).query);
        (*this).caseSensitive = optional_bool::new();
        (*this).isRegex = optional_bool::new();
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        String16::dtor(&raw mut (*this).query);
        String16::dtor(&raw mut (*this).scriptId);
    }
}

pub static searchInContentParams_deserializer_descriptor_fields: rt::Const<[DeserializerDescriptor_Field; 4]> =
    rt::Const::new([
        DeserializerDescriptor_Field {
            name: span_const_i8 { __data_: c"caseSensitive".as_ptr(), __size_: 13 },
            is_optional: true,
            deserializer: Some(searchInContentParams_deserializer_descriptor_Lambda_1221::__invoke),
        },
        DeserializerDescriptor_Field {
            name: span_const_i8 { __data_: c"isRegex".as_ptr(), __size_: 7 },
            is_optional: true,
            deserializer: Some(searchInContentParams_deserializer_descriptor_Lambda_1222::__invoke),
        },
        DeserializerDescriptor_Field {
            name: span_const_i8 { __data_: c"query".as_ptr(), __size_: 5 },
            is_optional: false,
            deserializer: Some(searchInContentParams_deserializer_descriptor_Lambda_1223::__invoke),
        },
        DeserializerDescriptor_Field {
            name: span_const_i8 { __data_: c"scriptId".as_ptr(), __size_: 8 },
            is_optional: false,
            deserializer: Some(searchInContentParams_deserializer_descriptor_Lambda_1224::__invoke),
        },
    ]);

impl searchInContentParams {
    pub unsafe fn deserializer_descriptor() -> *const DeserializerDescriptor {
        if searchInContentParams_deserializer_descriptor_s_desc_guard.begin() {
            DeserializerDescriptor::ctor(
                searchInContentParams_deserializer_descriptor_s_desc.start(),
                searchInContentParams_deserializer_descriptor_fields.p() as *const DeserializerDescriptor_Field,
                size_of::<[DeserializerDescriptor_Field; 4]>() / size_of::<DeserializerDescriptor_Field>(),
            );
            searchInContentParams_deserializer_descriptor_s_desc_guard.end();
        }
        searchInContentParams_deserializer_descriptor_s_desc.p()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct searchInContentParams_deserializer_descriptor_Lambda_1221 {
    pub _empty: u8,
}

impl searchInContentParams_deserializer_descriptor_Lambda_1221 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraits_optional_bool::Deserialize(
            __state,
            &raw mut (*(__obj as *mut searchInContentParams)).caseSensitive,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct searchInContentParams_deserializer_descriptor_Lambda_1222 {
    pub _empty: u8,
}

impl searchInContentParams_deserializer_descriptor_Lambda_1222 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraits_optional_bool::Deserialize(
            __state,
            &raw mut (*(__obj as *mut searchInContentParams)).isRegex,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct searchInContentParams_deserializer_descriptor_Lambda_1223 {
    pub _empty: u8,
}

impl searchInContentParams_deserializer_descriptor_Lambda_1223 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraits_String16::Deserialize(__state, &raw mut (*(__obj as *mut searchInContentParams)).query)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct searchInContentParams_deserializer_descriptor_Lambda_1224 {
    pub _empty: u8,
}

impl searchInContentParams_deserializer_descriptor_Lambda_1224 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraits_String16::Deserialize(__state, &raw mut (*(__obj as *mut searchInContentParams)).scriptId)
    }
}

pub static searchInContentParams_deserializer_descriptor_s_desc: rt::Late<DeserializerDescriptor> = rt::Late::zeroed();

pub static searchInContentParams_deserializer_descriptor_s_desc_guard: rt::StaticGuard = rt::StaticGuard::new();

impl DomainDispatcherImpl {
    pub unsafe fn searchInContent(this: *mut Self, dispatchable: *mut Dispatchable) {
        // Prepare input parameters.
        rt::large!(deserializer, DeserializerState);
        {
            rt::temp!(t_2, unique_ptr_DeferredMessage);
            *t_2.p() = DeferredMessage::FromSpan(Dispatchable::Params(dispatchable));
            let this_1 = (*t_2.live()).op_arrow() as *const DeferredMessage;
            ((**(this_1 as *const *const DeferredMessage_vtable)).MakeDeserializer)(deserializer, this_1);
        }
        let _deserializer = rt::guard(deserializer);
        let mut params = rt::room!(searchInContentParams);
        searchInContentParams::ctor(&raw mut params);
        let _params = rt::guard(&raw mut params);
        if !DeserializableProtocolObject_searchInContentParams::Deserialize(deserializer, &raw mut params) {
            DomainDispatcher::ReportInvalidParams(this as *mut DomainDispatcher, dispatchable, deserializer);
            return;
        }
        // Declare output parameters.
        let mut out_result = unique_ptr_vector_unique_ptr_SearchMatch::new_7326();
        let _out_result = rt::guard(&raw mut out_result);
        let mut weak = DomainDispatcher::weakPtr(this as *mut DomainDispatcher);
        let _weak = rt::guard(&raw mut weak);
        let mut response = rt::room!(DispatchResponse);
        V8DebuggerAgentImpl::searchInContent(
            &raw mut response,
            (*this).m_backend as *mut V8DebuggerAgentImpl,
            &raw const params.scriptId,
            &raw const params.query,
            params.caseSensitive,
            params.isRegex,
            &raw mut out_result,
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
                ObjectSerializer::AddField_817e(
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
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct setAsyncCallStackDepthParams {
    pub maxDepth: i32,
}

pub static setAsyncCallStackDepthParams_deserializer_descriptor_fields: rt::Const<[DeserializerDescriptor_Field; 1]> =
    rt::Const::new([DeserializerDescriptor_Field {
        name: span_const_i8 { __data_: c"maxDepth".as_ptr(), __size_: 8 },
        is_optional: false,
        deserializer: Some(setAsyncCallStackDepthParams_deserializer_descriptor_Lambda::__invoke),
    }]);

impl setAsyncCallStackDepthParams {
    pub unsafe fn deserializer_descriptor() -> *const DeserializerDescriptor {
        if setAsyncCallStackDepthParams_deserializer_descriptor_s_desc_guard.begin() {
            DeserializerDescriptor::ctor(
                setAsyncCallStackDepthParams_deserializer_descriptor_s_desc.start(),
                setAsyncCallStackDepthParams_deserializer_descriptor_fields.p() as *const DeserializerDescriptor_Field,
                size_of::<[DeserializerDescriptor_Field; 1]>() / size_of::<DeserializerDescriptor_Field>(),
            );
            setAsyncCallStackDepthParams_deserializer_descriptor_s_desc_guard.end();
        }
        setAsyncCallStackDepthParams_deserializer_descriptor_s_desc.p()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct setAsyncCallStackDepthParams_deserializer_descriptor_Lambda {
    pub _empty: u8,
}

impl setAsyncCallStackDepthParams_deserializer_descriptor_Lambda {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraits_i32::Deserialize(__state, &raw mut (*(__obj as *mut setAsyncCallStackDepthParams)).maxDepth)
    }
}

pub static setAsyncCallStackDepthParams_deserializer_descriptor_s_desc: rt::Late<DeserializerDescriptor> =
    rt::Late::zeroed();

pub static setAsyncCallStackDepthParams_deserializer_descriptor_s_desc_guard: rt::StaticGuard = rt::StaticGuard::new();

impl DomainDispatcherImpl {
    pub unsafe fn setAsyncCallStackDepth(this: *mut Self, dispatchable: *mut Dispatchable) {
        // Prepare input parameters.
        rt::large!(deserializer, DeserializerState);
        {
            rt::temp!(t_2, unique_ptr_DeferredMessage);
            *t_2.p() = DeferredMessage::FromSpan(Dispatchable::Params(dispatchable));
            let this_1 = (*t_2.live()).op_arrow() as *const DeferredMessage;
            ((**(this_1 as *const *const DeferredMessage_vtable)).MakeDeserializer)(deserializer, this_1);
        }
        let _deserializer = rt::guard(deserializer);
        let mut params = rt::room!(setAsyncCallStackDepthParams);
        if !DeserializableProtocolObject_setAsyncCallStackDepthParams::Deserialize(deserializer, &raw mut params) {
            DomainDispatcher::ReportInvalidParams(this as *mut DomainDispatcher, dispatchable, deserializer);
            return;
        }
        let mut weak = DomainDispatcher::weakPtr(this as *mut DomainDispatcher);
        let _weak = rt::guard(&raw mut weak);
        let mut response = rt::room!(DispatchResponse);
        V8DebuggerAgentImpl::setAsyncCallStackDepth(
            &raw mut response,
            (*this).m_backend as *mut V8DebuggerAgentImpl,
            params.maxDepth,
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
pub struct setBlackboxExecutionContextsParams {
    pub uniqueIds: unique_ptr_vector_String16,
}

impl rt::Destroy for setBlackboxExecutionContextsParams {
    #[inline(always)]
    unsafe fn destroy(this: *mut setBlackboxExecutionContextsParams) { setBlackboxExecutionContextsParams::dtor(this) }
}

impl setBlackboxExecutionContextsParams {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { uniqueIds: unique_ptr_vector_String16::new_default_delete_vector_String16_0() }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { unique_ptr_vector_String16::dtor(&raw mut (*this).uniqueIds); }
}

pub static setBlackboxExecutionContextsParams_deserializer_descriptor_fields: rt::Const<
    [DeserializerDescriptor_Field; 1],
> = rt::Const::new([DeserializerDescriptor_Field {
    name: span_const_i8 { __data_: c"uniqueIds".as_ptr(), __size_: 9 },
    is_optional: false,
    deserializer: Some(setBlackboxExecutionContextsParams_deserializer_descriptor_Lambda::__invoke),
}]);

impl setBlackboxExecutionContextsParams {
    pub unsafe fn deserializer_descriptor() -> *const DeserializerDescriptor {
        if setBlackboxExecutionContextsParams_deserializer_descriptor_s_desc_guard.begin() {
            DeserializerDescriptor::ctor(
                setBlackboxExecutionContextsParams_deserializer_descriptor_s_desc.start(),
                setBlackboxExecutionContextsParams_deserializer_descriptor_fields.p()
                    as *const DeserializerDescriptor_Field,
                size_of::<[DeserializerDescriptor_Field; 1]>() / size_of::<DeserializerDescriptor_Field>(),
            );
            setBlackboxExecutionContextsParams_deserializer_descriptor_s_desc_guard.end();
        }
        setBlackboxExecutionContextsParams_deserializer_descriptor_s_desc.p()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct setBlackboxExecutionContextsParams_deserializer_descriptor_Lambda {
    pub _empty: u8,
}

impl setBlackboxExecutionContextsParams_deserializer_descriptor_Lambda {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraits_unique_ptr_vector_String16::Deserialize(
            __state,
            &raw mut (*(__obj as *mut setBlackboxExecutionContextsParams)).uniqueIds,
        )
    }
}

pub static setBlackboxExecutionContextsParams_deserializer_descriptor_s_desc: rt::Late<DeserializerDescriptor> =
    rt::Late::zeroed();

pub static setBlackboxExecutionContextsParams_deserializer_descriptor_s_desc_guard: rt::StaticGuard =
    rt::StaticGuard::new();

impl DomainDispatcherImpl {
    pub unsafe fn setBlackboxExecutionContexts(this: *mut Self, dispatchable: *mut Dispatchable) {
        // Prepare input parameters.
        rt::large!(deserializer, DeserializerState);
        {
            rt::temp!(t_2, unique_ptr_DeferredMessage);
            *t_2.p() = DeferredMessage::FromSpan(Dispatchable::Params(dispatchable));
            let this_1 = (*t_2.live()).op_arrow() as *const DeferredMessage;
            ((**(this_1 as *const *const DeferredMessage_vtable)).MakeDeserializer)(deserializer, this_1);
        }
        let _deserializer = rt::guard(deserializer);
        let mut params = setBlackboxExecutionContextsParams::new();
        let _params = rt::guard(&raw mut params);
        if !DeserializableProtocolObject_60eb::Deserialize(deserializer, &raw mut params) {
            DomainDispatcher::ReportInvalidParams(this as *mut DomainDispatcher, dispatchable, deserializer);
            return;
        }
        let mut weak = DomainDispatcher::weakPtr(this as *mut DomainDispatcher);
        let _weak = rt::guard(&raw mut weak);
        let mut response = rt::room!(DispatchResponse);
        V8DebuggerAgentImpl::setBlackboxExecutionContexts(
            &raw mut response,
            (*this).m_backend as *mut V8DebuggerAgentImpl,
            unique_ptr_vector_String16::new(&raw mut params.uniqueIds),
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
pub struct setBlackboxPatternsParams {
    pub patterns: unique_ptr_vector_String16,
    pub skipAnonymous: optional_bool,
}

impl rt::Destroy for setBlackboxPatternsParams {
    #[inline(always)]
    unsafe fn destroy(this: *mut setBlackboxPatternsParams) { setBlackboxPatternsParams::dtor(this) }
}

impl setBlackboxPatternsParams {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            patterns: unique_ptr_vector_String16::new_default_delete_vector_String16_0(),
            skipAnonymous: optional_bool::new(),
        }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { unique_ptr_vector_String16::dtor(&raw mut (*this).patterns); }
}

pub static setBlackboxPatternsParams_deserializer_descriptor_fields: rt::Const<[DeserializerDescriptor_Field; 2]> =
    rt::Const::new([
        DeserializerDescriptor_Field {
            name: span_const_i8 { __data_: c"patterns".as_ptr(), __size_: 8 },
            is_optional: false,
            deserializer: Some(setBlackboxPatternsParams_deserializer_descriptor_Lambda_1338::__invoke),
        },
        DeserializerDescriptor_Field {
            name: span_const_i8 { __data_: c"skipAnonymous".as_ptr(), __size_: 13 },
            is_optional: true,
            deserializer: Some(setBlackboxPatternsParams_deserializer_descriptor_Lambda_1339::__invoke),
        },
    ]);

impl setBlackboxPatternsParams {
    pub unsafe fn deserializer_descriptor() -> *const DeserializerDescriptor {
        if setBlackboxPatternsParams_deserializer_descriptor_s_desc_guard.begin() {
            DeserializerDescriptor::ctor(
                setBlackboxPatternsParams_deserializer_descriptor_s_desc.start(),
                setBlackboxPatternsParams_deserializer_descriptor_fields.p() as *const DeserializerDescriptor_Field,
                size_of::<[DeserializerDescriptor_Field; 2]>() / size_of::<DeserializerDescriptor_Field>(),
            );
            setBlackboxPatternsParams_deserializer_descriptor_s_desc_guard.end();
        }
        setBlackboxPatternsParams_deserializer_descriptor_s_desc.p()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct setBlackboxPatternsParams_deserializer_descriptor_Lambda_1338 {
    pub _empty: u8,
}

impl setBlackboxPatternsParams_deserializer_descriptor_Lambda_1338 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraits_unique_ptr_vector_String16::Deserialize(
            __state,
            &raw mut (*(__obj as *mut setBlackboxPatternsParams)).patterns,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct setBlackboxPatternsParams_deserializer_descriptor_Lambda_1339 {
    pub _empty: u8,
}

impl setBlackboxPatternsParams_deserializer_descriptor_Lambda_1339 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraits_optional_bool::Deserialize(
            __state,
            &raw mut (*(__obj as *mut setBlackboxPatternsParams)).skipAnonymous,
        )
    }
}

pub static setBlackboxPatternsParams_deserializer_descriptor_s_desc: rt::Late<DeserializerDescriptor> =
    rt::Late::zeroed();

pub static setBlackboxPatternsParams_deserializer_descriptor_s_desc_guard: rt::StaticGuard = rt::StaticGuard::new();

impl DomainDispatcherImpl {
    pub unsafe fn setBlackboxPatterns(this: *mut Self, dispatchable: *mut Dispatchable) {
        // Prepare input parameters.
        rt::large!(deserializer, DeserializerState);
        {
            rt::temp!(t_2, unique_ptr_DeferredMessage);
            *t_2.p() = DeferredMessage::FromSpan(Dispatchable::Params(dispatchable));
            let this_1 = (*t_2.live()).op_arrow() as *const DeferredMessage;
            ((**(this_1 as *const *const DeferredMessage_vtable)).MakeDeserializer)(deserializer, this_1);
        }
        let _deserializer = rt::guard(deserializer);
        let mut params = setBlackboxPatternsParams::new();
        let _params = rt::guard(&raw mut params);
        if !DeserializableProtocolObject_setBlackboxPatternsParams::Deserialize(deserializer, &raw mut params) {
            DomainDispatcher::ReportInvalidParams(this as *mut DomainDispatcher, dispatchable, deserializer);
            return;
        }
        let mut weak = DomainDispatcher::weakPtr(this as *mut DomainDispatcher);
        let _weak = rt::guard(&raw mut weak);
        let mut response = rt::room!(DispatchResponse);
        V8DebuggerAgentImpl::setBlackboxPatterns(
            &raw mut response,
            (*this).m_backend as *mut V8DebuggerAgentImpl,
            unique_ptr_vector_String16::new(&raw mut params.patterns),
            params.skipAnonymous,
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
pub struct setBlackboxedRangesParams {
    pub scriptId: String16,
    pub positions: unique_ptr_vector_unique_ptr_ScriptPosition,
}

impl rt::Destroy for setBlackboxedRangesParams {
    #[inline(always)]
    unsafe fn destroy(this: *mut setBlackboxedRangesParams) { setBlackboxedRangesParams::dtor(this) }
}

impl setBlackboxedRangesParams {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        String16::ctor(&raw mut (*this).scriptId);
        (*this).positions = unique_ptr_vector_unique_ptr_ScriptPosition::new_65bc();
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        unique_ptr_vector_unique_ptr_ScriptPosition::dtor(&raw mut (*this).positions);
        String16::dtor(&raw mut (*this).scriptId);
    }
}

pub static setBlackboxedRangesParams_deserializer_descriptor_fields: rt::Const<[DeserializerDescriptor_Field; 2]> =
    rt::Const::new([
        DeserializerDescriptor_Field {
            name: span_const_i8 { __data_: c"positions".as_ptr(), __size_: 9 },
            is_optional: false,
            deserializer: Some(setBlackboxedRangesParams_deserializer_descriptor_Lambda_1374::__invoke),
        },
        DeserializerDescriptor_Field {
            name: span_const_i8 { __data_: c"scriptId".as_ptr(), __size_: 8 },
            is_optional: false,
            deserializer: Some(setBlackboxedRangesParams_deserializer_descriptor_Lambda_1375::__invoke),
        },
    ]);

impl setBlackboxedRangesParams {
    pub unsafe fn deserializer_descriptor() -> *const DeserializerDescriptor {
        if setBlackboxedRangesParams_deserializer_descriptor_s_desc_guard.begin() {
            DeserializerDescriptor::ctor(
                setBlackboxedRangesParams_deserializer_descriptor_s_desc.start(),
                setBlackboxedRangesParams_deserializer_descriptor_fields.p() as *const DeserializerDescriptor_Field,
                size_of::<[DeserializerDescriptor_Field; 2]>() / size_of::<DeserializerDescriptor_Field>(),
            );
            setBlackboxedRangesParams_deserializer_descriptor_s_desc_guard.end();
        }
        setBlackboxedRangesParams_deserializer_descriptor_s_desc.p()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct setBlackboxedRangesParams_deserializer_descriptor_Lambda_1374 {
    pub _empty: u8,
}

impl setBlackboxedRangesParams_deserializer_descriptor_Lambda_1374 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraits_8dc4::Deserialize(__state, &raw mut (*(__obj as *mut setBlackboxedRangesParams)).positions)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct setBlackboxedRangesParams_deserializer_descriptor_Lambda_1375 {
    pub _empty: u8,
}

impl setBlackboxedRangesParams_deserializer_descriptor_Lambda_1375 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraits_String16::Deserialize(
            __state,
            &raw mut (*(__obj as *mut setBlackboxedRangesParams)).scriptId,
        )
    }
}

pub static setBlackboxedRangesParams_deserializer_descriptor_s_desc: rt::Late<DeserializerDescriptor> =
    rt::Late::zeroed();

pub static setBlackboxedRangesParams_deserializer_descriptor_s_desc_guard: rt::StaticGuard = rt::StaticGuard::new();

impl DomainDispatcherImpl {
    pub unsafe fn setBlackboxedRanges(this: *mut Self, dispatchable: *mut Dispatchable) {
        // Prepare input parameters.
        rt::large!(deserializer, DeserializerState);
        {
            rt::temp!(t_2, unique_ptr_DeferredMessage);
            *t_2.p() = DeferredMessage::FromSpan(Dispatchable::Params(dispatchable));
            let this_1 = (*t_2.live()).op_arrow() as *const DeferredMessage;
            ((**(this_1 as *const *const DeferredMessage_vtable)).MakeDeserializer)(deserializer, this_1);
        }
        let _deserializer = rt::guard(deserializer);
        let mut params = rt::room!(setBlackboxedRangesParams);
        setBlackboxedRangesParams::ctor(&raw mut params);
        let _params = rt::guard(&raw mut params);
        if !DeserializableProtocolObject_setBlackboxedRangesParams::Deserialize(deserializer, &raw mut params) {
            DomainDispatcher::ReportInvalidParams(this as *mut DomainDispatcher, dispatchable, deserializer);
            return;
        }
        let mut weak = DomainDispatcher::weakPtr(this as *mut DomainDispatcher);
        let _weak = rt::guard(&raw mut weak);
        let mut response = rt::room!(DispatchResponse);
        V8DebuggerAgentImpl::setBlackboxedRanges(
            &raw mut response,
            (*this).m_backend as *mut V8DebuggerAgentImpl,
            &raw const params.scriptId,
            unique_ptr_vector_unique_ptr_ScriptPosition::new(&raw mut params.positions),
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
pub struct setBreakpointParams {
    pub location: unique_ptr_Location,
    pub condition: optional_String16,
}

impl rt::Destroy for setBreakpointParams {
    #[inline(always)]
    unsafe fn destroy(this: *mut setBreakpointParams) { setBreakpointParams::dtor(this) }
}

impl setBreakpointParams {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { location: unique_ptr_Location::new_default_delete_Location_0(), condition: optional_String16::new() }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        optional_String16::dtor(&raw mut (*this).condition);
        unique_ptr_Location::dtor(&raw mut (*this).location);
    }
}

pub static setBreakpointParams_deserializer_descriptor_fields: rt::Const<[DeserializerDescriptor_Field; 2]> =
    rt::Const::new([
        DeserializerDescriptor_Field {
            name: span_const_i8 { __data_: c"condition".as_ptr(), __size_: 9 },
            is_optional: true,
            deserializer: Some(setBreakpointParams_deserializer_descriptor_Lambda_1410::__invoke),
        },
        DeserializerDescriptor_Field {
            name: span_const_i8 { __data_: c"location".as_ptr(), __size_: 8 },
            is_optional: false,
            deserializer: Some(setBreakpointParams_deserializer_descriptor_Lambda_1411::__invoke),
        },
    ]);

impl setBreakpointParams {
    pub unsafe fn deserializer_descriptor() -> *const DeserializerDescriptor {
        if setBreakpointParams_deserializer_descriptor_s_desc_guard.begin() {
            DeserializerDescriptor::ctor(
                setBreakpointParams_deserializer_descriptor_s_desc.start(),
                setBreakpointParams_deserializer_descriptor_fields.p() as *const DeserializerDescriptor_Field,
                size_of::<[DeserializerDescriptor_Field; 2]>() / size_of::<DeserializerDescriptor_Field>(),
            );
            setBreakpointParams_deserializer_descriptor_s_desc_guard.end();
        }
        setBreakpointParams_deserializer_descriptor_s_desc.p()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct setBreakpointParams_deserializer_descriptor_Lambda_1410 {
    pub _empty: u8,
}

impl setBreakpointParams_deserializer_descriptor_Lambda_1410 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraits_optional_String16::Deserialize(
            __state,
            &raw mut (*(__obj as *mut setBreakpointParams)).condition,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct setBreakpointParams_deserializer_descriptor_Lambda_1411 {
    pub _empty: u8,
}

impl setBreakpointParams_deserializer_descriptor_Lambda_1411 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraits_unique_ptr_Location::Deserialize(
            __state,
            &raw mut (*(__obj as *mut setBreakpointParams)).location,
        )
    }
}

pub static setBreakpointParams_deserializer_descriptor_s_desc: rt::Late<DeserializerDescriptor> = rt::Late::zeroed();

pub static setBreakpointParams_deserializer_descriptor_s_desc_guard: rt::StaticGuard = rt::StaticGuard::new();

impl DomainDispatcherImpl {
    pub unsafe fn setBreakpoint(this: *mut Self, dispatchable: *mut Dispatchable) {
        // Prepare input parameters.
        rt::large!(deserializer, DeserializerState);
        {
            rt::temp!(t_2, unique_ptr_DeferredMessage);
            *t_2.p() = DeferredMessage::FromSpan(Dispatchable::Params(dispatchable));
            let this_1 = (*t_2.live()).op_arrow() as *const DeferredMessage;
            ((**(this_1 as *const *const DeferredMessage_vtable)).MakeDeserializer)(deserializer, this_1);
        }
        let _deserializer = rt::guard(deserializer);
        let mut params = setBreakpointParams::new();
        let _params = rt::guard(&raw mut params);
        if !DeserializableProtocolObject_setBreakpointParams::Deserialize(deserializer, &raw mut params) {
            DomainDispatcher::ReportInvalidParams(this as *mut DomainDispatcher, dispatchable, deserializer);
            return;
        }
        // Declare output parameters.
        let mut out_breakpointId = rt::room!(String16);
        String16::ctor(&raw mut out_breakpointId);
        let _out_breakpointId = rt::guard(&raw mut out_breakpointId);
        let mut out_actualLocation = unique_ptr_Location::new_default_delete_Location_0();
        let _out_actualLocation = rt::guard(&raw mut out_actualLocation);
        let mut weak = DomainDispatcher::weakPtr(this as *mut DomainDispatcher);
        let _weak = rt::guard(&raw mut weak);
        let mut response = rt::room!(DispatchResponse);
        {
            rt::temp!(t_3, optional_String16);
            V8DebuggerAgentImpl::setBreakpoint(
                &raw mut response,
                (*this).m_backend as *mut V8DebuggerAgentImpl,
                unique_ptr_Location::new(&raw mut params.location),
                {
                    optional_String16::ctor(t_3.p(), &raw mut params.condition);
                    t_3.live()
                },
                &raw mut out_breakpointId,
                &raw mut out_actualLocation,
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
                ObjectSerializer::AddField_String16(
                    &raw mut serializer,
                    MakeSpan_13(c"breakpointId".as_ptr() as *const [i8; 13]),
                    &raw const out_breakpointId,
                );
                ObjectSerializer::AddField_unique_ptr_Location(
                    &raw mut serializer,
                    MakeSpan_15(c"actualLocation".as_ptr() as *const [i8; 15]),
                    out_actualLocation,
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
pub struct setInstrumentationBreakpointParams {
    pub instrumentation: String16,
}

impl rt::Destroy for setInstrumentationBreakpointParams {
    #[inline(always)]
    unsafe fn destroy(this: *mut setInstrumentationBreakpointParams) { setInstrumentationBreakpointParams::dtor(this) }
}

impl setInstrumentationBreakpointParams {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) { String16::ctor(&raw mut (*this).instrumentation); }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { String16::dtor(&raw mut (*this).instrumentation); }
}

pub static setInstrumentationBreakpointParams_deserializer_descriptor_fields: rt::Const<
    [DeserializerDescriptor_Field; 1],
> = rt::Const::new([DeserializerDescriptor_Field {
    name: span_const_i8 { __data_: c"instrumentation".as_ptr(), __size_: 15 },
    is_optional: false,
    deserializer: Some(setInstrumentationBreakpointParams_deserializer_descriptor_Lambda::__invoke),
}]);

impl setInstrumentationBreakpointParams {
    pub unsafe fn deserializer_descriptor() -> *const DeserializerDescriptor {
        if setInstrumentationBreakpointParams_deserializer_descriptor_s_desc_guard.begin() {
            DeserializerDescriptor::ctor(
                setInstrumentationBreakpointParams_deserializer_descriptor_s_desc.start(),
                setInstrumentationBreakpointParams_deserializer_descriptor_fields.p()
                    as *const DeserializerDescriptor_Field,
                size_of::<[DeserializerDescriptor_Field; 1]>() / size_of::<DeserializerDescriptor_Field>(),
            );
            setInstrumentationBreakpointParams_deserializer_descriptor_s_desc_guard.end();
        }
        setInstrumentationBreakpointParams_deserializer_descriptor_s_desc.p()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct setInstrumentationBreakpointParams_deserializer_descriptor_Lambda {
    pub _empty: u8,
}

impl setInstrumentationBreakpointParams_deserializer_descriptor_Lambda {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraits_String16::Deserialize(
            __state,
            &raw mut (*(__obj as *mut setInstrumentationBreakpointParams)).instrumentation,
        )
    }
}

pub static setInstrumentationBreakpointParams_deserializer_descriptor_s_desc: rt::Late<DeserializerDescriptor> =
    rt::Late::zeroed();

pub static setInstrumentationBreakpointParams_deserializer_descriptor_s_desc_guard: rt::StaticGuard =
    rt::StaticGuard::new();

impl DomainDispatcherImpl {
    pub unsafe fn setInstrumentationBreakpoint(this: *mut Self, dispatchable: *mut Dispatchable) {
        // Prepare input parameters.
        rt::large!(deserializer, DeserializerState);
        {
            rt::temp!(t_2, unique_ptr_DeferredMessage);
            *t_2.p() = DeferredMessage::FromSpan(Dispatchable::Params(dispatchable));
            let this_1 = (*t_2.live()).op_arrow() as *const DeferredMessage;
            ((**(this_1 as *const *const DeferredMessage_vtable)).MakeDeserializer)(deserializer, this_1);
        }
        let _deserializer = rt::guard(deserializer);
        let mut params = rt::room!(setInstrumentationBreakpointParams);
        setInstrumentationBreakpointParams::ctor(&raw mut params);
        let _params = rt::guard(&raw mut params);
        if !DeserializableProtocolObject_0f86::Deserialize(deserializer, &raw mut params) {
            DomainDispatcher::ReportInvalidParams(this as *mut DomainDispatcher, dispatchable, deserializer);
            return;
        }
        // Declare output parameters.
        let mut out_breakpointId = rt::room!(String16);
        String16::ctor(&raw mut out_breakpointId);
        let _out_breakpointId = rt::guard(&raw mut out_breakpointId);
        let mut weak = DomainDispatcher::weakPtr(this as *mut DomainDispatcher);
        let _weak = rt::guard(&raw mut weak);
        let mut response = rt::room!(DispatchResponse);
        V8DebuggerAgentImpl::setInstrumentationBreakpoint(
            &raw mut response,
            (*this).m_backend as *mut V8DebuggerAgentImpl,
            &raw const params.instrumentation,
            &raw mut out_breakpointId,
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
                    MakeSpan_13(c"breakpointId".as_ptr() as *const [i8; 13]),
                    &raw const out_breakpointId,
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
pub struct setBreakpointByUrlParams {
    pub lineNumber: i32,
    pub url: optional_String16,
    pub urlRegex: optional_String16,
    pub scriptHash: optional_String16,
    pub columnNumber: optional_i32,
    pub condition: optional_String16,
}

impl rt::Destroy for setBreakpointByUrlParams {
    #[inline(always)]
    unsafe fn destroy(this: *mut setBreakpointByUrlParams) { setBreakpointByUrlParams::dtor(this) }
}

impl setBreakpointByUrlParams {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).url = optional_String16::new();
        (*this).urlRegex = optional_String16::new();
        (*this).scriptHash = optional_String16::new();
        (*this).columnNumber = optional_i32::__Cr_new_c1160();
        (*this).condition = optional_String16::new();
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        optional_String16::dtor(&raw mut (*this).condition);
        optional_String16::dtor(&raw mut (*this).scriptHash);
        optional_String16::dtor(&raw mut (*this).urlRegex);
        optional_String16::dtor(&raw mut (*this).url);
    }
}

pub static setBreakpointByUrlParams_deserializer_descriptor_fields: rt::Const<[DeserializerDescriptor_Field; 6]> =
    rt::Const::new([
        DeserializerDescriptor_Field {
            name: span_const_i8 { __data_: c"columnNumber".as_ptr(), __size_: 12 },
            is_optional: true,
            deserializer: Some(setBreakpointByUrlParams_deserializer_descriptor_Lambda_1508::__invoke),
        },
        DeserializerDescriptor_Field {
            name: span_const_i8 { __data_: c"condition".as_ptr(), __size_: 9 },
            is_optional: true,
            deserializer: Some(setBreakpointByUrlParams_deserializer_descriptor_Lambda_1509::__invoke),
        },
        DeserializerDescriptor_Field {
            name: span_const_i8 { __data_: c"lineNumber".as_ptr(), __size_: 10 },
            is_optional: false,
            deserializer: Some(setBreakpointByUrlParams_deserializer_descriptor_Lambda_1510::__invoke),
        },
        DeserializerDescriptor_Field {
            name: span_const_i8 { __data_: c"scriptHash".as_ptr(), __size_: 10 },
            is_optional: true,
            deserializer: Some(setBreakpointByUrlParams_deserializer_descriptor_Lambda_1511::__invoke),
        },
        DeserializerDescriptor_Field {
            name: span_const_i8 { __data_: c"url".as_ptr(), __size_: 3 },
            is_optional: true,
            deserializer: Some(setBreakpointByUrlParams_deserializer_descriptor_Lambda_1512::__invoke),
        },
        DeserializerDescriptor_Field {
            name: span_const_i8 { __data_: c"urlRegex".as_ptr(), __size_: 8 },
            is_optional: true,
            deserializer: Some(setBreakpointByUrlParams_deserializer_descriptor_Lambda_1513::__invoke),
        },
    ]);

impl setBreakpointByUrlParams {
    pub unsafe fn deserializer_descriptor() -> *const DeserializerDescriptor {
        if setBreakpointByUrlParams_deserializer_descriptor_s_desc_guard.begin() {
            DeserializerDescriptor::ctor(
                setBreakpointByUrlParams_deserializer_descriptor_s_desc.start(),
                setBreakpointByUrlParams_deserializer_descriptor_fields.p() as *const DeserializerDescriptor_Field,
                size_of::<[DeserializerDescriptor_Field; 6]>() / size_of::<DeserializerDescriptor_Field>(),
            );
            setBreakpointByUrlParams_deserializer_descriptor_s_desc_guard.end();
        }
        setBreakpointByUrlParams_deserializer_descriptor_s_desc.p()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct setBreakpointByUrlParams_deserializer_descriptor_Lambda_1508 {
    pub _empty: u8,
}

impl setBreakpointByUrlParams_deserializer_descriptor_Lambda_1508 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraits_optional_i32::Deserialize(
            __state,
            &raw mut (*(__obj as *mut setBreakpointByUrlParams)).columnNumber,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct setBreakpointByUrlParams_deserializer_descriptor_Lambda_1509 {
    pub _empty: u8,
}

impl setBreakpointByUrlParams_deserializer_descriptor_Lambda_1509 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraits_optional_String16::Deserialize(
            __state,
            &raw mut (*(__obj as *mut setBreakpointByUrlParams)).condition,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct setBreakpointByUrlParams_deserializer_descriptor_Lambda_1510 {
    pub _empty: u8,
}

impl setBreakpointByUrlParams_deserializer_descriptor_Lambda_1510 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraits_i32::Deserialize(__state, &raw mut (*(__obj as *mut setBreakpointByUrlParams)).lineNumber)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct setBreakpointByUrlParams_deserializer_descriptor_Lambda_1511 {
    pub _empty: u8,
}

impl setBreakpointByUrlParams_deserializer_descriptor_Lambda_1511 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraits_optional_String16::Deserialize(
            __state,
            &raw mut (*(__obj as *mut setBreakpointByUrlParams)).scriptHash,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct setBreakpointByUrlParams_deserializer_descriptor_Lambda_1512 {
    pub _empty: u8,
}

impl setBreakpointByUrlParams_deserializer_descriptor_Lambda_1512 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraits_optional_String16::Deserialize(
            __state,
            &raw mut (*(__obj as *mut setBreakpointByUrlParams)).url,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct setBreakpointByUrlParams_deserializer_descriptor_Lambda_1513 {
    pub _empty: u8,
}

impl setBreakpointByUrlParams_deserializer_descriptor_Lambda_1513 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraits_optional_String16::Deserialize(
            __state,
            &raw mut (*(__obj as *mut setBreakpointByUrlParams)).urlRegex,
        )
    }
}

pub static setBreakpointByUrlParams_deserializer_descriptor_s_desc: rt::Late<DeserializerDescriptor> =
    rt::Late::zeroed();

pub static setBreakpointByUrlParams_deserializer_descriptor_s_desc_guard: rt::StaticGuard = rt::StaticGuard::new();

impl DomainDispatcherImpl {
    pub unsafe fn setBreakpointByUrl(this: *mut Self, dispatchable: *mut Dispatchable) {
        // Prepare input parameters.
        rt::large!(deserializer, DeserializerState);
        {
            rt::temp!(t_2, unique_ptr_DeferredMessage);
            *t_2.p() = DeferredMessage::FromSpan(Dispatchable::Params(dispatchable));
            let this_1 = (*t_2.live()).op_arrow() as *const DeferredMessage;
            ((**(this_1 as *const *const DeferredMessage_vtable)).MakeDeserializer)(deserializer, this_1);
        }
        let _deserializer = rt::guard(deserializer);
        rt::large!(params, setBreakpointByUrlParams);
        setBreakpointByUrlParams::ctor(params);
        let _params = rt::guard(params);
        if !DeserializableProtocolObject_setBreakpointByUrlParams::Deserialize(deserializer, params) {
            DomainDispatcher::ReportInvalidParams(this as *mut DomainDispatcher, dispatchable, deserializer);
            return;
        }
        // Declare output parameters.
        let mut out_breakpointId = rt::room!(String16);
        String16::ctor(&raw mut out_breakpointId);
        let _out_breakpointId = rt::guard(&raw mut out_breakpointId);
        let mut out_locations = unique_ptr_vector_unique_ptr_Location::new_9dcd();
        let _out_locations = rt::guard(&raw mut out_locations);
        let mut weak = DomainDispatcher::weakPtr(this as *mut DomainDispatcher);
        let _weak = rt::guard(&raw mut weak);
        let mut response = rt::room!(DispatchResponse);
        {
            rt::temp!(t_3, optional_String16);
            rt::temp!(t_4, optional_String16);
            rt::temp!(t_5, optional_String16);
            rt::temp!(t_6, optional_String16);
            rt::temp!(t_7, String16);
            V8DebuggerAgentImpl::setBreakpointByUrl(
                &raw mut response,
                (*this).m_backend as *mut V8DebuggerAgentImpl,
                (*params).lineNumber,
                {
                    optional_String16::ctor(t_3.p(), &raw mut (*params).url);
                    t_3.live()
                },
                {
                    optional_String16::ctor(t_4.p(), &raw mut (*params).urlRegex);
                    t_4.live()
                },
                {
                    optional_String16::ctor(t_5.p(), &raw mut (*params).scriptHash);
                    t_5.live()
                },
                (*params).columnNumber,
                {
                    optional_String16::ctor(t_6.p(), &raw mut (*params).condition);
                    t_6.live()
                },
                {
                    ConvertAssociatedData_String16(t_7.p(), Dispatchable::AssociatedData(dispatchable));
                    t_7.live()
                },
                &raw mut out_breakpointId,
                &raw mut out_locations,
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
                ObjectSerializer::AddField_String16(
                    &raw mut serializer,
                    MakeSpan_13(c"breakpointId".as_ptr() as *const [i8; 13]),
                    &raw const out_breakpointId,
                );
                ObjectSerializer::AddField_3bb4(
                    &raw mut serializer,
                    MakeSpan_10(c"locations".as_ptr() as *const [i8; 10]),
                    out_locations,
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
pub struct setBreakpointOnFunctionCallParams {
    pub objectId: String16,
    pub condition: optional_String16,
}

impl rt::Destroy for setBreakpointOnFunctionCallParams {
    #[inline(always)]
    unsafe fn destroy(this: *mut setBreakpointOnFunctionCallParams) { setBreakpointOnFunctionCallParams::dtor(this) }
}

impl setBreakpointOnFunctionCallParams {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        String16::ctor(&raw mut (*this).objectId);
        (*this).condition = optional_String16::new();
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        optional_String16::dtor(&raw mut (*this).condition);
        String16::dtor(&raw mut (*this).objectId);
    }
}

pub static setBreakpointOnFunctionCallParams_deserializer_descriptor_fields: rt::Const<
    [DeserializerDescriptor_Field; 2],
> = rt::Const::new([
    DeserializerDescriptor_Field {
        name: span_const_i8 { __data_: c"condition".as_ptr(), __size_: 9 },
        is_optional: true,
        deserializer: Some(setBreakpointOnFunctionCallParams_deserializer_descriptor_Lambda_1562::__invoke),
    },
    DeserializerDescriptor_Field {
        name: span_const_i8 { __data_: c"objectId".as_ptr(), __size_: 8 },
        is_optional: false,
        deserializer: Some(setBreakpointOnFunctionCallParams_deserializer_descriptor_Lambda_1563::__invoke),
    },
]);

impl setBreakpointOnFunctionCallParams {
    pub unsafe fn deserializer_descriptor() -> *const DeserializerDescriptor {
        if setBreakpointOnFunctionCallParams_deserializer_descriptor_s_desc_guard.begin() {
            DeserializerDescriptor::ctor(
                setBreakpointOnFunctionCallParams_deserializer_descriptor_s_desc.start(),
                setBreakpointOnFunctionCallParams_deserializer_descriptor_fields.p()
                    as *const DeserializerDescriptor_Field,
                size_of::<[DeserializerDescriptor_Field; 2]>() / size_of::<DeserializerDescriptor_Field>(),
            );
            setBreakpointOnFunctionCallParams_deserializer_descriptor_s_desc_guard.end();
        }
        setBreakpointOnFunctionCallParams_deserializer_descriptor_s_desc.p()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct setBreakpointOnFunctionCallParams_deserializer_descriptor_Lambda_1562 {
    pub _empty: u8,
}

impl setBreakpointOnFunctionCallParams_deserializer_descriptor_Lambda_1562 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraits_optional_String16::Deserialize(
            __state,
            &raw mut (*(__obj as *mut setBreakpointOnFunctionCallParams)).condition,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct setBreakpointOnFunctionCallParams_deserializer_descriptor_Lambda_1563 {
    pub _empty: u8,
}

impl setBreakpointOnFunctionCallParams_deserializer_descriptor_Lambda_1563 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraits_String16::Deserialize(
            __state,
            &raw mut (*(__obj as *mut setBreakpointOnFunctionCallParams)).objectId,
        )
    }
}

pub static setBreakpointOnFunctionCallParams_deserializer_descriptor_s_desc: rt::Late<DeserializerDescriptor> =
    rt::Late::zeroed();

pub static setBreakpointOnFunctionCallParams_deserializer_descriptor_s_desc_guard: rt::StaticGuard =
    rt::StaticGuard::new();

impl DomainDispatcherImpl {
    pub unsafe fn setBreakpointOnFunctionCall(this: *mut Self, dispatchable: *mut Dispatchable) {
        // Prepare input parameters.
        rt::large!(deserializer, DeserializerState);
        {
            rt::temp!(t_2, unique_ptr_DeferredMessage);
            *t_2.p() = DeferredMessage::FromSpan(Dispatchable::Params(dispatchable));
            let this_1 = (*t_2.live()).op_arrow() as *const DeferredMessage;
            ((**(this_1 as *const *const DeferredMessage_vtable)).MakeDeserializer)(deserializer, this_1);
        }
        let _deserializer = rt::guard(deserializer);
        let mut params = rt::room!(setBreakpointOnFunctionCallParams);
        setBreakpointOnFunctionCallParams::ctor(&raw mut params);
        let _params = rt::guard(&raw mut params);
        if !DeserializableProtocolObject_25d6::Deserialize(deserializer, &raw mut params) {
            DomainDispatcher::ReportInvalidParams(this as *mut DomainDispatcher, dispatchable, deserializer);
            return;
        }
        // Declare output parameters.
        let mut out_breakpointId = rt::room!(String16);
        String16::ctor(&raw mut out_breakpointId);
        let _out_breakpointId = rt::guard(&raw mut out_breakpointId);
        let mut weak = DomainDispatcher::weakPtr(this as *mut DomainDispatcher);
        let _weak = rt::guard(&raw mut weak);
        let mut response = rt::room!(DispatchResponse);
        {
            rt::temp!(t_3, optional_String16);
            V8DebuggerAgentImpl::setBreakpointOnFunctionCall(
                &raw mut response,
                (*this).m_backend as *mut V8DebuggerAgentImpl,
                &raw const params.objectId,
                {
                    optional_String16::ctor(t_3.p(), &raw mut params.condition);
                    t_3.live()
                },
                &raw mut out_breakpointId,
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
                ObjectSerializer::AddField_String16(
                    &raw mut serializer,
                    MakeSpan_13(c"breakpointId".as_ptr() as *const [i8; 13]),
                    &raw const out_breakpointId,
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
pub struct setBreakpointsActiveParams {
    pub active: bool,
}

pub static setBreakpointsActiveParams_deserializer_descriptor_fields: rt::Const<[DeserializerDescriptor_Field; 1]> =
    rt::Const::new([DeserializerDescriptor_Field {
        name: span_const_i8 { __data_: c"active".as_ptr(), __size_: 6 },
        is_optional: false,
        deserializer: Some(setBreakpointsActiveParams_deserializer_descriptor_Lambda::__invoke),
    }]);

impl setBreakpointsActiveParams {
    pub unsafe fn deserializer_descriptor() -> *const DeserializerDescriptor {
        if setBreakpointsActiveParams_deserializer_descriptor_s_desc_guard.begin() {
            DeserializerDescriptor::ctor(
                setBreakpointsActiveParams_deserializer_descriptor_s_desc.start(),
                setBreakpointsActiveParams_deserializer_descriptor_fields.p() as *const DeserializerDescriptor_Field,
                size_of::<[DeserializerDescriptor_Field; 1]>() / size_of::<DeserializerDescriptor_Field>(),
            );
            setBreakpointsActiveParams_deserializer_descriptor_s_desc_guard.end();
        }
        setBreakpointsActiveParams_deserializer_descriptor_s_desc.p()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct setBreakpointsActiveParams_deserializer_descriptor_Lambda {
    pub _empty: u8,
}

impl setBreakpointsActiveParams_deserializer_descriptor_Lambda {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraits_bool::Deserialize(__state, &raw mut (*(__obj as *mut setBreakpointsActiveParams)).active)
    }
}

pub static setBreakpointsActiveParams_deserializer_descriptor_s_desc: rt::Late<DeserializerDescriptor> =
    rt::Late::zeroed();

pub static setBreakpointsActiveParams_deserializer_descriptor_s_desc_guard: rt::StaticGuard = rt::StaticGuard::new();

impl DomainDispatcherImpl {
    pub unsafe fn setBreakpointsActive(this: *mut Self, dispatchable: *mut Dispatchable) {
        // Prepare input parameters.
        rt::large!(deserializer, DeserializerState);
        {
            rt::temp!(t_2, unique_ptr_DeferredMessage);
            *t_2.p() = DeferredMessage::FromSpan(Dispatchable::Params(dispatchable));
            let this_1 = (*t_2.live()).op_arrow() as *const DeferredMessage;
            ((**(this_1 as *const *const DeferredMessage_vtable)).MakeDeserializer)(deserializer, this_1);
        }
        let _deserializer = rt::guard(deserializer);
        let mut params = rt::room!(setBreakpointsActiveParams);
        if !DeserializableProtocolObject_setBreakpointsActiveParams::Deserialize(deserializer, &raw mut params) {
            DomainDispatcher::ReportInvalidParams(this as *mut DomainDispatcher, dispatchable, deserializer);
            return;
        }
        let mut weak = DomainDispatcher::weakPtr(this as *mut DomainDispatcher);
        let _weak = rt::guard(&raw mut weak);
        let mut response = rt::room!(DispatchResponse);
        V8DebuggerAgentImpl::setBreakpointsActive(
            &raw mut response,
            (*this).m_backend as *mut V8DebuggerAgentImpl,
            params.active,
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
pub struct setPauseOnExceptionsParams {
    pub state: String16,
}

impl rt::Destroy for setPauseOnExceptionsParams {
    #[inline(always)]
    unsafe fn destroy(this: *mut setPauseOnExceptionsParams) { setPauseOnExceptionsParams::dtor(this) }
}

impl setPauseOnExceptionsParams {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) { String16::ctor(&raw mut (*this).state); }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { String16::dtor(&raw mut (*this).state); }
}

pub static setPauseOnExceptionsParams_deserializer_descriptor_fields: rt::Const<[DeserializerDescriptor_Field; 1]> =
    rt::Const::new([DeserializerDescriptor_Field {
        name: span_const_i8 { __data_: c"state".as_ptr(), __size_: 5 },
        is_optional: false,
        deserializer: Some(setPauseOnExceptionsParams_deserializer_descriptor_Lambda::__invoke),
    }]);

impl setPauseOnExceptionsParams {
    pub unsafe fn deserializer_descriptor() -> *const DeserializerDescriptor {
        if setPauseOnExceptionsParams_deserializer_descriptor_s_desc_guard.begin() {
            DeserializerDescriptor::ctor(
                setPauseOnExceptionsParams_deserializer_descriptor_s_desc.start(),
                setPauseOnExceptionsParams_deserializer_descriptor_fields.p() as *const DeserializerDescriptor_Field,
                size_of::<[DeserializerDescriptor_Field; 1]>() / size_of::<DeserializerDescriptor_Field>(),
            );
            setPauseOnExceptionsParams_deserializer_descriptor_s_desc_guard.end();
        }
        setPauseOnExceptionsParams_deserializer_descriptor_s_desc.p()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct setPauseOnExceptionsParams_deserializer_descriptor_Lambda {
    pub _empty: u8,
}

impl setPauseOnExceptionsParams_deserializer_descriptor_Lambda {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraits_String16::Deserialize(__state, &raw mut (*(__obj as *mut setPauseOnExceptionsParams)).state)
    }
}

pub static setPauseOnExceptionsParams_deserializer_descriptor_s_desc: rt::Late<DeserializerDescriptor> =
    rt::Late::zeroed();

pub static setPauseOnExceptionsParams_deserializer_descriptor_s_desc_guard: rt::StaticGuard = rt::StaticGuard::new();

impl DomainDispatcherImpl {
    pub unsafe fn setPauseOnExceptions(this: *mut Self, dispatchable: *mut Dispatchable) {
        // Prepare input parameters.
        rt::large!(deserializer, DeserializerState);
        {
            rt::temp!(t_2, unique_ptr_DeferredMessage);
            *t_2.p() = DeferredMessage::FromSpan(Dispatchable::Params(dispatchable));
            let this_1 = (*t_2.live()).op_arrow() as *const DeferredMessage;
            ((**(this_1 as *const *const DeferredMessage_vtable)).MakeDeserializer)(deserializer, this_1);
        }
        let _deserializer = rt::guard(deserializer);
        let mut params = rt::room!(setPauseOnExceptionsParams);
        setPauseOnExceptionsParams::ctor(&raw mut params);
        let _params = rt::guard(&raw mut params);
        if !DeserializableProtocolObject_setPauseOnExceptionsParams::Deserialize(deserializer, &raw mut params) {
            DomainDispatcher::ReportInvalidParams(this as *mut DomainDispatcher, dispatchable, deserializer);
            return;
        }
        let mut weak = DomainDispatcher::weakPtr(this as *mut DomainDispatcher);
        let _weak = rt::guard(&raw mut weak);
        let mut response = rt::room!(DispatchResponse);
        V8DebuggerAgentImpl::setPauseOnExceptions(
            &raw mut response,
            (*this).m_backend as *mut V8DebuggerAgentImpl,
            &raw const params.state,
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
pub struct setReturnValueParams {
    pub newValue: unique_ptr_CallArgument,
}

impl rt::Destroy for setReturnValueParams {
    #[inline(always)]
    unsafe fn destroy(this: *mut setReturnValueParams) { setReturnValueParams::dtor(this) }
}

impl setReturnValueParams {
    #[inline]
    pub unsafe fn new() -> Self { Self { newValue: unique_ptr_CallArgument::new_default_delete_CallArgument_0() } }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { unique_ptr_CallArgument::dtor(&raw mut (*this).newValue); }
}

pub static setReturnValueParams_deserializer_descriptor_fields: rt::Const<[DeserializerDescriptor_Field; 1]> =
    rt::Const::new([DeserializerDescriptor_Field {
        name: span_const_i8 { __data_: c"newValue".as_ptr(), __size_: 8 },
        is_optional: false,
        deserializer: Some(setReturnValueParams_deserializer_descriptor_Lambda::__invoke),
    }]);

impl setReturnValueParams {
    pub unsafe fn deserializer_descriptor() -> *const DeserializerDescriptor {
        if setReturnValueParams_deserializer_descriptor_s_desc_guard.begin() {
            DeserializerDescriptor::ctor(
                setReturnValueParams_deserializer_descriptor_s_desc.start(),
                setReturnValueParams_deserializer_descriptor_fields.p() as *const DeserializerDescriptor_Field,
                size_of::<[DeserializerDescriptor_Field; 1]>() / size_of::<DeserializerDescriptor_Field>(),
            );
            setReturnValueParams_deserializer_descriptor_s_desc_guard.end();
        }
        setReturnValueParams_deserializer_descriptor_s_desc.p()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct setReturnValueParams_deserializer_descriptor_Lambda {
    pub _empty: u8,
}

impl setReturnValueParams_deserializer_descriptor_Lambda {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraits_unique_ptr_CallArgument::Deserialize(
            __state,
            &raw mut (*(__obj as *mut setReturnValueParams)).newValue,
        )
    }
}

pub static setReturnValueParams_deserializer_descriptor_s_desc: rt::Late<DeserializerDescriptor> = rt::Late::zeroed();

pub static setReturnValueParams_deserializer_descriptor_s_desc_guard: rt::StaticGuard = rt::StaticGuard::new();

impl DomainDispatcherImpl {
    pub unsafe fn setReturnValue(this: *mut Self, dispatchable: *mut Dispatchable) {
        // Prepare input parameters.
        rt::large!(deserializer, DeserializerState);
        {
            rt::temp!(t_2, unique_ptr_DeferredMessage);
            *t_2.p() = DeferredMessage::FromSpan(Dispatchable::Params(dispatchable));
            let this_1 = (*t_2.live()).op_arrow() as *const DeferredMessage;
            ((**(this_1 as *const *const DeferredMessage_vtable)).MakeDeserializer)(deserializer, this_1);
        }
        let _deserializer = rt::guard(deserializer);
        let mut params = setReturnValueParams::new();
        let _params = rt::guard(&raw mut params);
        if !DeserializableProtocolObject_setReturnValueParams::Deserialize(deserializer, &raw mut params) {
            DomainDispatcher::ReportInvalidParams(this as *mut DomainDispatcher, dispatchable, deserializer);
            return;
        }
        let mut weak = DomainDispatcher::weakPtr(this as *mut DomainDispatcher);
        let _weak = rt::guard(&raw mut weak);
        let mut response = rt::room!(DispatchResponse);
        V8DebuggerAgentImpl::setReturnValue(
            &raw mut response,
            (*this).m_backend as *mut V8DebuggerAgentImpl,
            unique_ptr_CallArgument::new(&raw mut params.newValue),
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
pub struct setScriptSourceParams {
    pub scriptId: String16,
    pub scriptSource: String16,
    pub dryRun: optional_bool,
    pub allowTopFrameEditing: optional_bool,
}

impl rt::Destroy for setScriptSourceParams {
    #[inline(always)]
    unsafe fn destroy(this: *mut setScriptSourceParams) { setScriptSourceParams::dtor(this) }
}

impl setScriptSourceParams {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        String16::ctor(&raw mut (*this).scriptId);
        String16::ctor(&raw mut (*this).scriptSource);
        (*this).dryRun = optional_bool::new();
        (*this).allowTopFrameEditing = optional_bool::new();
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        String16::dtor(&raw mut (*this).scriptSource);
        String16::dtor(&raw mut (*this).scriptId);
    }
}

pub static setScriptSourceParams_deserializer_descriptor_fields: rt::Const<[DeserializerDescriptor_Field; 4]> =
    rt::Const::new([
        DeserializerDescriptor_Field {
            name: span_const_i8 { __data_: c"allowTopFrameEditing".as_ptr(), __size_: 20 },
            is_optional: true,
            deserializer: Some(setScriptSourceParams_deserializer_descriptor_Lambda_1713::__invoke),
        },
        DeserializerDescriptor_Field {
            name: span_const_i8 { __data_: c"dryRun".as_ptr(), __size_: 6 },
            is_optional: true,
            deserializer: Some(setScriptSourceParams_deserializer_descriptor_Lambda_1714::__invoke),
        },
        DeserializerDescriptor_Field {
            name: span_const_i8 { __data_: c"scriptId".as_ptr(), __size_: 8 },
            is_optional: false,
            deserializer: Some(setScriptSourceParams_deserializer_descriptor_Lambda_1715::__invoke),
        },
        DeserializerDescriptor_Field {
            name: span_const_i8 { __data_: c"scriptSource".as_ptr(), __size_: 12 },
            is_optional: false,
            deserializer: Some(setScriptSourceParams_deserializer_descriptor_Lambda_1716::__invoke),
        },
    ]);

impl setScriptSourceParams {
    pub unsafe fn deserializer_descriptor() -> *const DeserializerDescriptor {
        if setScriptSourceParams_deserializer_descriptor_s_desc_guard.begin() {
            DeserializerDescriptor::ctor(
                setScriptSourceParams_deserializer_descriptor_s_desc.start(),
                setScriptSourceParams_deserializer_descriptor_fields.p() as *const DeserializerDescriptor_Field,
                size_of::<[DeserializerDescriptor_Field; 4]>() / size_of::<DeserializerDescriptor_Field>(),
            );
            setScriptSourceParams_deserializer_descriptor_s_desc_guard.end();
        }
        setScriptSourceParams_deserializer_descriptor_s_desc.p()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct setScriptSourceParams_deserializer_descriptor_Lambda_1713 {
    pub _empty: u8,
}

impl setScriptSourceParams_deserializer_descriptor_Lambda_1713 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraits_optional_bool::Deserialize(
            __state,
            &raw mut (*(__obj as *mut setScriptSourceParams)).allowTopFrameEditing,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct setScriptSourceParams_deserializer_descriptor_Lambda_1714 {
    pub _empty: u8,
}

impl setScriptSourceParams_deserializer_descriptor_Lambda_1714 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraits_optional_bool::Deserialize(__state, &raw mut (*(__obj as *mut setScriptSourceParams)).dryRun)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct setScriptSourceParams_deserializer_descriptor_Lambda_1715 {
    pub _empty: u8,
}

impl setScriptSourceParams_deserializer_descriptor_Lambda_1715 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraits_String16::Deserialize(__state, &raw mut (*(__obj as *mut setScriptSourceParams)).scriptId)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct setScriptSourceParams_deserializer_descriptor_Lambda_1716 {
    pub _empty: u8,
}

impl setScriptSourceParams_deserializer_descriptor_Lambda_1716 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraits_String16::Deserialize(
            __state,
            &raw mut (*(__obj as *mut setScriptSourceParams)).scriptSource,
        )
    }
}

pub static setScriptSourceParams_deserializer_descriptor_s_desc: rt::Late<DeserializerDescriptor> = rt::Late::zeroed();

pub static setScriptSourceParams_deserializer_descriptor_s_desc_guard: rt::StaticGuard = rt::StaticGuard::new();

impl DomainDispatcherImpl {
    pub unsafe fn setScriptSource(this: *mut Self, dispatchable: *mut Dispatchable) {
        // Prepare input parameters.
        rt::large!(deserializer, DeserializerState);
        {
            rt::temp!(t_2, unique_ptr_DeferredMessage);
            *t_2.p() = DeferredMessage::FromSpan(Dispatchable::Params(dispatchable));
            let this_1 = (*t_2.live()).op_arrow() as *const DeferredMessage;
            ((**(this_1 as *const *const DeferredMessage_vtable)).MakeDeserializer)(deserializer, this_1);
        }
        let _deserializer = rt::guard(deserializer);
        let mut params = rt::room!(setScriptSourceParams);
        setScriptSourceParams::ctor(&raw mut params);
        let _params = rt::guard(&raw mut params);
        if !DeserializableProtocolObject_setScriptSourceParams::Deserialize(deserializer, &raw mut params) {
            DomainDispatcher::ReportInvalidParams(this as *mut DomainDispatcher, dispatchable, deserializer);
            return;
        }
        // Declare output parameters.
        let mut out_callFrames = __Cr_unique_ptr_vector_unique_ptr_CallFrame_9e100::new_1018();
        let _out_callFrames = rt::guard(&raw mut out_callFrames);
        let mut out_stackChanged = optional_bool::new();
        let mut out_asyncStackTrace = __Cr_unique_ptr_StackTrace_d8333::new_default_delete_StackTrace_0();
        let _out_asyncStackTrace = rt::guard(&raw mut out_asyncStackTrace);
        let mut out_asyncStackTraceId = __Cr_unique_ptr_StackTraceId_8b5b0::new_default_delete_StackTraceId_0();
        let _out_asyncStackTraceId = rt::guard(&raw mut out_asyncStackTraceId);
        let mut out_status = rt::room!(String16);
        String16::ctor(&raw mut out_status);
        let _out_status = rt::guard(&raw mut out_status);
        let mut out_exceptionDetails = unique_ptr_ExceptionDetails::new_bd8e();
        let _out_exceptionDetails = rt::guard(&raw mut out_exceptionDetails);
        let mut weak = DomainDispatcher::weakPtr(this as *mut DomainDispatcher);
        let _weak = rt::guard(&raw mut weak);
        let mut response = rt::room!(DispatchResponse);
        V8DebuggerAgentImpl::setScriptSource(
            &raw mut response,
            (*this).m_backend as *mut V8DebuggerAgentImpl,
            &raw const params.scriptId,
            &raw const params.scriptSource,
            params.dryRun,
            params.allowTopFrameEditing,
            &raw mut out_callFrames,
            &raw mut out_stackChanged,
            &raw mut out_asyncStackTrace,
            &raw mut out_asyncStackTraceId,
            &raw mut out_status,
            &raw mut out_exceptionDetails,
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
                ObjectSerializer::AddField_c5ef(
                    &raw mut serializer,
                    MakeSpan_11(c"callFrames".as_ptr() as *const [i8; 11]),
                    out_callFrames,
                );
                ObjectSerializer::AddField_optional_bool(
                    &raw mut serializer,
                    MakeSpan_13(c"stackChanged".as_ptr() as *const [i8; 13]),
                    &raw const out_stackChanged,
                );
                ObjectSerializer::AddField_unique_ptr_StackTrace(
                    &raw mut serializer,
                    MakeSpan_16(c"asyncStackTrace".as_ptr() as *const [i8; 16]),
                    out_asyncStackTrace,
                );
                ObjectSerializer::AddField_unique_ptr_StackTraceId(
                    &raw mut serializer,
                    MakeSpan_18(c"asyncStackTraceId".as_ptr() as *const [i8; 18]),
                    out_asyncStackTraceId,
                );
                ObjectSerializer::AddField_String16(
                    &raw mut serializer,
                    MakeSpan_7(c"status".as_ptr() as *const [i8; 7]),
                    &raw const out_status,
                );
                ObjectSerializer::AddField_unique_ptr_ExceptionDetails(
                    &raw mut serializer,
                    MakeSpan_17(c"exceptionDetails".as_ptr() as *const [i8; 17]),
                    out_exceptionDetails,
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
pub struct setSkipAllPausesParams {
    pub skip: bool,
}

pub static setSkipAllPausesParams_deserializer_descriptor_fields: rt::Const<[DeserializerDescriptor_Field; 1]> =
    rt::Const::new([DeserializerDescriptor_Field {
        name: span_const_i8 { __data_: c"skip".as_ptr(), __size_: 4 },
        is_optional: false,
        deserializer: Some(setSkipAllPausesParams_deserializer_descriptor_Lambda::__invoke),
    }]);

impl setSkipAllPausesParams {
    pub unsafe fn deserializer_descriptor() -> *const DeserializerDescriptor {
        if setSkipAllPausesParams_deserializer_descriptor_s_desc_guard.begin() {
            DeserializerDescriptor::ctor(
                setSkipAllPausesParams_deserializer_descriptor_s_desc.start(),
                setSkipAllPausesParams_deserializer_descriptor_fields.p() as *const DeserializerDescriptor_Field,
                size_of::<[DeserializerDescriptor_Field; 1]>() / size_of::<DeserializerDescriptor_Field>(),
            );
            setSkipAllPausesParams_deserializer_descriptor_s_desc_guard.end();
        }
        setSkipAllPausesParams_deserializer_descriptor_s_desc.p()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct setSkipAllPausesParams_deserializer_descriptor_Lambda {
    pub _empty: u8,
}

impl setSkipAllPausesParams_deserializer_descriptor_Lambda {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraits_bool::Deserialize(__state, &raw mut (*(__obj as *mut setSkipAllPausesParams)).skip)
    }
}

pub static setSkipAllPausesParams_deserializer_descriptor_s_desc: rt::Late<DeserializerDescriptor> = rt::Late::zeroed();

pub static setSkipAllPausesParams_deserializer_descriptor_s_desc_guard: rt::StaticGuard = rt::StaticGuard::new();

impl DomainDispatcherImpl {
    pub unsafe fn setSkipAllPauses(this: *mut Self, dispatchable: *mut Dispatchable) {
        // Prepare input parameters.
        rt::large!(deserializer, DeserializerState);
        {
            rt::temp!(t_2, unique_ptr_DeferredMessage);
            *t_2.p() = DeferredMessage::FromSpan(Dispatchable::Params(dispatchable));
            let this_1 = (*t_2.live()).op_arrow() as *const DeferredMessage;
            ((**(this_1 as *const *const DeferredMessage_vtable)).MakeDeserializer)(deserializer, this_1);
        }
        let _deserializer = rt::guard(deserializer);
        let mut params = rt::room!(setSkipAllPausesParams);
        if !DeserializableProtocolObject_setSkipAllPausesParams::Deserialize(deserializer, &raw mut params) {
            DomainDispatcher::ReportInvalidParams(this as *mut DomainDispatcher, dispatchable, deserializer);
            return;
        }
        let mut weak = DomainDispatcher::weakPtr(this as *mut DomainDispatcher);
        let _weak = rt::guard(&raw mut weak);
        let mut response = rt::room!(DispatchResponse);
        V8DebuggerAgentImpl::setSkipAllPauses(
            &raw mut response,
            (*this).m_backend as *mut V8DebuggerAgentImpl,
            params.skip,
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
pub struct setVariableValueParams {
    pub scopeNumber: i32,
    pub variableName: String16,
    pub newValue: unique_ptr_CallArgument,
    pub callFrameId: String16,
}

impl rt::Destroy for setVariableValueParams {
    #[inline(always)]
    unsafe fn destroy(this: *mut setVariableValueParams) { setVariableValueParams::dtor(this) }
}

impl setVariableValueParams {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        String16::ctor(&raw mut (*this).variableName);
        (*this).newValue = unique_ptr_CallArgument::new_default_delete_CallArgument_0();
        String16::ctor(&raw mut (*this).callFrameId);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        String16::dtor(&raw mut (*this).callFrameId);
        unique_ptr_CallArgument::dtor(&raw mut (*this).newValue);
        String16::dtor(&raw mut (*this).variableName);
    }
}

pub static setVariableValueParams_deserializer_descriptor_fields: rt::Const<[DeserializerDescriptor_Field; 4]> =
    rt::Const::new([
        DeserializerDescriptor_Field {
            name: span_const_i8 { __data_: c"callFrameId".as_ptr(), __size_: 11 },
            is_optional: false,
            deserializer: Some(setVariableValueParams_deserializer_descriptor_Lambda_1808::__invoke),
        },
        DeserializerDescriptor_Field {
            name: span_const_i8 { __data_: c"newValue".as_ptr(), __size_: 8 },
            is_optional: false,
            deserializer: Some(setVariableValueParams_deserializer_descriptor_Lambda_1809::__invoke),
        },
        DeserializerDescriptor_Field {
            name: span_const_i8 { __data_: c"scopeNumber".as_ptr(), __size_: 11 },
            is_optional: false,
            deserializer: Some(setVariableValueParams_deserializer_descriptor_Lambda_1810::__invoke),
        },
        DeserializerDescriptor_Field {
            name: span_const_i8 { __data_: c"variableName".as_ptr(), __size_: 12 },
            is_optional: false,
            deserializer: Some(setVariableValueParams_deserializer_descriptor_Lambda_1811::__invoke),
        },
    ]);

impl setVariableValueParams {
    pub unsafe fn deserializer_descriptor() -> *const DeserializerDescriptor {
        if setVariableValueParams_deserializer_descriptor_s_desc_guard.begin() {
            DeserializerDescriptor::ctor(
                setVariableValueParams_deserializer_descriptor_s_desc.start(),
                setVariableValueParams_deserializer_descriptor_fields.p() as *const DeserializerDescriptor_Field,
                size_of::<[DeserializerDescriptor_Field; 4]>() / size_of::<DeserializerDescriptor_Field>(),
            );
            setVariableValueParams_deserializer_descriptor_s_desc_guard.end();
        }
        setVariableValueParams_deserializer_descriptor_s_desc.p()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct setVariableValueParams_deserializer_descriptor_Lambda_1808 {
    pub _empty: u8,
}

impl setVariableValueParams_deserializer_descriptor_Lambda_1808 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraits_String16::Deserialize(
            __state,
            &raw mut (*(__obj as *mut setVariableValueParams)).callFrameId,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct setVariableValueParams_deserializer_descriptor_Lambda_1809 {
    pub _empty: u8,
}

impl setVariableValueParams_deserializer_descriptor_Lambda_1809 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraits_unique_ptr_CallArgument::Deserialize(
            __state,
            &raw mut (*(__obj as *mut setVariableValueParams)).newValue,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct setVariableValueParams_deserializer_descriptor_Lambda_1810 {
    pub _empty: u8,
}

impl setVariableValueParams_deserializer_descriptor_Lambda_1810 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraits_i32::Deserialize(__state, &raw mut (*(__obj as *mut setVariableValueParams)).scopeNumber)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct setVariableValueParams_deserializer_descriptor_Lambda_1811 {
    pub _empty: u8,
}

impl setVariableValueParams_deserializer_descriptor_Lambda_1811 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraits_String16::Deserialize(
            __state,
            &raw mut (*(__obj as *mut setVariableValueParams)).variableName,
        )
    }
}

pub static setVariableValueParams_deserializer_descriptor_s_desc: rt::Late<DeserializerDescriptor> = rt::Late::zeroed();

pub static setVariableValueParams_deserializer_descriptor_s_desc_guard: rt::StaticGuard = rt::StaticGuard::new();

impl DomainDispatcherImpl {
    pub unsafe fn setVariableValue(this: *mut Self, dispatchable: *mut Dispatchable) {
        // Prepare input parameters.
        rt::large!(deserializer, DeserializerState);
        {
            rt::temp!(t_2, unique_ptr_DeferredMessage);
            *t_2.p() = DeferredMessage::FromSpan(Dispatchable::Params(dispatchable));
            let this_1 = (*t_2.live()).op_arrow() as *const DeferredMessage;
            ((**(this_1 as *const *const DeferredMessage_vtable)).MakeDeserializer)(deserializer, this_1);
        }
        let _deserializer = rt::guard(deserializer);
        let mut params = rt::room!(setVariableValueParams);
        setVariableValueParams::ctor(&raw mut params);
        let _params = rt::guard(&raw mut params);
        if !DeserializableProtocolObject_setVariableValueParams::Deserialize(deserializer, &raw mut params) {
            DomainDispatcher::ReportInvalidParams(this as *mut DomainDispatcher, dispatchable, deserializer);
            return;
        }
        let mut weak = DomainDispatcher::weakPtr(this as *mut DomainDispatcher);
        let _weak = rt::guard(&raw mut weak);
        let mut response = rt::room!(DispatchResponse);
        V8DebuggerAgentImpl::setVariableValue(
            &raw mut response,
            (*this).m_backend as *mut V8DebuggerAgentImpl,
            params.scopeNumber,
            &raw const params.variableName,
            unique_ptr_CallArgument::new(&raw mut params.newValue),
            &raw const params.callFrameId,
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
pub struct stepIntoParams {
    pub breakOnAsyncCall: optional_bool,
    pub skipList: unique_ptr_vector_unique_ptr_LocationRange,
}

impl rt::Destroy for stepIntoParams {
    #[inline(always)]
    unsafe fn destroy(this: *mut stepIntoParams) { stepIntoParams::dtor(this) }
}

impl stepIntoParams {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            breakOnAsyncCall: optional_bool::new(),
            skipList: unique_ptr_vector_unique_ptr_LocationRange::new_d921(),
        }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { unique_ptr_vector_unique_ptr_LocationRange::dtor(&raw mut (*this).skipList); }
}

pub static stepIntoParams_deserializer_descriptor_fields: rt::Const<[DeserializerDescriptor_Field; 2]> =
    rt::Const::new([
        DeserializerDescriptor_Field {
            name: span_const_i8 { __data_: c"breakOnAsyncCall".as_ptr(), __size_: 16 },
            is_optional: true,
            deserializer: Some(stepIntoParams_deserializer_descriptor_Lambda_1846::__invoke),
        },
        DeserializerDescriptor_Field {
            name: span_const_i8 { __data_: c"skipList".as_ptr(), __size_: 8 },
            is_optional: true,
            deserializer: Some(stepIntoParams_deserializer_descriptor_Lambda_1847::__invoke),
        },
    ]);

impl stepIntoParams {
    pub unsafe fn deserializer_descriptor() -> *const DeserializerDescriptor {
        if stepIntoParams_deserializer_descriptor_s_desc_guard.begin() {
            DeserializerDescriptor::ctor(
                stepIntoParams_deserializer_descriptor_s_desc.start(),
                stepIntoParams_deserializer_descriptor_fields.p() as *const DeserializerDescriptor_Field,
                size_of::<[DeserializerDescriptor_Field; 2]>() / size_of::<DeserializerDescriptor_Field>(),
            );
            stepIntoParams_deserializer_descriptor_s_desc_guard.end();
        }
        stepIntoParams_deserializer_descriptor_s_desc.p()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct stepIntoParams_deserializer_descriptor_Lambda_1846 {
    pub _empty: u8,
}

impl stepIntoParams_deserializer_descriptor_Lambda_1846 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraits_optional_bool::Deserialize(
            __state,
            &raw mut (*(__obj as *mut stepIntoParams)).breakOnAsyncCall,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct stepIntoParams_deserializer_descriptor_Lambda_1847 {
    pub _empty: u8,
}

impl stepIntoParams_deserializer_descriptor_Lambda_1847 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraits_70c1::Deserialize(__state, &raw mut (*(__obj as *mut stepIntoParams)).skipList)
    }
}

pub static stepIntoParams_deserializer_descriptor_s_desc: rt::Late<DeserializerDescriptor> = rt::Late::zeroed();

pub static stepIntoParams_deserializer_descriptor_s_desc_guard: rt::StaticGuard = rt::StaticGuard::new();

impl DomainDispatcherImpl {
    pub unsafe fn stepInto(this: *mut Self, dispatchable: *mut Dispatchable) {
        // Prepare input parameters.
        rt::large!(deserializer, DeserializerState);
        {
            rt::temp!(t_2, unique_ptr_DeferredMessage);
            *t_2.p() = DeferredMessage::FromSpan(Dispatchable::Params(dispatchable));
            let this_1 = (*t_2.live()).op_arrow() as *const DeferredMessage;
            ((**(this_1 as *const *const DeferredMessage_vtable)).MakeDeserializer)(deserializer, this_1);
        }
        let _deserializer = rt::guard(deserializer);
        let mut params = stepIntoParams::new();
        let _params = rt::guard(&raw mut params);
        if !DeserializableProtocolObject_stepIntoParams::Deserialize(deserializer, &raw mut params) {
            DomainDispatcher::ReportInvalidParams(this as *mut DomainDispatcher, dispatchable, deserializer);
            return;
        }
        let mut weak = DomainDispatcher::weakPtr(this as *mut DomainDispatcher);
        let _weak = rt::guard(&raw mut weak);
        let mut response = rt::room!(DispatchResponse);
        V8DebuggerAgentImpl::stepInto(
            &raw mut response,
            (*this).m_backend as *mut V8DebuggerAgentImpl,
            params.breakOnAsyncCall,
            unique_ptr_vector_unique_ptr_LocationRange::new(&raw mut params.skipList),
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

    pub unsafe fn stepOut(this: *mut Self, dispatchable: *mut Dispatchable) {
        let mut weak = DomainDispatcher::weakPtr(this as *mut DomainDispatcher);
        let _weak = rt::guard(&raw mut weak);
        let mut response = rt::room!(DispatchResponse);
        V8DebuggerAgentImpl::stepOut(&raw mut response, (*this).m_backend as *mut V8DebuggerAgentImpl);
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
pub struct stepOverParams {
    pub skipList: unique_ptr_vector_unique_ptr_LocationRange,
    pub enterRanges: unique_ptr_vector_unique_ptr_LocationRange,
}

impl rt::Destroy for stepOverParams {
    #[inline(always)]
    unsafe fn destroy(this: *mut stepOverParams) { stepOverParams::dtor(this) }
}

impl stepOverParams {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            skipList: unique_ptr_vector_unique_ptr_LocationRange::new_d921(),
            enterRanges: unique_ptr_vector_unique_ptr_LocationRange::new_d921(),
        }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        unique_ptr_vector_unique_ptr_LocationRange::dtor(&raw mut (*this).enterRanges);
        unique_ptr_vector_unique_ptr_LocationRange::dtor(&raw mut (*this).skipList);
    }
}

pub static stepOverParams_deserializer_descriptor_fields: rt::Const<[DeserializerDescriptor_Field; 2]> =
    rt::Const::new([
        DeserializerDescriptor_Field {
            name: span_const_i8 { __data_: c"enterRanges".as_ptr(), __size_: 11 },
            is_optional: true,
            deserializer: Some(stepOverParams_deserializer_descriptor_Lambda_1902::__invoke),
        },
        DeserializerDescriptor_Field {
            name: span_const_i8 { __data_: c"skipList".as_ptr(), __size_: 8 },
            is_optional: true,
            deserializer: Some(stepOverParams_deserializer_descriptor_Lambda_1903::__invoke),
        },
    ]);

impl stepOverParams {
    pub unsafe fn deserializer_descriptor() -> *const DeserializerDescriptor {
        if stepOverParams_deserializer_descriptor_s_desc_guard.begin() {
            DeserializerDescriptor::ctor(
                stepOverParams_deserializer_descriptor_s_desc.start(),
                stepOverParams_deserializer_descriptor_fields.p() as *const DeserializerDescriptor_Field,
                size_of::<[DeserializerDescriptor_Field; 2]>() / size_of::<DeserializerDescriptor_Field>(),
            );
            stepOverParams_deserializer_descriptor_s_desc_guard.end();
        }
        stepOverParams_deserializer_descriptor_s_desc.p()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct stepOverParams_deserializer_descriptor_Lambda_1902 {
    pub _empty: u8,
}

impl stepOverParams_deserializer_descriptor_Lambda_1902 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraits_70c1::Deserialize(__state, &raw mut (*(__obj as *mut stepOverParams)).enterRanges)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct stepOverParams_deserializer_descriptor_Lambda_1903 {
    pub _empty: u8,
}

impl stepOverParams_deserializer_descriptor_Lambda_1903 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraits_70c1::Deserialize(__state, &raw mut (*(__obj as *mut stepOverParams)).skipList)
    }
}

pub static stepOverParams_deserializer_descriptor_s_desc: rt::Late<DeserializerDescriptor> = rt::Late::zeroed();

pub static stepOverParams_deserializer_descriptor_s_desc_guard: rt::StaticGuard = rt::StaticGuard::new();

impl DomainDispatcherImpl {
    pub unsafe fn stepOver(this: *mut Self, dispatchable: *mut Dispatchable) {
        // Prepare input parameters.
        rt::large!(deserializer, DeserializerState);
        {
            rt::temp!(t_2, unique_ptr_DeferredMessage);
            *t_2.p() = DeferredMessage::FromSpan(Dispatchable::Params(dispatchable));
            let this_1 = (*t_2.live()).op_arrow() as *const DeferredMessage;
            ((**(this_1 as *const *const DeferredMessage_vtable)).MakeDeserializer)(deserializer, this_1);
        }
        let _deserializer = rt::guard(deserializer);
        let mut params = stepOverParams::new();
        let _params = rt::guard(&raw mut params);
        if !DeserializableProtocolObject_stepOverParams::Deserialize(deserializer, &raw mut params) {
            DomainDispatcher::ReportInvalidParams(this as *mut DomainDispatcher, dispatchable, deserializer);
            return;
        }
        let mut weak = DomainDispatcher::weakPtr(this as *mut DomainDispatcher);
        let _weak = rt::guard(&raw mut weak);
        let mut response = rt::room!(DispatchResponse);
        V8DebuggerAgentImpl::stepOver(
            &raw mut response,
            (*this).m_backend as *mut V8DebuggerAgentImpl,
            unique_ptr_vector_unique_ptr_LocationRange::new(&raw mut params.skipList),
            unique_ptr_vector_unique_ptr_LocationRange::new(&raw mut params.enterRanges),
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
        let mut dispatcher = make_unique_30e7(UberDispatcher::channel(uber), backend);
        let _dispatcher = rt::guard(&raw mut dispatcher);
        UberDispatcher::WireBackend(
            uber,
            SpanFrom(c"Debugger".as_ptr()),
            SortedRedirects(),
            unique_ptr_DomainDispatcher::new_d000(&raw mut dispatcher),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Location_vtable {
    pub AppendSerialized: unsafe fn(*const Location, *mut vector_u8),
    pub destroy: unsafe fn(*mut Location),
    pub delete: unsafe fn(*mut Location),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Location {
    pub base: ProtocolObject_Location,
    pub m_scriptId: String16,
    pub m_lineNumber: i32,
    pub m_columnNumber: optional_i32,
}

pub static Location_VTABLE: rt::Const<(rt::VTable<Location_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: Location_vtable {
        AppendSerialized: Location::AppendSerialized,
        destroy: Location::dtor,
        delete: |p0| unsafe {
            Location::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
    },
},));

impl Location {
    #[inline]
    pub unsafe fn getScriptId(ret: *mut String16, this: *mut Self) {
        String16::v8_inspector_ctor_String16_ref_58ce5(ret, &raw const (*this).m_scriptId);
    }

    #[inline]
    pub unsafe fn getLineNumber(this: *mut Self) -> i32 { (*this).m_lineNumber }

    #[inline]
    pub unsafe fn getColumnNumber(this: *const Self, mut defaultValue: i32) -> i32 {
        optional_i32::__Cr_value_or_i32_ref_i32_ref_const_557_ce53e(
            &raw const (*this).m_columnNumber,
            &raw mut defaultValue,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Location_LocationBuilder_0 {
    pub m_result: unique_ptr_Location,
}

impl rt::Destroy for Location_LocationBuilder_0 {
    #[inline(always)]
    unsafe fn destroy(this: *mut Location_LocationBuilder_0) { Location_LocationBuilder_0::dtor(this) }
}

impl Location_LocationBuilder_0 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { unique_ptr_Location::dtor(&raw mut (*this).m_result); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Location_LocationBuilder_2 {
    pub m_result: unique_ptr_Location,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Location_LocationBuilder_6 {
    pub m_result: unique_ptr_Location,
}

impl Location_LocationBuilder_6 {
    #[inline]
    pub unsafe fn build(this: *mut Self) -> unique_ptr_Location { unique_ptr_Location::new(&raw mut (*this).m_result) }
}

impl Location_LocationBuilder_0 {
    #[inline]
    pub unsafe fn new() -> Self {
        let p_1 = rt::operator_new(size_of::<Location>()) as *mut Location;
        Location::ctor(p_1);
        Self { m_result: unique_ptr_Location::new_default_delete_Location_0_Location_ptr(p_1) }
    }

    #[inline]
    pub unsafe fn castState_2(this: *mut Self) -> *mut Location_LocationBuilder_2 {
        this as *mut Location_LocationBuilder_2
    }
}

impl Location_LocationBuilder_2 {
    #[inline]
    pub unsafe fn castState_4(this: *mut Self) -> *mut Location_LocationBuilder_6 {
        this as *mut Location_LocationBuilder_6
    }
}

impl Location {
    #[inline]
    pub unsafe fn create() -> Location_LocationBuilder_0 { Location_LocationBuilder_0::new() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScriptPosition_vtable {
    pub AppendSerialized: unsafe fn(*const ScriptPosition, *mut vector_u8),
    pub destroy: unsafe fn(*mut ScriptPosition),
    pub delete: unsafe fn(*mut ScriptPosition),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScriptPosition {
    pub base: ProtocolObject_ScriptPosition,
    pub m_lineNumber: i32,
    pub m_columnNumber: i32,
}

pub static ScriptPosition_VTABLE: rt::Const<(rt::VTable<ScriptPosition_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ScriptPosition_vtable {
        AppendSerialized: ScriptPosition::AppendSerialized,
        destroy: ScriptPosition::dtor,
        delete: |p0| unsafe {
            ScriptPosition::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
    },
},));

impl ScriptPosition {
    #[inline]
    pub unsafe fn getLineNumber(this: *mut Self) -> i32 { (*this).m_lineNumber }

    #[inline]
    pub unsafe fn getColumnNumber(this: *mut Self) -> i32 { (*this).m_columnNumber }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LocationRange_vtable {
    pub AppendSerialized: unsafe fn(*const LocationRange, *mut vector_u8),
    pub destroy: unsafe fn(*mut LocationRange),
    pub delete: unsafe fn(*mut LocationRange),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LocationRange {
    pub base: ProtocolObject_LocationRange,
    pub m_scriptId: String16,
    pub m_start: unique_ptr_ScriptPosition,
    pub m_end: unique_ptr_ScriptPosition,
}

pub static LocationRange_VTABLE: rt::Const<(rt::VTable<LocationRange_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LocationRange_vtable {
        AppendSerialized: LocationRange::AppendSerialized,
        destroy: LocationRange::dtor,
        delete: |p0| unsafe {
            LocationRange::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
    },
},));

impl LocationRange {
    #[inline]
    pub unsafe fn getScriptId(ret: *mut String16, this: *mut Self) {
        String16::v8_inspector_ctor_String16_ref_58ce5(ret, &raw const (*this).m_scriptId);
    }

    #[inline]
    pub unsafe fn getStart(this: *mut Self) -> *mut ScriptPosition { (*this).m_start.get() }

    #[inline]
    pub unsafe fn getEnd(this: *mut Self) -> *mut ScriptPosition { (*this).m_end.get() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallFrame_vtable {
    pub AppendSerialized: unsafe fn(*const CallFrame, *mut vector_u8),
    pub destroy: unsafe fn(*mut CallFrame),
    pub delete: unsafe fn(*mut CallFrame),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallFrame {
    pub base: v8_crdtp_ProtocolObject_CallFrame_b4d00,
    pub m_callFrameId: String16,
    pub m_functionName: String16,
    pub m_functionLocation: unique_ptr_Location,
    pub m_location: unique_ptr_Location,
    pub m_url: String16,
    pub m_scopeChain: unique_ptr_vector_unique_ptr_Scope,
    pub m_this: __Cr_unique_ptr_RemoteObject_46b3c,
    pub m_returnValue: __Cr_unique_ptr_RemoteObject_46b3c,
    pub m_canBeRestarted: optional_bool,
}

pub static CallFrame_VTABLE: rt::Const<(rt::VTable<CallFrame_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CallFrame_vtable {
        AppendSerialized: CallFrame::AppendSerialized,
        destroy: CallFrame::dtor,
        delete: |p0| unsafe {
            CallFrame::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
    },
},));

impl CallFrame {
    #[inline]
    pub unsafe fn getLocation(this: *mut Self) -> *mut Location { (*this).m_location.get() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallFrame_CallFrameBuilder_0 {
    pub m_result: __Cr_unique_ptr_CallFrame_bd9ae,
}

impl rt::Destroy for CallFrame_CallFrameBuilder_0 {
    #[inline(always)]
    unsafe fn destroy(this: *mut CallFrame_CallFrameBuilder_0) { CallFrame_CallFrameBuilder_0::dtor(this) }
}

impl CallFrame_CallFrameBuilder_0 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_unique_ptr_CallFrame_bd9ae::dtor(&raw mut (*this).m_result); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallFrame_CallFrameBuilder_126 {
    pub m_result: __Cr_unique_ptr_CallFrame_bd9ae,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallFrame_CallFrameBuilder_14 {
    pub m_result: __Cr_unique_ptr_CallFrame_bd9ae,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallFrame_CallFrameBuilder_2 {
    pub m_result: __Cr_unique_ptr_CallFrame_bd9ae,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallFrame_CallFrameBuilder_30 {
    pub m_result: __Cr_unique_ptr_CallFrame_bd9ae,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallFrame_CallFrameBuilder_62 {
    pub m_result: __Cr_unique_ptr_CallFrame_bd9ae,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallFrame_CallFrameBuilder_6 {
    pub m_result: __Cr_unique_ptr_CallFrame_bd9ae,
}

impl CallFrame_CallFrameBuilder_126 {
    #[inline]
    pub unsafe fn build(this: *mut Self) -> __Cr_unique_ptr_CallFrame_bd9ae {
        __Cr_unique_ptr_CallFrame_bd9ae::new(&raw mut (*this).m_result)
    }
}

impl CallFrame_CallFrameBuilder_0 {
    #[inline]
    pub unsafe fn new() -> Self {
        let p_1 = rt::operator_new(size_of::<CallFrame>()) as *mut CallFrame;
        CallFrame::ctor(p_1);
        Self { m_result: __Cr_unique_ptr_CallFrame_bd9ae::new_default_delete_CallFrame_0(p_1) }
    }

    #[inline]
    pub unsafe fn castState_2(this: *mut Self) -> *mut CallFrame_CallFrameBuilder_2 {
        this as *mut CallFrame_CallFrameBuilder_2
    }
}

impl CallFrame_CallFrameBuilder_14 {
    #[inline]
    pub unsafe fn castState_16(this: *mut Self) -> *mut CallFrame_CallFrameBuilder_30 {
        this as *mut CallFrame_CallFrameBuilder_30
    }
}

impl CallFrame_CallFrameBuilder_2 {
    #[inline]
    pub unsafe fn castState_4(this: *mut Self) -> *mut CallFrame_CallFrameBuilder_6 {
        this as *mut CallFrame_CallFrameBuilder_6
    }
}

impl CallFrame_CallFrameBuilder_30 {
    #[inline]
    pub unsafe fn castState_32(this: *mut Self) -> *mut CallFrame_CallFrameBuilder_62 {
        this as *mut CallFrame_CallFrameBuilder_62
    }
}

impl CallFrame_CallFrameBuilder_62 {
    #[inline]
    pub unsafe fn castState_64(this: *mut Self) -> *mut CallFrame_CallFrameBuilder_126 {
        this as *mut CallFrame_CallFrameBuilder_126
    }
}

impl CallFrame_CallFrameBuilder_6 {
    #[inline]
    pub unsafe fn castState_8(this: *mut Self) -> *mut CallFrame_CallFrameBuilder_14 {
        this as *mut CallFrame_CallFrameBuilder_14
    }
}

impl CallFrame {
    #[inline]
    pub unsafe fn create() -> CallFrame_CallFrameBuilder_0 { CallFrame_CallFrameBuilder_0::new() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Scope_vtable {
    pub AppendSerialized: unsafe fn(*const Scope, *mut vector_u8),
    pub destroy: unsafe fn(*mut Scope),
    pub delete: unsafe fn(*mut Scope),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Scope {
    pub base: ProtocolObject_Scope,
    pub m_type: String16,
    pub m_object: __Cr_unique_ptr_RemoteObject_46b3c,
    pub m_name: optional_String16,
    pub m_startLocation: unique_ptr_Location,
    pub m_endLocation: unique_ptr_Location,
    pub m_emptyReason: optional_String16,
}

pub static Scope_VTABLE: rt::Const<(rt::VTable<Scope_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: Scope_vtable {
        AppendSerialized: Scope::AppendSerialized,
        destroy: Scope::dtor,
        delete: |p0| unsafe {
            Scope::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Scope_ScopeBuilder_0 {
    pub m_result: unique_ptr_Scope,
}

impl rt::Destroy for Scope_ScopeBuilder_0 {
    #[inline(always)]
    unsafe fn destroy(this: *mut Scope_ScopeBuilder_0) { Scope_ScopeBuilder_0::dtor(this) }
}

impl Scope_ScopeBuilder_0 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { unique_ptr_Scope::dtor(&raw mut (*this).m_result); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Scope_ScopeBuilder_2 {
    pub m_result: unique_ptr_Scope,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Scope_ScopeBuilder_6 {
    pub m_result: unique_ptr_Scope,
}

impl Scope_ScopeBuilder_6 {
    #[inline]
    pub unsafe fn build(this: *mut Self) -> unique_ptr_Scope { unique_ptr_Scope::new(&raw mut (*this).m_result) }
}

impl Scope_ScopeBuilder_0 {
    #[inline]
    pub unsafe fn new() -> Self {
        let p_1 = rt::operator_new(size_of::<Scope>()) as *mut Scope;
        Scope::ctor(p_1);
        Self { m_result: unique_ptr_Scope::new_default_delete_Scope_0_Scope_ptr(p_1) }
    }

    #[inline]
    pub unsafe fn castState_2(this: *mut Self) -> *mut Scope_ScopeBuilder_2 { this as *mut Scope_ScopeBuilder_2 }
}

impl Scope_ScopeBuilder_2 {
    #[inline]
    pub unsafe fn castState_4(this: *mut Self) -> *mut Scope_ScopeBuilder_6 { this as *mut Scope_ScopeBuilder_6 }
}

impl Scope {
    #[inline]
    pub unsafe fn create() -> Scope_ScopeBuilder_0 { Scope_ScopeBuilder_0::new() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SearchMatch_vtable {
    pub AppendSerialized: unsafe fn(*const SearchMatch, *mut vector_u8),
    pub destroy: unsafe fn(*mut SearchMatch),
    pub delete: unsafe fn(*mut SearchMatch),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SearchMatch {
    pub base_ProtocolObject_SearchMatch: ProtocolObject_SearchMatch,
    pub base_SearchMatch: crate::gen_::include::inspector::Debugger::SearchMatch,
    pub m_lineNumber: f64,
    pub m_lineContent: String16,
}

pub static SearchMatch_VTABLE: rt::Const<(
    rt::VTable<SearchMatch_vtable>,
    rt::VTable<crate::gen_::include::inspector::Debugger::SearchMatch_vtable>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: SearchMatch_vtable {
            AppendSerialized: SearchMatch::AppendSerialized,
            destroy: SearchMatch::dtor,
            delete: |p0| unsafe {
                SearchMatch::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
        },
    },
    rt::VTable {
        offset_to_top: -8,
        type_info: std::ptr::null(),
        slots: crate::gen_::include::inspector::Debugger::SearchMatch_vtable {
            AppendSerialized: |p0, p1| unsafe {
                SearchMatch::AppendSerialized((p0 as *const u8).sub(8) as *const SearchMatch, p1)
            },
            destroy: |p0| unsafe { SearchMatch::dtor((p0 as *mut u8).sub(8) as *mut SearchMatch) },
            delete: |p0| unsafe {
                SearchMatch::dtor((p0 as *mut u8).sub(8) as *mut SearchMatch);
                rt::operator_delete((p0 as *mut u8).sub(8) as *mut rt::c_void);
            },
        },
    },
));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SearchMatch_SearchMatchBuilder_0 {
    pub m_result: __Cr_unique_ptr_SearchMatch_f5056,
}

impl rt::Destroy for SearchMatch_SearchMatchBuilder_0 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SearchMatch_SearchMatchBuilder_0) { SearchMatch_SearchMatchBuilder_0::dtor(this) }
}

impl SearchMatch_SearchMatchBuilder_0 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_unique_ptr_SearchMatch_f5056::dtor(&raw mut (*this).m_result); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SearchMatch_SearchMatchBuilder_2 {
    pub m_result: __Cr_unique_ptr_SearchMatch_f5056,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SearchMatch_SearchMatchBuilder_6 {
    pub m_result: __Cr_unique_ptr_SearchMatch_f5056,
}

impl SearchMatch_SearchMatchBuilder_6 {
    #[inline]
    pub unsafe fn build(this: *mut Self) -> __Cr_unique_ptr_SearchMatch_f5056 {
        __Cr_unique_ptr_SearchMatch_f5056::new(&raw mut (*this).m_result)
    }
}

impl SearchMatch_SearchMatchBuilder_0 {
    #[inline]
    pub unsafe fn new() -> Self {
        let p_1 = rt::operator_new(size_of::<SearchMatch>()) as *mut SearchMatch;
        SearchMatch::ctor(p_1);
        Self { m_result: __Cr_unique_ptr_SearchMatch_f5056::new_default_delete_SearchMatch_0(p_1) }
    }

    #[inline]
    pub unsafe fn castState_2(this: *mut Self) -> *mut SearchMatch_SearchMatchBuilder_2 {
        this as *mut SearchMatch_SearchMatchBuilder_2
    }
}

impl SearchMatch_SearchMatchBuilder_2 {
    #[inline]
    pub unsafe fn castState_4(this: *mut Self) -> *mut SearchMatch_SearchMatchBuilder_6 {
        this as *mut SearchMatch_SearchMatchBuilder_6
    }
}

impl SearchMatch {
    #[inline]
    pub unsafe fn create() -> SearchMatch_SearchMatchBuilder_0 { SearchMatch_SearchMatchBuilder_0::new() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BreakLocation_vtable {
    pub AppendSerialized: unsafe fn(*const BreakLocation, *mut vector_u8),
    pub destroy: unsafe fn(*mut BreakLocation),
    pub delete: unsafe fn(*mut BreakLocation),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BreakLocation {
    pub base: ProtocolObject_BreakLocation,
    pub m_scriptId: String16,
    pub m_lineNumber: i32,
    pub m_columnNumber: optional_i32,
    pub m_type: optional_String16,
}

pub static BreakLocation_VTABLE: rt::Const<(rt::VTable<BreakLocation_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BreakLocation_vtable {
        AppendSerialized: BreakLocation::AppendSerialized,
        destroy: BreakLocation::dtor,
        delete: |p0| unsafe {
            BreakLocation::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BreakLocation_BreakLocationBuilder_0 {
    pub m_result: unique_ptr_BreakLocation,
}

impl rt::Destroy for BreakLocation_BreakLocationBuilder_0 {
    #[inline(always)]
    unsafe fn destroy(this: *mut BreakLocation_BreakLocationBuilder_0) {
        BreakLocation_BreakLocationBuilder_0::dtor(this)
    }
}

impl BreakLocation_BreakLocationBuilder_0 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { unique_ptr_BreakLocation::dtor(&raw mut (*this).m_result); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BreakLocation_BreakLocationBuilder_2 {
    pub m_result: unique_ptr_BreakLocation,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BreakLocation_BreakLocationBuilder_6 {
    pub m_result: unique_ptr_BreakLocation,
}

impl BreakLocation_BreakLocationBuilder_6 {
    #[inline]
    pub unsafe fn build(this: *mut Self) -> unique_ptr_BreakLocation {
        unique_ptr_BreakLocation::new(&raw mut (*this).m_result)
    }
}

impl BreakLocation_BreakLocationBuilder_0 {
    #[inline]
    pub unsafe fn new() -> Self {
        let p_1 = rt::operator_new(size_of::<BreakLocation>()) as *mut BreakLocation;
        BreakLocation::ctor(p_1);
        Self { m_result: unique_ptr_BreakLocation::new_default_delete_BreakLocation_0(p_1) }
    }

    #[inline]
    pub unsafe fn castState_2(this: *mut Self) -> *mut BreakLocation_BreakLocationBuilder_2 {
        this as *mut BreakLocation_BreakLocationBuilder_2
    }
}

impl BreakLocation_BreakLocationBuilder_2 {
    #[inline]
    pub unsafe fn castState_4(this: *mut Self) -> *mut BreakLocation_BreakLocationBuilder_6 {
        this as *mut BreakLocation_BreakLocationBuilder_6
    }
}

impl BreakLocation {
    #[inline]
    pub unsafe fn create() -> BreakLocation_BreakLocationBuilder_0 { BreakLocation_BreakLocationBuilder_0::new() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmDisassemblyChunk_vtable {
    pub AppendSerialized: unsafe fn(*const WasmDisassemblyChunk, *mut vector_u8),
    pub destroy: unsafe fn(*mut WasmDisassemblyChunk),
    pub delete: unsafe fn(*mut WasmDisassemblyChunk),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmDisassemblyChunk {
    pub base: ProtocolObject_WasmDisassemblyChunk,
    pub m_lines: unique_ptr_vector_String16,
    pub m_bytecodeOffsets: unique_ptr_vector_i32,
}

pub static WasmDisassemblyChunk_VTABLE: rt::Const<(rt::VTable<WasmDisassemblyChunk_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WasmDisassemblyChunk_vtable {
            AppendSerialized: WasmDisassemblyChunk::AppendSerialized,
            destroy: WasmDisassemblyChunk::dtor,
            delete: |p0| unsafe {
                WasmDisassemblyChunk::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmDisassemblyChunk_WasmDisassemblyChunkBuilder_0 {
    pub m_result: unique_ptr_WasmDisassemblyChunk,
}

impl rt::Destroy for WasmDisassemblyChunk_WasmDisassemblyChunkBuilder_0 {
    #[inline(always)]
    unsafe fn destroy(this: *mut WasmDisassemblyChunk_WasmDisassemblyChunkBuilder_0) {
        WasmDisassemblyChunk_WasmDisassemblyChunkBuilder_0::dtor(this)
    }
}

impl WasmDisassemblyChunk_WasmDisassemblyChunkBuilder_0 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { unique_ptr_WasmDisassemblyChunk::dtor(&raw mut (*this).m_result); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmDisassemblyChunk_WasmDisassemblyChunkBuilder_4 {
    pub m_result: unique_ptr_WasmDisassemblyChunk,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmDisassemblyChunk_WasmDisassemblyChunkBuilder_6 {
    pub m_result: unique_ptr_WasmDisassemblyChunk,
}

impl WasmDisassemblyChunk_WasmDisassemblyChunkBuilder_6 {
    #[inline]
    pub unsafe fn build(this: *mut Self) -> unique_ptr_WasmDisassemblyChunk {
        unique_ptr_WasmDisassemblyChunk::new(&raw mut (*this).m_result)
    }
}

impl WasmDisassemblyChunk_WasmDisassemblyChunkBuilder_0 {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            m_result: unique_ptr_WasmDisassemblyChunk::new_f34b(rt::new_at(
                rt::operator_new(size_of::<WasmDisassemblyChunk>()) as *mut WasmDisassemblyChunk,
                WasmDisassemblyChunk::new(),
            )),
        }
    }

    #[inline]
    pub unsafe fn castState_4(this: *mut Self) -> *mut WasmDisassemblyChunk_WasmDisassemblyChunkBuilder_4 {
        this as *mut WasmDisassemblyChunk_WasmDisassemblyChunkBuilder_4
    }
}

impl WasmDisassemblyChunk_WasmDisassemblyChunkBuilder_4 {
    #[inline]
    pub unsafe fn castState_2(this: *mut Self) -> *mut WasmDisassemblyChunk_WasmDisassemblyChunkBuilder_6 {
        this as *mut WasmDisassemblyChunk_WasmDisassemblyChunkBuilder_6
    }
}

impl WasmDisassemblyChunk {
    #[inline]
    pub unsafe fn create() -> WasmDisassemblyChunk_WasmDisassemblyChunkBuilder_0 {
        WasmDisassemblyChunk_WasmDisassemblyChunkBuilder_0::new()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DebugSymbols_vtable {
    pub AppendSerialized: unsafe fn(*const DebugSymbols, *mut vector_u8),
    pub destroy: unsafe fn(*mut DebugSymbols),
    pub delete: unsafe fn(*mut DebugSymbols),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DebugSymbols {
    pub base: ProtocolObject_DebugSymbols,
    pub m_type: String16,
    pub m_externalURL: optional_String16,
}

pub static DebugSymbols_VTABLE: rt::Const<(rt::VTable<DebugSymbols_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DebugSymbols_vtable {
        AppendSerialized: DebugSymbols::AppendSerialized,
        destroy: DebugSymbols::dtor,
        delete: |p0| unsafe {
            DebugSymbols::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DebugSymbols_DebugSymbolsBuilder_0 {
    pub m_result: unique_ptr_DebugSymbols,
}

impl rt::Destroy for DebugSymbols_DebugSymbolsBuilder_0 {
    #[inline(always)]
    unsafe fn destroy(this: *mut DebugSymbols_DebugSymbolsBuilder_0) { DebugSymbols_DebugSymbolsBuilder_0::dtor(this) }
}

impl DebugSymbols_DebugSymbolsBuilder_0 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { unique_ptr_DebugSymbols::dtor(&raw mut (*this).m_result); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DebugSymbols_DebugSymbolsBuilder_2 {
    pub m_result: unique_ptr_DebugSymbols,
}

impl DebugSymbols_DebugSymbolsBuilder_2 {
    #[inline]
    pub unsafe fn build(this: *mut Self) -> unique_ptr_DebugSymbols {
        unique_ptr_DebugSymbols::new(&raw mut (*this).m_result)
    }
}

impl DebugSymbols_DebugSymbolsBuilder_0 {
    #[inline]
    pub unsafe fn new() -> Self {
        let p_1 = rt::operator_new(size_of::<DebugSymbols>()) as *mut DebugSymbols;
        DebugSymbols::ctor(p_1);
        Self { m_result: unique_ptr_DebugSymbols::new_default_delete_DebugSymbols_0(p_1) }
    }

    #[inline]
    pub unsafe fn castState_2(this: *mut Self) -> *mut DebugSymbols_DebugSymbolsBuilder_2 {
        this as *mut DebugSymbols_DebugSymbolsBuilder_2
    }
}

impl DebugSymbols {
    #[inline]
    pub unsafe fn create() -> DebugSymbols_DebugSymbolsBuilder_0 { DebugSymbols_DebugSymbolsBuilder_0::new() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ResolvedBreakpoint_vtable {
    pub AppendSerialized: unsafe fn(*const ResolvedBreakpoint, *mut vector_u8),
    pub destroy: unsafe fn(*mut ResolvedBreakpoint),
    pub delete: unsafe fn(*mut ResolvedBreakpoint),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ResolvedBreakpoint {
    pub base: ProtocolObject_ResolvedBreakpoint,
    pub m_breakpointId: String16,
    pub m_location: unique_ptr_Location,
}

pub static ResolvedBreakpoint_VTABLE: rt::Const<(rt::VTable<ResolvedBreakpoint_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ResolvedBreakpoint_vtable {
            AppendSerialized: ResolvedBreakpoint::AppendSerialized,
            destroy: ResolvedBreakpoint::dtor,
            delete: |p0| unsafe {
                ResolvedBreakpoint::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ResolvedBreakpoint_ResolvedBreakpointBuilder_0 {
    pub m_result: unique_ptr_ResolvedBreakpoint,
}

impl rt::Destroy for ResolvedBreakpoint_ResolvedBreakpointBuilder_0 {
    #[inline(always)]
    unsafe fn destroy(this: *mut ResolvedBreakpoint_ResolvedBreakpointBuilder_0) {
        ResolvedBreakpoint_ResolvedBreakpointBuilder_0::dtor(this)
    }
}

impl ResolvedBreakpoint_ResolvedBreakpointBuilder_0 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { unique_ptr_ResolvedBreakpoint::dtor(&raw mut (*this).m_result); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ResolvedBreakpoint_ResolvedBreakpointBuilder_2 {
    pub m_result: unique_ptr_ResolvedBreakpoint,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ResolvedBreakpoint_ResolvedBreakpointBuilder_6 {
    pub m_result: unique_ptr_ResolvedBreakpoint,
}

impl ResolvedBreakpoint_ResolvedBreakpointBuilder_6 {
    #[inline]
    pub unsafe fn build(this: *mut Self) -> unique_ptr_ResolvedBreakpoint {
        unique_ptr_ResolvedBreakpoint::new(&raw mut (*this).m_result)
    }
}

impl ResolvedBreakpoint_ResolvedBreakpointBuilder_0 {
    #[inline]
    pub unsafe fn new() -> Self {
        let p_1 = rt::operator_new(size_of::<ResolvedBreakpoint>()) as *mut ResolvedBreakpoint;
        ResolvedBreakpoint::ctor(p_1);
        Self { m_result: unique_ptr_ResolvedBreakpoint::new_66fb(p_1) }
    }

    #[inline]
    pub unsafe fn castState_2(this: *mut Self) -> *mut ResolvedBreakpoint_ResolvedBreakpointBuilder_2 {
        this as *mut ResolvedBreakpoint_ResolvedBreakpointBuilder_2
    }
}

impl ResolvedBreakpoint_ResolvedBreakpointBuilder_2 {
    #[inline]
    pub unsafe fn castState_4(this: *mut Self) -> *mut ResolvedBreakpoint_ResolvedBreakpointBuilder_6 {
        this as *mut ResolvedBreakpoint_ResolvedBreakpointBuilder_6
    }
}

impl ResolvedBreakpoint {
    #[inline]
    pub unsafe fn create() -> ResolvedBreakpoint_ResolvedBreakpointBuilder_0 {
        ResolvedBreakpoint_ResolvedBreakpointBuilder_0::new()
    }
}

impl Location {
    // ------------- Type and builder method definitions.
    //
    // These methods separate from the type declaration because of
    // https://github.com/llvm/llvm-project/issues/59966. The DevTools protocol has
    // mutually recursive types, so we cannot simply reorder the types.
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.base.vptr = &raw const Location_VTABLE.0.0.slots as *const rt::Table;
        String16::dtor(&raw mut (*this).m_scriptId);
        ProtocolObject_Location::dtor(this as *mut ProtocolObject_Location);
    }

    #[inline]
    pub unsafe fn setScriptId(this: *mut Self, value: *const String16) {
        String16::v8_inspector_op_assign_String16_ref_1bcf5(&raw mut (*this).m_scriptId, value);
    }

    #[inline]
    pub unsafe fn setLineNumber(this: *mut Self, value: i32) { (*this).m_lineNumber = value; }

    #[inline]
    pub unsafe fn setColumnNumber(this: *mut Self, value: i32) {
        (*this).m_columnNumber = optional_i32::__Cr_new_i32_ref_0_i32_ref_389_b1f9e(value);
    }
}

impl Location_LocationBuilder_0 {
    #[inline]
    pub unsafe fn setScriptId(this: *mut Self, value: *const String16) -> *mut Location_LocationBuilder_2 {
        Location::setScriptId((*this).m_result.op_arrow(), value);
        Self::castState_2(this)
    }
}

impl Location_LocationBuilder_2 {
    #[inline]
    pub unsafe fn setLineNumber(this: *mut Self, value: i32) -> *mut Location_LocationBuilder_6 {
        Location::setLineNumber((*this).m_result.op_arrow(), value);
        Self::castState_4(this)
    }
}

impl Location_LocationBuilder_6 {
    #[inline]
    pub unsafe fn setColumnNumber(this: *mut Self, value: i32) -> *mut Self {
        Location::setColumnNumber((*this).m_result.op_arrow(), value);
        this
    }
}

impl Location {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        *(this as *mut ProtocolObject_Location) = ProtocolObject_Location::new();
        (*this).base.base.vptr = &raw const Location_VTABLE.0.0.slots as *const rt::Table;
        String16::ctor(&raw mut (*this).m_scriptId);
        (*this).m_columnNumber = optional_i32::__Cr_new_c1160();
        (*this).m_lineNumber = 0;
    }
}

impl ScriptPosition {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        ProtocolObject_ScriptPosition::dtor(this as *mut ProtocolObject_ScriptPosition);
    }

    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: ProtocolObject_ScriptPosition::new(), m_lineNumber: 0, m_columnNumber: 0 };
        this.base.base.vptr = &raw const ScriptPosition_VTABLE.0.0.slots as *const rt::Table;
        this.m_lineNumber = 0;
        this.m_columnNumber = 0;
        this
    }
}

impl LocationRange {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.base.vptr = &raw const LocationRange_VTABLE.0.0.slots as *const rt::Table;
        unique_ptr_ScriptPosition::dtor(&raw mut (*this).m_end);
        unique_ptr_ScriptPosition::dtor(&raw mut (*this).m_start);
        String16::dtor(&raw mut (*this).m_scriptId);
        ProtocolObject_LocationRange::dtor(this as *mut ProtocolObject_LocationRange);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        *(this as *mut ProtocolObject_LocationRange) = ProtocolObject_LocationRange::new();
        (*this).base.base.vptr = &raw const LocationRange_VTABLE.0.0.slots as *const rt::Table;
        String16::ctor(&raw mut (*this).m_scriptId);
        (*this).m_start = unique_ptr_ScriptPosition::new_default_delete_ScriptPosition_0();
        (*this).m_end = unique_ptr_ScriptPosition::new_default_delete_ScriptPosition_0();
    }
}

impl CallFrame {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.base.vptr = &raw const CallFrame_VTABLE.0.0.slots as *const rt::Table;
        __Cr_unique_ptr_RemoteObject_46b3c::dtor(&raw mut (*this).m_returnValue);
        __Cr_unique_ptr_RemoteObject_46b3c::dtor(&raw mut (*this).m_this);
        unique_ptr_vector_unique_ptr_Scope::dtor(&raw mut (*this).m_scopeChain);
        String16::dtor(&raw mut (*this).m_url);
        unique_ptr_Location::dtor(&raw mut (*this).m_location);
        unique_ptr_Location::dtor(&raw mut (*this).m_functionLocation);
        String16::dtor(&raw mut (*this).m_functionName);
        String16::dtor(&raw mut (*this).m_callFrameId);
        v8_crdtp_ProtocolObject_CallFrame_b4d00::dtor(this as *mut v8_crdtp_ProtocolObject_CallFrame_b4d00);
    }

    #[inline]
    pub unsafe fn setCallFrameId(this: *mut Self, value: *const String16) {
        String16::v8_inspector_op_assign_String16_ref_1bcf5(&raw mut (*this).m_callFrameId, value);
    }

    #[inline]
    pub unsafe fn setFunctionName(this: *mut Self, value: *const String16) {
        String16::v8_inspector_op_assign_String16_ref_1bcf5(&raw mut (*this).m_functionName, value);
    }

    #[inline]
    pub unsafe fn setFunctionLocation(this: *mut Self, mut value: unique_ptr_Location) {
        let _value = rt::guard(&raw mut value);
        unique_ptr_Location::op_assign(&raw mut (*this).m_functionLocation, &raw mut value);
    }

    #[inline]
    pub unsafe fn setLocation(this: *mut Self, mut value: unique_ptr_Location) {
        let _value = rt::guard(&raw mut value);
        unique_ptr_Location::op_assign(&raw mut (*this).m_location, &raw mut value);
    }

    #[inline]
    pub unsafe fn setUrl(this: *mut Self, value: *const String16) {
        String16::v8_inspector_op_assign_String16_ref_1bcf5(&raw mut (*this).m_url, value);
    }

    #[inline]
    pub unsafe fn setScopeChain(this: *mut Self, mut value: unique_ptr_vector_unique_ptr_Scope) {
        let _value = rt::guard(&raw mut value);
        unique_ptr_vector_unique_ptr_Scope::op_assign(&raw mut (*this).m_scopeChain, &raw mut value);
    }

    #[inline]
    pub unsafe fn setThis(this: *mut Self, mut value: __Cr_unique_ptr_RemoteObject_46b3c) {
        let _value = rt::guard(&raw mut value);
        __Cr_unique_ptr_RemoteObject_46b3c::op_assign(&raw mut (*this).m_this, &raw mut value);
    }

    #[inline]
    pub unsafe fn setReturnValue(this: *mut Self, mut value: __Cr_unique_ptr_RemoteObject_46b3c) {
        let _value = rt::guard(&raw mut value);
        __Cr_unique_ptr_RemoteObject_46b3c::op_assign(&raw mut (*this).m_returnValue, &raw mut value);
    }

    #[inline]
    pub unsafe fn setCanBeRestarted(this: *mut Self, value: bool) {
        (*this).m_canBeRestarted = optional_bool::__Cr_new_bool_ref_0_bool_ref_389_2c49b(value);
    }
}

impl CallFrame_CallFrameBuilder_0 {
    #[inline]
    pub unsafe fn setCallFrameId(this: *mut Self, value: *const String16) -> *mut CallFrame_CallFrameBuilder_2 {
        CallFrame::setCallFrameId((*this).m_result.op_arrow(), value);
        Self::castState_2(this)
    }
}

impl CallFrame_CallFrameBuilder_2 {
    #[inline]
    pub unsafe fn setFunctionName(this: *mut Self, value: *const String16) -> *mut CallFrame_CallFrameBuilder_6 {
        CallFrame::setFunctionName((*this).m_result.op_arrow(), value);
        Self::castState_4(this)
    }
}

impl CallFrame_CallFrameBuilder_6 {
    #[inline]
    pub unsafe fn setLocation(this: *mut Self, mut value: unique_ptr_Location) -> *mut CallFrame_CallFrameBuilder_14 {
        let _value = rt::guard(&raw mut value);
        CallFrame::setLocation((*this).m_result.op_arrow(), unique_ptr_Location::new(&raw mut value));
        Self::castState_8(this)
    }
}

impl CallFrame_CallFrameBuilder_14 {
    #[inline]
    pub unsafe fn setUrl(this: *mut Self, value: *const String16) -> *mut CallFrame_CallFrameBuilder_30 {
        CallFrame::setUrl((*this).m_result.op_arrow(), value);
        Self::castState_16(this)
    }
}

impl CallFrame_CallFrameBuilder_30 {
    #[inline]
    pub unsafe fn setScopeChain(
        this: *mut Self,
        mut value: unique_ptr_vector_unique_ptr_Scope,
    ) -> *mut CallFrame_CallFrameBuilder_62 {
        let _value = rt::guard(&raw mut value);
        CallFrame::setScopeChain((*this).m_result.op_arrow(), unique_ptr_vector_unique_ptr_Scope::new(&raw mut value));
        Self::castState_32(this)
    }
}

impl CallFrame_CallFrameBuilder_62 {
    #[inline]
    pub unsafe fn setThis(
        this: *mut Self,
        mut value: __Cr_unique_ptr_RemoteObject_46b3c,
    ) -> *mut CallFrame_CallFrameBuilder_126 {
        let _value = rt::guard(&raw mut value);
        CallFrame::setThis((*this).m_result.op_arrow(), __Cr_unique_ptr_RemoteObject_46b3c::new(&raw mut value));
        Self::castState_64(this)
    }
}

impl CallFrame_CallFrameBuilder_126 {
    #[inline]
    pub unsafe fn setCanBeRestarted(this: *mut Self, value: bool) -> *mut Self {
        CallFrame::setCanBeRestarted((*this).m_result.op_arrow(), value);
        this
    }
}

impl CallFrame {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        *(this as *mut v8_crdtp_ProtocolObject_CallFrame_b4d00) = v8_crdtp_ProtocolObject_CallFrame_b4d00::new();
        (*this).base.base.vptr = &raw const CallFrame_VTABLE.0.0.slots as *const rt::Table;
        String16::ctor(&raw mut (*this).m_callFrameId);
        String16::ctor(&raw mut (*this).m_functionName);
        (*this).m_functionLocation = unique_ptr_Location::new_default_delete_Location_0();
        (*this).m_location = unique_ptr_Location::new_default_delete_Location_0();
        String16::ctor(&raw mut (*this).m_url);
        (*this).m_scopeChain = unique_ptr_vector_unique_ptr_Scope::new_5867();
        (*this).m_this = __Cr_unique_ptr_RemoteObject_46b3c::new_default_delete_RemoteObject_0();
        (*this).m_returnValue = __Cr_unique_ptr_RemoteObject_46b3c::new_default_delete_RemoteObject_0();
        (*this).m_canBeRestarted = optional_bool::new();
    }
}

impl Scope {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.base.vptr = &raw const Scope_VTABLE.0.0.slots as *const rt::Table;
        optional_String16::dtor(&raw mut (*this).m_emptyReason);
        unique_ptr_Location::dtor(&raw mut (*this).m_endLocation);
        unique_ptr_Location::dtor(&raw mut (*this).m_startLocation);
        optional_String16::dtor(&raw mut (*this).m_name);
        __Cr_unique_ptr_RemoteObject_46b3c::dtor(&raw mut (*this).m_object);
        String16::dtor(&raw mut (*this).m_type);
        ProtocolObject_Scope::dtor(this as *mut ProtocolObject_Scope);
    }

    #[inline]
    pub unsafe fn setType(this: *mut Self, value: *const String16) {
        String16::v8_inspector_op_assign_String16_ref_1bcf5(&raw mut (*this).m_type, value);
    }

    #[inline]
    pub unsafe fn setObject(this: *mut Self, mut value: __Cr_unique_ptr_RemoteObject_46b3c) {
        let _value = rt::guard(&raw mut value);
        __Cr_unique_ptr_RemoteObject_46b3c::op_assign(&raw mut (*this).m_object, &raw mut value);
    }

    #[inline]
    pub unsafe fn setName(this: *mut Self, value: *const String16) {
        optional_String16::__Cr_op_assign_String16_ref_0_String16_ref_444_cf981(&raw mut (*this).m_name, value);
    }

    #[inline]
    pub unsafe fn setStartLocation(this: *mut Self, mut value: unique_ptr_Location) {
        let _value = rt::guard(&raw mut value);
        unique_ptr_Location::op_assign(&raw mut (*this).m_startLocation, &raw mut value);
    }

    #[inline]
    pub unsafe fn setEndLocation(this: *mut Self, mut value: unique_ptr_Location) {
        let _value = rt::guard(&raw mut value);
        unique_ptr_Location::op_assign(&raw mut (*this).m_endLocation, &raw mut value);
    }

    #[inline]
    pub unsafe fn setEmptyReason(this: *mut Self, value: *const String16) {
        optional_String16::__Cr_op_assign_String16_ref_0_String16_ref_444_cf981(&raw mut (*this).m_emptyReason, value);
    }
}

impl Scope_ScopeBuilder_0 {
    #[inline]
    pub unsafe fn setType(this: *mut Self, value: *const String16) -> *mut Scope_ScopeBuilder_2 {
        Scope::setType((*this).m_result.op_arrow(), value);
        Self::castState_2(this)
    }
}

impl Scope_ScopeBuilder_2 {
    #[inline]
    pub unsafe fn setObject(
        this: *mut Self,
        mut value: __Cr_unique_ptr_RemoteObject_46b3c,
    ) -> *mut Scope_ScopeBuilder_6 {
        let _value = rt::guard(&raw mut value);
        Scope::setObject((*this).m_result.op_arrow(), __Cr_unique_ptr_RemoteObject_46b3c::new(&raw mut value));
        Self::castState_4(this)
    }
}

impl Scope {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        *(this as *mut ProtocolObject_Scope) = ProtocolObject_Scope::new();
        (*this).base.base.vptr = &raw const Scope_VTABLE.0.0.slots as *const rt::Table;
        String16::ctor(&raw mut (*this).m_type);
        (*this).m_object = __Cr_unique_ptr_RemoteObject_46b3c::new_default_delete_RemoteObject_0();
        (*this).m_name = optional_String16::new();
        (*this).m_startLocation = unique_ptr_Location::new_default_delete_Location_0();
        (*this).m_endLocation = unique_ptr_Location::new_default_delete_Location_0();
        (*this).m_emptyReason = optional_String16::new();
    }
}

impl SearchMatch {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base_ProtocolObject_SearchMatch.base.vptr = &raw const SearchMatch_VTABLE.0.0.slots as *const rt::Table;
        (*this).base_SearchMatch.base.vptr = &raw const SearchMatch_VTABLE.0.1.slots as *const rt::Table;
        String16::dtor(&raw mut (*this).m_lineContent);
        crate::gen_::include::inspector::Debugger::SearchMatch::dtor(&raw mut (*this).base_SearchMatch);
        ProtocolObject_SearchMatch::dtor(this as *mut ProtocolObject_SearchMatch);
    }

    #[inline]
    pub unsafe fn setLineNumber(this: *mut Self, value: f64) { (*this).m_lineNumber = value; }

    #[inline]
    pub unsafe fn setLineContent(this: *mut Self, value: *const String16) {
        String16::v8_inspector_op_assign_String16_ref_1bcf5(&raw mut (*this).m_lineContent, value);
    }
}

impl SearchMatch_SearchMatchBuilder_0 {
    #[inline]
    pub unsafe fn setLineNumber(this: *mut Self, value: f64) -> *mut SearchMatch_SearchMatchBuilder_2 {
        SearchMatch::setLineNumber((*this).m_result.op_arrow(), value);
        Self::castState_2(this)
    }
}

impl SearchMatch_SearchMatchBuilder_2 {
    #[inline]
    pub unsafe fn setLineContent(this: *mut Self, value: *const String16) -> *mut SearchMatch_SearchMatchBuilder_6 {
        SearchMatch::setLineContent((*this).m_result.op_arrow(), value);
        Self::castState_4(this)
    }
}

impl SearchMatch {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        *(this as *mut ProtocolObject_SearchMatch) = ProtocolObject_SearchMatch::new();
        (*this).base_SearchMatch = crate::gen_::include::inspector::Debugger::SearchMatch::new();
        (*this).base_ProtocolObject_SearchMatch.base.vptr = &raw const SearchMatch_VTABLE.0.0.slots as *const rt::Table;
        (*this).base_SearchMatch.base.vptr = &raw const SearchMatch_VTABLE.0.1.slots as *const rt::Table;
        String16::ctor(&raw mut (*this).m_lineContent);
        (*this).m_lineNumber = 0.0;
    }
}

impl BreakLocation {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.base.vptr = &raw const BreakLocation_VTABLE.0.0.slots as *const rt::Table;
        optional_String16::dtor(&raw mut (*this).m_type);
        String16::dtor(&raw mut (*this).m_scriptId);
        ProtocolObject_BreakLocation::dtor(this as *mut ProtocolObject_BreakLocation);
    }

    #[inline]
    pub unsafe fn setScriptId(this: *mut Self, value: *const String16) {
        String16::v8_inspector_op_assign_String16_ref_1bcf5(&raw mut (*this).m_scriptId, value);
    }

    #[inline]
    pub unsafe fn setLineNumber(this: *mut Self, value: i32) { (*this).m_lineNumber = value; }

    #[inline]
    pub unsafe fn setColumnNumber(this: *mut Self, value: i32) {
        (*this).m_columnNumber = optional_i32::__Cr_new_i32_ref_0_i32_ref_389_b1f9e(value);
    }

    #[inline]
    pub unsafe fn setType(this: *mut Self, value: *const String16) {
        optional_String16::__Cr_op_assign_String16_ref_0_String16_ref_444_cf981(&raw mut (*this).m_type, value);
    }
}

impl BreakLocation_BreakLocationBuilder_0 {
    #[inline]
    pub unsafe fn setScriptId(this: *mut Self, value: *const String16) -> *mut BreakLocation_BreakLocationBuilder_2 {
        BreakLocation::setScriptId((*this).m_result.op_arrow(), value);
        Self::castState_2(this)
    }
}

impl BreakLocation_BreakLocationBuilder_2 {
    #[inline]
    pub unsafe fn setLineNumber(this: *mut Self, value: i32) -> *mut BreakLocation_BreakLocationBuilder_6 {
        BreakLocation::setLineNumber((*this).m_result.op_arrow(), value);
        Self::castState_4(this)
    }
}

impl BreakLocation_BreakLocationBuilder_6 {
    #[inline]
    pub unsafe fn setColumnNumber(this: *mut Self, value: i32) -> *mut Self {
        BreakLocation::setColumnNumber((*this).m_result.op_arrow(), value);
        this
    }
}

impl BreakLocation {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        *(this as *mut ProtocolObject_BreakLocation) = ProtocolObject_BreakLocation::new();
        (*this).base.base.vptr = &raw const BreakLocation_VTABLE.0.0.slots as *const rt::Table;
        String16::ctor(&raw mut (*this).m_scriptId);
        (*this).m_columnNumber = optional_i32::__Cr_new_c1160();
        (*this).m_type = optional_String16::new();
        (*this).m_lineNumber = 0;
    }
}

impl WasmDisassemblyChunk {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.base.vptr = &raw const WasmDisassemblyChunk_VTABLE.0.0.slots as *const rt::Table;
        unique_ptr_vector_i32::dtor(&raw mut (*this).m_bytecodeOffsets);
        unique_ptr_vector_String16::dtor(&raw mut (*this).m_lines);
        ProtocolObject_WasmDisassemblyChunk::dtor(this as *mut ProtocolObject_WasmDisassemblyChunk);
    }

    #[inline]
    pub unsafe fn setLines(this: *mut Self, mut value: unique_ptr_vector_String16) {
        let _value = rt::guard(&raw mut value);
        unique_ptr_vector_String16::op_assign(&raw mut (*this).m_lines, &raw mut value);
    }

    #[inline]
    pub unsafe fn setBytecodeOffsets(this: *mut Self, mut value: unique_ptr_vector_i32) {
        let _value = rt::guard(&raw mut value);
        unique_ptr_vector_i32::op_assign(&raw mut (*this).m_bytecodeOffsets, &raw mut value);
    }
}

impl WasmDisassemblyChunk_WasmDisassemblyChunkBuilder_4 {
    #[inline]
    pub unsafe fn setLines(
        this: *mut Self,
        mut value: unique_ptr_vector_String16,
    ) -> *mut WasmDisassemblyChunk_WasmDisassemblyChunkBuilder_6 {
        let _value = rt::guard(&raw mut value);
        WasmDisassemblyChunk::setLines((*this).m_result.op_arrow(), unique_ptr_vector_String16::new(&raw mut value));
        Self::castState_2(this)
    }
}

impl WasmDisassemblyChunk_WasmDisassemblyChunkBuilder_0 {
    #[inline]
    pub unsafe fn setBytecodeOffsets(
        this: *mut Self,
        mut value: unique_ptr_vector_i32,
    ) -> *mut WasmDisassemblyChunk_WasmDisassemblyChunkBuilder_4 {
        let _value = rt::guard(&raw mut value);
        WasmDisassemblyChunk::setBytecodeOffsets(
            (*this).m_result.op_arrow(),
            unique_ptr_vector_i32::new(&raw mut value),
        );
        Self::castState_4(this)
    }
}

impl WasmDisassemblyChunk {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self {
            base: ProtocolObject_WasmDisassemblyChunk::new(),
            m_lines: unique_ptr_vector_String16::new_default_delete_vector_String16_0(),
            m_bytecodeOffsets: unique_ptr_vector_i32::new_default_delete_vector_i32_0(),
        };
        this.base.base.vptr = &raw const WasmDisassemblyChunk_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl DebugSymbols {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.base.vptr = &raw const DebugSymbols_VTABLE.0.0.slots as *const rt::Table;
        optional_String16::dtor(&raw mut (*this).m_externalURL);
        String16::dtor(&raw mut (*this).m_type);
        ProtocolObject_DebugSymbols::dtor(this as *mut ProtocolObject_DebugSymbols);
    }

    #[inline]
    pub unsafe fn setType(this: *mut Self, value: *const String16) {
        String16::v8_inspector_op_assign_String16_ref_1bcf5(&raw mut (*this).m_type, value);
    }

    #[inline]
    pub unsafe fn setExternalURL(this: *mut Self, value: *const String16) {
        optional_String16::__Cr_op_assign_String16_ref_0_String16_ref_444_cf981(&raw mut (*this).m_externalURL, value);
    }
}

impl DebugSymbols_DebugSymbolsBuilder_0 {
    #[inline]
    pub unsafe fn setType(this: *mut Self, value: *const String16) -> *mut DebugSymbols_DebugSymbolsBuilder_2 {
        DebugSymbols::setType((*this).m_result.op_arrow(), value);
        Self::castState_2(this)
    }
}

impl DebugSymbols {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        *(this as *mut ProtocolObject_DebugSymbols) = ProtocolObject_DebugSymbols::new();
        (*this).base.base.vptr = &raw const DebugSymbols_VTABLE.0.0.slots as *const rt::Table;
        String16::ctor(&raw mut (*this).m_type);
        (*this).m_externalURL = optional_String16::new();
    }
}

impl ResolvedBreakpoint {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.base.vptr = &raw const ResolvedBreakpoint_VTABLE.0.0.slots as *const rt::Table;
        unique_ptr_Location::dtor(&raw mut (*this).m_location);
        String16::dtor(&raw mut (*this).m_breakpointId);
        ProtocolObject_ResolvedBreakpoint::dtor(this as *mut ProtocolObject_ResolvedBreakpoint);
    }

    #[inline]
    pub unsafe fn setBreakpointId(this: *mut Self, value: *const String16) {
        String16::v8_inspector_op_assign_String16_ref_1bcf5(&raw mut (*this).m_breakpointId, value);
    }

    #[inline]
    pub unsafe fn setLocation(this: *mut Self, mut value: unique_ptr_Location) {
        let _value = rt::guard(&raw mut value);
        unique_ptr_Location::op_assign(&raw mut (*this).m_location, &raw mut value);
    }
}

impl ResolvedBreakpoint_ResolvedBreakpointBuilder_0 {
    #[inline]
    pub unsafe fn setBreakpointId(
        this: *mut Self,
        value: *const String16,
    ) -> *mut ResolvedBreakpoint_ResolvedBreakpointBuilder_2 {
        ResolvedBreakpoint::setBreakpointId((*this).m_result.op_arrow(), value);
        Self::castState_2(this)
    }
}

impl ResolvedBreakpoint_ResolvedBreakpointBuilder_2 {
    #[inline]
    pub unsafe fn setLocation(
        this: *mut Self,
        mut value: unique_ptr_Location,
    ) -> *mut ResolvedBreakpoint_ResolvedBreakpointBuilder_6 {
        let _value = rt::guard(&raw mut value);
        ResolvedBreakpoint::setLocation((*this).m_result.op_arrow(), unique_ptr_Location::new(&raw mut value));
        Self::castState_4(this)
    }
}

impl ResolvedBreakpoint {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        *(this as *mut ProtocolObject_ResolvedBreakpoint) = ProtocolObject_ResolvedBreakpoint::new();
        (*this).base.base.vptr = &raw const ResolvedBreakpoint_VTABLE.0.0.slots as *const rt::Table;
        String16::ctor(&raw mut (*this).m_breakpointId);
        (*this).m_location = unique_ptr_Location::new_default_delete_Location_0();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Backend_vtable {
    pub destroy: unsafe fn(*mut Backend),
    pub delete: unsafe fn(*mut Backend),
    pub continueToLocation: unsafe fn(*mut DispatchResponse, *mut Backend, usize, *mut optional_String16),
    pub disable: unsafe fn(*mut DispatchResponse, *mut Backend),
    pub enable: unsafe fn(*mut DispatchResponse, *mut Backend, optional_f64, *mut String16),
    pub evaluateOnCallFrame: unsafe fn(
        *mut DispatchResponse,
        *mut Backend,
        *const String16,
        *const String16,
        *mut optional_String16,
        u16,
        u16,
        u16,
        u16,
        u16,
        optional_f64,
        usize,
        *mut __Cr_unique_ptr_RemoteObject_46b3c,
        *mut unique_ptr_ExceptionDetails,
    ),
    pub getPossibleBreakpoints: unsafe fn(
        *mut DispatchResponse,
        *mut Backend,
        usize,
        usize,
        u16,
        *mut unique_ptr_vector_unique_ptr_BreakLocation,
    ),
    pub getScriptSource:
        unsafe fn(*mut DispatchResponse, *mut Backend, *const String16, *mut String16, *mut optional_Binary),
    pub disassembleWasmModule: unsafe fn(
        *mut DispatchResponse,
        *mut Backend,
        *const String16,
        *mut optional_String16,
        *mut i32,
        *mut unique_ptr_vector_i32,
        *mut unique_ptr_WasmDisassemblyChunk,
    ),
    pub nextWasmDisassemblyChunk:
        unsafe fn(*mut DispatchResponse, *mut Backend, *const String16, *mut unique_ptr_WasmDisassemblyChunk),
    pub getWasmBytecode: unsafe fn(*mut DispatchResponse, *mut Backend, *const String16, *mut Binary),
    pub getStackTrace: unsafe fn(*mut DispatchResponse, *mut Backend, usize, *mut __Cr_unique_ptr_StackTrace_d8333),
    pub pause: unsafe fn(*mut DispatchResponse, *mut Backend),
    pub pauseOnAsyncCall: unsafe fn(*mut DispatchResponse, *mut Backend, usize),
    pub removeBreakpoint: unsafe fn(*mut DispatchResponse, *mut Backend, *const String16),
    pub restartFrame: unsafe fn(
        *mut DispatchResponse,
        *mut Backend,
        *const String16,
        *mut optional_String16,
        *mut __Cr_unique_ptr_vector_unique_ptr_CallFrame_9e100,
        *mut __Cr_unique_ptr_StackTrace_d8333,
        *mut __Cr_unique_ptr_StackTraceId_8b5b0,
    ),
    pub resume: unsafe fn(*mut DispatchResponse, *mut Backend, u16),
    pub searchInContent: unsafe fn(
        *mut DispatchResponse,
        *mut Backend,
        *const String16,
        *const String16,
        u16,
        u16,
        *mut unique_ptr_vector_unique_ptr_SearchMatch,
    ),
    pub setAsyncCallStackDepth: unsafe fn(*mut DispatchResponse, *mut Backend, i32),
    pub setBlackboxExecutionContexts: unsafe fn(*mut DispatchResponse, *mut Backend, usize),
    pub setBlackboxPatterns: unsafe fn(*mut DispatchResponse, *mut Backend, usize, u16),
    pub setBlackboxedRanges: unsafe fn(*mut DispatchResponse, *mut Backend, *const String16, usize),
    pub setBreakpoint: unsafe fn(
        *mut DispatchResponse,
        *mut Backend,
        usize,
        *mut optional_String16,
        *mut String16,
        *mut unique_ptr_Location,
    ),
    pub setInstrumentationBreakpoint: unsafe fn(*mut DispatchResponse, *mut Backend, *const String16, *mut String16),
    pub setBreakpointByUrl: unsafe fn(
        *mut DispatchResponse,
        *mut Backend,
        i32,
        *mut optional_String16,
        *mut optional_String16,
        *mut optional_String16,
        usize,
        *mut optional_String16,
        *const String16,
        *mut String16,
        *mut unique_ptr_vector_unique_ptr_Location,
    ),
    pub setBreakpointOnFunctionCall:
        unsafe fn(*mut DispatchResponse, *mut Backend, *const String16, *mut optional_String16, *mut String16),
    pub setBreakpointsActive: unsafe fn(*mut DispatchResponse, *mut Backend, bool),
    pub setPauseOnExceptions: unsafe fn(*mut DispatchResponse, *mut Backend, *const String16),
    pub setReturnValue: unsafe fn(*mut DispatchResponse, *mut Backend, usize),
    pub setScriptSource: unsafe fn(
        *mut DispatchResponse,
        *mut Backend,
        *const String16,
        *const String16,
        u16,
        u16,
        *mut __Cr_unique_ptr_vector_unique_ptr_CallFrame_9e100,
        *mut optional_bool,
        *mut __Cr_unique_ptr_StackTrace_d8333,
        *mut __Cr_unique_ptr_StackTraceId_8b5b0,
        *mut String16,
        *mut unique_ptr_ExceptionDetails,
    ),
    pub setSkipAllPauses: unsafe fn(*mut DispatchResponse, *mut Backend, bool),
    pub setVariableValue: unsafe fn(*mut DispatchResponse, *mut Backend, i32, *const String16, usize, *const String16),
    pub stepInto: unsafe fn(*mut DispatchResponse, *mut Backend, u16, usize),
    pub stepOut: unsafe fn(*mut DispatchResponse, *mut Backend),
    pub stepOver: unsafe fn(*mut DispatchResponse, *mut Backend, usize, usize),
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
        continueToLocation: |p0, p1, p2, p3| rt::pure_virtual(),
        disable: |p0, p1| rt::pure_virtual(),
        enable: |p0, p1, p2, p3| rt::pure_virtual(),
        evaluateOnCallFrame: |p0, p1, p2, p3, p4, p5, p6, p7, p8, p9, p10, p11, p12, p13| rt::pure_virtual(),
        getPossibleBreakpoints: |p0, p1, p2, p3, p4, p5| rt::pure_virtual(),
        getScriptSource: |p0, p1, p2, p3, p4| rt::pure_virtual(),
        disassembleWasmModule: |p0, p1, p2, p3, p4, p5, p6| rt::pure_virtual(),
        nextWasmDisassemblyChunk: |p0, p1, p2, p3| rt::pure_virtual(),
        getWasmBytecode: |p0, p1, p2, p3| rt::pure_virtual(),
        getStackTrace: |p0, p1, p2, p3| rt::pure_virtual(),
        pause: |p0, p1| rt::pure_virtual(),
        pauseOnAsyncCall: |p0, p1, p2| rt::pure_virtual(),
        removeBreakpoint: |p0, p1, p2| rt::pure_virtual(),
        restartFrame: |p0, p1, p2, p3, p4, p5, p6| rt::pure_virtual(),
        resume: |p0, p1, p2| rt::pure_virtual(),
        searchInContent: |p0, p1, p2, p3, p4, p5, p6| rt::pure_virtual(),
        setAsyncCallStackDepth: |p0, p1, p2| rt::pure_virtual(),
        setBlackboxExecutionContexts: |p0, p1, p2| rt::pure_virtual(),
        setBlackboxPatterns: |p0, p1, p2, p3| rt::pure_virtual(),
        setBlackboxedRanges: |p0, p1, p2, p3| rt::pure_virtual(),
        setBreakpoint: |p0, p1, p2, p3, p4, p5| rt::pure_virtual(),
        setInstrumentationBreakpoint: |p0, p1, p2, p3| rt::pure_virtual(),
        setBreakpointByUrl: |p0, p1, p2, p3, p4, p5, p6, p7, p8, p9, p10| rt::pure_virtual(),
        setBreakpointOnFunctionCall: |p0, p1, p2, p3, p4| rt::pure_virtual(),
        setBreakpointsActive: |p0, p1, p2| rt::pure_virtual(),
        setPauseOnExceptions: |p0, p1, p2| rt::pure_virtual(),
        setReturnValue: |p0, p1, p2| rt::pure_virtual(),
        setScriptSource: |p0, p1, p2, p3, p4, p5, p6, p7, p8, p9, p10, p11| rt::pure_virtual(),
        setSkipAllPauses: |p0, p1, p2| rt::pure_virtual(),
        setVariableValue: |p0, p1, p2, p3, p4, p5| rt::pure_virtual(),
        stepInto: |p0, p1, p2, p3| rt::pure_virtual(),
        stepOut: |p0, p1| rt::pure_virtual(),
        stepOver: |p0, p1, p2, p3| rt::pure_virtual(),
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
