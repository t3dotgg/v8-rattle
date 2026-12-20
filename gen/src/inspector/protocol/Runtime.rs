// Copyright 2016 The Chromium Authors
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From gen/src/inspector/protocol/Runtime.cpp, gen/src/inspector/protocol/Runtime.h

use crate::gen_::src::inspector::protocol::Protocol::{
    DictionaryValue, ProtocolTypeTraits_unique_ptr_DictionaryValue, ProtocolTypeTraits_unique_ptr_Value, Value,
};
use crate::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_51e9_751e9, __Cr_unique_ptr_CallFrame_2b440, __Cr_unique_ptr_DeepSerializedValue_2f7ec,
    __Cr_unique_ptr_PropertyDescriptor_dfb65, __Cr_unique_ptr_RemoteObject_1e809, __Cr_unique_ptr_RemoteObject_46b3c,
    __Cr_unique_ptr_StackTraceId_4ced2, __Cr_unique_ptr_StackTraceId_8b5b0, __Cr_unique_ptr_StackTrace_d8333,
    __Cr_unique_ptr_StackTrace_df7a0, __Cr_unique_ptr_vector_unique_ptr_CallFrame_eda78, unique_ptr_1129,
    unique_ptr_37ce, unique_ptr_AwaitPromiseCallback, unique_ptr_CallFunctionOnCallback,
    unique_ptr_CallFunctionOnCallbackImpl, unique_ptr_CustomPreview, unique_ptr_DeferredMessage,
    unique_ptr_DictionaryValue, unique_ptr_DomainDispatcher, unique_ptr_EntryPreview, unique_ptr_EvaluateCallback,
    unique_ptr_EvaluateCallbackImpl, unique_ptr_ExceptionDetails, unique_ptr_ExecutionContextDescription,
    unique_ptr_InternalPropertyDescriptor, unique_ptr_ObjectPreview, unique_ptr_PrivatePropertyDescriptor,
    unique_ptr_PropertyPreview, unique_ptr_RunScriptCallback, unique_ptr_RunScriptCallbackImpl,
    unique_ptr_Serializable, unique_ptr_SerializationOptions, unique_ptr_TerminateExecutionCallback, unique_ptr_Value,
    unique_ptr_WeakPtr, unique_ptr_f3a3, unique_ptr_vector_String16, unique_ptr_vector_unique_ptr_CallArgument,
    unique_ptr_vector_unique_ptr_EntryPreview, unique_ptr_vector_unique_ptr_RemoteObject,
};
use crate::lib::__optional::optional::{__Cr_optional_15d95, __Cr_optional_695cf, __optional_move_base_String16_0};
use crate::lib::__utility::pair::{pair_span_const_u8_member, pair_span_const_u8_span_const_u8};
use crate::lib::__vector::vector::{
    vector_JsType, vector_pair_span_const_u8_member, vector_pair_span_const_u8_span_const_u8,
    vector_unique_ptr_PropertyPreview,
};
use crate::lib::initializer_list::initializer_list;
use crate::lib::span::__Cr_span_af3c9;
use crate::src::copies::lib::__memory::unique_ptr::{
    __Cr_make_unique_DomainDispatcherImpl_0_FrontendChannel_ptr_Backend_ptr_712_99914, make_unique_0440,
    make_unique_055d, make_unique_2b0f, make_unique_dfe4, make_unique_e9f3,
};
use crate::src::inspector::string_16::String16;
use crate::src::inspector::string_util::ProtocolTypeTraits_String16;
use crate::src::inspector::v8_runtime_agent_impl::V8RuntimeAgentImpl;
use crate::third_party::inspector_protocol::crdtp::cbor::EncodeIndefiniteLengthMapStart;
use crate::third_party::inspector_protocol::crdtp::dispatch::{
    CreateNotification, DispatchResponse, Dispatchable, DomainDispatcher, DomainDispatcher_Callback,
    DomainDispatcher_Callback_vtable, DomainDispatcher_WeakPtr, UberDispatcher,
};
use crate::third_party::inspector_protocol::crdtp::find_by_first::FindByFirst_T;
use crate::third_party::inspector_protocol::crdtp::frontend_channel::{FrontendChannel, FrontendChannel_vtable};
use crate::third_party::inspector_protocol::crdtp::protocol_core::{
    ContainerSerializer, DeferredMessage, DeferredMessage_vtable, DeserializableProtocolObject, DeserializerDescriptor,
    DeserializerDescriptor_Field, DeserializerState, ObjectSerializer, ProtocolObject, ProtocolTypeTraits_bool,
    ProtocolTypeTraits_i32, ProtocolTypeTraits_optional_String16, v8_crdtp_ProtocolTypeTraits_2f2eb,
    v8_crdtp_ProtocolTypeTraits_3c3e5, v8_crdtp_ProtocolTypeTraits_f0d27,
};
use crate::third_party::inspector_protocol::crdtp::serializable::Serializable;
use crate::third_party::inspector_protocol::crdtp::span::{MakeSpan, SpanFrom};
use rt::offset_of;

// ------------- Enum values from types.

pub static Metainfo_domainName: rt::Const<[i8; 8]> = rt::Const::new(rt::chars(b"Runtime"));

pub static Metainfo_commandPrefix: rt::Const<[i8; 9]> = rt::Const::new(rt::chars(b"Runtime."));

pub static Metainfo_version: rt::Const<[i8; 4]> = rt::Const::new(rt::chars(b"1.3"));

pub static SerializationOptions_SerializationEnum_Deep: rt::Global<*const i8> = rt::Global::new(c"deep".as_ptr());

pub static SerializationOptions_SerializationEnum_Json: rt::Global<*const i8> = rt::Global::new(c"json".as_ptr());

pub static SerializationOptions_SerializationEnum_IdOnly: rt::Global<*const i8> = rt::Global::new(c"idOnly".as_ptr());

pub static SerializationOptions_deserializer_descriptor_fields: rt::Const<[DeserializerDescriptor_Field; 3]> =
    rt::Const::new([
        DeserializerDescriptor_Field {
            name: __Cr_span_af3c9::<i8, *const i8> {
                __data_: c"additionalParameters".as_ptr(),
                __size_: 20,
                _of: std::marker::PhantomData,
            },
            is_optional: true,
            deserializer: Some(SerializationOptions_deserializer_descriptor_Lambda_35::__invoke),
        },
        DeserializerDescriptor_Field {
            name: __Cr_span_af3c9::<i8, *const i8> {
                __data_: c"maxDepth".as_ptr(),
                __size_: 8,
                _of: std::marker::PhantomData,
            },
            is_optional: true,
            deserializer: Some(SerializationOptions_deserializer_descriptor_Lambda_36::__invoke),
        },
        DeserializerDescriptor_Field {
            name: __Cr_span_af3c9::<i8, *const i8> {
                __data_: c"serialization".as_ptr(),
                __size_: 13,
                _of: std::marker::PhantomData,
            },
            is_optional: false,
            deserializer: Some(SerializationOptions_deserializer_descriptor_Lambda_37::__invoke),
        },
    ]);

impl SerializationOptions {
    pub unsafe fn deserializer_descriptor() -> *const DeserializerDescriptor {
        if SerializationOptions_deserializer_descriptor_s_desc_guard.begin() {
            DeserializerDescriptor::ctor(
                SerializationOptions_deserializer_descriptor_s_desc.start(),
                SerializationOptions_deserializer_descriptor_fields.p() as *const DeserializerDescriptor_Field,
                size_of::<[DeserializerDescriptor_Field; 3]>() / size_of::<DeserializerDescriptor_Field>(),
            );
            SerializationOptions_deserializer_descriptor_s_desc_guard.end();
        }
        SerializationOptions_deserializer_descriptor_s_desc.p()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SerializationOptions_deserializer_descriptor_Lambda_35 {
    pub _empty: u8,
}

impl SerializationOptions_deserializer_descriptor_Lambda_35 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraits_unique_ptr_DictionaryValue::Deserialize(
            __state,
            &raw mut (*(__obj as *mut SerializationOptions)).m_additionalParameters,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SerializationOptions_deserializer_descriptor_Lambda_36 {
    pub _empty: u8,
}

impl SerializationOptions_deserializer_descriptor_Lambda_36 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        v8_crdtp_ProtocolTypeTraits_2f2eb::<__Cr_optional_15d95<i32>>::Deserialize_optional_i32_ptr(
            __state,
            &raw mut (*(__obj as *mut SerializationOptions)).m_maxDepth,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SerializationOptions_deserializer_descriptor_Lambda_37 {
    pub _empty: u8,
}

impl SerializationOptions_deserializer_descriptor_Lambda_37 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraits_String16::Deserialize(
            __state,
            &raw mut (*(__obj as *mut SerializationOptions)).m_serialization,
        )
    }
}

pub static SerializationOptions_deserializer_descriptor_s_desc: rt::Late<DeserializerDescriptor> = rt::Late::zeroed();

pub static SerializationOptions_deserializer_descriptor_s_desc_guard: rt::StaticGuard = rt::StaticGuard::new();

impl SerializationOptions {
    pub unsafe fn AppendSerialized(this: *const Self, bytes: *mut vector_JsType) {
        rt::local!(serializer, ContainerSerializer);
        ContainerSerializer::ctor(serializer, bytes, EncodeIndefiniteLengthMapStart());
        ContainerSerializer::AddField_String16(
            serializer,
            MakeSpan::<14>(rt::literal(b"serialization\0")),
            &raw const (*this).m_serialization,
        );
        ContainerSerializer::AddField_i32_optional_i32_ref(
            serializer,
            MakeSpan::<9>(rt::literal(b"maxDepth\0")),
            &raw const (*this).m_maxDepth,
        );
        ContainerSerializer::AddField_DictionaryValue_unique_ptr_DictionaryValue_ref(
            serializer,
            MakeSpan::<21>(rt::literal(b"additionalParameters\0")),
            (*this).m_additionalParameters,
        );
        ContainerSerializer::EncodeStop(serializer);
    }
}

pub static DeepSerializedValue_TypeEnum_Undefined: rt::Global<*const i8> = rt::Global::new(c"undefined".as_ptr());

pub static DeepSerializedValue_TypeEnum_Null: rt::Global<*const i8> = rt::Global::new(c"null".as_ptr());

pub static DeepSerializedValue_TypeEnum_String_: rt::Global<*const i8> = rt::Global::new(c"string".as_ptr());

pub static DeepSerializedValue_TypeEnum_Number: rt::Global<*const i8> = rt::Global::new(c"number".as_ptr());

pub static DeepSerializedValue_TypeEnum_Boolean: rt::Global<*const i8> = rt::Global::new(c"boolean".as_ptr());

pub static DeepSerializedValue_TypeEnum_Bigint: rt::Global<*const i8> = rt::Global::new(c"bigint".as_ptr());

pub static DeepSerializedValue_TypeEnum_Regexp: rt::Global<*const i8> = rt::Global::new(c"regexp".as_ptr());

pub static DeepSerializedValue_TypeEnum_Date: rt::Global<*const i8> = rt::Global::new(c"date".as_ptr());

pub static DeepSerializedValue_TypeEnum_Symbol: rt::Global<*const i8> = rt::Global::new(c"symbol".as_ptr());

pub static DeepSerializedValue_TypeEnum_Array: rt::Global<*const i8> = rt::Global::new(c"array".as_ptr());

pub static DeepSerializedValue_TypeEnum_Object: rt::Global<*const i8> = rt::Global::new(c"object".as_ptr());

pub static DeepSerializedValue_TypeEnum_Function: rt::Global<*const i8> = rt::Global::new(c"function".as_ptr());

pub static DeepSerializedValue_TypeEnum_Map: rt::Global<*const i8> = rt::Global::new(c"map".as_ptr());

pub static DeepSerializedValue_TypeEnum_Set: rt::Global<*const i8> = rt::Global::new(c"set".as_ptr());

pub static DeepSerializedValue_TypeEnum_Weakmap: rt::Global<*const i8> = rt::Global::new(c"weakmap".as_ptr());

pub static DeepSerializedValue_TypeEnum_Weakset: rt::Global<*const i8> = rt::Global::new(c"weakset".as_ptr());

pub static DeepSerializedValue_TypeEnum_Error: rt::Global<*const i8> = rt::Global::new(c"error".as_ptr());

pub static DeepSerializedValue_TypeEnum_Proxy: rt::Global<*const i8> = rt::Global::new(c"proxy".as_ptr());

pub static DeepSerializedValue_TypeEnum_Promise: rt::Global<*const i8> = rt::Global::new(c"promise".as_ptr());

pub static DeepSerializedValue_TypeEnum_Typedarray: rt::Global<*const i8> = rt::Global::new(c"typedarray".as_ptr());

pub static DeepSerializedValue_TypeEnum_Arraybuffer: rt::Global<*const i8> = rt::Global::new(c"arraybuffer".as_ptr());

pub static DeepSerializedValue_TypeEnum_Node: rt::Global<*const i8> = rt::Global::new(c"node".as_ptr());

pub static DeepSerializedValue_TypeEnum_Window: rt::Global<*const i8> = rt::Global::new(c"window".as_ptr());

pub static DeepSerializedValue_TypeEnum_Generator: rt::Global<*const i8> = rt::Global::new(c"generator".as_ptr());

pub static DeepSerializedValue_deserializer_descriptor_fields: rt::Const<[DeserializerDescriptor_Field; 4]> =
    rt::Const::new([
        DeserializerDescriptor_Field {
            name: __Cr_span_af3c9::<i8, *const i8> {
                __data_: c"objectId".as_ptr(),
                __size_: 8,
                _of: std::marker::PhantomData,
            },
            is_optional: true,
            deserializer: Some(DeepSerializedValue_deserializer_descriptor_Lambda_73::__invoke),
        },
        DeserializerDescriptor_Field {
            name: __Cr_span_af3c9::<i8, *const i8> {
                __data_: c"type".as_ptr(),
                __size_: 4,
                _of: std::marker::PhantomData,
            },
            is_optional: false,
            deserializer: Some(DeepSerializedValue_deserializer_descriptor_Lambda_74::__invoke),
        },
        DeserializerDescriptor_Field {
            name: __Cr_span_af3c9::<i8, *const i8> {
                __data_: c"value".as_ptr(),
                __size_: 5,
                _of: std::marker::PhantomData,
            },
            is_optional: true,
            deserializer: Some(DeepSerializedValue_deserializer_descriptor_Lambda_75::__invoke),
        },
        DeserializerDescriptor_Field {
            name: __Cr_span_af3c9::<i8, *const i8> {
                __data_: c"weakLocalObjectReference".as_ptr(),
                __size_: 24,
                _of: std::marker::PhantomData,
            },
            is_optional: true,
            deserializer: Some(DeepSerializedValue_deserializer_descriptor_Lambda_76::__invoke),
        },
    ]);

impl DeepSerializedValue {
    pub unsafe fn deserializer_descriptor() -> *const DeserializerDescriptor {
        if DeepSerializedValue_deserializer_descriptor_s_desc_guard.begin() {
            DeserializerDescriptor::ctor(
                DeepSerializedValue_deserializer_descriptor_s_desc.start(),
                DeepSerializedValue_deserializer_descriptor_fields.p() as *const DeserializerDescriptor_Field,
                size_of::<[DeserializerDescriptor_Field; 4]>() / size_of::<DeserializerDescriptor_Field>(),
            );
            DeepSerializedValue_deserializer_descriptor_s_desc_guard.end();
        }
        DeepSerializedValue_deserializer_descriptor_s_desc.p()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeepSerializedValue_deserializer_descriptor_Lambda_73 {
    pub _empty: u8,
}

impl DeepSerializedValue_deserializer_descriptor_Lambda_73 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraits_optional_String16::Deserialize_optional_String16_ptr(
            __state,
            &raw mut (*(__obj as *mut DeepSerializedValue)).m_objectId,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeepSerializedValue_deserializer_descriptor_Lambda_74 {
    pub _empty: u8,
}

impl DeepSerializedValue_deserializer_descriptor_Lambda_74 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraits_String16::Deserialize(__state, &raw mut (*(__obj as *mut DeepSerializedValue)).m_type)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeepSerializedValue_deserializer_descriptor_Lambda_75 {
    pub _empty: u8,
}

impl DeepSerializedValue_deserializer_descriptor_Lambda_75 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraits_unique_ptr_Value::Deserialize(
            __state,
            &raw mut (*(__obj as *mut DeepSerializedValue)).m_value,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeepSerializedValue_deserializer_descriptor_Lambda_76 {
    pub _empty: u8,
}

impl DeepSerializedValue_deserializer_descriptor_Lambda_76 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        v8_crdtp_ProtocolTypeTraits_2f2eb::<__Cr_optional_15d95<i32>>::Deserialize_optional_i32_ptr(
            __state,
            &raw mut (*(__obj as *mut DeepSerializedValue)).m_weakLocalObjectReference,
        )
    }
}

pub static DeepSerializedValue_deserializer_descriptor_s_desc: rt::Late<DeserializerDescriptor> = rt::Late::zeroed();

pub static DeepSerializedValue_deserializer_descriptor_s_desc_guard: rt::StaticGuard = rt::StaticGuard::new();

impl DeepSerializedValue {
    pub unsafe fn AppendSerialized(this: *const Self, bytes: *mut vector_JsType) {
        rt::local!(serializer, ContainerSerializer);
        ContainerSerializer::ctor(serializer, bytes, EncodeIndefiniteLengthMapStart());
        ContainerSerializer::AddField_String16(
            serializer,
            MakeSpan::<5>(rt::literal(b"type\0")),
            &raw const (*this).m_type,
        );
        ContainerSerializer::AddField_Value_unique_ptr_Value_ref(
            serializer,
            MakeSpan::<6>(rt::literal(b"value\0")),
            (*this).m_value,
        );
        ContainerSerializer::AddField_String16_optional_String16_ref(
            serializer,
            MakeSpan::<9>(rt::literal(b"objectId\0")),
            &raw const (*this).m_objectId,
        );
        ContainerSerializer::AddField_i32_optional_i32_ref(
            serializer,
            MakeSpan::<25>(rt::literal(b"weakLocalObjectReference\0")),
            &raw const (*this).m_weakLocalObjectReference,
        );
        ContainerSerializer::EncodeStop(serializer);
    }
}

pub static RemoteObject_TypeEnum_Object: rt::Global<*const i8> = rt::Global::new(c"object".as_ptr());

pub static RemoteObject_TypeEnum_Function: rt::Global<*const i8> = rt::Global::new(c"function".as_ptr());

pub static RemoteObject_TypeEnum_Undefined: rt::Global<*const i8> = rt::Global::new(c"undefined".as_ptr());

pub static RemoteObject_TypeEnum_String_: rt::Global<*const i8> = rt::Global::new(c"string".as_ptr());

pub static RemoteObject_TypeEnum_Number: rt::Global<*const i8> = rt::Global::new(c"number".as_ptr());

pub static RemoteObject_TypeEnum_Boolean: rt::Global<*const i8> = rt::Global::new(c"boolean".as_ptr());

pub static RemoteObject_TypeEnum_Symbol: rt::Global<*const i8> = rt::Global::new(c"symbol".as_ptr());

pub static RemoteObject_TypeEnum_Bigint: rt::Global<*const i8> = rt::Global::new(c"bigint".as_ptr());

pub static RemoteObject_SubtypeEnum_Array: rt::Global<*const i8> = rt::Global::new(c"array".as_ptr());

pub static RemoteObject_SubtypeEnum_Null: rt::Global<*const i8> = rt::Global::new(c"null".as_ptr());

pub static RemoteObject_SubtypeEnum_Node: rt::Global<*const i8> = rt::Global::new(c"node".as_ptr());

pub static RemoteObject_SubtypeEnum_Regexp: rt::Global<*const i8> = rt::Global::new(c"regexp".as_ptr());

pub static RemoteObject_SubtypeEnum_Date: rt::Global<*const i8> = rt::Global::new(c"date".as_ptr());

pub static RemoteObject_SubtypeEnum_Map: rt::Global<*const i8> = rt::Global::new(c"map".as_ptr());

pub static RemoteObject_SubtypeEnum_Set: rt::Global<*const i8> = rt::Global::new(c"set".as_ptr());

pub static RemoteObject_SubtypeEnum_Weakmap: rt::Global<*const i8> = rt::Global::new(c"weakmap".as_ptr());

pub static RemoteObject_SubtypeEnum_Weakset: rt::Global<*const i8> = rt::Global::new(c"weakset".as_ptr());

pub static RemoteObject_SubtypeEnum_Iterator_: rt::Global<*const i8> = rt::Global::new(c"iterator".as_ptr());

pub static RemoteObject_SubtypeEnum_Generator: rt::Global<*const i8> = rt::Global::new(c"generator".as_ptr());

pub static RemoteObject_SubtypeEnum_Error: rt::Global<*const i8> = rt::Global::new(c"error".as_ptr());

pub static RemoteObject_SubtypeEnum_Proxy: rt::Global<*const i8> = rt::Global::new(c"proxy".as_ptr());

pub static RemoteObject_SubtypeEnum_Promise: rt::Global<*const i8> = rt::Global::new(c"promise".as_ptr());

pub static RemoteObject_SubtypeEnum_Typedarray: rt::Global<*const i8> = rt::Global::new(c"typedarray".as_ptr());

pub static RemoteObject_SubtypeEnum_Arraybuffer: rt::Global<*const i8> = rt::Global::new(c"arraybuffer".as_ptr());

pub static RemoteObject_SubtypeEnum_Dataview: rt::Global<*const i8> = rt::Global::new(c"dataview".as_ptr());

pub static RemoteObject_SubtypeEnum_Webassemblymemory: rt::Global<*const i8> =
    rt::Global::new(c"webassemblymemory".as_ptr());

pub static RemoteObject_SubtypeEnum_Wasmvalue: rt::Global<*const i8> = rt::Global::new(c"wasmvalue".as_ptr());

pub static RemoteObject_SubtypeEnum_Deferredmodule: rt::Global<*const i8> = rt::Global::new(c"deferredmodule".as_ptr());

pub static RemoteObject_SubtypeEnum_Trustedtype: rt::Global<*const i8> = rt::Global::new(c"trustedtype".as_ptr());

pub static RemoteObject_deserializer_descriptor_fields: rt::Const<[DeserializerDescriptor_Field; 10]> =
    rt::Const::new([
        DeserializerDescriptor_Field {
            name: __Cr_span_af3c9::<i8, *const i8> {
                __data_: c"className".as_ptr(),
                __size_: 9,
                _of: std::marker::PhantomData,
            },
            is_optional: true,
            deserializer: Some(RemoteObject_deserializer_descriptor_Lambda_121::__invoke),
        },
        DeserializerDescriptor_Field {
            name: __Cr_span_af3c9::<i8, *const i8> {
                __data_: c"customPreview".as_ptr(),
                __size_: 13,
                _of: std::marker::PhantomData,
            },
            is_optional: true,
            deserializer: Some(RemoteObject_deserializer_descriptor_Lambda_122::__invoke),
        },
        DeserializerDescriptor_Field {
            name: __Cr_span_af3c9::<i8, *const i8> {
                __data_: c"deepSerializedValue".as_ptr(),
                __size_: 19,
                _of: std::marker::PhantomData,
            },
            is_optional: true,
            deserializer: Some(RemoteObject_deserializer_descriptor_Lambda_123::__invoke),
        },
        DeserializerDescriptor_Field {
            name: __Cr_span_af3c9::<i8, *const i8> {
                __data_: c"description".as_ptr(),
                __size_: 11,
                _of: std::marker::PhantomData,
            },
            is_optional: true,
            deserializer: Some(RemoteObject_deserializer_descriptor_Lambda_124::__invoke),
        },
        DeserializerDescriptor_Field {
            name: __Cr_span_af3c9::<i8, *const i8> {
                __data_: c"objectId".as_ptr(),
                __size_: 8,
                _of: std::marker::PhantomData,
            },
            is_optional: true,
            deserializer: Some(RemoteObject_deserializer_descriptor_Lambda_125::__invoke),
        },
        DeserializerDescriptor_Field {
            name: __Cr_span_af3c9::<i8, *const i8> {
                __data_: c"preview".as_ptr(),
                __size_: 7,
                _of: std::marker::PhantomData,
            },
            is_optional: true,
            deserializer: Some(RemoteObject_deserializer_descriptor_Lambda_126::__invoke),
        },
        DeserializerDescriptor_Field {
            name: __Cr_span_af3c9::<i8, *const i8> {
                __data_: c"subtype".as_ptr(),
                __size_: 7,
                _of: std::marker::PhantomData,
            },
            is_optional: true,
            deserializer: Some(RemoteObject_deserializer_descriptor_Lambda_127::__invoke),
        },
        DeserializerDescriptor_Field {
            name: __Cr_span_af3c9::<i8, *const i8> {
                __data_: c"type".as_ptr(),
                __size_: 4,
                _of: std::marker::PhantomData,
            },
            is_optional: false,
            deserializer: Some(RemoteObject_deserializer_descriptor_Lambda_128::__invoke),
        },
        DeserializerDescriptor_Field {
            name: __Cr_span_af3c9::<i8, *const i8> {
                __data_: c"unserializableValue".as_ptr(),
                __size_: 19,
                _of: std::marker::PhantomData,
            },
            is_optional: true,
            deserializer: Some(RemoteObject_deserializer_descriptor_Lambda_129::__invoke),
        },
        DeserializerDescriptor_Field {
            name: __Cr_span_af3c9::<i8, *const i8> {
                __data_: c"value".as_ptr(),
                __size_: 5,
                _of: std::marker::PhantomData,
            },
            is_optional: true,
            deserializer: Some(RemoteObject_deserializer_descriptor_Lambda_130::__invoke),
        },
    ]);

impl RemoteObject {
    pub unsafe fn deserializer_descriptor() -> *const DeserializerDescriptor {
        if RemoteObject_deserializer_descriptor_s_desc_guard.begin() {
            DeserializerDescriptor::ctor(
                RemoteObject_deserializer_descriptor_s_desc.start(),
                RemoteObject_deserializer_descriptor_fields.p() as *const DeserializerDescriptor_Field,
                size_of::<[DeserializerDescriptor_Field; 10]>() / size_of::<DeserializerDescriptor_Field>(),
            );
            RemoteObject_deserializer_descriptor_s_desc_guard.end();
        }
        RemoteObject_deserializer_descriptor_s_desc.p()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RemoteObject_deserializer_descriptor_Lambda_121 {
    pub _empty: u8,
}

impl RemoteObject_deserializer_descriptor_Lambda_121 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraits_optional_String16::Deserialize_optional_String16_ptr(
            __state,
            &raw mut (*(__obj as *mut RemoteObject)).m_className,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RemoteObject_deserializer_descriptor_Lambda_122 {
    pub _empty: u8,
}

impl RemoteObject_deserializer_descriptor_Lambda_122 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        v8_crdtp_ProtocolTypeTraits_3c3e5::<unique_ptr_CustomPreview>::Deserialize_unique_ptr_CustomPreview_ptr(
            __state,
            &raw mut (*(__obj as *mut RemoteObject)).m_customPreview,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RemoteObject_deserializer_descriptor_Lambda_123 {
    pub _empty: u8,
}

impl RemoteObject_deserializer_descriptor_Lambda_123 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        v8_crdtp_ProtocolTypeTraits_3c3e5::<__Cr_unique_ptr_DeepSerializedValue_2f7ec>::Deserialize_unique_ptr_DeepSerializedValue_ptr(__state, &raw mut (*(__obj as *mut RemoteObject)).m_deepSerializedValue)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RemoteObject_deserializer_descriptor_Lambda_124 {
    pub _empty: u8,
}

impl RemoteObject_deserializer_descriptor_Lambda_124 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraits_optional_String16::Deserialize_optional_String16_ptr(
            __state,
            &raw mut (*(__obj as *mut RemoteObject)).m_description,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RemoteObject_deserializer_descriptor_Lambda_125 {
    pub _empty: u8,
}

impl RemoteObject_deserializer_descriptor_Lambda_125 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraits_optional_String16::Deserialize_optional_String16_ptr(
            __state,
            &raw mut (*(__obj as *mut RemoteObject)).m_objectId,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RemoteObject_deserializer_descriptor_Lambda_126 {
    pub _empty: u8,
}

impl RemoteObject_deserializer_descriptor_Lambda_126 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        v8_crdtp_ProtocolTypeTraits_3c3e5::<unique_ptr_ObjectPreview>::Deserialize_unique_ptr_ObjectPreview_ptr(
            __state,
            &raw mut (*(__obj as *mut RemoteObject)).m_preview,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RemoteObject_deserializer_descriptor_Lambda_127 {
    pub _empty: u8,
}

impl RemoteObject_deserializer_descriptor_Lambda_127 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraits_optional_String16::Deserialize_optional_String16_ptr(
            __state,
            &raw mut (*(__obj as *mut RemoteObject)).m_subtype,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RemoteObject_deserializer_descriptor_Lambda_128 {
    pub _empty: u8,
}

impl RemoteObject_deserializer_descriptor_Lambda_128 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraits_String16::Deserialize(__state, &raw mut (*(__obj as *mut RemoteObject)).m_type)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RemoteObject_deserializer_descriptor_Lambda_129 {
    pub _empty: u8,
}

impl RemoteObject_deserializer_descriptor_Lambda_129 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraits_optional_String16::Deserialize_optional_String16_ptr(
            __state,
            &raw mut (*(__obj as *mut RemoteObject)).m_unserializableValue,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RemoteObject_deserializer_descriptor_Lambda_130 {
    pub _empty: u8,
}

impl RemoteObject_deserializer_descriptor_Lambda_130 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraits_unique_ptr_Value::Deserialize(__state, &raw mut (*(__obj as *mut RemoteObject)).m_value)
    }
}

pub static RemoteObject_deserializer_descriptor_s_desc: rt::Late<DeserializerDescriptor> = rt::Late::zeroed();

pub static RemoteObject_deserializer_descriptor_s_desc_guard: rt::StaticGuard = rt::StaticGuard::new();

impl RemoteObject {
    pub unsafe fn AppendSerialized(this: *const Self, bytes: *mut vector_JsType) {
        rt::local!(serializer, ContainerSerializer);
        ContainerSerializer::ctor(serializer, bytes, EncodeIndefiniteLengthMapStart());
        ContainerSerializer::AddField_String16(
            serializer,
            MakeSpan::<5>(rt::literal(b"type\0")),
            &raw const (*this).m_type,
        );
        ContainerSerializer::AddField_String16_optional_String16_ref(
            serializer,
            MakeSpan::<8>(rt::literal(b"subtype\0")),
            &raw const (*this).m_subtype,
        );
        ContainerSerializer::AddField_String16_optional_String16_ref(
            serializer,
            MakeSpan::<10>(rt::literal(b"className\0")),
            &raw const (*this).m_className,
        );
        ContainerSerializer::AddField_Value_unique_ptr_Value_ref(
            serializer,
            MakeSpan::<6>(rt::literal(b"value\0")),
            (*this).m_value,
        );
        ContainerSerializer::AddField_String16_optional_String16_ref(
            serializer,
            MakeSpan::<20>(rt::literal(b"unserializableValue\0")),
            &raw const (*this).m_unserializableValue,
        );
        ContainerSerializer::AddField_String16_optional_String16_ref(
            serializer,
            MakeSpan::<12>(rt::literal(b"description\0")),
            &raw const (*this).m_description,
        );
        ContainerSerializer::AddField_DeepSerializedValue_unique_ptr_DeepSerializedValue_ref(
            serializer,
            MakeSpan::<20>(rt::literal(b"deepSerializedValue\0")),
            (*this).m_deepSerializedValue,
        );
        ContainerSerializer::AddField_String16_optional_String16_ref(
            serializer,
            MakeSpan::<9>(rt::literal(b"objectId\0")),
            &raw const (*this).m_objectId,
        );
        ContainerSerializer::AddField_ObjectPreview_unique_ptr_ObjectPreview_ref(
            serializer,
            MakeSpan::<8>(rt::literal(b"preview\0")),
            (*this).m_preview,
        );
        ContainerSerializer::AddField_CustomPreview_unique_ptr_CustomPreview_ref(
            serializer,
            MakeSpan::<14>(rt::literal(b"customPreview\0")),
            (*this).m_customPreview,
        );
        ContainerSerializer::EncodeStop(serializer);
    }
}

impl crate::gen_::include::inspector::Runtime::RemoteObject {
    pub unsafe fn fromBinary(data: *const u8, length: usize) -> __Cr_unique_ptr_RemoteObject_1e809 {
        __Cr_unique_ptr_RemoteObject_1e809::new_RemoteObject_ee0e(
            &mut rt::scoped(DeserializableProtocolObject::<RemoteObject>::v8_crdtp_FromBinary_u8_ptr_usize_93f55(
                data, length,
            ))
            .0,
        )
    }
}

pub static CustomPreview_deserializer_descriptor_fields: rt::Const<[DeserializerDescriptor_Field; 2]> =
    rt::Const::new([
        DeserializerDescriptor_Field {
            name: __Cr_span_af3c9::<i8, *const i8> {
                __data_: c"bodyGetterId".as_ptr(),
                __size_: 12,
                _of: std::marker::PhantomData,
            },
            is_optional: true,
            deserializer: Some(CustomPreview_deserializer_descriptor_Lambda_153::__invoke),
        },
        DeserializerDescriptor_Field {
            name: __Cr_span_af3c9::<i8, *const i8> {
                __data_: c"header".as_ptr(),
                __size_: 6,
                _of: std::marker::PhantomData,
            },
            is_optional: false,
            deserializer: Some(CustomPreview_deserializer_descriptor_Lambda_154::__invoke),
        },
    ]);

impl CustomPreview {
    pub unsafe fn deserializer_descriptor() -> *const DeserializerDescriptor {
        if CustomPreview_deserializer_descriptor_s_desc_guard.begin() {
            DeserializerDescriptor::ctor(
                CustomPreview_deserializer_descriptor_s_desc.start(),
                CustomPreview_deserializer_descriptor_fields.p() as *const DeserializerDescriptor_Field,
                size_of::<[DeserializerDescriptor_Field; 2]>() / size_of::<DeserializerDescriptor_Field>(),
            );
            CustomPreview_deserializer_descriptor_s_desc_guard.end();
        }
        CustomPreview_deserializer_descriptor_s_desc.p()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CustomPreview_deserializer_descriptor_Lambda_153 {
    pub _empty: u8,
}

impl CustomPreview_deserializer_descriptor_Lambda_153 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraits_optional_String16::Deserialize_optional_String16_ptr(
            __state,
            &raw mut (*(__obj as *mut CustomPreview)).m_bodyGetterId,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CustomPreview_deserializer_descriptor_Lambda_154 {
    pub _empty: u8,
}

impl CustomPreview_deserializer_descriptor_Lambda_154 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraits_String16::Deserialize(__state, &raw mut (*(__obj as *mut CustomPreview)).m_header)
    }
}

pub static CustomPreview_deserializer_descriptor_s_desc: rt::Late<DeserializerDescriptor> = rt::Late::zeroed();

pub static CustomPreview_deserializer_descriptor_s_desc_guard: rt::StaticGuard = rt::StaticGuard::new();

impl CustomPreview {
    pub unsafe fn AppendSerialized(this: *const Self, bytes: *mut vector_JsType) {
        rt::local!(serializer, ContainerSerializer);
        ContainerSerializer::ctor(serializer, bytes, EncodeIndefiniteLengthMapStart());
        ContainerSerializer::AddField_String16(
            serializer,
            MakeSpan::<7>(rt::literal(b"header\0")),
            &raw const (*this).m_header,
        );
        ContainerSerializer::AddField_String16_optional_String16_ref(
            serializer,
            MakeSpan::<13>(rt::literal(b"bodyGetterId\0")),
            &raw const (*this).m_bodyGetterId,
        );
        ContainerSerializer::EncodeStop(serializer);
    }
}

pub static ObjectPreview_TypeEnum_Object: rt::Global<*const i8> = rt::Global::new(c"object".as_ptr());

pub static ObjectPreview_TypeEnum_Function: rt::Global<*const i8> = rt::Global::new(c"function".as_ptr());

pub static ObjectPreview_TypeEnum_Undefined: rt::Global<*const i8> = rt::Global::new(c"undefined".as_ptr());

pub static ObjectPreview_TypeEnum_String_: rt::Global<*const i8> = rt::Global::new(c"string".as_ptr());

pub static ObjectPreview_TypeEnum_Number: rt::Global<*const i8> = rt::Global::new(c"number".as_ptr());

pub static ObjectPreview_TypeEnum_Boolean: rt::Global<*const i8> = rt::Global::new(c"boolean".as_ptr());

pub static ObjectPreview_TypeEnum_Symbol: rt::Global<*const i8> = rt::Global::new(c"symbol".as_ptr());

pub static ObjectPreview_TypeEnum_Bigint: rt::Global<*const i8> = rt::Global::new(c"bigint".as_ptr());

pub static ObjectPreview_SubtypeEnum_Array: rt::Global<*const i8> = rt::Global::new(c"array".as_ptr());

pub static ObjectPreview_SubtypeEnum_Null: rt::Global<*const i8> = rt::Global::new(c"null".as_ptr());

pub static ObjectPreview_SubtypeEnum_Node: rt::Global<*const i8> = rt::Global::new(c"node".as_ptr());

pub static ObjectPreview_SubtypeEnum_Regexp: rt::Global<*const i8> = rt::Global::new(c"regexp".as_ptr());

pub static ObjectPreview_SubtypeEnum_Date: rt::Global<*const i8> = rt::Global::new(c"date".as_ptr());

pub static ObjectPreview_SubtypeEnum_Map: rt::Global<*const i8> = rt::Global::new(c"map".as_ptr());

pub static ObjectPreview_SubtypeEnum_Set: rt::Global<*const i8> = rt::Global::new(c"set".as_ptr());

pub static ObjectPreview_SubtypeEnum_Weakmap: rt::Global<*const i8> = rt::Global::new(c"weakmap".as_ptr());

pub static ObjectPreview_SubtypeEnum_Weakset: rt::Global<*const i8> = rt::Global::new(c"weakset".as_ptr());

pub static ObjectPreview_SubtypeEnum_Iterator_: rt::Global<*const i8> = rt::Global::new(c"iterator".as_ptr());

pub static ObjectPreview_SubtypeEnum_Generator: rt::Global<*const i8> = rt::Global::new(c"generator".as_ptr());

pub static ObjectPreview_SubtypeEnum_Error: rt::Global<*const i8> = rt::Global::new(c"error".as_ptr());

pub static ObjectPreview_SubtypeEnum_Proxy: rt::Global<*const i8> = rt::Global::new(c"proxy".as_ptr());

pub static ObjectPreview_SubtypeEnum_Promise: rt::Global<*const i8> = rt::Global::new(c"promise".as_ptr());

pub static ObjectPreview_SubtypeEnum_Typedarray: rt::Global<*const i8> = rt::Global::new(c"typedarray".as_ptr());

pub static ObjectPreview_SubtypeEnum_Arraybuffer: rt::Global<*const i8> = rt::Global::new(c"arraybuffer".as_ptr());

pub static ObjectPreview_SubtypeEnum_Dataview: rt::Global<*const i8> = rt::Global::new(c"dataview".as_ptr());

pub static ObjectPreview_SubtypeEnum_Webassemblymemory: rt::Global<*const i8> =
    rt::Global::new(c"webassemblymemory".as_ptr());

pub static ObjectPreview_SubtypeEnum_Wasmvalue: rt::Global<*const i8> = rt::Global::new(c"wasmvalue".as_ptr());

pub static ObjectPreview_SubtypeEnum_Deferredmodule: rt::Global<*const i8> =
    rt::Global::new(c"deferredmodule".as_ptr());

pub static ObjectPreview_SubtypeEnum_Trustedtype: rt::Global<*const i8> = rt::Global::new(c"trustedtype".as_ptr());

pub static ObjectPreview_deserializer_descriptor_fields: rt::Const<[DeserializerDescriptor_Field; 6]> =
    rt::Const::new([
        DeserializerDescriptor_Field {
            name: __Cr_span_af3c9::<i8, *const i8> {
                __data_: c"description".as_ptr(),
                __size_: 11,
                _of: std::marker::PhantomData,
            },
            is_optional: true,
            deserializer: Some(ObjectPreview_deserializer_descriptor_Lambda_195::__invoke),
        },
        DeserializerDescriptor_Field {
            name: __Cr_span_af3c9::<i8, *const i8> {
                __data_: c"entries".as_ptr(),
                __size_: 7,
                _of: std::marker::PhantomData,
            },
            is_optional: true,
            deserializer: Some(ObjectPreview_deserializer_descriptor_Lambda_196::__invoke),
        },
        DeserializerDescriptor_Field {
            name: __Cr_span_af3c9::<i8, *const i8> {
                __data_: c"overflow".as_ptr(),
                __size_: 8,
                _of: std::marker::PhantomData,
            },
            is_optional: false,
            deserializer: Some(ObjectPreview_deserializer_descriptor_Lambda_197::__invoke),
        },
        DeserializerDescriptor_Field {
            name: __Cr_span_af3c9::<i8, *const i8> {
                __data_: c"properties".as_ptr(),
                __size_: 10,
                _of: std::marker::PhantomData,
            },
            is_optional: false,
            deserializer: Some(ObjectPreview_deserializer_descriptor_Lambda_198::__invoke),
        },
        DeserializerDescriptor_Field {
            name: __Cr_span_af3c9::<i8, *const i8> {
                __data_: c"subtype".as_ptr(),
                __size_: 7,
                _of: std::marker::PhantomData,
            },
            is_optional: true,
            deserializer: Some(ObjectPreview_deserializer_descriptor_Lambda_199::__invoke),
        },
        DeserializerDescriptor_Field {
            name: __Cr_span_af3c9::<i8, *const i8> {
                __data_: c"type".as_ptr(),
                __size_: 4,
                _of: std::marker::PhantomData,
            },
            is_optional: false,
            deserializer: Some(ObjectPreview_deserializer_descriptor_Lambda_200::__invoke),
        },
    ]);

impl ObjectPreview {
    pub unsafe fn deserializer_descriptor() -> *const DeserializerDescriptor {
        if ObjectPreview_deserializer_descriptor_s_desc_guard.begin() {
            DeserializerDescriptor::ctor(
                ObjectPreview_deserializer_descriptor_s_desc.start(),
                ObjectPreview_deserializer_descriptor_fields.p() as *const DeserializerDescriptor_Field,
                size_of::<[DeserializerDescriptor_Field; 6]>() / size_of::<DeserializerDescriptor_Field>(),
            );
            ObjectPreview_deserializer_descriptor_s_desc_guard.end();
        }
        ObjectPreview_deserializer_descriptor_s_desc.p()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectPreview_deserializer_descriptor_Lambda_195 {
    pub _empty: u8,
}

impl ObjectPreview_deserializer_descriptor_Lambda_195 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraits_optional_String16::Deserialize_optional_String16_ptr(
            __state,
            &raw mut (*(__obj as *mut ObjectPreview)).m_description,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectPreview_deserializer_descriptor_Lambda_196 {
    pub _empty: u8,
}

impl ObjectPreview_deserializer_descriptor_Lambda_196 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        v8_crdtp_ProtocolTypeTraits_f0d27::<unique_ptr_vector_unique_ptr_EntryPreview>::Deserialize_unique_ptr_vector_unique_ptr_EntryPreview_ptr(__state, &raw mut (*(__obj as *mut ObjectPreview)).m_entries)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectPreview_deserializer_descriptor_Lambda_197 {
    pub _empty: u8,
}

impl ObjectPreview_deserializer_descriptor_Lambda_197 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraits_bool::Deserialize(__state, &raw mut (*(__obj as *mut ObjectPreview)).m_overflow)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectPreview_deserializer_descriptor_Lambda_198 {
    pub _empty: u8,
}

impl ObjectPreview_deserializer_descriptor_Lambda_198 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        v8_crdtp_ProtocolTypeTraits_f0d27::<unique_ptr_1129>::Deserialize(
            __state,
            &raw mut (*(__obj as *mut ObjectPreview)).m_properties,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectPreview_deserializer_descriptor_Lambda_199 {
    pub _empty: u8,
}

impl ObjectPreview_deserializer_descriptor_Lambda_199 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraits_optional_String16::Deserialize_optional_String16_ptr(
            __state,
            &raw mut (*(__obj as *mut ObjectPreview)).m_subtype,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectPreview_deserializer_descriptor_Lambda_200 {
    pub _empty: u8,
}

impl ObjectPreview_deserializer_descriptor_Lambda_200 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraits_String16::Deserialize(__state, &raw mut (*(__obj as *mut ObjectPreview)).m_type)
    }
}

pub static ObjectPreview_deserializer_descriptor_s_desc: rt::Late<DeserializerDescriptor> = rt::Late::zeroed();

pub static ObjectPreview_deserializer_descriptor_s_desc_guard: rt::StaticGuard = rt::StaticGuard::new();

impl ObjectPreview {
    pub unsafe fn AppendSerialized(this: *const Self, bytes: *mut vector_JsType) {
        rt::local!(serializer, ContainerSerializer);
        ContainerSerializer::ctor(serializer, bytes, EncodeIndefiniteLengthMapStart());
        ContainerSerializer::AddField_String16(
            serializer,
            MakeSpan::<5>(rt::literal(b"type\0")),
            &raw const (*this).m_type,
        );
        ContainerSerializer::AddField_String16_optional_String16_ref(
            serializer,
            MakeSpan::<8>(rt::literal(b"subtype\0")),
            &raw const (*this).m_subtype,
        );
        ContainerSerializer::AddField_String16_optional_String16_ref(
            serializer,
            MakeSpan::<12>(rt::literal(b"description\0")),
            &raw const (*this).m_description,
        );
        ContainerSerializer::AddField_bool(
            serializer,
            MakeSpan::<9>(rt::literal(b"overflow\0")),
            &raw const (*this).m_overflow,
        );
        ContainerSerializer::AddField_7562(
            serializer,
            MakeSpan::<11>(rt::literal(b"properties\0")),
            (*this).m_properties,
        );
        ContainerSerializer::AddField_vector_unique_ptr_EntryPreview_unique_ptr_vector_unique_ptr_EntryPreview_ref(
            serializer,
            MakeSpan::<8>(rt::literal(b"entries\0")),
            (*this).m_entries,
        );
        ContainerSerializer::EncodeStop(serializer);
    }
}

pub static PropertyPreview_TypeEnum_Object: rt::Global<*const i8> = rt::Global::new(c"object".as_ptr());

pub static PropertyPreview_TypeEnum_Function: rt::Global<*const i8> = rt::Global::new(c"function".as_ptr());

pub static PropertyPreview_TypeEnum_Undefined: rt::Global<*const i8> = rt::Global::new(c"undefined".as_ptr());

pub static PropertyPreview_TypeEnum_String_: rt::Global<*const i8> = rt::Global::new(c"string".as_ptr());

pub static PropertyPreview_TypeEnum_Number: rt::Global<*const i8> = rt::Global::new(c"number".as_ptr());

pub static PropertyPreview_TypeEnum_Boolean: rt::Global<*const i8> = rt::Global::new(c"boolean".as_ptr());

pub static PropertyPreview_TypeEnum_Symbol: rt::Global<*const i8> = rt::Global::new(c"symbol".as_ptr());

pub static PropertyPreview_TypeEnum_Accessor: rt::Global<*const i8> = rt::Global::new(c"accessor".as_ptr());

pub static PropertyPreview_TypeEnum_Bigint: rt::Global<*const i8> = rt::Global::new(c"bigint".as_ptr());

pub static PropertyPreview_SubtypeEnum_Array: rt::Global<*const i8> = rt::Global::new(c"array".as_ptr());

pub static PropertyPreview_SubtypeEnum_Null: rt::Global<*const i8> = rt::Global::new(c"null".as_ptr());

pub static PropertyPreview_SubtypeEnum_Node: rt::Global<*const i8> = rt::Global::new(c"node".as_ptr());

pub static PropertyPreview_SubtypeEnum_Regexp: rt::Global<*const i8> = rt::Global::new(c"regexp".as_ptr());

pub static PropertyPreview_SubtypeEnum_Date: rt::Global<*const i8> = rt::Global::new(c"date".as_ptr());

pub static PropertyPreview_SubtypeEnum_Map: rt::Global<*const i8> = rt::Global::new(c"map".as_ptr());

pub static PropertyPreview_SubtypeEnum_Set: rt::Global<*const i8> = rt::Global::new(c"set".as_ptr());

pub static PropertyPreview_SubtypeEnum_Weakmap: rt::Global<*const i8> = rt::Global::new(c"weakmap".as_ptr());

pub static PropertyPreview_SubtypeEnum_Weakset: rt::Global<*const i8> = rt::Global::new(c"weakset".as_ptr());

pub static PropertyPreview_SubtypeEnum_Iterator_: rt::Global<*const i8> = rt::Global::new(c"iterator".as_ptr());

pub static PropertyPreview_SubtypeEnum_Generator: rt::Global<*const i8> = rt::Global::new(c"generator".as_ptr());

pub static PropertyPreview_SubtypeEnum_Error: rt::Global<*const i8> = rt::Global::new(c"error".as_ptr());

pub static PropertyPreview_SubtypeEnum_Proxy: rt::Global<*const i8> = rt::Global::new(c"proxy".as_ptr());

pub static PropertyPreview_SubtypeEnum_Promise: rt::Global<*const i8> = rt::Global::new(c"promise".as_ptr());

pub static PropertyPreview_SubtypeEnum_Typedarray: rt::Global<*const i8> = rt::Global::new(c"typedarray".as_ptr());

pub static PropertyPreview_SubtypeEnum_Arraybuffer: rt::Global<*const i8> = rt::Global::new(c"arraybuffer".as_ptr());

pub static PropertyPreview_SubtypeEnum_Dataview: rt::Global<*const i8> = rt::Global::new(c"dataview".as_ptr());

pub static PropertyPreview_SubtypeEnum_Webassemblymemory: rt::Global<*const i8> =
    rt::Global::new(c"webassemblymemory".as_ptr());

pub static PropertyPreview_SubtypeEnum_Wasmvalue: rt::Global<*const i8> = rt::Global::new(c"wasmvalue".as_ptr());

pub static PropertyPreview_SubtypeEnum_Deferredmodule: rt::Global<*const i8> =
    rt::Global::new(c"deferredmodule".as_ptr());

pub static PropertyPreview_SubtypeEnum_Trustedtype: rt::Global<*const i8> = rt::Global::new(c"trustedtype".as_ptr());

pub static PropertyPreview_deserializer_descriptor_fields: rt::Const<[DeserializerDescriptor_Field; 5]> =
    rt::Const::new([
        DeserializerDescriptor_Field {
            name: __Cr_span_af3c9::<i8, *const i8> {
                __data_: c"name".as_ptr(),
                __size_: 4,
                _of: std::marker::PhantomData,
            },
            is_optional: false,
            deserializer: Some(PropertyPreview_deserializer_descriptor_Lambda_246::__invoke),
        },
        DeserializerDescriptor_Field {
            name: __Cr_span_af3c9::<i8, *const i8> {
                __data_: c"subtype".as_ptr(),
                __size_: 7,
                _of: std::marker::PhantomData,
            },
            is_optional: true,
            deserializer: Some(PropertyPreview_deserializer_descriptor_Lambda_247::__invoke),
        },
        DeserializerDescriptor_Field {
            name: __Cr_span_af3c9::<i8, *const i8> {
                __data_: c"type".as_ptr(),
                __size_: 4,
                _of: std::marker::PhantomData,
            },
            is_optional: false,
            deserializer: Some(PropertyPreview_deserializer_descriptor_Lambda_248::__invoke),
        },
        DeserializerDescriptor_Field {
            name: __Cr_span_af3c9::<i8, *const i8> {
                __data_: c"value".as_ptr(),
                __size_: 5,
                _of: std::marker::PhantomData,
            },
            is_optional: true,
            deserializer: Some(PropertyPreview_deserializer_descriptor_Lambda_249::__invoke),
        },
        DeserializerDescriptor_Field {
            name: __Cr_span_af3c9::<i8, *const i8> {
                __data_: c"valuePreview".as_ptr(),
                __size_: 12,
                _of: std::marker::PhantomData,
            },
            is_optional: true,
            deserializer: Some(PropertyPreview_deserializer_descriptor_Lambda_250::__invoke),
        },
    ]);

impl PropertyPreview {
    pub unsafe fn deserializer_descriptor() -> *const DeserializerDescriptor {
        if PropertyPreview_deserializer_descriptor_s_desc_guard.begin() {
            DeserializerDescriptor::ctor(
                PropertyPreview_deserializer_descriptor_s_desc.start(),
                PropertyPreview_deserializer_descriptor_fields.p() as *const DeserializerDescriptor_Field,
                size_of::<[DeserializerDescriptor_Field; 5]>() / size_of::<DeserializerDescriptor_Field>(),
            );
            PropertyPreview_deserializer_descriptor_s_desc_guard.end();
        }
        PropertyPreview_deserializer_descriptor_s_desc.p()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PropertyPreview_deserializer_descriptor_Lambda_246 {
    pub _empty: u8,
}

impl PropertyPreview_deserializer_descriptor_Lambda_246 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraits_String16::Deserialize(__state, &raw mut (*(__obj as *mut PropertyPreview)).m_name)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PropertyPreview_deserializer_descriptor_Lambda_247 {
    pub _empty: u8,
}

impl PropertyPreview_deserializer_descriptor_Lambda_247 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraits_optional_String16::Deserialize_optional_String16_ptr(
            __state,
            &raw mut (*(__obj as *mut PropertyPreview)).m_subtype,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PropertyPreview_deserializer_descriptor_Lambda_248 {
    pub _empty: u8,
}

impl PropertyPreview_deserializer_descriptor_Lambda_248 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraits_String16::Deserialize(__state, &raw mut (*(__obj as *mut PropertyPreview)).m_type)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PropertyPreview_deserializer_descriptor_Lambda_249 {
    pub _empty: u8,
}

impl PropertyPreview_deserializer_descriptor_Lambda_249 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraits_optional_String16::Deserialize_optional_String16_ptr(
            __state,
            &raw mut (*(__obj as *mut PropertyPreview)).m_value,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PropertyPreview_deserializer_descriptor_Lambda_250 {
    pub _empty: u8,
}

impl PropertyPreview_deserializer_descriptor_Lambda_250 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        v8_crdtp_ProtocolTypeTraits_3c3e5::<unique_ptr_ObjectPreview>::Deserialize_unique_ptr_ObjectPreview_ptr(
            __state,
            &raw mut (*(__obj as *mut PropertyPreview)).m_valuePreview,
        )
    }
}

pub static PropertyPreview_deserializer_descriptor_s_desc: rt::Late<DeserializerDescriptor> = rt::Late::zeroed();

pub static PropertyPreview_deserializer_descriptor_s_desc_guard: rt::StaticGuard = rt::StaticGuard::new();

impl PropertyPreview {
    pub unsafe fn AppendSerialized(this: *const Self, bytes: *mut vector_JsType) {
        rt::local!(serializer, ContainerSerializer);
        ContainerSerializer::ctor(serializer, bytes, EncodeIndefiniteLengthMapStart());
        ContainerSerializer::AddField_String16(
            serializer,
            MakeSpan::<5>(rt::literal(b"name\0")),
            &raw const (*this).m_name,
        );
        ContainerSerializer::AddField_String16(
            serializer,
            MakeSpan::<5>(rt::literal(b"type\0")),
            &raw const (*this).m_type,
        );
        ContainerSerializer::AddField_String16_optional_String16_ref(
            serializer,
            MakeSpan::<6>(rt::literal(b"value\0")),
            &raw const (*this).m_value,
        );
        ContainerSerializer::AddField_ObjectPreview_unique_ptr_ObjectPreview_ref(
            serializer,
            MakeSpan::<13>(rt::literal(b"valuePreview\0")),
            (*this).m_valuePreview,
        );
        ContainerSerializer::AddField_String16_optional_String16_ref(
            serializer,
            MakeSpan::<8>(rt::literal(b"subtype\0")),
            &raw const (*this).m_subtype,
        );
        ContainerSerializer::EncodeStop(serializer);
    }
}

pub static EntryPreview_deserializer_descriptor_fields: rt::Const<[DeserializerDescriptor_Field; 2]> =
    rt::Const::new([
        DeserializerDescriptor_Field {
            name: __Cr_span_af3c9::<i8, *const i8> {
                __data_: c"key".as_ptr(),
                __size_: 3,
                _of: std::marker::PhantomData,
            },
            is_optional: true,
            deserializer: Some(EntryPreview_deserializer_descriptor_Lambda_263::__invoke),
        },
        DeserializerDescriptor_Field {
            name: __Cr_span_af3c9::<i8, *const i8> {
                __data_: c"value".as_ptr(),
                __size_: 5,
                _of: std::marker::PhantomData,
            },
            is_optional: false,
            deserializer: Some(EntryPreview_deserializer_descriptor_Lambda_264::__invoke),
        },
    ]);

impl EntryPreview {
    pub unsafe fn deserializer_descriptor() -> *const DeserializerDescriptor {
        if EntryPreview_deserializer_descriptor_s_desc_guard.begin() {
            DeserializerDescriptor::ctor(
                EntryPreview_deserializer_descriptor_s_desc.start(),
                EntryPreview_deserializer_descriptor_fields.p() as *const DeserializerDescriptor_Field,
                size_of::<[DeserializerDescriptor_Field; 2]>() / size_of::<DeserializerDescriptor_Field>(),
            );
            EntryPreview_deserializer_descriptor_s_desc_guard.end();
        }
        EntryPreview_deserializer_descriptor_s_desc.p()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EntryPreview_deserializer_descriptor_Lambda_263 {
    pub _empty: u8,
}

impl EntryPreview_deserializer_descriptor_Lambda_263 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        v8_crdtp_ProtocolTypeTraits_3c3e5::<unique_ptr_ObjectPreview>::Deserialize_unique_ptr_ObjectPreview_ptr(
            __state,
            &raw mut (*(__obj as *mut EntryPreview)).m_key,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EntryPreview_deserializer_descriptor_Lambda_264 {
    pub _empty: u8,
}

impl EntryPreview_deserializer_descriptor_Lambda_264 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        v8_crdtp_ProtocolTypeTraits_3c3e5::<unique_ptr_ObjectPreview>::Deserialize_unique_ptr_ObjectPreview_ptr(
            __state,
            &raw mut (*(__obj as *mut EntryPreview)).m_value,
        )
    }
}

pub static EntryPreview_deserializer_descriptor_s_desc: rt::Late<DeserializerDescriptor> = rt::Late::zeroed();

pub static EntryPreview_deserializer_descriptor_s_desc_guard: rt::StaticGuard = rt::StaticGuard::new();

impl EntryPreview {
    pub unsafe fn AppendSerialized(this: *const Self, bytes: *mut vector_JsType) {
        rt::local!(serializer, ContainerSerializer);
        ContainerSerializer::ctor(serializer, bytes, EncodeIndefiniteLengthMapStart());
        ContainerSerializer::AddField_ObjectPreview_unique_ptr_ObjectPreview_ref(
            serializer,
            MakeSpan::<4>(rt::literal(b"key\0")),
            (*this).m_key,
        );
        ContainerSerializer::AddField_ObjectPreview_unique_ptr_ObjectPreview_ref(
            serializer,
            MakeSpan::<6>(rt::literal(b"value\0")),
            (*this).m_value,
        );
        ContainerSerializer::EncodeStop(serializer);
    }
}

pub static PropertyDescriptor_deserializer_descriptor_fields: rt::Const<[DeserializerDescriptor_Field; 10]> =
    rt::Const::new([
        DeserializerDescriptor_Field {
            name: __Cr_span_af3c9::<i8, *const i8> {
                __data_: c"configurable".as_ptr(),
                __size_: 12,
                _of: std::marker::PhantomData,
            },
            is_optional: false,
            deserializer: Some(PropertyDescriptor_deserializer_descriptor_Lambda_274::__invoke),
        },
        DeserializerDescriptor_Field {
            name: __Cr_span_af3c9::<i8, *const i8> {
                __data_: c"enumerable".as_ptr(),
                __size_: 10,
                _of: std::marker::PhantomData,
            },
            is_optional: false,
            deserializer: Some(PropertyDescriptor_deserializer_descriptor_Lambda_275::__invoke),
        },
        DeserializerDescriptor_Field {
            name: __Cr_span_af3c9::<i8, *const i8> {
                __data_: c"get".as_ptr(),
                __size_: 3,
                _of: std::marker::PhantomData,
            },
            is_optional: true,
            deserializer: Some(PropertyDescriptor_deserializer_descriptor_Lambda_276::__invoke),
        },
        DeserializerDescriptor_Field {
            name: __Cr_span_af3c9::<i8, *const i8> {
                __data_: c"isOwn".as_ptr(),
                __size_: 5,
                _of: std::marker::PhantomData,
            },
            is_optional: true,
            deserializer: Some(PropertyDescriptor_deserializer_descriptor_Lambda_277::__invoke),
        },
        DeserializerDescriptor_Field {
            name: __Cr_span_af3c9::<i8, *const i8> {
                __data_: c"name".as_ptr(),
                __size_: 4,
                _of: std::marker::PhantomData,
            },
            is_optional: false,
            deserializer: Some(PropertyDescriptor_deserializer_descriptor_Lambda_278::__invoke),
        },
        DeserializerDescriptor_Field {
            name: __Cr_span_af3c9::<i8, *const i8> {
                __data_: c"set".as_ptr(),
                __size_: 3,
                _of: std::marker::PhantomData,
            },
            is_optional: true,
            deserializer: Some(PropertyDescriptor_deserializer_descriptor_Lambda_279::__invoke),
        },
        DeserializerDescriptor_Field {
            name: __Cr_span_af3c9::<i8, *const i8> {
                __data_: c"symbol".as_ptr(),
                __size_: 6,
                _of: std::marker::PhantomData,
            },
            is_optional: true,
            deserializer: Some(PropertyDescriptor_deserializer_descriptor_Lambda_280::__invoke),
        },
        DeserializerDescriptor_Field {
            name: __Cr_span_af3c9::<i8, *const i8> {
                __data_: c"value".as_ptr(),
                __size_: 5,
                _of: std::marker::PhantomData,
            },
            is_optional: true,
            deserializer: Some(PropertyDescriptor_deserializer_descriptor_Lambda_281::__invoke),
        },
        DeserializerDescriptor_Field {
            name: __Cr_span_af3c9::<i8, *const i8> {
                __data_: c"wasThrown".as_ptr(),
                __size_: 9,
                _of: std::marker::PhantomData,
            },
            is_optional: true,
            deserializer: Some(PropertyDescriptor_deserializer_descriptor_Lambda_282::__invoke),
        },
        DeserializerDescriptor_Field {
            name: __Cr_span_af3c9::<i8, *const i8> {
                __data_: c"writable".as_ptr(),
                __size_: 8,
                _of: std::marker::PhantomData,
            },
            is_optional: true,
            deserializer: Some(PropertyDescriptor_deserializer_descriptor_Lambda_283::__invoke),
        },
    ]);

impl PropertyDescriptor {
    pub unsafe fn deserializer_descriptor() -> *const DeserializerDescriptor {
        if PropertyDescriptor_deserializer_descriptor_s_desc_guard.begin() {
            DeserializerDescriptor::ctor(
                PropertyDescriptor_deserializer_descriptor_s_desc.start(),
                PropertyDescriptor_deserializer_descriptor_fields.p() as *const DeserializerDescriptor_Field,
                size_of::<[DeserializerDescriptor_Field; 10]>() / size_of::<DeserializerDescriptor_Field>(),
            );
            PropertyDescriptor_deserializer_descriptor_s_desc_guard.end();
        }
        PropertyDescriptor_deserializer_descriptor_s_desc.p()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PropertyDescriptor_deserializer_descriptor_Lambda_274 {
    pub _empty: u8,
}

impl PropertyDescriptor_deserializer_descriptor_Lambda_274 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraits_bool::Deserialize(__state, &raw mut (*(__obj as *mut PropertyDescriptor)).m_configurable)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PropertyDescriptor_deserializer_descriptor_Lambda_275 {
    pub _empty: u8,
}

impl PropertyDescriptor_deserializer_descriptor_Lambda_275 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraits_bool::Deserialize(__state, &raw mut (*(__obj as *mut PropertyDescriptor)).m_enumerable)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PropertyDescriptor_deserializer_descriptor_Lambda_276 {
    pub _empty: u8,
}

impl PropertyDescriptor_deserializer_descriptor_Lambda_276 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        v8_crdtp_ProtocolTypeTraits_3c3e5::<__Cr_unique_ptr_RemoteObject_46b3c>::Deserialize_unique_ptr_RemoteObject_ptr(
            __state,
            &raw mut (*(__obj as *mut PropertyDescriptor)).m_get,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PropertyDescriptor_deserializer_descriptor_Lambda_277 {
    pub _empty: u8,
}

impl PropertyDescriptor_deserializer_descriptor_Lambda_277 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        v8_crdtp_ProtocolTypeTraits_2f2eb::<__Cr_optional_15d95<bool>>::Deserialize_optional_bool_ptr(
            __state,
            &raw mut (*(__obj as *mut PropertyDescriptor)).m_isOwn,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PropertyDescriptor_deserializer_descriptor_Lambda_278 {
    pub _empty: u8,
}

impl PropertyDescriptor_deserializer_descriptor_Lambda_278 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraits_String16::Deserialize(__state, &raw mut (*(__obj as *mut PropertyDescriptor)).m_name)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PropertyDescriptor_deserializer_descriptor_Lambda_279 {
    pub _empty: u8,
}

impl PropertyDescriptor_deserializer_descriptor_Lambda_279 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        v8_crdtp_ProtocolTypeTraits_3c3e5::<__Cr_unique_ptr_RemoteObject_46b3c>::Deserialize_unique_ptr_RemoteObject_ptr(
            __state,
            &raw mut (*(__obj as *mut PropertyDescriptor)).m_set,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PropertyDescriptor_deserializer_descriptor_Lambda_280 {
    pub _empty: u8,
}

impl PropertyDescriptor_deserializer_descriptor_Lambda_280 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        v8_crdtp_ProtocolTypeTraits_3c3e5::<__Cr_unique_ptr_RemoteObject_46b3c>::Deserialize_unique_ptr_RemoteObject_ptr(
            __state,
            &raw mut (*(__obj as *mut PropertyDescriptor)).m_symbol,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PropertyDescriptor_deserializer_descriptor_Lambda_281 {
    pub _empty: u8,
}

impl PropertyDescriptor_deserializer_descriptor_Lambda_281 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        v8_crdtp_ProtocolTypeTraits_3c3e5::<__Cr_unique_ptr_RemoteObject_46b3c>::Deserialize_unique_ptr_RemoteObject_ptr(
            __state,
            &raw mut (*(__obj as *mut PropertyDescriptor)).m_value,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PropertyDescriptor_deserializer_descriptor_Lambda_282 {
    pub _empty: u8,
}

impl PropertyDescriptor_deserializer_descriptor_Lambda_282 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        v8_crdtp_ProtocolTypeTraits_2f2eb::<__Cr_optional_15d95<bool>>::Deserialize_optional_bool_ptr(
            __state,
            &raw mut (*(__obj as *mut PropertyDescriptor)).m_wasThrown,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PropertyDescriptor_deserializer_descriptor_Lambda_283 {
    pub _empty: u8,
}

impl PropertyDescriptor_deserializer_descriptor_Lambda_283 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        v8_crdtp_ProtocolTypeTraits_2f2eb::<__Cr_optional_15d95<bool>>::Deserialize_optional_bool_ptr(
            __state,
            &raw mut (*(__obj as *mut PropertyDescriptor)).m_writable,
        )
    }
}

pub static PropertyDescriptor_deserializer_descriptor_s_desc: rt::Late<DeserializerDescriptor> = rt::Late::zeroed();

pub static PropertyDescriptor_deserializer_descriptor_s_desc_guard: rt::StaticGuard = rt::StaticGuard::new();

impl PropertyDescriptor {
    pub unsafe fn AppendSerialized(this: *const Self, bytes: *mut vector_JsType) {
        rt::local!(serializer, ContainerSerializer);
        ContainerSerializer::ctor(serializer, bytes, EncodeIndefiniteLengthMapStart());
        ContainerSerializer::AddField_String16(
            serializer,
            MakeSpan::<5>(rt::literal(b"name\0")),
            &raw const (*this).m_name,
        );
        ContainerSerializer::AddField_RemoteObject_unique_ptr_RemoteObject_ref(
            serializer,
            MakeSpan::<6>(rt::literal(b"value\0")),
            (*this).m_value,
        );
        ContainerSerializer::AddField_bool_optional_bool_ref(
            serializer,
            MakeSpan::<9>(rt::literal(b"writable\0")),
            &raw const (*this).m_writable,
        );
        ContainerSerializer::AddField_RemoteObject_unique_ptr_RemoteObject_ref(
            serializer,
            MakeSpan::<4>(rt::literal(b"get\0")),
            (*this).m_get,
        );
        ContainerSerializer::AddField_RemoteObject_unique_ptr_RemoteObject_ref(
            serializer,
            MakeSpan::<4>(rt::literal(b"set\0")),
            (*this).m_set,
        );
        ContainerSerializer::AddField_bool(
            serializer,
            MakeSpan::<13>(rt::literal(b"configurable\0")),
            &raw const (*this).m_configurable,
        );
        ContainerSerializer::AddField_bool(
            serializer,
            MakeSpan::<11>(rt::literal(b"enumerable\0")),
            &raw const (*this).m_enumerable,
        );
        ContainerSerializer::AddField_bool_optional_bool_ref(
            serializer,
            MakeSpan::<10>(rt::literal(b"wasThrown\0")),
            &raw const (*this).m_wasThrown,
        );
        ContainerSerializer::AddField_bool_optional_bool_ref(
            serializer,
            MakeSpan::<6>(rt::literal(b"isOwn\0")),
            &raw const (*this).m_isOwn,
        );
        ContainerSerializer::AddField_RemoteObject_unique_ptr_RemoteObject_ref(
            serializer,
            MakeSpan::<7>(rt::literal(b"symbol\0")),
            (*this).m_symbol,
        );
        ContainerSerializer::EncodeStop(serializer);
    }
}

pub static InternalPropertyDescriptor_deserializer_descriptor_fields: rt::Const<[DeserializerDescriptor_Field; 2]> =
    rt::Const::new([
        DeserializerDescriptor_Field {
            name: __Cr_span_af3c9::<i8, *const i8> {
                __data_: c"name".as_ptr(),
                __size_: 4,
                _of: std::marker::PhantomData,
            },
            is_optional: false,
            deserializer: Some(InternalPropertyDescriptor_deserializer_descriptor_Lambda_301::__invoke),
        },
        DeserializerDescriptor_Field {
            name: __Cr_span_af3c9::<i8, *const i8> {
                __data_: c"value".as_ptr(),
                __size_: 5,
                _of: std::marker::PhantomData,
            },
            is_optional: true,
            deserializer: Some(InternalPropertyDescriptor_deserializer_descriptor_Lambda_302::__invoke),
        },
    ]);

impl InternalPropertyDescriptor {
    pub unsafe fn deserializer_descriptor() -> *const DeserializerDescriptor {
        if InternalPropertyDescriptor_deserializer_descriptor_s_desc_guard.begin() {
            DeserializerDescriptor::ctor(
                InternalPropertyDescriptor_deserializer_descriptor_s_desc.start(),
                InternalPropertyDescriptor_deserializer_descriptor_fields.p() as *const DeserializerDescriptor_Field,
                size_of::<[DeserializerDescriptor_Field; 2]>() / size_of::<DeserializerDescriptor_Field>(),
            );
            InternalPropertyDescriptor_deserializer_descriptor_s_desc_guard.end();
        }
        InternalPropertyDescriptor_deserializer_descriptor_s_desc.p()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InternalPropertyDescriptor_deserializer_descriptor_Lambda_301 {
    pub _empty: u8,
}

impl InternalPropertyDescriptor_deserializer_descriptor_Lambda_301 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraits_String16::Deserialize(__state, &raw mut (*(__obj as *mut InternalPropertyDescriptor)).m_name)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InternalPropertyDescriptor_deserializer_descriptor_Lambda_302 {
    pub _empty: u8,
}

impl InternalPropertyDescriptor_deserializer_descriptor_Lambda_302 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        v8_crdtp_ProtocolTypeTraits_3c3e5::<__Cr_unique_ptr_RemoteObject_46b3c>::Deserialize_unique_ptr_RemoteObject_ptr(
            __state,
            &raw mut (*(__obj as *mut InternalPropertyDescriptor)).m_value,
        )
    }
}

pub static InternalPropertyDescriptor_deserializer_descriptor_s_desc: rt::Late<DeserializerDescriptor> =
    rt::Late::zeroed();

pub static InternalPropertyDescriptor_deserializer_descriptor_s_desc_guard: rt::StaticGuard = rt::StaticGuard::new();

impl InternalPropertyDescriptor {
    pub unsafe fn AppendSerialized(this: *const Self, bytes: *mut vector_JsType) {
        rt::local!(serializer, ContainerSerializer);
        ContainerSerializer::ctor(serializer, bytes, EncodeIndefiniteLengthMapStart());
        ContainerSerializer::AddField_String16(
            serializer,
            MakeSpan::<5>(rt::literal(b"name\0")),
            &raw const (*this).m_name,
        );
        ContainerSerializer::AddField_RemoteObject_unique_ptr_RemoteObject_ref(
            serializer,
            MakeSpan::<6>(rt::literal(b"value\0")),
            (*this).m_value,
        );
        ContainerSerializer::EncodeStop(serializer);
    }
}

pub static PrivatePropertyDescriptor_deserializer_descriptor_fields: rt::Const<[DeserializerDescriptor_Field; 4]> =
    rt::Const::new([
        DeserializerDescriptor_Field {
            name: __Cr_span_af3c9::<i8, *const i8> {
                __data_: c"get".as_ptr(),
                __size_: 3,
                _of: std::marker::PhantomData,
            },
            is_optional: true,
            deserializer: Some(PrivatePropertyDescriptor_deserializer_descriptor_Lambda_312::__invoke),
        },
        DeserializerDescriptor_Field {
            name: __Cr_span_af3c9::<i8, *const i8> {
                __data_: c"name".as_ptr(),
                __size_: 4,
                _of: std::marker::PhantomData,
            },
            is_optional: false,
            deserializer: Some(PrivatePropertyDescriptor_deserializer_descriptor_Lambda_313::__invoke),
        },
        DeserializerDescriptor_Field {
            name: __Cr_span_af3c9::<i8, *const i8> {
                __data_: c"set".as_ptr(),
                __size_: 3,
                _of: std::marker::PhantomData,
            },
            is_optional: true,
            deserializer: Some(PrivatePropertyDescriptor_deserializer_descriptor_Lambda_314::__invoke),
        },
        DeserializerDescriptor_Field {
            name: __Cr_span_af3c9::<i8, *const i8> {
                __data_: c"value".as_ptr(),
                __size_: 5,
                _of: std::marker::PhantomData,
            },
            is_optional: true,
            deserializer: Some(PrivatePropertyDescriptor_deserializer_descriptor_Lambda_315::__invoke),
        },
    ]);

impl PrivatePropertyDescriptor {
    pub unsafe fn deserializer_descriptor() -> *const DeserializerDescriptor {
        if PrivatePropertyDescriptor_deserializer_descriptor_s_desc_guard.begin() {
            DeserializerDescriptor::ctor(
                PrivatePropertyDescriptor_deserializer_descriptor_s_desc.start(),
                PrivatePropertyDescriptor_deserializer_descriptor_fields.p() as *const DeserializerDescriptor_Field,
                size_of::<[DeserializerDescriptor_Field; 4]>() / size_of::<DeserializerDescriptor_Field>(),
            );
            PrivatePropertyDescriptor_deserializer_descriptor_s_desc_guard.end();
        }
        PrivatePropertyDescriptor_deserializer_descriptor_s_desc.p()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PrivatePropertyDescriptor_deserializer_descriptor_Lambda_312 {
    pub _empty: u8,
}

impl PrivatePropertyDescriptor_deserializer_descriptor_Lambda_312 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        v8_crdtp_ProtocolTypeTraits_3c3e5::<__Cr_unique_ptr_RemoteObject_46b3c>::Deserialize_unique_ptr_RemoteObject_ptr(
            __state,
            &raw mut (*(__obj as *mut PrivatePropertyDescriptor)).m_get,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PrivatePropertyDescriptor_deserializer_descriptor_Lambda_313 {
    pub _empty: u8,
}

impl PrivatePropertyDescriptor_deserializer_descriptor_Lambda_313 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraits_String16::Deserialize(__state, &raw mut (*(__obj as *mut PrivatePropertyDescriptor)).m_name)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PrivatePropertyDescriptor_deserializer_descriptor_Lambda_314 {
    pub _empty: u8,
}

impl PrivatePropertyDescriptor_deserializer_descriptor_Lambda_314 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        v8_crdtp_ProtocolTypeTraits_3c3e5::<__Cr_unique_ptr_RemoteObject_46b3c>::Deserialize_unique_ptr_RemoteObject_ptr(
            __state,
            &raw mut (*(__obj as *mut PrivatePropertyDescriptor)).m_set,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PrivatePropertyDescriptor_deserializer_descriptor_Lambda_315 {
    pub _empty: u8,
}

impl PrivatePropertyDescriptor_deserializer_descriptor_Lambda_315 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        v8_crdtp_ProtocolTypeTraits_3c3e5::<__Cr_unique_ptr_RemoteObject_46b3c>::Deserialize_unique_ptr_RemoteObject_ptr(
            __state,
            &raw mut (*(__obj as *mut PrivatePropertyDescriptor)).m_value,
        )
    }
}

pub static PrivatePropertyDescriptor_deserializer_descriptor_s_desc: rt::Late<DeserializerDescriptor> =
    rt::Late::zeroed();

pub static PrivatePropertyDescriptor_deserializer_descriptor_s_desc_guard: rt::StaticGuard = rt::StaticGuard::new();

impl PrivatePropertyDescriptor {
    pub unsafe fn AppendSerialized(this: *const Self, bytes: *mut vector_JsType) {
        rt::local!(serializer, ContainerSerializer);
        ContainerSerializer::ctor(serializer, bytes, EncodeIndefiniteLengthMapStart());
        ContainerSerializer::AddField_String16(
            serializer,
            MakeSpan::<5>(rt::literal(b"name\0")),
            &raw const (*this).m_name,
        );
        ContainerSerializer::AddField_RemoteObject_unique_ptr_RemoteObject_ref(
            serializer,
            MakeSpan::<6>(rt::literal(b"value\0")),
            (*this).m_value,
        );
        ContainerSerializer::AddField_RemoteObject_unique_ptr_RemoteObject_ref(
            serializer,
            MakeSpan::<4>(rt::literal(b"get\0")),
            (*this).m_get,
        );
        ContainerSerializer::AddField_RemoteObject_unique_ptr_RemoteObject_ref(
            serializer,
            MakeSpan::<4>(rt::literal(b"set\0")),
            (*this).m_set,
        );
        ContainerSerializer::EncodeStop(serializer);
    }
}

pub static CallArgument_deserializer_descriptor_fields: rt::Const<[DeserializerDescriptor_Field; 3]> =
    rt::Const::new([
        DeserializerDescriptor_Field {
            name: __Cr_span_af3c9::<i8, *const i8> {
                __data_: c"objectId".as_ptr(),
                __size_: 8,
                _of: std::marker::PhantomData,
            },
            is_optional: true,
            deserializer: Some(CallArgument_deserializer_descriptor_Lambda_327::__invoke),
        },
        DeserializerDescriptor_Field {
            name: __Cr_span_af3c9::<i8, *const i8> {
                __data_: c"unserializableValue".as_ptr(),
                __size_: 19,
                _of: std::marker::PhantomData,
            },
            is_optional: true,
            deserializer: Some(CallArgument_deserializer_descriptor_Lambda_328::__invoke),
        },
        DeserializerDescriptor_Field {
            name: __Cr_span_af3c9::<i8, *const i8> {
                __data_: c"value".as_ptr(),
                __size_: 5,
                _of: std::marker::PhantomData,
            },
            is_optional: true,
            deserializer: Some(CallArgument_deserializer_descriptor_Lambda_329::__invoke),
        },
    ]);

impl CallArgument {
    pub unsafe fn deserializer_descriptor() -> *const DeserializerDescriptor {
        if CallArgument_deserializer_descriptor_s_desc_guard.begin() {
            DeserializerDescriptor::ctor(
                CallArgument_deserializer_descriptor_s_desc.start(),
                CallArgument_deserializer_descriptor_fields.p() as *const DeserializerDescriptor_Field,
                size_of::<[DeserializerDescriptor_Field; 3]>() / size_of::<DeserializerDescriptor_Field>(),
            );
            CallArgument_deserializer_descriptor_s_desc_guard.end();
        }
        CallArgument_deserializer_descriptor_s_desc.p()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallArgument_deserializer_descriptor_Lambda_327 {
    pub _empty: u8,
}

impl CallArgument_deserializer_descriptor_Lambda_327 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraits_optional_String16::Deserialize_optional_String16_ptr(
            __state,
            &raw mut (*(__obj as *mut CallArgument)).m_objectId,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallArgument_deserializer_descriptor_Lambda_328 {
    pub _empty: u8,
}

impl CallArgument_deserializer_descriptor_Lambda_328 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraits_optional_String16::Deserialize_optional_String16_ptr(
            __state,
            &raw mut (*(__obj as *mut CallArgument)).m_unserializableValue,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallArgument_deserializer_descriptor_Lambda_329 {
    pub _empty: u8,
}

impl CallArgument_deserializer_descriptor_Lambda_329 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraits_unique_ptr_Value::Deserialize(__state, &raw mut (*(__obj as *mut CallArgument)).m_value)
    }
}

pub static CallArgument_deserializer_descriptor_s_desc: rt::Late<DeserializerDescriptor> = rt::Late::zeroed();

pub static CallArgument_deserializer_descriptor_s_desc_guard: rt::StaticGuard = rt::StaticGuard::new();

impl CallArgument {
    pub unsafe fn AppendSerialized(this: *const Self, bytes: *mut vector_JsType) {
        rt::local!(serializer, ContainerSerializer);
        ContainerSerializer::ctor(serializer, bytes, EncodeIndefiniteLengthMapStart());
        ContainerSerializer::AddField_Value_unique_ptr_Value_ref(
            serializer,
            MakeSpan::<6>(rt::literal(b"value\0")),
            (*this).m_value,
        );
        ContainerSerializer::AddField_String16_optional_String16_ref(
            serializer,
            MakeSpan::<20>(rt::literal(b"unserializableValue\0")),
            &raw const (*this).m_unserializableValue,
        );
        ContainerSerializer::AddField_String16_optional_String16_ref(
            serializer,
            MakeSpan::<9>(rt::literal(b"objectId\0")),
            &raw const (*this).m_objectId,
        );
        ContainerSerializer::EncodeStop(serializer);
    }
}

pub static ExecutionContextDescription_deserializer_descriptor_fields: rt::Const<[DeserializerDescriptor_Field; 5]> =
    rt::Const::new([
        DeserializerDescriptor_Field {
            name: __Cr_span_af3c9::<i8, *const i8> {
                __data_: c"auxData".as_ptr(),
                __size_: 7,
                _of: std::marker::PhantomData,
            },
            is_optional: true,
            deserializer: Some(ExecutionContextDescription_deserializer_descriptor_Lambda_341::__invoke),
        },
        DeserializerDescriptor_Field {
            name: __Cr_span_af3c9::<i8, *const i8> {
                __data_: c"id".as_ptr(),
                __size_: 2,
                _of: std::marker::PhantomData,
            },
            is_optional: false,
            deserializer: Some(ExecutionContextDescription_deserializer_descriptor_Lambda_342::__invoke),
        },
        DeserializerDescriptor_Field {
            name: __Cr_span_af3c9::<i8, *const i8> {
                __data_: c"name".as_ptr(),
                __size_: 4,
                _of: std::marker::PhantomData,
            },
            is_optional: false,
            deserializer: Some(ExecutionContextDescription_deserializer_descriptor_Lambda_343::__invoke),
        },
        DeserializerDescriptor_Field {
            name: __Cr_span_af3c9::<i8, *const i8> {
                __data_: c"origin".as_ptr(),
                __size_: 6,
                _of: std::marker::PhantomData,
            },
            is_optional: false,
            deserializer: Some(ExecutionContextDescription_deserializer_descriptor_Lambda_344::__invoke),
        },
        DeserializerDescriptor_Field {
            name: __Cr_span_af3c9::<i8, *const i8> {
                __data_: c"uniqueId".as_ptr(),
                __size_: 8,
                _of: std::marker::PhantomData,
            },
            is_optional: false,
            deserializer: Some(ExecutionContextDescription_deserializer_descriptor_Lambda_345::__invoke),
        },
    ]);

impl ExecutionContextDescription {
    pub unsafe fn deserializer_descriptor() -> *const DeserializerDescriptor {
        if ExecutionContextDescription_deserializer_descriptor_s_desc_guard.begin() {
            DeserializerDescriptor::ctor(
                ExecutionContextDescription_deserializer_descriptor_s_desc.start(),
                ExecutionContextDescription_deserializer_descriptor_fields.p() as *const DeserializerDescriptor_Field,
                size_of::<[DeserializerDescriptor_Field; 5]>() / size_of::<DeserializerDescriptor_Field>(),
            );
            ExecutionContextDescription_deserializer_descriptor_s_desc_guard.end();
        }
        ExecutionContextDescription_deserializer_descriptor_s_desc.p()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExecutionContextDescription_deserializer_descriptor_Lambda_341 {
    pub _empty: u8,
}

impl ExecutionContextDescription_deserializer_descriptor_Lambda_341 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraits_unique_ptr_DictionaryValue::Deserialize(
            __state,
            &raw mut (*(__obj as *mut ExecutionContextDescription)).m_auxData,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExecutionContextDescription_deserializer_descriptor_Lambda_342 {
    pub _empty: u8,
}

impl ExecutionContextDescription_deserializer_descriptor_Lambda_342 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraits_i32::Deserialize(__state, &raw mut (*(__obj as *mut ExecutionContextDescription)).m_id)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExecutionContextDescription_deserializer_descriptor_Lambda_343 {
    pub _empty: u8,
}

impl ExecutionContextDescription_deserializer_descriptor_Lambda_343 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraits_String16::Deserialize(
            __state,
            &raw mut (*(__obj as *mut ExecutionContextDescription)).m_name,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExecutionContextDescription_deserializer_descriptor_Lambda_344 {
    pub _empty: u8,
}

impl ExecutionContextDescription_deserializer_descriptor_Lambda_344 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraits_String16::Deserialize(
            __state,
            &raw mut (*(__obj as *mut ExecutionContextDescription)).m_origin,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExecutionContextDescription_deserializer_descriptor_Lambda_345 {
    pub _empty: u8,
}

impl ExecutionContextDescription_deserializer_descriptor_Lambda_345 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraits_String16::Deserialize(
            __state,
            &raw mut (*(__obj as *mut ExecutionContextDescription)).m_uniqueId,
        )
    }
}

pub static ExecutionContextDescription_deserializer_descriptor_s_desc: rt::Late<DeserializerDescriptor> =
    rt::Late::zeroed();

pub static ExecutionContextDescription_deserializer_descriptor_s_desc_guard: rt::StaticGuard = rt::StaticGuard::new();

impl ExecutionContextDescription {
    pub unsafe fn AppendSerialized(this: *const Self, bytes: *mut vector_JsType) {
        rt::local!(serializer, ContainerSerializer);
        ContainerSerializer::ctor(serializer, bytes, EncodeIndefiniteLengthMapStart());
        ContainerSerializer::AddField_i32(serializer, MakeSpan::<3>(rt::literal(b"id\0")), &raw const (*this).m_id);
        ContainerSerializer::AddField_String16(
            serializer,
            MakeSpan::<7>(rt::literal(b"origin\0")),
            &raw const (*this).m_origin,
        );
        ContainerSerializer::AddField_String16(
            serializer,
            MakeSpan::<5>(rt::literal(b"name\0")),
            &raw const (*this).m_name,
        );
        ContainerSerializer::AddField_String16(
            serializer,
            MakeSpan::<9>(rt::literal(b"uniqueId\0")),
            &raw const (*this).m_uniqueId,
        );
        ContainerSerializer::AddField_DictionaryValue_unique_ptr_DictionaryValue_ref(
            serializer,
            MakeSpan::<8>(rt::literal(b"auxData\0")),
            (*this).m_auxData,
        );
        ContainerSerializer::EncodeStop(serializer);
    }
}

pub static ExceptionDetails_deserializer_descriptor_fields: rt::Const<[DeserializerDescriptor_Field; 10]> =
    rt::Const::new([
        DeserializerDescriptor_Field {
            name: __Cr_span_af3c9::<i8, *const i8> {
                __data_: c"columnNumber".as_ptr(),
                __size_: 12,
                _of: std::marker::PhantomData,
            },
            is_optional: false,
            deserializer: Some(ExceptionDetails_deserializer_descriptor_Lambda_358::__invoke),
        },
        DeserializerDescriptor_Field {
            name: __Cr_span_af3c9::<i8, *const i8> {
                __data_: c"exception".as_ptr(),
                __size_: 9,
                _of: std::marker::PhantomData,
            },
            is_optional: true,
            deserializer: Some(ExceptionDetails_deserializer_descriptor_Lambda_359::__invoke),
        },
        DeserializerDescriptor_Field {
            name: __Cr_span_af3c9::<i8, *const i8> {
                __data_: c"exceptionId".as_ptr(),
                __size_: 11,
                _of: std::marker::PhantomData,
            },
            is_optional: false,
            deserializer: Some(ExceptionDetails_deserializer_descriptor_Lambda_360::__invoke),
        },
        DeserializerDescriptor_Field {
            name: __Cr_span_af3c9::<i8, *const i8> {
                __data_: c"exceptionMetaData".as_ptr(),
                __size_: 17,
                _of: std::marker::PhantomData,
            },
            is_optional: true,
            deserializer: Some(ExceptionDetails_deserializer_descriptor_Lambda_361::__invoke),
        },
        DeserializerDescriptor_Field {
            name: __Cr_span_af3c9::<i8, *const i8> {
                __data_: c"executionContextId".as_ptr(),
                __size_: 18,
                _of: std::marker::PhantomData,
            },
            is_optional: true,
            deserializer: Some(ExceptionDetails_deserializer_descriptor_Lambda_362::__invoke),
        },
        DeserializerDescriptor_Field {
            name: __Cr_span_af3c9::<i8, *const i8> {
                __data_: c"lineNumber".as_ptr(),
                __size_: 10,
                _of: std::marker::PhantomData,
            },
            is_optional: false,
            deserializer: Some(ExceptionDetails_deserializer_descriptor_Lambda_363::__invoke),
        },
        DeserializerDescriptor_Field {
            name: __Cr_span_af3c9::<i8, *const i8> {
                __data_: c"scriptId".as_ptr(),
                __size_: 8,
                _of: std::marker::PhantomData,
            },
            is_optional: true,
            deserializer: Some(ExceptionDetails_deserializer_descriptor_Lambda_364::__invoke),
        },
        DeserializerDescriptor_Field {
            name: __Cr_span_af3c9::<i8, *const i8> {
                __data_: c"stackTrace".as_ptr(),
                __size_: 10,
                _of: std::marker::PhantomData,
            },
            is_optional: true,
            deserializer: Some(ExceptionDetails_deserializer_descriptor_Lambda_365::__invoke),
        },
        DeserializerDescriptor_Field {
            name: __Cr_span_af3c9::<i8, *const i8> {
                __data_: c"text".as_ptr(),
                __size_: 4,
                _of: std::marker::PhantomData,
            },
            is_optional: false,
            deserializer: Some(ExceptionDetails_deserializer_descriptor_Lambda_366::__invoke),
        },
        DeserializerDescriptor_Field {
            name: __Cr_span_af3c9::<i8, *const i8> {
                __data_: c"url".as_ptr(),
                __size_: 3,
                _of: std::marker::PhantomData,
            },
            is_optional: true,
            deserializer: Some(ExceptionDetails_deserializer_descriptor_Lambda_367::__invoke),
        },
    ]);

impl ExceptionDetails {
    pub unsafe fn deserializer_descriptor() -> *const DeserializerDescriptor {
        if ExceptionDetails_deserializer_descriptor_s_desc_guard.begin() {
            DeserializerDescriptor::ctor(
                ExceptionDetails_deserializer_descriptor_s_desc.start(),
                ExceptionDetails_deserializer_descriptor_fields.p() as *const DeserializerDescriptor_Field,
                size_of::<[DeserializerDescriptor_Field; 10]>() / size_of::<DeserializerDescriptor_Field>(),
            );
            ExceptionDetails_deserializer_descriptor_s_desc_guard.end();
        }
        ExceptionDetails_deserializer_descriptor_s_desc.p()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExceptionDetails_deserializer_descriptor_Lambda_358 {
    pub _empty: u8,
}

impl ExceptionDetails_deserializer_descriptor_Lambda_358 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraits_i32::Deserialize(__state, &raw mut (*(__obj as *mut ExceptionDetails)).m_columnNumber)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExceptionDetails_deserializer_descriptor_Lambda_359 {
    pub _empty: u8,
}

impl ExceptionDetails_deserializer_descriptor_Lambda_359 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        v8_crdtp_ProtocolTypeTraits_3c3e5::<__Cr_unique_ptr_RemoteObject_46b3c>::Deserialize_unique_ptr_RemoteObject_ptr(
            __state,
            &raw mut (*(__obj as *mut ExceptionDetails)).m_exception,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExceptionDetails_deserializer_descriptor_Lambda_360 {
    pub _empty: u8,
}

impl ExceptionDetails_deserializer_descriptor_Lambda_360 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraits_i32::Deserialize(__state, &raw mut (*(__obj as *mut ExceptionDetails)).m_exceptionId)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExceptionDetails_deserializer_descriptor_Lambda_361 {
    pub _empty: u8,
}

impl ExceptionDetails_deserializer_descriptor_Lambda_361 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraits_unique_ptr_DictionaryValue::Deserialize(
            __state,
            &raw mut (*(__obj as *mut ExceptionDetails)).m_exceptionMetaData,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExceptionDetails_deserializer_descriptor_Lambda_362 {
    pub _empty: u8,
}

impl ExceptionDetails_deserializer_descriptor_Lambda_362 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        v8_crdtp_ProtocolTypeTraits_2f2eb::<__Cr_optional_15d95<i32>>::Deserialize_optional_i32_ptr(
            __state,
            &raw mut (*(__obj as *mut ExceptionDetails)).m_executionContextId,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExceptionDetails_deserializer_descriptor_Lambda_363 {
    pub _empty: u8,
}

impl ExceptionDetails_deserializer_descriptor_Lambda_363 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraits_i32::Deserialize(__state, &raw mut (*(__obj as *mut ExceptionDetails)).m_lineNumber)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExceptionDetails_deserializer_descriptor_Lambda_364 {
    pub _empty: u8,
}

impl ExceptionDetails_deserializer_descriptor_Lambda_364 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraits_optional_String16::Deserialize_optional_String16_ptr(
            __state,
            &raw mut (*(__obj as *mut ExceptionDetails)).m_scriptId,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExceptionDetails_deserializer_descriptor_Lambda_365 {
    pub _empty: u8,
}

impl ExceptionDetails_deserializer_descriptor_Lambda_365 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        v8_crdtp_ProtocolTypeTraits_3c3e5::<__Cr_unique_ptr_StackTrace_d8333>::Deserialize_unique_ptr_StackTrace_ptr(
            __state,
            &raw mut (*(__obj as *mut ExceptionDetails)).m_stackTrace,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExceptionDetails_deserializer_descriptor_Lambda_366 {
    pub _empty: u8,
}

impl ExceptionDetails_deserializer_descriptor_Lambda_366 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraits_String16::Deserialize(__state, &raw mut (*(__obj as *mut ExceptionDetails)).m_text)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExceptionDetails_deserializer_descriptor_Lambda_367 {
    pub _empty: u8,
}

impl ExceptionDetails_deserializer_descriptor_Lambda_367 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraits_optional_String16::Deserialize_optional_String16_ptr(
            __state,
            &raw mut (*(__obj as *mut ExceptionDetails)).m_url,
        )
    }
}

pub static ExceptionDetails_deserializer_descriptor_s_desc: rt::Late<DeserializerDescriptor> = rt::Late::zeroed();

pub static ExceptionDetails_deserializer_descriptor_s_desc_guard: rt::StaticGuard = rt::StaticGuard::new();

impl ExceptionDetails {
    pub unsafe fn AppendSerialized(this: *const Self, bytes: *mut vector_JsType) {
        rt::local!(serializer, ContainerSerializer);
        ContainerSerializer::ctor(serializer, bytes, EncodeIndefiniteLengthMapStart());
        ContainerSerializer::AddField_i32(
            serializer,
            MakeSpan::<12>(rt::literal(b"exceptionId\0")),
            &raw const (*this).m_exceptionId,
        );
        ContainerSerializer::AddField_String16(
            serializer,
            MakeSpan::<5>(rt::literal(b"text\0")),
            &raw const (*this).m_text,
        );
        ContainerSerializer::AddField_i32(
            serializer,
            MakeSpan::<11>(rt::literal(b"lineNumber\0")),
            &raw const (*this).m_lineNumber,
        );
        ContainerSerializer::AddField_i32(
            serializer,
            MakeSpan::<13>(rt::literal(b"columnNumber\0")),
            &raw const (*this).m_columnNumber,
        );
        ContainerSerializer::AddField_String16_optional_String16_ref(
            serializer,
            MakeSpan::<9>(rt::literal(b"scriptId\0")),
            &raw const (*this).m_scriptId,
        );
        ContainerSerializer::AddField_String16_optional_String16_ref(
            serializer,
            MakeSpan::<4>(rt::literal(b"url\0")),
            &raw const (*this).m_url,
        );
        ContainerSerializer::AddField_StackTrace_unique_ptr_StackTrace_ref(
            serializer,
            MakeSpan::<11>(rt::literal(b"stackTrace\0")),
            (*this).m_stackTrace,
        );
        ContainerSerializer::AddField_RemoteObject_unique_ptr_RemoteObject_ref(
            serializer,
            MakeSpan::<10>(rt::literal(b"exception\0")),
            (*this).m_exception,
        );
        ContainerSerializer::AddField_i32_optional_i32_ref(
            serializer,
            MakeSpan::<19>(rt::literal(b"executionContextId\0")),
            &raw const (*this).m_executionContextId,
        );
        ContainerSerializer::AddField_DictionaryValue_unique_ptr_DictionaryValue_ref(
            serializer,
            MakeSpan::<18>(rt::literal(b"exceptionMetaData\0")),
            (*this).m_exceptionMetaData,
        );
        ContainerSerializer::EncodeStop(serializer);
    }
}

pub static CallFrame_deserializer_descriptor_fields: rt::Const<[DeserializerDescriptor_Field; 5]> = rt::Const::new([
    DeserializerDescriptor_Field {
        name: __Cr_span_af3c9::<i8, *const i8> {
            __data_: c"columnNumber".as_ptr(),
            __size_: 12,
            _of: std::marker::PhantomData,
        },
        is_optional: false,
        deserializer: Some(CallFrame_deserializer_descriptor_Lambda_387::__invoke),
    },
    DeserializerDescriptor_Field {
        name: __Cr_span_af3c9::<i8, *const i8> {
            __data_: c"functionName".as_ptr(),
            __size_: 12,
            _of: std::marker::PhantomData,
        },
        is_optional: false,
        deserializer: Some(CallFrame_deserializer_descriptor_Lambda_388::__invoke),
    },
    DeserializerDescriptor_Field {
        name: __Cr_span_af3c9::<i8, *const i8> {
            __data_: c"lineNumber".as_ptr(),
            __size_: 10,
            _of: std::marker::PhantomData,
        },
        is_optional: false,
        deserializer: Some(CallFrame_deserializer_descriptor_Lambda_389::__invoke),
    },
    DeserializerDescriptor_Field {
        name: __Cr_span_af3c9::<i8, *const i8> {
            __data_: c"scriptId".as_ptr(),
            __size_: 8,
            _of: std::marker::PhantomData,
        },
        is_optional: false,
        deserializer: Some(CallFrame_deserializer_descriptor_Lambda_390::__invoke),
    },
    DeserializerDescriptor_Field {
        name: __Cr_span_af3c9::<i8, *const i8> { __data_: c"url".as_ptr(), __size_: 3, _of: std::marker::PhantomData },
        is_optional: false,
        deserializer: Some(CallFrame_deserializer_descriptor_Lambda_391::__invoke),
    },
]);

impl CallFrame {
    pub unsafe fn deserializer_descriptor() -> *const DeserializerDescriptor {
        if CallFrame_deserializer_descriptor_s_desc_guard.begin() {
            DeserializerDescriptor::ctor(
                CallFrame_deserializer_descriptor_s_desc.start(),
                CallFrame_deserializer_descriptor_fields.p() as *const DeserializerDescriptor_Field,
                size_of::<[DeserializerDescriptor_Field; 5]>() / size_of::<DeserializerDescriptor_Field>(),
            );
            CallFrame_deserializer_descriptor_s_desc_guard.end();
        }
        CallFrame_deserializer_descriptor_s_desc.p()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallFrame_deserializer_descriptor_Lambda_387 {
    pub _empty: u8,
}

impl CallFrame_deserializer_descriptor_Lambda_387 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraits_i32::Deserialize(__state, &raw mut (*(__obj as *mut CallFrame)).m_columnNumber)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallFrame_deserializer_descriptor_Lambda_388 {
    pub _empty: u8,
}

impl CallFrame_deserializer_descriptor_Lambda_388 {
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
pub struct CallFrame_deserializer_descriptor_Lambda_389 {
    pub _empty: u8,
}

impl CallFrame_deserializer_descriptor_Lambda_389 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraits_i32::Deserialize(__state, &raw mut (*(__obj as *mut CallFrame)).m_lineNumber)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallFrame_deserializer_descriptor_Lambda_390 {
    pub _empty: u8,
}

impl CallFrame_deserializer_descriptor_Lambda_390 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraits_String16::Deserialize(__state, &raw mut (*(__obj as *mut CallFrame)).m_scriptId)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallFrame_deserializer_descriptor_Lambda_391 {
    pub _empty: u8,
}

impl CallFrame_deserializer_descriptor_Lambda_391 {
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
    pub unsafe fn AppendSerialized(this: *const Self, bytes: *mut vector_JsType) {
        rt::local!(serializer, ContainerSerializer);
        ContainerSerializer::ctor(serializer, bytes, EncodeIndefiniteLengthMapStart());
        ContainerSerializer::AddField_String16(
            serializer,
            MakeSpan::<13>(rt::literal(b"functionName\0")),
            &raw const (*this).m_functionName,
        );
        ContainerSerializer::AddField_String16(
            serializer,
            MakeSpan::<9>(rt::literal(b"scriptId\0")),
            &raw const (*this).m_scriptId,
        );
        ContainerSerializer::AddField_String16(
            serializer,
            MakeSpan::<4>(rt::literal(b"url\0")),
            &raw const (*this).m_url,
        );
        ContainerSerializer::AddField_i32(
            serializer,
            MakeSpan::<11>(rt::literal(b"lineNumber\0")),
            &raw const (*this).m_lineNumber,
        );
        ContainerSerializer::AddField_i32(
            serializer,
            MakeSpan::<13>(rt::literal(b"columnNumber\0")),
            &raw const (*this).m_columnNumber,
        );
        ContainerSerializer::EncodeStop(serializer);
    }
}

pub static StackTrace_deserializer_descriptor_fields: rt::Const<[DeserializerDescriptor_Field; 4]> = rt::Const::new([
    DeserializerDescriptor_Field {
        name: __Cr_span_af3c9::<i8, *const i8> {
            __data_: c"callFrames".as_ptr(),
            __size_: 10,
            _of: std::marker::PhantomData,
        },
        is_optional: false,
        deserializer: Some(StackTrace_deserializer_descriptor_Lambda_404::__invoke),
    },
    DeserializerDescriptor_Field {
        name: __Cr_span_af3c9::<i8, *const i8> {
            __data_: c"description".as_ptr(),
            __size_: 11,
            _of: std::marker::PhantomData,
        },
        is_optional: true,
        deserializer: Some(StackTrace_deserializer_descriptor_Lambda_405::__invoke),
    },
    DeserializerDescriptor_Field {
        name: __Cr_span_af3c9::<i8, *const i8> {
            __data_: c"parent".as_ptr(),
            __size_: 6,
            _of: std::marker::PhantomData,
        },
        is_optional: true,
        deserializer: Some(StackTrace_deserializer_descriptor_Lambda_406::__invoke),
    },
    DeserializerDescriptor_Field {
        name: __Cr_span_af3c9::<i8, *const i8> {
            __data_: c"parentId".as_ptr(),
            __size_: 8,
            _of: std::marker::PhantomData,
        },
        is_optional: true,
        deserializer: Some(StackTrace_deserializer_descriptor_Lambda_407::__invoke),
    },
]);

impl StackTrace {
    pub unsafe fn deserializer_descriptor() -> *const DeserializerDescriptor {
        if StackTrace_deserializer_descriptor_s_desc_guard.begin() {
            DeserializerDescriptor::ctor(
                StackTrace_deserializer_descriptor_s_desc.start(),
                StackTrace_deserializer_descriptor_fields.p() as *const DeserializerDescriptor_Field,
                size_of::<[DeserializerDescriptor_Field; 4]>() / size_of::<DeserializerDescriptor_Field>(),
            );
            StackTrace_deserializer_descriptor_s_desc_guard.end();
        }
        StackTrace_deserializer_descriptor_s_desc.p()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StackTrace_deserializer_descriptor_Lambda_404 {
    pub _empty: u8,
}

impl StackTrace_deserializer_descriptor_Lambda_404 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        v8_crdtp_ProtocolTypeTraits_f0d27::<__Cr_unique_ptr_vector_unique_ptr_CallFrame_eda78>::Deserialize_unique_ptr_vector_unique_ptr_CallFrame_ptr(__state, &raw mut (*(__obj as *mut StackTrace)).m_callFrames)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StackTrace_deserializer_descriptor_Lambda_405 {
    pub _empty: u8,
}

impl StackTrace_deserializer_descriptor_Lambda_405 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraits_optional_String16::Deserialize_optional_String16_ptr(
            __state,
            &raw mut (*(__obj as *mut StackTrace)).m_description,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StackTrace_deserializer_descriptor_Lambda_406 {
    pub _empty: u8,
}

impl StackTrace_deserializer_descriptor_Lambda_406 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        v8_crdtp_ProtocolTypeTraits_3c3e5::<__Cr_unique_ptr_StackTrace_d8333>::Deserialize_unique_ptr_StackTrace_ptr(
            __state,
            &raw mut (*(__obj as *mut StackTrace)).m_parent,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StackTrace_deserializer_descriptor_Lambda_407 {
    pub _empty: u8,
}

impl StackTrace_deserializer_descriptor_Lambda_407 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        v8_crdtp_ProtocolTypeTraits_3c3e5::<__Cr_unique_ptr_StackTraceId_8b5b0>::Deserialize_unique_ptr_StackTraceId_ptr(
            __state,
            &raw mut (*(__obj as *mut StackTrace)).m_parentId,
        )
    }
}

pub static StackTrace_deserializer_descriptor_s_desc: rt::Late<DeserializerDescriptor> = rt::Late::zeroed();

pub static StackTrace_deserializer_descriptor_s_desc_guard: rt::StaticGuard = rt::StaticGuard::new();

impl StackTrace {
    pub unsafe fn AppendSerialized(this: *const Self, bytes: *mut vector_JsType) {
        rt::local!(serializer, ContainerSerializer);
        ContainerSerializer::ctor(serializer, bytes, EncodeIndefiniteLengthMapStart());
        ContainerSerializer::AddField_String16_optional_String16_ref(
            serializer,
            MakeSpan::<12>(rt::literal(b"description\0")),
            &raw const (*this).m_description,
        );
        ContainerSerializer::v8_crdtp_AddField_vector_unique_ptr_CallFrame_span_const_i8_unique_ptr_vector_unique_ptr_Call_29f0d(serializer, MakeSpan::<11>(rt::literal(b"callFrames\0")), (*this).m_callFrames);
        ContainerSerializer::AddField_StackTrace_unique_ptr_StackTrace_ref(
            serializer,
            MakeSpan::<7>(rt::literal(b"parent\0")),
            (*this).m_parent,
        );
        ContainerSerializer::AddField_StackTraceId_unique_ptr_StackTraceId_ref(
            serializer,
            MakeSpan::<9>(rt::literal(b"parentId\0")),
            (*this).m_parentId,
        );
        ContainerSerializer::EncodeStop(serializer);
    }
}

impl crate::gen_::include::inspector::Runtime::StackTrace {
    pub unsafe fn fromBinary(data: *const u8, length: usize) -> __Cr_unique_ptr_StackTrace_df7a0 {
        __Cr_unique_ptr_StackTrace_df7a0::new_StackTrace_e347(
            &mut rt::scoped(DeserializableProtocolObject::<StackTrace>::v8_crdtp_FromBinary_u8_ptr_usize_3b352(
                data, length,
            ))
            .0,
        )
    }
}

pub static StackTraceId_deserializer_descriptor_fields: rt::Const<[DeserializerDescriptor_Field; 2]> =
    rt::Const::new([
        DeserializerDescriptor_Field {
            name: __Cr_span_af3c9::<i8, *const i8> {
                __data_: c"debuggerId".as_ptr(),
                __size_: 10,
                _of: std::marker::PhantomData,
            },
            is_optional: true,
            deserializer: Some(StackTraceId_deserializer_descriptor_Lambda_425::__invoke),
        },
        DeserializerDescriptor_Field {
            name: __Cr_span_af3c9::<i8, *const i8> {
                __data_: c"id".as_ptr(),
                __size_: 2,
                _of: std::marker::PhantomData,
            },
            is_optional: false,
            deserializer: Some(StackTraceId_deserializer_descriptor_Lambda_426::__invoke),
        },
    ]);

impl StackTraceId {
    pub unsafe fn deserializer_descriptor() -> *const DeserializerDescriptor {
        if StackTraceId_deserializer_descriptor_s_desc_guard.begin() {
            DeserializerDescriptor::ctor(
                StackTraceId_deserializer_descriptor_s_desc.start(),
                StackTraceId_deserializer_descriptor_fields.p() as *const DeserializerDescriptor_Field,
                size_of::<[DeserializerDescriptor_Field; 2]>() / size_of::<DeserializerDescriptor_Field>(),
            );
            StackTraceId_deserializer_descriptor_s_desc_guard.end();
        }
        StackTraceId_deserializer_descriptor_s_desc.p()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StackTraceId_deserializer_descriptor_Lambda_425 {
    pub _empty: u8,
}

impl StackTraceId_deserializer_descriptor_Lambda_425 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraits_optional_String16::Deserialize_optional_String16_ptr(
            __state,
            &raw mut (*(__obj as *mut StackTraceId)).m_debuggerId,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StackTraceId_deserializer_descriptor_Lambda_426 {
    pub _empty: u8,
}

impl StackTraceId_deserializer_descriptor_Lambda_426 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraits_String16::Deserialize(__state, &raw mut (*(__obj as *mut StackTraceId)).m_id)
    }
}

pub static StackTraceId_deserializer_descriptor_s_desc: rt::Late<DeserializerDescriptor> = rt::Late::zeroed();

pub static StackTraceId_deserializer_descriptor_s_desc_guard: rt::StaticGuard = rt::StaticGuard::new();

impl StackTraceId {
    pub unsafe fn AppendSerialized(this: *const Self, bytes: *mut vector_JsType) {
        rt::local!(serializer, ContainerSerializer);
        ContainerSerializer::ctor(serializer, bytes, EncodeIndefiniteLengthMapStart());
        ContainerSerializer::AddField_String16(
            serializer,
            MakeSpan::<3>(rt::literal(b"id\0")),
            &raw const (*this).m_id,
        );
        ContainerSerializer::AddField_String16_optional_String16_ref(
            serializer,
            MakeSpan::<11>(rt::literal(b"debuggerId\0")),
            &raw const (*this).m_debuggerId,
        );
        ContainerSerializer::EncodeStop(serializer);
    }
}

impl crate::gen_::include::inspector::Runtime::StackTraceId {
    pub unsafe fn fromBinary(data: *const u8, length: usize) -> __Cr_unique_ptr_StackTraceId_4ced2 {
        __Cr_unique_ptr_StackTraceId_4ced2::new_StackTraceId_25c5(
            &mut rt::scoped(DeserializableProtocolObject::<StackTraceId>::v8_crdtp_FromBinary_u8_ptr_usize_9ccab(
                data, length,
            ))
            .0,
        )
    }
}

// ------------- Enum values from params.

pub static Log: rt::Global<*const i8> = rt::Global::new(c"log".as_ptr());

pub static Debug: rt::Global<*const i8> = rt::Global::new(c"debug".as_ptr());

pub static Info: rt::Global<*const i8> = rt::Global::new(c"info".as_ptr());

pub static Error: rt::Global<*const i8> = rt::Global::new(c"error".as_ptr());

pub static Warning: rt::Global<*const i8> = rt::Global::new(c"warning".as_ptr());

pub static Dir: rt::Global<*const i8> = rt::Global::new(c"dir".as_ptr());

pub static Dirxml: rt::Global<*const i8> = rt::Global::new(c"dirxml".as_ptr());

pub static Table: rt::Global<*const i8> = rt::Global::new(c"table".as_ptr());

pub static Trace: rt::Global<*const i8> = rt::Global::new(c"trace".as_ptr());

pub static Clear: rt::Global<*const i8> = rt::Global::new(c"clear".as_ptr());

pub static StartGroup: rt::Global<*const i8> = rt::Global::new(c"startGroup".as_ptr());

pub static StartGroupCollapsed: rt::Global<*const i8> = rt::Global::new(c"startGroupCollapsed".as_ptr());

pub static EndGroup: rt::Global<*const i8> = rt::Global::new(c"endGroup".as_ptr());

pub static Assert: rt::Global<*const i8> = rt::Global::new(c"assert".as_ptr());

pub static Profile: rt::Global<*const i8> = rt::Global::new(c"profile".as_ptr());

pub static ProfileEnd: rt::Global<*const i8> = rt::Global::new(c"profileEnd".as_ptr());

pub static Count: rt::Global<*const i8> = rt::Global::new(c"count".as_ptr());

pub static TimeEnd: rt::Global<*const i8> = rt::Global::new(c"timeEnd".as_ptr());

impl Frontend {
    // ------------- Frontend notifications.

    pub unsafe fn bindingCalled(
        this: *mut Self,
        name: *const String16,
        payload: *const String16,
        executionContextId: i32,
    ) {
        if (*this).frontend_channel_.is_null() {
            return;
        }
        rt::local!(serializer, ObjectSerializer);
        ObjectSerializer::ctor(serializer);
        let _serializer = rt::guard(serializer);
        ObjectSerializer::AddField_String16(serializer, MakeSpan::<5>(rt::literal(b"name\0")), name);
        ObjectSerializer::AddField_String16(serializer, MakeSpan::<8>(rt::literal(b"payload\0")), payload);
        ObjectSerializer::AddField_i32(
            serializer,
            MakeSpan::<19>(rt::literal(b"executionContextId\0")),
            &raw const executionContextId,
        );
        ((**((*this).frontend_channel_ as *const *const FrontendChannel_vtable)).SendProtocolNotification)(
            (*this).frontend_channel_,
            rt::same_bytes(CreateNotification(c"Runtime.bindingCalled".as_ptr(), ObjectSerializer::Finish(serializer))),
        );
    }

    pub unsafe fn consoleAPICalled(
        this: *mut Self,
        type_: *const String16,
        mut args: unique_ptr_vector_unique_ptr_RemoteObject,
        executionContextId: i32,
        timestamp: f64,
        mut stackTrace: __Cr_unique_ptr_StackTrace_d8333,
        context: *mut __Cr_optional_695cf<String16, __optional_move_base_String16_0>,
    ) {
        let _args = rt::guard(&raw mut args);
        let _stackTrace = rt::guard(&raw mut stackTrace);
        if (*this).frontend_channel_.is_null() {
            return;
        }
        rt::local!(serializer, ObjectSerializer);
        ObjectSerializer::ctor(serializer);
        let _serializer = rt::guard(serializer);
        ObjectSerializer::AddField_String16(serializer, MakeSpan::<5>(rt::literal(b"type\0")), type_);
        ObjectSerializer::AddField_ec65(serializer, MakeSpan::<5>(rt::literal(b"args\0")), args);
        ObjectSerializer::AddField_i32(
            serializer,
            MakeSpan::<19>(rt::literal(b"executionContextId\0")),
            &raw const executionContextId,
        );
        ObjectSerializer::AddField_f64(serializer, MakeSpan::<10>(rt::literal(b"timestamp\0")), &raw const timestamp);
        ObjectSerializer::AddField_unique_ptr_StackTrace(
            serializer,
            MakeSpan::<11>(rt::literal(b"stackTrace\0")),
            stackTrace,
        );
        ObjectSerializer::AddField_optional_String16(serializer, MakeSpan::<8>(rt::literal(b"context\0")), context);
        ((**((*this).frontend_channel_ as *const *const FrontendChannel_vtable)).SendProtocolNotification)(
            (*this).frontend_channel_,
            rt::same_bytes(CreateNotification(
                c"Runtime.consoleAPICalled".as_ptr(),
                ObjectSerializer::Finish(serializer),
            )),
        );
    }

    pub unsafe fn exceptionRevoked(this: *mut Self, reason: *const String16, exceptionId: i32) {
        if (*this).frontend_channel_.is_null() {
            return;
        }
        rt::local!(serializer, ObjectSerializer);
        ObjectSerializer::ctor(serializer);
        let _serializer = rt::guard(serializer);
        ObjectSerializer::AddField_String16(serializer, MakeSpan::<7>(rt::literal(b"reason\0")), reason);
        ObjectSerializer::AddField_i32(
            serializer,
            MakeSpan::<12>(rt::literal(b"exceptionId\0")),
            &raw const exceptionId,
        );
        ((**((*this).frontend_channel_ as *const *const FrontendChannel_vtable)).SendProtocolNotification)(
            (*this).frontend_channel_,
            rt::same_bytes(CreateNotification(
                c"Runtime.exceptionRevoked".as_ptr(),
                ObjectSerializer::Finish(serializer),
            )),
        );
    }

    pub unsafe fn exceptionThrown(this: *mut Self, timestamp: f64, mut exceptionDetails: unique_ptr_ExceptionDetails) {
        let _exceptionDetails = rt::guard(&raw mut exceptionDetails);
        if (*this).frontend_channel_.is_null() {
            return;
        }
        rt::local!(serializer, ObjectSerializer);
        ObjectSerializer::ctor(serializer);
        let _serializer = rt::guard(serializer);
        ObjectSerializer::AddField_f64(serializer, MakeSpan::<10>(rt::literal(b"timestamp\0")), &raw const timestamp);
        ObjectSerializer::AddField_unique_ptr_ExceptionDetails(
            serializer,
            MakeSpan::<17>(rt::literal(b"exceptionDetails\0")),
            exceptionDetails,
        );
        ((**((*this).frontend_channel_ as *const *const FrontendChannel_vtable)).SendProtocolNotification)(
            (*this).frontend_channel_,
            rt::same_bytes(CreateNotification(
                c"Runtime.exceptionThrown".as_ptr(),
                ObjectSerializer::Finish(serializer),
            )),
        );
    }

    pub unsafe fn executionContextCreated(this: *mut Self, mut context: unique_ptr_ExecutionContextDescription) {
        let _context = rt::guard(&raw mut context);
        if (*this).frontend_channel_.is_null() {
            return;
        }
        rt::local!(serializer, ObjectSerializer);
        ObjectSerializer::ctor(serializer);
        let _serializer = rt::guard(serializer);
        ObjectSerializer::AddField_8d47(serializer, MakeSpan::<8>(rt::literal(b"context\0")), context);
        ((**((*this).frontend_channel_ as *const *const FrontendChannel_vtable)).SendProtocolNotification)(
            (*this).frontend_channel_,
            rt::same_bytes(CreateNotification(
                c"Runtime.executionContextCreated".as_ptr(),
                ObjectSerializer::Finish(serializer),
            )),
        );
    }

    pub unsafe fn executionContextDestroyed(
        this: *mut Self,
        executionContextId: i32,
        executionContextUniqueId: *const String16,
    ) {
        if (*this).frontend_channel_.is_null() {
            return;
        }
        rt::local!(serializer, ObjectSerializer);
        ObjectSerializer::ctor(serializer);
        let _serializer = rt::guard(serializer);
        ObjectSerializer::AddField_i32(
            serializer,
            MakeSpan::<19>(rt::literal(b"executionContextId\0")),
            &raw const executionContextId,
        );
        ObjectSerializer::AddField_String16(
            serializer,
            MakeSpan::<25>(rt::literal(b"executionContextUniqueId\0")),
            executionContextUniqueId,
        );
        ((**((*this).frontend_channel_ as *const *const FrontendChannel_vtable)).SendProtocolNotification)(
            (*this).frontend_channel_,
            rt::same_bytes(CreateNotification(
                c"Runtime.executionContextDestroyed".as_ptr(),
                ObjectSerializer::Finish(serializer),
            )),
        );
    }

    pub unsafe fn executionContextsCleared(this: *mut Self) {
        if (*this).frontend_channel_.is_null() {
            return;
        }
        ((**((*this).frontend_channel_ as *const *const FrontendChannel_vtable)).SendProtocolNotification)(
            (*this).frontend_channel_,
            rt::same_bytes(CreateNotification(
                c"Runtime.executionContextsCleared".as_ptr(),
                unique_ptr_Serializable::new_mutrtcvoid(std::ptr::null_mut::<rt::c_void>()),
            )),
        );
    }

    pub unsafe fn inspectRequested(
        this: *mut Self,
        mut object: __Cr_unique_ptr_RemoteObject_46b3c,
        mut hints: unique_ptr_DictionaryValue,
        executionContextId: __Cr_optional_15d95<i32>,
    ) {
        let _object = rt::guard(&raw mut object);
        let _hints = rt::guard(&raw mut hints);
        if (*this).frontend_channel_.is_null() {
            return;
        }
        rt::local!(serializer, ObjectSerializer);
        ObjectSerializer::ctor(serializer);
        let _serializer = rt::guard(serializer);
        ObjectSerializer::AddField_unique_ptr_RemoteObject(serializer, MakeSpan::<7>(rt::literal(b"object\0")), object);
        ObjectSerializer::AddField_unique_ptr_DictionaryValue(
            serializer,
            MakeSpan::<6>(rt::literal(b"hints\0")),
            hints,
        );
        ObjectSerializer::AddField_optional_i32(
            serializer,
            MakeSpan::<19>(rt::literal(b"executionContextId\0")),
            &raw const executionContextId,
        );
        ((**((*this).frontend_channel_ as *const *const FrontendChannel_vtable)).SendProtocolNotification)(
            (*this).frontend_channel_,
            rt::same_bytes(CreateNotification(
                c"Runtime.inspectRequested".as_ptr(),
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
                        SpanFrom(c"addBinding".as_ptr()),
                        &mut rt::MemberFn::new(
                            DomainDispatcherImpl::addBinding as unsafe fn(*mut DomainDispatcherImpl, *mut Dispatchable),
                        ),
                    ),
                    pair_span_const_u8_member::__Cr_new_T_T_155_eb143(
                        SpanFrom(c"awaitPromise".as_ptr()),
                        &mut rt::MemberFn::new(
                            DomainDispatcherImpl::awaitPromise
                                as unsafe fn(*mut DomainDispatcherImpl, *mut Dispatchable),
                        ),
                    ),
                    pair_span_const_u8_member::__Cr_new_T_T_155_eb143(
                        SpanFrom(c"callFunctionOn".as_ptr()),
                        &mut rt::MemberFn::new(
                            DomainDispatcherImpl::callFunctionOn
                                as unsafe fn(*mut DomainDispatcherImpl, *mut Dispatchable),
                        ),
                    ),
                    pair_span_const_u8_member::__Cr_new_T_T_155_eb143(
                        SpanFrom(c"compileScript".as_ptr()),
                        &mut rt::MemberFn::new(
                            DomainDispatcherImpl::compileScript
                                as unsafe fn(*mut DomainDispatcherImpl, *mut Dispatchable),
                        ),
                    ),
                    pair_span_const_u8_member::__Cr_new_T_T_155_eb143(
                        SpanFrom(c"disable".as_ptr()),
                        &mut rt::MemberFn::new(
                            DomainDispatcherImpl::disable as unsafe fn(*mut DomainDispatcherImpl, *mut Dispatchable),
                        ),
                    ),
                    pair_span_const_u8_member::__Cr_new_T_T_155_eb143(
                        SpanFrom(c"discardConsoleEntries".as_ptr()),
                        &mut rt::MemberFn::new(
                            DomainDispatcherImpl::discardConsoleEntries
                                as unsafe fn(*mut DomainDispatcherImpl, *mut Dispatchable),
                        ),
                    ),
                    pair_span_const_u8_member::__Cr_new_T_T_155_eb143(
                        SpanFrom(c"enable".as_ptr()),
                        &mut rt::MemberFn::new(
                            DomainDispatcherImpl::enable as unsafe fn(*mut DomainDispatcherImpl, *mut Dispatchable),
                        ),
                    ),
                    pair_span_const_u8_member::__Cr_new_T_T_155_eb143(
                        SpanFrom(c"evaluate".as_ptr()),
                        &mut rt::MemberFn::new(
                            DomainDispatcherImpl::evaluate as unsafe fn(*mut DomainDispatcherImpl, *mut Dispatchable),
                        ),
                    ),
                    pair_span_const_u8_member::__Cr_new_T_T_155_eb143(
                        SpanFrom(c"getExceptionDetails".as_ptr()),
                        &mut rt::MemberFn::new(
                            DomainDispatcherImpl::getExceptionDetails
                                as unsafe fn(*mut DomainDispatcherImpl, *mut Dispatchable),
                        ),
                    ),
                    pair_span_const_u8_member::__Cr_new_T_T_155_eb143(
                        SpanFrom(c"getHeapUsage".as_ptr()),
                        &mut rt::MemberFn::new(
                            DomainDispatcherImpl::getHeapUsage
                                as unsafe fn(*mut DomainDispatcherImpl, *mut Dispatchable),
                        ),
                    ),
                    pair_span_const_u8_member::__Cr_new_T_T_155_eb143(
                        SpanFrom(c"getIsolateId".as_ptr()),
                        &mut rt::MemberFn::new(
                            DomainDispatcherImpl::getIsolateId
                                as unsafe fn(*mut DomainDispatcherImpl, *mut Dispatchable),
                        ),
                    ),
                    pair_span_const_u8_member::__Cr_new_T_T_155_eb143(
                        SpanFrom(c"getProperties".as_ptr()),
                        &mut rt::MemberFn::new(
                            DomainDispatcherImpl::getProperties
                                as unsafe fn(*mut DomainDispatcherImpl, *mut Dispatchable),
                        ),
                    ),
                    pair_span_const_u8_member::__Cr_new_T_T_155_eb143(
                        SpanFrom(c"globalLexicalScopeNames".as_ptr()),
                        &mut rt::MemberFn::new(
                            DomainDispatcherImpl::globalLexicalScopeNames
                                as unsafe fn(*mut DomainDispatcherImpl, *mut Dispatchable),
                        ),
                    ),
                    pair_span_const_u8_member::__Cr_new_T_T_155_eb143(
                        SpanFrom(c"queryObjects".as_ptr()),
                        &mut rt::MemberFn::new(
                            DomainDispatcherImpl::queryObjects
                                as unsafe fn(*mut DomainDispatcherImpl, *mut Dispatchable),
                        ),
                    ),
                    pair_span_const_u8_member::__Cr_new_T_T_155_eb143(
                        SpanFrom(c"releaseObject".as_ptr()),
                        &mut rt::MemberFn::new(
                            DomainDispatcherImpl::releaseObject
                                as unsafe fn(*mut DomainDispatcherImpl, *mut Dispatchable),
                        ),
                    ),
                    pair_span_const_u8_member::__Cr_new_T_T_155_eb143(
                        SpanFrom(c"releaseObjectGroup".as_ptr()),
                        &mut rt::MemberFn::new(
                            DomainDispatcherImpl::releaseObjectGroup
                                as unsafe fn(*mut DomainDispatcherImpl, *mut Dispatchable),
                        ),
                    ),
                    pair_span_const_u8_member::__Cr_new_T_T_155_eb143(
                        SpanFrom(c"removeBinding".as_ptr()),
                        &mut rt::MemberFn::new(
                            DomainDispatcherImpl::removeBinding
                                as unsafe fn(*mut DomainDispatcherImpl, *mut Dispatchable),
                        ),
                    ),
                    pair_span_const_u8_member::__Cr_new_T_T_155_eb143(
                        SpanFrom(c"runIfWaitingForDebugger".as_ptr()),
                        &mut rt::MemberFn::new(
                            DomainDispatcherImpl::runIfWaitingForDebugger
                                as unsafe fn(*mut DomainDispatcherImpl, *mut Dispatchable),
                        ),
                    ),
                    pair_span_const_u8_member::__Cr_new_T_T_155_eb143(
                        SpanFrom(c"runScript".as_ptr()),
                        &mut rt::MemberFn::new(
                            DomainDispatcherImpl::runScript as unsafe fn(*mut DomainDispatcherImpl, *mut Dispatchable),
                        ),
                    ),
                    pair_span_const_u8_member::__Cr_new_T_T_155_eb143(
                        SpanFrom(c"setCustomObjectFormatterEnabled".as_ptr()),
                        &mut rt::MemberFn::new(
                            DomainDispatcherImpl::setCustomObjectFormatterEnabled
                                as unsafe fn(*mut DomainDispatcherImpl, *mut Dispatchable),
                        ),
                    ),
                    pair_span_const_u8_member::__Cr_new_T_T_155_eb143(
                        SpanFrom(c"setMaxCallStackSizeToCapture".as_ptr()),
                        &mut rt::MemberFn::new(
                            DomainDispatcherImpl::setMaxCallStackSizeToCapture
                                as unsafe fn(*mut DomainDispatcherImpl, *mut Dispatchable),
                        ),
                    ),
                    pair_span_const_u8_member::__Cr_new_T_T_155_eb143(
                        SpanFrom(c"terminateExecution".as_ptr()),
                        &mut rt::MemberFn::new(
                            DomainDispatcherImpl::terminateExecution
                                as unsafe fn(*mut DomainDispatcherImpl, *mut Dispatchable),
                        ),
                    ),
                ] as *const [pair_span_const_u8_member; 22]
                    as *const pair_span_const_u8_member,
                __size_: 22,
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
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AwaitPromiseCallbackImpl {
    pub base_AwaitPromiseCallback: Backend_AwaitPromiseCallback,
    pub base_Callback: DomainDispatcher_Callback,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AwaitPromiseCallbackImpl_vtable {
    pub sendSuccess: unsafe fn(*mut AwaitPromiseCallbackImpl, usize, usize),
    pub sendFailure: unsafe fn(*mut AwaitPromiseCallbackImpl, *const DispatchResponse),
    pub fallThrough: unsafe fn(*mut AwaitPromiseCallbackImpl),
    pub destroy: unsafe fn(*mut AwaitPromiseCallbackImpl),
    pub delete: unsafe fn(*mut AwaitPromiseCallbackImpl),
}

pub static AwaitPromiseCallbackImpl_VTABLE: rt::Const<(
    rt::VTable<AwaitPromiseCallbackImpl_vtable>,
    rt::VTable<DomainDispatcher_Callback_vtable>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: AwaitPromiseCallbackImpl_vtable {
            sendSuccess: |p0, p1, p2| unsafe {
                AwaitPromiseCallbackImpl::sendSuccess(p0, rt::same_bytes(p1), rt::same_bytes(p2))
            },
            sendFailure: AwaitPromiseCallbackImpl::sendFailure,
            fallThrough: AwaitPromiseCallbackImpl::fallThrough,
            destroy: AwaitPromiseCallbackImpl::dtor,
            delete: |p0| unsafe {
                AwaitPromiseCallbackImpl::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(AwaitPromiseCallbackImpl, base_Callback) as isize),
        type_info: std::ptr::null(),
        slots: DomainDispatcher_Callback_vtable {
            destroy: |p0| unsafe {
                AwaitPromiseCallbackImpl::dtor((p0 as *mut u8).sub(offset_of!(AwaitPromiseCallbackImpl, base_Callback))
                    as *mut AwaitPromiseCallbackImpl)
            },
            delete: |p0| unsafe {
                AwaitPromiseCallbackImpl::dtor(
                    (p0 as *mut u8).sub(offset_of!(AwaitPromiseCallbackImpl, base_Callback))
                        as *mut AwaitPromiseCallbackImpl,
                );
                rt::operator_delete(
                    (p0 as *mut u8).sub(offset_of!(AwaitPromiseCallbackImpl, base_Callback)) as *mut rt::c_void
                );
            },
        },
    },
));

impl AwaitPromiseCallbackImpl {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        DomainDispatcher_Callback::dtor(&raw mut (*this).base_Callback);
        Backend_AwaitPromiseCallback::dtor(this as *mut Backend_AwaitPromiseCallback);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, mut backendImpl: unique_ptr_WeakPtr, dispatchable: *mut Dispatchable) {
        let _backendImpl = rt::guard(&raw mut backendImpl);
        *(this as *mut Backend_AwaitPromiseCallback) = Backend_AwaitPromiseCallback::new();
        DomainDispatcher_Callback::ctor(
            &raw mut (*this).base_Callback,
            unique_ptr_WeakPtr::new(&raw mut backendImpl),
            dispatchable,
        );
        (*this).base_AwaitPromiseCallback.vptr =
            &raw const AwaitPromiseCallbackImpl_VTABLE.0.0.slots as *const rt::Table;
        (*this).base_Callback.vptr = &raw const AwaitPromiseCallbackImpl_VTABLE.0.1.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn sendSuccess(
        this: *mut Self,
        mut result: __Cr_unique_ptr_RemoteObject_46b3c,
        mut exceptionDetails: unique_ptr_ExceptionDetails,
    ) {
        let _result = rt::guard(&raw mut result);
        let _exceptionDetails = rt::guard(&raw mut exceptionDetails);
        rt::local!(serializer, ObjectSerializer);
        ObjectSerializer::ctor(serializer);
        let _serializer = rt::guard(serializer);
        ObjectSerializer::AddField_unique_ptr_RemoteObject(serializer, MakeSpan::<7>(rt::literal(b"result\0")), result);
        ObjectSerializer::AddField_unique_ptr_ExceptionDetails(
            serializer,
            MakeSpan::<17>(rt::literal(b"exceptionDetails\0")),
            exceptionDetails,
        );
        {
            rt::temp!(t_1, DispatchResponse);
            DomainDispatcher_Callback::sendIfActive(
                &raw mut (*this).base_Callback,
                ObjectSerializer::Finish(serializer),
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
            unique_ptr_Serializable::new_mutrtcvoid(std::ptr::null_mut::<rt::c_void>()),
            response,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct awaitPromiseParams {
    pub promiseObjectId: String16,
    pub returnByValue: __Cr_optional_15d95<bool>,
    pub generatePreview: __Cr_optional_15d95<bool>,
}

impl rt::Destroy for awaitPromiseParams {
    #[inline(always)]
    unsafe fn destroy(this: *mut awaitPromiseParams) { awaitPromiseParams::dtor(this) }
}

impl awaitPromiseParams {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        String16::ctor(&raw mut (*this).promiseObjectId);
        (*this).returnByValue = __Cr_optional_15d95::<bool>::__Cr_new_0dd15();
        (*this).generatePreview = __Cr_optional_15d95::<bool>::__Cr_new_0dd15();
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { String16::dtor(&raw mut (*this).promiseObjectId); }
}

pub static awaitPromiseParams_deserializer_descriptor_fields: rt::Const<[DeserializerDescriptor_Field; 3]> =
    rt::Const::new([
        DeserializerDescriptor_Field {
            name: __Cr_span_af3c9::<i8, *const i8> {
                __data_: c"generatePreview".as_ptr(),
                __size_: 15,
                _of: std::marker::PhantomData,
            },
            is_optional: true,
            deserializer: Some(awaitPromiseParams_deserializer_descriptor_Lambda_746::__invoke),
        },
        DeserializerDescriptor_Field {
            name: __Cr_span_af3c9::<i8, *const i8> {
                __data_: c"promiseObjectId".as_ptr(),
                __size_: 15,
                _of: std::marker::PhantomData,
            },
            is_optional: false,
            deserializer: Some(awaitPromiseParams_deserializer_descriptor_Lambda_747::__invoke),
        },
        DeserializerDescriptor_Field {
            name: __Cr_span_af3c9::<i8, *const i8> {
                __data_: c"returnByValue".as_ptr(),
                __size_: 13,
                _of: std::marker::PhantomData,
            },
            is_optional: true,
            deserializer: Some(awaitPromiseParams_deserializer_descriptor_Lambda_748::__invoke),
        },
    ]);

impl awaitPromiseParams {
    pub unsafe fn deserializer_descriptor() -> *const DeserializerDescriptor {
        if awaitPromiseParams_deserializer_descriptor_s_desc_guard.begin() {
            DeserializerDescriptor::ctor(
                awaitPromiseParams_deserializer_descriptor_s_desc.start(),
                awaitPromiseParams_deserializer_descriptor_fields.p() as *const DeserializerDescriptor_Field,
                size_of::<[DeserializerDescriptor_Field; 3]>() / size_of::<DeserializerDescriptor_Field>(),
            );
            awaitPromiseParams_deserializer_descriptor_s_desc_guard.end();
        }
        awaitPromiseParams_deserializer_descriptor_s_desc.p()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct awaitPromiseParams_deserializer_descriptor_Lambda_746 {
    pub _empty: u8,
}

impl awaitPromiseParams_deserializer_descriptor_Lambda_746 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        v8_crdtp_ProtocolTypeTraits_2f2eb::<__Cr_optional_15d95<bool>>::Deserialize_optional_bool_ptr(
            __state,
            &raw mut (*(__obj as *mut awaitPromiseParams)).generatePreview,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct awaitPromiseParams_deserializer_descriptor_Lambda_747 {
    pub _empty: u8,
}

impl awaitPromiseParams_deserializer_descriptor_Lambda_747 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraits_String16::Deserialize(
            __state,
            &raw mut (*(__obj as *mut awaitPromiseParams)).promiseObjectId,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct awaitPromiseParams_deserializer_descriptor_Lambda_748 {
    pub _empty: u8,
}

impl awaitPromiseParams_deserializer_descriptor_Lambda_748 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        v8_crdtp_ProtocolTypeTraits_2f2eb::<__Cr_optional_15d95<bool>>::Deserialize_optional_bool_ptr(
            __state,
            &raw mut (*(__obj as *mut awaitPromiseParams)).returnByValue,
        )
    }
}

pub static awaitPromiseParams_deserializer_descriptor_s_desc: rt::Late<DeserializerDescriptor> = rt::Late::zeroed();

pub static awaitPromiseParams_deserializer_descriptor_s_desc_guard: rt::StaticGuard = rt::StaticGuard::new();

impl DomainDispatcherImpl {
    pub unsafe fn awaitPromise(this: *mut Self, dispatchable: *mut Dispatchable) {
        // Prepare input parameters.
        rt::local!(deserializer, DeserializerState);
        {
            rt::temp!(t_2, unique_ptr_DeferredMessage);
            *t_2.p() = DeferredMessage::FromSpan(Dispatchable::Params(dispatchable));
            let this_1 = (*t_2.live()).op_arrow() as *const DeferredMessage;
            ((**(this_1 as *const *const DeferredMessage_vtable)).MakeDeserializer)(deserializer, this_1);
        }
        let _deserializer = rt::guard(deserializer);
        rt::local!(params, awaitPromiseParams);
        awaitPromiseParams::ctor(params);
        let _params = rt::guard(params);
        if !DeserializableProtocolObject::<awaitPromiseParams>::Deserialize_awaitPromiseParams_ptr(deserializer, params)
        {
            DomainDispatcher::ReportInvalidParams(this as *mut DomainDispatcher, dispatchable, deserializer);
            return;
        }
        V8RuntimeAgentImpl::awaitPromise(
            (*this).m_backend as *mut V8RuntimeAgentImpl,
            &raw const (*params).promiseObjectId,
            (*params).returnByValue,
            (*params).generatePreview,
            unique_ptr_AwaitPromiseCallback::__Cr_new_T_192_5224d::<AwaitPromiseCallbackImpl>(
                &mut rt::scoped(make_unique_dfe4(
                    &mut rt::scoped(DomainDispatcher::weakPtr(this as *mut DomainDispatcher)).0,
                    dispatchable,
                ))
                .0,
            ),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallFunctionOnCallbackImpl {
    pub base_CallFunctionOnCallback: Backend_CallFunctionOnCallback,
    pub base_Callback: DomainDispatcher_Callback,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallFunctionOnCallbackImpl_vtable {
    pub sendSuccess: unsafe fn(*mut CallFunctionOnCallbackImpl, usize, usize),
    pub sendFailure: unsafe fn(*mut CallFunctionOnCallbackImpl, *const DispatchResponse),
    pub fallThrough: unsafe fn(*mut CallFunctionOnCallbackImpl),
    pub destroy: unsafe fn(*mut CallFunctionOnCallbackImpl),
    pub delete: unsafe fn(*mut CallFunctionOnCallbackImpl),
}

pub static CallFunctionOnCallbackImpl_VTABLE: rt::Const<(
    rt::VTable<CallFunctionOnCallbackImpl_vtable>,
    rt::VTable<DomainDispatcher_Callback_vtable>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: CallFunctionOnCallbackImpl_vtable {
            sendSuccess: |p0, p1, p2| unsafe {
                CallFunctionOnCallbackImpl::sendSuccess(p0, rt::same_bytes(p1), rt::same_bytes(p2))
            },
            sendFailure: CallFunctionOnCallbackImpl::sendFailure,
            fallThrough: CallFunctionOnCallbackImpl::fallThrough,
            destroy: CallFunctionOnCallbackImpl::dtor,
            delete: |p0| unsafe {
                CallFunctionOnCallbackImpl::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(CallFunctionOnCallbackImpl, base_Callback) as isize),
        type_info: std::ptr::null(),
        slots: DomainDispatcher_Callback_vtable {
            destroy: |p0| unsafe {
                CallFunctionOnCallbackImpl::dtor(
                    (p0 as *mut u8).sub(offset_of!(CallFunctionOnCallbackImpl, base_Callback))
                        as *mut CallFunctionOnCallbackImpl,
                )
            },
            delete: |p0| unsafe {
                CallFunctionOnCallbackImpl::dtor(
                    (p0 as *mut u8).sub(offset_of!(CallFunctionOnCallbackImpl, base_Callback))
                        as *mut CallFunctionOnCallbackImpl,
                );
                rt::operator_delete(
                    (p0 as *mut u8).sub(offset_of!(CallFunctionOnCallbackImpl, base_Callback)) as *mut rt::c_void
                );
            },
        },
    },
));

impl CallFunctionOnCallbackImpl {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        DomainDispatcher_Callback::dtor(&raw mut (*this).base_Callback);
        Backend_CallFunctionOnCallback::dtor(this as *mut Backend_CallFunctionOnCallback);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, mut backendImpl: unique_ptr_WeakPtr, dispatchable: *mut Dispatchable) {
        let _backendImpl = rt::guard(&raw mut backendImpl);
        *(this as *mut Backend_CallFunctionOnCallback) = Backend_CallFunctionOnCallback::new();
        DomainDispatcher_Callback::ctor(
            &raw mut (*this).base_Callback,
            unique_ptr_WeakPtr::new(&raw mut backendImpl),
            dispatchable,
        );
        (*this).base_CallFunctionOnCallback.vptr =
            &raw const CallFunctionOnCallbackImpl_VTABLE.0.0.slots as *const rt::Table;
        (*this).base_Callback.vptr = &raw const CallFunctionOnCallbackImpl_VTABLE.0.1.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn sendSuccess(
        this: *mut Self,
        mut result: __Cr_unique_ptr_RemoteObject_46b3c,
        mut exceptionDetails: unique_ptr_ExceptionDetails,
    ) {
        let _result = rt::guard(&raw mut result);
        let _exceptionDetails = rt::guard(&raw mut exceptionDetails);
        rt::local!(serializer, ObjectSerializer);
        ObjectSerializer::ctor(serializer);
        let _serializer = rt::guard(serializer);
        ObjectSerializer::AddField_unique_ptr_RemoteObject(serializer, MakeSpan::<7>(rt::literal(b"result\0")), result);
        ObjectSerializer::AddField_unique_ptr_ExceptionDetails(
            serializer,
            MakeSpan::<17>(rt::literal(b"exceptionDetails\0")),
            exceptionDetails,
        );
        {
            rt::temp!(t_1, DispatchResponse);
            DomainDispatcher_Callback::sendIfActive(
                &raw mut (*this).base_Callback,
                ObjectSerializer::Finish(serializer),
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
            unique_ptr_Serializable::new_mutrtcvoid(std::ptr::null_mut::<rt::c_void>()),
            response,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct callFunctionOnParams {
    pub functionDeclaration: String16,
    pub objectId: __Cr_optional_695cf<String16, __optional_move_base_String16_0>,
    pub arguments: unique_ptr_vector_unique_ptr_CallArgument,
    pub silent: __Cr_optional_15d95<bool>,
    pub returnByValue: __Cr_optional_15d95<bool>,
    pub generatePreview: __Cr_optional_15d95<bool>,
    pub userGesture: __Cr_optional_15d95<bool>,
    pub awaitPromise: __Cr_optional_15d95<bool>,
    pub executionContextId: __Cr_optional_15d95<i32>,
    pub objectGroup: __Cr_optional_695cf<String16, __optional_move_base_String16_0>,
    pub throwOnSideEffect: __Cr_optional_15d95<bool>,
    pub uniqueContextId: __Cr_optional_695cf<String16, __optional_move_base_String16_0>,
    pub serializationOptions: unique_ptr_SerializationOptions,
}

impl rt::Destroy for callFunctionOnParams {
    #[inline(always)]
    unsafe fn destroy(this: *mut callFunctionOnParams) { callFunctionOnParams::dtor(this) }
}

impl callFunctionOnParams {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        String16::ctor(&raw mut (*this).functionDeclaration);
        (*this).objectId = __Cr_optional_695cf::<String16, __optional_move_base_String16_0>::__Cr_new_5e35f();
        (*this).arguments = unique_ptr_vector_unique_ptr_CallArgument::new_157();
        (*this).silent = __Cr_optional_15d95::<bool>::__Cr_new_0dd15();
        (*this).returnByValue = __Cr_optional_15d95::<bool>::__Cr_new_0dd15();
        (*this).generatePreview = __Cr_optional_15d95::<bool>::__Cr_new_0dd15();
        (*this).userGesture = __Cr_optional_15d95::<bool>::__Cr_new_0dd15();
        (*this).awaitPromise = __Cr_optional_15d95::<bool>::__Cr_new_0dd15();
        (*this).executionContextId = __Cr_optional_15d95::<i32>::__Cr_new_fc009();
        (*this).objectGroup = __Cr_optional_695cf::<String16, __optional_move_base_String16_0>::__Cr_new_5e35f();
        (*this).throwOnSideEffect = __Cr_optional_15d95::<bool>::__Cr_new_0dd15();
        (*this).uniqueContextId = __Cr_optional_695cf::<String16, __optional_move_base_String16_0>::__Cr_new_5e35f();
        (*this).serializationOptions = unique_ptr_SerializationOptions::new_157();
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        unique_ptr_SerializationOptions::__Cr_dtor_29ece(&raw mut (*this).serializationOptions);
        __Cr_optional_695cf::<String16, __optional_move_base_String16_0>::__Cr_dtor_62a34(
            &raw mut (*this).uniqueContextId,
        );
        __Cr_optional_695cf::<String16, __optional_move_base_String16_0>::__Cr_dtor_62a34(&raw mut (*this).objectGroup);
        unique_ptr_vector_unique_ptr_CallArgument::__Cr_dtor_562d7(&raw mut (*this).arguments);
        __Cr_optional_695cf::<String16, __optional_move_base_String16_0>::__Cr_dtor_62a34(&raw mut (*this).objectId);
        String16::dtor(&raw mut (*this).functionDeclaration);
    }
}

pub static callFunctionOnParams_deserializer_descriptor_fields: rt::Const<[DeserializerDescriptor_Field; 13]> =
    rt::Const::new([
        DeserializerDescriptor_Field {
            name: __Cr_span_af3c9::<i8, *const i8> {
                __data_: c"arguments".as_ptr(),
                __size_: 9,
                _of: std::marker::PhantomData,
            },
            is_optional: true,
            deserializer: Some(callFunctionOnParams_deserializer_descriptor_Lambda_811::__invoke),
        },
        DeserializerDescriptor_Field {
            name: __Cr_span_af3c9::<i8, *const i8> {
                __data_: c"awaitPromise".as_ptr(),
                __size_: 12,
                _of: std::marker::PhantomData,
            },
            is_optional: true,
            deserializer: Some(callFunctionOnParams_deserializer_descriptor_Lambda_812::__invoke),
        },
        DeserializerDescriptor_Field {
            name: __Cr_span_af3c9::<i8, *const i8> {
                __data_: c"executionContextId".as_ptr(),
                __size_: 18,
                _of: std::marker::PhantomData,
            },
            is_optional: true,
            deserializer: Some(callFunctionOnParams_deserializer_descriptor_Lambda_813::__invoke),
        },
        DeserializerDescriptor_Field {
            name: __Cr_span_af3c9::<i8, *const i8> {
                __data_: c"functionDeclaration".as_ptr(),
                __size_: 19,
                _of: std::marker::PhantomData,
            },
            is_optional: false,
            deserializer: Some(callFunctionOnParams_deserializer_descriptor_Lambda_814::__invoke),
        },
        DeserializerDescriptor_Field {
            name: __Cr_span_af3c9::<i8, *const i8> {
                __data_: c"generatePreview".as_ptr(),
                __size_: 15,
                _of: std::marker::PhantomData,
            },
            is_optional: true,
            deserializer: Some(callFunctionOnParams_deserializer_descriptor_Lambda_815::__invoke),
        },
        DeserializerDescriptor_Field {
            name: __Cr_span_af3c9::<i8, *const i8> {
                __data_: c"objectGroup".as_ptr(),
                __size_: 11,
                _of: std::marker::PhantomData,
            },
            is_optional: true,
            deserializer: Some(callFunctionOnParams_deserializer_descriptor_Lambda_816::__invoke),
        },
        DeserializerDescriptor_Field {
            name: __Cr_span_af3c9::<i8, *const i8> {
                __data_: c"objectId".as_ptr(),
                __size_: 8,
                _of: std::marker::PhantomData,
            },
            is_optional: true,
            deserializer: Some(callFunctionOnParams_deserializer_descriptor_Lambda_817::__invoke),
        },
        DeserializerDescriptor_Field {
            name: __Cr_span_af3c9::<i8, *const i8> {
                __data_: c"returnByValue".as_ptr(),
                __size_: 13,
                _of: std::marker::PhantomData,
            },
            is_optional: true,
            deserializer: Some(callFunctionOnParams_deserializer_descriptor_Lambda_818::__invoke),
        },
        DeserializerDescriptor_Field {
            name: __Cr_span_af3c9::<i8, *const i8> {
                __data_: c"serializationOptions".as_ptr(),
                __size_: 20,
                _of: std::marker::PhantomData,
            },
            is_optional: true,
            deserializer: Some(callFunctionOnParams_deserializer_descriptor_Lambda_819::__invoke),
        },
        DeserializerDescriptor_Field {
            name: __Cr_span_af3c9::<i8, *const i8> {
                __data_: c"silent".as_ptr(),
                __size_: 6,
                _of: std::marker::PhantomData,
            },
            is_optional: true,
            deserializer: Some(callFunctionOnParams_deserializer_descriptor_Lambda_820::__invoke),
        },
        DeserializerDescriptor_Field {
            name: __Cr_span_af3c9::<i8, *const i8> {
                __data_: c"throwOnSideEffect".as_ptr(),
                __size_: 17,
                _of: std::marker::PhantomData,
            },
            is_optional: true,
            deserializer: Some(callFunctionOnParams_deserializer_descriptor_Lambda_821::__invoke),
        },
        DeserializerDescriptor_Field {
            name: __Cr_span_af3c9::<i8, *const i8> {
                __data_: c"uniqueContextId".as_ptr(),
                __size_: 15,
                _of: std::marker::PhantomData,
            },
            is_optional: true,
            deserializer: Some(callFunctionOnParams_deserializer_descriptor_Lambda_822::__invoke),
        },
        DeserializerDescriptor_Field {
            name: __Cr_span_af3c9::<i8, *const i8> {
                __data_: c"userGesture".as_ptr(),
                __size_: 11,
                _of: std::marker::PhantomData,
            },
            is_optional: true,
            deserializer: Some(callFunctionOnParams_deserializer_descriptor_Lambda_823::__invoke),
        },
    ]);

impl callFunctionOnParams {
    pub unsafe fn deserializer_descriptor() -> *const DeserializerDescriptor {
        if callFunctionOnParams_deserializer_descriptor_s_desc_guard.begin() {
            DeserializerDescriptor::ctor(
                callFunctionOnParams_deserializer_descriptor_s_desc.start(),
                callFunctionOnParams_deserializer_descriptor_fields.p() as *const DeserializerDescriptor_Field,
                size_of::<[DeserializerDescriptor_Field; 13]>() / size_of::<DeserializerDescriptor_Field>(),
            );
            callFunctionOnParams_deserializer_descriptor_s_desc_guard.end();
        }
        callFunctionOnParams_deserializer_descriptor_s_desc.p()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct callFunctionOnParams_deserializer_descriptor_Lambda_811 {
    pub _empty: u8,
}

impl callFunctionOnParams_deserializer_descriptor_Lambda_811 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        v8_crdtp_ProtocolTypeTraits_f0d27::<unique_ptr_vector_unique_ptr_CallArgument>::Deserialize_unique_ptr_vector_unique_ptr_CallArgument_ptr(__state, &raw mut (*(__obj as *mut callFunctionOnParams)).arguments)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct callFunctionOnParams_deserializer_descriptor_Lambda_812 {
    pub _empty: u8,
}

impl callFunctionOnParams_deserializer_descriptor_Lambda_812 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        v8_crdtp_ProtocolTypeTraits_2f2eb::<__Cr_optional_15d95<bool>>::Deserialize_optional_bool_ptr(
            __state,
            &raw mut (*(__obj as *mut callFunctionOnParams)).awaitPromise,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct callFunctionOnParams_deserializer_descriptor_Lambda_813 {
    pub _empty: u8,
}

impl callFunctionOnParams_deserializer_descriptor_Lambda_813 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        v8_crdtp_ProtocolTypeTraits_2f2eb::<__Cr_optional_15d95<i32>>::Deserialize_optional_i32_ptr(
            __state,
            &raw mut (*(__obj as *mut callFunctionOnParams)).executionContextId,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct callFunctionOnParams_deserializer_descriptor_Lambda_814 {
    pub _empty: u8,
}

impl callFunctionOnParams_deserializer_descriptor_Lambda_814 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraits_String16::Deserialize(
            __state,
            &raw mut (*(__obj as *mut callFunctionOnParams)).functionDeclaration,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct callFunctionOnParams_deserializer_descriptor_Lambda_815 {
    pub _empty: u8,
}

impl callFunctionOnParams_deserializer_descriptor_Lambda_815 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        v8_crdtp_ProtocolTypeTraits_2f2eb::<__Cr_optional_15d95<bool>>::Deserialize_optional_bool_ptr(
            __state,
            &raw mut (*(__obj as *mut callFunctionOnParams)).generatePreview,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct callFunctionOnParams_deserializer_descriptor_Lambda_816 {
    pub _empty: u8,
}

impl callFunctionOnParams_deserializer_descriptor_Lambda_816 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraits_optional_String16::Deserialize_optional_String16_ptr(
            __state,
            &raw mut (*(__obj as *mut callFunctionOnParams)).objectGroup,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct callFunctionOnParams_deserializer_descriptor_Lambda_817 {
    pub _empty: u8,
}

impl callFunctionOnParams_deserializer_descriptor_Lambda_817 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraits_optional_String16::Deserialize_optional_String16_ptr(
            __state,
            &raw mut (*(__obj as *mut callFunctionOnParams)).objectId,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct callFunctionOnParams_deserializer_descriptor_Lambda_818 {
    pub _empty: u8,
}

impl callFunctionOnParams_deserializer_descriptor_Lambda_818 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        v8_crdtp_ProtocolTypeTraits_2f2eb::<__Cr_optional_15d95<bool>>::Deserialize_optional_bool_ptr(
            __state,
            &raw mut (*(__obj as *mut callFunctionOnParams)).returnByValue,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct callFunctionOnParams_deserializer_descriptor_Lambda_819 {
    pub _empty: u8,
}

impl callFunctionOnParams_deserializer_descriptor_Lambda_819 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        v8_crdtp_ProtocolTypeTraits_3c3e5::<unique_ptr_SerializationOptions>::Deserialize_unique_ptr_SerializationOptions_ptr(__state, &raw mut (*(__obj as *mut callFunctionOnParams)).serializationOptions)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct callFunctionOnParams_deserializer_descriptor_Lambda_820 {
    pub _empty: u8,
}

impl callFunctionOnParams_deserializer_descriptor_Lambda_820 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        v8_crdtp_ProtocolTypeTraits_2f2eb::<__Cr_optional_15d95<bool>>::Deserialize_optional_bool_ptr(
            __state,
            &raw mut (*(__obj as *mut callFunctionOnParams)).silent,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct callFunctionOnParams_deserializer_descriptor_Lambda_821 {
    pub _empty: u8,
}

impl callFunctionOnParams_deserializer_descriptor_Lambda_821 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        v8_crdtp_ProtocolTypeTraits_2f2eb::<__Cr_optional_15d95<bool>>::Deserialize_optional_bool_ptr(
            __state,
            &raw mut (*(__obj as *mut callFunctionOnParams)).throwOnSideEffect,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct callFunctionOnParams_deserializer_descriptor_Lambda_822 {
    pub _empty: u8,
}

impl callFunctionOnParams_deserializer_descriptor_Lambda_822 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraits_optional_String16::Deserialize_optional_String16_ptr(
            __state,
            &raw mut (*(__obj as *mut callFunctionOnParams)).uniqueContextId,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct callFunctionOnParams_deserializer_descriptor_Lambda_823 {
    pub _empty: u8,
}

impl callFunctionOnParams_deserializer_descriptor_Lambda_823 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        v8_crdtp_ProtocolTypeTraits_2f2eb::<__Cr_optional_15d95<bool>>::Deserialize_optional_bool_ptr(
            __state,
            &raw mut (*(__obj as *mut callFunctionOnParams)).userGesture,
        )
    }
}

pub static callFunctionOnParams_deserializer_descriptor_s_desc: rt::Late<DeserializerDescriptor> = rt::Late::zeroed();

pub static callFunctionOnParams_deserializer_descriptor_s_desc_guard: rt::StaticGuard = rt::StaticGuard::new();

impl DomainDispatcherImpl {
    pub unsafe fn callFunctionOn(this: *mut Self, dispatchable: *mut Dispatchable) {
        // Prepare input parameters.
        rt::local!(deserializer, DeserializerState);
        {
            rt::temp!(t_2, unique_ptr_DeferredMessage);
            *t_2.p() = DeferredMessage::FromSpan(Dispatchable::Params(dispatchable));
            let this_1 = (*t_2.live()).op_arrow() as *const DeferredMessage;
            ((**(this_1 as *const *const DeferredMessage_vtable)).MakeDeserializer)(deserializer, this_1);
        }
        let _deserializer = rt::guard(deserializer);
        rt::local!(params, callFunctionOnParams);
        callFunctionOnParams::ctor(params);
        let _params = rt::guard(params);
        if !DeserializableProtocolObject::<callFunctionOnParams>::Deserialize_callFunctionOnParams_ptr(
            deserializer,
            params,
        ) {
            DomainDispatcher::ReportInvalidParams(this as *mut DomainDispatcher, dispatchable, deserializer);
            return;
        }
        {
            rt::temp!(t_3, __Cr_optional_695cf<String16, __optional_move_base_String16_0>);
            rt::temp!(t_4, __Cr_optional_695cf<String16, __optional_move_base_String16_0>);
            rt::temp!(t_5, __Cr_optional_695cf<String16, __optional_move_base_String16_0>);
            rt::temp!(t_6, unique_ptr_WeakPtr);
            rt::temp!(t_7, unique_ptr_CallFunctionOnCallbackImpl);
            V8RuntimeAgentImpl::callFunctionOn(
                (*this).m_backend as *mut V8RuntimeAgentImpl,
                &raw const (*params).functionDeclaration,
                {
                    __Cr_optional_695cf::<String16, __optional_move_base_String16_0>::ctor_optional_String16_ref(
                        t_3.p(),
                        &raw mut (*params).objectId,
                    );
                    t_3.live()
                },
                unique_ptr_vector_unique_ptr_CallArgument::new(&raw mut (*params).arguments),
                (*params).silent,
                (*params).returnByValue,
                (*params).generatePreview,
                (*params).userGesture,
                (*params).awaitPromise,
                (*params).executionContextId,
                {
                    __Cr_optional_695cf::<String16, __optional_move_base_String16_0>::ctor_optional_String16_ref(
                        t_4.p(),
                        &raw mut (*params).objectGroup,
                    );
                    t_4.live()
                },
                (*params).throwOnSideEffect,
                {
                    __Cr_optional_695cf::<String16, __optional_move_base_String16_0>::ctor_optional_String16_ref(
                        t_5.p(),
                        &raw mut (*params).uniqueContextId,
                    );
                    t_5.live()
                },
                unique_ptr_SerializationOptions::new(&raw mut (*params).serializationOptions),
                unique_ptr_CallFunctionOnCallback::__Cr_new_T_192_5224d::<CallFunctionOnCallbackImpl>({
                    *t_6.p() = DomainDispatcher::weakPtr(this as *mut DomainDispatcher);
                    *t_7.p() = make_unique_0440(t_6.live(), dispatchable);
                    t_7.live()
                }),
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct compileScriptParams {
    pub expression: String16,
    pub sourceURL: String16,
    pub persistScript: bool,
    pub executionContextId: __Cr_optional_15d95<i32>,
}

impl rt::Destroy for compileScriptParams {
    #[inline(always)]
    unsafe fn destroy(this: *mut compileScriptParams) { compileScriptParams::dtor(this) }
}

impl compileScriptParams {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        String16::ctor(&raw mut (*this).expression);
        String16::ctor(&raw mut (*this).sourceURL);
        (*this).executionContextId = __Cr_optional_15d95::<i32>::__Cr_new_fc009();
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        String16::dtor(&raw mut (*this).sourceURL);
        String16::dtor(&raw mut (*this).expression);
    }
}

pub static compileScriptParams_deserializer_descriptor_fields: rt::Const<[DeserializerDescriptor_Field; 4]> =
    rt::Const::new([
        DeserializerDescriptor_Field {
            name: __Cr_span_af3c9::<i8, *const i8> {
                __data_: c"executionContextId".as_ptr(),
                __size_: 18,
                _of: std::marker::PhantomData,
            },
            is_optional: true,
            deserializer: Some(compileScriptParams_deserializer_descriptor_Lambda_852::__invoke),
        },
        DeserializerDescriptor_Field {
            name: __Cr_span_af3c9::<i8, *const i8> {
                __data_: c"expression".as_ptr(),
                __size_: 10,
                _of: std::marker::PhantomData,
            },
            is_optional: false,
            deserializer: Some(compileScriptParams_deserializer_descriptor_Lambda_853::__invoke),
        },
        DeserializerDescriptor_Field {
            name: __Cr_span_af3c9::<i8, *const i8> {
                __data_: c"persistScript".as_ptr(),
                __size_: 13,
                _of: std::marker::PhantomData,
            },
            is_optional: false,
            deserializer: Some(compileScriptParams_deserializer_descriptor_Lambda_854::__invoke),
        },
        DeserializerDescriptor_Field {
            name: __Cr_span_af3c9::<i8, *const i8> {
                __data_: c"sourceURL".as_ptr(),
                __size_: 9,
                _of: std::marker::PhantomData,
            },
            is_optional: false,
            deserializer: Some(compileScriptParams_deserializer_descriptor_Lambda_855::__invoke),
        },
    ]);

impl compileScriptParams {
    pub unsafe fn deserializer_descriptor() -> *const DeserializerDescriptor {
        if compileScriptParams_deserializer_descriptor_s_desc_guard.begin() {
            DeserializerDescriptor::ctor(
                compileScriptParams_deserializer_descriptor_s_desc.start(),
                compileScriptParams_deserializer_descriptor_fields.p() as *const DeserializerDescriptor_Field,
                size_of::<[DeserializerDescriptor_Field; 4]>() / size_of::<DeserializerDescriptor_Field>(),
            );
            compileScriptParams_deserializer_descriptor_s_desc_guard.end();
        }
        compileScriptParams_deserializer_descriptor_s_desc.p()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct compileScriptParams_deserializer_descriptor_Lambda_852 {
    pub _empty: u8,
}

impl compileScriptParams_deserializer_descriptor_Lambda_852 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        v8_crdtp_ProtocolTypeTraits_2f2eb::<__Cr_optional_15d95<i32>>::Deserialize_optional_i32_ptr(
            __state,
            &raw mut (*(__obj as *mut compileScriptParams)).executionContextId,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct compileScriptParams_deserializer_descriptor_Lambda_853 {
    pub _empty: u8,
}

impl compileScriptParams_deserializer_descriptor_Lambda_853 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraits_String16::Deserialize(__state, &raw mut (*(__obj as *mut compileScriptParams)).expression)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct compileScriptParams_deserializer_descriptor_Lambda_854 {
    pub _empty: u8,
}

impl compileScriptParams_deserializer_descriptor_Lambda_854 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraits_bool::Deserialize(__state, &raw mut (*(__obj as *mut compileScriptParams)).persistScript)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct compileScriptParams_deserializer_descriptor_Lambda_855 {
    pub _empty: u8,
}

impl compileScriptParams_deserializer_descriptor_Lambda_855 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraits_String16::Deserialize(__state, &raw mut (*(__obj as *mut compileScriptParams)).sourceURL)
    }
}

pub static compileScriptParams_deserializer_descriptor_s_desc: rt::Late<DeserializerDescriptor> = rt::Late::zeroed();

pub static compileScriptParams_deserializer_descriptor_s_desc_guard: rt::StaticGuard = rt::StaticGuard::new();

impl DomainDispatcherImpl {
    pub unsafe fn compileScript(this: *mut Self, dispatchable: *mut Dispatchable) {
        // Prepare input parameters.
        rt::local!(deserializer, DeserializerState);
        {
            rt::temp!(t_2, unique_ptr_DeferredMessage);
            *t_2.p() = DeferredMessage::FromSpan(Dispatchable::Params(dispatchable));
            let this_1 = (*t_2.live()).op_arrow() as *const DeferredMessage;
            ((**(this_1 as *const *const DeferredMessage_vtable)).MakeDeserializer)(deserializer, this_1);
        }
        let _deserializer = rt::guard(deserializer);
        rt::local!(params, compileScriptParams);
        compileScriptParams::ctor(params);
        let _params = rt::guard(params);
        if !DeserializableProtocolObject::<compileScriptParams>::Deserialize_compileScriptParams_ptr(
            deserializer,
            params,
        ) {
            DomainDispatcher::ReportInvalidParams(this as *mut DomainDispatcher, dispatchable, deserializer);
            return;
        }
        // Declare output parameters.
        let mut out_scriptId = __Cr_optional_695cf::<String16, __optional_move_base_String16_0>::__Cr_new_5e35f();
        let _out_scriptId = rt::guard(&raw mut out_scriptId);
        let mut out_exceptionDetails = unique_ptr_ExceptionDetails::new_157();
        let _out_exceptionDetails = rt::guard(&raw mut out_exceptionDetails);
        let mut weak = DomainDispatcher::weakPtr(this as *mut DomainDispatcher);
        let _weak = rt::guard(&raw mut weak);
        rt::local!(response, DispatchResponse);
        V8RuntimeAgentImpl::compileScript(
            response,
            (*this).m_backend as *mut V8RuntimeAgentImpl,
            &raw const (*params).expression,
            &raw const (*params).sourceURL,
            (*params).persistScript,
            (*params).executionContextId,
            &raw mut out_scriptId,
            &raw mut out_exceptionDetails,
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
                ObjectSerializer::AddField_optional_String16(
                    serializer,
                    MakeSpan::<9>(rt::literal(b"scriptId\0")),
                    &raw const out_scriptId,
                );
                ObjectSerializer::AddField_unique_ptr_ExceptionDetails(
                    serializer,
                    MakeSpan::<17>(rt::literal(b"exceptionDetails\0")),
                    out_exceptionDetails,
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

    pub unsafe fn disable(this: *mut Self, dispatchable: *mut Dispatchable) {
        // Prepare input parameters.

        let mut weak = DomainDispatcher::weakPtr(this as *mut DomainDispatcher);
        let _weak = rt::guard(&raw mut weak);
        rt::local!(response, DispatchResponse);
        V8RuntimeAgentImpl::disable(response, (*this).m_backend as *mut V8RuntimeAgentImpl);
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

    pub unsafe fn discardConsoleEntries(this: *mut Self, dispatchable: *mut Dispatchable) {
        // Prepare input parameters.

        let mut weak = DomainDispatcher::weakPtr(this as *mut DomainDispatcher);
        let _weak = rt::guard(&raw mut weak);
        rt::local!(response, DispatchResponse);
        V8RuntimeAgentImpl::discardConsoleEntries(response, (*this).m_backend as *mut V8RuntimeAgentImpl);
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
        V8RuntimeAgentImpl::enable(response, (*this).m_backend as *mut V8RuntimeAgentImpl);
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
pub struct EvaluateCallbackImpl {
    pub base_EvaluateCallback: Backend_EvaluateCallback,
    pub base_Callback: DomainDispatcher_Callback,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EvaluateCallbackImpl_vtable {
    pub sendSuccess: unsafe fn(*mut EvaluateCallbackImpl, usize, usize),
    pub sendFailure: unsafe fn(*mut EvaluateCallbackImpl, *const DispatchResponse),
    pub fallThrough: unsafe fn(*mut EvaluateCallbackImpl),
    pub destroy: unsafe fn(*mut EvaluateCallbackImpl),
    pub delete: unsafe fn(*mut EvaluateCallbackImpl),
}

pub static EvaluateCallbackImpl_VTABLE: rt::Const<(
    rt::VTable<EvaluateCallbackImpl_vtable>,
    rt::VTable<DomainDispatcher_Callback_vtable>,
)> =
    rt::Const::new((
        rt::VTable {
            offset_to_top: 0,
            type_info: std::ptr::null(),
            slots: EvaluateCallbackImpl_vtable {
                sendSuccess: |p0, p1, p2| unsafe {
                    EvaluateCallbackImpl::sendSuccess(p0, rt::same_bytes(p1), rt::same_bytes(p2))
                },
                sendFailure: EvaluateCallbackImpl::sendFailure,
                fallThrough: EvaluateCallbackImpl::fallThrough,
                destroy: EvaluateCallbackImpl::dtor,
                delete: |p0| unsafe {
                    EvaluateCallbackImpl::dtor(p0);
                    rt::operator_delete(p0 as *mut rt::c_void);
                },
            },
        },
        rt::VTable {
            offset_to_top: -(offset_of!(EvaluateCallbackImpl, base_Callback) as isize),
            type_info: std::ptr::null(),
            slots: DomainDispatcher_Callback_vtable {
                destroy: |p0| unsafe {
                    EvaluateCallbackImpl::dtor((p0 as *mut u8).sub(offset_of!(EvaluateCallbackImpl, base_Callback))
                        as *mut EvaluateCallbackImpl)
                },
                delete: |p0| unsafe {
                    EvaluateCallbackImpl::dtor((p0 as *mut u8).sub(offset_of!(EvaluateCallbackImpl, base_Callback))
                        as *mut EvaluateCallbackImpl);
                    rt::operator_delete(
                        (p0 as *mut u8).sub(offset_of!(EvaluateCallbackImpl, base_Callback)) as *mut rt::c_void
                    );
                },
            },
        },
    ));

impl EvaluateCallbackImpl {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        DomainDispatcher_Callback::dtor(&raw mut (*this).base_Callback);
        Backend_EvaluateCallback::dtor(this as *mut Backend_EvaluateCallback);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, mut backendImpl: unique_ptr_WeakPtr, dispatchable: *mut Dispatchable) {
        let _backendImpl = rt::guard(&raw mut backendImpl);
        *(this as *mut Backend_EvaluateCallback) = Backend_EvaluateCallback::new();
        DomainDispatcher_Callback::ctor(
            &raw mut (*this).base_Callback,
            unique_ptr_WeakPtr::new(&raw mut backendImpl),
            dispatchable,
        );
        (*this).base_EvaluateCallback.vptr = &raw const EvaluateCallbackImpl_VTABLE.0.0.slots as *const rt::Table;
        (*this).base_Callback.vptr = &raw const EvaluateCallbackImpl_VTABLE.0.1.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn sendSuccess(
        this: *mut Self,
        mut result: __Cr_unique_ptr_RemoteObject_46b3c,
        mut exceptionDetails: unique_ptr_ExceptionDetails,
    ) {
        let _result = rt::guard(&raw mut result);
        let _exceptionDetails = rt::guard(&raw mut exceptionDetails);
        rt::local!(serializer, ObjectSerializer);
        ObjectSerializer::ctor(serializer);
        let _serializer = rt::guard(serializer);
        ObjectSerializer::AddField_unique_ptr_RemoteObject(serializer, MakeSpan::<7>(rt::literal(b"result\0")), result);
        ObjectSerializer::AddField_unique_ptr_ExceptionDetails(
            serializer,
            MakeSpan::<17>(rt::literal(b"exceptionDetails\0")),
            exceptionDetails,
        );
        {
            rt::temp!(t_1, DispatchResponse);
            DomainDispatcher_Callback::sendIfActive(
                &raw mut (*this).base_Callback,
                ObjectSerializer::Finish(serializer),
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
            unique_ptr_Serializable::new_mutrtcvoid(std::ptr::null_mut::<rt::c_void>()),
            response,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct evaluateParams {
    pub expression: String16,
    pub objectGroup: __Cr_optional_695cf<String16, __optional_move_base_String16_0>,
    pub includeCommandLineAPI: __Cr_optional_15d95<bool>,
    pub silent: __Cr_optional_15d95<bool>,
    pub contextId: __Cr_optional_15d95<i32>,
    pub returnByValue: __Cr_optional_15d95<bool>,
    pub generatePreview: __Cr_optional_15d95<bool>,
    pub userGesture: __Cr_optional_15d95<bool>,
    pub awaitPromise: __Cr_optional_15d95<bool>,
    pub throwOnSideEffect: __Cr_optional_15d95<bool>,
    pub timeout: __Cr_optional_15d95<f64>,
    pub disableBreaks: __Cr_optional_15d95<bool>,
    pub replMode: __Cr_optional_15d95<bool>,
    pub allowUnsafeEvalBlockedByCSP: __Cr_optional_15d95<bool>,
    pub uniqueContextId: __Cr_optional_695cf<String16, __optional_move_base_String16_0>,
    pub serializationOptions: unique_ptr_SerializationOptions,
}

impl rt::Destroy for evaluateParams {
    #[inline(always)]
    unsafe fn destroy(this: *mut evaluateParams) { evaluateParams::dtor(this) }
}

impl evaluateParams {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        String16::ctor(&raw mut (*this).expression);
        (*this).objectGroup = __Cr_optional_695cf::<String16, __optional_move_base_String16_0>::__Cr_new_5e35f();
        (*this).includeCommandLineAPI = __Cr_optional_15d95::<bool>::__Cr_new_0dd15();
        (*this).silent = __Cr_optional_15d95::<bool>::__Cr_new_0dd15();
        (*this).contextId = __Cr_optional_15d95::<i32>::__Cr_new_fc009();
        (*this).returnByValue = __Cr_optional_15d95::<bool>::__Cr_new_0dd15();
        (*this).generatePreview = __Cr_optional_15d95::<bool>::__Cr_new_0dd15();
        (*this).userGesture = __Cr_optional_15d95::<bool>::__Cr_new_0dd15();
        (*this).awaitPromise = __Cr_optional_15d95::<bool>::__Cr_new_0dd15();
        (*this).throwOnSideEffect = __Cr_optional_15d95::<bool>::__Cr_new_0dd15();
        (*this).timeout = __Cr_optional_15d95::<f64>::__Cr_new_b53cd();
        (*this).disableBreaks = __Cr_optional_15d95::<bool>::__Cr_new_0dd15();
        (*this).replMode = __Cr_optional_15d95::<bool>::__Cr_new_0dd15();
        (*this).allowUnsafeEvalBlockedByCSP = __Cr_optional_15d95::<bool>::__Cr_new_0dd15();
        (*this).uniqueContextId = __Cr_optional_695cf::<String16, __optional_move_base_String16_0>::__Cr_new_5e35f();
        (*this).serializationOptions = unique_ptr_SerializationOptions::new_157();
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        unique_ptr_SerializationOptions::__Cr_dtor_29ece(&raw mut (*this).serializationOptions);
        __Cr_optional_695cf::<String16, __optional_move_base_String16_0>::__Cr_dtor_62a34(
            &raw mut (*this).uniqueContextId,
        );
        __Cr_optional_695cf::<String16, __optional_move_base_String16_0>::__Cr_dtor_62a34(&raw mut (*this).objectGroup);
        String16::dtor(&raw mut (*this).expression);
    }
}

pub static evaluateParams_deserializer_descriptor_fields: rt::Const<[DeserializerDescriptor_Field; 16]> =
    rt::Const::new([
        DeserializerDescriptor_Field {
            name: __Cr_span_af3c9::<i8, *const i8> {
                __data_: c"allowUnsafeEvalBlockedByCSP".as_ptr(),
                __size_: 27,
                _of: std::marker::PhantomData,
            },
            is_optional: true,
            deserializer: Some(evaluateParams_deserializer_descriptor_Lambda_1002::__invoke),
        },
        DeserializerDescriptor_Field {
            name: __Cr_span_af3c9::<i8, *const i8> {
                __data_: c"awaitPromise".as_ptr(),
                __size_: 12,
                _of: std::marker::PhantomData,
            },
            is_optional: true,
            deserializer: Some(evaluateParams_deserializer_descriptor_Lambda_1003::__invoke),
        },
        DeserializerDescriptor_Field {
            name: __Cr_span_af3c9::<i8, *const i8> {
                __data_: c"contextId".as_ptr(),
                __size_: 9,
                _of: std::marker::PhantomData,
            },
            is_optional: true,
            deserializer: Some(evaluateParams_deserializer_descriptor_Lambda_1004::__invoke),
        },
        DeserializerDescriptor_Field {
            name: __Cr_span_af3c9::<i8, *const i8> {
                __data_: c"disableBreaks".as_ptr(),
                __size_: 13,
                _of: std::marker::PhantomData,
            },
            is_optional: true,
            deserializer: Some(evaluateParams_deserializer_descriptor_Lambda_1005::__invoke),
        },
        DeserializerDescriptor_Field {
            name: __Cr_span_af3c9::<i8, *const i8> {
                __data_: c"expression".as_ptr(),
                __size_: 10,
                _of: std::marker::PhantomData,
            },
            is_optional: false,
            deserializer: Some(evaluateParams_deserializer_descriptor_Lambda_1006::__invoke),
        },
        DeserializerDescriptor_Field {
            name: __Cr_span_af3c9::<i8, *const i8> {
                __data_: c"generatePreview".as_ptr(),
                __size_: 15,
                _of: std::marker::PhantomData,
            },
            is_optional: true,
            deserializer: Some(evaluateParams_deserializer_descriptor_Lambda_1007::__invoke),
        },
        DeserializerDescriptor_Field {
            name: __Cr_span_af3c9::<i8, *const i8> {
                __data_: c"includeCommandLineAPI".as_ptr(),
                __size_: 21,
                _of: std::marker::PhantomData,
            },
            is_optional: true,
            deserializer: Some(evaluateParams_deserializer_descriptor_Lambda_1008::__invoke),
        },
        DeserializerDescriptor_Field {
            name: __Cr_span_af3c9::<i8, *const i8> {
                __data_: c"objectGroup".as_ptr(),
                __size_: 11,
                _of: std::marker::PhantomData,
            },
            is_optional: true,
            deserializer: Some(evaluateParams_deserializer_descriptor_Lambda_1009::__invoke),
        },
        DeserializerDescriptor_Field {
            name: __Cr_span_af3c9::<i8, *const i8> {
                __data_: c"replMode".as_ptr(),
                __size_: 8,
                _of: std::marker::PhantomData,
            },
            is_optional: true,
            deserializer: Some(evaluateParams_deserializer_descriptor_Lambda_1010::__invoke),
        },
        DeserializerDescriptor_Field {
            name: __Cr_span_af3c9::<i8, *const i8> {
                __data_: c"returnByValue".as_ptr(),
                __size_: 13,
                _of: std::marker::PhantomData,
            },
            is_optional: true,
            deserializer: Some(evaluateParams_deserializer_descriptor_Lambda_1011::__invoke),
        },
        DeserializerDescriptor_Field {
            name: __Cr_span_af3c9::<i8, *const i8> {
                __data_: c"serializationOptions".as_ptr(),
                __size_: 20,
                _of: std::marker::PhantomData,
            },
            is_optional: true,
            deserializer: Some(evaluateParams_deserializer_descriptor_Lambda_1012::__invoke),
        },
        DeserializerDescriptor_Field {
            name: __Cr_span_af3c9::<i8, *const i8> {
                __data_: c"silent".as_ptr(),
                __size_: 6,
                _of: std::marker::PhantomData,
            },
            is_optional: true,
            deserializer: Some(evaluateParams_deserializer_descriptor_Lambda_1013::__invoke),
        },
        DeserializerDescriptor_Field {
            name: __Cr_span_af3c9::<i8, *const i8> {
                __data_: c"throwOnSideEffect".as_ptr(),
                __size_: 17,
                _of: std::marker::PhantomData,
            },
            is_optional: true,
            deserializer: Some(evaluateParams_deserializer_descriptor_Lambda_1014::__invoke),
        },
        DeserializerDescriptor_Field {
            name: __Cr_span_af3c9::<i8, *const i8> {
                __data_: c"timeout".as_ptr(),
                __size_: 7,
                _of: std::marker::PhantomData,
            },
            is_optional: true,
            deserializer: Some(evaluateParams_deserializer_descriptor_Lambda_1015::__invoke),
        },
        DeserializerDescriptor_Field {
            name: __Cr_span_af3c9::<i8, *const i8> {
                __data_: c"uniqueContextId".as_ptr(),
                __size_: 15,
                _of: std::marker::PhantomData,
            },
            is_optional: true,
            deserializer: Some(evaluateParams_deserializer_descriptor_Lambda_1016::__invoke),
        },
        DeserializerDescriptor_Field {
            name: __Cr_span_af3c9::<i8, *const i8> {
                __data_: c"userGesture".as_ptr(),
                __size_: 11,
                _of: std::marker::PhantomData,
            },
            is_optional: true,
            deserializer: Some(evaluateParams_deserializer_descriptor_Lambda_1017::__invoke),
        },
    ]);

impl evaluateParams {
    pub unsafe fn deserializer_descriptor() -> *const DeserializerDescriptor {
        if evaluateParams_deserializer_descriptor_s_desc_guard.begin() {
            DeserializerDescriptor::ctor(
                evaluateParams_deserializer_descriptor_s_desc.start(),
                evaluateParams_deserializer_descriptor_fields.p() as *const DeserializerDescriptor_Field,
                size_of::<[DeserializerDescriptor_Field; 16]>() / size_of::<DeserializerDescriptor_Field>(),
            );
            evaluateParams_deserializer_descriptor_s_desc_guard.end();
        }
        evaluateParams_deserializer_descriptor_s_desc.p()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct evaluateParams_deserializer_descriptor_Lambda_1002 {
    pub _empty: u8,
}

impl evaluateParams_deserializer_descriptor_Lambda_1002 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        v8_crdtp_ProtocolTypeTraits_2f2eb::<__Cr_optional_15d95<bool>>::Deserialize_optional_bool_ptr(
            __state,
            &raw mut (*(__obj as *mut evaluateParams)).allowUnsafeEvalBlockedByCSP,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct evaluateParams_deserializer_descriptor_Lambda_1003 {
    pub _empty: u8,
}

impl evaluateParams_deserializer_descriptor_Lambda_1003 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        v8_crdtp_ProtocolTypeTraits_2f2eb::<__Cr_optional_15d95<bool>>::Deserialize_optional_bool_ptr(
            __state,
            &raw mut (*(__obj as *mut evaluateParams)).awaitPromise,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct evaluateParams_deserializer_descriptor_Lambda_1004 {
    pub _empty: u8,
}

impl evaluateParams_deserializer_descriptor_Lambda_1004 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        v8_crdtp_ProtocolTypeTraits_2f2eb::<__Cr_optional_15d95<i32>>::Deserialize_optional_i32_ptr(
            __state,
            &raw mut (*(__obj as *mut evaluateParams)).contextId,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct evaluateParams_deserializer_descriptor_Lambda_1005 {
    pub _empty: u8,
}

impl evaluateParams_deserializer_descriptor_Lambda_1005 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        v8_crdtp_ProtocolTypeTraits_2f2eb::<__Cr_optional_15d95<bool>>::Deserialize_optional_bool_ptr(
            __state,
            &raw mut (*(__obj as *mut evaluateParams)).disableBreaks,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct evaluateParams_deserializer_descriptor_Lambda_1006 {
    pub _empty: u8,
}

impl evaluateParams_deserializer_descriptor_Lambda_1006 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraits_String16::Deserialize(__state, &raw mut (*(__obj as *mut evaluateParams)).expression)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct evaluateParams_deserializer_descriptor_Lambda_1007 {
    pub _empty: u8,
}

impl evaluateParams_deserializer_descriptor_Lambda_1007 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        v8_crdtp_ProtocolTypeTraits_2f2eb::<__Cr_optional_15d95<bool>>::Deserialize_optional_bool_ptr(
            __state,
            &raw mut (*(__obj as *mut evaluateParams)).generatePreview,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct evaluateParams_deserializer_descriptor_Lambda_1008 {
    pub _empty: u8,
}

impl evaluateParams_deserializer_descriptor_Lambda_1008 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        v8_crdtp_ProtocolTypeTraits_2f2eb::<__Cr_optional_15d95<bool>>::Deserialize_optional_bool_ptr(
            __state,
            &raw mut (*(__obj as *mut evaluateParams)).includeCommandLineAPI,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct evaluateParams_deserializer_descriptor_Lambda_1009 {
    pub _empty: u8,
}

impl evaluateParams_deserializer_descriptor_Lambda_1009 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraits_optional_String16::Deserialize_optional_String16_ptr(
            __state,
            &raw mut (*(__obj as *mut evaluateParams)).objectGroup,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct evaluateParams_deserializer_descriptor_Lambda_1010 {
    pub _empty: u8,
}

impl evaluateParams_deserializer_descriptor_Lambda_1010 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        v8_crdtp_ProtocolTypeTraits_2f2eb::<__Cr_optional_15d95<bool>>::Deserialize_optional_bool_ptr(
            __state,
            &raw mut (*(__obj as *mut evaluateParams)).replMode,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct evaluateParams_deserializer_descriptor_Lambda_1011 {
    pub _empty: u8,
}

impl evaluateParams_deserializer_descriptor_Lambda_1011 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        v8_crdtp_ProtocolTypeTraits_2f2eb::<__Cr_optional_15d95<bool>>::Deserialize_optional_bool_ptr(
            __state,
            &raw mut (*(__obj as *mut evaluateParams)).returnByValue,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct evaluateParams_deserializer_descriptor_Lambda_1012 {
    pub _empty: u8,
}

impl evaluateParams_deserializer_descriptor_Lambda_1012 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        v8_crdtp_ProtocolTypeTraits_3c3e5::<unique_ptr_SerializationOptions>::Deserialize_unique_ptr_SerializationOptions_ptr(__state, &raw mut (*(__obj as *mut evaluateParams)).serializationOptions)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct evaluateParams_deserializer_descriptor_Lambda_1013 {
    pub _empty: u8,
}

impl evaluateParams_deserializer_descriptor_Lambda_1013 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        v8_crdtp_ProtocolTypeTraits_2f2eb::<__Cr_optional_15d95<bool>>::Deserialize_optional_bool_ptr(
            __state,
            &raw mut (*(__obj as *mut evaluateParams)).silent,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct evaluateParams_deserializer_descriptor_Lambda_1014 {
    pub _empty: u8,
}

impl evaluateParams_deserializer_descriptor_Lambda_1014 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        v8_crdtp_ProtocolTypeTraits_2f2eb::<__Cr_optional_15d95<bool>>::Deserialize_optional_bool_ptr(
            __state,
            &raw mut (*(__obj as *mut evaluateParams)).throwOnSideEffect,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct evaluateParams_deserializer_descriptor_Lambda_1015 {
    pub _empty: u8,
}

impl evaluateParams_deserializer_descriptor_Lambda_1015 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        v8_crdtp_ProtocolTypeTraits_2f2eb::<__Cr_optional_15d95<f64>>::Deserialize(
            __state,
            &raw mut (*(__obj as *mut evaluateParams)).timeout,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct evaluateParams_deserializer_descriptor_Lambda_1016 {
    pub _empty: u8,
}

impl evaluateParams_deserializer_descriptor_Lambda_1016 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraits_optional_String16::Deserialize_optional_String16_ptr(
            __state,
            &raw mut (*(__obj as *mut evaluateParams)).uniqueContextId,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct evaluateParams_deserializer_descriptor_Lambda_1017 {
    pub _empty: u8,
}

impl evaluateParams_deserializer_descriptor_Lambda_1017 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        v8_crdtp_ProtocolTypeTraits_2f2eb::<__Cr_optional_15d95<bool>>::Deserialize_optional_bool_ptr(
            __state,
            &raw mut (*(__obj as *mut evaluateParams)).userGesture,
        )
    }
}

pub static evaluateParams_deserializer_descriptor_s_desc: rt::Late<DeserializerDescriptor> = rt::Late::zeroed();

pub static evaluateParams_deserializer_descriptor_s_desc_guard: rt::StaticGuard = rt::StaticGuard::new();

impl DomainDispatcherImpl {
    pub unsafe fn evaluate(this: *mut Self, dispatchable: *mut Dispatchable) {
        // Prepare input parameters.
        rt::local!(deserializer, DeserializerState);
        {
            rt::temp!(t_2, unique_ptr_DeferredMessage);
            *t_2.p() = DeferredMessage::FromSpan(Dispatchable::Params(dispatchable));
            let this_1 = (*t_2.live()).op_arrow() as *const DeferredMessage;
            ((**(this_1 as *const *const DeferredMessage_vtable)).MakeDeserializer)(deserializer, this_1);
        }
        let _deserializer = rt::guard(deserializer);
        rt::local!(params, evaluateParams);
        evaluateParams::ctor(params);
        let _params = rt::guard(params);
        if !DeserializableProtocolObject::<evaluateParams>::Deserialize_evaluateParams_ptr(deserializer, params) {
            DomainDispatcher::ReportInvalidParams(this as *mut DomainDispatcher, dispatchable, deserializer);
            return;
        }
        {
            rt::temp!(t_3, __Cr_optional_695cf<String16, __optional_move_base_String16_0>);
            rt::temp!(t_4, __Cr_optional_695cf<String16, __optional_move_base_String16_0>);
            rt::temp!(t_5, unique_ptr_WeakPtr);
            rt::temp!(t_6, unique_ptr_EvaluateCallbackImpl);
            V8RuntimeAgentImpl::evaluate(
                (*this).m_backend as *mut V8RuntimeAgentImpl,
                &raw const (*params).expression,
                {
                    __Cr_optional_695cf::<String16, __optional_move_base_String16_0>::ctor_optional_String16_ref(
                        t_3.p(),
                        &raw mut (*params).objectGroup,
                    );
                    t_3.live()
                },
                (*params).includeCommandLineAPI,
                (*params).silent,
                (*params).contextId,
                (*params).returnByValue,
                (*params).generatePreview,
                (*params).userGesture,
                (*params).awaitPromise,
                (*params).throwOnSideEffect,
                (*params).timeout,
                (*params).disableBreaks,
                (*params).replMode,
                (*params).allowUnsafeEvalBlockedByCSP,
                {
                    __Cr_optional_695cf::<String16, __optional_move_base_String16_0>::ctor_optional_String16_ref(
                        t_4.p(),
                        &raw mut (*params).uniqueContextId,
                    );
                    t_4.live()
                },
                unique_ptr_SerializationOptions::new(&raw mut (*params).serializationOptions),
                unique_ptr_EvaluateCallback::__Cr_new_T_192_5224d::<EvaluateCallbackImpl>({
                    *t_5.p() = DomainDispatcher::weakPtr(this as *mut DomainDispatcher);
                    *t_6.p() = make_unique_055d(t_5.live(), dispatchable);
                    t_6.live()
                }),
            );
        }
    }

    pub unsafe fn getIsolateId(this: *mut Self, dispatchable: *mut Dispatchable) {
        // Prepare input parameters.
        // Declare output parameters.
        rt::local!(out_id, String16);
        String16::ctor(out_id);
        let _out_id = rt::guard(out_id);
        let mut weak = DomainDispatcher::weakPtr(this as *mut DomainDispatcher);
        let _weak = rt::guard(&raw mut weak);
        rt::local!(response, DispatchResponse);
        V8RuntimeAgentImpl::getIsolateId(response, (*this).m_backend as *mut V8RuntimeAgentImpl, out_id);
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
                ObjectSerializer::AddField_String16(serializer, MakeSpan::<3>(rt::literal(b"id\0")), out_id);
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

    pub unsafe fn getHeapUsage(this: *mut Self, dispatchable: *mut Dispatchable) {
        // Prepare input parameters.
        // Declare output parameters.
        let mut out_usedSize = 0.0f64;
        let mut out_totalSize = 0.0f64;
        let mut out_embedderHeapUsedSize = 0.0f64;
        let mut out_backingStorageSize = 0.0f64;
        let mut weak = DomainDispatcher::weakPtr(this as *mut DomainDispatcher);
        let _weak = rt::guard(&raw mut weak);
        rt::local!(response, DispatchResponse);
        V8RuntimeAgentImpl::getHeapUsage(
            response,
            (*this).m_backend as *mut V8RuntimeAgentImpl,
            &raw mut out_usedSize,
            &raw mut out_totalSize,
            &raw mut out_embedderHeapUsedSize,
            &raw mut out_backingStorageSize,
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
                    MakeSpan::<9>(rt::literal(b"usedSize\0")),
                    &raw const out_usedSize,
                );
                ObjectSerializer::AddField_f64(
                    serializer,
                    MakeSpan::<10>(rt::literal(b"totalSize\0")),
                    &raw const out_totalSize,
                );
                ObjectSerializer::AddField_f64(
                    serializer,
                    MakeSpan::<21>(rt::literal(b"embedderHeapUsedSize\0")),
                    &raw const out_embedderHeapUsedSize,
                );
                ObjectSerializer::AddField_f64(
                    serializer,
                    MakeSpan::<19>(rt::literal(b"backingStorageSize\0")),
                    &raw const out_backingStorageSize,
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
pub struct getPropertiesParams {
    pub objectId: String16,
    pub ownProperties: __Cr_optional_15d95<bool>,
    pub accessorPropertiesOnly: __Cr_optional_15d95<bool>,
    pub generatePreview: __Cr_optional_15d95<bool>,
    pub nonIndexedPropertiesOnly: __Cr_optional_15d95<bool>,
}

impl rt::Destroy for getPropertiesParams {
    #[inline(always)]
    unsafe fn destroy(this: *mut getPropertiesParams) { getPropertiesParams::dtor(this) }
}

impl getPropertiesParams {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        String16::ctor(&raw mut (*this).objectId);
        (*this).ownProperties = __Cr_optional_15d95::<bool>::__Cr_new_0dd15();
        (*this).accessorPropertiesOnly = __Cr_optional_15d95::<bool>::__Cr_new_0dd15();
        (*this).generatePreview = __Cr_optional_15d95::<bool>::__Cr_new_0dd15();
        (*this).nonIndexedPropertiesOnly = __Cr_optional_15d95::<bool>::__Cr_new_0dd15();
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { String16::dtor(&raw mut (*this).objectId); }
}

pub static getPropertiesParams_deserializer_descriptor_fields: rt::Const<[DeserializerDescriptor_Field; 5]> =
    rt::Const::new([
        DeserializerDescriptor_Field {
            name: __Cr_span_af3c9::<i8, *const i8> {
                __data_: c"accessorPropertiesOnly".as_ptr(),
                __size_: 22,
                _of: std::marker::PhantomData,
            },
            is_optional: true,
            deserializer: Some(getPropertiesParams_deserializer_descriptor_Lambda_1115::__invoke),
        },
        DeserializerDescriptor_Field {
            name: __Cr_span_af3c9::<i8, *const i8> {
                __data_: c"generatePreview".as_ptr(),
                __size_: 15,
                _of: std::marker::PhantomData,
            },
            is_optional: true,
            deserializer: Some(getPropertiesParams_deserializer_descriptor_Lambda_1116::__invoke),
        },
        DeserializerDescriptor_Field {
            name: __Cr_span_af3c9::<i8, *const i8> {
                __data_: c"nonIndexedPropertiesOnly".as_ptr(),
                __size_: 24,
                _of: std::marker::PhantomData,
            },
            is_optional: true,
            deserializer: Some(getPropertiesParams_deserializer_descriptor_Lambda_1117::__invoke),
        },
        DeserializerDescriptor_Field {
            name: __Cr_span_af3c9::<i8, *const i8> {
                __data_: c"objectId".as_ptr(),
                __size_: 8,
                _of: std::marker::PhantomData,
            },
            is_optional: false,
            deserializer: Some(getPropertiesParams_deserializer_descriptor_Lambda_1118::__invoke),
        },
        DeserializerDescriptor_Field {
            name: __Cr_span_af3c9::<i8, *const i8> {
                __data_: c"ownProperties".as_ptr(),
                __size_: 13,
                _of: std::marker::PhantomData,
            },
            is_optional: true,
            deserializer: Some(getPropertiesParams_deserializer_descriptor_Lambda_1119::__invoke),
        },
    ]);

impl getPropertiesParams {
    pub unsafe fn deserializer_descriptor() -> *const DeserializerDescriptor {
        if getPropertiesParams_deserializer_descriptor_s_desc_guard.begin() {
            DeserializerDescriptor::ctor(
                getPropertiesParams_deserializer_descriptor_s_desc.start(),
                getPropertiesParams_deserializer_descriptor_fields.p() as *const DeserializerDescriptor_Field,
                size_of::<[DeserializerDescriptor_Field; 5]>() / size_of::<DeserializerDescriptor_Field>(),
            );
            getPropertiesParams_deserializer_descriptor_s_desc_guard.end();
        }
        getPropertiesParams_deserializer_descriptor_s_desc.p()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct getPropertiesParams_deserializer_descriptor_Lambda_1115 {
    pub _empty: u8,
}

impl getPropertiesParams_deserializer_descriptor_Lambda_1115 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        v8_crdtp_ProtocolTypeTraits_2f2eb::<__Cr_optional_15d95<bool>>::Deserialize_optional_bool_ptr(
            __state,
            &raw mut (*(__obj as *mut getPropertiesParams)).accessorPropertiesOnly,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct getPropertiesParams_deserializer_descriptor_Lambda_1116 {
    pub _empty: u8,
}

impl getPropertiesParams_deserializer_descriptor_Lambda_1116 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        v8_crdtp_ProtocolTypeTraits_2f2eb::<__Cr_optional_15d95<bool>>::Deserialize_optional_bool_ptr(
            __state,
            &raw mut (*(__obj as *mut getPropertiesParams)).generatePreview,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct getPropertiesParams_deserializer_descriptor_Lambda_1117 {
    pub _empty: u8,
}

impl getPropertiesParams_deserializer_descriptor_Lambda_1117 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        v8_crdtp_ProtocolTypeTraits_2f2eb::<__Cr_optional_15d95<bool>>::Deserialize_optional_bool_ptr(
            __state,
            &raw mut (*(__obj as *mut getPropertiesParams)).nonIndexedPropertiesOnly,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct getPropertiesParams_deserializer_descriptor_Lambda_1118 {
    pub _empty: u8,
}

impl getPropertiesParams_deserializer_descriptor_Lambda_1118 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraits_String16::Deserialize(__state, &raw mut (*(__obj as *mut getPropertiesParams)).objectId)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct getPropertiesParams_deserializer_descriptor_Lambda_1119 {
    pub _empty: u8,
}

impl getPropertiesParams_deserializer_descriptor_Lambda_1119 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        v8_crdtp_ProtocolTypeTraits_2f2eb::<__Cr_optional_15d95<bool>>::Deserialize_optional_bool_ptr(
            __state,
            &raw mut (*(__obj as *mut getPropertiesParams)).ownProperties,
        )
    }
}

pub static getPropertiesParams_deserializer_descriptor_s_desc: rt::Late<DeserializerDescriptor> = rt::Late::zeroed();

pub static getPropertiesParams_deserializer_descriptor_s_desc_guard: rt::StaticGuard = rt::StaticGuard::new();

impl DomainDispatcherImpl {
    pub unsafe fn getProperties(this: *mut Self, dispatchable: *mut Dispatchable) {
        // Prepare input parameters.
        rt::local!(deserializer, DeserializerState);
        {
            rt::temp!(t_2, unique_ptr_DeferredMessage);
            *t_2.p() = DeferredMessage::FromSpan(Dispatchable::Params(dispatchable));
            let this_1 = (*t_2.live()).op_arrow() as *const DeferredMessage;
            ((**(this_1 as *const *const DeferredMessage_vtable)).MakeDeserializer)(deserializer, this_1);
        }
        let _deserializer = rt::guard(deserializer);
        rt::local!(params, getPropertiesParams);
        getPropertiesParams::ctor(params);
        let _params = rt::guard(params);
        if !DeserializableProtocolObject::<getPropertiesParams>::Deserialize_getPropertiesParams_ptr(
            deserializer,
            params,
        ) {
            DomainDispatcher::ReportInvalidParams(this as *mut DomainDispatcher, dispatchable, deserializer);
            return;
        }
        // Declare output parameters.
        let mut out_result = unique_ptr_37ce::new_157();
        let _out_result = rt::guard(&raw mut out_result);
        let mut out_internalProperties = unique_ptr_f3a3::new_157();
        let _out_internalProperties = rt::guard(&raw mut out_internalProperties);
        let mut out_privateProperties = __Cr_unique_ptr_51e9_751e9::new_157();
        let _out_privateProperties = rt::guard(&raw mut out_privateProperties);
        let mut out_exceptionDetails = unique_ptr_ExceptionDetails::new_157();
        let _out_exceptionDetails = rt::guard(&raw mut out_exceptionDetails);
        let mut weak = DomainDispatcher::weakPtr(this as *mut DomainDispatcher);
        let _weak = rt::guard(&raw mut weak);
        rt::local!(response, DispatchResponse);
        V8RuntimeAgentImpl::getProperties(
            response,
            (*this).m_backend as *mut V8RuntimeAgentImpl,
            &raw const (*params).objectId,
            (*params).ownProperties,
            (*params).accessorPropertiesOnly,
            (*params).generatePreview,
            (*params).nonIndexedPropertiesOnly,
            &raw mut out_result,
            &raw mut out_internalProperties,
            &raw mut out_privateProperties,
            &raw mut out_exceptionDetails,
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
                ObjectSerializer::AddField_7a6f(serializer, MakeSpan::<7>(rt::literal(b"result\0")), out_result);
                ObjectSerializer::AddField_62e8(
                    serializer,
                    MakeSpan::<19>(rt::literal(b"internalProperties\0")),
                    out_internalProperties,
                );
                ObjectSerializer::AddField_3391(
                    serializer,
                    MakeSpan::<18>(rt::literal(b"privateProperties\0")),
                    out_privateProperties,
                );
                ObjectSerializer::AddField_unique_ptr_ExceptionDetails(
                    serializer,
                    MakeSpan::<17>(rt::literal(b"exceptionDetails\0")),
                    out_exceptionDetails,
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
pub struct globalLexicalScopeNamesParams {
    pub executionContextId: __Cr_optional_15d95<i32>,
}

impl globalLexicalScopeNamesParams {
    #[inline]
    pub unsafe fn new() -> Self { Self { executionContextId: __Cr_optional_15d95::<i32>::__Cr_new_fc009() } }
}

pub static globalLexicalScopeNamesParams_deserializer_descriptor_fields: rt::Const<[DeserializerDescriptor_Field; 1]> =
    rt::Const::new([DeserializerDescriptor_Field {
        name: __Cr_span_af3c9::<i8, *const i8> {
            __data_: c"executionContextId".as_ptr(),
            __size_: 18,
            _of: std::marker::PhantomData,
        },
        is_optional: true,
        deserializer: Some(globalLexicalScopeNamesParams_deserializer_descriptor_Lambda::__invoke),
    }]);

impl globalLexicalScopeNamesParams {
    pub unsafe fn deserializer_descriptor() -> *const DeserializerDescriptor {
        if globalLexicalScopeNamesParams_deserializer_descriptor_s_desc_guard.begin() {
            DeserializerDescriptor::ctor(
                globalLexicalScopeNamesParams_deserializer_descriptor_s_desc.start(),
                globalLexicalScopeNamesParams_deserializer_descriptor_fields.p() as *const DeserializerDescriptor_Field,
                size_of::<[DeserializerDescriptor_Field; 1]>() / size_of::<DeserializerDescriptor_Field>(),
            );
            globalLexicalScopeNamesParams_deserializer_descriptor_s_desc_guard.end();
        }
        globalLexicalScopeNamesParams_deserializer_descriptor_s_desc.p()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct globalLexicalScopeNamesParams_deserializer_descriptor_Lambda {
    pub _empty: u8,
}

impl globalLexicalScopeNamesParams_deserializer_descriptor_Lambda {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        v8_crdtp_ProtocolTypeTraits_2f2eb::<__Cr_optional_15d95<i32>>::Deserialize_optional_i32_ptr(
            __state,
            &raw mut (*(__obj as *mut globalLexicalScopeNamesParams)).executionContextId,
        )
    }
}

pub static globalLexicalScopeNamesParams_deserializer_descriptor_s_desc: rt::Late<DeserializerDescriptor> =
    rt::Late::zeroed();

pub static globalLexicalScopeNamesParams_deserializer_descriptor_s_desc_guard: rt::StaticGuard = rt::StaticGuard::new();

impl DomainDispatcherImpl {
    pub unsafe fn globalLexicalScopeNames(this: *mut Self, dispatchable: *mut Dispatchable) {
        // Prepare input parameters.
        rt::local!(deserializer, DeserializerState);
        {
            rt::temp!(t_2, unique_ptr_DeferredMessage);
            *t_2.p() = DeferredMessage::FromSpan(Dispatchable::Params(dispatchable));
            let this_1 = (*t_2.live()).op_arrow() as *const DeferredMessage;
            ((**(this_1 as *const *const DeferredMessage_vtable)).MakeDeserializer)(deserializer, this_1);
        }
        let _deserializer = rt::guard(deserializer);
        let mut params = globalLexicalScopeNamesParams::new();
        if !DeserializableProtocolObject::<globalLexicalScopeNamesParams>::Deserialize_globalLexicalScopeNamesParams_ptr(
            deserializer,
            &raw mut params,
        ) {
            DomainDispatcher::ReportInvalidParams(this as *mut DomainDispatcher, dispatchable, deserializer);
            return;
        }
        // Declare output parameters.
        let mut out_names = unique_ptr_vector_String16::new_157();
        let _out_names = rt::guard(&raw mut out_names);
        let mut weak = DomainDispatcher::weakPtr(this as *mut DomainDispatcher);
        let _weak = rt::guard(&raw mut weak);
        rt::local!(response, DispatchResponse);
        V8RuntimeAgentImpl::globalLexicalScopeNames(
            response,
            (*this).m_backend as *mut V8RuntimeAgentImpl,
            params.executionContextId,
            &raw mut out_names,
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
                ObjectSerializer::AddField_unique_ptr_vector_String16(
                    serializer,
                    MakeSpan::<6>(rt::literal(b"names\0")),
                    out_names,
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
pub struct queryObjectsParams {
    pub prototypeObjectId: String16,
    pub objectGroup: __Cr_optional_695cf<String16, __optional_move_base_String16_0>,
}

impl rt::Destroy for queryObjectsParams {
    #[inline(always)]
    unsafe fn destroy(this: *mut queryObjectsParams) { queryObjectsParams::dtor(this) }
}

impl queryObjectsParams {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        String16::ctor(&raw mut (*this).prototypeObjectId);
        (*this).objectGroup = __Cr_optional_695cf::<String16, __optional_move_base_String16_0>::__Cr_new_5e35f();
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __Cr_optional_695cf::<String16, __optional_move_base_String16_0>::__Cr_dtor_62a34(&raw mut (*this).objectGroup);
        String16::dtor(&raw mut (*this).prototypeObjectId);
    }
}

pub static queryObjectsParams_deserializer_descriptor_fields: rt::Const<[DeserializerDescriptor_Field; 2]> =
    rt::Const::new([
        DeserializerDescriptor_Field {
            name: __Cr_span_af3c9::<i8, *const i8> {
                __data_: c"objectGroup".as_ptr(),
                __size_: 11,
                _of: std::marker::PhantomData,
            },
            is_optional: true,
            deserializer: Some(queryObjectsParams_deserializer_descriptor_Lambda_1216::__invoke),
        },
        DeserializerDescriptor_Field {
            name: __Cr_span_af3c9::<i8, *const i8> {
                __data_: c"prototypeObjectId".as_ptr(),
                __size_: 17,
                _of: std::marker::PhantomData,
            },
            is_optional: false,
            deserializer: Some(queryObjectsParams_deserializer_descriptor_Lambda_1217::__invoke),
        },
    ]);

impl queryObjectsParams {
    pub unsafe fn deserializer_descriptor() -> *const DeserializerDescriptor {
        if queryObjectsParams_deserializer_descriptor_s_desc_guard.begin() {
            DeserializerDescriptor::ctor(
                queryObjectsParams_deserializer_descriptor_s_desc.start(),
                queryObjectsParams_deserializer_descriptor_fields.p() as *const DeserializerDescriptor_Field,
                size_of::<[DeserializerDescriptor_Field; 2]>() / size_of::<DeserializerDescriptor_Field>(),
            );
            queryObjectsParams_deserializer_descriptor_s_desc_guard.end();
        }
        queryObjectsParams_deserializer_descriptor_s_desc.p()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct queryObjectsParams_deserializer_descriptor_Lambda_1216 {
    pub _empty: u8,
}

impl queryObjectsParams_deserializer_descriptor_Lambda_1216 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraits_optional_String16::Deserialize_optional_String16_ptr(
            __state,
            &raw mut (*(__obj as *mut queryObjectsParams)).objectGroup,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct queryObjectsParams_deserializer_descriptor_Lambda_1217 {
    pub _empty: u8,
}

impl queryObjectsParams_deserializer_descriptor_Lambda_1217 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraits_String16::Deserialize(
            __state,
            &raw mut (*(__obj as *mut queryObjectsParams)).prototypeObjectId,
        )
    }
}

pub static queryObjectsParams_deserializer_descriptor_s_desc: rt::Late<DeserializerDescriptor> = rt::Late::zeroed();

pub static queryObjectsParams_deserializer_descriptor_s_desc_guard: rt::StaticGuard = rt::StaticGuard::new();

impl DomainDispatcherImpl {
    pub unsafe fn queryObjects(this: *mut Self, dispatchable: *mut Dispatchable) {
        // Prepare input parameters.
        rt::local!(deserializer, DeserializerState);
        {
            rt::temp!(t_2, unique_ptr_DeferredMessage);
            *t_2.p() = DeferredMessage::FromSpan(Dispatchable::Params(dispatchable));
            let this_1 = (*t_2.live()).op_arrow() as *const DeferredMessage;
            ((**(this_1 as *const *const DeferredMessage_vtable)).MakeDeserializer)(deserializer, this_1);
        }
        let _deserializer = rt::guard(deserializer);
        rt::local!(params, queryObjectsParams);
        queryObjectsParams::ctor(params);
        let _params = rt::guard(params);
        if !DeserializableProtocolObject::<queryObjectsParams>::Deserialize_queryObjectsParams_ptr(deserializer, params)
        {
            DomainDispatcher::ReportInvalidParams(this as *mut DomainDispatcher, dispatchable, deserializer);
            return;
        }
        // Declare output parameters.
        let mut out_objects = __Cr_unique_ptr_RemoteObject_46b3c::new_157();
        let _out_objects = rt::guard(&raw mut out_objects);
        let mut weak = DomainDispatcher::weakPtr(this as *mut DomainDispatcher);
        let _weak = rt::guard(&raw mut weak);
        rt::local!(response, DispatchResponse);
        {
            rt::temp!(t_3, __Cr_optional_695cf<String16, __optional_move_base_String16_0>);
            V8RuntimeAgentImpl::queryObjects(
                response,
                (*this).m_backend as *mut V8RuntimeAgentImpl,
                &raw const (*params).prototypeObjectId,
                {
                    __Cr_optional_695cf::<String16, __optional_move_base_String16_0>::ctor_optional_String16_ref(
                        t_3.p(),
                        &raw mut (*params).objectGroup,
                    );
                    t_3.live()
                },
                &raw mut out_objects,
            );
        }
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
                ObjectSerializer::AddField_unique_ptr_RemoteObject(
                    serializer,
                    MakeSpan::<8>(rt::literal(b"objects\0")),
                    out_objects,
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
pub struct releaseObjectParams {
    pub objectId: String16,
}

impl rt::Destroy for releaseObjectParams {
    #[inline(always)]
    unsafe fn destroy(this: *mut releaseObjectParams) { releaseObjectParams::dtor(this) }
}

impl releaseObjectParams {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) { String16::ctor(&raw mut (*this).objectId); }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { String16::dtor(&raw mut (*this).objectId); }
}

pub static releaseObjectParams_deserializer_descriptor_fields: rt::Const<[DeserializerDescriptor_Field; 1]> =
    rt::Const::new([DeserializerDescriptor_Field {
        name: __Cr_span_af3c9::<i8, *const i8> {
            __data_: c"objectId".as_ptr(),
            __size_: 8,
            _of: std::marker::PhantomData,
        },
        is_optional: false,
        deserializer: Some(releaseObjectParams_deserializer_descriptor_Lambda::__invoke),
    }]);

impl releaseObjectParams {
    pub unsafe fn deserializer_descriptor() -> *const DeserializerDescriptor {
        if releaseObjectParams_deserializer_descriptor_s_desc_guard.begin() {
            DeserializerDescriptor::ctor(
                releaseObjectParams_deserializer_descriptor_s_desc.start(),
                releaseObjectParams_deserializer_descriptor_fields.p() as *const DeserializerDescriptor_Field,
                size_of::<[DeserializerDescriptor_Field; 1]>() / size_of::<DeserializerDescriptor_Field>(),
            );
            releaseObjectParams_deserializer_descriptor_s_desc_guard.end();
        }
        releaseObjectParams_deserializer_descriptor_s_desc.p()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct releaseObjectParams_deserializer_descriptor_Lambda {
    pub _empty: u8,
}

impl releaseObjectParams_deserializer_descriptor_Lambda {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraits_String16::Deserialize(__state, &raw mut (*(__obj as *mut releaseObjectParams)).objectId)
    }
}

pub static releaseObjectParams_deserializer_descriptor_s_desc: rt::Late<DeserializerDescriptor> = rt::Late::zeroed();

pub static releaseObjectParams_deserializer_descriptor_s_desc_guard: rt::StaticGuard = rt::StaticGuard::new();

impl DomainDispatcherImpl {
    pub unsafe fn releaseObject(this: *mut Self, dispatchable: *mut Dispatchable) {
        // Prepare input parameters.
        rt::local!(deserializer, DeserializerState);
        {
            rt::temp!(t_2, unique_ptr_DeferredMessage);
            *t_2.p() = DeferredMessage::FromSpan(Dispatchable::Params(dispatchable));
            let this_1 = (*t_2.live()).op_arrow() as *const DeferredMessage;
            ((**(this_1 as *const *const DeferredMessage_vtable)).MakeDeserializer)(deserializer, this_1);
        }
        let _deserializer = rt::guard(deserializer);
        rt::local!(params, releaseObjectParams);
        releaseObjectParams::ctor(params);
        let _params = rt::guard(params);
        if !DeserializableProtocolObject::<releaseObjectParams>::Deserialize_releaseObjectParams_ptr(
            deserializer,
            params,
        ) {
            DomainDispatcher::ReportInvalidParams(this as *mut DomainDispatcher, dispatchable, deserializer);
            return;
        }
        let mut weak = DomainDispatcher::weakPtr(this as *mut DomainDispatcher);
        let _weak = rt::guard(&raw mut weak);
        rt::local!(response, DispatchResponse);
        V8RuntimeAgentImpl::releaseObject(
            response,
            (*this).m_backend as *mut V8RuntimeAgentImpl,
            &raw const (*params).objectId,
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
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct releaseObjectGroupParams {
    pub objectGroup: String16,
}

impl rt::Destroy for releaseObjectGroupParams {
    #[inline(always)]
    unsafe fn destroy(this: *mut releaseObjectGroupParams) { releaseObjectGroupParams::dtor(this) }
}

impl releaseObjectGroupParams {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) { String16::ctor(&raw mut (*this).objectGroup); }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { String16::dtor(&raw mut (*this).objectGroup); }
}

pub static releaseObjectGroupParams_deserializer_descriptor_fields: rt::Const<[DeserializerDescriptor_Field; 1]> =
    rt::Const::new([DeserializerDescriptor_Field {
        name: __Cr_span_af3c9::<i8, *const i8> {
            __data_: c"objectGroup".as_ptr(),
            __size_: 11,
            _of: std::marker::PhantomData,
        },
        is_optional: false,
        deserializer: Some(releaseObjectGroupParams_deserializer_descriptor_Lambda::__invoke),
    }]);

impl releaseObjectGroupParams {
    pub unsafe fn deserializer_descriptor() -> *const DeserializerDescriptor {
        if releaseObjectGroupParams_deserializer_descriptor_s_desc_guard.begin() {
            DeserializerDescriptor::ctor(
                releaseObjectGroupParams_deserializer_descriptor_s_desc.start(),
                releaseObjectGroupParams_deserializer_descriptor_fields.p() as *const DeserializerDescriptor_Field,
                size_of::<[DeserializerDescriptor_Field; 1]>() / size_of::<DeserializerDescriptor_Field>(),
            );
            releaseObjectGroupParams_deserializer_descriptor_s_desc_guard.end();
        }
        releaseObjectGroupParams_deserializer_descriptor_s_desc.p()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct releaseObjectGroupParams_deserializer_descriptor_Lambda {
    pub _empty: u8,
}

impl releaseObjectGroupParams_deserializer_descriptor_Lambda {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraits_String16::Deserialize(
            __state,
            &raw mut (*(__obj as *mut releaseObjectGroupParams)).objectGroup,
        )
    }
}

pub static releaseObjectGroupParams_deserializer_descriptor_s_desc: rt::Late<DeserializerDescriptor> =
    rt::Late::zeroed();

pub static releaseObjectGroupParams_deserializer_descriptor_s_desc_guard: rt::StaticGuard = rt::StaticGuard::new();

impl DomainDispatcherImpl {
    pub unsafe fn releaseObjectGroup(this: *mut Self, dispatchable: *mut Dispatchable) {
        // Prepare input parameters.
        rt::local!(deserializer, DeserializerState);
        {
            rt::temp!(t_2, unique_ptr_DeferredMessage);
            *t_2.p() = DeferredMessage::FromSpan(Dispatchable::Params(dispatchable));
            let this_1 = (*t_2.live()).op_arrow() as *const DeferredMessage;
            ((**(this_1 as *const *const DeferredMessage_vtable)).MakeDeserializer)(deserializer, this_1);
        }
        let _deserializer = rt::guard(deserializer);
        rt::local!(params, releaseObjectGroupParams);
        releaseObjectGroupParams::ctor(params);
        let _params = rt::guard(params);
        if !DeserializableProtocolObject::<releaseObjectGroupParams>::Deserialize_releaseObjectGroupParams_ptr(
            deserializer,
            params,
        ) {
            DomainDispatcher::ReportInvalidParams(this as *mut DomainDispatcher, dispatchable, deserializer);
            return;
        }
        let mut weak = DomainDispatcher::weakPtr(this as *mut DomainDispatcher);
        let _weak = rt::guard(&raw mut weak);
        rt::local!(response, DispatchResponse);
        V8RuntimeAgentImpl::releaseObjectGroup(
            response,
            (*this).m_backend as *mut V8RuntimeAgentImpl,
            &raw const (*params).objectGroup,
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

    pub unsafe fn runIfWaitingForDebugger(this: *mut Self, dispatchable: *mut Dispatchable) {
        // Prepare input parameters.

        let mut weak = DomainDispatcher::weakPtr(this as *mut DomainDispatcher);
        let _weak = rt::guard(&raw mut weak);
        rt::local!(response, DispatchResponse);
        V8RuntimeAgentImpl::runIfWaitingForDebugger(response, (*this).m_backend as *mut V8RuntimeAgentImpl);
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
pub struct RunScriptCallbackImpl {
    pub base_RunScriptCallback: Backend_RunScriptCallback,
    pub base_Callback: DomainDispatcher_Callback,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunScriptCallbackImpl_vtable {
    pub sendSuccess: unsafe fn(*mut RunScriptCallbackImpl, usize, usize),
    pub sendFailure: unsafe fn(*mut RunScriptCallbackImpl, *const DispatchResponse),
    pub fallThrough: unsafe fn(*mut RunScriptCallbackImpl),
    pub destroy: unsafe fn(*mut RunScriptCallbackImpl),
    pub delete: unsafe fn(*mut RunScriptCallbackImpl),
}

pub static RunScriptCallbackImpl_VTABLE: rt::Const<(
    rt::VTable<RunScriptCallbackImpl_vtable>,
    rt::VTable<DomainDispatcher_Callback_vtable>,
)> =
    rt::Const::new((
        rt::VTable {
            offset_to_top: 0,
            type_info: std::ptr::null(),
            slots: RunScriptCallbackImpl_vtable {
                sendSuccess: |p0, p1, p2| unsafe {
                    RunScriptCallbackImpl::sendSuccess(p0, rt::same_bytes(p1), rt::same_bytes(p2))
                },
                sendFailure: RunScriptCallbackImpl::sendFailure,
                fallThrough: RunScriptCallbackImpl::fallThrough,
                destroy: RunScriptCallbackImpl::dtor,
                delete: |p0| unsafe {
                    RunScriptCallbackImpl::dtor(p0);
                    rt::operator_delete(p0 as *mut rt::c_void);
                },
            },
        },
        rt::VTable {
            offset_to_top: -(offset_of!(RunScriptCallbackImpl, base_Callback) as isize),
            type_info: std::ptr::null(),
            slots: DomainDispatcher_Callback_vtable {
                destroy: |p0| unsafe {
                    RunScriptCallbackImpl::dtor((p0 as *mut u8).sub(offset_of!(RunScriptCallbackImpl, base_Callback))
                        as *mut RunScriptCallbackImpl)
                },
                delete: |p0| unsafe {
                    RunScriptCallbackImpl::dtor((p0 as *mut u8).sub(offset_of!(RunScriptCallbackImpl, base_Callback))
                        as *mut RunScriptCallbackImpl);
                    rt::operator_delete(
                        (p0 as *mut u8).sub(offset_of!(RunScriptCallbackImpl, base_Callback)) as *mut rt::c_void
                    );
                },
            },
        },
    ));

impl RunScriptCallbackImpl {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        DomainDispatcher_Callback::dtor(&raw mut (*this).base_Callback);
        Backend_RunScriptCallback::dtor(this as *mut Backend_RunScriptCallback);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, mut backendImpl: unique_ptr_WeakPtr, dispatchable: *mut Dispatchable) {
        let _backendImpl = rt::guard(&raw mut backendImpl);
        *(this as *mut Backend_RunScriptCallback) = Backend_RunScriptCallback::new();
        DomainDispatcher_Callback::ctor(
            &raw mut (*this).base_Callback,
            unique_ptr_WeakPtr::new(&raw mut backendImpl),
            dispatchable,
        );
        (*this).base_RunScriptCallback.vptr = &raw const RunScriptCallbackImpl_VTABLE.0.0.slots as *const rt::Table;
        (*this).base_Callback.vptr = &raw const RunScriptCallbackImpl_VTABLE.0.1.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn sendSuccess(
        this: *mut Self,
        mut result: __Cr_unique_ptr_RemoteObject_46b3c,
        mut exceptionDetails: unique_ptr_ExceptionDetails,
    ) {
        let _result = rt::guard(&raw mut result);
        let _exceptionDetails = rt::guard(&raw mut exceptionDetails);
        rt::local!(serializer, ObjectSerializer);
        ObjectSerializer::ctor(serializer);
        let _serializer = rt::guard(serializer);
        ObjectSerializer::AddField_unique_ptr_RemoteObject(serializer, MakeSpan::<7>(rt::literal(b"result\0")), result);
        ObjectSerializer::AddField_unique_ptr_ExceptionDetails(
            serializer,
            MakeSpan::<17>(rt::literal(b"exceptionDetails\0")),
            exceptionDetails,
        );
        {
            rt::temp!(t_1, DispatchResponse);
            DomainDispatcher_Callback::sendIfActive(
                &raw mut (*this).base_Callback,
                ObjectSerializer::Finish(serializer),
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
            unique_ptr_Serializable::new_mutrtcvoid(std::ptr::null_mut::<rt::c_void>()),
            response,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct runScriptParams {
    pub scriptId: String16,
    pub executionContextId: __Cr_optional_15d95<i32>,
    pub objectGroup: __Cr_optional_695cf<String16, __optional_move_base_String16_0>,
    pub silent: __Cr_optional_15d95<bool>,
    pub includeCommandLineAPI: __Cr_optional_15d95<bool>,
    pub returnByValue: __Cr_optional_15d95<bool>,
    pub generatePreview: __Cr_optional_15d95<bool>,
    pub awaitPromise: __Cr_optional_15d95<bool>,
}

impl rt::Destroy for runScriptParams {
    #[inline(always)]
    unsafe fn destroy(this: *mut runScriptParams) { runScriptParams::dtor(this) }
}

impl runScriptParams {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        String16::ctor(&raw mut (*this).scriptId);
        (*this).executionContextId = __Cr_optional_15d95::<i32>::__Cr_new_fc009();
        (*this).objectGroup = __Cr_optional_695cf::<String16, __optional_move_base_String16_0>::__Cr_new_5e35f();
        (*this).silent = __Cr_optional_15d95::<bool>::__Cr_new_0dd15();
        (*this).includeCommandLineAPI = __Cr_optional_15d95::<bool>::__Cr_new_0dd15();
        (*this).returnByValue = __Cr_optional_15d95::<bool>::__Cr_new_0dd15();
        (*this).generatePreview = __Cr_optional_15d95::<bool>::__Cr_new_0dd15();
        (*this).awaitPromise = __Cr_optional_15d95::<bool>::__Cr_new_0dd15();
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __Cr_optional_695cf::<String16, __optional_move_base_String16_0>::__Cr_dtor_62a34(&raw mut (*this).objectGroup);
        String16::dtor(&raw mut (*this).scriptId);
    }
}

pub static runScriptParams_deserializer_descriptor_fields: rt::Const<[DeserializerDescriptor_Field; 8]> =
    rt::Const::new([
        DeserializerDescriptor_Field {
            name: __Cr_span_af3c9::<i8, *const i8> {
                __data_: c"awaitPromise".as_ptr(),
                __size_: 12,
                _of: std::marker::PhantomData,
            },
            is_optional: true,
            deserializer: Some(runScriptParams_deserializer_descriptor_Lambda_1382::__invoke),
        },
        DeserializerDescriptor_Field {
            name: __Cr_span_af3c9::<i8, *const i8> {
                __data_: c"executionContextId".as_ptr(),
                __size_: 18,
                _of: std::marker::PhantomData,
            },
            is_optional: true,
            deserializer: Some(runScriptParams_deserializer_descriptor_Lambda_1383::__invoke),
        },
        DeserializerDescriptor_Field {
            name: __Cr_span_af3c9::<i8, *const i8> {
                __data_: c"generatePreview".as_ptr(),
                __size_: 15,
                _of: std::marker::PhantomData,
            },
            is_optional: true,
            deserializer: Some(runScriptParams_deserializer_descriptor_Lambda_1384::__invoke),
        },
        DeserializerDescriptor_Field {
            name: __Cr_span_af3c9::<i8, *const i8> {
                __data_: c"includeCommandLineAPI".as_ptr(),
                __size_: 21,
                _of: std::marker::PhantomData,
            },
            is_optional: true,
            deserializer: Some(runScriptParams_deserializer_descriptor_Lambda_1385::__invoke),
        },
        DeserializerDescriptor_Field {
            name: __Cr_span_af3c9::<i8, *const i8> {
                __data_: c"objectGroup".as_ptr(),
                __size_: 11,
                _of: std::marker::PhantomData,
            },
            is_optional: true,
            deserializer: Some(runScriptParams_deserializer_descriptor_Lambda_1386::__invoke),
        },
        DeserializerDescriptor_Field {
            name: __Cr_span_af3c9::<i8, *const i8> {
                __data_: c"returnByValue".as_ptr(),
                __size_: 13,
                _of: std::marker::PhantomData,
            },
            is_optional: true,
            deserializer: Some(runScriptParams_deserializer_descriptor_Lambda_1387::__invoke),
        },
        DeserializerDescriptor_Field {
            name: __Cr_span_af3c9::<i8, *const i8> {
                __data_: c"scriptId".as_ptr(),
                __size_: 8,
                _of: std::marker::PhantomData,
            },
            is_optional: false,
            deserializer: Some(runScriptParams_deserializer_descriptor_Lambda_1388::__invoke),
        },
        DeserializerDescriptor_Field {
            name: __Cr_span_af3c9::<i8, *const i8> {
                __data_: c"silent".as_ptr(),
                __size_: 6,
                _of: std::marker::PhantomData,
            },
            is_optional: true,
            deserializer: Some(runScriptParams_deserializer_descriptor_Lambda_1389::__invoke),
        },
    ]);

impl runScriptParams {
    pub unsafe fn deserializer_descriptor() -> *const DeserializerDescriptor {
        if runScriptParams_deserializer_descriptor_s_desc_guard.begin() {
            DeserializerDescriptor::ctor(
                runScriptParams_deserializer_descriptor_s_desc.start(),
                runScriptParams_deserializer_descriptor_fields.p() as *const DeserializerDescriptor_Field,
                size_of::<[DeserializerDescriptor_Field; 8]>() / size_of::<DeserializerDescriptor_Field>(),
            );
            runScriptParams_deserializer_descriptor_s_desc_guard.end();
        }
        runScriptParams_deserializer_descriptor_s_desc.p()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct runScriptParams_deserializer_descriptor_Lambda_1382 {
    pub _empty: u8,
}

impl runScriptParams_deserializer_descriptor_Lambda_1382 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        v8_crdtp_ProtocolTypeTraits_2f2eb::<__Cr_optional_15d95<bool>>::Deserialize_optional_bool_ptr(
            __state,
            &raw mut (*(__obj as *mut runScriptParams)).awaitPromise,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct runScriptParams_deserializer_descriptor_Lambda_1383 {
    pub _empty: u8,
}

impl runScriptParams_deserializer_descriptor_Lambda_1383 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        v8_crdtp_ProtocolTypeTraits_2f2eb::<__Cr_optional_15d95<i32>>::Deserialize_optional_i32_ptr(
            __state,
            &raw mut (*(__obj as *mut runScriptParams)).executionContextId,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct runScriptParams_deserializer_descriptor_Lambda_1384 {
    pub _empty: u8,
}

impl runScriptParams_deserializer_descriptor_Lambda_1384 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        v8_crdtp_ProtocolTypeTraits_2f2eb::<__Cr_optional_15d95<bool>>::Deserialize_optional_bool_ptr(
            __state,
            &raw mut (*(__obj as *mut runScriptParams)).generatePreview,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct runScriptParams_deserializer_descriptor_Lambda_1385 {
    pub _empty: u8,
}

impl runScriptParams_deserializer_descriptor_Lambda_1385 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        v8_crdtp_ProtocolTypeTraits_2f2eb::<__Cr_optional_15d95<bool>>::Deserialize_optional_bool_ptr(
            __state,
            &raw mut (*(__obj as *mut runScriptParams)).includeCommandLineAPI,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct runScriptParams_deserializer_descriptor_Lambda_1386 {
    pub _empty: u8,
}

impl runScriptParams_deserializer_descriptor_Lambda_1386 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraits_optional_String16::Deserialize_optional_String16_ptr(
            __state,
            &raw mut (*(__obj as *mut runScriptParams)).objectGroup,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct runScriptParams_deserializer_descriptor_Lambda_1387 {
    pub _empty: u8,
}

impl runScriptParams_deserializer_descriptor_Lambda_1387 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        v8_crdtp_ProtocolTypeTraits_2f2eb::<__Cr_optional_15d95<bool>>::Deserialize_optional_bool_ptr(
            __state,
            &raw mut (*(__obj as *mut runScriptParams)).returnByValue,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct runScriptParams_deserializer_descriptor_Lambda_1388 {
    pub _empty: u8,
}

impl runScriptParams_deserializer_descriptor_Lambda_1388 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraits_String16::Deserialize(__state, &raw mut (*(__obj as *mut runScriptParams)).scriptId)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct runScriptParams_deserializer_descriptor_Lambda_1389 {
    pub _empty: u8,
}

impl runScriptParams_deserializer_descriptor_Lambda_1389 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        v8_crdtp_ProtocolTypeTraits_2f2eb::<__Cr_optional_15d95<bool>>::Deserialize_optional_bool_ptr(
            __state,
            &raw mut (*(__obj as *mut runScriptParams)).silent,
        )
    }
}

pub static runScriptParams_deserializer_descriptor_s_desc: rt::Late<DeserializerDescriptor> = rt::Late::zeroed();

pub static runScriptParams_deserializer_descriptor_s_desc_guard: rt::StaticGuard = rt::StaticGuard::new();

impl DomainDispatcherImpl {
    pub unsafe fn runScript(this: *mut Self, dispatchable: *mut Dispatchable) {
        // Prepare input parameters.
        rt::local!(deserializer, DeserializerState);
        {
            rt::temp!(t_2, unique_ptr_DeferredMessage);
            *t_2.p() = DeferredMessage::FromSpan(Dispatchable::Params(dispatchable));
            let this_1 = (*t_2.live()).op_arrow() as *const DeferredMessage;
            ((**(this_1 as *const *const DeferredMessage_vtable)).MakeDeserializer)(deserializer, this_1);
        }
        let _deserializer = rt::guard(deserializer);
        rt::local!(params, runScriptParams);
        runScriptParams::ctor(params);
        let _params = rt::guard(params);
        if !DeserializableProtocolObject::<runScriptParams>::Deserialize_runScriptParams_ptr(deserializer, params) {
            DomainDispatcher::ReportInvalidParams(this as *mut DomainDispatcher, dispatchable, deserializer);
            return;
        }
        {
            rt::temp!(t_3, __Cr_optional_695cf<String16, __optional_move_base_String16_0>);
            rt::temp!(t_4, unique_ptr_WeakPtr);
            rt::temp!(t_5, unique_ptr_RunScriptCallbackImpl);
            V8RuntimeAgentImpl::runScript(
                (*this).m_backend as *mut V8RuntimeAgentImpl,
                &raw const (*params).scriptId,
                (*params).executionContextId,
                {
                    __Cr_optional_695cf::<String16, __optional_move_base_String16_0>::ctor_optional_String16_ref(
                        t_3.p(),
                        &raw mut (*params).objectGroup,
                    );
                    t_3.live()
                },
                (*params).silent,
                (*params).includeCommandLineAPI,
                (*params).returnByValue,
                (*params).generatePreview,
                (*params).awaitPromise,
                unique_ptr_RunScriptCallback::__Cr_new_T_192_5224d::<RunScriptCallbackImpl>({
                    *t_4.p() = DomainDispatcher::weakPtr(this as *mut DomainDispatcher);
                    *t_5.p() = make_unique_e9f3(t_4.live(), dispatchable);
                    t_5.live()
                }),
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct setCustomObjectFormatterEnabledParams {
    pub enabled: bool,
}

pub static setCustomObjectFormatterEnabledParams_deserializer_descriptor_fields: rt::Const<
    [DeserializerDescriptor_Field; 1],
> = rt::Const::new([DeserializerDescriptor_Field {
    name: __Cr_span_af3c9::<i8, *const i8> { __data_: c"enabled".as_ptr(), __size_: 7, _of: std::marker::PhantomData },
    is_optional: false,
    deserializer: Some(setCustomObjectFormatterEnabledParams_deserializer_descriptor_Lambda::__invoke),
}]);

impl setCustomObjectFormatterEnabledParams {
    pub unsafe fn deserializer_descriptor() -> *const DeserializerDescriptor {
        if setCustomObjectFormatterEnabledParams_deserializer_descriptor_s_desc_guard.begin() {
            DeserializerDescriptor::ctor(
                setCustomObjectFormatterEnabledParams_deserializer_descriptor_s_desc.start(),
                setCustomObjectFormatterEnabledParams_deserializer_descriptor_fields.p()
                    as *const DeserializerDescriptor_Field,
                size_of::<[DeserializerDescriptor_Field; 1]>() / size_of::<DeserializerDescriptor_Field>(),
            );
            setCustomObjectFormatterEnabledParams_deserializer_descriptor_s_desc_guard.end();
        }
        setCustomObjectFormatterEnabledParams_deserializer_descriptor_s_desc.p()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct setCustomObjectFormatterEnabledParams_deserializer_descriptor_Lambda {
    pub _empty: u8,
}

impl setCustomObjectFormatterEnabledParams_deserializer_descriptor_Lambda {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraits_bool::Deserialize(
            __state,
            &raw mut (*(__obj as *mut setCustomObjectFormatterEnabledParams)).enabled,
        )
    }
}

pub static setCustomObjectFormatterEnabledParams_deserializer_descriptor_s_desc: rt::Late<DeserializerDescriptor> =
    rt::Late::zeroed();

pub static setCustomObjectFormatterEnabledParams_deserializer_descriptor_s_desc_guard: rt::StaticGuard =
    rt::StaticGuard::new();

impl DomainDispatcherImpl {
    pub unsafe fn setCustomObjectFormatterEnabled(this: *mut Self, dispatchable: *mut Dispatchable) {
        // Prepare input parameters.
        rt::local!(deserializer, DeserializerState);
        {
            rt::temp!(t_2, unique_ptr_DeferredMessage);
            *t_2.p() = DeferredMessage::FromSpan(Dispatchable::Params(dispatchable));
            let this_1 = (*t_2.live()).op_arrow() as *const DeferredMessage;
            ((**(this_1 as *const *const DeferredMessage_vtable)).MakeDeserializer)(deserializer, this_1);
        }
        let _deserializer = rt::guard(deserializer);
        let mut params = rt::room!(setCustomObjectFormatterEnabledParams);
        if !DeserializableProtocolObject::<setCustomObjectFormatterEnabledParams>::Deserialize_setCustomObjectFormatterEnabledParams_ptr(deserializer, &raw mut params) {
            DomainDispatcher::ReportInvalidParams(this as *mut DomainDispatcher, dispatchable, deserializer);
            return;
        }
        let mut weak = DomainDispatcher::weakPtr(this as *mut DomainDispatcher);
        let _weak = rt::guard(&raw mut weak);
        rt::local!(response, DispatchResponse);
        V8RuntimeAgentImpl::setCustomObjectFormatterEnabled(
            response,
            (*this).m_backend as *mut V8RuntimeAgentImpl,
            params.enabled,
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
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct setMaxCallStackSizeToCaptureParams {
    pub size: i32,
}

pub static setMaxCallStackSizeToCaptureParams_deserializer_descriptor_fields: rt::Const<
    [DeserializerDescriptor_Field; 1],
> = rt::Const::new([DeserializerDescriptor_Field {
    name: __Cr_span_af3c9::<i8, *const i8> { __data_: c"size".as_ptr(), __size_: 4, _of: std::marker::PhantomData },
    is_optional: false,
    deserializer: Some(setMaxCallStackSizeToCaptureParams_deserializer_descriptor_Lambda::__invoke),
}]);

impl setMaxCallStackSizeToCaptureParams {
    pub unsafe fn deserializer_descriptor() -> *const DeserializerDescriptor {
        if setMaxCallStackSizeToCaptureParams_deserializer_descriptor_s_desc_guard.begin() {
            DeserializerDescriptor::ctor(
                setMaxCallStackSizeToCaptureParams_deserializer_descriptor_s_desc.start(),
                setMaxCallStackSizeToCaptureParams_deserializer_descriptor_fields.p()
                    as *const DeserializerDescriptor_Field,
                size_of::<[DeserializerDescriptor_Field; 1]>() / size_of::<DeserializerDescriptor_Field>(),
            );
            setMaxCallStackSizeToCaptureParams_deserializer_descriptor_s_desc_guard.end();
        }
        setMaxCallStackSizeToCaptureParams_deserializer_descriptor_s_desc.p()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct setMaxCallStackSizeToCaptureParams_deserializer_descriptor_Lambda {
    pub _empty: u8,
}

impl setMaxCallStackSizeToCaptureParams_deserializer_descriptor_Lambda {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraits_i32::Deserialize(
            __state,
            &raw mut (*(__obj as *mut setMaxCallStackSizeToCaptureParams)).size,
        )
    }
}

pub static setMaxCallStackSizeToCaptureParams_deserializer_descriptor_s_desc: rt::Late<DeserializerDescriptor> =
    rt::Late::zeroed();

pub static setMaxCallStackSizeToCaptureParams_deserializer_descriptor_s_desc_guard: rt::StaticGuard =
    rt::StaticGuard::new();

impl DomainDispatcherImpl {
    pub unsafe fn setMaxCallStackSizeToCapture(this: *mut Self, dispatchable: *mut Dispatchable) {
        // Prepare input parameters.
        rt::local!(deserializer, DeserializerState);
        {
            rt::temp!(t_2, unique_ptr_DeferredMessage);
            *t_2.p() = DeferredMessage::FromSpan(Dispatchable::Params(dispatchable));
            let this_1 = (*t_2.live()).op_arrow() as *const DeferredMessage;
            ((**(this_1 as *const *const DeferredMessage_vtable)).MakeDeserializer)(deserializer, this_1);
        }
        let _deserializer = rt::guard(deserializer);
        let mut params = rt::room!(setMaxCallStackSizeToCaptureParams);
        if !DeserializableProtocolObject::<setMaxCallStackSizeToCaptureParams>::Deserialize_setMaxCallStackSizeToCaptureParams_ptr(deserializer, &raw mut params) {
            DomainDispatcher::ReportInvalidParams(this as *mut DomainDispatcher, dispatchable, deserializer);
            return;
        }
        let mut weak = DomainDispatcher::weakPtr(this as *mut DomainDispatcher);
        let _weak = rt::guard(&raw mut weak);
        rt::local!(response, DispatchResponse);
        V8RuntimeAgentImpl::setMaxCallStackSizeToCapture(
            response,
            (*this).m_backend as *mut V8RuntimeAgentImpl,
            params.size,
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
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TerminateExecutionCallbackImpl {
    pub base_TerminateExecutionCallback: Backend_TerminateExecutionCallback,
    pub base_Callback: DomainDispatcher_Callback,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TerminateExecutionCallbackImpl_vtable {
    pub sendSuccess: unsafe fn(*mut TerminateExecutionCallbackImpl),
    pub sendFailure: unsafe fn(*mut TerminateExecutionCallbackImpl, *const DispatchResponse),
    pub fallThrough: unsafe fn(*mut TerminateExecutionCallbackImpl),
    pub destroy: unsafe fn(*mut TerminateExecutionCallbackImpl),
    pub delete: unsafe fn(*mut TerminateExecutionCallbackImpl),
}

pub static TerminateExecutionCallbackImpl_VTABLE: rt::Const<(
    rt::VTable<TerminateExecutionCallbackImpl_vtable>,
    rt::VTable<DomainDispatcher_Callback_vtable>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TerminateExecutionCallbackImpl_vtable {
            sendSuccess: TerminateExecutionCallbackImpl::sendSuccess,
            sendFailure: TerminateExecutionCallbackImpl::sendFailure,
            fallThrough: TerminateExecutionCallbackImpl::fallThrough,
            destroy: TerminateExecutionCallbackImpl::dtor,
            delete: |p0| unsafe {
                TerminateExecutionCallbackImpl::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(TerminateExecutionCallbackImpl, base_Callback) as isize),
        type_info: std::ptr::null(),
        slots: DomainDispatcher_Callback_vtable {
            destroy: |p0| unsafe {
                TerminateExecutionCallbackImpl::dtor(
                    (p0 as *mut u8).sub(offset_of!(TerminateExecutionCallbackImpl, base_Callback))
                        as *mut TerminateExecutionCallbackImpl,
                )
            },
            delete: |p0| unsafe {
                TerminateExecutionCallbackImpl::dtor(
                    (p0 as *mut u8).sub(offset_of!(TerminateExecutionCallbackImpl, base_Callback))
                        as *mut TerminateExecutionCallbackImpl,
                );
                rt::operator_delete(
                    (p0 as *mut u8).sub(offset_of!(TerminateExecutionCallbackImpl, base_Callback)) as *mut rt::c_void
                );
            },
        },
    },
));

impl TerminateExecutionCallbackImpl {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        DomainDispatcher_Callback::dtor(&raw mut (*this).base_Callback);
        Backend_TerminateExecutionCallback::dtor(this as *mut Backend_TerminateExecutionCallback);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, mut backendImpl: unique_ptr_WeakPtr, dispatchable: *mut Dispatchable) {
        let _backendImpl = rt::guard(&raw mut backendImpl);
        *(this as *mut Backend_TerminateExecutionCallback) = Backend_TerminateExecutionCallback::new();
        DomainDispatcher_Callback::ctor(
            &raw mut (*this).base_Callback,
            unique_ptr_WeakPtr::new(&raw mut backendImpl),
            dispatchable,
        );
        (*this).base_TerminateExecutionCallback.vptr =
            &raw const TerminateExecutionCallbackImpl_VTABLE.0.0.slots as *const rt::Table;
        (*this).base_Callback.vptr = &raw const TerminateExecutionCallbackImpl_VTABLE.0.1.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn sendSuccess(this: *mut Self) {
        rt::local!(serializer, ObjectSerializer);
        ObjectSerializer::ctor(serializer);
        let _serializer = rt::guard(serializer);
        {
            rt::temp!(t_1, DispatchResponse);
            DomainDispatcher_Callback::sendIfActive(
                &raw mut (*this).base_Callback,
                ObjectSerializer::Finish(serializer),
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
            unique_ptr_Serializable::new_mutrtcvoid(std::ptr::null_mut::<rt::c_void>()),
            response,
        );
    }
}

impl DomainDispatcherImpl {
    pub unsafe fn terminateExecution(this: *mut Self, dispatchable: *mut Dispatchable) {
        // Prepare input parameters.

        V8RuntimeAgentImpl::terminateExecution(
            (*this).m_backend as *mut V8RuntimeAgentImpl,
            unique_ptr_TerminateExecutionCallback::__Cr_new_T_192_5224d::<TerminateExecutionCallbackImpl>(
                &mut rt::scoped(make_unique_2b0f(
                    &mut rt::scoped(DomainDispatcher::weakPtr(this as *mut DomainDispatcher)).0,
                    dispatchable,
                ))
                .0,
            ),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct addBindingParams {
    pub name: String16,
    pub executionContextId: __Cr_optional_15d95<i32>,
    pub executionContextName: __Cr_optional_695cf<String16, __optional_move_base_String16_0>,
}

impl rt::Destroy for addBindingParams {
    #[inline(always)]
    unsafe fn destroy(this: *mut addBindingParams) { addBindingParams::dtor(this) }
}

impl addBindingParams {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        String16::ctor(&raw mut (*this).name);
        (*this).executionContextId = __Cr_optional_15d95::<i32>::__Cr_new_fc009();
        (*this).executionContextName =
            __Cr_optional_695cf::<String16, __optional_move_base_String16_0>::__Cr_new_5e35f();
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __Cr_optional_695cf::<String16, __optional_move_base_String16_0>::__Cr_dtor_62a34(
            &raw mut (*this).executionContextName,
        );
        String16::dtor(&raw mut (*this).name);
    }
}

pub static addBindingParams_deserializer_descriptor_fields: rt::Const<[DeserializerDescriptor_Field; 3]> =
    rt::Const::new([
        DeserializerDescriptor_Field {
            name: __Cr_span_af3c9::<i8, *const i8> {
                __data_: c"executionContextId".as_ptr(),
                __size_: 18,
                _of: std::marker::PhantomData,
            },
            is_optional: true,
            deserializer: Some(addBindingParams_deserializer_descriptor_Lambda_1520::__invoke),
        },
        DeserializerDescriptor_Field {
            name: __Cr_span_af3c9::<i8, *const i8> {
                __data_: c"executionContextName".as_ptr(),
                __size_: 20,
                _of: std::marker::PhantomData,
            },
            is_optional: true,
            deserializer: Some(addBindingParams_deserializer_descriptor_Lambda_1521::__invoke),
        },
        DeserializerDescriptor_Field {
            name: __Cr_span_af3c9::<i8, *const i8> {
                __data_: c"name".as_ptr(),
                __size_: 4,
                _of: std::marker::PhantomData,
            },
            is_optional: false,
            deserializer: Some(addBindingParams_deserializer_descriptor_Lambda_1522::__invoke),
        },
    ]);

impl addBindingParams {
    pub unsafe fn deserializer_descriptor() -> *const DeserializerDescriptor {
        if addBindingParams_deserializer_descriptor_s_desc_guard.begin() {
            DeserializerDescriptor::ctor(
                addBindingParams_deserializer_descriptor_s_desc.start(),
                addBindingParams_deserializer_descriptor_fields.p() as *const DeserializerDescriptor_Field,
                size_of::<[DeserializerDescriptor_Field; 3]>() / size_of::<DeserializerDescriptor_Field>(),
            );
            addBindingParams_deserializer_descriptor_s_desc_guard.end();
        }
        addBindingParams_deserializer_descriptor_s_desc.p()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct addBindingParams_deserializer_descriptor_Lambda_1520 {
    pub _empty: u8,
}

impl addBindingParams_deserializer_descriptor_Lambda_1520 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        v8_crdtp_ProtocolTypeTraits_2f2eb::<__Cr_optional_15d95<i32>>::Deserialize_optional_i32_ptr(
            __state,
            &raw mut (*(__obj as *mut addBindingParams)).executionContextId,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct addBindingParams_deserializer_descriptor_Lambda_1521 {
    pub _empty: u8,
}

impl addBindingParams_deserializer_descriptor_Lambda_1521 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraits_optional_String16::Deserialize_optional_String16_ptr(
            __state,
            &raw mut (*(__obj as *mut addBindingParams)).executionContextName,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct addBindingParams_deserializer_descriptor_Lambda_1522 {
    pub _empty: u8,
}

impl addBindingParams_deserializer_descriptor_Lambda_1522 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraits_String16::Deserialize(__state, &raw mut (*(__obj as *mut addBindingParams)).name)
    }
}

pub static addBindingParams_deserializer_descriptor_s_desc: rt::Late<DeserializerDescriptor> = rt::Late::zeroed();

pub static addBindingParams_deserializer_descriptor_s_desc_guard: rt::StaticGuard = rt::StaticGuard::new();

impl DomainDispatcherImpl {
    pub unsafe fn addBinding(this: *mut Self, dispatchable: *mut Dispatchable) {
        // Prepare input parameters.
        rt::local!(deserializer, DeserializerState);
        {
            rt::temp!(t_2, unique_ptr_DeferredMessage);
            *t_2.p() = DeferredMessage::FromSpan(Dispatchable::Params(dispatchable));
            let this_1 = (*t_2.live()).op_arrow() as *const DeferredMessage;
            ((**(this_1 as *const *const DeferredMessage_vtable)).MakeDeserializer)(deserializer, this_1);
        }
        let _deserializer = rt::guard(deserializer);
        rt::local!(params, addBindingParams);
        addBindingParams::ctor(params);
        let _params = rt::guard(params);
        if !DeserializableProtocolObject::<addBindingParams>::Deserialize_addBindingParams_ptr(deserializer, params) {
            DomainDispatcher::ReportInvalidParams(this as *mut DomainDispatcher, dispatchable, deserializer);
            return;
        }
        let mut weak = DomainDispatcher::weakPtr(this as *mut DomainDispatcher);
        let _weak = rt::guard(&raw mut weak);
        rt::local!(response, DispatchResponse);
        {
            rt::temp!(t_3, __Cr_optional_695cf<String16, __optional_move_base_String16_0>);
            V8RuntimeAgentImpl::addBinding_String16_ref(
                response,
                (*this).m_backend as *mut V8RuntimeAgentImpl,
                &raw const (*params).name,
                (*params).executionContextId,
                {
                    __Cr_optional_695cf::<String16, __optional_move_base_String16_0>::ctor_optional_String16_ref(
                        t_3.p(),
                        &raw mut (*params).executionContextName,
                    );
                    t_3.live()
                },
            );
        }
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
pub struct removeBindingParams {
    pub name: String16,
}

impl rt::Destroy for removeBindingParams {
    #[inline(always)]
    unsafe fn destroy(this: *mut removeBindingParams) { removeBindingParams::dtor(this) }
}

impl removeBindingParams {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) { String16::ctor(&raw mut (*this).name); }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { String16::dtor(&raw mut (*this).name); }
}

pub static removeBindingParams_deserializer_descriptor_fields: rt::Const<[DeserializerDescriptor_Field; 1]> =
    rt::Const::new([DeserializerDescriptor_Field {
        name: __Cr_span_af3c9::<i8, *const i8> { __data_: c"name".as_ptr(), __size_: 4, _of: std::marker::PhantomData },
        is_optional: false,
        deserializer: Some(removeBindingParams_deserializer_descriptor_Lambda::__invoke),
    }]);

impl removeBindingParams {
    pub unsafe fn deserializer_descriptor() -> *const DeserializerDescriptor {
        if removeBindingParams_deserializer_descriptor_s_desc_guard.begin() {
            DeserializerDescriptor::ctor(
                removeBindingParams_deserializer_descriptor_s_desc.start(),
                removeBindingParams_deserializer_descriptor_fields.p() as *const DeserializerDescriptor_Field,
                size_of::<[DeserializerDescriptor_Field; 1]>() / size_of::<DeserializerDescriptor_Field>(),
            );
            removeBindingParams_deserializer_descriptor_s_desc_guard.end();
        }
        removeBindingParams_deserializer_descriptor_s_desc.p()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct removeBindingParams_deserializer_descriptor_Lambda {
    pub _empty: u8,
}

impl removeBindingParams_deserializer_descriptor_Lambda {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraits_String16::Deserialize(__state, &raw mut (*(__obj as *mut removeBindingParams)).name)
    }
}

pub static removeBindingParams_deserializer_descriptor_s_desc: rt::Late<DeserializerDescriptor> = rt::Late::zeroed();

pub static removeBindingParams_deserializer_descriptor_s_desc_guard: rt::StaticGuard = rt::StaticGuard::new();

impl DomainDispatcherImpl {
    pub unsafe fn removeBinding(this: *mut Self, dispatchable: *mut Dispatchable) {
        // Prepare input parameters.
        rt::local!(deserializer, DeserializerState);
        {
            rt::temp!(t_2, unique_ptr_DeferredMessage);
            *t_2.p() = DeferredMessage::FromSpan(Dispatchable::Params(dispatchable));
            let this_1 = (*t_2.live()).op_arrow() as *const DeferredMessage;
            ((**(this_1 as *const *const DeferredMessage_vtable)).MakeDeserializer)(deserializer, this_1);
        }
        let _deserializer = rt::guard(deserializer);
        rt::local!(params, removeBindingParams);
        removeBindingParams::ctor(params);
        let _params = rt::guard(params);
        if !DeserializableProtocolObject::<removeBindingParams>::Deserialize_removeBindingParams_ptr(
            deserializer,
            params,
        ) {
            DomainDispatcher::ReportInvalidParams(this as *mut DomainDispatcher, dispatchable, deserializer);
            return;
        }
        let mut weak = DomainDispatcher::weakPtr(this as *mut DomainDispatcher);
        let _weak = rt::guard(&raw mut weak);
        rt::local!(response, DispatchResponse);
        V8RuntimeAgentImpl::removeBinding(
            response,
            (*this).m_backend as *mut V8RuntimeAgentImpl,
            &raw const (*params).name,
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
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct getExceptionDetailsParams {
    pub errorObjectId: String16,
}

impl rt::Destroy for getExceptionDetailsParams {
    #[inline(always)]
    unsafe fn destroy(this: *mut getExceptionDetailsParams) { getExceptionDetailsParams::dtor(this) }
}

impl getExceptionDetailsParams {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) { String16::ctor(&raw mut (*this).errorObjectId); }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { String16::dtor(&raw mut (*this).errorObjectId); }
}

pub static getExceptionDetailsParams_deserializer_descriptor_fields: rt::Const<[DeserializerDescriptor_Field; 1]> =
    rt::Const::new([DeserializerDescriptor_Field {
        name: __Cr_span_af3c9::<i8, *const i8> {
            __data_: c"errorObjectId".as_ptr(),
            __size_: 13,
            _of: std::marker::PhantomData,
        },
        is_optional: false,
        deserializer: Some(getExceptionDetailsParams_deserializer_descriptor_Lambda::__invoke),
    }]);

impl getExceptionDetailsParams {
    pub unsafe fn deserializer_descriptor() -> *const DeserializerDescriptor {
        if getExceptionDetailsParams_deserializer_descriptor_s_desc_guard.begin() {
            DeserializerDescriptor::ctor(
                getExceptionDetailsParams_deserializer_descriptor_s_desc.start(),
                getExceptionDetailsParams_deserializer_descriptor_fields.p() as *const DeserializerDescriptor_Field,
                size_of::<[DeserializerDescriptor_Field; 1]>() / size_of::<DeserializerDescriptor_Field>(),
            );
            getExceptionDetailsParams_deserializer_descriptor_s_desc_guard.end();
        }
        getExceptionDetailsParams_deserializer_descriptor_s_desc.p()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct getExceptionDetailsParams_deserializer_descriptor_Lambda {
    pub _empty: u8,
}

impl getExceptionDetailsParams_deserializer_descriptor_Lambda {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraits_String16::Deserialize(
            __state,
            &raw mut (*(__obj as *mut getExceptionDetailsParams)).errorObjectId,
        )
    }
}

pub static getExceptionDetailsParams_deserializer_descriptor_s_desc: rt::Late<DeserializerDescriptor> =
    rt::Late::zeroed();

pub static getExceptionDetailsParams_deserializer_descriptor_s_desc_guard: rt::StaticGuard = rt::StaticGuard::new();

impl DomainDispatcherImpl {
    pub unsafe fn getExceptionDetails(this: *mut Self, dispatchable: *mut Dispatchable) {
        // Prepare input parameters.
        rt::local!(deserializer, DeserializerState);
        {
            rt::temp!(t_2, unique_ptr_DeferredMessage);
            *t_2.p() = DeferredMessage::FromSpan(Dispatchable::Params(dispatchable));
            let this_1 = (*t_2.live()).op_arrow() as *const DeferredMessage;
            ((**(this_1 as *const *const DeferredMessage_vtable)).MakeDeserializer)(deserializer, this_1);
        }
        let _deserializer = rt::guard(deserializer);
        rt::local!(params, getExceptionDetailsParams);
        getExceptionDetailsParams::ctor(params);
        let _params = rt::guard(params);
        if !DeserializableProtocolObject::<getExceptionDetailsParams>::Deserialize_getExceptionDetailsParams_ptr(
            deserializer,
            params,
        ) {
            DomainDispatcher::ReportInvalidParams(this as *mut DomainDispatcher, dispatchable, deserializer);
            return;
        }
        // Declare output parameters.
        let mut out_exceptionDetails = unique_ptr_ExceptionDetails::new_157();
        let _out_exceptionDetails = rt::guard(&raw mut out_exceptionDetails);
        let mut weak = DomainDispatcher::weakPtr(this as *mut DomainDispatcher);
        let _weak = rt::guard(&raw mut weak);
        rt::local!(response, DispatchResponse);
        V8RuntimeAgentImpl::getExceptionDetails(
            response,
            (*this).m_backend as *mut V8RuntimeAgentImpl,
            &raw const (*params).errorObjectId,
            &raw mut out_exceptionDetails,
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
                ObjectSerializer::AddField_unique_ptr_ExceptionDetails(
                    serializer,
                    MakeSpan::<17>(rt::literal(b"exceptionDetails\0")),
                    out_exceptionDetails,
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
        let redirects = rt::operator_new(size_of::<vector_pair_span_const_u8_span_const_u8>())
            as *mut vector_pair_span_const_u8_span_const_u8;
        vector_pair_span_const_u8_span_const_u8::__Cr_ctor_T_05a4d(
            redirects,
            initializer_list::<pair_span_const_u8_span_const_u8> {
                __begin_: &[pair_span_const_u8_span_const_u8::__Cr_new_T_T_155_a811d(
                    SpanFrom(c"Runtime.setAsyncCallStackDepth".as_ptr()),
                    SpanFrom(c"Debugger.setAsyncCallStackDepth".as_ptr()),
                )] as *const [pair_span_const_u8_span_const_u8; 1]
                    as *const pair_span_const_u8_span_const_u8,
                __size_: 1,
            },
        );
        redirects
    }
}

impl Dispatcher {
    pub unsafe fn wire(uber: *mut UberDispatcher, backend: *mut Backend) {
        let mut dispatcher = __Cr_make_unique_DomainDispatcherImpl_0_FrontendChannel_ptr_Backend_ptr_712_99914(
            UberDispatcher::channel(uber),
            backend,
        );
        let _dispatcher = rt::guard(&raw mut dispatcher);
        UberDispatcher::WireBackend(
            uber,
            SpanFrom(c"Runtime".as_ptr()),
            SortedRedirects(),
            unique_ptr_DomainDispatcher::__Cr_new_T_192_5224d::<DomainDispatcherImpl>(&raw mut dispatcher),
        );
    }
}

// ------------- Type and builder declarations.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SerializationOptions_vtable {
    pub AppendSerialized: unsafe fn(*const SerializationOptions, *mut vector_JsType),
    pub destroy: unsafe fn(*mut SerializationOptions),
    pub delete: unsafe fn(*mut SerializationOptions),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SerializationOptions {
    pub base: ProtocolObject<SerializationOptions>,
    pub m_serialization: String16,
    pub m_maxDepth: __Cr_optional_15d95<i32>,
    pub m_additionalParameters: unique_ptr_DictionaryValue,
}

pub static SerializationOptions_VTABLE: rt::Const<(rt::VTable<SerializationOptions_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: SerializationOptions_vtable {
            AppendSerialized: SerializationOptions::AppendSerialized,
            destroy: SerializationOptions::dtor,
            delete: |p0| unsafe {
                SerializationOptions::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
        },
    },));

impl SerializationOptions {
    #[inline]
    pub unsafe fn getSerialization(ret: *mut String16, this: *mut Self) {
        String16::v8_inspector_ctor_String16_ref_58ce5(ret, &raw const (*this).m_serialization);
    }

    #[inline]
    pub unsafe fn getMaxDepth(this: *const Self, mut defaultValue: i32) -> i32 {
        __Cr_optional_15d95::<i32>::value_or_const(&raw const (*this).m_maxDepth, &raw mut defaultValue)
    }

    #[inline]
    pub unsafe fn getAdditionalParameters(this: *mut Self, defaultValue: *mut DictionaryValue) -> *mut DictionaryValue {
        if (*this).m_additionalParameters.to_bool() { (*this).m_additionalParameters.get() } else { defaultValue }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeepSerializedValue_vtable {
    pub AppendSerialized: unsafe fn(*const DeepSerializedValue, *mut vector_JsType),
    pub destroy: unsafe fn(*mut DeepSerializedValue),
    pub delete: unsafe fn(*mut DeepSerializedValue),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeepSerializedValue {
    pub base: ProtocolObject<DeepSerializedValue>,
    pub m_type: String16,
    pub m_value: unique_ptr_Value,
    pub m_objectId: __Cr_optional_695cf<String16, __optional_move_base_String16_0>,
    pub m_weakLocalObjectReference: __Cr_optional_15d95<i32>,
}

pub static DeepSerializedValue_VTABLE: rt::Const<(rt::VTable<DeepSerializedValue_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: DeepSerializedValue_vtable {
            AppendSerialized: DeepSerializedValue::AppendSerialized,
            destroy: DeepSerializedValue::dtor,
            delete: |p0| unsafe {
                DeepSerializedValue::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeepSerializedValue_DeepSerializedValueBuilder<const STATE: i32> {
    pub m_result: __Cr_unique_ptr_DeepSerializedValue_2f7ec,
}

impl rt::Destroy for DeepSerializedValue_DeepSerializedValueBuilder<0> {
    #[inline(always)]
    unsafe fn destroy(this: *mut DeepSerializedValue_DeepSerializedValueBuilder<0>) {
        DeepSerializedValue_DeepSerializedValueBuilder::<0>::dtor(this)
    }
}

impl DeepSerializedValue_DeepSerializedValueBuilder<0> {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __Cr_unique_ptr_DeepSerializedValue_2f7ec::__Cr_dtor_2867c(&raw mut (*this).m_result);
    }

    #[inline]
    pub unsafe fn new() -> Self {
        let p_1 = rt::operator_new(size_of::<DeepSerializedValue>()) as *mut DeepSerializedValue;
        DeepSerializedValue::ctor(p_1);
        Self { m_result: __Cr_unique_ptr_DeepSerializedValue_2f7ec::new_165(p_1) }
    }

    #[inline]
    pub unsafe fn castState_2(this: *mut Self) -> *mut DeepSerializedValue_DeepSerializedValueBuilder<2> {
        this as *mut DeepSerializedValue_DeepSerializedValueBuilder<2>
    }

    /// Defined below
    #[inline]
    pub unsafe fn setType(
        this: *mut Self,
        value: *const String16,
    ) -> *mut DeepSerializedValue_DeepSerializedValueBuilder<2> {
        DeepSerializedValue::setType((*this).m_result.op_arrow(), value);
        Self::castState_2(this)
    }
}

impl DeepSerializedValue_DeepSerializedValueBuilder<2> {
    #[inline]
    pub unsafe fn build(this: *mut Self) -> __Cr_unique_ptr_DeepSerializedValue_2f7ec {
        __Cr_unique_ptr_DeepSerializedValue_2f7ec::new(&raw mut (*this).m_result)
    }
}

impl DeepSerializedValue {
    #[inline]
    pub unsafe fn create() -> DeepSerializedValue_DeepSerializedValueBuilder<0> {
        DeepSerializedValue_DeepSerializedValueBuilder::<0>::new()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RemoteObject_vtable {
    pub AppendSerialized: unsafe fn(*const RemoteObject, *mut vector_JsType),
    pub destroy: unsafe fn(*mut RemoteObject),
    pub delete: unsafe fn(*mut RemoteObject),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RemoteObject {
    pub base_ProtocolObject_RemoteObject: ProtocolObject<RemoteObject>,
    pub base_RemoteObject: crate::gen_::include::inspector::Runtime::RemoteObject,
    pub m_type: String16,
    pub m_subtype: __Cr_optional_695cf<String16, __optional_move_base_String16_0>,
    pub m_className: __Cr_optional_695cf<String16, __optional_move_base_String16_0>,
    pub m_value: unique_ptr_Value,
    pub m_unserializableValue: __Cr_optional_695cf<String16, __optional_move_base_String16_0>,
    pub m_description: __Cr_optional_695cf<String16, __optional_move_base_String16_0>,
    pub m_deepSerializedValue: __Cr_unique_ptr_DeepSerializedValue_2f7ec,
    pub m_objectId: __Cr_optional_695cf<String16, __optional_move_base_String16_0>,
    pub m_preview: unique_ptr_ObjectPreview,
    pub m_customPreview: unique_ptr_CustomPreview,
}

pub static RemoteObject_VTABLE: rt::Const<(
    rt::VTable<RemoteObject_vtable>,
    rt::VTable<crate::gen_::include::inspector::Runtime::RemoteObject_vtable>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: RemoteObject_vtable {
            AppendSerialized: RemoteObject::AppendSerialized,
            destroy: RemoteObject::dtor,
            delete: |p0| unsafe {
                RemoteObject::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(RemoteObject, base_RemoteObject) as isize),
        type_info: std::ptr::null(),
        slots: crate::gen_::include::inspector::Runtime::RemoteObject_vtable {
            AppendSerialized: |p0, p1| unsafe {
                RemoteObject::AppendSerialized(
                    (p0 as *const u8).sub(offset_of!(RemoteObject, base_RemoteObject)) as *const RemoteObject,
                    p1,
                )
            },
            destroy: |p0| unsafe {
                RemoteObject::dtor((p0 as *mut u8).sub(offset_of!(RemoteObject, base_RemoteObject)) as *mut RemoteObject)
            },
            delete: |p0| unsafe {
                RemoteObject::dtor(
                    (p0 as *mut u8).sub(offset_of!(RemoteObject, base_RemoteObject)) as *mut RemoteObject
                );
                rt::operator_delete((p0 as *mut u8).sub(offset_of!(RemoteObject, base_RemoteObject)) as *mut rt::c_void);
            },
        },
    },
));

impl RemoteObject {
    #[inline]
    pub unsafe fn getType(ret: *mut String16, this: *mut Self) {
        String16::v8_inspector_ctor_String16_ref_58ce5(ret, &raw const (*this).m_type);
    }

    #[inline]
    pub unsafe fn getClassName(ret: *mut String16, this: *const Self, defaultValue: *const String16) {
        __Cr_optional_695cf::<String16, __optional_move_base_String16_0>::value_or_String16_ref(
            ret,
            &raw const (*this).m_className,
            defaultValue,
        );
    }

    #[inline]
    pub unsafe fn hasValue(this: *mut Self) -> bool { (*this).m_value.to_bool() }

    #[inline]
    pub unsafe fn hasUnserializableValue(this: *mut Self) -> bool {
        __Cr_optional_695cf::<String16, __optional_move_base_String16_0>::__Cr_to_bool_const_a5a8d(
            &raw const (*this).m_unserializableValue,
        )
    }

    #[inline]
    pub unsafe fn getUnserializableValue(ret: *mut String16, this: *const Self, defaultValue: *const String16) {
        __Cr_optional_695cf::<String16, __optional_move_base_String16_0>::value_or_String16_ref(
            ret,
            &raw const (*this).m_unserializableValue,
            defaultValue,
        );
    }

    #[inline]
    pub unsafe fn getDescription(ret: *mut String16, this: *const Self, defaultValue: *const String16) {
        __Cr_optional_695cf::<String16, __optional_move_base_String16_0>::value_or_String16_ref(
            ret,
            &raw const (*this).m_description,
            defaultValue,
        );
    }

    #[inline]
    pub unsafe fn hasPreview(this: *mut Self) -> bool { (*this).m_preview.to_bool() }

    #[inline]
    pub unsafe fn hasCustomPreview(this: *mut Self) -> bool { (*this).m_customPreview.to_bool() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RemoteObject_RemoteObjectBuilder<const STATE: i32> {
    pub m_result: __Cr_unique_ptr_RemoteObject_46b3c,
}

impl rt::Destroy for RemoteObject_RemoteObjectBuilder<0> {
    #[inline(always)]
    unsafe fn destroy(this: *mut RemoteObject_RemoteObjectBuilder<0>) {
        RemoteObject_RemoteObjectBuilder::<0>::dtor(this)
    }
}

impl RemoteObject_RemoteObjectBuilder<0> {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __Cr_unique_ptr_RemoteObject_46b3c::__Cr_dtor_49d94(&raw mut (*this).m_result);
    }

    #[inline]
    pub unsafe fn new() -> Self {
        let p_1 = rt::operator_new(size_of::<RemoteObject>()) as *mut RemoteObject;
        RemoteObject::ctor(p_1);
        Self { m_result: __Cr_unique_ptr_RemoteObject_46b3c::new_165(p_1) }
    }

    #[inline]
    pub unsafe fn castState_2(this: *mut Self) -> *mut RemoteObject_RemoteObjectBuilder<2> {
        this as *mut RemoteObject_RemoteObjectBuilder<2>
    }

    /// Defined below
    #[inline]
    pub unsafe fn setType(this: *mut Self, value: *const String16) -> *mut RemoteObject_RemoteObjectBuilder<2> {
        RemoteObject::setType((*this).m_result.op_arrow(), value);
        Self::castState_2(this)
    }
}

impl RemoteObject_RemoteObjectBuilder<2> {
    #[inline]
    pub unsafe fn build(this: *mut Self) -> __Cr_unique_ptr_RemoteObject_46b3c {
        __Cr_unique_ptr_RemoteObject_46b3c::new(&raw mut (*this).m_result)
    }

    /// Defined below
    #[inline]
    pub unsafe fn setSubtype(this: *mut Self, value: *const String16) -> *mut Self {
        RemoteObject::setSubtype((*this).m_result.op_arrow(), value);
        this
    }

    /// Defined below
    #[inline]
    pub unsafe fn setClassName(this: *mut Self, value: *const String16) -> *mut Self {
        RemoteObject::setClassName((*this).m_result.op_arrow(), value);
        this
    }

    /// Defined below
    #[inline]
    pub unsafe fn setValue(this: *mut Self, mut value: unique_ptr_Value) -> *mut Self {
        let _value = rt::guard(&raw mut value);
        RemoteObject::setValue((*this).m_result.op_arrow(), unique_ptr_Value::new(&raw mut value));
        this
    }

    /// Defined below
    #[inline]
    pub unsafe fn setUnserializableValue(this: *mut Self, value: *const String16) -> *mut Self {
        RemoteObject::setUnserializableValue((*this).m_result.op_arrow(), value);
        this
    }

    /// Defined below
    #[inline]
    pub unsafe fn setDescription(this: *mut Self, value: *const String16) -> *mut Self {
        RemoteObject::setDescription((*this).m_result.op_arrow(), value);
        this
    }
}

impl RemoteObject {
    #[inline]
    pub unsafe fn create() -> RemoteObject_RemoteObjectBuilder<0> { RemoteObject_RemoteObjectBuilder::<0>::new() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CustomPreview_vtable {
    pub AppendSerialized: unsafe fn(*const CustomPreview, *mut vector_JsType),
    pub destroy: unsafe fn(*mut CustomPreview),
    pub delete: unsafe fn(*mut CustomPreview),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CustomPreview {
    pub base: ProtocolObject<CustomPreview>,
    pub m_header: String16,
    pub m_bodyGetterId: __Cr_optional_695cf<String16, __optional_move_base_String16_0>,
}

pub static CustomPreview_VTABLE: rt::Const<(rt::VTable<CustomPreview_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CustomPreview_vtable {
        AppendSerialized: CustomPreview::AppendSerialized,
        destroy: CustomPreview::dtor,
        delete: |p0| unsafe {
            CustomPreview::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CustomPreview_CustomPreviewBuilder<const STATE: i32> {
    pub m_result: unique_ptr_CustomPreview,
}

impl rt::Destroy for CustomPreview_CustomPreviewBuilder<0> {
    #[inline(always)]
    unsafe fn destroy(this: *mut CustomPreview_CustomPreviewBuilder<0>) {
        CustomPreview_CustomPreviewBuilder::<0>::dtor(this)
    }
}

impl CustomPreview_CustomPreviewBuilder<0> {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { unique_ptr_CustomPreview::__Cr_dtor_a51e8(&raw mut (*this).m_result); }

    #[inline]
    pub unsafe fn new() -> Self {
        let p_1 = rt::operator_new(size_of::<CustomPreview>()) as *mut CustomPreview;
        CustomPreview::ctor(p_1);
        Self { m_result: unique_ptr_CustomPreview::new_165(p_1) }
    }

    #[inline]
    pub unsafe fn castState_2(this: *mut Self) -> *mut CustomPreview_CustomPreviewBuilder<2> {
        this as *mut CustomPreview_CustomPreviewBuilder<2>
    }

    /// Defined below
    #[inline]
    pub unsafe fn setHeader(this: *mut Self, value: *const String16) -> *mut CustomPreview_CustomPreviewBuilder<2> {
        CustomPreview::setHeader((*this).m_result.op_arrow(), value);
        Self::castState_2(this)
    }
}

impl CustomPreview_CustomPreviewBuilder<2> {
    #[inline]
    pub unsafe fn build(this: *mut Self) -> unique_ptr_CustomPreview {
        unique_ptr_CustomPreview::new(&raw mut (*this).m_result)
    }
}

impl CustomPreview {
    #[inline]
    pub unsafe fn create() -> CustomPreview_CustomPreviewBuilder<0> { CustomPreview_CustomPreviewBuilder::<0>::new() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectPreview_vtable {
    pub AppendSerialized: unsafe fn(*const ObjectPreview, *mut vector_JsType),
    pub destroy: unsafe fn(*mut ObjectPreview),
    pub delete: unsafe fn(*mut ObjectPreview),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectPreview {
    pub base: ProtocolObject<ObjectPreview>,
    pub m_type: String16,
    pub m_subtype: __Cr_optional_695cf<String16, __optional_move_base_String16_0>,
    pub m_description: __Cr_optional_695cf<String16, __optional_move_base_String16_0>,
    pub m_overflow: bool,
    pub m_properties: unique_ptr_1129,
    pub m_entries: unique_ptr_vector_unique_ptr_EntryPreview,
}

pub static ObjectPreview_VTABLE: rt::Const<(rt::VTable<ObjectPreview_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ObjectPreview_vtable {
        AppendSerialized: ObjectPreview::AppendSerialized,
        destroy: ObjectPreview::dtor,
        delete: |p0| unsafe {
            ObjectPreview::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
    },
},));

impl ObjectPreview {
    #[inline]
    pub unsafe fn getType(ret: *mut String16, this: *mut Self) {
        String16::v8_inspector_ctor_String16_ref_58ce5(ret, &raw const (*this).m_type);
    }

    #[inline]
    pub unsafe fn getDescription(ret: *mut String16, this: *const Self, defaultValue: *const String16) {
        __Cr_optional_695cf::<String16, __optional_move_base_String16_0>::value_or_String16_ref(
            ret,
            &raw const (*this).m_description,
            defaultValue,
        );
    }

    #[inline]
    pub unsafe fn getProperties(this: *mut Self) -> *mut vector_unique_ptr_PropertyPreview {
        (*this).m_properties.get()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectPreview_ObjectPreviewBuilder<const STATE: i32> {
    pub m_result: unique_ptr_ObjectPreview,
}

impl rt::Destroy for ObjectPreview_ObjectPreviewBuilder<0> {
    #[inline(always)]
    unsafe fn destroy(this: *mut ObjectPreview_ObjectPreviewBuilder<0>) {
        ObjectPreview_ObjectPreviewBuilder::<0>::dtor(this)
    }
}

impl ObjectPreview_ObjectPreviewBuilder<0> {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { unique_ptr_ObjectPreview::__Cr_dtor_f5c74(&raw mut (*this).m_result); }

    #[inline]
    pub unsafe fn new() -> Self {
        let p_1 = rt::operator_new(size_of::<ObjectPreview>()) as *mut ObjectPreview;
        ObjectPreview::ctor(p_1);
        Self { m_result: unique_ptr_ObjectPreview::new_165(p_1) }
    }

    /// Defined below
    #[inline]
    pub unsafe fn setType(this: *mut Self, value: *const String16) -> *mut ObjectPreview_ObjectPreviewBuilder<2> {
        ObjectPreview::setType((*this).m_result.op_arrow(), value);
        Self::castState::<2>(this)
    }
}

impl ObjectPreview_ObjectPreviewBuilder<14> {
    #[inline]
    pub unsafe fn build(this: *mut Self) -> unique_ptr_ObjectPreview {
        unique_ptr_ObjectPreview::new(&raw mut (*this).m_result)
    }
}

impl<const STATE: i32> ObjectPreview_ObjectPreviewBuilder<STATE> {
    #[inline]
    pub unsafe fn castState<const N: i32>(this: *mut Self) -> *mut ObjectPreview_ObjectPreviewBuilder<N> {
        this as *mut ObjectPreview_ObjectPreviewBuilder<N>
    }
}

impl ObjectPreview {
    #[inline]
    pub unsafe fn create() -> ObjectPreview_ObjectPreviewBuilder<0> { ObjectPreview_ObjectPreviewBuilder::<0>::new() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PropertyPreview_vtable {
    pub AppendSerialized: unsafe fn(*const PropertyPreview, *mut vector_JsType),
    pub destroy: unsafe fn(*mut PropertyPreview),
    pub delete: unsafe fn(*mut PropertyPreview),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PropertyPreview {
    pub base: ProtocolObject<PropertyPreview>,
    pub m_name: String16,
    pub m_type: String16,
    pub m_value: __Cr_optional_695cf<String16, __optional_move_base_String16_0>,
    pub m_valuePreview: unique_ptr_ObjectPreview,
    pub m_subtype: __Cr_optional_695cf<String16, __optional_move_base_String16_0>,
}

pub static PropertyPreview_VTABLE: rt::Const<(rt::VTable<PropertyPreview_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: PropertyPreview_vtable {
        AppendSerialized: PropertyPreview::AppendSerialized,
        destroy: PropertyPreview::dtor,
        delete: |p0| unsafe {
            PropertyPreview::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
    },
},));

impl PropertyPreview {
    #[inline]
    pub unsafe fn getName(ret: *mut String16, this: *mut Self) {
        String16::v8_inspector_ctor_String16_ref_58ce5(ret, &raw const (*this).m_name);
    }

    #[inline]
    pub unsafe fn getValuePreview(this: *mut Self, defaultValue: *mut ObjectPreview) -> *mut ObjectPreview {
        if (*this).m_valuePreview.to_bool() { (*this).m_valuePreview.get() } else { defaultValue }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PropertyPreview_PropertyPreviewBuilder<const STATE: i32> {
    pub m_result: unique_ptr_PropertyPreview,
}

impl rt::Destroy for PropertyPreview_PropertyPreviewBuilder<0> {
    #[inline(always)]
    unsafe fn destroy(this: *mut PropertyPreview_PropertyPreviewBuilder<0>) {
        PropertyPreview_PropertyPreviewBuilder::<0>::dtor(this)
    }
}

impl PropertyPreview_PropertyPreviewBuilder<0> {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { unique_ptr_PropertyPreview::__Cr_dtor_1e2b3(&raw mut (*this).m_result); }

    #[inline]
    pub unsafe fn new() -> Self {
        let p_1 = rt::operator_new(size_of::<PropertyPreview>()) as *mut PropertyPreview;
        PropertyPreview::ctor(p_1);
        Self { m_result: unique_ptr_PropertyPreview::new_165(p_1) }
    }

    /// Defined below
    #[inline]
    pub unsafe fn setName(this: *mut Self, value: *const String16) -> *mut PropertyPreview_PropertyPreviewBuilder<2> {
        PropertyPreview::setName((*this).m_result.op_arrow(), value);
        Self::castState::<2>(this)
    }
}

impl PropertyPreview_PropertyPreviewBuilder<6> {
    #[inline]
    pub unsafe fn build(this: *mut Self) -> unique_ptr_PropertyPreview {
        unique_ptr_PropertyPreview::new(&raw mut (*this).m_result)
    }
}

impl<const STATE: i32> PropertyPreview_PropertyPreviewBuilder<STATE> {
    #[inline]
    pub unsafe fn castState<const N: i32>(this: *mut Self) -> *mut PropertyPreview_PropertyPreviewBuilder<N> {
        this as *mut PropertyPreview_PropertyPreviewBuilder<N>
    }

    /// Defined below
    #[inline]
    pub unsafe fn setValue(this: *mut Self, value: *const String16) -> *mut Self {
        PropertyPreview::setValue((*this).m_result.op_arrow(), value);
        this
    }
}

impl PropertyPreview {
    #[inline]
    pub unsafe fn create() -> PropertyPreview_PropertyPreviewBuilder<0> {
        PropertyPreview_PropertyPreviewBuilder::<0>::new()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EntryPreview_vtable {
    pub AppendSerialized: unsafe fn(*const EntryPreview, *mut vector_JsType),
    pub destroy: unsafe fn(*mut EntryPreview),
    pub delete: unsafe fn(*mut EntryPreview),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EntryPreview {
    pub base: ProtocolObject<EntryPreview>,
    pub m_key: unique_ptr_ObjectPreview,
    pub m_value: unique_ptr_ObjectPreview,
}

pub static EntryPreview_VTABLE: rt::Const<(rt::VTable<EntryPreview_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: EntryPreview_vtable {
        AppendSerialized: EntryPreview::AppendSerialized,
        destroy: EntryPreview::dtor,
        delete: |p0| unsafe {
            EntryPreview::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EntryPreview_EntryPreviewBuilder<const STATE: i32> {
    pub m_result: unique_ptr_EntryPreview,
}

impl rt::Destroy for EntryPreview_EntryPreviewBuilder<0> {
    #[inline(always)]
    unsafe fn destroy(this: *mut EntryPreview_EntryPreviewBuilder<0>) {
        EntryPreview_EntryPreviewBuilder::<0>::dtor(this)
    }
}

impl EntryPreview_EntryPreviewBuilder<0> {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { unique_ptr_EntryPreview::__Cr_dtor_a399a(&raw mut (*this).m_result); }

    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            m_result: unique_ptr_EntryPreview::new_165(rt::new_at(
                rt::operator_new(size_of::<EntryPreview>()) as *mut EntryPreview,
                EntryPreview::new(),
            )),
        }
    }

    #[inline]
    pub unsafe fn castState_2(this: *mut Self) -> *mut EntryPreview_EntryPreviewBuilder<2> {
        this as *mut EntryPreview_EntryPreviewBuilder<2>
    }

    /// Defined below
    #[inline]
    pub unsafe fn setValue(
        this: *mut Self,
        mut value: unique_ptr_ObjectPreview,
    ) -> *mut EntryPreview_EntryPreviewBuilder<2> {
        let _value = rt::guard(&raw mut value);
        EntryPreview::setValue((*this).m_result.op_arrow(), unique_ptr_ObjectPreview::new(&raw mut value));
        Self::castState_2(this)
    }
}

impl EntryPreview_EntryPreviewBuilder<2> {
    #[inline]
    pub unsafe fn build(this: *mut Self) -> unique_ptr_EntryPreview {
        unique_ptr_EntryPreview::new(&raw mut (*this).m_result)
    }
}

impl EntryPreview {
    #[inline]
    pub unsafe fn create() -> EntryPreview_EntryPreviewBuilder<0> { EntryPreview_EntryPreviewBuilder::<0>::new() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PropertyDescriptor_vtable {
    pub AppendSerialized: unsafe fn(*const PropertyDescriptor, *mut vector_JsType),
    pub destroy: unsafe fn(*mut PropertyDescriptor),
    pub delete: unsafe fn(*mut PropertyDescriptor),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PropertyDescriptor {
    pub base: ProtocolObject<PropertyDescriptor>,
    pub m_name: String16,
    pub m_value: __Cr_unique_ptr_RemoteObject_46b3c,
    pub m_writable: __Cr_optional_15d95<bool>,
    pub m_get: __Cr_unique_ptr_RemoteObject_46b3c,
    pub m_set: __Cr_unique_ptr_RemoteObject_46b3c,
    pub m_configurable: bool,
    pub m_enumerable: bool,
    pub m_wasThrown: __Cr_optional_15d95<bool>,
    pub m_isOwn: __Cr_optional_15d95<bool>,
    pub m_symbol: __Cr_unique_ptr_RemoteObject_46b3c,
}

pub static PropertyDescriptor_VTABLE: rt::Const<(rt::VTable<PropertyDescriptor_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: PropertyDescriptor_vtable {
            AppendSerialized: PropertyDescriptor::AppendSerialized,
            destroy: PropertyDescriptor::dtor,
            delete: |p0| unsafe {
                PropertyDescriptor::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PropertyDescriptor_PropertyDescriptorBuilder<const STATE: i32> {
    pub m_result: __Cr_unique_ptr_PropertyDescriptor_dfb65,
}

impl rt::Destroy for PropertyDescriptor_PropertyDescriptorBuilder<0> {
    #[inline(always)]
    unsafe fn destroy(this: *mut PropertyDescriptor_PropertyDescriptorBuilder<0>) {
        PropertyDescriptor_PropertyDescriptorBuilder::<0>::dtor(this)
    }
}

impl PropertyDescriptor_PropertyDescriptorBuilder<0> {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __Cr_unique_ptr_PropertyDescriptor_dfb65::__Cr_dtor_c4f12(&raw mut (*this).m_result);
    }

    #[inline]
    pub unsafe fn new() -> Self {
        let p_1 = rt::operator_new(size_of::<PropertyDescriptor>()) as *mut PropertyDescriptor;
        PropertyDescriptor::ctor(p_1);
        Self { m_result: __Cr_unique_ptr_PropertyDescriptor_dfb65::new_165(p_1) }
    }

    /// Defined below
    #[inline]
    pub unsafe fn setName(
        this: *mut Self,
        value: *const String16,
    ) -> *mut PropertyDescriptor_PropertyDescriptorBuilder<2> {
        PropertyDescriptor::setName((*this).m_result.op_arrow(), value);
        Self::castState::<2>(this)
    }
}

impl PropertyDescriptor_PropertyDescriptorBuilder<14> {
    #[inline]
    pub unsafe fn build(this: *mut Self) -> __Cr_unique_ptr_PropertyDescriptor_dfb65 {
        __Cr_unique_ptr_PropertyDescriptor_dfb65::new(&raw mut (*this).m_result)
    }

    /// Defined below
    #[inline]
    pub unsafe fn setIsOwn(this: *mut Self, value: bool) -> *mut Self {
        PropertyDescriptor::setIsOwn((*this).m_result.op_arrow(), value);
        this
    }
}

impl<const STATE: i32> PropertyDescriptor_PropertyDescriptorBuilder<STATE> {
    #[inline]
    pub unsafe fn castState<const N: i32>(this: *mut Self) -> *mut PropertyDescriptor_PropertyDescriptorBuilder<N> {
        this as *mut PropertyDescriptor_PropertyDescriptorBuilder<N>
    }
}

impl PropertyDescriptor {
    #[inline]
    pub unsafe fn create() -> PropertyDescriptor_PropertyDescriptorBuilder<0> {
        PropertyDescriptor_PropertyDescriptorBuilder::<0>::new()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InternalPropertyDescriptor_vtable {
    pub AppendSerialized: unsafe fn(*const InternalPropertyDescriptor, *mut vector_JsType),
    pub destroy: unsafe fn(*mut InternalPropertyDescriptor),
    pub delete: unsafe fn(*mut InternalPropertyDescriptor),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InternalPropertyDescriptor {
    pub base: ProtocolObject<InternalPropertyDescriptor>,
    pub m_name: String16,
    pub m_value: __Cr_unique_ptr_RemoteObject_46b3c,
}

pub static InternalPropertyDescriptor_VTABLE: rt::Const<(rt::VTable<InternalPropertyDescriptor_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: InternalPropertyDescriptor_vtable {
            AppendSerialized: InternalPropertyDescriptor::AppendSerialized,
            destroy: InternalPropertyDescriptor::dtor,
            delete: |p0| unsafe {
                InternalPropertyDescriptor::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InternalPropertyDescriptor_InternalPropertyDescriptorBuilder<const STATE: i32> {
    pub m_result: unique_ptr_InternalPropertyDescriptor,
}

impl rt::Destroy for InternalPropertyDescriptor_InternalPropertyDescriptorBuilder<0> {
    #[inline(always)]
    unsafe fn destroy(this: *mut InternalPropertyDescriptor_InternalPropertyDescriptorBuilder<0>) {
        InternalPropertyDescriptor_InternalPropertyDescriptorBuilder::<0>::dtor(this)
    }
}

impl InternalPropertyDescriptor_InternalPropertyDescriptorBuilder<0> {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        unique_ptr_InternalPropertyDescriptor::__Cr_dtor_7ee61(&raw mut (*this).m_result);
    }

    #[inline]
    pub unsafe fn new() -> Self {
        let p_1 = rt::operator_new(size_of::<InternalPropertyDescriptor>()) as *mut InternalPropertyDescriptor;
        InternalPropertyDescriptor::ctor(p_1);
        Self { m_result: unique_ptr_InternalPropertyDescriptor::new_165(p_1) }
    }

    #[inline]
    pub unsafe fn castState_2(this: *mut Self) -> *mut InternalPropertyDescriptor_InternalPropertyDescriptorBuilder<2> {
        this as *mut InternalPropertyDescriptor_InternalPropertyDescriptorBuilder<2>
    }

    /// Defined below
    #[inline]
    pub unsafe fn setName(
        this: *mut Self,
        value: *const String16,
    ) -> *mut InternalPropertyDescriptor_InternalPropertyDescriptorBuilder<2> {
        InternalPropertyDescriptor::setName((*this).m_result.op_arrow(), value);
        Self::castState_2(this)
    }
}

impl InternalPropertyDescriptor_InternalPropertyDescriptorBuilder<2> {
    #[inline]
    pub unsafe fn build(this: *mut Self) -> unique_ptr_InternalPropertyDescriptor {
        unique_ptr_InternalPropertyDescriptor::new(&raw mut (*this).m_result)
    }

    /// Defined below
    #[inline]
    pub unsafe fn setValue(this: *mut Self, mut value: __Cr_unique_ptr_RemoteObject_46b3c) -> *mut Self {
        let _value = rt::guard(&raw mut value);
        InternalPropertyDescriptor::setValue(
            (*this).m_result.op_arrow(),
            __Cr_unique_ptr_RemoteObject_46b3c::new(&raw mut value),
        );
        this
    }
}

impl InternalPropertyDescriptor {
    #[inline]
    pub unsafe fn create() -> InternalPropertyDescriptor_InternalPropertyDescriptorBuilder<0> {
        InternalPropertyDescriptor_InternalPropertyDescriptorBuilder::<0>::new()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PrivatePropertyDescriptor_vtable {
    pub AppendSerialized: unsafe fn(*const PrivatePropertyDescriptor, *mut vector_JsType),
    pub destroy: unsafe fn(*mut PrivatePropertyDescriptor),
    pub delete: unsafe fn(*mut PrivatePropertyDescriptor),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PrivatePropertyDescriptor {
    pub base: ProtocolObject<PrivatePropertyDescriptor>,
    pub m_name: String16,
    pub m_value: __Cr_unique_ptr_RemoteObject_46b3c,
    pub m_get: __Cr_unique_ptr_RemoteObject_46b3c,
    pub m_set: __Cr_unique_ptr_RemoteObject_46b3c,
}

pub static PrivatePropertyDescriptor_VTABLE: rt::Const<(rt::VTable<PrivatePropertyDescriptor_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: PrivatePropertyDescriptor_vtable {
            AppendSerialized: PrivatePropertyDescriptor::AppendSerialized,
            destroy: PrivatePropertyDescriptor::dtor,
            delete: |p0| unsafe {
                PrivatePropertyDescriptor::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PrivatePropertyDescriptor_PrivatePropertyDescriptorBuilder<const STATE: i32> {
    pub m_result: unique_ptr_PrivatePropertyDescriptor,
}

impl rt::Destroy for PrivatePropertyDescriptor_PrivatePropertyDescriptorBuilder<0> {
    #[inline(always)]
    unsafe fn destroy(this: *mut PrivatePropertyDescriptor_PrivatePropertyDescriptorBuilder<0>) {
        PrivatePropertyDescriptor_PrivatePropertyDescriptorBuilder::<0>::dtor(this)
    }
}

impl PrivatePropertyDescriptor_PrivatePropertyDescriptorBuilder<0> {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        unique_ptr_PrivatePropertyDescriptor::__Cr_dtor_7cc39(&raw mut (*this).m_result);
    }

    #[inline]
    pub unsafe fn new() -> Self {
        let p_1 = rt::operator_new(size_of::<PrivatePropertyDescriptor>()) as *mut PrivatePropertyDescriptor;
        PrivatePropertyDescriptor::ctor(p_1);
        Self { m_result: unique_ptr_PrivatePropertyDescriptor::new_165(p_1) }
    }

    #[inline]
    pub unsafe fn castState_2(this: *mut Self) -> *mut PrivatePropertyDescriptor_PrivatePropertyDescriptorBuilder<2> {
        this as *mut PrivatePropertyDescriptor_PrivatePropertyDescriptorBuilder<2>
    }

    /// Defined below
    #[inline]
    pub unsafe fn setName(
        this: *mut Self,
        value: *const String16,
    ) -> *mut PrivatePropertyDescriptor_PrivatePropertyDescriptorBuilder<2> {
        PrivatePropertyDescriptor::setName((*this).m_result.op_arrow(), value);
        Self::castState_2(this)
    }
}

impl PrivatePropertyDescriptor_PrivatePropertyDescriptorBuilder<2> {
    #[inline]
    pub unsafe fn build(this: *mut Self) -> unique_ptr_PrivatePropertyDescriptor {
        unique_ptr_PrivatePropertyDescriptor::new(&raw mut (*this).m_result)
    }
}

impl PrivatePropertyDescriptor {
    #[inline]
    pub unsafe fn create() -> PrivatePropertyDescriptor_PrivatePropertyDescriptorBuilder<0> {
        PrivatePropertyDescriptor_PrivatePropertyDescriptorBuilder::<0>::new()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallArgument_vtable {
    pub AppendSerialized: unsafe fn(*const CallArgument, *mut vector_JsType),
    pub destroy: unsafe fn(*mut CallArgument),
    pub delete: unsafe fn(*mut CallArgument),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallArgument {
    pub base: ProtocolObject<CallArgument>,
    pub m_value: unique_ptr_Value,
    pub m_unserializableValue: __Cr_optional_695cf<String16, __optional_move_base_String16_0>,
    pub m_objectId: __Cr_optional_695cf<String16, __optional_move_base_String16_0>,
}

pub static CallArgument_VTABLE: rt::Const<(rt::VTable<CallArgument_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CallArgument_vtable {
        AppendSerialized: CallArgument::AppendSerialized,
        destroy: CallArgument::dtor,
        delete: |p0| unsafe {
            CallArgument::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
    },
},));

impl CallArgument {
    #[inline]
    pub unsafe fn hasValue(this: *mut Self) -> bool { (*this).m_value.to_bool() }

    #[inline]
    pub unsafe fn getValue(this: *mut Self, defaultValue: *mut Value) -> *mut Value {
        if (*this).m_value.to_bool() { (*this).m_value.get() } else { defaultValue }
    }

    #[inline]
    pub unsafe fn hasUnserializableValue(this: *mut Self) -> bool {
        __Cr_optional_695cf::<String16, __optional_move_base_String16_0>::__Cr_to_bool_const_a5a8d(
            &raw const (*this).m_unserializableValue,
        )
    }

    #[inline]
    pub unsafe fn getUnserializableValue(ret: *mut String16, this: *const Self, defaultValue: *const String16) {
        __Cr_optional_695cf::<String16, __optional_move_base_String16_0>::value_or_String16_ref(
            ret,
            &raw const (*this).m_unserializableValue,
            defaultValue,
        );
    }

    #[inline]
    pub unsafe fn hasObjectId(this: *mut Self) -> bool {
        __Cr_optional_695cf::<String16, __optional_move_base_String16_0>::__Cr_to_bool_const_a5a8d(
            &raw const (*this).m_objectId,
        )
    }

    #[inline]
    pub unsafe fn getObjectId(ret: *mut String16, this: *const Self, defaultValue: *const String16) {
        __Cr_optional_695cf::<String16, __optional_move_base_String16_0>::value_or_String16_ref(
            ret,
            &raw const (*this).m_objectId,
            defaultValue,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExecutionContextDescription_vtable {
    pub AppendSerialized: unsafe fn(*const ExecutionContextDescription, *mut vector_JsType),
    pub destroy: unsafe fn(*mut ExecutionContextDescription),
    pub delete: unsafe fn(*mut ExecutionContextDescription),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExecutionContextDescription {
    pub base: ProtocolObject<ExecutionContextDescription>,
    pub m_id: i32,
    pub m_origin: String16,
    pub m_name: String16,
    pub m_uniqueId: String16,
    pub m_auxData: unique_ptr_DictionaryValue,
}

pub static ExecutionContextDescription_VTABLE: rt::Const<(rt::VTable<ExecutionContextDescription_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ExecutionContextDescription_vtable {
            AppendSerialized: ExecutionContextDescription::AppendSerialized,
            destroy: ExecutionContextDescription::dtor,
            delete: |p0| unsafe {
                ExecutionContextDescription::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExecutionContextDescription_ExecutionContextDescriptionBuilder<const STATE: i32> {
    pub m_result: unique_ptr_ExecutionContextDescription,
}

impl rt::Destroy for ExecutionContextDescription_ExecutionContextDescriptionBuilder<0> {
    #[inline(always)]
    unsafe fn destroy(this: *mut ExecutionContextDescription_ExecutionContextDescriptionBuilder<0>) {
        ExecutionContextDescription_ExecutionContextDescriptionBuilder::<0>::dtor(this)
    }
}

impl ExecutionContextDescription_ExecutionContextDescriptionBuilder<0> {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        unique_ptr_ExecutionContextDescription::__Cr_dtor_7e8cc(&raw mut (*this).m_result);
    }

    #[inline]
    pub unsafe fn new() -> Self {
        let p_1 = rt::operator_new(size_of::<ExecutionContextDescription>()) as *mut ExecutionContextDescription;
        ExecutionContextDescription::ctor(p_1);
        Self { m_result: unique_ptr_ExecutionContextDescription::new_165(p_1) }
    }

    /// Defined below
    #[inline]
    pub unsafe fn setId(
        this: *mut Self,
        value: i32,
    ) -> *mut ExecutionContextDescription_ExecutionContextDescriptionBuilder<2> {
        ExecutionContextDescription::setId((*this).m_result.op_arrow(), value);
        Self::castState::<2>(this)
    }
}

impl ExecutionContextDescription_ExecutionContextDescriptionBuilder<30> {
    #[inline]
    pub unsafe fn build(this: *mut Self) -> unique_ptr_ExecutionContextDescription {
        unique_ptr_ExecutionContextDescription::new(&raw mut (*this).m_result)
    }
}

impl<const STATE: i32> ExecutionContextDescription_ExecutionContextDescriptionBuilder<STATE> {
    #[inline]
    pub unsafe fn castState<const N: i32>(
        this: *mut Self,
    ) -> *mut ExecutionContextDescription_ExecutionContextDescriptionBuilder<N> {
        this as *mut ExecutionContextDescription_ExecutionContextDescriptionBuilder<N>
    }
}

impl ExecutionContextDescription {
    #[inline]
    pub unsafe fn create() -> ExecutionContextDescription_ExecutionContextDescriptionBuilder<0> {
        ExecutionContextDescription_ExecutionContextDescriptionBuilder::<0>::new()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExceptionDetails_vtable {
    pub AppendSerialized: unsafe fn(*const ExceptionDetails, *mut vector_JsType),
    pub destroy: unsafe fn(*mut ExceptionDetails),
    pub delete: unsafe fn(*mut ExceptionDetails),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExceptionDetails {
    pub base: ProtocolObject<ExceptionDetails>,
    pub m_exceptionId: i32,
    pub m_text: String16,
    pub m_lineNumber: i32,
    pub m_columnNumber: i32,
    pub m_scriptId: __Cr_optional_695cf<String16, __optional_move_base_String16_0>,
    pub m_url: __Cr_optional_695cf<String16, __optional_move_base_String16_0>,
    pub m_stackTrace: __Cr_unique_ptr_StackTrace_d8333,
    pub m_exception: __Cr_unique_ptr_RemoteObject_46b3c,
    pub m_executionContextId: __Cr_optional_15d95<i32>,
    pub m_exceptionMetaData: unique_ptr_DictionaryValue,
}

pub static ExceptionDetails_VTABLE: rt::Const<(rt::VTable<ExceptionDetails_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ExceptionDetails_vtable {
        AppendSerialized: ExceptionDetails::AppendSerialized,
        destroy: ExceptionDetails::dtor,
        delete: |p0| unsafe {
            ExceptionDetails::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExceptionDetails_ExceptionDetailsBuilder<const STATE: i32> {
    pub m_result: unique_ptr_ExceptionDetails,
}

impl rt::Destroy for ExceptionDetails_ExceptionDetailsBuilder<0> {
    #[inline(always)]
    unsafe fn destroy(this: *mut ExceptionDetails_ExceptionDetailsBuilder<0>) {
        ExceptionDetails_ExceptionDetailsBuilder::<0>::dtor(this)
    }
}

impl ExceptionDetails_ExceptionDetailsBuilder<0> {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { unique_ptr_ExceptionDetails::__Cr_dtor_19824(&raw mut (*this).m_result); }

    #[inline]
    pub unsafe fn new() -> Self {
        let p_1 = rt::operator_new(size_of::<ExceptionDetails>()) as *mut ExceptionDetails;
        ExceptionDetails::ctor(p_1);
        Self { m_result: unique_ptr_ExceptionDetails::new_165(p_1) }
    }

    /// Defined below
    #[inline]
    pub unsafe fn setExceptionId(this: *mut Self, value: i32) -> *mut ExceptionDetails_ExceptionDetailsBuilder<2> {
        ExceptionDetails::setExceptionId((*this).m_result.op_arrow(), value);
        Self::castState::<2>(this)
    }
}

impl ExceptionDetails_ExceptionDetailsBuilder<30> {
    #[inline]
    pub unsafe fn build(this: *mut Self) -> unique_ptr_ExceptionDetails {
        unique_ptr_ExceptionDetails::new(&raw mut (*this).m_result)
    }
}

impl<const STATE: i32> ExceptionDetails_ExceptionDetailsBuilder<STATE> {
    #[inline]
    pub unsafe fn castState<const N: i32>(this: *mut Self) -> *mut ExceptionDetails_ExceptionDetailsBuilder<N> {
        this as *mut ExceptionDetails_ExceptionDetailsBuilder<N>
    }
}

impl ExceptionDetails {
    #[inline]
    pub unsafe fn create() -> ExceptionDetails_ExceptionDetailsBuilder<0> {
        ExceptionDetails_ExceptionDetailsBuilder::<0>::new()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallFrame_vtable {
    pub AppendSerialized: unsafe fn(*const CallFrame, *mut vector_JsType),
    pub destroy: unsafe fn(*mut CallFrame),
    pub delete: unsafe fn(*mut CallFrame),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallFrame {
    pub base: ProtocolObject<CallFrame>,
    pub m_functionName: String16,
    pub m_scriptId: String16,
    pub m_url: String16,
    pub m_lineNumber: i32,
    pub m_columnNumber: i32,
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallFrame_CallFrameBuilder<const STATE: i32> {
    pub m_result: __Cr_unique_ptr_CallFrame_2b440,
}

impl rt::Destroy for CallFrame_CallFrameBuilder<0> {
    #[inline(always)]
    unsafe fn destroy(this: *mut CallFrame_CallFrameBuilder<0>) { CallFrame_CallFrameBuilder::<0>::dtor(this) }
}

impl CallFrame_CallFrameBuilder<0> {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_unique_ptr_CallFrame_2b440::__Cr_dtor_de40d(&raw mut (*this).m_result); }

    #[inline]
    pub unsafe fn new() -> Self {
        let p_1 = rt::operator_new(size_of::<CallFrame>()) as *mut CallFrame;
        CallFrame::ctor(p_1);
        Self { m_result: __Cr_unique_ptr_CallFrame_2b440::new_165(p_1) }
    }

    /// Defined below
    #[inline]
    pub unsafe fn setFunctionName(this: *mut Self, value: *const String16) -> *mut CallFrame_CallFrameBuilder<2> {
        CallFrame::setFunctionName((*this).m_result.op_arrow(), value);
        Self::castState::<2>(this)
    }
}

impl CallFrame_CallFrameBuilder<62> {
    #[inline]
    pub unsafe fn build(this: *mut Self) -> __Cr_unique_ptr_CallFrame_2b440 {
        __Cr_unique_ptr_CallFrame_2b440::new(&raw mut (*this).m_result)
    }
}

impl<const STATE: i32> CallFrame_CallFrameBuilder<STATE> {
    #[inline]
    pub unsafe fn castState<const N: i32>(this: *mut Self) -> *mut CallFrame_CallFrameBuilder<N> {
        this as *mut CallFrame_CallFrameBuilder<N>
    }
}

impl CallFrame {
    #[inline]
    pub unsafe fn create() -> CallFrame_CallFrameBuilder<0> { CallFrame_CallFrameBuilder::<0>::new() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StackTrace_vtable {
    pub AppendSerialized: unsafe fn(*const StackTrace, *mut vector_JsType),
    pub destroy: unsafe fn(*mut StackTrace),
    pub delete: unsafe fn(*mut StackTrace),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StackTrace {
    pub base_ProtocolObject_StackTrace: ProtocolObject<StackTrace>,
    pub base_StackTrace: crate::gen_::include::inspector::Runtime::StackTrace,
    pub m_description: __Cr_optional_695cf<String16, __optional_move_base_String16_0>,
    pub m_callFrames: __Cr_unique_ptr_vector_unique_ptr_CallFrame_eda78,
    pub m_parent: __Cr_unique_ptr_StackTrace_d8333,
    pub m_parentId: __Cr_unique_ptr_StackTraceId_8b5b0,
}

pub static StackTrace_VTABLE: rt::Const<(
    rt::VTable<StackTrace_vtable>,
    rt::VTable<crate::gen_::include::inspector::Runtime::StackTrace_vtable>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: StackTrace_vtable {
            AppendSerialized: StackTrace::AppendSerialized,
            destroy: StackTrace::dtor,
            delete: |p0| unsafe {
                StackTrace::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(StackTrace, base_StackTrace) as isize),
        type_info: std::ptr::null(),
        slots: crate::gen_::include::inspector::Runtime::StackTrace_vtable {
            AppendSerialized: |p0, p1| unsafe {
                StackTrace::AppendSerialized(
                    (p0 as *const u8).sub(offset_of!(StackTrace, base_StackTrace)) as *const StackTrace,
                    p1,
                )
            },
            destroy: |p0| unsafe {
                StackTrace::dtor((p0 as *mut u8).sub(offset_of!(StackTrace, base_StackTrace)) as *mut StackTrace)
            },
            delete: |p0| unsafe {
                StackTrace::dtor((p0 as *mut u8).sub(offset_of!(StackTrace, base_StackTrace)) as *mut StackTrace);
                rt::operator_delete((p0 as *mut u8).sub(offset_of!(StackTrace, base_StackTrace)) as *mut rt::c_void);
            },
        },
    },
));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StackTrace_StackTraceBuilder<const STATE: i32> {
    pub m_result: __Cr_unique_ptr_StackTrace_d8333,
}

impl rt::Destroy for StackTrace_StackTraceBuilder<0> {
    #[inline(always)]
    unsafe fn destroy(this: *mut StackTrace_StackTraceBuilder<0>) { StackTrace_StackTraceBuilder::<0>::dtor(this) }
}

impl StackTrace_StackTraceBuilder<0> {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __Cr_unique_ptr_StackTrace_d8333::__Cr_dtor_c664c(&raw mut (*this).m_result);
    }

    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            m_result: __Cr_unique_ptr_StackTrace_d8333::new_165(rt::new_at(
                rt::operator_new(size_of::<StackTrace>()) as *mut StackTrace,
                StackTrace::new(),
            )),
        }
    }

    #[inline]
    pub unsafe fn castState_2(this: *mut Self) -> *mut StackTrace_StackTraceBuilder<2> {
        this as *mut StackTrace_StackTraceBuilder<2>
    }

    /// Defined below
    #[inline]
    pub unsafe fn setCallFrames(
        this: *mut Self,
        mut value: __Cr_unique_ptr_vector_unique_ptr_CallFrame_eda78,
    ) -> *mut StackTrace_StackTraceBuilder<2> {
        let _value = rt::guard(&raw mut value);
        StackTrace::setCallFrames(
            (*this).m_result.op_arrow(),
            __Cr_unique_ptr_vector_unique_ptr_CallFrame_eda78::new(&raw mut value),
        );
        Self::castState_2(this)
    }
}

impl StackTrace_StackTraceBuilder<2> {
    #[inline]
    pub unsafe fn build(this: *mut Self) -> __Cr_unique_ptr_StackTrace_d8333 {
        __Cr_unique_ptr_StackTrace_d8333::new(&raw mut (*this).m_result)
    }
}

impl StackTrace {
    #[inline]
    pub unsafe fn create() -> StackTrace_StackTraceBuilder<0> { StackTrace_StackTraceBuilder::<0>::new() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StackTraceId_vtable {
    pub AppendSerialized: unsafe fn(*const StackTraceId, *mut vector_JsType),
    pub destroy: unsafe fn(*mut StackTraceId),
    pub delete: unsafe fn(*mut StackTraceId),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StackTraceId {
    pub base_ProtocolObject_StackTraceId: ProtocolObject<StackTraceId>,
    pub base_StackTraceId: crate::gen_::include::inspector::Runtime::StackTraceId,
    pub m_id: String16,
    pub m_debuggerId: __Cr_optional_695cf<String16, __optional_move_base_String16_0>,
}

pub static StackTraceId_VTABLE: rt::Const<(
    rt::VTable<StackTraceId_vtable>,
    rt::VTable<crate::gen_::include::inspector::Runtime::StackTraceId_vtable>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: StackTraceId_vtable {
            AppendSerialized: StackTraceId::AppendSerialized,
            destroy: StackTraceId::dtor,
            delete: |p0| unsafe {
                StackTraceId::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(StackTraceId, base_StackTraceId) as isize),
        type_info: std::ptr::null(),
        slots: crate::gen_::include::inspector::Runtime::StackTraceId_vtable {
            AppendSerialized: |p0, p1| unsafe {
                StackTraceId::AppendSerialized(
                    (p0 as *const u8).sub(offset_of!(StackTraceId, base_StackTraceId)) as *const StackTraceId,
                    p1,
                )
            },
            destroy: |p0| unsafe {
                StackTraceId::dtor((p0 as *mut u8).sub(offset_of!(StackTraceId, base_StackTraceId)) as *mut StackTraceId)
            },
            delete: |p0| unsafe {
                StackTraceId::dtor(
                    (p0 as *mut u8).sub(offset_of!(StackTraceId, base_StackTraceId)) as *mut StackTraceId
                );
                rt::operator_delete((p0 as *mut u8).sub(offset_of!(StackTraceId, base_StackTraceId)) as *mut rt::c_void);
            },
        },
    },
));

impl StackTraceId {
    #[inline]
    pub unsafe fn getId(ret: *mut String16, this: *mut Self) {
        String16::v8_inspector_ctor_String16_ref_58ce5(ret, &raw const (*this).m_id);
    }

    #[inline]
    pub unsafe fn hasDebuggerId(this: *mut Self) -> bool {
        __Cr_optional_695cf::<String16, __optional_move_base_String16_0>::__Cr_to_bool_const_a5a8d(
            &raw const (*this).m_debuggerId,
        )
    }

    #[inline]
    pub unsafe fn getDebuggerId(ret: *mut String16, this: *const Self, defaultValue: *const String16) {
        __Cr_optional_695cf::<String16, __optional_move_base_String16_0>::value_or_String16_ref(
            ret,
            &raw const (*this).m_debuggerId,
            defaultValue,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StackTraceId_StackTraceIdBuilder<const STATE: i32> {
    pub m_result: __Cr_unique_ptr_StackTraceId_8b5b0,
}

impl rt::Destroy for StackTraceId_StackTraceIdBuilder<0> {
    #[inline(always)]
    unsafe fn destroy(this: *mut StackTraceId_StackTraceIdBuilder<0>) {
        StackTraceId_StackTraceIdBuilder::<0>::dtor(this)
    }
}

impl StackTraceId_StackTraceIdBuilder<0> {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __Cr_unique_ptr_StackTraceId_8b5b0::__Cr_dtor_92a94(&raw mut (*this).m_result);
    }

    #[inline]
    pub unsafe fn new() -> Self {
        let p_1 = rt::operator_new(size_of::<StackTraceId>()) as *mut StackTraceId;
        StackTraceId::ctor(p_1);
        Self { m_result: __Cr_unique_ptr_StackTraceId_8b5b0::new_165(p_1) }
    }

    #[inline]
    pub unsafe fn castState_2(this: *mut Self) -> *mut StackTraceId_StackTraceIdBuilder<2> {
        this as *mut StackTraceId_StackTraceIdBuilder<2>
    }

    /// Defined below
    #[inline]
    pub unsafe fn setId(this: *mut Self, value: *const String16) -> *mut StackTraceId_StackTraceIdBuilder<2> {
        StackTraceId::setId((*this).m_result.op_arrow(), value);
        Self::castState_2(this)
    }
}

impl StackTraceId_StackTraceIdBuilder<2> {
    #[inline]
    pub unsafe fn build(this: *mut Self) -> __Cr_unique_ptr_StackTraceId_8b5b0 {
        __Cr_unique_ptr_StackTraceId_8b5b0::new(&raw mut (*this).m_result)
    }

    /// Defined below
    #[inline]
    pub unsafe fn setDebuggerId(this: *mut Self, value: *const String16) -> *mut Self {
        StackTraceId::setDebuggerId((*this).m_result.op_arrow(), value);
        this
    }
}

impl StackTraceId {
    #[inline]
    pub unsafe fn create() -> StackTraceId_StackTraceIdBuilder<0> { StackTraceId_StackTraceIdBuilder::<0>::new() }
}

impl SerializationOptions {
    /// Defined below
    /// ------------- Type and builder method definitions.
    ///
    /// These methods separate from the type declaration because of
    /// https://github.com/llvm/llvm-project/issues/59966. The DevTools protocol has
    /// mutually recursive types, so we cannot simply reorder the types.
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.base.vptr = &raw const SerializationOptions_VTABLE.0.0.slots as *const rt::Table;
        unique_ptr_DictionaryValue::__Cr_dtor_711f2(&raw mut (*this).m_additionalParameters);
        String16::dtor(&raw mut (*this).m_serialization);
        ProtocolObject::<Self>::v8_crdtp_dtor_6239a(this as *mut ProtocolObject<Self>);
    }

    /// Defined below
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        *(this as *mut ProtocolObject<Self>) = ProtocolObject::<Self>::v8_crdtp_new_e177e();
        (*this).base.base.vptr = &raw const SerializationOptions_VTABLE.0.0.slots as *const rt::Table;
        String16::ctor(&raw mut (*this).m_serialization);
        (*this).m_maxDepth = __Cr_optional_15d95::<i32>::__Cr_new_fc009();
        (*this).m_additionalParameters = unique_ptr_DictionaryValue::new_157();
    }
}

impl DeepSerializedValue {
    /// Defined below
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.base.vptr = &raw const DeepSerializedValue_VTABLE.0.0.slots as *const rt::Table;
        __Cr_optional_695cf::<String16, __optional_move_base_String16_0>::__Cr_dtor_62a34(&raw mut (*this).m_objectId);
        unique_ptr_Value::__Cr_dtor_4d067(&raw mut (*this).m_value);
        String16::dtor(&raw mut (*this).m_type);
        ProtocolObject::<Self>::v8_crdtp_dtor_2c09e(this as *mut ProtocolObject<Self>);
    }

    /// Defined below
    #[inline]
    pub unsafe fn setType(this: *mut Self, value: *const String16) {
        String16::v8_inspector_op_assign_String16_ref_1bcf5(&raw mut (*this).m_type, value);
    }

    /// Defined below
    #[inline]
    pub unsafe fn setValue(this: *mut Self, mut value: unique_ptr_Value) {
        let _value = rt::guard(&raw mut value);
        unique_ptr_Value::op_assign_unique_ptr_Value_ref(&raw mut (*this).m_value, &raw mut value);
    }

    /// Defined below
    #[inline]
    pub unsafe fn setWeakLocalObjectReference(this: *mut Self, value: i32) {
        (*this).m_weakLocalObjectReference = __Cr_optional_15d95::<i32>::__Cr_new_T_389_124fd(value);
    }

    /// Defined below
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        *(this as *mut ProtocolObject<Self>) = ProtocolObject::<Self>::v8_crdtp_new_824a1();
        (*this).base.base.vptr = &raw const DeepSerializedValue_VTABLE.0.0.slots as *const rt::Table;
        String16::ctor(&raw mut (*this).m_type);
        (*this).m_value = unique_ptr_Value::new_157();
        (*this).m_objectId = __Cr_optional_695cf::<String16, __optional_move_base_String16_0>::__Cr_new_5e35f();
        (*this).m_weakLocalObjectReference = __Cr_optional_15d95::<i32>::__Cr_new_fc009();
    }
}

impl RemoteObject {
    /// Defined below
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base_ProtocolObject_RemoteObject.base.vptr =
            &raw const RemoteObject_VTABLE.0.0.slots as *const rt::Table;
        (*this).base_RemoteObject.base.vptr = &raw const RemoteObject_VTABLE.0.1.slots as *const rt::Table;
        unique_ptr_CustomPreview::__Cr_dtor_a51e8(&raw mut (*this).m_customPreview);
        unique_ptr_ObjectPreview::__Cr_dtor_f5c74(&raw mut (*this).m_preview);
        __Cr_optional_695cf::<String16, __optional_move_base_String16_0>::__Cr_dtor_62a34(&raw mut (*this).m_objectId);
        __Cr_unique_ptr_DeepSerializedValue_2f7ec::__Cr_dtor_2867c(&raw mut (*this).m_deepSerializedValue);
        __Cr_optional_695cf::<String16, __optional_move_base_String16_0>::__Cr_dtor_62a34(
            &raw mut (*this).m_description,
        );
        __Cr_optional_695cf::<String16, __optional_move_base_String16_0>::__Cr_dtor_62a34(
            &raw mut (*this).m_unserializableValue,
        );
        unique_ptr_Value::__Cr_dtor_4d067(&raw mut (*this).m_value);
        __Cr_optional_695cf::<String16, __optional_move_base_String16_0>::__Cr_dtor_62a34(&raw mut (*this).m_className);
        __Cr_optional_695cf::<String16, __optional_move_base_String16_0>::__Cr_dtor_62a34(&raw mut (*this).m_subtype);
        String16::dtor(&raw mut (*this).m_type);
        crate::gen_::include::inspector::Runtime::RemoteObject::dtor(&raw mut (*this).base_RemoteObject);
        ProtocolObject::<Self>::v8_crdtp_dtor_bc044(this as *mut ProtocolObject<Self>);
    }

    /// Defined below
    #[inline]
    pub unsafe fn setType(this: *mut Self, value: *const String16) {
        String16::v8_inspector_op_assign_String16_ref_1bcf5(&raw mut (*this).m_type, value);
    }

    /// Defined below
    #[inline]
    pub unsafe fn setSubtype(this: *mut Self, value: *const String16) {
        __Cr_optional_695cf::<String16, __optional_move_base_String16_0>::__Cr_op_assign_String16_ref_0_String16_ref_444_cf981(&raw mut (*this).m_subtype, value);
    }

    /// Defined below
    #[inline]
    pub unsafe fn setClassName(this: *mut Self, value: *const String16) {
        __Cr_optional_695cf::<String16, __optional_move_base_String16_0>::__Cr_op_assign_String16_ref_0_String16_ref_444_cf981(&raw mut (*this).m_className, value);
    }

    /// Defined below
    #[inline]
    pub unsafe fn setValue(this: *mut Self, mut value: unique_ptr_Value) {
        let _value = rt::guard(&raw mut value);
        unique_ptr_Value::op_assign_unique_ptr_Value_ref(&raw mut (*this).m_value, &raw mut value);
    }

    /// Defined below
    #[inline]
    pub unsafe fn setUnserializableValue(this: *mut Self, value: *const String16) {
        __Cr_optional_695cf::<String16, __optional_move_base_String16_0>::__Cr_op_assign_String16_ref_0_String16_ref_444_cf981(&raw mut (*this).m_unserializableValue, value);
    }

    /// Defined below
    #[inline]
    pub unsafe fn setDescription(this: *mut Self, value: *const String16) {
        __Cr_optional_695cf::<String16, __optional_move_base_String16_0>::__Cr_op_assign_String16_ref_0_String16_ref_444_cf981(&raw mut (*this).m_description, value);
    }

    /// Defined below
    #[inline]
    pub unsafe fn setDeepSerializedValue(this: *mut Self, mut value: __Cr_unique_ptr_DeepSerializedValue_2f7ec) {
        let _value = rt::guard(&raw mut value);
        __Cr_unique_ptr_DeepSerializedValue_2f7ec::op_assign_unique_ptr_DeepSerializedValue_ref(
            &raw mut (*this).m_deepSerializedValue,
            &raw mut value,
        );
    }

    /// Defined below
    #[inline]
    pub unsafe fn setObjectId(this: *mut Self, value: *const String16) {
        __Cr_optional_695cf::<String16, __optional_move_base_String16_0>::__Cr_op_assign_String16_ref_0_String16_ref_444_cf981(&raw mut (*this).m_objectId, value);
    }

    /// Defined below
    #[inline]
    pub unsafe fn setPreview(this: *mut Self, mut value: unique_ptr_ObjectPreview) {
        let _value = rt::guard(&raw mut value);
        unique_ptr_ObjectPreview::op_assign_unique_ptr_ObjectPreview_ref(&raw mut (*this).m_preview, &raw mut value);
    }

    /// Defined below
    #[inline]
    pub unsafe fn setCustomPreview(this: *mut Self, mut value: unique_ptr_CustomPreview) {
        let _value = rt::guard(&raw mut value);
        unique_ptr_CustomPreview::op_assign_unique_ptr_CustomPreview_ref(
            &raw mut (*this).m_customPreview,
            &raw mut value,
        );
    }

    /// Defined below
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        *(this as *mut ProtocolObject<Self>) = ProtocolObject::<Self>::v8_crdtp_new_85f00();
        (*this).base_RemoteObject = crate::gen_::include::inspector::Runtime::RemoteObject::new();
        (*this).base_ProtocolObject_RemoteObject.base.vptr =
            &raw const RemoteObject_VTABLE.0.0.slots as *const rt::Table;
        (*this).base_RemoteObject.base.vptr = &raw const RemoteObject_VTABLE.0.1.slots as *const rt::Table;
        String16::ctor(&raw mut (*this).m_type);
        (*this).m_subtype = __Cr_optional_695cf::<String16, __optional_move_base_String16_0>::__Cr_new_5e35f();
        (*this).m_className = __Cr_optional_695cf::<String16, __optional_move_base_String16_0>::__Cr_new_5e35f();
        (*this).m_value = unique_ptr_Value::new_157();
        (*this).m_unserializableValue =
            __Cr_optional_695cf::<String16, __optional_move_base_String16_0>::__Cr_new_5e35f();
        (*this).m_description = __Cr_optional_695cf::<String16, __optional_move_base_String16_0>::__Cr_new_5e35f();
        (*this).m_deepSerializedValue = __Cr_unique_ptr_DeepSerializedValue_2f7ec::new_157();
        (*this).m_objectId = __Cr_optional_695cf::<String16, __optional_move_base_String16_0>::__Cr_new_5e35f();
        (*this).m_preview = unique_ptr_ObjectPreview::new_157();
        (*this).m_customPreview = unique_ptr_CustomPreview::new_157();
    }
}

impl CustomPreview {
    /// Defined below
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.base.vptr = &raw const CustomPreview_VTABLE.0.0.slots as *const rt::Table;
        __Cr_optional_695cf::<String16, __optional_move_base_String16_0>::__Cr_dtor_62a34(
            &raw mut (*this).m_bodyGetterId,
        );
        String16::dtor(&raw mut (*this).m_header);
        ProtocolObject::<Self>::v8_crdtp_dtor_fc412(this as *mut ProtocolObject<Self>);
    }

    /// Defined below
    #[inline]
    pub unsafe fn setHeader(this: *mut Self, value: *const String16) {
        String16::v8_inspector_op_assign_String16_ref_1bcf5(&raw mut (*this).m_header, value);
    }

    /// Defined below
    #[inline]
    pub unsafe fn setBodyGetterId(this: *mut Self, value: *const String16) {
        __Cr_optional_695cf::<String16, __optional_move_base_String16_0>::__Cr_op_assign_String16_ref_0_String16_ref_444_cf981(&raw mut (*this).m_bodyGetterId, value);
    }

    /// Defined below
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        *(this as *mut ProtocolObject<Self>) = ProtocolObject::<Self>::v8_crdtp_new_dc40f();
        (*this).base.base.vptr = &raw const CustomPreview_VTABLE.0.0.slots as *const rt::Table;
        String16::ctor(&raw mut (*this).m_header);
        (*this).m_bodyGetterId = __Cr_optional_695cf::<String16, __optional_move_base_String16_0>::__Cr_new_5e35f();
    }
}

impl ObjectPreview {
    /// Defined below
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.base.vptr = &raw const ObjectPreview_VTABLE.0.0.slots as *const rt::Table;
        unique_ptr_vector_unique_ptr_EntryPreview::__Cr_dtor_1a527(&raw mut (*this).m_entries);
        unique_ptr_1129::__Cr_dtor_f7f9a(&raw mut (*this).m_properties);
        __Cr_optional_695cf::<String16, __optional_move_base_String16_0>::__Cr_dtor_62a34(
            &raw mut (*this).m_description,
        );
        __Cr_optional_695cf::<String16, __optional_move_base_String16_0>::__Cr_dtor_62a34(&raw mut (*this).m_subtype);
        String16::dtor(&raw mut (*this).m_type);
        ProtocolObject::<Self>::v8_crdtp_dtor_75474(this as *mut ProtocolObject<Self>);
    }

    /// Defined below
    #[inline]
    pub unsafe fn setType(this: *mut Self, value: *const String16) {
        String16::v8_inspector_op_assign_String16_ref_1bcf5(&raw mut (*this).m_type, value);
    }

    /// Defined below
    #[inline]
    pub unsafe fn setSubtype(this: *mut Self, value: *const String16) {
        __Cr_optional_695cf::<String16, __optional_move_base_String16_0>::__Cr_op_assign_String16_ref_0_String16_ref_444_cf981(&raw mut (*this).m_subtype, value);
    }

    /// Defined below
    #[inline]
    pub unsafe fn setDescription(this: *mut Self, value: *const String16) {
        __Cr_optional_695cf::<String16, __optional_move_base_String16_0>::__Cr_op_assign_String16_ref_0_String16_ref_444_cf981(&raw mut (*this).m_description, value);
    }

    /// Defined below
    #[inline]
    pub unsafe fn setOverflow(this: *mut Self, value: bool) { (*this).m_overflow = value; }

    /// Defined below
    #[inline]
    pub unsafe fn setProperties(this: *mut Self, mut value: unique_ptr_1129) {
        let _value = rt::guard(&raw mut value);
        unique_ptr_1129::op_assign_unique_ptr_1129_ref(&raw mut (*this).m_properties, &raw mut value);
    }

    /// Defined below
    #[inline]
    pub unsafe fn setEntries(this: *mut Self, mut value: unique_ptr_vector_unique_ptr_EntryPreview) {
        let _value = rt::guard(&raw mut value);
        unique_ptr_vector_unique_ptr_EntryPreview::op_assign_unique_ptr_vector_unique_ptr_EntryPreview_ref(
            &raw mut (*this).m_entries,
            &raw mut value,
        );
    }
}

impl ObjectPreview_ObjectPreviewBuilder<2> {
    /// Defined below
    #[inline]
    pub unsafe fn setDescription(this: *mut Self, value: *const String16) -> *mut Self {
        ObjectPreview::setDescription((*this).m_result.op_arrow(), value);
        this
    }

    /// Defined below
    #[inline]
    pub unsafe fn setOverflow(this: *mut Self, value: bool) -> *mut ObjectPreview_ObjectPreviewBuilder<6> {
        ObjectPreview::setOverflow((*this).m_result.op_arrow(), value);
        Self::castState::<6>(this)
    }
}

impl ObjectPreview_ObjectPreviewBuilder<6> {
    /// Defined below
    #[inline]
    pub unsafe fn setProperties(
        this: *mut Self,
        mut value: unique_ptr_1129,
    ) -> *mut ObjectPreview_ObjectPreviewBuilder<14> {
        let _value = rt::guard(&raw mut value);
        ObjectPreview::setProperties((*this).m_result.op_arrow(), unique_ptr_1129::new(&raw mut value));
        Self::castState::<14>(this)
    }
}

impl ObjectPreview {
    /// Defined below
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        *(this as *mut ProtocolObject<Self>) = ProtocolObject::<Self>::v8_crdtp_new_357e9();
        (*this).base.base.vptr = &raw const ObjectPreview_VTABLE.0.0.slots as *const rt::Table;
        String16::ctor(&raw mut (*this).m_type);
        (*this).m_subtype = __Cr_optional_695cf::<String16, __optional_move_base_String16_0>::__Cr_new_5e35f();
        (*this).m_description = __Cr_optional_695cf::<String16, __optional_move_base_String16_0>::__Cr_new_5e35f();
        (*this).m_properties = unique_ptr_1129::new_157();
        (*this).m_entries = unique_ptr_vector_unique_ptr_EntryPreview::new_157();
        (*this).m_overflow = false;
    }
}

impl PropertyPreview {
    /// Defined below
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.base.vptr = &raw const PropertyPreview_VTABLE.0.0.slots as *const rt::Table;
        __Cr_optional_695cf::<String16, __optional_move_base_String16_0>::__Cr_dtor_62a34(&raw mut (*this).m_subtype);
        unique_ptr_ObjectPreview::__Cr_dtor_f5c74(&raw mut (*this).m_valuePreview);
        __Cr_optional_695cf::<String16, __optional_move_base_String16_0>::__Cr_dtor_62a34(&raw mut (*this).m_value);
        String16::dtor(&raw mut (*this).m_type);
        String16::dtor(&raw mut (*this).m_name);
        ProtocolObject::<Self>::v8_crdtp_dtor_01b66(this as *mut ProtocolObject<Self>);
    }

    /// Defined below
    #[inline]
    pub unsafe fn setName(this: *mut Self, value: *const String16) {
        String16::v8_inspector_op_assign_String16_ref_1bcf5(&raw mut (*this).m_name, value);
    }

    /// Defined below
    #[inline]
    pub unsafe fn setType(this: *mut Self, value: *const String16) {
        String16::v8_inspector_op_assign_String16_ref_1bcf5(&raw mut (*this).m_type, value);
    }

    /// Defined below
    #[inline]
    pub unsafe fn setValue(this: *mut Self, value: *const String16) {
        __Cr_optional_695cf::<String16, __optional_move_base_String16_0>::__Cr_op_assign_String16_ref_0_String16_ref_444_cf981(&raw mut (*this).m_value, value);
    }

    /// Defined below
    #[inline]
    pub unsafe fn setValuePreview(this: *mut Self, mut value: unique_ptr_ObjectPreview) {
        let _value = rt::guard(&raw mut value);
        unique_ptr_ObjectPreview::op_assign_unique_ptr_ObjectPreview_ref(
            &raw mut (*this).m_valuePreview,
            &raw mut value,
        );
    }

    /// Defined below
    #[inline]
    pub unsafe fn setSubtype(this: *mut Self, value: *const String16) {
        __Cr_optional_695cf::<String16, __optional_move_base_String16_0>::__Cr_op_assign_String16_ref_0_String16_ref_444_cf981(&raw mut (*this).m_subtype, value);
    }
}

impl PropertyPreview_PropertyPreviewBuilder<2> {
    /// Defined below
    #[inline]
    pub unsafe fn setType(this: *mut Self, value: *const String16) -> *mut PropertyPreview_PropertyPreviewBuilder<6> {
        PropertyPreview::setType((*this).m_result.op_arrow(), value);
        Self::castState::<6>(this)
    }
}

impl PropertyPreview {
    /// Defined below
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        *(this as *mut ProtocolObject<Self>) = ProtocolObject::<Self>::v8_crdtp_new_69825();
        (*this).base.base.vptr = &raw const PropertyPreview_VTABLE.0.0.slots as *const rt::Table;
        String16::ctor(&raw mut (*this).m_name);
        String16::ctor(&raw mut (*this).m_type);
        (*this).m_value = __Cr_optional_695cf::<String16, __optional_move_base_String16_0>::__Cr_new_5e35f();
        (*this).m_valuePreview = unique_ptr_ObjectPreview::new_157();
        (*this).m_subtype = __Cr_optional_695cf::<String16, __optional_move_base_String16_0>::__Cr_new_5e35f();
    }
}

impl EntryPreview {
    /// Defined below
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.base.vptr = &raw const EntryPreview_VTABLE.0.0.slots as *const rt::Table;
        unique_ptr_ObjectPreview::__Cr_dtor_f5c74(&raw mut (*this).m_value);
        unique_ptr_ObjectPreview::__Cr_dtor_f5c74(&raw mut (*this).m_key);
        ProtocolObject::<Self>::v8_crdtp_dtor_5205a(this as *mut ProtocolObject<Self>);
    }

    /// Defined below
    #[inline]
    pub unsafe fn setKey(this: *mut Self, mut value: unique_ptr_ObjectPreview) {
        let _value = rt::guard(&raw mut value);
        unique_ptr_ObjectPreview::op_assign_unique_ptr_ObjectPreview_ref(&raw mut (*this).m_key, &raw mut value);
    }

    /// Defined below
    #[inline]
    pub unsafe fn setValue(this: *mut Self, mut value: unique_ptr_ObjectPreview) {
        let _value = rt::guard(&raw mut value);
        unique_ptr_ObjectPreview::op_assign_unique_ptr_ObjectPreview_ref(&raw mut (*this).m_value, &raw mut value);
    }

    /// Defined below
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self {
            base: ProtocolObject::<Self>::v8_crdtp_new_aa4b3(),
            m_key: unique_ptr_ObjectPreview::new_157(),
            m_value: unique_ptr_ObjectPreview::new_157(),
        };
        this.base.base.vptr = &raw const EntryPreview_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl PropertyDescriptor {
    /// Defined below
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.base.vptr = &raw const PropertyDescriptor_VTABLE.0.0.slots as *const rt::Table;
        __Cr_unique_ptr_RemoteObject_46b3c::__Cr_dtor_49d94(&raw mut (*this).m_symbol);
        __Cr_unique_ptr_RemoteObject_46b3c::__Cr_dtor_49d94(&raw mut (*this).m_set);
        __Cr_unique_ptr_RemoteObject_46b3c::__Cr_dtor_49d94(&raw mut (*this).m_get);
        __Cr_unique_ptr_RemoteObject_46b3c::__Cr_dtor_49d94(&raw mut (*this).m_value);
        String16::dtor(&raw mut (*this).m_name);
        ProtocolObject::<Self>::v8_crdtp_dtor_a3256(this as *mut ProtocolObject<Self>);
    }

    /// Defined below
    #[inline]
    pub unsafe fn setName(this: *mut Self, value: *const String16) {
        String16::v8_inspector_op_assign_String16_ref_1bcf5(&raw mut (*this).m_name, value);
    }

    /// Defined below
    #[inline]
    pub unsafe fn setValue(this: *mut Self, mut value: __Cr_unique_ptr_RemoteObject_46b3c) {
        let _value = rt::guard(&raw mut value);
        __Cr_unique_ptr_RemoteObject_46b3c::op_assign_unique_ptr_RemoteObject_ref(
            &raw mut (*this).m_value,
            &raw mut value,
        );
    }

    /// Defined below
    #[inline]
    pub unsafe fn setWritable(this: *mut Self, value: bool) {
        (*this).m_writable = __Cr_optional_15d95::<bool>::__Cr_new_T_389_124fd(value);
    }

    /// Defined below
    #[inline]
    pub unsafe fn setGet(this: *mut Self, mut value: __Cr_unique_ptr_RemoteObject_46b3c) {
        let _value = rt::guard(&raw mut value);
        __Cr_unique_ptr_RemoteObject_46b3c::op_assign_unique_ptr_RemoteObject_ref(
            &raw mut (*this).m_get,
            &raw mut value,
        );
    }

    /// Defined below
    #[inline]
    pub unsafe fn setSet(this: *mut Self, mut value: __Cr_unique_ptr_RemoteObject_46b3c) {
        let _value = rt::guard(&raw mut value);
        __Cr_unique_ptr_RemoteObject_46b3c::op_assign_unique_ptr_RemoteObject_ref(
            &raw mut (*this).m_set,
            &raw mut value,
        );
    }

    /// Defined below
    #[inline]
    pub unsafe fn setConfigurable(this: *mut Self, value: bool) { (*this).m_configurable = value; }

    /// Defined below
    #[inline]
    pub unsafe fn setEnumerable(this: *mut Self, value: bool) { (*this).m_enumerable = value; }

    /// Defined below
    #[inline]
    pub unsafe fn setWasThrown(this: *mut Self, value: bool) {
        (*this).m_wasThrown = __Cr_optional_15d95::<bool>::__Cr_new_T_389_124fd(value);
    }

    /// Defined below
    #[inline]
    pub unsafe fn setIsOwn(this: *mut Self, value: bool) {
        (*this).m_isOwn = __Cr_optional_15d95::<bool>::__Cr_new_T_389_124fd(value);
    }

    /// Defined below
    #[inline]
    pub unsafe fn setSymbol(this: *mut Self, mut value: __Cr_unique_ptr_RemoteObject_46b3c) {
        let _value = rt::guard(&raw mut value);
        __Cr_unique_ptr_RemoteObject_46b3c::op_assign_unique_ptr_RemoteObject_ref(
            &raw mut (*this).m_symbol,
            &raw mut value,
        );
    }
}

impl PropertyDescriptor_PropertyDescriptorBuilder<2> {
    /// Defined below
    #[inline]
    pub unsafe fn setConfigurable(
        this: *mut Self,
        value: bool,
    ) -> *mut PropertyDescriptor_PropertyDescriptorBuilder<6> {
        PropertyDescriptor::setConfigurable((*this).m_result.op_arrow(), value);
        Self::castState::<6>(this)
    }
}

impl PropertyDescriptor_PropertyDescriptorBuilder<6> {
    /// Defined below
    #[inline]
    pub unsafe fn setEnumerable(this: *mut Self, value: bool) -> *mut PropertyDescriptor_PropertyDescriptorBuilder<14> {
        PropertyDescriptor::setEnumerable((*this).m_result.op_arrow(), value);
        Self::castState::<14>(this)
    }
}

impl PropertyDescriptor {
    /// Defined below
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        *(this as *mut ProtocolObject<Self>) = ProtocolObject::<Self>::v8_crdtp_new_02efb();
        (*this).base.base.vptr = &raw const PropertyDescriptor_VTABLE.0.0.slots as *const rt::Table;
        String16::ctor(&raw mut (*this).m_name);
        (*this).m_value = __Cr_unique_ptr_RemoteObject_46b3c::new_157();
        (*this).m_writable = __Cr_optional_15d95::<bool>::__Cr_new_0dd15();
        (*this).m_get = __Cr_unique_ptr_RemoteObject_46b3c::new_157();
        (*this).m_set = __Cr_unique_ptr_RemoteObject_46b3c::new_157();
        (*this).m_wasThrown = __Cr_optional_15d95::<bool>::__Cr_new_0dd15();
        (*this).m_isOwn = __Cr_optional_15d95::<bool>::__Cr_new_0dd15();
        (*this).m_symbol = __Cr_unique_ptr_RemoteObject_46b3c::new_157();
        (*this).m_configurable = false;
        (*this).m_enumerable = false;
    }
}

impl InternalPropertyDescriptor {
    /// Defined below
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.base.vptr = &raw const InternalPropertyDescriptor_VTABLE.0.0.slots as *const rt::Table;
        __Cr_unique_ptr_RemoteObject_46b3c::__Cr_dtor_49d94(&raw mut (*this).m_value);
        String16::dtor(&raw mut (*this).m_name);
        ProtocolObject::<Self>::v8_crdtp_dtor_0f309(this as *mut ProtocolObject<Self>);
    }

    /// Defined below
    #[inline]
    pub unsafe fn setName(this: *mut Self, value: *const String16) {
        String16::v8_inspector_op_assign_String16_ref_1bcf5(&raw mut (*this).m_name, value);
    }

    /// Defined below
    #[inline]
    pub unsafe fn setValue(this: *mut Self, mut value: __Cr_unique_ptr_RemoteObject_46b3c) {
        let _value = rt::guard(&raw mut value);
        __Cr_unique_ptr_RemoteObject_46b3c::op_assign_unique_ptr_RemoteObject_ref(
            &raw mut (*this).m_value,
            &raw mut value,
        );
    }

    /// Defined below
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        *(this as *mut ProtocolObject<Self>) = ProtocolObject::<Self>::v8_crdtp_new_12ba3();
        (*this).base.base.vptr = &raw const InternalPropertyDescriptor_VTABLE.0.0.slots as *const rt::Table;
        String16::ctor(&raw mut (*this).m_name);
        (*this).m_value = __Cr_unique_ptr_RemoteObject_46b3c::new_157();
    }
}

impl PrivatePropertyDescriptor {
    /// Defined below
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.base.vptr = &raw const PrivatePropertyDescriptor_VTABLE.0.0.slots as *const rt::Table;
        __Cr_unique_ptr_RemoteObject_46b3c::__Cr_dtor_49d94(&raw mut (*this).m_set);
        __Cr_unique_ptr_RemoteObject_46b3c::__Cr_dtor_49d94(&raw mut (*this).m_get);
        __Cr_unique_ptr_RemoteObject_46b3c::__Cr_dtor_49d94(&raw mut (*this).m_value);
        String16::dtor(&raw mut (*this).m_name);
        ProtocolObject::<Self>::v8_crdtp_dtor_65312(this as *mut ProtocolObject<Self>);
    }

    /// Defined below
    #[inline]
    pub unsafe fn setName(this: *mut Self, value: *const String16) {
        String16::v8_inspector_op_assign_String16_ref_1bcf5(&raw mut (*this).m_name, value);
    }

    /// Defined below
    #[inline]
    pub unsafe fn setValue(this: *mut Self, mut value: __Cr_unique_ptr_RemoteObject_46b3c) {
        let _value = rt::guard(&raw mut value);
        __Cr_unique_ptr_RemoteObject_46b3c::op_assign_unique_ptr_RemoteObject_ref(
            &raw mut (*this).m_value,
            &raw mut value,
        );
    }

    /// Defined below
    #[inline]
    pub unsafe fn setGet(this: *mut Self, mut value: __Cr_unique_ptr_RemoteObject_46b3c) {
        let _value = rt::guard(&raw mut value);
        __Cr_unique_ptr_RemoteObject_46b3c::op_assign_unique_ptr_RemoteObject_ref(
            &raw mut (*this).m_get,
            &raw mut value,
        );
    }

    /// Defined below
    #[inline]
    pub unsafe fn setSet(this: *mut Self, mut value: __Cr_unique_ptr_RemoteObject_46b3c) {
        let _value = rt::guard(&raw mut value);
        __Cr_unique_ptr_RemoteObject_46b3c::op_assign_unique_ptr_RemoteObject_ref(
            &raw mut (*this).m_set,
            &raw mut value,
        );
    }

    /// Defined below
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        *(this as *mut ProtocolObject<Self>) = ProtocolObject::<Self>::v8_crdtp_new_30435();
        (*this).base.base.vptr = &raw const PrivatePropertyDescriptor_VTABLE.0.0.slots as *const rt::Table;
        String16::ctor(&raw mut (*this).m_name);
        (*this).m_value = __Cr_unique_ptr_RemoteObject_46b3c::new_157();
        (*this).m_get = __Cr_unique_ptr_RemoteObject_46b3c::new_157();
        (*this).m_set = __Cr_unique_ptr_RemoteObject_46b3c::new_157();
    }
}

impl CallArgument {
    /// Defined below
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.base.vptr = &raw const CallArgument_VTABLE.0.0.slots as *const rt::Table;
        __Cr_optional_695cf::<String16, __optional_move_base_String16_0>::__Cr_dtor_62a34(&raw mut (*this).m_objectId);
        __Cr_optional_695cf::<String16, __optional_move_base_String16_0>::__Cr_dtor_62a34(
            &raw mut (*this).m_unserializableValue,
        );
        unique_ptr_Value::__Cr_dtor_4d067(&raw mut (*this).m_value);
        ProtocolObject::<Self>::v8_crdtp_dtor_61a2b(this as *mut ProtocolObject<Self>);
    }

    /// Defined below
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self {
            base: ProtocolObject::<Self>::v8_crdtp_new_4de5b(),
            m_value: unique_ptr_Value::new_157(),
            m_unserializableValue: __Cr_optional_695cf::<String16, __optional_move_base_String16_0>::__Cr_new_5e35f(),
            m_objectId: __Cr_optional_695cf::<String16, __optional_move_base_String16_0>::__Cr_new_5e35f(),
        };
        this.base.base.vptr = &raw const CallArgument_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl ExecutionContextDescription {
    /// Defined below
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.base.vptr = &raw const ExecutionContextDescription_VTABLE.0.0.slots as *const rt::Table;
        unique_ptr_DictionaryValue::__Cr_dtor_711f2(&raw mut (*this).m_auxData);
        String16::dtor(&raw mut (*this).m_uniqueId);
        String16::dtor(&raw mut (*this).m_name);
        String16::dtor(&raw mut (*this).m_origin);
        ProtocolObject::<Self>::v8_crdtp_dtor_96130(this as *mut ProtocolObject<Self>);
    }

    /// Defined below
    #[inline]
    pub unsafe fn setId(this: *mut Self, value: i32) { (*this).m_id = value; }

    /// Defined below
    #[inline]
    pub unsafe fn setOrigin(this: *mut Self, value: *const String16) {
        String16::v8_inspector_op_assign_String16_ref_1bcf5(&raw mut (*this).m_origin, value);
    }

    /// Defined below
    #[inline]
    pub unsafe fn setName(this: *mut Self, value: *const String16) {
        String16::v8_inspector_op_assign_String16_ref_1bcf5(&raw mut (*this).m_name, value);
    }

    /// Defined below
    #[inline]
    pub unsafe fn setUniqueId(this: *mut Self, value: *const String16) {
        String16::v8_inspector_op_assign_String16_ref_1bcf5(&raw mut (*this).m_uniqueId, value);
    }

    /// Defined below
    #[inline]
    pub unsafe fn setAuxData(this: *mut Self, mut value: unique_ptr_DictionaryValue) {
        let _value = rt::guard(&raw mut value);
        unique_ptr_DictionaryValue::op_assign_unique_ptr_DictionaryValue_ref(
            &raw mut (*this).m_auxData,
            &raw mut value,
        );
    }
}

impl ExecutionContextDescription_ExecutionContextDescriptionBuilder<10> {
    /// Defined below
    #[inline]
    pub unsafe fn setOrigin(
        this: *mut Self,
        value: *const String16,
    ) -> *mut ExecutionContextDescription_ExecutionContextDescriptionBuilder<14> {
        ExecutionContextDescription::setOrigin((*this).m_result.op_arrow(), value);
        Self::castState::<14>(this)
    }
}

impl ExecutionContextDescription_ExecutionContextDescriptionBuilder<2> {
    /// Defined below
    #[inline]
    pub unsafe fn setName(
        this: *mut Self,
        value: *const String16,
    ) -> *mut ExecutionContextDescription_ExecutionContextDescriptionBuilder<10> {
        ExecutionContextDescription::setName((*this).m_result.op_arrow(), value);
        Self::castState::<10>(this)
    }
}

impl ExecutionContextDescription_ExecutionContextDescriptionBuilder<14> {
    /// Defined below
    #[inline]
    pub unsafe fn setUniqueId(
        this: *mut Self,
        value: *const String16,
    ) -> *mut ExecutionContextDescription_ExecutionContextDescriptionBuilder<30> {
        ExecutionContextDescription::setUniqueId((*this).m_result.op_arrow(), value);
        Self::castState::<30>(this)
    }
}

impl ExecutionContextDescription {
    /// Defined below
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        *(this as *mut ProtocolObject<Self>) = ProtocolObject::<Self>::v8_crdtp_new_f434b();
        (*this).base.base.vptr = &raw const ExecutionContextDescription_VTABLE.0.0.slots as *const rt::Table;
        String16::ctor(&raw mut (*this).m_origin);
        String16::ctor(&raw mut (*this).m_name);
        String16::ctor(&raw mut (*this).m_uniqueId);
        (*this).m_auxData = unique_ptr_DictionaryValue::new_157();
        (*this).m_id = 0;
    }
}

impl ExceptionDetails {
    /// Defined below
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.base.vptr = &raw const ExceptionDetails_VTABLE.0.0.slots as *const rt::Table;
        unique_ptr_DictionaryValue::__Cr_dtor_711f2(&raw mut (*this).m_exceptionMetaData);
        __Cr_unique_ptr_RemoteObject_46b3c::__Cr_dtor_49d94(&raw mut (*this).m_exception);
        __Cr_unique_ptr_StackTrace_d8333::__Cr_dtor_c664c(&raw mut (*this).m_stackTrace);
        __Cr_optional_695cf::<String16, __optional_move_base_String16_0>::__Cr_dtor_62a34(&raw mut (*this).m_url);
        __Cr_optional_695cf::<String16, __optional_move_base_String16_0>::__Cr_dtor_62a34(&raw mut (*this).m_scriptId);
        String16::dtor(&raw mut (*this).m_text);
        ProtocolObject::<Self>::v8_crdtp_dtor_5614c(this as *mut ProtocolObject<Self>);
    }

    /// Defined below
    #[inline]
    pub unsafe fn setExceptionId(this: *mut Self, value: i32) { (*this).m_exceptionId = value; }

    /// Defined below
    #[inline]
    pub unsafe fn setText(this: *mut Self, value: *const String16) {
        String16::v8_inspector_op_assign_String16_ref_1bcf5(&raw mut (*this).m_text, value);
    }

    /// Defined below
    #[inline]
    pub unsafe fn setLineNumber(this: *mut Self, value: i32) { (*this).m_lineNumber = value; }

    /// Defined below
    #[inline]
    pub unsafe fn setColumnNumber(this: *mut Self, value: i32) { (*this).m_columnNumber = value; }

    /// Defined below
    #[inline]
    pub unsafe fn setScriptId(this: *mut Self, value: *const String16) {
        __Cr_optional_695cf::<String16, __optional_move_base_String16_0>::__Cr_op_assign_String16_ref_0_String16_ref_444_cf981(&raw mut (*this).m_scriptId, value);
    }

    /// Defined below
    #[inline]
    pub unsafe fn setUrl(this: *mut Self, value: *const String16) {
        __Cr_optional_695cf::<String16, __optional_move_base_String16_0>::__Cr_op_assign_String16_ref_0_String16_ref_444_cf981(&raw mut (*this).m_url, value);
    }

    /// Defined below
    #[inline]
    pub unsafe fn setStackTrace(this: *mut Self, mut value: __Cr_unique_ptr_StackTrace_d8333) {
        let _value = rt::guard(&raw mut value);
        __Cr_unique_ptr_StackTrace_d8333::op_assign_unique_ptr_StackTrace_ref(
            &raw mut (*this).m_stackTrace,
            &raw mut value,
        );
    }

    /// Defined below
    #[inline]
    pub unsafe fn setException(this: *mut Self, mut value: __Cr_unique_ptr_RemoteObject_46b3c) {
        let _value = rt::guard(&raw mut value);
        __Cr_unique_ptr_RemoteObject_46b3c::op_assign_unique_ptr_RemoteObject_ref(
            &raw mut (*this).m_exception,
            &raw mut value,
        );
    }

    /// Defined below
    #[inline]
    pub unsafe fn setExecutionContextId(this: *mut Self, value: i32) {
        (*this).m_executionContextId = __Cr_optional_15d95::<i32>::__Cr_new_T_389_124fd(value);
    }

    /// Defined below
    #[inline]
    pub unsafe fn setExceptionMetaData(this: *mut Self, mut value: unique_ptr_DictionaryValue) {
        let _value = rt::guard(&raw mut value);
        unique_ptr_DictionaryValue::op_assign_unique_ptr_DictionaryValue_ref(
            &raw mut (*this).m_exceptionMetaData,
            &raw mut value,
        );
    }
}

impl ExceptionDetails_ExceptionDetailsBuilder<2> {
    /// Defined below
    #[inline]
    pub unsafe fn setText(this: *mut Self, value: *const String16) -> *mut ExceptionDetails_ExceptionDetailsBuilder<6> {
        ExceptionDetails::setText((*this).m_result.op_arrow(), value);
        Self::castState::<6>(this)
    }
}

impl ExceptionDetails_ExceptionDetailsBuilder<6> {
    /// Defined below
    #[inline]
    pub unsafe fn setLineNumber(this: *mut Self, value: i32) -> *mut ExceptionDetails_ExceptionDetailsBuilder<14> {
        ExceptionDetails::setLineNumber((*this).m_result.op_arrow(), value);
        Self::castState::<14>(this)
    }
}

impl ExceptionDetails_ExceptionDetailsBuilder<14> {
    /// Defined below
    #[inline]
    pub unsafe fn setColumnNumber(this: *mut Self, value: i32) -> *mut ExceptionDetails_ExceptionDetailsBuilder<30> {
        ExceptionDetails::setColumnNumber((*this).m_result.op_arrow(), value);
        Self::castState::<30>(this)
    }
}

impl ExceptionDetails {
    /// Defined below
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        *(this as *mut ProtocolObject<Self>) = ProtocolObject::<Self>::v8_crdtp_new_a1293();
        (*this).base.base.vptr = &raw const ExceptionDetails_VTABLE.0.0.slots as *const rt::Table;
        String16::ctor(&raw mut (*this).m_text);
        (*this).m_scriptId = __Cr_optional_695cf::<String16, __optional_move_base_String16_0>::__Cr_new_5e35f();
        (*this).m_url = __Cr_optional_695cf::<String16, __optional_move_base_String16_0>::__Cr_new_5e35f();
        (*this).m_stackTrace = __Cr_unique_ptr_StackTrace_d8333::new_157();
        (*this).m_exception = __Cr_unique_ptr_RemoteObject_46b3c::new_157();
        (*this).m_executionContextId = __Cr_optional_15d95::<i32>::__Cr_new_fc009();
        (*this).m_exceptionMetaData = unique_ptr_DictionaryValue::new_157();
        (*this).m_exceptionId = 0;
        (*this).m_lineNumber = 0;
        (*this).m_columnNumber = 0;
    }
}

impl CallFrame {
    /// Defined below
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.base.vptr = &raw const CallFrame_VTABLE.0.0.slots as *const rt::Table;
        String16::dtor(&raw mut (*this).m_url);
        String16::dtor(&raw mut (*this).m_scriptId);
        String16::dtor(&raw mut (*this).m_functionName);
        ProtocolObject::<Self>::v8_crdtp_dtor_1a9c0(this as *mut ProtocolObject<Self>);
    }

    /// Defined below
    #[inline]
    pub unsafe fn setFunctionName(this: *mut Self, value: *const String16) {
        String16::v8_inspector_op_assign_String16_ref_1bcf5(&raw mut (*this).m_functionName, value);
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
    pub unsafe fn setLineNumber(this: *mut Self, value: i32) { (*this).m_lineNumber = value; }

    /// Defined below
    #[inline]
    pub unsafe fn setColumnNumber(this: *mut Self, value: i32) { (*this).m_columnNumber = value; }
}

impl CallFrame_CallFrameBuilder<2> {
    /// Defined below
    #[inline]
    pub unsafe fn setScriptId(this: *mut Self, value: *const String16) -> *mut CallFrame_CallFrameBuilder<6> {
        CallFrame::setScriptId((*this).m_result.op_arrow(), value);
        Self::castState::<6>(this)
    }
}

impl CallFrame_CallFrameBuilder<6> {
    /// Defined below
    #[inline]
    pub unsafe fn setUrl(this: *mut Self, value: *const String16) -> *mut CallFrame_CallFrameBuilder<14> {
        CallFrame::setUrl((*this).m_result.op_arrow(), value);
        Self::castState::<14>(this)
    }
}

impl CallFrame_CallFrameBuilder<14> {
    /// Defined below
    #[inline]
    pub unsafe fn setLineNumber(this: *mut Self, value: i32) -> *mut CallFrame_CallFrameBuilder<30> {
        CallFrame::setLineNumber((*this).m_result.op_arrow(), value);
        Self::castState::<30>(this)
    }
}

impl CallFrame_CallFrameBuilder<30> {
    /// Defined below
    #[inline]
    pub unsafe fn setColumnNumber(this: *mut Self, value: i32) -> *mut CallFrame_CallFrameBuilder<62> {
        CallFrame::setColumnNumber((*this).m_result.op_arrow(), value);
        Self::castState::<62>(this)
    }
}

impl CallFrame {
    /// Defined below
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        *(this as *mut ProtocolObject<Self>) = ProtocolObject::<Self>::v8_crdtp_new_a411d();
        (*this).base.base.vptr = &raw const CallFrame_VTABLE.0.0.slots as *const rt::Table;
        String16::ctor(&raw mut (*this).m_functionName);
        String16::ctor(&raw mut (*this).m_scriptId);
        String16::ctor(&raw mut (*this).m_url);
        (*this).m_lineNumber = 0;
        (*this).m_columnNumber = 0;
    }
}

impl StackTrace {
    /// Defined below
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base_ProtocolObject_StackTrace.base.vptr = &raw const StackTrace_VTABLE.0.0.slots as *const rt::Table;
        (*this).base_StackTrace.base.vptr = &raw const StackTrace_VTABLE.0.1.slots as *const rt::Table;
        __Cr_unique_ptr_StackTraceId_8b5b0::__Cr_dtor_92a94(&raw mut (*this).m_parentId);
        __Cr_unique_ptr_StackTrace_d8333::__Cr_dtor_c664c(&raw mut (*this).m_parent);
        __Cr_unique_ptr_vector_unique_ptr_CallFrame_eda78::__Cr_dtor_37ad4(&raw mut (*this).m_callFrames);
        __Cr_optional_695cf::<String16, __optional_move_base_String16_0>::__Cr_dtor_62a34(
            &raw mut (*this).m_description,
        );
        crate::gen_::include::inspector::Runtime::StackTrace::dtor(&raw mut (*this).base_StackTrace);
        ProtocolObject::<Self>::v8_crdtp_dtor_89f6e(this as *mut ProtocolObject<Self>);
    }

    /// Defined below
    #[inline]
    pub unsafe fn setDescription(this: *mut Self, value: *const String16) {
        __Cr_optional_695cf::<String16, __optional_move_base_String16_0>::__Cr_op_assign_String16_ref_0_String16_ref_444_cf981(&raw mut (*this).m_description, value);
    }

    /// Defined below
    #[inline]
    pub unsafe fn setCallFrames(this: *mut Self, mut value: __Cr_unique_ptr_vector_unique_ptr_CallFrame_eda78) {
        let _value = rt::guard(&raw mut value);
        __Cr_unique_ptr_vector_unique_ptr_CallFrame_eda78::__Cr_op_assign_unique_ptr_vector_unique_ptr_CallFrame_ref_49184(&raw mut (*this).m_callFrames, &raw mut value);
    }

    /// Defined below
    #[inline]
    pub unsafe fn setParent(this: *mut Self, mut value: __Cr_unique_ptr_StackTrace_d8333) {
        let _value = rt::guard(&raw mut value);
        __Cr_unique_ptr_StackTrace_d8333::op_assign_unique_ptr_StackTrace_ref(
            &raw mut (*this).m_parent,
            &raw mut value,
        );
    }

    /// Defined below
    #[inline]
    pub unsafe fn setParentId(this: *mut Self, mut value: __Cr_unique_ptr_StackTraceId_8b5b0) {
        let _value = rt::guard(&raw mut value);
        __Cr_unique_ptr_StackTraceId_8b5b0::op_assign_unique_ptr_StackTraceId_ref(
            &raw mut (*this).m_parentId,
            &raw mut value,
        );
    }

    /// Defined below
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self {
            base_ProtocolObject_StackTrace: ProtocolObject::<Self>::v8_crdtp_new_b94c7(),
            base_StackTrace: crate::gen_::include::inspector::Runtime::StackTrace::new(),
            m_description: __Cr_optional_695cf::<String16, __optional_move_base_String16_0>::__Cr_new_5e35f(),
            m_callFrames: __Cr_unique_ptr_vector_unique_ptr_CallFrame_eda78::new_157(),
            m_parent: __Cr_unique_ptr_StackTrace_d8333::new_157(),
            m_parentId: __Cr_unique_ptr_StackTraceId_8b5b0::new_157(),
        };
        this.base_ProtocolObject_StackTrace.base.vptr = &raw const StackTrace_VTABLE.0.0.slots as *const rt::Table;
        this.base_StackTrace.base.vptr = &raw const StackTrace_VTABLE.0.1.slots as *const rt::Table;
        this
    }
}

impl StackTraceId {
    /// Defined below
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base_ProtocolObject_StackTraceId.base.vptr =
            &raw const StackTraceId_VTABLE.0.0.slots as *const rt::Table;
        (*this).base_StackTraceId.base.vptr = &raw const StackTraceId_VTABLE.0.1.slots as *const rt::Table;
        __Cr_optional_695cf::<String16, __optional_move_base_String16_0>::__Cr_dtor_62a34(
            &raw mut (*this).m_debuggerId,
        );
        String16::dtor(&raw mut (*this).m_id);
        crate::gen_::include::inspector::Runtime::StackTraceId::dtor(&raw mut (*this).base_StackTraceId);
        ProtocolObject::<Self>::v8_crdtp_dtor_83d96(this as *mut ProtocolObject<Self>);
    }

    /// Defined below
    #[inline]
    pub unsafe fn setId(this: *mut Self, value: *const String16) {
        String16::v8_inspector_op_assign_String16_ref_1bcf5(&raw mut (*this).m_id, value);
    }

    /// Defined below
    #[inline]
    pub unsafe fn setDebuggerId(this: *mut Self, value: *const String16) {
        __Cr_optional_695cf::<String16, __optional_move_base_String16_0>::__Cr_op_assign_String16_ref_0_String16_ref_444_cf981(&raw mut (*this).m_debuggerId, value);
    }

    /// Defined below
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        *(this as *mut ProtocolObject<Self>) = ProtocolObject::<Self>::v8_crdtp_new_7e1df();
        (*this).base_StackTraceId = crate::gen_::include::inspector::Runtime::StackTraceId::new();
        (*this).base_ProtocolObject_StackTraceId.base.vptr =
            &raw const StackTraceId_VTABLE.0.0.slots as *const rt::Table;
        (*this).base_StackTraceId.base.vptr = &raw const StackTraceId_VTABLE.0.1.slots as *const rt::Table;
        String16::ctor(&raw mut (*this).m_id);
        (*this).m_debuggerId = __Cr_optional_695cf::<String16, __optional_move_base_String16_0>::__Cr_new_5e35f();
    }
}

// ------------- Backend interface.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Backend_vtable {
    pub destroy: unsafe fn(*mut Backend),
    pub delete: unsafe fn(*mut Backend),
    pub awaitPromise: unsafe fn(*mut Backend, *const String16, u16, u16, usize),
    pub callFunctionOn: unsafe fn(
        *mut Backend,
        *const String16,
        *mut __Cr_optional_695cf<String16, __optional_move_base_String16_0>,
        usize,
        u16,
        u16,
        u16,
        u16,
        u16,
        usize,
        *mut __Cr_optional_695cf<String16, __optional_move_base_String16_0>,
        u16,
        *mut __Cr_optional_695cf<String16, __optional_move_base_String16_0>,
        usize,
        usize,
    ),
    pub compileScript: unsafe fn(
        *mut DispatchResponse,
        *mut Backend,
        *const String16,
        *const String16,
        bool,
        usize,
        *mut __Cr_optional_695cf<String16, __optional_move_base_String16_0>,
        *mut unique_ptr_ExceptionDetails,
    ),
    pub disable: unsafe fn(*mut DispatchResponse, *mut Backend),
    pub discardConsoleEntries: unsafe fn(*mut DispatchResponse, *mut Backend),
    pub enable: unsafe fn(*mut DispatchResponse, *mut Backend),
    pub evaluate: unsafe fn(
        *mut Backend,
        *const String16,
        *mut __Cr_optional_695cf<String16, __optional_move_base_String16_0>,
        u16,
        u16,
        usize,
        u16,
        u16,
        u16,
        u16,
        u16,
        __Cr_optional_15d95<f64>,
        u16,
        u16,
        u16,
        *mut __Cr_optional_695cf<String16, __optional_move_base_String16_0>,
        usize,
        usize,
    ),
    pub getIsolateId: unsafe fn(*mut DispatchResponse, *mut Backend, *mut String16),
    pub getHeapUsage: unsafe fn(*mut DispatchResponse, *mut Backend, *mut f64, *mut f64, *mut f64, *mut f64),
    pub getProperties: unsafe fn(
        *mut DispatchResponse,
        *mut Backend,
        *const String16,
        u16,
        u16,
        u16,
        u16,
        *mut unique_ptr_37ce,
        *mut unique_ptr_f3a3,
        *mut __Cr_unique_ptr_51e9_751e9,
        *mut unique_ptr_ExceptionDetails,
    ),
    pub globalLexicalScopeNames: unsafe fn(*mut DispatchResponse, *mut Backend, usize, *mut unique_ptr_vector_String16),
    pub queryObjects: unsafe fn(
        *mut DispatchResponse,
        *mut Backend,
        *const String16,
        *mut __Cr_optional_695cf<String16, __optional_move_base_String16_0>,
        *mut __Cr_unique_ptr_RemoteObject_46b3c,
    ),
    pub releaseObject: unsafe fn(*mut DispatchResponse, *mut Backend, *const String16),
    pub releaseObjectGroup: unsafe fn(*mut DispatchResponse, *mut Backend, *const String16),
    pub runIfWaitingForDebugger: unsafe fn(*mut DispatchResponse, *mut Backend),
    pub runScript: unsafe fn(
        *mut Backend,
        *const String16,
        usize,
        *mut __Cr_optional_695cf<String16, __optional_move_base_String16_0>,
        u16,
        u16,
        u16,
        u16,
        u16,
        usize,
    ),
    pub setCustomObjectFormatterEnabled: unsafe fn(*mut DispatchResponse, *mut Backend, bool),
    pub setMaxCallStackSizeToCapture: unsafe fn(*mut DispatchResponse, *mut Backend, i32),
    pub terminateExecution: unsafe fn(*mut Backend, usize),
    pub addBinding: unsafe fn(
        *mut DispatchResponse,
        *mut Backend,
        *const String16,
        usize,
        *mut __Cr_optional_695cf<String16, __optional_move_base_String16_0>,
    ),
    pub removeBinding: unsafe fn(*mut DispatchResponse, *mut Backend, *const String16),
    pub getExceptionDetails:
        unsafe fn(*mut DispatchResponse, *mut Backend, *const String16, *mut unique_ptr_ExceptionDetails),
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
        awaitPromise: |p0, p1, p2, p3, p4| rt::pure_virtual(),
        callFunctionOn: |p0, p1, p2, p3, p4, p5, p6, p7, p8, p9, p10, p11, p12, p13, p14| rt::pure_virtual(),
        compileScript: |p0, p1, p2, p3, p4, p5, p6, p7| rt::pure_virtual(),
        disable: |p0, p1| rt::pure_virtual(),
        discardConsoleEntries: |p0, p1| rt::pure_virtual(),
        enable: |p0, p1| rt::pure_virtual(),
        evaluate: |p0, p1, p2, p3, p4, p5, p6, p7, p8, p9, p10, p11, p12, p13, p14, p15, p16, p17| rt::pure_virtual(),
        getIsolateId: |p0, p1, p2| rt::pure_virtual(),
        getHeapUsage: |p0, p1, p2, p3, p4, p5| rt::pure_virtual(),
        getProperties: |p0, p1, p2, p3, p4, p5, p6, p7, p8, p9, p10| rt::pure_virtual(),
        globalLexicalScopeNames: |p0, p1, p2, p3| rt::pure_virtual(),
        queryObjects: |p0, p1, p2, p3, p4| rt::pure_virtual(),
        releaseObject: |p0, p1, p2| rt::pure_virtual(),
        releaseObjectGroup: |p0, p1, p2| rt::pure_virtual(),
        runIfWaitingForDebugger: |p0, p1| rt::pure_virtual(),
        runScript: |p0, p1, p2, p3, p4, p5, p6, p7, p8, p9| rt::pure_virtual(),
        setCustomObjectFormatterEnabled: |p0, p1, p2| rt::pure_virtual(),
        setMaxCallStackSizeToCapture: |p0, p1, p2| rt::pure_virtual(),
        terminateExecution: |p0, p1| rt::pure_virtual(),
        addBinding: |p0, p1, p2, p3, p4| rt::pure_virtual(),
        removeBinding: |p0, p1, p2| rt::pure_virtual(),
        getExceptionDetails: |p0, p1, p2, p3| rt::pure_virtual(),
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
pub struct Backend_AwaitPromiseCallback_vtable {
    pub sendSuccess: unsafe fn(*mut Backend_AwaitPromiseCallback, usize, usize),
    pub sendFailure: unsafe fn(*mut Backend_AwaitPromiseCallback, *const DispatchResponse),
    pub fallThrough: unsafe fn(*mut Backend_AwaitPromiseCallback),
    pub destroy: unsafe fn(*mut Backend_AwaitPromiseCallback),
    pub delete: unsafe fn(*mut Backend_AwaitPromiseCallback),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Backend_AwaitPromiseCallback {
    pub vptr: *const rt::Table,
}

pub static Backend_AwaitPromiseCallback_VTABLE: rt::Const<(rt::VTable<Backend_AwaitPromiseCallback_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Backend_AwaitPromiseCallback_vtable {
            sendSuccess: |p0, p1, p2| rt::pure_virtual(),
            sendFailure: |p0, p1| rt::pure_virtual(),
            fallThrough: |p0| rt::pure_virtual(),
            destroy: Backend_AwaitPromiseCallback::dtor,
            delete: |p0| unsafe {
                Backend_AwaitPromiseCallback::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
        },
    },));

impl Backend_AwaitPromiseCallback {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { vptr: &raw const Backend_AwaitPromiseCallback_VTABLE.0.0.slots as *const rt::Table }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {}
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Backend_CallFunctionOnCallback_vtable {
    pub sendSuccess: unsafe fn(*mut Backend_CallFunctionOnCallback, usize, usize),
    pub sendFailure: unsafe fn(*mut Backend_CallFunctionOnCallback, *const DispatchResponse),
    pub fallThrough: unsafe fn(*mut Backend_CallFunctionOnCallback),
    pub destroy: unsafe fn(*mut Backend_CallFunctionOnCallback),
    pub delete: unsafe fn(*mut Backend_CallFunctionOnCallback),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Backend_CallFunctionOnCallback {
    pub vptr: *const rt::Table,
}

pub static Backend_CallFunctionOnCallback_VTABLE: rt::Const<(rt::VTable<Backend_CallFunctionOnCallback_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Backend_CallFunctionOnCallback_vtable {
            sendSuccess: |p0, p1, p2| rt::pure_virtual(),
            sendFailure: |p0, p1| rt::pure_virtual(),
            fallThrough: |p0| rt::pure_virtual(),
            destroy: Backend_CallFunctionOnCallback::dtor,
            delete: |p0| unsafe {
                Backend_CallFunctionOnCallback::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
        },
    },));

impl Backend_CallFunctionOnCallback {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { vptr: &raw const Backend_CallFunctionOnCallback_VTABLE.0.0.slots as *const rt::Table }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {}
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Backend_EvaluateCallback_vtable {
    pub sendSuccess: unsafe fn(*mut Backend_EvaluateCallback, usize, usize),
    pub sendFailure: unsafe fn(*mut Backend_EvaluateCallback, *const DispatchResponse),
    pub fallThrough: unsafe fn(*mut Backend_EvaluateCallback),
    pub destroy: unsafe fn(*mut Backend_EvaluateCallback),
    pub delete: unsafe fn(*mut Backend_EvaluateCallback),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Backend_EvaluateCallback {
    pub vptr: *const rt::Table,
}

pub static Backend_EvaluateCallback_VTABLE: rt::Const<(rt::VTable<Backend_EvaluateCallback_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Backend_EvaluateCallback_vtable {
            sendSuccess: |p0, p1, p2| rt::pure_virtual(),
            sendFailure: |p0, p1| rt::pure_virtual(),
            fallThrough: |p0| rt::pure_virtual(),
            destroy: Backend_EvaluateCallback::dtor,
            delete: |p0| unsafe {
                Backend_EvaluateCallback::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
        },
    },));

impl Backend_EvaluateCallback {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { vptr: &raw const Backend_EvaluateCallback_VTABLE.0.0.slots as *const rt::Table }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {}
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Backend_RunScriptCallback_vtable {
    pub sendSuccess: unsafe fn(*mut Backend_RunScriptCallback, usize, usize),
    pub sendFailure: unsafe fn(*mut Backend_RunScriptCallback, *const DispatchResponse),
    pub fallThrough: unsafe fn(*mut Backend_RunScriptCallback),
    pub destroy: unsafe fn(*mut Backend_RunScriptCallback),
    pub delete: unsafe fn(*mut Backend_RunScriptCallback),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Backend_RunScriptCallback {
    pub vptr: *const rt::Table,
}

pub static Backend_RunScriptCallback_VTABLE: rt::Const<(rt::VTable<Backend_RunScriptCallback_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Backend_RunScriptCallback_vtable {
            sendSuccess: |p0, p1, p2| rt::pure_virtual(),
            sendFailure: |p0, p1| rt::pure_virtual(),
            fallThrough: |p0| rt::pure_virtual(),
            destroy: Backend_RunScriptCallback::dtor,
            delete: |p0| unsafe {
                Backend_RunScriptCallback::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
        },
    },));

impl Backend_RunScriptCallback {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { vptr: &raw const Backend_RunScriptCallback_VTABLE.0.0.slots as *const rt::Table }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {}
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Backend_TerminateExecutionCallback_vtable {
    pub sendSuccess: unsafe fn(*mut Backend_TerminateExecutionCallback),
    pub sendFailure: unsafe fn(*mut Backend_TerminateExecutionCallback, *const DispatchResponse),
    pub fallThrough: unsafe fn(*mut Backend_TerminateExecutionCallback),
    pub destroy: unsafe fn(*mut Backend_TerminateExecutionCallback),
    pub delete: unsafe fn(*mut Backend_TerminateExecutionCallback),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Backend_TerminateExecutionCallback {
    pub vptr: *const rt::Table,
}

pub static Backend_TerminateExecutionCallback_VTABLE: rt::Const<(
    rt::VTable<Backend_TerminateExecutionCallback_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: Backend_TerminateExecutionCallback_vtable {
        sendSuccess: |p0| rt::pure_virtual(),
        sendFailure: |p0, p1| rt::pure_virtual(),
        fallThrough: |p0| rt::pure_virtual(),
        destroy: Backend_TerminateExecutionCallback::dtor,
        delete: |p0| unsafe {
            Backend_TerminateExecutionCallback::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
    },
},));

impl Backend_TerminateExecutionCallback {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { vptr: &raw const Backend_TerminateExecutionCallback_VTABLE.0.0.slots as *const rt::Table }
    }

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
