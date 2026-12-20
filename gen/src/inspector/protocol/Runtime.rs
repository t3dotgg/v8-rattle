// Copyright 2016 The Chromium Authors
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From gen/src/inspector/protocol/Runtime.cpp, gen/src/inspector/protocol/Runtime.h

use crate::gen_::include::inspector::Runtime;
use crate::gen_::src::inspector::protocol::{Console, Debugger, HeapProfiler};
use crate::gen_::src::inspector::protocol::Console::AppendSerialized;
use crate::gen_::src::inspector::protocol::Debugger::{Construct, New};
use crate::gen_::src::inspector::protocol::Protocol::{
    DictionaryValue, ProtocolTypeTraits, ProtocolTypeTraitsDictionaryValue, ProtocolTypeTraitsValue, Value,
};
use crate::lib::initializer_list::initializer_list;
use crate::lib::memory::{
    UniquePtrAwaitPromiseCallback, UniquePtrAwaitPromiseCallbackImpl, UniquePtrCallArgumentUniquePtrVector,
    UniquePtrCallFrameUniquePtrVector_2, UniquePtrCallFrame_2, UniquePtrCallFunctionOnCallback,
    UniquePtrCallFunctionOnCallbackImpl, UniquePtrCustomPreview, UniquePtrDeepSerializedValue_2,
    UniquePtrDeferredMessage, UniquePtrDictionaryValue, UniquePtrDomainDispatcher, UniquePtrDomainDispatcherImpl_5,
    UniquePtrEntryPreview, UniquePtrEntryPreviewUniquePtrVector, UniquePtrEvaluateCallback,
    UniquePtrEvaluateCallbackImpl, UniquePtrExceptionDetails, UniquePtrExecutionContextDescription,
    UniquePtrInternalPropertyDescriptor, UniquePtrInternalPropertyDescriptorUniquePtrVector, UniquePtrObjectPreview,
    UniquePtrPrivatePropertyDescriptor, UniquePtrPrivatePropertyDescriptorUniquePtrVector,
    UniquePtrPropertyDescriptorUniquePtrVector, UniquePtrPropertyDescriptor_2, UniquePtrPropertyPreview,
    UniquePtrPropertyPreviewUniquePtrVector, UniquePtrRemoteObject, UniquePtrRemoteObjectUniquePtrVector,
    UniquePtrRemoteObject_2, UniquePtrRunScriptCallback, UniquePtrRunScriptCallbackImpl, UniquePtrSerializable,
    UniquePtrSerializationOptions, UniquePtrStackTrace, UniquePtrStackTraceId, UniquePtrStackTraceId_2,
    UniquePtrStackTrace_2, UniquePtrString16Vector, UniquePtrTerminateExecutionCallback,
    UniquePtrTerminateExecutionCallbackImpl, UniquePtrValue, UniquePtrWeakPtr, make_unique_frontend_channel,
    make_unique_with_args_dispatchable,
};
use crate::lib::optional::{OptionalMoveBaseString16, optional, optional_2};
use crate::lib::span::span;
use crate::lib::utility::{PairU8SpanMember, PairU8SpanU8};
use crate::lib::vector::{
    VectorCallFrame_2, VectorEntryPreview, VectorInternalPropertyDescriptor, VectorPrivatePropertyDescriptor,
    VectorPropertyDescriptorUniquePtrAllocator, VectorPropertyPreview, VectorRemoteObject, VectorString16Allocator,
    VectorU8SpanPairAllocatorMember, VectorU8SpanPairAllocatorU8, VectorWasmType,
};
use crate::src::inspector::string_16::String16;
use crate::src::inspector::string_util::ProtocolTypeTraitsString16;
use crate::src::inspector::v8_runtime_agent_impl::V8RuntimeAgentImpl;
use crate::third_party::inspector_protocol::crdtp::protocol_core;
use crate::third_party::inspector_protocol::crdtp::cbor::encode_indefinite_length_map_start;
use crate::third_party::inspector_protocol::crdtp::dispatch::{
    DispatchResponse, Dispatchable, DomainDispatcher, DomainDispatcherCallback, DomainDispatcherCallbackVtable,
    UberDispatcher, WeakPtr, create_notification,
};
use crate::third_party::inspector_protocol::crdtp::find_by_first::find_by_first_with_default_value;
use crate::third_party::inspector_protocol::crdtp::frontend_channel::{FrontendChannel, FrontendChannelVtable};
use crate::third_party::inspector_protocol::crdtp::protocol_core::{
    ContainerSerializer, DeferredMessage, DeferredMessageVtable, DeserializableProtocolObject, DeserializerDescriptor,
    DeserializerDescriptorField, DeserializerState, ObjectSerializer, ProtocolObject, ProtocolTypeTraitsBool,
    ProtocolTypeTraitsF64, ProtocolTypeTraitsI32, ProtocolTypeTraitsOptional, ProtocolTypeTraitsUniquePtr,
    ProtocolTypeTraitsVector, ProtocolTypeTraitsVectorUniquePtr, ProtocolTypeTraits_2, v8_crdtp_serialize_field,
};
use crate::third_party::inspector_protocol::crdtp::serializable::Serializable;
use crate::third_party::inspector_protocol::crdtp::span::{make_span, span_from};
use rt::offset_of;

// ------------- Type and builder declarations.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SerializationOptions {
    pub base: ProtocolObject<SerializationOptions>,
    pub m_serialization: String16,
    pub m_max_depth: optional<i32>,
    pub m_additional_parameters: UniquePtrDictionaryValue,
}

impl SerializationOptions {
    #[inline]
    pub unsafe fn get_serialization(ret: *mut String16, this: *mut Self) {
        String16::construct_copy(ret, &raw const (*this).m_serialization);
    }

    #[inline]
    pub unsafe fn get_max_depth(this: *const Self, mut default_value: i32) -> i32 {
        optional::<i32>::value_or(&raw const (*this).m_max_depth, &raw mut default_value)
    }

    #[inline]
    pub unsafe fn get_additional_parameters(
        this: *mut Self,
        default_value: *mut DictionaryValue,
    ) -> *mut DictionaryValue {
        if (*this).m_additional_parameters.to_bool() { (*this).m_additional_parameters.get() } else { default_value }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SerializationOptionsVtable {
    pub append_serialized: unsafe fn(*const SerializationOptions, *mut VectorWasmType),
    pub destroy: unsafe fn(*mut SerializationOptions),
    pub delete: unsafe fn(*mut SerializationOptions),
}

pub static SERIALIZATION_OPTIONS_VTABLE: rt::Const<(rt::VTable<SerializationOptionsVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: SerializationOptionsVtable {
            append_serialized: SerializationOptions::append_serialized,
            destroy: SerializationOptions::destroy,
            delete: |p0| unsafe {
                SerializationOptions::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeepSerializedValue {
    pub base: ProtocolObject<DeepSerializedValue>,
    pub m_type: String16,
    pub m_value: UniquePtrValue,
    pub m_object_id: optional_2<String16, OptionalMoveBaseString16>,
    pub m_weak_local_object_reference: optional<i32>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeepSerializedValueBuilder<const STATE: i32> {
    pub m_result: UniquePtrDeepSerializedValue_2,
}

impl DeepSerializedValueBuilder<2> {
    #[inline]
    pub unsafe fn build(this: *mut Self) -> UniquePtrDeepSerializedValue_2 {
        UniquePtrDeepSerializedValue_2::new_move(&raw mut (*this).m_result)
    }
}

impl DeepSerializedValueBuilder<0> {
    #[inline]
    pub unsafe fn new() -> Self {
        let p = rt::operator_new(size_of::<DeepSerializedValue>()) as *mut DeepSerializedValue;
        DeepSerializedValue::construct(p);
        Self { m_result: UniquePtrDeepSerializedValue_2::with_p(p) }
    }

    #[inline]
    pub unsafe fn cast_state(this: *mut Self) -> *mut DeepSerializedValueBuilder<2> {
        this as *mut DeepSerializedValueBuilder<2>
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        UniquePtrDeepSerializedValue_2::destroy::<(), (), ()>(&raw mut (*this).m_result);
    }

    /// Defined below
    #[inline]
    pub unsafe fn set_type(this: *mut Self, value: *const String16) -> *mut DeepSerializedValueBuilder<2> {
        DeepSerializedValue::set_type((*this).m_result.arrow(), value);
        Self::cast_state(this)
    }
}

impl rt::Destroy for DeepSerializedValueBuilder<0> {
    #[inline(always)]
    unsafe fn destroy(this: *mut DeepSerializedValueBuilder<0>) { DeepSerializedValueBuilder::<0>::destroy(this) }
}

impl DeepSerializedValue {
    #[inline]
    pub unsafe fn create() -> DeepSerializedValueBuilder<0> { DeepSerializedValueBuilder::<0>::new() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeepSerializedValueVtable {
    pub append_serialized: unsafe fn(*const DeepSerializedValue, *mut VectorWasmType),
    pub destroy: unsafe fn(*mut DeepSerializedValue),
    pub delete: unsafe fn(*mut DeepSerializedValue),
}

pub static DEEP_SERIALIZED_VALUE_VTABLE: rt::Const<(rt::VTable<DeepSerializedValueVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: DeepSerializedValueVtable {
            append_serialized: DeepSerializedValue::append_serialized,
            destroy: DeepSerializedValue::destroy,
            delete: |p0| unsafe {
                DeepSerializedValue::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RemoteObject {
    pub base_protocol_object: ProtocolObject<RemoteObject>,
    pub base_remote_object: Runtime::RemoteObject,
    pub m_type: String16,
    pub m_subtype: optional_2<String16, OptionalMoveBaseString16>,
    pub m_class_name: optional_2<String16, OptionalMoveBaseString16>,
    pub m_value: UniquePtrValue,
    pub m_unserializable_value: optional_2<String16, OptionalMoveBaseString16>,
    pub m_description: optional_2<String16, OptionalMoveBaseString16>,
    pub m_deep_serialized_value: UniquePtrDeepSerializedValue_2,
    pub m_object_id: optional_2<String16, OptionalMoveBaseString16>,
    pub m_preview: UniquePtrObjectPreview,
    pub m_custom_preview: UniquePtrCustomPreview,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RemoteObjectBuilder<const STATE: i32> {
    pub m_result: UniquePtrRemoteObject_2,
}

impl RemoteObjectBuilder<2> {
    #[inline]
    pub unsafe fn build(this: *mut Self) -> UniquePtrRemoteObject_2 {
        UniquePtrRemoteObject_2::new_move(&raw mut (*this).m_result)
    }

    /// Defined below
    #[inline]
    pub unsafe fn set_subtype(this: *mut Self, value: *const String16) -> *mut Self {
        RemoteObject::set_subtype((*this).m_result.arrow(), value);
        this
    }

    /// Defined below
    #[inline]
    pub unsafe fn set_class_name(this: *mut Self, value: *const String16) -> *mut Self {
        RemoteObject::set_class_name((*this).m_result.arrow(), value);
        this
    }

    /// Defined below
    #[inline]
    pub unsafe fn set_value(this: *mut Self, mut value: UniquePtrValue) -> *mut Self {
        let _value = rt::guard(&raw mut value);
        RemoteObject::set_value((*this).m_result.arrow(), UniquePtrValue::new_move(&raw mut value));
        this
    }

    /// Defined below
    #[inline]
    pub unsafe fn set_unserializable_value(this: *mut Self, value: *const String16) -> *mut Self {
        RemoteObject::set_unserializable_value((*this).m_result.arrow(), value);
        this
    }

    /// Defined below
    #[inline]
    pub unsafe fn set_description(this: *mut Self, value: *const String16) -> *mut Self {
        RemoteObject::set_description((*this).m_result.arrow(), value);
        this
    }
}

impl RemoteObjectBuilder<0> {
    #[inline]
    pub unsafe fn new() -> Self {
        let p = rt::operator_new(size_of::<RemoteObject>()) as *mut RemoteObject;
        RemoteObject::construct(p);
        Self { m_result: UniquePtrRemoteObject_2::with_p(p) }
    }

    #[inline]
    pub unsafe fn cast_state(this: *mut Self) -> *mut RemoteObjectBuilder<2> { this as *mut RemoteObjectBuilder<2> }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        UniquePtrRemoteObject_2::destroy::<(), (), ()>(&raw mut (*this).m_result);
    }

    /// Defined below
    #[inline]
    pub unsafe fn set_type(this: *mut Self, value: *const String16) -> *mut RemoteObjectBuilder<2> {
        RemoteObject::set_type((*this).m_result.arrow(), value);
        Self::cast_state(this)
    }
}

impl rt::Destroy for RemoteObjectBuilder<0> {
    #[inline(always)]
    unsafe fn destroy(this: *mut RemoteObjectBuilder<0>) { RemoteObjectBuilder::<0>::destroy(this) }
}

impl RemoteObject {
    #[inline]
    pub unsafe fn get_type(ret: *mut String16, this: *mut Self) {
        String16::construct_copy(ret, &raw const (*this).m_type);
    }

    #[inline]
    pub unsafe fn get_class_name(ret: *mut String16, this: *const Self, default_value: *const String16) {
        optional_2::<String16, OptionalMoveBaseString16>::value_or::<*const String16>(
            ret,
            &raw const (*this).m_class_name,
            default_value,
        );
    }

    #[inline]
    pub unsafe fn has_value(this: *mut Self) -> bool { (*this).m_value.to_bool() }

    #[inline]
    pub unsafe fn has_unserializable_value(this: *mut Self) -> bool {
        optional_2::<String16, OptionalMoveBaseString16>::to_bool(&raw const (*this).m_unserializable_value)
    }

    #[inline]
    pub unsafe fn get_unserializable_value(ret: *mut String16, this: *const Self, default_value: *const String16) {
        optional_2::<String16, OptionalMoveBaseString16>::value_or::<*const String16>(
            ret,
            &raw const (*this).m_unserializable_value,
            default_value,
        );
    }

    #[inline]
    pub unsafe fn get_description(ret: *mut String16, this: *const Self, default_value: *const String16) {
        optional_2::<String16, OptionalMoveBaseString16>::value_or::<*const String16>(
            ret,
            &raw const (*this).m_description,
            default_value,
        );
    }

    #[inline]
    pub unsafe fn has_preview(this: *mut Self) -> bool { (*this).m_preview.to_bool() }

    #[inline]
    pub unsafe fn has_custom_preview(this: *mut Self) -> bool { (*this).m_custom_preview.to_bool() }

    #[inline]
    pub unsafe fn create() -> RemoteObjectBuilder<0> { RemoteObjectBuilder::<0>::new() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RemoteObjectVtable {
    pub append_serialized: unsafe fn(*const RemoteObject, *mut VectorWasmType),
    pub destroy: unsafe fn(*mut RemoteObject),
    pub delete: unsafe fn(*mut RemoteObject),
}

pub static REMOTE_OBJECT_VTABLE: rt::Const<(rt::VTable<RemoteObjectVtable>, rt::VTable<Runtime::RemoteObjectVtable>)> =
    rt::Const::new((
        rt::VTable {
            offset_to_top: 0,
            type_info: std::ptr::null(),
            slots: RemoteObjectVtable {
                append_serialized: RemoteObject::append_serialized,
                destroy: RemoteObject::destroy,
                delete: |p0| unsafe {
                    RemoteObject::destroy(p0);
                    rt::operator_delete(p0 as *mut rt::c_void);
                },
            },
        },
        rt::VTable {
            offset_to_top: -(offset_of!(RemoteObject, base_remote_object) as isize),
            type_info: std::ptr::null(),
            slots: Runtime::RemoteObjectVtable {
                append_serialized: |p0, p1| unsafe {
                    RemoteObject::append_serialized(
                        (p0 as *const u8).sub(offset_of!(RemoteObject, base_remote_object)) as *const RemoteObject,
                        p1,
                    )
                },
                destroy: |p0| unsafe {
                    RemoteObject::destroy(
                        (p0 as *mut u8).sub(offset_of!(RemoteObject, base_remote_object)) as *mut RemoteObject
                    )
                },
                delete: |p0| unsafe {
                    RemoteObject::destroy(
                        (p0 as *mut u8).sub(offset_of!(RemoteObject, base_remote_object)) as *mut RemoteObject
                    );
                    rt::operator_delete(
                        (p0 as *mut u8).sub(offset_of!(RemoteObject, base_remote_object)) as *mut rt::c_void
                    );
                },
            },
        },
    ));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CustomPreview {
    pub base: ProtocolObject<CustomPreview>,
    pub m_header: String16,
    pub m_body_getter_id: optional_2<String16, OptionalMoveBaseString16>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CustomPreviewBuilder<const STATE: i32> {
    pub m_result: UniquePtrCustomPreview,
}

impl CustomPreviewBuilder<2> {
    #[inline]
    pub unsafe fn build(this: *mut Self) -> UniquePtrCustomPreview {
        UniquePtrCustomPreview::new_move(&raw mut (*this).m_result)
    }
}

impl CustomPreviewBuilder<0> {
    #[inline]
    pub unsafe fn new() -> Self {
        let p = rt::operator_new(size_of::<CustomPreview>()) as *mut CustomPreview;
        CustomPreview::construct(p);
        Self { m_result: UniquePtrCustomPreview::with_p(p) }
    }

    #[inline]
    pub unsafe fn cast_state(this: *mut Self) -> *mut CustomPreviewBuilder<2> { this as *mut CustomPreviewBuilder<2> }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { UniquePtrCustomPreview::destroy::<(), (), ()>(&raw mut (*this).m_result); }

    /// Defined below
    #[inline]
    pub unsafe fn set_header(this: *mut Self, value: *const String16) -> *mut CustomPreviewBuilder<2> {
        CustomPreview::set_header((*this).m_result.arrow(), value);
        Self::cast_state(this)
    }
}

impl rt::Destroy for CustomPreviewBuilder<0> {
    #[inline(always)]
    unsafe fn destroy(this: *mut CustomPreviewBuilder<0>) { CustomPreviewBuilder::<0>::destroy(this) }
}

impl CustomPreview {
    #[inline]
    pub unsafe fn create() -> CustomPreviewBuilder<0> { CustomPreviewBuilder::<0>::new() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CustomPreviewVtable {
    pub append_serialized: unsafe fn(*const CustomPreview, *mut VectorWasmType),
    pub destroy: unsafe fn(*mut CustomPreview),
    pub delete: unsafe fn(*mut CustomPreview),
}

pub static CUSTOM_PREVIEW_VTABLE: rt::Const<(rt::VTable<CustomPreviewVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CustomPreviewVtable {
        append_serialized: CustomPreview::append_serialized,
        destroy: CustomPreview::destroy,
        delete: |p0| unsafe {
            CustomPreview::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectPreview {
    pub base: ProtocolObject<ObjectPreview>,
    pub m_type: String16,
    pub m_subtype: optional_2<String16, OptionalMoveBaseString16>,
    pub m_description: optional_2<String16, OptionalMoveBaseString16>,
    pub m_overflow: bool,
    pub m_properties: UniquePtrPropertyPreviewUniquePtrVector,
    pub m_entries: UniquePtrEntryPreviewUniquePtrVector,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectPreviewBuilder<const STATE: i32> {
    pub m_result: UniquePtrObjectPreview,
}

impl ObjectPreviewBuilder<14> {
    #[inline]
    pub unsafe fn build(this: *mut Self) -> UniquePtrObjectPreview {
        UniquePtrObjectPreview::new_move(&raw mut (*this).m_result)
    }
}

impl ObjectPreviewBuilder<0> {
    #[inline]
    pub unsafe fn new() -> Self {
        let p = rt::operator_new(size_of::<ObjectPreview>()) as *mut ObjectPreview;
        ObjectPreview::construct(p);
        Self { m_result: UniquePtrObjectPreview::with_p(p) }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { UniquePtrObjectPreview::destroy::<(), (), ()>(&raw mut (*this).m_result); }

    /// Defined below
    #[inline]
    pub unsafe fn set_type(this: *mut Self, value: *const String16) -> *mut ObjectPreviewBuilder<2> {
        ObjectPreview::set_type((*this).m_result.arrow(), value);
        Self::cast_state::<2>(this)
    }
}

impl<const STATE: i32> ObjectPreviewBuilder<STATE> {
    #[inline]
    pub unsafe fn cast_state<const N: i32>(this: *mut Self) -> *mut ObjectPreviewBuilder<N> {
        this as *mut ObjectPreviewBuilder<N>
    }
}

impl rt::Destroy for ObjectPreviewBuilder<0> {
    #[inline(always)]
    unsafe fn destroy(this: *mut ObjectPreviewBuilder<0>) { ObjectPreviewBuilder::<0>::destroy(this) }
}

impl ObjectPreview {
    #[inline]
    pub unsafe fn get_type(ret: *mut String16, this: *mut Self) {
        String16::construct_copy(ret, &raw const (*this).m_type);
    }

    #[inline]
    pub unsafe fn get_description(ret: *mut String16, this: *const Self, default_value: *const String16) {
        optional_2::<String16, OptionalMoveBaseString16>::value_or::<*const String16>(
            ret,
            &raw const (*this).m_description,
            default_value,
        );
    }

    #[inline]
    pub unsafe fn get_properties(this: *mut Self) -> *mut VectorPropertyPreview { (*this).m_properties.get() }

    #[inline]
    pub unsafe fn create() -> ObjectPreviewBuilder<0> { ObjectPreviewBuilder::<0>::new() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectPreviewVtable {
    pub append_serialized: unsafe fn(*const ObjectPreview, *mut VectorWasmType),
    pub destroy: unsafe fn(*mut ObjectPreview),
    pub delete: unsafe fn(*mut ObjectPreview),
}

pub static OBJECT_PREVIEW_VTABLE: rt::Const<(rt::VTable<ObjectPreviewVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ObjectPreviewVtable {
        append_serialized: ObjectPreview::append_serialized,
        destroy: ObjectPreview::destroy,
        delete: |p0| unsafe {
            ObjectPreview::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PropertyPreview {
    pub base: ProtocolObject<PropertyPreview>,
    pub m_name: String16,
    pub m_type: String16,
    pub m_value: optional_2<String16, OptionalMoveBaseString16>,
    pub m_value_preview: UniquePtrObjectPreview,
    pub m_subtype: optional_2<String16, OptionalMoveBaseString16>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PropertyPreviewBuilder<const STATE: i32> {
    pub m_result: UniquePtrPropertyPreview,
}

impl PropertyPreviewBuilder<6> {
    #[inline]
    pub unsafe fn build(this: *mut Self) -> UniquePtrPropertyPreview {
        UniquePtrPropertyPreview::new_move(&raw mut (*this).m_result)
    }
}

impl PropertyPreviewBuilder<0> {
    #[inline]
    pub unsafe fn new() -> Self {
        let p = rt::operator_new(size_of::<PropertyPreview>()) as *mut PropertyPreview;
        PropertyPreview::construct(p);
        Self { m_result: UniquePtrPropertyPreview::with_p(p) }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        UniquePtrPropertyPreview::destroy::<(), (), ()>(&raw mut (*this).m_result);
    }

    /// Defined below
    #[inline]
    pub unsafe fn set_name(this: *mut Self, value: *const String16) -> *mut PropertyPreviewBuilder<2> {
        PropertyPreview::set_name((*this).m_result.arrow(), value);
        Self::cast_state::<2>(this)
    }
}

impl<const STATE: i32> PropertyPreviewBuilder<STATE> {
    #[inline]
    pub unsafe fn cast_state<const N: i32>(this: *mut Self) -> *mut PropertyPreviewBuilder<N> {
        this as *mut PropertyPreviewBuilder<N>
    }

    /// Defined below
    #[inline]
    pub unsafe fn set_value(this: *mut Self, value: *const String16) -> *mut Self {
        PropertyPreview::set_value((*this).m_result.arrow(), value);
        this
    }
}

impl rt::Destroy for PropertyPreviewBuilder<0> {
    #[inline(always)]
    unsafe fn destroy(this: *mut PropertyPreviewBuilder<0>) { PropertyPreviewBuilder::<0>::destroy(this) }
}

impl PropertyPreview {
    #[inline]
    pub unsafe fn get_name(ret: *mut String16, this: *mut Self) {
        String16::construct_copy(ret, &raw const (*this).m_name);
    }

    #[inline]
    pub unsafe fn get_value_preview(this: *mut Self, default_value: *mut ObjectPreview) -> *mut ObjectPreview {
        if (*this).m_value_preview.to_bool() { (*this).m_value_preview.get() } else { default_value }
    }

    #[inline]
    pub unsafe fn create() -> PropertyPreviewBuilder<0> { PropertyPreviewBuilder::<0>::new() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PropertyPreviewVtable {
    pub append_serialized: unsafe fn(*const PropertyPreview, *mut VectorWasmType),
    pub destroy: unsafe fn(*mut PropertyPreview),
    pub delete: unsafe fn(*mut PropertyPreview),
}

pub static PROPERTY_PREVIEW_VTABLE: rt::Const<(rt::VTable<PropertyPreviewVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: PropertyPreviewVtable {
        append_serialized: PropertyPreview::append_serialized,
        destroy: PropertyPreview::destroy,
        delete: |p0| unsafe {
            PropertyPreview::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EntryPreview {
    pub base: ProtocolObject<EntryPreview>,
    pub m_key: UniquePtrObjectPreview,
    pub m_value: UniquePtrObjectPreview,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EntryPreviewBuilder<const STATE: i32> {
    pub m_result: UniquePtrEntryPreview,
}

impl EntryPreviewBuilder<2> {
    #[inline]
    pub unsafe fn build(this: *mut Self) -> UniquePtrEntryPreview {
        UniquePtrEntryPreview::new_move(&raw mut (*this).m_result)
    }
}

impl EntryPreviewBuilder<0> {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            m_result: UniquePtrEntryPreview::with_p(rt::new_at(
                rt::operator_new(size_of::<EntryPreview>()) as *mut EntryPreview,
                EntryPreview::new(),
            )),
        }
    }

    #[inline]
    pub unsafe fn cast_state(this: *mut Self) -> *mut EntryPreviewBuilder<2> { this as *mut EntryPreviewBuilder<2> }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { UniquePtrEntryPreview::destroy::<(), (), ()>(&raw mut (*this).m_result); }

    /// Defined below
    #[inline]
    pub unsafe fn set_value(this: *mut Self, mut value: UniquePtrObjectPreview) -> *mut EntryPreviewBuilder<2> {
        let _value = rt::guard(&raw mut value);
        EntryPreview::set_value((*this).m_result.arrow(), UniquePtrObjectPreview::new_move(&raw mut value));
        Self::cast_state(this)
    }
}

impl rt::Destroy for EntryPreviewBuilder<0> {
    #[inline(always)]
    unsafe fn destroy(this: *mut EntryPreviewBuilder<0>) { EntryPreviewBuilder::<0>::destroy(this) }
}

impl EntryPreview {
    #[inline]
    pub unsafe fn create() -> EntryPreviewBuilder<0> { EntryPreviewBuilder::<0>::new() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EntryPreviewVtable {
    pub append_serialized: unsafe fn(*const EntryPreview, *mut VectorWasmType),
    pub destroy: unsafe fn(*mut EntryPreview),
    pub delete: unsafe fn(*mut EntryPreview),
}

pub static ENTRY_PREVIEW_VTABLE: rt::Const<(rt::VTable<EntryPreviewVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: EntryPreviewVtable {
        append_serialized: EntryPreview::append_serialized,
        destroy: EntryPreview::destroy,
        delete: |p0| unsafe {
            EntryPreview::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PropertyDescriptor {
    pub base: ProtocolObject<PropertyDescriptor>,
    pub m_name: String16,
    pub m_value: UniquePtrRemoteObject_2,
    pub m_writable: optional<bool>,
    pub m_get: UniquePtrRemoteObject_2,
    pub m_set: UniquePtrRemoteObject_2,
    pub m_configurable: bool,
    pub m_enumerable: bool,
    pub m_was_thrown: optional<bool>,
    pub m_is_own: optional<bool>,
    pub m_symbol: UniquePtrRemoteObject_2,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PropertyDescriptorBuilder<const STATE: i32> {
    pub m_result: UniquePtrPropertyDescriptor_2,
}

impl PropertyDescriptorBuilder<14> {
    #[inline]
    pub unsafe fn build(this: *mut Self) -> UniquePtrPropertyDescriptor_2 {
        UniquePtrPropertyDescriptor_2::new_move(&raw mut (*this).m_result)
    }

    /// Defined below
    #[inline]
    pub unsafe fn set_is_own(this: *mut Self, value: bool) -> *mut Self {
        PropertyDescriptor::set_is_own((*this).m_result.arrow(), value);
        this
    }
}

impl PropertyDescriptorBuilder<0> {
    #[inline]
    pub unsafe fn new() -> Self {
        let p = rt::operator_new(size_of::<PropertyDescriptor>()) as *mut PropertyDescriptor;
        PropertyDescriptor::construct(p);
        Self { m_result: UniquePtrPropertyDescriptor_2::with_p(p) }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        UniquePtrPropertyDescriptor_2::destroy::<(), (), ()>(&raw mut (*this).m_result);
    }

    /// Defined below
    #[inline]
    pub unsafe fn set_name(this: *mut Self, value: *const String16) -> *mut PropertyDescriptorBuilder<2> {
        PropertyDescriptor::set_name((*this).m_result.arrow(), value);
        Self::cast_state::<2>(this)
    }
}

impl<const STATE: i32> PropertyDescriptorBuilder<STATE> {
    #[inline]
    pub unsafe fn cast_state<const N: i32>(this: *mut Self) -> *mut PropertyDescriptorBuilder<N> {
        this as *mut PropertyDescriptorBuilder<N>
    }
}

impl rt::Destroy for PropertyDescriptorBuilder<0> {
    #[inline(always)]
    unsafe fn destroy(this: *mut PropertyDescriptorBuilder<0>) { PropertyDescriptorBuilder::<0>::destroy(this) }
}

impl PropertyDescriptor {
    #[inline]
    pub unsafe fn create() -> PropertyDescriptorBuilder<0> { PropertyDescriptorBuilder::<0>::new() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PropertyDescriptorVtable {
    pub append_serialized: unsafe fn(*const PropertyDescriptor, *mut VectorWasmType),
    pub destroy: unsafe fn(*mut PropertyDescriptor),
    pub delete: unsafe fn(*mut PropertyDescriptor),
}

pub static PROPERTY_DESCRIPTOR_VTABLE: rt::Const<(rt::VTable<PropertyDescriptorVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: PropertyDescriptorVtable {
            append_serialized: PropertyDescriptor::append_serialized,
            destroy: PropertyDescriptor::destroy,
            delete: |p0| unsafe {
                PropertyDescriptor::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InternalPropertyDescriptor {
    pub base: ProtocolObject<InternalPropertyDescriptor>,
    pub m_name: String16,
    pub m_value: UniquePtrRemoteObject_2,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InternalPropertyDescriptorBuilder<const STATE: i32> {
    pub m_result: UniquePtrInternalPropertyDescriptor,
}

impl InternalPropertyDescriptorBuilder<2> {
    #[inline]
    pub unsafe fn build(this: *mut Self) -> UniquePtrInternalPropertyDescriptor {
        UniquePtrInternalPropertyDescriptor::new_move(&raw mut (*this).m_result)
    }

    /// Defined below
    #[inline]
    pub unsafe fn set_value(this: *mut Self, mut value: UniquePtrRemoteObject_2) -> *mut Self {
        let _value = rt::guard(&raw mut value);
        InternalPropertyDescriptor::set_value(
            (*this).m_result.arrow(),
            UniquePtrRemoteObject_2::new_move(&raw mut value),
        );
        this
    }
}

impl InternalPropertyDescriptorBuilder<0> {
    #[inline]
    pub unsafe fn new() -> Self {
        let p = rt::operator_new(size_of::<InternalPropertyDescriptor>()) as *mut InternalPropertyDescriptor;
        InternalPropertyDescriptor::construct(p);
        Self { m_result: UniquePtrInternalPropertyDescriptor::with_p(p) }
    }

    #[inline]
    pub unsafe fn cast_state(this: *mut Self) -> *mut InternalPropertyDescriptorBuilder<2> {
        this as *mut InternalPropertyDescriptorBuilder<2>
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        UniquePtrInternalPropertyDescriptor::destroy::<(), (), ()>(&raw mut (*this).m_result);
    }

    /// Defined below
    #[inline]
    pub unsafe fn set_name(this: *mut Self, value: *const String16) -> *mut InternalPropertyDescriptorBuilder<2> {
        InternalPropertyDescriptor::set_name((*this).m_result.arrow(), value);
        Self::cast_state(this)
    }
}

impl rt::Destroy for InternalPropertyDescriptorBuilder<0> {
    #[inline(always)]
    unsafe fn destroy(this: *mut InternalPropertyDescriptorBuilder<0>) {
        InternalPropertyDescriptorBuilder::<0>::destroy(this)
    }
}

impl InternalPropertyDescriptor {
    #[inline]
    pub unsafe fn create() -> InternalPropertyDescriptorBuilder<0> { InternalPropertyDescriptorBuilder::<0>::new() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InternalPropertyDescriptorVtable {
    pub append_serialized: unsafe fn(*const InternalPropertyDescriptor, *mut VectorWasmType),
    pub destroy: unsafe fn(*mut InternalPropertyDescriptor),
    pub delete: unsafe fn(*mut InternalPropertyDescriptor),
}

pub static INTERNAL_PROPERTY_DESCRIPTOR_VTABLE: rt::Const<(rt::VTable<InternalPropertyDescriptorVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: InternalPropertyDescriptorVtable {
            append_serialized: InternalPropertyDescriptor::append_serialized,
            destroy: InternalPropertyDescriptor::destroy,
            delete: |p0| unsafe {
                InternalPropertyDescriptor::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PrivatePropertyDescriptor {
    pub base: ProtocolObject<PrivatePropertyDescriptor>,
    pub m_name: String16,
    pub m_value: UniquePtrRemoteObject_2,
    pub m_get: UniquePtrRemoteObject_2,
    pub m_set: UniquePtrRemoteObject_2,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PrivatePropertyDescriptorBuilder<const STATE: i32> {
    pub m_result: UniquePtrPrivatePropertyDescriptor,
}

impl PrivatePropertyDescriptorBuilder<2> {
    #[inline]
    pub unsafe fn build(this: *mut Self) -> UniquePtrPrivatePropertyDescriptor {
        UniquePtrPrivatePropertyDescriptor::new_move(&raw mut (*this).m_result)
    }
}

impl PrivatePropertyDescriptorBuilder<0> {
    #[inline]
    pub unsafe fn new() -> Self {
        let p = rt::operator_new(size_of::<PrivatePropertyDescriptor>()) as *mut PrivatePropertyDescriptor;
        PrivatePropertyDescriptor::construct(p);
        Self { m_result: UniquePtrPrivatePropertyDescriptor::with_p(p) }
    }

    #[inline]
    pub unsafe fn cast_state(this: *mut Self) -> *mut PrivatePropertyDescriptorBuilder<2> {
        this as *mut PrivatePropertyDescriptorBuilder<2>
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        UniquePtrPrivatePropertyDescriptor::destroy::<(), (), ()>(&raw mut (*this).m_result);
    }

    /// Defined below
    #[inline]
    pub unsafe fn set_name(this: *mut Self, value: *const String16) -> *mut PrivatePropertyDescriptorBuilder<2> {
        PrivatePropertyDescriptor::set_name((*this).m_result.arrow(), value);
        Self::cast_state(this)
    }
}

impl rt::Destroy for PrivatePropertyDescriptorBuilder<0> {
    #[inline(always)]
    unsafe fn destroy(this: *mut PrivatePropertyDescriptorBuilder<0>) {
        PrivatePropertyDescriptorBuilder::<0>::destroy(this)
    }
}

impl PrivatePropertyDescriptor {
    #[inline]
    pub unsafe fn create() -> PrivatePropertyDescriptorBuilder<0> { PrivatePropertyDescriptorBuilder::<0>::new() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PrivatePropertyDescriptorVtable {
    pub append_serialized: unsafe fn(*const PrivatePropertyDescriptor, *mut VectorWasmType),
    pub destroy: unsafe fn(*mut PrivatePropertyDescriptor),
    pub delete: unsafe fn(*mut PrivatePropertyDescriptor),
}

pub static PRIVATE_PROPERTY_DESCRIPTOR_VTABLE: rt::Const<(rt::VTable<PrivatePropertyDescriptorVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: PrivatePropertyDescriptorVtable {
            append_serialized: PrivatePropertyDescriptor::append_serialized,
            destroy: PrivatePropertyDescriptor::destroy,
            delete: |p0| unsafe {
                PrivatePropertyDescriptor::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallArgument {
    pub base: ProtocolObject<CallArgument>,
    pub m_value: UniquePtrValue,
    pub m_unserializable_value: optional_2<String16, OptionalMoveBaseString16>,
    pub m_object_id: optional_2<String16, OptionalMoveBaseString16>,
}

impl CallArgument {
    #[inline]
    pub unsafe fn has_value(this: *mut Self) -> bool { (*this).m_value.to_bool() }

    #[inline]
    pub unsafe fn get_value(this: *mut Self, default_value: *mut Value) -> *mut Value {
        if (*this).m_value.to_bool() { (*this).m_value.get() } else { default_value }
    }

    #[inline]
    pub unsafe fn has_unserializable_value(this: *mut Self) -> bool {
        optional_2::<String16, OptionalMoveBaseString16>::to_bool(&raw const (*this).m_unserializable_value)
    }

    #[inline]
    pub unsafe fn get_unserializable_value(ret: *mut String16, this: *const Self, default_value: *const String16) {
        optional_2::<String16, OptionalMoveBaseString16>::value_or::<*const String16>(
            ret,
            &raw const (*this).m_unserializable_value,
            default_value,
        );
    }

    #[inline]
    pub unsafe fn has_object_id(this: *mut Self) -> bool {
        optional_2::<String16, OptionalMoveBaseString16>::to_bool(&raw const (*this).m_object_id)
    }

    #[inline]
    pub unsafe fn get_object_id(ret: *mut String16, this: *const Self, default_value: *const String16) {
        optional_2::<String16, OptionalMoveBaseString16>::value_or::<*const String16>(
            ret,
            &raw const (*this).m_object_id,
            default_value,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallArgumentVtable {
    pub append_serialized: unsafe fn(*const CallArgument, *mut VectorWasmType),
    pub destroy: unsafe fn(*mut CallArgument),
    pub delete: unsafe fn(*mut CallArgument),
}

pub static CALL_ARGUMENT_VTABLE: rt::Const<(rt::VTable<CallArgumentVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CallArgumentVtable {
        append_serialized: CallArgument::append_serialized,
        destroy: CallArgument::destroy,
        delete: |p0| unsafe {
            CallArgument::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExecutionContextDescription {
    pub base: ProtocolObject<ExecutionContextDescription>,
    pub m_id: i32,
    pub m_origin: String16,
    pub m_name: String16,
    pub m_unique_id: String16,
    pub m_aux_data: UniquePtrDictionaryValue,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExecutionContextDescriptionBuilder<const STATE: i32> {
    pub m_result: UniquePtrExecutionContextDescription,
}

impl ExecutionContextDescriptionBuilder<30> {
    #[inline]
    pub unsafe fn build(this: *mut Self) -> UniquePtrExecutionContextDescription {
        UniquePtrExecutionContextDescription::new_move(&raw mut (*this).m_result)
    }
}

impl ExecutionContextDescriptionBuilder<0> {
    #[inline]
    pub unsafe fn new() -> Self {
        let p = rt::operator_new(size_of::<ExecutionContextDescription>()) as *mut ExecutionContextDescription;
        ExecutionContextDescription::construct(p);
        Self { m_result: UniquePtrExecutionContextDescription::with_p(p) }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        UniquePtrExecutionContextDescription::destroy::<(), (), ()>(&raw mut (*this).m_result);
    }

    /// Defined below
    #[inline]
    pub unsafe fn set_id(this: *mut Self, value: i32) -> *mut ExecutionContextDescriptionBuilder<2> {
        ExecutionContextDescription::set_id((*this).m_result.arrow(), value);
        Self::cast_state::<2>(this)
    }
}

impl<const STATE: i32> ExecutionContextDescriptionBuilder<STATE> {
    #[inline]
    pub unsafe fn cast_state<const N: i32>(this: *mut Self) -> *mut ExecutionContextDescriptionBuilder<N> {
        this as *mut ExecutionContextDescriptionBuilder<N>
    }
}

impl rt::Destroy for ExecutionContextDescriptionBuilder<0> {
    #[inline(always)]
    unsafe fn destroy(this: *mut ExecutionContextDescriptionBuilder<0>) {
        ExecutionContextDescriptionBuilder::<0>::destroy(this)
    }
}

impl ExecutionContextDescription {
    #[inline]
    pub unsafe fn create() -> ExecutionContextDescriptionBuilder<0> { ExecutionContextDescriptionBuilder::<0>::new() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExecutionContextDescriptionVtable {
    pub append_serialized: unsafe fn(*const ExecutionContextDescription, *mut VectorWasmType),
    pub destroy: unsafe fn(*mut ExecutionContextDescription),
    pub delete: unsafe fn(*mut ExecutionContextDescription),
}

pub static EXECUTION_CONTEXT_DESCRIPTION_VTABLE: rt::Const<(rt::VTable<ExecutionContextDescriptionVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ExecutionContextDescriptionVtable {
            append_serialized: ExecutionContextDescription::append_serialized,
            destroy: ExecutionContextDescription::destroy,
            delete: |p0| unsafe {
                ExecutionContextDescription::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExceptionDetails {
    pub base: ProtocolObject<ExceptionDetails>,
    pub m_exception_id: i32,
    pub m_text: String16,
    pub m_line_number: i32,
    pub m_column_number: i32,
    pub m_script_id: optional_2<String16, OptionalMoveBaseString16>,
    pub m_url: optional_2<String16, OptionalMoveBaseString16>,
    pub m_stack_trace: UniquePtrStackTrace_2,
    pub m_exception: UniquePtrRemoteObject_2,
    pub m_execution_context_id: optional<i32>,
    pub m_exception_meta_data: UniquePtrDictionaryValue,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExceptionDetailsBuilder<const STATE: i32> {
    pub m_result: UniquePtrExceptionDetails,
}

impl ExceptionDetailsBuilder<30> {
    #[inline]
    pub unsafe fn build(this: *mut Self) -> UniquePtrExceptionDetails {
        UniquePtrExceptionDetails::new_move(&raw mut (*this).m_result)
    }
}

impl ExceptionDetailsBuilder<0> {
    #[inline]
    pub unsafe fn new() -> Self {
        let p = rt::operator_new(size_of::<ExceptionDetails>()) as *mut ExceptionDetails;
        ExceptionDetails::construct(p);
        Self { m_result: UniquePtrExceptionDetails::with_p(p) }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        UniquePtrExceptionDetails::destroy::<(), (), ()>(&raw mut (*this).m_result);
    }

    /// Defined below
    #[inline]
    pub unsafe fn set_exception_id(this: *mut Self, value: i32) -> *mut ExceptionDetailsBuilder<2> {
        ExceptionDetails::set_exception_id((*this).m_result.arrow(), value);
        Self::cast_state::<2>(this)
    }
}

impl<const STATE: i32> ExceptionDetailsBuilder<STATE> {
    #[inline]
    pub unsafe fn cast_state<const N: i32>(this: *mut Self) -> *mut ExceptionDetailsBuilder<N> {
        this as *mut ExceptionDetailsBuilder<N>
    }
}

impl rt::Destroy for ExceptionDetailsBuilder<0> {
    #[inline(always)]
    unsafe fn destroy(this: *mut ExceptionDetailsBuilder<0>) { ExceptionDetailsBuilder::<0>::destroy(this) }
}

impl ExceptionDetails {
    #[inline]
    pub unsafe fn create() -> ExceptionDetailsBuilder<0> { ExceptionDetailsBuilder::<0>::new() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExceptionDetailsVtable {
    pub append_serialized: unsafe fn(*const ExceptionDetails, *mut VectorWasmType),
    pub destroy: unsafe fn(*mut ExceptionDetails),
    pub delete: unsafe fn(*mut ExceptionDetails),
}

pub static EXCEPTION_DETAILS_VTABLE: rt::Const<(rt::VTable<ExceptionDetailsVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ExceptionDetailsVtable {
        append_serialized: ExceptionDetails::append_serialized,
        destroy: ExceptionDetails::destroy,
        delete: |p0| unsafe {
            ExceptionDetails::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallFrame {
    pub base: ProtocolObject<CallFrame>,
    pub m_function_name: String16,
    pub m_script_id: String16,
    pub m_url: String16,
    pub m_line_number: i32,
    pub m_column_number: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallFrameBuilder<const STATE: i32> {
    pub m_result: UniquePtrCallFrame_2,
}

impl CallFrameBuilder<62> {
    #[inline]
    pub unsafe fn build(this: *mut Self) -> UniquePtrCallFrame_2 {
        UniquePtrCallFrame_2::new_move(&raw mut (*this).m_result)
    }
}

impl CallFrameBuilder<0> {
    #[inline]
    pub unsafe fn new() -> Self {
        let p = rt::operator_new(size_of::<CallFrame>()) as *mut CallFrame;
        CallFrame::construct(p);
        Self { m_result: UniquePtrCallFrame_2::with_p(p) }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { UniquePtrCallFrame_2::destroy::<(), (), ()>(&raw mut (*this).m_result); }

    /// Defined below
    #[inline]
    pub unsafe fn set_function_name(this: *mut Self, value: *const String16) -> *mut CallFrameBuilder<2> {
        CallFrame::set_function_name((*this).m_result.arrow(), value);
        Self::cast_state::<2>(this)
    }
}

impl<const STATE: i32> CallFrameBuilder<STATE> {
    #[inline]
    pub unsafe fn cast_state<const N: i32>(this: *mut Self) -> *mut CallFrameBuilder<N> {
        this as *mut CallFrameBuilder<N>
    }
}

impl rt::Destroy for CallFrameBuilder<0> {
    #[inline(always)]
    unsafe fn destroy(this: *mut CallFrameBuilder<0>) { CallFrameBuilder::<0>::destroy(this) }
}

impl CallFrame {
    #[inline]
    pub unsafe fn create() -> CallFrameBuilder<0> { CallFrameBuilder::<0>::new() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallFrameVtable {
    pub append_serialized: unsafe fn(*const CallFrame, *mut VectorWasmType),
    pub destroy: unsafe fn(*mut CallFrame),
    pub delete: unsafe fn(*mut CallFrame),
}

pub static CALL_FRAME_VTABLE: rt::Const<(rt::VTable<CallFrameVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CallFrameVtable {
        append_serialized: CallFrame::append_serialized,
        destroy: CallFrame::destroy,
        delete: |p0| unsafe {
            CallFrame::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StackTrace {
    pub base_protocol_object: ProtocolObject<StackTrace>,
    pub base_stack_trace: Runtime::StackTrace,
    pub m_description: optional_2<String16, OptionalMoveBaseString16>,
    pub m_call_frames: UniquePtrCallFrameUniquePtrVector_2,
    pub m_parent: UniquePtrStackTrace_2,
    pub m_parent_id: UniquePtrStackTraceId_2,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StackTraceBuilder<const STATE: i32> {
    pub m_result: UniquePtrStackTrace_2,
}

impl StackTraceBuilder<2> {
    #[inline]
    pub unsafe fn build(this: *mut Self) -> UniquePtrStackTrace_2 {
        UniquePtrStackTrace_2::new_move(&raw mut (*this).m_result)
    }
}

impl StackTraceBuilder<0> {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            m_result: UniquePtrStackTrace_2::with_p(rt::new_at(
                rt::operator_new(size_of::<StackTrace>()) as *mut StackTrace,
                StackTrace::new(),
            )),
        }
    }

    #[inline]
    pub unsafe fn cast_state(this: *mut Self) -> *mut StackTraceBuilder<2> { this as *mut StackTraceBuilder<2> }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { UniquePtrStackTrace_2::destroy::<(), (), ()>(&raw mut (*this).m_result); }

    /// Defined below
    #[inline]
    pub unsafe fn set_call_frames(
        this: *mut Self,
        mut value: UniquePtrCallFrameUniquePtrVector_2,
    ) -> *mut StackTraceBuilder<2> {
        let _value = rt::guard(&raw mut value);
        StackTrace::set_call_frames(
            (*this).m_result.arrow(),
            UniquePtrCallFrameUniquePtrVector_2::new_move(&raw mut value),
        );
        Self::cast_state(this)
    }
}

impl rt::Destroy for StackTraceBuilder<0> {
    #[inline(always)]
    unsafe fn destroy(this: *mut StackTraceBuilder<0>) { StackTraceBuilder::<0>::destroy(this) }
}

impl StackTrace {
    #[inline]
    pub unsafe fn create() -> StackTraceBuilder<0> { StackTraceBuilder::<0>::new() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StackTraceVtable {
    pub append_serialized: unsafe fn(*const StackTrace, *mut VectorWasmType),
    pub destroy: unsafe fn(*mut StackTrace),
    pub delete: unsafe fn(*mut StackTrace),
}

pub static STACK_TRACE_VTABLE: rt::Const<(rt::VTable<StackTraceVtable>, rt::VTable<Runtime::StackTraceVtable>)> =
    rt::Const::new((
        rt::VTable {
            offset_to_top: 0,
            type_info: std::ptr::null(),
            slots: StackTraceVtable {
                append_serialized: StackTrace::append_serialized,
                destroy: StackTrace::destroy,
                delete: |p0| unsafe {
                    StackTrace::destroy(p0);
                    rt::operator_delete(p0 as *mut rt::c_void);
                },
            },
        },
        rt::VTable {
            offset_to_top: -(offset_of!(StackTrace, base_stack_trace) as isize),
            type_info: std::ptr::null(),
            slots: Runtime::StackTraceVtable {
                append_serialized: |p0, p1| unsafe {
                    StackTrace::append_serialized(
                        (p0 as *const u8).sub(offset_of!(StackTrace, base_stack_trace)) as *const StackTrace,
                        p1,
                    )
                },
                destroy: |p0| unsafe {
                    StackTrace::destroy((p0 as *mut u8).sub(offset_of!(StackTrace, base_stack_trace)) as *mut StackTrace)
                },
                delete: |p0| unsafe {
                    StackTrace::destroy(
                        (p0 as *mut u8).sub(offset_of!(StackTrace, base_stack_trace)) as *mut StackTrace
                    );
                    rt::operator_delete(
                        (p0 as *mut u8).sub(offset_of!(StackTrace, base_stack_trace)) as *mut rt::c_void
                    );
                },
            },
        },
    ));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StackTraceId {
    pub base_protocol_object: ProtocolObject<StackTraceId>,
    pub base_stack_trace_id: Runtime::StackTraceId,
    pub m_id: String16,
    pub m_debugger_id: optional_2<String16, OptionalMoveBaseString16>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StackTraceIdBuilder<const STATE: i32> {
    pub m_result: UniquePtrStackTraceId_2,
}

impl StackTraceIdBuilder<2> {
    #[inline]
    pub unsafe fn build(this: *mut Self) -> UniquePtrStackTraceId_2 {
        UniquePtrStackTraceId_2::new_move(&raw mut (*this).m_result)
    }

    /// Defined below
    #[inline]
    pub unsafe fn set_debugger_id(this: *mut Self, value: *const String16) -> *mut Self {
        StackTraceId::set_debugger_id((*this).m_result.arrow(), value);
        this
    }
}

impl StackTraceIdBuilder<0> {
    #[inline]
    pub unsafe fn new() -> Self {
        let p = rt::operator_new(size_of::<StackTraceId>()) as *mut StackTraceId;
        StackTraceId::construct(p);
        Self { m_result: UniquePtrStackTraceId_2::with_p(p) }
    }

    #[inline]
    pub unsafe fn cast_state(this: *mut Self) -> *mut StackTraceIdBuilder<2> { this as *mut StackTraceIdBuilder<2> }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        UniquePtrStackTraceId_2::destroy::<(), (), ()>(&raw mut (*this).m_result);
    }

    /// Defined below
    #[inline]
    pub unsafe fn set_id(this: *mut Self, value: *const String16) -> *mut StackTraceIdBuilder<2> {
        StackTraceId::set_id((*this).m_result.arrow(), value);
        Self::cast_state(this)
    }
}

impl rt::Destroy for StackTraceIdBuilder<0> {
    #[inline(always)]
    unsafe fn destroy(this: *mut StackTraceIdBuilder<0>) { StackTraceIdBuilder::<0>::destroy(this) }
}

impl StackTraceId {
    #[inline]
    pub unsafe fn get_id(ret: *mut String16, this: *mut Self) {
        String16::construct_copy(ret, &raw const (*this).m_id);
    }

    #[inline]
    pub unsafe fn has_debugger_id(this: *mut Self) -> bool {
        optional_2::<String16, OptionalMoveBaseString16>::to_bool(&raw const (*this).m_debugger_id)
    }

    #[inline]
    pub unsafe fn get_debugger_id(ret: *mut String16, this: *const Self, default_value: *const String16) {
        optional_2::<String16, OptionalMoveBaseString16>::value_or::<*const String16>(
            ret,
            &raw const (*this).m_debugger_id,
            default_value,
        );
    }

    #[inline]
    pub unsafe fn create() -> StackTraceIdBuilder<0> { StackTraceIdBuilder::<0>::new() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StackTraceIdVtable {
    pub append_serialized: unsafe fn(*const StackTraceId, *mut VectorWasmType),
    pub destroy: unsafe fn(*mut StackTraceId),
    pub delete: unsafe fn(*mut StackTraceId),
}

pub static STACK_TRACE_ID_VTABLE: rt::Const<(rt::VTable<StackTraceIdVtable>, rt::VTable<Runtime::StackTraceIdVtable>)> =
    rt::Const::new((
        rt::VTable {
            offset_to_top: 0,
            type_info: std::ptr::null(),
            slots: StackTraceIdVtable {
                append_serialized: StackTraceId::append_serialized,
                destroy: StackTraceId::destroy,
                delete: |p0| unsafe {
                    StackTraceId::destroy(p0);
                    rt::operator_delete(p0 as *mut rt::c_void);
                },
            },
        },
        rt::VTable {
            offset_to_top: -(offset_of!(StackTraceId, base_stack_trace_id) as isize),
            type_info: std::ptr::null(),
            slots: Runtime::StackTraceIdVtable {
                append_serialized: |p0, p1| unsafe {
                    StackTraceId::append_serialized(
                        (p0 as *const u8).sub(offset_of!(StackTraceId, base_stack_trace_id)) as *const StackTraceId,
                        p1,
                    )
                },
                destroy: |p0| unsafe {
                    StackTraceId::destroy(
                        (p0 as *mut u8).sub(offset_of!(StackTraceId, base_stack_trace_id)) as *mut StackTraceId
                    )
                },
                delete: |p0| unsafe {
                    StackTraceId::destroy(
                        (p0 as *mut u8).sub(offset_of!(StackTraceId, base_stack_trace_id)) as *mut StackTraceId
                    );
                    rt::operator_delete(
                        (p0 as *mut u8).sub(offset_of!(StackTraceId, base_stack_trace_id)) as *mut rt::c_void
                    );
                },
            },
        },
    ));

impl SerializationOptions {
    /// Defined below
    /// ------------- Type and builder method definitions.
    ///
    /// These methods separate from the type declaration because of
    /// https://github.com/llvm/llvm-project/issues/59966. The DevTools protocol has
    /// mutually recursive types, so we cannot simply reorder the types.
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.base.vptr = &raw const SERIALIZATION_OPTIONS_VTABLE.0.0.slots as *const rt::Table;
        UniquePtrDictionaryValue::destroy::<(), (), ()>(&raw mut (*this).m_additional_parameters);
        String16::destroy(&raw mut (*this).m_serialization);
        ProtocolObject::<Self>::destroy(this as *mut ProtocolObject<Self>);
    }

    /// Defined below
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        *(this as *mut ProtocolObject<Self>) = ProtocolObject::<Self>::new();
        (*this).base.base.vptr = &raw const SERIALIZATION_OPTIONS_VTABLE.0.0.slots as *const rt::Table;
        String16::construct(&raw mut (*this).m_serialization);
        (*this).m_max_depth = optional::<i32>::new_2();
        (*this).m_additional_parameters = UniquePtrDictionaryValue::new();
    }
}

impl Construct for SerializationOptions {
    #[inline(always)]
    unsafe fn construct(this: *mut Self) { SerializationOptions::construct(this) }
}

impl DeepSerializedValue {
    /// Defined below
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.base.vptr = &raw const DEEP_SERIALIZED_VALUE_VTABLE.0.0.slots as *const rt::Table;
        optional_2::<String16, OptionalMoveBaseString16>::destroy(&raw mut (*this).m_object_id);
        UniquePtrValue::destroy::<(), (), ()>(&raw mut (*this).m_value);
        String16::destroy(&raw mut (*this).m_type);
        ProtocolObject::<Self>::destroy(this as *mut ProtocolObject<Self>);
    }

    /// Defined below
    #[inline]
    pub unsafe fn set_type(this: *mut Self, value: *const String16) {
        String16::assign(&raw mut (*this).m_type, value);
    }

    /// Defined below
    #[inline]
    pub unsafe fn set_value(this: *mut Self, mut value: UniquePtrValue) {
        let _value = rt::guard(&raw mut value);
        UniquePtrValue::assign_move::<(), ()>(&raw mut (*this).m_value, &raw mut value);
    }

    /// Defined below
    #[inline]
    pub unsafe fn set_weak_local_object_reference(this: *mut Self, value: i32) {
        (*this).m_weak_local_object_reference = optional::<i32>::from_v_ref(value);
    }

    /// Defined below
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        *(this as *mut ProtocolObject<Self>) = ProtocolObject::<Self>::new();
        (*this).base.base.vptr = &raw const DEEP_SERIALIZED_VALUE_VTABLE.0.0.slots as *const rt::Table;
        String16::construct(&raw mut (*this).m_type);
        (*this).m_value = UniquePtrValue::new();
        (*this).m_object_id = optional_2::<String16, OptionalMoveBaseString16>::new();
        (*this).m_weak_local_object_reference = optional::<i32>::new_2();
    }
}

impl Construct for DeepSerializedValue {
    #[inline(always)]
    unsafe fn construct(this: *mut Self) { DeepSerializedValue::construct(this) }
}

impl RemoteObject {
    /// Defined below
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base_protocol_object.base.vptr = &raw const REMOTE_OBJECT_VTABLE.0.0.slots as *const rt::Table;
        (*this).base_remote_object.base.vptr = &raw const REMOTE_OBJECT_VTABLE.0.1.slots as *const rt::Table;
        UniquePtrCustomPreview::destroy::<(), (), ()>(&raw mut (*this).m_custom_preview);
        UniquePtrObjectPreview::destroy::<(), (), ()>(&raw mut (*this).m_preview);
        optional_2::<String16, OptionalMoveBaseString16>::destroy(&raw mut (*this).m_object_id);
        UniquePtrDeepSerializedValue_2::destroy::<(), (), ()>(&raw mut (*this).m_deep_serialized_value);
        optional_2::<String16, OptionalMoveBaseString16>::destroy(&raw mut (*this).m_description);
        optional_2::<String16, OptionalMoveBaseString16>::destroy(&raw mut (*this).m_unserializable_value);
        UniquePtrValue::destroy::<(), (), ()>(&raw mut (*this).m_value);
        optional_2::<String16, OptionalMoveBaseString16>::destroy(&raw mut (*this).m_class_name);
        optional_2::<String16, OptionalMoveBaseString16>::destroy(&raw mut (*this).m_subtype);
        String16::destroy(&raw mut (*this).m_type);
        Runtime::RemoteObject::destroy(&raw mut (*this).base_remote_object);
        ProtocolObject::<Self>::destroy(this as *mut ProtocolObject<Self>);
    }

    /// Defined below
    #[inline]
    pub unsafe fn set_type(this: *mut Self, value: *const String16) {
        String16::assign(&raw mut (*this).m_type, value);
    }

    /// Defined below
    #[inline]
    pub unsafe fn set_subtype(this: *mut Self, value: *const String16) {
        optional_2::<String16, OptionalMoveBaseString16>::assign_v::<*const String16>(
            &raw mut (*this).m_subtype,
            value,
        );
    }

    /// Defined below
    #[inline]
    pub unsafe fn set_class_name(this: *mut Self, value: *const String16) {
        optional_2::<String16, OptionalMoveBaseString16>::assign_v::<*const String16>(
            &raw mut (*this).m_class_name,
            value,
        );
    }

    /// Defined below
    #[inline]
    pub unsafe fn set_value(this: *mut Self, mut value: UniquePtrValue) {
        let _value = rt::guard(&raw mut value);
        UniquePtrValue::assign_move::<(), ()>(&raw mut (*this).m_value, &raw mut value);
    }

    /// Defined below
    #[inline]
    pub unsafe fn set_unserializable_value(this: *mut Self, value: *const String16) {
        optional_2::<String16, OptionalMoveBaseString16>::assign_v::<*const String16>(
            &raw mut (*this).m_unserializable_value,
            value,
        );
    }

    /// Defined below
    #[inline]
    pub unsafe fn set_description(this: *mut Self, value: *const String16) {
        optional_2::<String16, OptionalMoveBaseString16>::assign_v::<*const String16>(
            &raw mut (*this).m_description,
            value,
        );
    }

    /// Defined below
    #[inline]
    pub unsafe fn set_deep_serialized_value(this: *mut Self, mut value: UniquePtrDeepSerializedValue_2) {
        let _value = rt::guard(&raw mut value);
        UniquePtrDeepSerializedValue_2::assign_move::<(), ()>(&raw mut (*this).m_deep_serialized_value, &raw mut value);
    }

    /// Defined below
    #[inline]
    pub unsafe fn set_object_id(this: *mut Self, value: *const String16) {
        optional_2::<String16, OptionalMoveBaseString16>::assign_v::<*const String16>(
            &raw mut (*this).m_object_id,
            value,
        );
    }

    /// Defined below
    #[inline]
    pub unsafe fn set_preview(this: *mut Self, mut value: UniquePtrObjectPreview) {
        let _value = rt::guard(&raw mut value);
        UniquePtrObjectPreview::assign_move::<(), ()>(&raw mut (*this).m_preview, &raw mut value);
    }

    /// Defined below
    #[inline]
    pub unsafe fn set_custom_preview(this: *mut Self, mut value: UniquePtrCustomPreview) {
        let _value = rt::guard(&raw mut value);
        UniquePtrCustomPreview::assign_move::<(), ()>(&raw mut (*this).m_custom_preview, &raw mut value);
    }

    /// Defined below
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        *(this as *mut ProtocolObject<Self>) = ProtocolObject::<Self>::new();
        (*this).base_remote_object = Runtime::RemoteObject::new();
        (*this).base_protocol_object.base.vptr = &raw const REMOTE_OBJECT_VTABLE.0.0.slots as *const rt::Table;
        (*this).base_remote_object.base.vptr = &raw const REMOTE_OBJECT_VTABLE.0.1.slots as *const rt::Table;
        String16::construct(&raw mut (*this).m_type);
        (*this).m_subtype = optional_2::<String16, OptionalMoveBaseString16>::new();
        (*this).m_class_name = optional_2::<String16, OptionalMoveBaseString16>::new();
        (*this).m_value = UniquePtrValue::new();
        (*this).m_unserializable_value = optional_2::<String16, OptionalMoveBaseString16>::new();
        (*this).m_description = optional_2::<String16, OptionalMoveBaseString16>::new();
        (*this).m_deep_serialized_value = UniquePtrDeepSerializedValue_2::new();
        (*this).m_object_id = optional_2::<String16, OptionalMoveBaseString16>::new();
        (*this).m_preview = UniquePtrObjectPreview::new();
        (*this).m_custom_preview = UniquePtrCustomPreview::new();
    }
}

impl Construct for RemoteObject {
    #[inline(always)]
    unsafe fn construct(this: *mut Self) { RemoteObject::construct(this) }
}

impl CustomPreview {
    /// Defined below
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.base.vptr = &raw const CUSTOM_PREVIEW_VTABLE.0.0.slots as *const rt::Table;
        optional_2::<String16, OptionalMoveBaseString16>::destroy(&raw mut (*this).m_body_getter_id);
        String16::destroy(&raw mut (*this).m_header);
        ProtocolObject::<Self>::destroy(this as *mut ProtocolObject<Self>);
    }

    /// Defined below
    #[inline]
    pub unsafe fn set_header(this: *mut Self, value: *const String16) {
        String16::assign(&raw mut (*this).m_header, value);
    }

    /// Defined below
    #[inline]
    pub unsafe fn set_body_getter_id(this: *mut Self, value: *const String16) {
        optional_2::<String16, OptionalMoveBaseString16>::assign_v::<*const String16>(
            &raw mut (*this).m_body_getter_id,
            value,
        );
    }

    /// Defined below
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        *(this as *mut ProtocolObject<Self>) = ProtocolObject::<Self>::new();
        (*this).base.base.vptr = &raw const CUSTOM_PREVIEW_VTABLE.0.0.slots as *const rt::Table;
        String16::construct(&raw mut (*this).m_header);
        (*this).m_body_getter_id = optional_2::<String16, OptionalMoveBaseString16>::new();
    }
}

impl Construct for CustomPreview {
    #[inline(always)]
    unsafe fn construct(this: *mut Self) { CustomPreview::construct(this) }
}

impl ObjectPreview {
    /// Defined below
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.base.vptr = &raw const OBJECT_PREVIEW_VTABLE.0.0.slots as *const rt::Table;
        UniquePtrEntryPreviewUniquePtrVector::destroy_6(&raw mut (*this).m_entries);
        UniquePtrPropertyPreviewUniquePtrVector::destroy_6(&raw mut (*this).m_properties);
        optional_2::<String16, OptionalMoveBaseString16>::destroy(&raw mut (*this).m_description);
        optional_2::<String16, OptionalMoveBaseString16>::destroy(&raw mut (*this).m_subtype);
        String16::destroy(&raw mut (*this).m_type);
        ProtocolObject::<Self>::destroy(this as *mut ProtocolObject<Self>);
    }

    /// Defined below
    #[inline]
    pub unsafe fn set_type(this: *mut Self, value: *const String16) {
        String16::assign(&raw mut (*this).m_type, value);
    }

    /// Defined below
    #[inline]
    pub unsafe fn set_subtype(this: *mut Self, value: *const String16) {
        optional_2::<String16, OptionalMoveBaseString16>::assign_v::<*const String16>(
            &raw mut (*this).m_subtype,
            value,
        );
    }

    /// Defined below
    #[inline]
    pub unsafe fn set_description(this: *mut Self, value: *const String16) {
        optional_2::<String16, OptionalMoveBaseString16>::assign_v::<*const String16>(
            &raw mut (*this).m_description,
            value,
        );
    }

    /// Defined below
    #[inline]
    pub unsafe fn set_overflow(this: *mut Self, value: bool) { (*this).m_overflow = value; }

    /// Defined below
    #[inline]
    pub unsafe fn set_properties(this: *mut Self, mut value: UniquePtrPropertyPreviewUniquePtrVector) {
        let _value = rt::guard(&raw mut value);
        UniquePtrPropertyPreviewUniquePtrVector::assign_move_vector_unique_ptr_move(
            &raw mut (*this).m_properties,
            &raw mut value,
        );
    }

    /// Defined below
    #[inline]
    pub unsafe fn set_entries(this: *mut Self, mut value: UniquePtrEntryPreviewUniquePtrVector) {
        let _value = rt::guard(&raw mut value);
        UniquePtrEntryPreviewUniquePtrVector::assign_move_vector_unique_ptr_move(
            &raw mut (*this).m_entries,
            &raw mut value,
        );
    }
}

impl ObjectPreviewBuilder<2> {
    /// Defined below
    #[inline]
    pub unsafe fn set_description(this: *mut Self, value: *const String16) -> *mut Self {
        ObjectPreview::set_description((*this).m_result.arrow(), value);
        this
    }

    /// Defined below
    #[inline]
    pub unsafe fn set_overflow(this: *mut Self, value: bool) -> *mut ObjectPreviewBuilder<6> {
        ObjectPreview::set_overflow((*this).m_result.arrow(), value);
        Self::cast_state::<6>(this)
    }
}

impl ObjectPreviewBuilder<6> {
    /// Defined below
    #[inline]
    pub unsafe fn set_properties(
        this: *mut Self,
        mut value: UniquePtrPropertyPreviewUniquePtrVector,
    ) -> *mut ObjectPreviewBuilder<14> {
        let _value = rt::guard(&raw mut value);
        ObjectPreview::set_properties(
            (*this).m_result.arrow(),
            UniquePtrPropertyPreviewUniquePtrVector::new_move(&raw mut value),
        );
        Self::cast_state::<14>(this)
    }
}

impl ObjectPreview {
    /// Defined below
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        *(this as *mut ProtocolObject<Self>) = ProtocolObject::<Self>::new();
        (*this).base.base.vptr = &raw const OBJECT_PREVIEW_VTABLE.0.0.slots as *const rt::Table;
        String16::construct(&raw mut (*this).m_type);
        (*this).m_subtype = optional_2::<String16, OptionalMoveBaseString16>::new();
        (*this).m_description = optional_2::<String16, OptionalMoveBaseString16>::new();
        (*this).m_properties = UniquePtrPropertyPreviewUniquePtrVector::new();
        (*this).m_entries = UniquePtrEntryPreviewUniquePtrVector::new();
        (*this).m_overflow = false;
    }
}

impl Construct for ObjectPreview {
    #[inline(always)]
    unsafe fn construct(this: *mut Self) { ObjectPreview::construct(this) }
}

impl PropertyPreview {
    /// Defined below
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.base.vptr = &raw const PROPERTY_PREVIEW_VTABLE.0.0.slots as *const rt::Table;
        optional_2::<String16, OptionalMoveBaseString16>::destroy(&raw mut (*this).m_subtype);
        UniquePtrObjectPreview::destroy::<(), (), ()>(&raw mut (*this).m_value_preview);
        optional_2::<String16, OptionalMoveBaseString16>::destroy(&raw mut (*this).m_value);
        String16::destroy(&raw mut (*this).m_type);
        String16::destroy(&raw mut (*this).m_name);
        ProtocolObject::<Self>::destroy(this as *mut ProtocolObject<Self>);
    }

    /// Defined below
    #[inline]
    pub unsafe fn set_name(this: *mut Self, value: *const String16) {
        String16::assign(&raw mut (*this).m_name, value);
    }

    /// Defined below
    #[inline]
    pub unsafe fn set_type(this: *mut Self, value: *const String16) {
        String16::assign(&raw mut (*this).m_type, value);
    }

    /// Defined below
    #[inline]
    pub unsafe fn set_value(this: *mut Self, value: *const String16) {
        optional_2::<String16, OptionalMoveBaseString16>::assign_v::<*const String16>(&raw mut (*this).m_value, value);
    }

    /// Defined below
    #[inline]
    pub unsafe fn set_value_preview(this: *mut Self, mut value: UniquePtrObjectPreview) {
        let _value = rt::guard(&raw mut value);
        UniquePtrObjectPreview::assign_move::<(), ()>(&raw mut (*this).m_value_preview, &raw mut value);
    }

    /// Defined below
    #[inline]
    pub unsafe fn set_subtype(this: *mut Self, value: *const String16) {
        optional_2::<String16, OptionalMoveBaseString16>::assign_v::<*const String16>(
            &raw mut (*this).m_subtype,
            value,
        );
    }
}

impl PropertyPreviewBuilder<2> {
    /// Defined below
    #[inline]
    pub unsafe fn set_type(this: *mut Self, value: *const String16) -> *mut PropertyPreviewBuilder<6> {
        PropertyPreview::set_type((*this).m_result.arrow(), value);
        Self::cast_state::<6>(this)
    }
}

impl PropertyPreview {
    /// Defined below
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        *(this as *mut ProtocolObject<Self>) = ProtocolObject::<Self>::new();
        (*this).base.base.vptr = &raw const PROPERTY_PREVIEW_VTABLE.0.0.slots as *const rt::Table;
        String16::construct(&raw mut (*this).m_name);
        String16::construct(&raw mut (*this).m_type);
        (*this).m_value = optional_2::<String16, OptionalMoveBaseString16>::new();
        (*this).m_value_preview = UniquePtrObjectPreview::new();
        (*this).m_subtype = optional_2::<String16, OptionalMoveBaseString16>::new();
    }
}

impl Construct for PropertyPreview {
    #[inline(always)]
    unsafe fn construct(this: *mut Self) { PropertyPreview::construct(this) }
}

impl EntryPreview {
    /// Defined below
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.base.vptr = &raw const ENTRY_PREVIEW_VTABLE.0.0.slots as *const rt::Table;
        UniquePtrObjectPreview::destroy::<(), (), ()>(&raw mut (*this).m_value);
        UniquePtrObjectPreview::destroy::<(), (), ()>(&raw mut (*this).m_key);
        ProtocolObject::<Self>::destroy(this as *mut ProtocolObject<Self>);
    }

    /// Defined below
    #[inline]
    pub unsafe fn set_key(this: *mut Self, mut value: UniquePtrObjectPreview) {
        let _value = rt::guard(&raw mut value);
        UniquePtrObjectPreview::assign_move::<(), ()>(&raw mut (*this).m_key, &raw mut value);
    }

    /// Defined below
    #[inline]
    pub unsafe fn set_value(this: *mut Self, mut value: UniquePtrObjectPreview) {
        let _value = rt::guard(&raw mut value);
        UniquePtrObjectPreview::assign_move::<(), ()>(&raw mut (*this).m_value, &raw mut value);
    }

    /// Defined below
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self {
            base: ProtocolObject::<Self>::new(),
            m_key: UniquePtrObjectPreview::new(),
            m_value: UniquePtrObjectPreview::new(),
        };
        this.base.base.vptr = &raw const ENTRY_PREVIEW_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl New for EntryPreview {
    #[inline(always)]
    unsafe fn new() -> Self { EntryPreview::new() }
}

impl PropertyDescriptor {
    /// Defined below
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.base.vptr = &raw const PROPERTY_DESCRIPTOR_VTABLE.0.0.slots as *const rt::Table;
        UniquePtrRemoteObject_2::destroy::<(), (), ()>(&raw mut (*this).m_symbol);
        UniquePtrRemoteObject_2::destroy::<(), (), ()>(&raw mut (*this).m_set);
        UniquePtrRemoteObject_2::destroy::<(), (), ()>(&raw mut (*this).m_get);
        UniquePtrRemoteObject_2::destroy::<(), (), ()>(&raw mut (*this).m_value);
        String16::destroy(&raw mut (*this).m_name);
        ProtocolObject::<Self>::destroy(this as *mut ProtocolObject<Self>);
    }

    /// Defined below
    #[inline]
    pub unsafe fn set_name(this: *mut Self, value: *const String16) {
        String16::assign(&raw mut (*this).m_name, value);
    }

    /// Defined below
    #[inline]
    pub unsafe fn set_value(this: *mut Self, mut value: UniquePtrRemoteObject_2) {
        let _value = rt::guard(&raw mut value);
        UniquePtrRemoteObject_2::assign_move::<(), ()>(&raw mut (*this).m_value, &raw mut value);
    }

    /// Defined below
    #[inline]
    pub unsafe fn set_writable(this: *mut Self, value: bool) {
        (*this).m_writable = optional::<bool>::from_v_ref(value);
    }

    /// Defined below
    #[inline]
    pub unsafe fn set_get(this: *mut Self, mut value: UniquePtrRemoteObject_2) {
        let _value = rt::guard(&raw mut value);
        UniquePtrRemoteObject_2::assign_move::<(), ()>(&raw mut (*this).m_get, &raw mut value);
    }

    /// Defined below
    #[inline]
    pub unsafe fn set_set(this: *mut Self, mut value: UniquePtrRemoteObject_2) {
        let _value = rt::guard(&raw mut value);
        UniquePtrRemoteObject_2::assign_move::<(), ()>(&raw mut (*this).m_set, &raw mut value);
    }

    /// Defined below
    #[inline]
    pub unsafe fn set_configurable(this: *mut Self, value: bool) { (*this).m_configurable = value; }

    /// Defined below
    #[inline]
    pub unsafe fn set_enumerable(this: *mut Self, value: bool) { (*this).m_enumerable = value; }

    /// Defined below
    #[inline]
    pub unsafe fn set_was_thrown(this: *mut Self, value: bool) {
        (*this).m_was_thrown = optional::<bool>::from_v_ref(value);
    }

    /// Defined below
    #[inline]
    pub unsafe fn set_is_own(this: *mut Self, value: bool) { (*this).m_is_own = optional::<bool>::from_v_ref(value); }

    /// Defined below
    #[inline]
    pub unsafe fn set_symbol(this: *mut Self, mut value: UniquePtrRemoteObject_2) {
        let _value = rt::guard(&raw mut value);
        UniquePtrRemoteObject_2::assign_move::<(), ()>(&raw mut (*this).m_symbol, &raw mut value);
    }
}

impl PropertyDescriptorBuilder<2> {
    /// Defined below
    #[inline]
    pub unsafe fn set_configurable(this: *mut Self, value: bool) -> *mut PropertyDescriptorBuilder<6> {
        PropertyDescriptor::set_configurable((*this).m_result.arrow(), value);
        Self::cast_state::<6>(this)
    }
}

impl PropertyDescriptorBuilder<6> {
    /// Defined below
    #[inline]
    pub unsafe fn set_enumerable(this: *mut Self, value: bool) -> *mut PropertyDescriptorBuilder<14> {
        PropertyDescriptor::set_enumerable((*this).m_result.arrow(), value);
        Self::cast_state::<14>(this)
    }
}

impl PropertyDescriptor {
    /// Defined below
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        *(this as *mut ProtocolObject<Self>) = ProtocolObject::<Self>::new();
        (*this).base.base.vptr = &raw const PROPERTY_DESCRIPTOR_VTABLE.0.0.slots as *const rt::Table;
        String16::construct(&raw mut (*this).m_name);
        (*this).m_value = UniquePtrRemoteObject_2::new();
        (*this).m_writable = optional::<bool>::new_bool();
        (*this).m_get = UniquePtrRemoteObject_2::new();
        (*this).m_set = UniquePtrRemoteObject_2::new();
        (*this).m_was_thrown = optional::<bool>::new_bool();
        (*this).m_is_own = optional::<bool>::new_bool();
        (*this).m_symbol = UniquePtrRemoteObject_2::new();
        (*this).m_configurable = false;
        (*this).m_enumerable = false;
    }
}

impl InternalPropertyDescriptor {
    /// Defined below
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.base.vptr = &raw const INTERNAL_PROPERTY_DESCRIPTOR_VTABLE.0.0.slots as *const rt::Table;
        UniquePtrRemoteObject_2::destroy::<(), (), ()>(&raw mut (*this).m_value);
        String16::destroy(&raw mut (*this).m_name);
        ProtocolObject::<Self>::destroy(this as *mut ProtocolObject<Self>);
    }

    /// Defined below
    #[inline]
    pub unsafe fn set_name(this: *mut Self, value: *const String16) {
        String16::assign(&raw mut (*this).m_name, value);
    }

    /// Defined below
    #[inline]
    pub unsafe fn set_value(this: *mut Self, mut value: UniquePtrRemoteObject_2) {
        let _value = rt::guard(&raw mut value);
        UniquePtrRemoteObject_2::assign_move::<(), ()>(&raw mut (*this).m_value, &raw mut value);
    }

    /// Defined below
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        *(this as *mut ProtocolObject<Self>) = ProtocolObject::<Self>::new();
        (*this).base.base.vptr = &raw const INTERNAL_PROPERTY_DESCRIPTOR_VTABLE.0.0.slots as *const rt::Table;
        String16::construct(&raw mut (*this).m_name);
        (*this).m_value = UniquePtrRemoteObject_2::new();
    }
}

impl PrivatePropertyDescriptor {
    /// Defined below
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.base.vptr = &raw const PRIVATE_PROPERTY_DESCRIPTOR_VTABLE.0.0.slots as *const rt::Table;
        UniquePtrRemoteObject_2::destroy::<(), (), ()>(&raw mut (*this).m_set);
        UniquePtrRemoteObject_2::destroy::<(), (), ()>(&raw mut (*this).m_get);
        UniquePtrRemoteObject_2::destroy::<(), (), ()>(&raw mut (*this).m_value);
        String16::destroy(&raw mut (*this).m_name);
        ProtocolObject::<Self>::destroy(this as *mut ProtocolObject<Self>);
    }

    /// Defined below
    #[inline]
    pub unsafe fn set_name(this: *mut Self, value: *const String16) {
        String16::assign(&raw mut (*this).m_name, value);
    }

    /// Defined below
    #[inline]
    pub unsafe fn set_value(this: *mut Self, mut value: UniquePtrRemoteObject_2) {
        let _value = rt::guard(&raw mut value);
        UniquePtrRemoteObject_2::assign_move::<(), ()>(&raw mut (*this).m_value, &raw mut value);
    }

    /// Defined below
    #[inline]
    pub unsafe fn set_get(this: *mut Self, mut value: UniquePtrRemoteObject_2) {
        let _value = rt::guard(&raw mut value);
        UniquePtrRemoteObject_2::assign_move::<(), ()>(&raw mut (*this).m_get, &raw mut value);
    }

    /// Defined below
    #[inline]
    pub unsafe fn set_set(this: *mut Self, mut value: UniquePtrRemoteObject_2) {
        let _value = rt::guard(&raw mut value);
        UniquePtrRemoteObject_2::assign_move::<(), ()>(&raw mut (*this).m_set, &raw mut value);
    }

    /// Defined below
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        *(this as *mut ProtocolObject<Self>) = ProtocolObject::<Self>::new();
        (*this).base.base.vptr = &raw const PRIVATE_PROPERTY_DESCRIPTOR_VTABLE.0.0.slots as *const rt::Table;
        String16::construct(&raw mut (*this).m_name);
        (*this).m_value = UniquePtrRemoteObject_2::new();
        (*this).m_get = UniquePtrRemoteObject_2::new();
        (*this).m_set = UniquePtrRemoteObject_2::new();
    }
}

impl CallArgument {
    /// Defined below
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.base.vptr = &raw const CALL_ARGUMENT_VTABLE.0.0.slots as *const rt::Table;
        optional_2::<String16, OptionalMoveBaseString16>::destroy(&raw mut (*this).m_object_id);
        optional_2::<String16, OptionalMoveBaseString16>::destroy(&raw mut (*this).m_unserializable_value);
        UniquePtrValue::destroy::<(), (), ()>(&raw mut (*this).m_value);
        ProtocolObject::<Self>::destroy(this as *mut ProtocolObject<Self>);
    }

    /// Defined below
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self {
            base: ProtocolObject::<Self>::new(),
            m_value: UniquePtrValue::new(),
            m_unserializable_value: optional_2::<String16, OptionalMoveBaseString16>::new(),
            m_object_id: optional_2::<String16, OptionalMoveBaseString16>::new(),
        };
        this.base.base.vptr = &raw const CALL_ARGUMENT_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl New for CallArgument {
    #[inline(always)]
    unsafe fn new() -> Self { CallArgument::new() }
}

impl ExecutionContextDescription {
    /// Defined below
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.base.vptr = &raw const EXECUTION_CONTEXT_DESCRIPTION_VTABLE.0.0.slots as *const rt::Table;
        UniquePtrDictionaryValue::destroy::<(), (), ()>(&raw mut (*this).m_aux_data);
        String16::destroy(&raw mut (*this).m_unique_id);
        String16::destroy(&raw mut (*this).m_name);
        String16::destroy(&raw mut (*this).m_origin);
        ProtocolObject::<Self>::destroy(this as *mut ProtocolObject<Self>);
    }

    /// Defined below
    #[inline]
    pub unsafe fn set_id(this: *mut Self, value: i32) { (*this).m_id = value; }

    /// Defined below
    #[inline]
    pub unsafe fn set_origin(this: *mut Self, value: *const String16) {
        String16::assign(&raw mut (*this).m_origin, value);
    }

    /// Defined below
    #[inline]
    pub unsafe fn set_name(this: *mut Self, value: *const String16) {
        String16::assign(&raw mut (*this).m_name, value);
    }

    /// Defined below
    #[inline]
    pub unsafe fn set_unique_id(this: *mut Self, value: *const String16) {
        String16::assign(&raw mut (*this).m_unique_id, value);
    }

    /// Defined below
    #[inline]
    pub unsafe fn set_aux_data(this: *mut Self, mut value: UniquePtrDictionaryValue) {
        let _value = rt::guard(&raw mut value);
        UniquePtrDictionaryValue::assign_move::<(), ()>(&raw mut (*this).m_aux_data, &raw mut value);
    }
}

impl ExecutionContextDescriptionBuilder<10> {
    /// Defined below
    #[inline]
    pub unsafe fn set_origin(this: *mut Self, value: *const String16) -> *mut ExecutionContextDescriptionBuilder<14> {
        ExecutionContextDescription::set_origin((*this).m_result.arrow(), value);
        Self::cast_state::<14>(this)
    }
}

impl ExecutionContextDescriptionBuilder<2> {
    /// Defined below
    #[inline]
    pub unsafe fn set_name(this: *mut Self, value: *const String16) -> *mut ExecutionContextDescriptionBuilder<10> {
        ExecutionContextDescription::set_name((*this).m_result.arrow(), value);
        Self::cast_state::<10>(this)
    }
}

impl ExecutionContextDescriptionBuilder<14> {
    /// Defined below
    #[inline]
    pub unsafe fn set_unique_id(
        this: *mut Self,
        value: *const String16,
    ) -> *mut ExecutionContextDescriptionBuilder<30> {
        ExecutionContextDescription::set_unique_id((*this).m_result.arrow(), value);
        Self::cast_state::<30>(this)
    }
}

impl ExecutionContextDescription {
    /// Defined below
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        *(this as *mut ProtocolObject<Self>) = ProtocolObject::<Self>::new();
        (*this).base.base.vptr = &raw const EXECUTION_CONTEXT_DESCRIPTION_VTABLE.0.0.slots as *const rt::Table;
        String16::construct(&raw mut (*this).m_origin);
        String16::construct(&raw mut (*this).m_name);
        String16::construct(&raw mut (*this).m_unique_id);
        (*this).m_aux_data = UniquePtrDictionaryValue::new();
        (*this).m_id = 0;
    }
}

impl ExceptionDetails {
    /// Defined below
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.base.vptr = &raw const EXCEPTION_DETAILS_VTABLE.0.0.slots as *const rt::Table;
        UniquePtrDictionaryValue::destroy::<(), (), ()>(&raw mut (*this).m_exception_meta_data);
        UniquePtrRemoteObject_2::destroy::<(), (), ()>(&raw mut (*this).m_exception);
        UniquePtrStackTrace_2::destroy::<(), (), ()>(&raw mut (*this).m_stack_trace);
        optional_2::<String16, OptionalMoveBaseString16>::destroy(&raw mut (*this).m_url);
        optional_2::<String16, OptionalMoveBaseString16>::destroy(&raw mut (*this).m_script_id);
        String16::destroy(&raw mut (*this).m_text);
        ProtocolObject::<Self>::destroy(this as *mut ProtocolObject<Self>);
    }

    /// Defined below
    #[inline]
    pub unsafe fn set_exception_id(this: *mut Self, value: i32) { (*this).m_exception_id = value; }

    /// Defined below
    #[inline]
    pub unsafe fn set_text(this: *mut Self, value: *const String16) {
        String16::assign(&raw mut (*this).m_text, value);
    }

    /// Defined below
    #[inline]
    pub unsafe fn set_line_number(this: *mut Self, value: i32) { (*this).m_line_number = value; }

    /// Defined below
    #[inline]
    pub unsafe fn set_column_number(this: *mut Self, value: i32) { (*this).m_column_number = value; }

    /// Defined below
    #[inline]
    pub unsafe fn set_script_id(this: *mut Self, value: *const String16) {
        optional_2::<String16, OptionalMoveBaseString16>::assign_v::<*const String16>(
            &raw mut (*this).m_script_id,
            value,
        );
    }

    /// Defined below
    #[inline]
    pub unsafe fn set_url(this: *mut Self, value: *const String16) {
        optional_2::<String16, OptionalMoveBaseString16>::assign_v::<*const String16>(&raw mut (*this).m_url, value);
    }

    /// Defined below
    #[inline]
    pub unsafe fn set_stack_trace(this: *mut Self, mut value: UniquePtrStackTrace_2) {
        let _value = rt::guard(&raw mut value);
        UniquePtrStackTrace_2::assign_move::<(), ()>(&raw mut (*this).m_stack_trace, &raw mut value);
    }

    /// Defined below
    #[inline]
    pub unsafe fn set_exception(this: *mut Self, mut value: UniquePtrRemoteObject_2) {
        let _value = rt::guard(&raw mut value);
        UniquePtrRemoteObject_2::assign_move::<(), ()>(&raw mut (*this).m_exception, &raw mut value);
    }

    /// Defined below
    #[inline]
    pub unsafe fn set_execution_context_id(this: *mut Self, value: i32) {
        (*this).m_execution_context_id = optional::<i32>::from_v_ref(value);
    }

    /// Defined below
    #[inline]
    pub unsafe fn set_exception_meta_data(this: *mut Self, mut value: UniquePtrDictionaryValue) {
        let _value = rt::guard(&raw mut value);
        UniquePtrDictionaryValue::assign_move::<(), ()>(&raw mut (*this).m_exception_meta_data, &raw mut value);
    }
}

impl ExceptionDetailsBuilder<2> {
    /// Defined below
    #[inline]
    pub unsafe fn set_text(this: *mut Self, value: *const String16) -> *mut ExceptionDetailsBuilder<6> {
        ExceptionDetails::set_text((*this).m_result.arrow(), value);
        Self::cast_state::<6>(this)
    }
}

impl ExceptionDetailsBuilder<6> {
    /// Defined below
    #[inline]
    pub unsafe fn set_line_number(this: *mut Self, value: i32) -> *mut ExceptionDetailsBuilder<14> {
        ExceptionDetails::set_line_number((*this).m_result.arrow(), value);
        Self::cast_state::<14>(this)
    }
}

impl ExceptionDetailsBuilder<14> {
    /// Defined below
    #[inline]
    pub unsafe fn set_column_number(this: *mut Self, value: i32) -> *mut ExceptionDetailsBuilder<30> {
        ExceptionDetails::set_column_number((*this).m_result.arrow(), value);
        Self::cast_state::<30>(this)
    }
}

impl ExceptionDetails {
    /// Defined below
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        *(this as *mut ProtocolObject<Self>) = ProtocolObject::<Self>::new();
        (*this).base.base.vptr = &raw const EXCEPTION_DETAILS_VTABLE.0.0.slots as *const rt::Table;
        String16::construct(&raw mut (*this).m_text);
        (*this).m_script_id = optional_2::<String16, OptionalMoveBaseString16>::new();
        (*this).m_url = optional_2::<String16, OptionalMoveBaseString16>::new();
        (*this).m_stack_trace = UniquePtrStackTrace_2::new();
        (*this).m_exception = UniquePtrRemoteObject_2::new();
        (*this).m_execution_context_id = optional::<i32>::new_2();
        (*this).m_exception_meta_data = UniquePtrDictionaryValue::new();
        (*this).m_exception_id = 0;
        (*this).m_line_number = 0;
        (*this).m_column_number = 0;
    }
}

impl CallFrame {
    /// Defined below
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.base.vptr = &raw const CALL_FRAME_VTABLE.0.0.slots as *const rt::Table;
        String16::destroy(&raw mut (*this).m_url);
        String16::destroy(&raw mut (*this).m_script_id);
        String16::destroy(&raw mut (*this).m_function_name);
        ProtocolObject::<Self>::destroy(this as *mut ProtocolObject<Self>);
    }

    /// Defined below
    #[inline]
    pub unsafe fn set_function_name(this: *mut Self, value: *const String16) {
        String16::assign(&raw mut (*this).m_function_name, value);
    }

    /// Defined below
    #[inline]
    pub unsafe fn set_script_id(this: *mut Self, value: *const String16) {
        String16::assign(&raw mut (*this).m_script_id, value);
    }

    /// Defined below
    #[inline]
    pub unsafe fn set_url(this: *mut Self, value: *const String16) { String16::assign(&raw mut (*this).m_url, value); }

    /// Defined below
    #[inline]
    pub unsafe fn set_line_number(this: *mut Self, value: i32) { (*this).m_line_number = value; }

    /// Defined below
    #[inline]
    pub unsafe fn set_column_number(this: *mut Self, value: i32) { (*this).m_column_number = value; }
}

impl CallFrameBuilder<2> {
    /// Defined below
    #[inline]
    pub unsafe fn set_script_id(this: *mut Self, value: *const String16) -> *mut CallFrameBuilder<6> {
        CallFrame::set_script_id((*this).m_result.arrow(), value);
        Self::cast_state::<6>(this)
    }
}

impl CallFrameBuilder<6> {
    /// Defined below
    #[inline]
    pub unsafe fn set_url(this: *mut Self, value: *const String16) -> *mut CallFrameBuilder<14> {
        CallFrame::set_url((*this).m_result.arrow(), value);
        Self::cast_state::<14>(this)
    }
}

impl CallFrameBuilder<14> {
    /// Defined below
    #[inline]
    pub unsafe fn set_line_number(this: *mut Self, value: i32) -> *mut CallFrameBuilder<30> {
        CallFrame::set_line_number((*this).m_result.arrow(), value);
        Self::cast_state::<30>(this)
    }
}

impl CallFrameBuilder<30> {
    /// Defined below
    #[inline]
    pub unsafe fn set_column_number(this: *mut Self, value: i32) -> *mut CallFrameBuilder<62> {
        CallFrame::set_column_number((*this).m_result.arrow(), value);
        Self::cast_state::<62>(this)
    }
}

impl CallFrame {
    /// Defined below
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        *(this as *mut ProtocolObject<Self>) = ProtocolObject::<Self>::new();
        (*this).base.base.vptr = &raw const CALL_FRAME_VTABLE.0.0.slots as *const rt::Table;
        String16::construct(&raw mut (*this).m_function_name);
        String16::construct(&raw mut (*this).m_script_id);
        String16::construct(&raw mut (*this).m_url);
        (*this).m_line_number = 0;
        (*this).m_column_number = 0;
    }
}

impl Construct for CallFrame {
    #[inline(always)]
    unsafe fn construct(this: *mut Self) { CallFrame::construct(this) }
}

impl StackTrace {
    /// Defined below
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base_protocol_object.base.vptr = &raw const STACK_TRACE_VTABLE.0.0.slots as *const rt::Table;
        (*this).base_stack_trace.base.vptr = &raw const STACK_TRACE_VTABLE.0.1.slots as *const rt::Table;
        UniquePtrStackTraceId_2::destroy::<(), (), ()>(&raw mut (*this).m_parent_id);
        UniquePtrStackTrace_2::destroy::<(), (), ()>(&raw mut (*this).m_parent);
        UniquePtrCallFrameUniquePtrVector_2::destroy_6(&raw mut (*this).m_call_frames);
        optional_2::<String16, OptionalMoveBaseString16>::destroy(&raw mut (*this).m_description);
        Runtime::StackTrace::destroy(&raw mut (*this).base_stack_trace);
        ProtocolObject::<Self>::destroy(this as *mut ProtocolObject<Self>);
    }

    /// Defined below
    #[inline]
    pub unsafe fn set_description(this: *mut Self, value: *const String16) {
        optional_2::<String16, OptionalMoveBaseString16>::assign_v::<*const String16>(
            &raw mut (*this).m_description,
            value,
        );
    }

    /// Defined below
    #[inline]
    pub unsafe fn set_call_frames(this: *mut Self, mut value: UniquePtrCallFrameUniquePtrVector_2) {
        let _value = rt::guard(&raw mut value);
        UniquePtrCallFrameUniquePtrVector_2::assign_move_vector_unique_ptr_move(
            &raw mut (*this).m_call_frames,
            &raw mut value,
        );
    }

    /// Defined below
    #[inline]
    pub unsafe fn set_parent(this: *mut Self, mut value: UniquePtrStackTrace_2) {
        let _value = rt::guard(&raw mut value);
        UniquePtrStackTrace_2::assign_move::<(), ()>(&raw mut (*this).m_parent, &raw mut value);
    }

    /// Defined below
    #[inline]
    pub unsafe fn set_parent_id(this: *mut Self, mut value: UniquePtrStackTraceId_2) {
        let _value = rt::guard(&raw mut value);
        UniquePtrStackTraceId_2::assign_move::<(), ()>(&raw mut (*this).m_parent_id, &raw mut value);
    }

    /// Defined below
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self {
            base_protocol_object: ProtocolObject::<Self>::new(),
            base_stack_trace: Runtime::StackTrace::new(),
            m_description: optional_2::<String16, OptionalMoveBaseString16>::new(),
            m_call_frames: UniquePtrCallFrameUniquePtrVector_2::new(),
            m_parent: UniquePtrStackTrace_2::new(),
            m_parent_id: UniquePtrStackTraceId_2::new(),
        };
        this.base_protocol_object.base.vptr = &raw const STACK_TRACE_VTABLE.0.0.slots as *const rt::Table;
        this.base_stack_trace.base.vptr = &raw const STACK_TRACE_VTABLE.0.1.slots as *const rt::Table;
        this
    }
}

impl New for StackTrace {
    #[inline(always)]
    unsafe fn new() -> Self { StackTrace::new() }
}

impl StackTraceId {
    /// Defined below
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base_protocol_object.base.vptr = &raw const STACK_TRACE_ID_VTABLE.0.0.slots as *const rt::Table;
        (*this).base_stack_trace_id.base.vptr = &raw const STACK_TRACE_ID_VTABLE.0.1.slots as *const rt::Table;
        optional_2::<String16, OptionalMoveBaseString16>::destroy(&raw mut (*this).m_debugger_id);
        String16::destroy(&raw mut (*this).m_id);
        Runtime::StackTraceId::destroy(&raw mut (*this).base_stack_trace_id);
        ProtocolObject::<Self>::destroy(this as *mut ProtocolObject<Self>);
    }

    /// Defined below
    #[inline]
    pub unsafe fn set_id(this: *mut Self, value: *const String16) { String16::assign(&raw mut (*this).m_id, value); }

    /// Defined below
    #[inline]
    pub unsafe fn set_debugger_id(this: *mut Self, value: *const String16) {
        optional_2::<String16, OptionalMoveBaseString16>::assign_v::<*const String16>(
            &raw mut (*this).m_debugger_id,
            value,
        );
    }

    /// Defined below
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        *(this as *mut ProtocolObject<Self>) = ProtocolObject::<Self>::new();
        (*this).base_stack_trace_id = Runtime::StackTraceId::new();
        (*this).base_protocol_object.base.vptr = &raw const STACK_TRACE_ID_VTABLE.0.0.slots as *const rt::Table;
        (*this).base_stack_trace_id.base.vptr = &raw const STACK_TRACE_ID_VTABLE.0.1.slots as *const rt::Table;
        String16::construct(&raw mut (*this).m_id);
        (*this).m_debugger_id = optional_2::<String16, OptionalMoveBaseString16>::new();
    }
}

impl Construct for StackTraceId {
    #[inline(always)]
    unsafe fn construct(this: *mut Self) { StackTraceId::construct(this) }
}

// ------------- Backend interface.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Backend {
    pub vptr: *const rt::Table,
}

impl Backend {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: &raw const BACKEND_VTABLE.0.0.slots as *const rt::Table } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AwaitPromiseCallback {
    pub vptr: *const rt::Table,
}

impl AwaitPromiseCallback {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {}
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AwaitPromiseCallbackVtable {
    pub send_success: unsafe fn(*mut AwaitPromiseCallback, usize, usize),
    pub send_failure: unsafe fn(*mut AwaitPromiseCallback, *const DispatchResponse),
    pub fall_through: unsafe fn(*mut AwaitPromiseCallback),
    pub destroy: unsafe fn(*mut AwaitPromiseCallback),
    pub delete: unsafe fn(*mut AwaitPromiseCallback),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallFunctionOnCallback {
    pub vptr: *const rt::Table,
}

impl CallFunctionOnCallback {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {}
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallFunctionOnCallbackVtable {
    pub send_success: unsafe fn(*mut CallFunctionOnCallback, usize, usize),
    pub send_failure: unsafe fn(*mut CallFunctionOnCallback, *const DispatchResponse),
    pub fall_through: unsafe fn(*mut CallFunctionOnCallback),
    pub destroy: unsafe fn(*mut CallFunctionOnCallback),
    pub delete: unsafe fn(*mut CallFunctionOnCallback),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BackendEvaluateCallback {
    pub vptr: *const rt::Table,
}

impl BackendEvaluateCallback {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {}
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BackendEvaluateCallbackVtable {
    pub send_success: unsafe fn(*mut BackendEvaluateCallback, usize, usize),
    pub send_failure: unsafe fn(*mut BackendEvaluateCallback, *const DispatchResponse),
    pub fall_through: unsafe fn(*mut BackendEvaluateCallback),
    pub destroy: unsafe fn(*mut BackendEvaluateCallback),
    pub delete: unsafe fn(*mut BackendEvaluateCallback),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunScriptCallback {
    pub vptr: *const rt::Table,
}

impl RunScriptCallback {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {}
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunScriptCallbackVtable {
    pub send_success: unsafe fn(*mut RunScriptCallback, usize, usize),
    pub send_failure: unsafe fn(*mut RunScriptCallback, *const DispatchResponse),
    pub fall_through: unsafe fn(*mut RunScriptCallback),
    pub destroy: unsafe fn(*mut RunScriptCallback),
    pub delete: unsafe fn(*mut RunScriptCallback),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TerminateExecutionCallback {
    pub vptr: *const rt::Table,
}

impl TerminateExecutionCallback {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {}
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TerminateExecutionCallbackVtable {
    pub send_success: unsafe fn(*mut TerminateExecutionCallback),
    pub send_failure: unsafe fn(*mut TerminateExecutionCallback, *const DispatchResponse),
    pub fall_through: unsafe fn(*mut TerminateExecutionCallback),
    pub destroy: unsafe fn(*mut TerminateExecutionCallback),
    pub delete: unsafe fn(*mut TerminateExecutionCallback),
}

impl Backend {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {}
}

impl AwaitPromiseCallback {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { vptr: &raw const AWAIT_PROMISE_CALLBACK_VTABLE.0.0.slots as *const rt::Table }
    }
}

pub static AWAIT_PROMISE_CALLBACK_VTABLE: rt::Const<(rt::VTable<AwaitPromiseCallbackVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: AwaitPromiseCallbackVtable {
            send_success: |p0, p1, p2| rt::pure_virtual(),
            send_failure: |p0, p1| rt::pure_virtual(),
            fall_through: |p0| rt::pure_virtual(),
            destroy: AwaitPromiseCallback::destroy,
            delete: |p0| unsafe {
                AwaitPromiseCallback::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
        },
    },));

impl CallFunctionOnCallback {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { vptr: &raw const CALL_FUNCTION_ON_CALLBACK_VTABLE.0.0.slots as *const rt::Table }
    }
}

pub static CALL_FUNCTION_ON_CALLBACK_VTABLE: rt::Const<(rt::VTable<CallFunctionOnCallbackVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: CallFunctionOnCallbackVtable {
            send_success: |p0, p1, p2| rt::pure_virtual(),
            send_failure: |p0, p1| rt::pure_virtual(),
            fall_through: |p0| rt::pure_virtual(),
            destroy: CallFunctionOnCallback::destroy,
            delete: |p0| unsafe {
                CallFunctionOnCallback::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
        },
    },));

impl BackendEvaluateCallback {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { vptr: &raw const BACKEND_EVALUATE_CALLBACK_VTABLE.0.0.slots as *const rt::Table }
    }
}

pub static BACKEND_EVALUATE_CALLBACK_VTABLE: rt::Const<(rt::VTable<BackendEvaluateCallbackVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: BackendEvaluateCallbackVtable {
            send_success: |p0, p1, p2| rt::pure_virtual(),
            send_failure: |p0, p1| rt::pure_virtual(),
            fall_through: |p0| rt::pure_virtual(),
            destroy: BackendEvaluateCallback::destroy,
            delete: |p0| unsafe {
                BackendEvaluateCallback::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
        },
    },));

impl RunScriptCallback {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: &raw const RUN_SCRIPT_CALLBACK_VTABLE.0.0.slots as *const rt::Table } }
}

pub static RUN_SCRIPT_CALLBACK_VTABLE: rt::Const<(rt::VTable<RunScriptCallbackVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: RunScriptCallbackVtable {
            send_success: |p0, p1, p2| rt::pure_virtual(),
            send_failure: |p0, p1| rt::pure_virtual(),
            fall_through: |p0| rt::pure_virtual(),
            destroy: RunScriptCallback::destroy,
            delete: |p0| unsafe {
                RunScriptCallback::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
        },
    },));

impl TerminateExecutionCallback {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { vptr: &raw const TERMINATE_EXECUTION_CALLBACK_VTABLE.0.0.slots as *const rt::Table }
    }
}

pub static TERMINATE_EXECUTION_CALLBACK_VTABLE: rt::Const<(rt::VTable<TerminateExecutionCallbackVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TerminateExecutionCallbackVtable {
            send_success: |p0| rt::pure_virtual(),
            send_failure: |p0, p1| rt::pure_virtual(),
            fall_through: |p0| rt::pure_virtual(),
            destroy: TerminateExecutionCallback::destroy,
            delete: |p0| unsafe {
                TerminateExecutionCallback::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BackendVtable {
    pub destroy: unsafe fn(*mut Backend),
    pub delete: unsafe fn(*mut Backend),
    pub await_promise: unsafe fn(*mut Backend, *const String16, u16, u16, usize),
    pub call_function_on: unsafe fn(
        *mut Backend,
        *const String16,
        *mut optional_2<String16, OptionalMoveBaseString16>,
        usize,
        u16,
        u16,
        u16,
        u16,
        u16,
        usize,
        *mut optional_2<String16, OptionalMoveBaseString16>,
        u16,
        *mut optional_2<String16, OptionalMoveBaseString16>,
        usize,
        usize,
    ),
    pub compile_script: unsafe fn(
        *mut DispatchResponse,
        *mut Backend,
        *const String16,
        *const String16,
        bool,
        usize,
        *mut optional_2<String16, OptionalMoveBaseString16>,
        *mut UniquePtrExceptionDetails,
    ),
    pub disable: unsafe fn(*mut DispatchResponse, *mut Backend),
    pub discard_console_entries: unsafe fn(*mut DispatchResponse, *mut Backend),
    pub enable: unsafe fn(*mut DispatchResponse, *mut Backend),
    pub evaluate: unsafe fn(
        *mut Backend,
        *const String16,
        *mut optional_2<String16, OptionalMoveBaseString16>,
        u16,
        u16,
        usize,
        u16,
        u16,
        u16,
        u16,
        u16,
        optional<f64>,
        u16,
        u16,
        u16,
        *mut optional_2<String16, OptionalMoveBaseString16>,
        usize,
        usize,
    ),
    pub get_isolate_id: unsafe fn(*mut DispatchResponse, *mut Backend, *mut String16),
    pub get_heap_usage: unsafe fn(*mut DispatchResponse, *mut Backend, *mut f64, *mut f64, *mut f64, *mut f64),
    pub get_properties: unsafe fn(
        *mut DispatchResponse,
        *mut Backend,
        *const String16,
        u16,
        u16,
        u16,
        u16,
        *mut UniquePtrPropertyDescriptorUniquePtrVector,
        *mut UniquePtrInternalPropertyDescriptorUniquePtrVector,
        *mut UniquePtrPrivatePropertyDescriptorUniquePtrVector,
        *mut UniquePtrExceptionDetails,
    ),
    pub global_lexical_scope_names: unsafe fn(*mut DispatchResponse, *mut Backend, usize, *mut UniquePtrString16Vector),
    pub query_objects: unsafe fn(
        *mut DispatchResponse,
        *mut Backend,
        *const String16,
        *mut optional_2<String16, OptionalMoveBaseString16>,
        *mut UniquePtrRemoteObject_2,
    ),
    pub release_object: unsafe fn(*mut DispatchResponse, *mut Backend, *const String16),
    pub release_object_group: unsafe fn(*mut DispatchResponse, *mut Backend, *const String16),
    pub run_if_waiting_for_debugger: unsafe fn(*mut DispatchResponse, *mut Backend),
    pub run_script: unsafe fn(
        *mut Backend,
        *const String16,
        usize,
        *mut optional_2<String16, OptionalMoveBaseString16>,
        u16,
        u16,
        u16,
        u16,
        u16,
        usize,
    ),
    pub set_custom_object_formatter_enabled: unsafe fn(*mut DispatchResponse, *mut Backend, bool),
    pub set_max_call_stack_size_to_capture: unsafe fn(*mut DispatchResponse, *mut Backend, i32),
    pub terminate_execution: unsafe fn(*mut Backend, usize),
    pub add_binding: unsafe fn(
        *mut DispatchResponse,
        *mut Backend,
        *const String16,
        usize,
        *mut optional_2<String16, OptionalMoveBaseString16>,
    ),
    pub remove_binding: unsafe fn(*mut DispatchResponse, *mut Backend, *const String16),
    pub get_exception_details:
        unsafe fn(*mut DispatchResponse, *mut Backend, *const String16, *mut UniquePtrExceptionDetails),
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
        await_promise: |p0, p1, p2, p3, p4| rt::pure_virtual(),
        call_function_on: |p0, p1, p2, p3, p4, p5, p6, p7, p8, p9, p10, p11, p12, p13, p14| rt::pure_virtual(),
        compile_script: |p0, p1, p2, p3, p4, p5, p6, p7| rt::pure_virtual(),
        disable: |p0, p1| rt::pure_virtual(),
        discard_console_entries: |p0, p1| rt::pure_virtual(),
        enable: |p0, p1| rt::pure_virtual(),
        evaluate: |p0, p1, p2, p3, p4, p5, p6, p7, p8, p9, p10, p11, p12, p13, p14, p15, p16, p17| rt::pure_virtual(),
        get_isolate_id: |p0, p1, p2| rt::pure_virtual(),
        get_heap_usage: |p0, p1, p2, p3, p4, p5| rt::pure_virtual(),
        get_properties: |p0, p1, p2, p3, p4, p5, p6, p7, p8, p9, p10| rt::pure_virtual(),
        global_lexical_scope_names: |p0, p1, p2, p3| rt::pure_virtual(),
        query_objects: |p0, p1, p2, p3, p4| rt::pure_virtual(),
        release_object: |p0, p1, p2| rt::pure_virtual(),
        release_object_group: |p0, p1, p2| rt::pure_virtual(),
        run_if_waiting_for_debugger: |p0, p1| rt::pure_virtual(),
        run_script: |p0, p1, p2, p3, p4, p5, p6, p7, p8, p9| rt::pure_virtual(),
        set_custom_object_formatter_enabled: |p0, p1, p2| rt::pure_virtual(),
        set_max_call_stack_size_to_capture: |p0, p1, p2| rt::pure_virtual(),
        terminate_execution: |p0, p1| rt::pure_virtual(),
        add_binding: |p0, p1, p2, p3, p4| rt::pure_virtual(),
        remove_binding: |p0, p1, p2| rt::pure_virtual(),
        get_exception_details: |p0, p1, p2, p3| rt::pure_virtual(),
    },
},));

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

pub static DOMAIN_NAME: rt::Const<[i8; 8]> = rt::Const::new(rt::chars(b"Runtime"));

pub static COMMAND_PREFIX: rt::Const<[i8; 9]> = rt::Const::new(rt::chars(b"Runtime."));

pub static METAINFO_VERSION: rt::Const<[i8; 4]> = rt::Const::new(rt::chars(b"1.3"));

pub static SERIALIZATION_ENUM_DEEP: rt::Global<*const i8> = rt::Global::new(c"deep".as_ptr());

pub static SERIALIZATION_ENUM_JSON: rt::Global<*const i8> = rt::Global::new(c"json".as_ptr());

pub static ID_ONLY: rt::Global<*const i8> = rt::Global::new(c"idOnly".as_ptr());

impl SerializationOptions {
    pub unsafe fn deserializer_descriptor() -> *const DeserializerDescriptor {
        if S_DESC_GUARD.begin() {
            DeserializerDescriptor::construct(
                S_DESC.start(),
                DESERIALIZER_DESCRIPTOR_FIELDS.p() as *const DeserializerDescriptorField,
                size_of::<[DeserializerDescriptorField; 3]>() / size_of::<DeserializerDescriptorField>(),
            );
            S_DESC_GUARD.end();
        }
        S_DESC.p()
    }
}

impl Debugger::DeserializerDescriptor for SerializationOptions {
    #[inline(always)]
    unsafe fn deserializer_descriptor() -> *const DeserializerDescriptor {
        SerializationOptions::deserializer_descriptor()
    }
}

pub static DESERIALIZER_DESCRIPTOR_FIELDS: rt::Const<[DeserializerDescriptorField; 3]> = rt::Const::new([
    DeserializerDescriptorField {
        name: span::<i8, *const i8> {
            __data: c"additionalParameters".as_ptr(),
            __size: 20,
            _of: std::marker::PhantomData,
        },
        is_optional: true,
        deserializer: Some(SerializationOptionsDeserializerDescriptorClosure::__invoke),
    },
    DeserializerDescriptorField {
        name: span::<i8, *const i8> { __data: c"maxDepth".as_ptr(), __size: 8, _of: std::marker::PhantomData },
        is_optional: true,
        deserializer: Some(SerializationOptionsDeserializerDescriptorClosure_3::__invoke),
    },
    DeserializerDescriptorField {
        name: span::<i8, *const i8> { __data: c"serialization".as_ptr(), __size: 13, _of: std::marker::PhantomData },
        is_optional: false,
        deserializer: Some(SerializationOptionsDeserializerDescriptorClosure_2::__invoke),
    },
]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SerializationOptionsDeserializerDescriptorClosure {
    pub _empty: u8,
}

impl SerializationOptionsDeserializerDescriptorClosure {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraitsDictionaryValue::deserialize(
            __state,
            &raw mut (*(__obj as *mut SerializationOptions)).m_additional_parameters,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SerializationOptionsDeserializerDescriptorClosure_3 {
    pub _empty: u8,
}

impl SerializationOptionsDeserializerDescriptorClosure_3 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraitsOptional::<optional<i32>>::deserialize(
            __state,
            &raw mut (*(__obj as *mut SerializationOptions)).m_max_depth,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SerializationOptionsDeserializerDescriptorClosure_2 {
    pub _empty: u8,
}

impl SerializationOptionsDeserializerDescriptorClosure_2 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraitsString16::deserialize(
            __state,
            &raw mut (*(__obj as *mut SerializationOptions)).m_serialization,
        )
    }
}

pub static S_DESC: rt::Late<DeserializerDescriptor> = rt::Late::zeroed();

pub static S_DESC_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl SerializationOptions {
    pub unsafe fn append_serialized(this: *const Self, bytes: *mut VectorWasmType) {
        rt::local!(serializer = ContainerSerializer::construct(bytes, encode_indefinite_length_map_start()));
        ContainerSerializer::add_field_2::<String16, ProtocolTypeTraitsString16>(
            serializer,
            make_span::<14>(rt::literal(b"serialization\0")),
            &raw const (*this).m_serialization,
        );
        ContainerSerializer::add_field_optional_2::<i32, ProtocolTypeTraitsI32>(
            serializer,
            make_span::<9>(rt::literal(b"maxDepth\0")),
            &raw const (*this).m_max_depth,
        );
        ContainerSerializer::add_field_unique_ptr_dictionary_value(
            serializer,
            make_span::<21>(rt::literal(b"additionalParameters\0")),
            (*this).m_additional_parameters,
        );
        ContainerSerializer::encode_stop(serializer);
    }
}

pub static TYPE_ENUM_UNDEFINED: rt::Global<*const i8> = rt::Global::new(c"undefined".as_ptr());

pub static TYPE_ENUM_NULL: rt::Global<*const i8> = rt::Global::new(c"null".as_ptr());

pub static TYPE_ENUM_STRING: rt::Global<*const i8> = rt::Global::new(c"string".as_ptr());

pub static TYPE_ENUM_NUMBER: rt::Global<*const i8> = rt::Global::new(c"number".as_ptr());

pub static TYPE_ENUM_BOOLEAN: rt::Global<*const i8> = rt::Global::new(c"boolean".as_ptr());

pub static TYPE_ENUM_BIGINT: rt::Global<*const i8> = rt::Global::new(c"bigint".as_ptr());

pub static TYPE_ENUM_REGEXP: rt::Global<*const i8> = rt::Global::new(c"regexp".as_ptr());

pub static TYPE_ENUM_DATE: rt::Global<*const i8> = rt::Global::new(c"date".as_ptr());

pub static TYPE_ENUM_SYMBOL: rt::Global<*const i8> = rt::Global::new(c"symbol".as_ptr());

pub static TYPE_ENUM_ARRAY: rt::Global<*const i8> = rt::Global::new(c"array".as_ptr());

pub static TYPE_ENUM_OBJECT: rt::Global<*const i8> = rt::Global::new(c"object".as_ptr());

pub static TYPE_ENUM_FUNCTION: rt::Global<*const i8> = rt::Global::new(c"function".as_ptr());

pub static TYPE_ENUM_MAP: rt::Global<*const i8> = rt::Global::new(c"map".as_ptr());

pub static TYPE_ENUM_SET: rt::Global<*const i8> = rt::Global::new(c"set".as_ptr());

pub static TYPE_ENUM_WEAKMAP: rt::Global<*const i8> = rt::Global::new(c"weakmap".as_ptr());

pub static TYPE_ENUM_WEAKSET: rt::Global<*const i8> = rt::Global::new(c"weakset".as_ptr());

pub static TYPE_ENUM_ERROR: rt::Global<*const i8> = rt::Global::new(c"error".as_ptr());

pub static TYPE_ENUM_PROXY: rt::Global<*const i8> = rt::Global::new(c"proxy".as_ptr());

pub static TYPE_ENUM_PROMISE: rt::Global<*const i8> = rt::Global::new(c"promise".as_ptr());

pub static TYPE_ENUM_TYPEDARRAY: rt::Global<*const i8> = rt::Global::new(c"typedarray".as_ptr());

pub static TYPE_ENUM_ARRAYBUFFER: rt::Global<*const i8> = rt::Global::new(c"arraybuffer".as_ptr());

pub static TYPE_ENUM_NODE: rt::Global<*const i8> = rt::Global::new(c"node".as_ptr());

pub static TYPE_ENUM_WINDOW: rt::Global<*const i8> = rt::Global::new(c"window".as_ptr());

pub static TYPE_ENUM_GENERATOR: rt::Global<*const i8> = rt::Global::new(c"generator".as_ptr());

impl DeepSerializedValue {
    pub unsafe fn deserializer_descriptor() -> *const DeserializerDescriptor {
        if DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.begin() {
            DeserializerDescriptor::construct(
                DESERIALIZER_DESCRIPTOR_S_DESC.start(),
                DEEP_SERIALIZED_VALUE_DESERIALIZER_DESCRIPTOR_FIELDS.p() as *const DeserializerDescriptorField,
                size_of::<[DeserializerDescriptorField; 4]>() / size_of::<DeserializerDescriptorField>(),
            );
            DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.end();
        }
        DESERIALIZER_DESCRIPTOR_S_DESC.p()
    }
}

impl Debugger::DeserializerDescriptor for DeepSerializedValue {
    #[inline(always)]
    unsafe fn deserializer_descriptor() -> *const DeserializerDescriptor {
        DeepSerializedValue::deserializer_descriptor()
    }
}

pub static DEEP_SERIALIZED_VALUE_DESERIALIZER_DESCRIPTOR_FIELDS: rt::Const<[DeserializerDescriptorField; 4]> =
    rt::Const::new([
        DeserializerDescriptorField {
            name: span::<i8, *const i8> { __data: c"objectId".as_ptr(), __size: 8, _of: std::marker::PhantomData },
            is_optional: true,
            deserializer: Some(DeepSerializedValueDeserializerDescriptorClosure_3::__invoke),
        },
        DeserializerDescriptorField {
            name: span::<i8, *const i8> { __data: c"type".as_ptr(), __size: 4, _of: std::marker::PhantomData },
            is_optional: false,
            deserializer: Some(DeepSerializedValueDeserializerDescriptorClosure::__invoke),
        },
        DeserializerDescriptorField {
            name: span::<i8, *const i8> { __data: c"value".as_ptr(), __size: 5, _of: std::marker::PhantomData },
            is_optional: true,
            deserializer: Some(DeepSerializedValueDeserializerDescriptorClosure_2::__invoke),
        },
        DeserializerDescriptorField {
            name: span::<i8, *const i8> {
                __data: c"weakLocalObjectReference".as_ptr(),
                __size: 24,
                _of: std::marker::PhantomData,
            },
            is_optional: true,
            deserializer: Some(DeepSerializedValueDeserializerDescriptorClosure_4::__invoke),
        },
    ]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeepSerializedValueDeserializerDescriptorClosure_3 {
    pub _empty: u8,
}

impl DeepSerializedValueDeserializerDescriptorClosure_3 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraits_2::deserialize(__state, &raw mut (*(__obj as *mut DeepSerializedValue)).m_object_id)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeepSerializedValueDeserializerDescriptorClosure {
    pub _empty: u8,
}

impl DeepSerializedValueDeserializerDescriptorClosure {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraitsString16::deserialize(__state, &raw mut (*(__obj as *mut DeepSerializedValue)).m_type)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeepSerializedValueDeserializerDescriptorClosure_2 {
    pub _empty: u8,
}

impl DeepSerializedValueDeserializerDescriptorClosure_2 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraitsValue::deserialize(__state, &raw mut (*(__obj as *mut DeepSerializedValue)).m_value)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeepSerializedValueDeserializerDescriptorClosure_4 {
    pub _empty: u8,
}

impl DeepSerializedValueDeserializerDescriptorClosure_4 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraitsOptional::<optional<i32>>::deserialize(
            __state,
            &raw mut (*(__obj as *mut DeepSerializedValue)).m_weak_local_object_reference,
        )
    }
}

pub static DESERIALIZER_DESCRIPTOR_S_DESC: rt::Late<DeserializerDescriptor> = rt::Late::zeroed();

pub static DESERIALIZER_DESCRIPTOR_S_DESC_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl DeepSerializedValue {
    pub unsafe fn append_serialized(this: *const Self, bytes: *mut VectorWasmType) {
        rt::local!(serializer = ContainerSerializer::construct(bytes, encode_indefinite_length_map_start()));
        v8_crdtp_serialize_field!(rt::literal(b"type\0"), &raw const (*this).m_type, serializer);
        ContainerSerializer::add_field_unique_ptr::<Value, ProtocolTypeTraits<Value>>(
            serializer,
            make_span::<6>(rt::literal(b"value\0")),
            (*this).m_value,
        );
        ContainerSerializer::add_field_optional::<String16, ProtocolTypeTraitsString16>(
            serializer,
            make_span::<9>(rt::literal(b"objectId\0")),
            &raw const (*this).m_object_id,
        );
        ContainerSerializer::add_field_optional_2::<i32, ProtocolTypeTraitsI32>(
            serializer,
            make_span::<25>(rt::literal(b"weakLocalObjectReference\0")),
            &raw const (*this).m_weak_local_object_reference,
        );
        ContainerSerializer::encode_stop(serializer);
    }
}

impl AppendSerialized for DeepSerializedValue {
    #[inline(always)]
    unsafe fn append_serialized(this: *const Self, bytes: *mut VectorWasmType) {
        DeepSerializedValue::append_serialized(this, bytes)
    }
}

pub static REMOTE_OBJECT_TYPE_ENUM_OBJECT: rt::Global<*const i8> = rt::Global::new(c"object".as_ptr());

pub static REMOTE_OBJECT_TYPE_ENUM_FUNCTION: rt::Global<*const i8> = rt::Global::new(c"function".as_ptr());

pub static REMOTE_OBJECT_TYPE_ENUM_UNDEFINED: rt::Global<*const i8> = rt::Global::new(c"undefined".as_ptr());

pub static REMOTE_OBJECT_TYPE_ENUM_STRING: rt::Global<*const i8> = rt::Global::new(c"string".as_ptr());

pub static REMOTE_OBJECT_TYPE_ENUM_NUMBER: rt::Global<*const i8> = rt::Global::new(c"number".as_ptr());

pub static REMOTE_OBJECT_TYPE_ENUM_BOOLEAN: rt::Global<*const i8> = rt::Global::new(c"boolean".as_ptr());

pub static REMOTE_OBJECT_TYPE_ENUM_SYMBOL: rt::Global<*const i8> = rt::Global::new(c"symbol".as_ptr());

pub static REMOTE_OBJECT_TYPE_ENUM_BIGINT: rt::Global<*const i8> = rt::Global::new(c"bigint".as_ptr());

pub static SUBTYPE_ENUM_ARRAY: rt::Global<*const i8> = rt::Global::new(c"array".as_ptr());

pub static SUBTYPE_ENUM_NULL: rt::Global<*const i8> = rt::Global::new(c"null".as_ptr());

pub static SUBTYPE_ENUM_NODE: rt::Global<*const i8> = rt::Global::new(c"node".as_ptr());

pub static SUBTYPE_ENUM_REGEXP: rt::Global<*const i8> = rt::Global::new(c"regexp".as_ptr());

pub static SUBTYPE_ENUM_DATE: rt::Global<*const i8> = rt::Global::new(c"date".as_ptr());

pub static SUBTYPE_ENUM_MAP: rt::Global<*const i8> = rt::Global::new(c"map".as_ptr());

pub static SUBTYPE_ENUM_SET: rt::Global<*const i8> = rt::Global::new(c"set".as_ptr());

pub static SUBTYPE_ENUM_WEAKMAP: rt::Global<*const i8> = rt::Global::new(c"weakmap".as_ptr());

pub static SUBTYPE_ENUM_WEAKSET: rt::Global<*const i8> = rt::Global::new(c"weakset".as_ptr());

pub static SUBTYPE_ENUM_ITERATOR: rt::Global<*const i8> = rt::Global::new(c"iterator".as_ptr());

pub static SUBTYPE_ENUM_GENERATOR: rt::Global<*const i8> = rt::Global::new(c"generator".as_ptr());

pub static SUBTYPE_ENUM_ERROR: rt::Global<*const i8> = rt::Global::new(c"error".as_ptr());

pub static SUBTYPE_ENUM_PROXY: rt::Global<*const i8> = rt::Global::new(c"proxy".as_ptr());

pub static SUBTYPE_ENUM_PROMISE: rt::Global<*const i8> = rt::Global::new(c"promise".as_ptr());

pub static SUBTYPE_ENUM_TYPEDARRAY: rt::Global<*const i8> = rt::Global::new(c"typedarray".as_ptr());

pub static SUBTYPE_ENUM_ARRAYBUFFER: rt::Global<*const i8> = rt::Global::new(c"arraybuffer".as_ptr());

pub static SUBTYPE_ENUM_DATAVIEW: rt::Global<*const i8> = rt::Global::new(c"dataview".as_ptr());

pub static SUBTYPE_ENUM_WEBASSEMBLYMEMORY: rt::Global<*const i8> = rt::Global::new(c"webassemblymemory".as_ptr());

pub static SUBTYPE_ENUM_WASMVALUE: rt::Global<*const i8> = rt::Global::new(c"wasmvalue".as_ptr());

pub static SUBTYPE_ENUM_DEFERREDMODULE: rt::Global<*const i8> = rt::Global::new(c"deferredmodule".as_ptr());

pub static SUBTYPE_ENUM_TRUSTEDTYPE: rt::Global<*const i8> = rt::Global::new(c"trustedtype".as_ptr());

impl RemoteObject {
    pub unsafe fn deserializer_descriptor() -> *const DeserializerDescriptor {
        if REMOTE_OBJECT_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.begin() {
            DeserializerDescriptor::construct(
                REMOTE_OBJECT_DESERIALIZER_DESCRIPTOR_S_DESC.start(),
                REMOTE_OBJECT_DESERIALIZER_DESCRIPTOR_FIELDS.p() as *const DeserializerDescriptorField,
                size_of::<[DeserializerDescriptorField; 10]>() / size_of::<DeserializerDescriptorField>(),
            );
            REMOTE_OBJECT_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.end();
        }
        REMOTE_OBJECT_DESERIALIZER_DESCRIPTOR_S_DESC.p()
    }
}

impl Debugger::DeserializerDescriptor for RemoteObject {
    #[inline(always)]
    unsafe fn deserializer_descriptor() -> *const DeserializerDescriptor { RemoteObject::deserializer_descriptor() }
}

pub static REMOTE_OBJECT_DESERIALIZER_DESCRIPTOR_FIELDS: rt::Const<[DeserializerDescriptorField; 10]> =
    rt::Const::new([
        DeserializerDescriptorField {
            name: span::<i8, *const i8> { __data: c"className".as_ptr(), __size: 9, _of: std::marker::PhantomData },
            is_optional: true,
            deserializer: Some(RemoteObjectDeserializerDescriptorClosure_3::__invoke),
        },
        DeserializerDescriptorField {
            name: span::<i8, *const i8> {
                __data: c"customPreview".as_ptr(),
                __size: 13,
                _of: std::marker::PhantomData,
            },
            is_optional: true,
            deserializer: Some(RemoteObjectDeserializerDescriptorClosure_4::__invoke),
        },
        DeserializerDescriptorField {
            name: span::<i8, *const i8> {
                __data: c"deepSerializedValue".as_ptr(),
                __size: 19,
                _of: std::marker::PhantomData,
            },
            is_optional: true,
            deserializer: Some(RemoteObjectDeserializerDescriptorClosure_5::__invoke),
        },
        DeserializerDescriptorField {
            name: span::<i8, *const i8> { __data: c"description".as_ptr(), __size: 11, _of: std::marker::PhantomData },
            is_optional: true,
            deserializer: Some(RemoteObjectDeserializerDescriptorClosure_6::__invoke),
        },
        DeserializerDescriptorField {
            name: span::<i8, *const i8> { __data: c"objectId".as_ptr(), __size: 8, _of: std::marker::PhantomData },
            is_optional: true,
            deserializer: Some(RemoteObjectDeserializerDescriptorClosure_7::__invoke),
        },
        DeserializerDescriptorField {
            name: span::<i8, *const i8> { __data: c"preview".as_ptr(), __size: 7, _of: std::marker::PhantomData },
            is_optional: true,
            deserializer: Some(RemoteObjectDeserializerDescriptorClosure_8::__invoke),
        },
        DeserializerDescriptorField {
            name: span::<i8, *const i8> { __data: c"subtype".as_ptr(), __size: 7, _of: std::marker::PhantomData },
            is_optional: true,
            deserializer: Some(RemoteObjectDeserializerDescriptorClosure_9::__invoke),
        },
        DeserializerDescriptorField {
            name: span::<i8, *const i8> { __data: c"type".as_ptr(), __size: 4, _of: std::marker::PhantomData },
            is_optional: false,
            deserializer: Some(RemoteObjectDeserializerDescriptorClosure::__invoke),
        },
        DeserializerDescriptorField {
            name: span::<i8, *const i8> {
                __data: c"unserializableValue".as_ptr(),
                __size: 19,
                _of: std::marker::PhantomData,
            },
            is_optional: true,
            deserializer: Some(RemoteObjectDeserializerDescriptorClosure_10::__invoke),
        },
        DeserializerDescriptorField {
            name: span::<i8, *const i8> { __data: c"value".as_ptr(), __size: 5, _of: std::marker::PhantomData },
            is_optional: true,
            deserializer: Some(RemoteObjectDeserializerDescriptorClosure_2::__invoke),
        },
    ]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RemoteObjectDeserializerDescriptorClosure_3 {
    pub _empty: u8,
}

impl RemoteObjectDeserializerDescriptorClosure_3 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraits_2::deserialize(__state, &raw mut (*(__obj as *mut RemoteObject)).m_class_name)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RemoteObjectDeserializerDescriptorClosure_4 {
    pub _empty: u8,
}

impl RemoteObjectDeserializerDescriptorClosure_4 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraitsUniquePtr::<UniquePtrCustomPreview>::deserialize(
            __state,
            &raw mut (*(__obj as *mut RemoteObject)).m_custom_preview,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RemoteObjectDeserializerDescriptorClosure_5 {
    pub _empty: u8,
}

impl RemoteObjectDeserializerDescriptorClosure_5 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraitsUniquePtr::<UniquePtrDeepSerializedValue_2>::deserialize(
            __state,
            &raw mut (*(__obj as *mut RemoteObject)).m_deep_serialized_value,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RemoteObjectDeserializerDescriptorClosure_6 {
    pub _empty: u8,
}

impl RemoteObjectDeserializerDescriptorClosure_6 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraits_2::deserialize(__state, &raw mut (*(__obj as *mut RemoteObject)).m_description)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RemoteObjectDeserializerDescriptorClosure_7 {
    pub _empty: u8,
}

impl RemoteObjectDeserializerDescriptorClosure_7 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraits_2::deserialize(__state, &raw mut (*(__obj as *mut RemoteObject)).m_object_id)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RemoteObjectDeserializerDescriptorClosure_8 {
    pub _empty: u8,
}

impl RemoteObjectDeserializerDescriptorClosure_8 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraitsUniquePtr::<UniquePtrObjectPreview>::deserialize(
            __state,
            &raw mut (*(__obj as *mut RemoteObject)).m_preview,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RemoteObjectDeserializerDescriptorClosure_9 {
    pub _empty: u8,
}

impl RemoteObjectDeserializerDescriptorClosure_9 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraits_2::deserialize(__state, &raw mut (*(__obj as *mut RemoteObject)).m_subtype)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RemoteObjectDeserializerDescriptorClosure {
    pub _empty: u8,
}

impl RemoteObjectDeserializerDescriptorClosure {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraitsString16::deserialize(__state, &raw mut (*(__obj as *mut RemoteObject)).m_type)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RemoteObjectDeserializerDescriptorClosure_10 {
    pub _empty: u8,
}

impl RemoteObjectDeserializerDescriptorClosure_10 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraits_2::deserialize(__state, &raw mut (*(__obj as *mut RemoteObject)).m_unserializable_value)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RemoteObjectDeserializerDescriptorClosure_2 {
    pub _empty: u8,
}

impl RemoteObjectDeserializerDescriptorClosure_2 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraitsValue::deserialize(__state, &raw mut (*(__obj as *mut RemoteObject)).m_value)
    }
}

pub static REMOTE_OBJECT_DESERIALIZER_DESCRIPTOR_S_DESC: rt::Late<DeserializerDescriptor> = rt::Late::zeroed();

pub static REMOTE_OBJECT_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl RemoteObject {
    pub unsafe fn append_serialized(this: *const Self, bytes: *mut VectorWasmType) {
        rt::local!(serializer = ContainerSerializer::construct(bytes, encode_indefinite_length_map_start()));
        v8_crdtp_serialize_field!(rt::literal(b"type\0"), &raw const (*this).m_type, serializer);
        ContainerSerializer::add_field_optional::<String16, ProtocolTypeTraitsString16>(
            serializer,
            make_span::<8>(rt::literal(b"subtype\0")),
            &raw const (*this).m_subtype,
        );
        ContainerSerializer::add_field_optional::<String16, ProtocolTypeTraitsString16>(
            serializer,
            make_span::<10>(rt::literal(b"className\0")),
            &raw const (*this).m_class_name,
        );
        ContainerSerializer::add_field_unique_ptr::<Value, ProtocolTypeTraits<Value>>(
            serializer,
            make_span::<6>(rt::literal(b"value\0")),
            (*this).m_value,
        );
        ContainerSerializer::add_field_optional::<String16, ProtocolTypeTraitsString16>(
            serializer,
            make_span::<20>(rt::literal(b"unserializableValue\0")),
            &raw const (*this).m_unserializable_value,
        );
        ContainerSerializer::add_field_optional::<String16, ProtocolTypeTraitsString16>(
            serializer,
            make_span::<12>(rt::literal(b"description\0")),
            &raw const (*this).m_description,
        );
        ContainerSerializer::add_field_unique_ptr::<
            DeepSerializedValue,
            protocol_core::ProtocolTypeTraits<DeepSerializedValue>,
        >(serializer, make_span::<20>(rt::literal(b"deepSerializedValue\0")), (*this).m_deep_serialized_value);
        ContainerSerializer::add_field_optional::<String16, ProtocolTypeTraitsString16>(
            serializer,
            make_span::<9>(rt::literal(b"objectId\0")),
            &raw const (*this).m_object_id,
        );
        ContainerSerializer::add_field_unique_ptr::<ObjectPreview, protocol_core::ProtocolTypeTraits<ObjectPreview>>(
            serializer,
            make_span::<8>(rt::literal(b"preview\0")),
            (*this).m_preview,
        );
        ContainerSerializer::add_field_unique_ptr::<CustomPreview, protocol_core::ProtocolTypeTraits<CustomPreview>>(
            serializer,
            make_span::<14>(rt::literal(b"customPreview\0")),
            (*this).m_custom_preview,
        );
        ContainerSerializer::encode_stop(serializer);
    }
}

impl AppendSerialized for RemoteObject {
    #[inline(always)]
    unsafe fn append_serialized(this: *const Self, bytes: *mut VectorWasmType) {
        RemoteObject::append_serialized(this, bytes)
    }
}

impl Runtime::RemoteObject {
    pub unsafe fn from_binary(data: *const u8, length: usize) -> UniquePtrRemoteObject {
        UniquePtrRemoteObject::from_unique_ptr_remote_object(
            &mut rt::scoped(DeserializableProtocolObject::<RemoteObject>::from_binary(data, length)).0,
        )
    }
}

impl CustomPreview {
    pub unsafe fn deserializer_descriptor() -> *const DeserializerDescriptor {
        if CUSTOM_PREVIEW_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.begin() {
            DeserializerDescriptor::construct(
                CUSTOM_PREVIEW_DESERIALIZER_DESCRIPTOR_S_DESC.start(),
                CUSTOM_PREVIEW_DESERIALIZER_DESCRIPTOR_FIELDS.p() as *const DeserializerDescriptorField,
                size_of::<[DeserializerDescriptorField; 2]>() / size_of::<DeserializerDescriptorField>(),
            );
            CUSTOM_PREVIEW_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.end();
        }
        CUSTOM_PREVIEW_DESERIALIZER_DESCRIPTOR_S_DESC.p()
    }
}

impl Debugger::DeserializerDescriptor for CustomPreview {
    #[inline(always)]
    unsafe fn deserializer_descriptor() -> *const DeserializerDescriptor { CustomPreview::deserializer_descriptor() }
}

pub static CUSTOM_PREVIEW_DESERIALIZER_DESCRIPTOR_FIELDS: rt::Const<[DeserializerDescriptorField; 2]> =
    rt::Const::new([
        DeserializerDescriptorField {
            name: span::<i8, *const i8> { __data: c"bodyGetterId".as_ptr(), __size: 12, _of: std::marker::PhantomData },
            is_optional: true,
            deserializer: Some(CustomPreviewDeserializerDescriptorClosure_2::__invoke),
        },
        DeserializerDescriptorField {
            name: span::<i8, *const i8> { __data: c"header".as_ptr(), __size: 6, _of: std::marker::PhantomData },
            is_optional: false,
            deserializer: Some(CustomPreviewDeserializerDescriptorClosure::__invoke),
        },
    ]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CustomPreviewDeserializerDescriptorClosure_2 {
    pub _empty: u8,
}

impl CustomPreviewDeserializerDescriptorClosure_2 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraits_2::deserialize(__state, &raw mut (*(__obj as *mut CustomPreview)).m_body_getter_id)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CustomPreviewDeserializerDescriptorClosure {
    pub _empty: u8,
}

impl CustomPreviewDeserializerDescriptorClosure {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraitsString16::deserialize(__state, &raw mut (*(__obj as *mut CustomPreview)).m_header)
    }
}

pub static CUSTOM_PREVIEW_DESERIALIZER_DESCRIPTOR_S_DESC: rt::Late<DeserializerDescriptor> = rt::Late::zeroed();

pub static CUSTOM_PREVIEW_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl CustomPreview {
    pub unsafe fn append_serialized(this: *const Self, bytes: *mut VectorWasmType) {
        rt::local!(serializer = ContainerSerializer::construct(bytes, encode_indefinite_length_map_start()));
        ContainerSerializer::add_field_2::<String16, ProtocolTypeTraitsString16>(
            serializer,
            make_span::<7>(rt::literal(b"header\0")),
            &raw const (*this).m_header,
        );
        ContainerSerializer::add_field_optional::<String16, ProtocolTypeTraitsString16>(
            serializer,
            make_span::<13>(rt::literal(b"bodyGetterId\0")),
            &raw const (*this).m_body_getter_id,
        );
        ContainerSerializer::encode_stop(serializer);
    }
}

impl AppendSerialized for CustomPreview {
    #[inline(always)]
    unsafe fn append_serialized(this: *const Self, bytes: *mut VectorWasmType) {
        CustomPreview::append_serialized(this, bytes)
    }
}

pub static OBJECT_PREVIEW_TYPE_ENUM_OBJECT: rt::Global<*const i8> = rt::Global::new(c"object".as_ptr());

pub static OBJECT_PREVIEW_TYPE_ENUM_FUNCTION: rt::Global<*const i8> = rt::Global::new(c"function".as_ptr());

pub static OBJECT_PREVIEW_TYPE_ENUM_UNDEFINED: rt::Global<*const i8> = rt::Global::new(c"undefined".as_ptr());

pub static OBJECT_PREVIEW_TYPE_ENUM_STRING: rt::Global<*const i8> = rt::Global::new(c"string".as_ptr());

pub static OBJECT_PREVIEW_TYPE_ENUM_NUMBER: rt::Global<*const i8> = rt::Global::new(c"number".as_ptr());

pub static OBJECT_PREVIEW_TYPE_ENUM_BOOLEAN: rt::Global<*const i8> = rt::Global::new(c"boolean".as_ptr());

pub static OBJECT_PREVIEW_TYPE_ENUM_SYMBOL: rt::Global<*const i8> = rt::Global::new(c"symbol".as_ptr());

pub static OBJECT_PREVIEW_TYPE_ENUM_BIGINT: rt::Global<*const i8> = rt::Global::new(c"bigint".as_ptr());

pub static OBJECT_PREVIEW_SUBTYPE_ENUM_ARRAY: rt::Global<*const i8> = rt::Global::new(c"array".as_ptr());

pub static OBJECT_PREVIEW_SUBTYPE_ENUM_NULL: rt::Global<*const i8> = rt::Global::new(c"null".as_ptr());

pub static OBJECT_PREVIEW_SUBTYPE_ENUM_NODE: rt::Global<*const i8> = rt::Global::new(c"node".as_ptr());

pub static OBJECT_PREVIEW_SUBTYPE_ENUM_REGEXP: rt::Global<*const i8> = rt::Global::new(c"regexp".as_ptr());

pub static OBJECT_PREVIEW_SUBTYPE_ENUM_DATE: rt::Global<*const i8> = rt::Global::new(c"date".as_ptr());

pub static OBJECT_PREVIEW_SUBTYPE_ENUM_MAP: rt::Global<*const i8> = rt::Global::new(c"map".as_ptr());

pub static OBJECT_PREVIEW_SUBTYPE_ENUM_SET: rt::Global<*const i8> = rt::Global::new(c"set".as_ptr());

pub static OBJECT_PREVIEW_SUBTYPE_ENUM_WEAKMAP: rt::Global<*const i8> = rt::Global::new(c"weakmap".as_ptr());

pub static OBJECT_PREVIEW_SUBTYPE_ENUM_WEAKSET: rt::Global<*const i8> = rt::Global::new(c"weakset".as_ptr());

pub static OBJECT_PREVIEW_SUBTYPE_ENUM_ITERATOR: rt::Global<*const i8> = rt::Global::new(c"iterator".as_ptr());

pub static OBJECT_PREVIEW_SUBTYPE_ENUM_GENERATOR: rt::Global<*const i8> = rt::Global::new(c"generator".as_ptr());

pub static OBJECT_PREVIEW_SUBTYPE_ENUM_ERROR: rt::Global<*const i8> = rt::Global::new(c"error".as_ptr());

pub static OBJECT_PREVIEW_SUBTYPE_ENUM_PROXY: rt::Global<*const i8> = rt::Global::new(c"proxy".as_ptr());

pub static OBJECT_PREVIEW_SUBTYPE_ENUM_PROMISE: rt::Global<*const i8> = rt::Global::new(c"promise".as_ptr());

pub static OBJECT_PREVIEW_SUBTYPE_ENUM_TYPEDARRAY: rt::Global<*const i8> = rt::Global::new(c"typedarray".as_ptr());

pub static OBJECT_PREVIEW_SUBTYPE_ENUM_ARRAYBUFFER: rt::Global<*const i8> = rt::Global::new(c"arraybuffer".as_ptr());

pub static OBJECT_PREVIEW_SUBTYPE_ENUM_DATAVIEW: rt::Global<*const i8> = rt::Global::new(c"dataview".as_ptr());

pub static OBJECT_PREVIEW_SUBTYPE_ENUM_WEBASSEMBLYMEMORY: rt::Global<*const i8> =
    rt::Global::new(c"webassemblymemory".as_ptr());

pub static OBJECT_PREVIEW_SUBTYPE_ENUM_WASMVALUE: rt::Global<*const i8> = rt::Global::new(c"wasmvalue".as_ptr());

pub static OBJECT_PREVIEW_SUBTYPE_ENUM_DEFERREDMODULE: rt::Global<*const i8> =
    rt::Global::new(c"deferredmodule".as_ptr());

pub static OBJECT_PREVIEW_SUBTYPE_ENUM_TRUSTEDTYPE: rt::Global<*const i8> = rt::Global::new(c"trustedtype".as_ptr());

impl ObjectPreview {
    pub unsafe fn deserializer_descriptor() -> *const DeserializerDescriptor {
        if OBJECT_PREVIEW_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.begin() {
            DeserializerDescriptor::construct(
                OBJECT_PREVIEW_DESERIALIZER_DESCRIPTOR_S_DESC.start(),
                OBJECT_PREVIEW_DESERIALIZER_DESCRIPTOR_FIELDS.p() as *const DeserializerDescriptorField,
                size_of::<[DeserializerDescriptorField; 6]>() / size_of::<DeserializerDescriptorField>(),
            );
            OBJECT_PREVIEW_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.end();
        }
        OBJECT_PREVIEW_DESERIALIZER_DESCRIPTOR_S_DESC.p()
    }
}

impl Debugger::DeserializerDescriptor for ObjectPreview {
    #[inline(always)]
    unsafe fn deserializer_descriptor() -> *const DeserializerDescriptor { ObjectPreview::deserializer_descriptor() }
}

pub static OBJECT_PREVIEW_DESERIALIZER_DESCRIPTOR_FIELDS: rt::Const<[DeserializerDescriptorField; 6]> =
    rt::Const::new([
        DeserializerDescriptorField {
            name: span::<i8, *const i8> { __data: c"description".as_ptr(), __size: 11, _of: std::marker::PhantomData },
            is_optional: true,
            deserializer: Some(ObjectPreviewDeserializerDescriptorClosure_3::__invoke),
        },
        DeserializerDescriptorField {
            name: span::<i8, *const i8> { __data: c"entries".as_ptr(), __size: 7, _of: std::marker::PhantomData },
            is_optional: true,
            deserializer: Some(ObjectPreviewDeserializerDescriptorClosure_4::__invoke),
        },
        DeserializerDescriptorField {
            name: span::<i8, *const i8> { __data: c"overflow".as_ptr(), __size: 8, _of: std::marker::PhantomData },
            is_optional: false,
            deserializer: Some(ObjectPreviewDeserializerDescriptorClosure::__invoke),
        },
        DeserializerDescriptorField {
            name: span::<i8, *const i8> { __data: c"properties".as_ptr(), __size: 10, _of: std::marker::PhantomData },
            is_optional: false,
            deserializer: Some(ObjectPreviewDeserializerDescriptorClosure_5::__invoke),
        },
        DeserializerDescriptorField {
            name: span::<i8, *const i8> { __data: c"subtype".as_ptr(), __size: 7, _of: std::marker::PhantomData },
            is_optional: true,
            deserializer: Some(ObjectPreviewDeserializerDescriptorClosure_6::__invoke),
        },
        DeserializerDescriptorField {
            name: span::<i8, *const i8> { __data: c"type".as_ptr(), __size: 4, _of: std::marker::PhantomData },
            is_optional: false,
            deserializer: Some(ObjectPreviewDeserializerDescriptorClosure_2::__invoke),
        },
    ]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectPreviewDeserializerDescriptorClosure_3 {
    pub _empty: u8,
}

impl ObjectPreviewDeserializerDescriptorClosure_3 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraits_2::deserialize(__state, &raw mut (*(__obj as *mut ObjectPreview)).m_description)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectPreviewDeserializerDescriptorClosure_4 {
    pub _empty: u8,
}

impl ObjectPreviewDeserializerDescriptorClosure_4 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraitsVectorUniquePtr::<UniquePtrEntryPreviewUniquePtrVector>::deserialize_unique_ptr_vector_unique_ptr_ptr(__state, &raw mut (*(__obj as *mut ObjectPreview)).m_entries)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectPreviewDeserializerDescriptorClosure {
    pub _empty: u8,
}

impl ObjectPreviewDeserializerDescriptorClosure {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraitsBool::deserialize(__state, &raw mut (*(__obj as *mut ObjectPreview)).m_overflow)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectPreviewDeserializerDescriptorClosure_5 {
    pub _empty: u8,
}

impl ObjectPreviewDeserializerDescriptorClosure_5 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraitsVectorUniquePtr::<UniquePtrPropertyPreviewUniquePtrVector>::deserialize(
            __state,
            &raw mut (*(__obj as *mut ObjectPreview)).m_properties,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectPreviewDeserializerDescriptorClosure_6 {
    pub _empty: u8,
}

impl ObjectPreviewDeserializerDescriptorClosure_6 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraits_2::deserialize(__state, &raw mut (*(__obj as *mut ObjectPreview)).m_subtype)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectPreviewDeserializerDescriptorClosure_2 {
    pub _empty: u8,
}

impl ObjectPreviewDeserializerDescriptorClosure_2 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraitsString16::deserialize(__state, &raw mut (*(__obj as *mut ObjectPreview)).m_type)
    }
}

pub static OBJECT_PREVIEW_DESERIALIZER_DESCRIPTOR_S_DESC: rt::Late<DeserializerDescriptor> = rt::Late::zeroed();

pub static OBJECT_PREVIEW_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl ObjectPreview {
    pub unsafe fn append_serialized(this: *const Self, bytes: *mut VectorWasmType) {
        rt::local!(serializer = ContainerSerializer::construct(bytes, encode_indefinite_length_map_start()));
        v8_crdtp_serialize_field!(rt::literal(b"type\0"), &raw const (*this).m_type, serializer);
        ContainerSerializer::add_field_optional::<String16, ProtocolTypeTraitsString16>(
            serializer,
            make_span::<8>(rt::literal(b"subtype\0")),
            &raw const (*this).m_subtype,
        );
        ContainerSerializer::add_field_optional::<String16, ProtocolTypeTraitsString16>(
            serializer,
            make_span::<12>(rt::literal(b"description\0")),
            &raw const (*this).m_description,
        );
        ContainerSerializer::add_field::<bool, ProtocolTypeTraitsBool>(
            serializer,
            make_span::<9>(rt::literal(b"overflow\0")),
            &raw const (*this).m_overflow,
        );
        ContainerSerializer::add_field_unique_ptr::<
            VectorPropertyPreview,
            ProtocolTypeTraitsVector<VectorPropertyPreview>,
        >(serializer, make_span::<11>(rt::literal(b"properties\0")), (*this).m_properties);
        ContainerSerializer::add_field_unique_ptr::<VectorEntryPreview, ProtocolTypeTraitsVector<VectorEntryPreview>>(
            serializer,
            make_span::<8>(rt::literal(b"entries\0")),
            (*this).m_entries,
        );
        ContainerSerializer::encode_stop(serializer);
    }
}

impl AppendSerialized for ObjectPreview {
    #[inline(always)]
    unsafe fn append_serialized(this: *const Self, bytes: *mut VectorWasmType) {
        ObjectPreview::append_serialized(this, bytes)
    }
}

pub static PROPERTY_PREVIEW_TYPE_ENUM_OBJECT: rt::Global<*const i8> = rt::Global::new(c"object".as_ptr());

pub static PROPERTY_PREVIEW_TYPE_ENUM_FUNCTION: rt::Global<*const i8> = rt::Global::new(c"function".as_ptr());

pub static PROPERTY_PREVIEW_TYPE_ENUM_UNDEFINED: rt::Global<*const i8> = rt::Global::new(c"undefined".as_ptr());

pub static PROPERTY_PREVIEW_TYPE_ENUM_STRING: rt::Global<*const i8> = rt::Global::new(c"string".as_ptr());

pub static PROPERTY_PREVIEW_TYPE_ENUM_NUMBER: rt::Global<*const i8> = rt::Global::new(c"number".as_ptr());

pub static PROPERTY_PREVIEW_TYPE_ENUM_BOOLEAN: rt::Global<*const i8> = rt::Global::new(c"boolean".as_ptr());

pub static PROPERTY_PREVIEW_TYPE_ENUM_SYMBOL: rt::Global<*const i8> = rt::Global::new(c"symbol".as_ptr());

pub static TYPE_ENUM_ACCESSOR: rt::Global<*const i8> = rt::Global::new(c"accessor".as_ptr());

pub static PROPERTY_PREVIEW_TYPE_ENUM_BIGINT: rt::Global<*const i8> = rt::Global::new(c"bigint".as_ptr());

pub static PROPERTY_PREVIEW_SUBTYPE_ENUM_ARRAY: rt::Global<*const i8> = rt::Global::new(c"array".as_ptr());

pub static PROPERTY_PREVIEW_SUBTYPE_ENUM_NULL: rt::Global<*const i8> = rt::Global::new(c"null".as_ptr());

pub static PROPERTY_PREVIEW_SUBTYPE_ENUM_NODE: rt::Global<*const i8> = rt::Global::new(c"node".as_ptr());

pub static PROPERTY_PREVIEW_SUBTYPE_ENUM_REGEXP: rt::Global<*const i8> = rt::Global::new(c"regexp".as_ptr());

pub static PROPERTY_PREVIEW_SUBTYPE_ENUM_DATE: rt::Global<*const i8> = rt::Global::new(c"date".as_ptr());

pub static PROPERTY_PREVIEW_SUBTYPE_ENUM_MAP: rt::Global<*const i8> = rt::Global::new(c"map".as_ptr());

pub static PROPERTY_PREVIEW_SUBTYPE_ENUM_SET: rt::Global<*const i8> = rt::Global::new(c"set".as_ptr());

pub static PROPERTY_PREVIEW_SUBTYPE_ENUM_WEAKMAP: rt::Global<*const i8> = rt::Global::new(c"weakmap".as_ptr());

pub static PROPERTY_PREVIEW_SUBTYPE_ENUM_WEAKSET: rt::Global<*const i8> = rt::Global::new(c"weakset".as_ptr());

pub static PROPERTY_PREVIEW_SUBTYPE_ENUM_ITERATOR: rt::Global<*const i8> = rt::Global::new(c"iterator".as_ptr());

pub static PROPERTY_PREVIEW_SUBTYPE_ENUM_GENERATOR: rt::Global<*const i8> = rt::Global::new(c"generator".as_ptr());

pub static PROPERTY_PREVIEW_SUBTYPE_ENUM_ERROR: rt::Global<*const i8> = rt::Global::new(c"error".as_ptr());

pub static PROPERTY_PREVIEW_SUBTYPE_ENUM_PROXY: rt::Global<*const i8> = rt::Global::new(c"proxy".as_ptr());

pub static PROPERTY_PREVIEW_SUBTYPE_ENUM_PROMISE: rt::Global<*const i8> = rt::Global::new(c"promise".as_ptr());

pub static PROPERTY_PREVIEW_SUBTYPE_ENUM_TYPEDARRAY: rt::Global<*const i8> = rt::Global::new(c"typedarray".as_ptr());

pub static PROPERTY_PREVIEW_SUBTYPE_ENUM_ARRAYBUFFER: rt::Global<*const i8> = rt::Global::new(c"arraybuffer".as_ptr());

pub static PROPERTY_PREVIEW_SUBTYPE_ENUM_DATAVIEW: rt::Global<*const i8> = rt::Global::new(c"dataview".as_ptr());

pub static PROPERTY_PREVIEW_SUBTYPE_ENUM_WEBASSEMBLYMEMORY: rt::Global<*const i8> =
    rt::Global::new(c"webassemblymemory".as_ptr());

pub static PROPERTY_PREVIEW_SUBTYPE_ENUM_WASMVALUE: rt::Global<*const i8> = rt::Global::new(c"wasmvalue".as_ptr());

pub static PROPERTY_PREVIEW_SUBTYPE_ENUM_DEFERREDMODULE: rt::Global<*const i8> =
    rt::Global::new(c"deferredmodule".as_ptr());

pub static PROPERTY_PREVIEW_SUBTYPE_ENUM_TRUSTEDTYPE: rt::Global<*const i8> = rt::Global::new(c"trustedtype".as_ptr());

impl PropertyPreview {
    pub unsafe fn deserializer_descriptor() -> *const DeserializerDescriptor {
        if PROPERTY_PREVIEW_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.begin() {
            DeserializerDescriptor::construct(
                PROPERTY_PREVIEW_DESERIALIZER_DESCRIPTOR_S_DESC.start(),
                PROPERTY_PREVIEW_DESERIALIZER_DESCRIPTOR_FIELDS.p() as *const DeserializerDescriptorField,
                size_of::<[DeserializerDescriptorField; 5]>() / size_of::<DeserializerDescriptorField>(),
            );
            PROPERTY_PREVIEW_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.end();
        }
        PROPERTY_PREVIEW_DESERIALIZER_DESCRIPTOR_S_DESC.p()
    }
}

impl Debugger::DeserializerDescriptor for PropertyPreview {
    #[inline(always)]
    unsafe fn deserializer_descriptor() -> *const DeserializerDescriptor { PropertyPreview::deserializer_descriptor() }
}

pub static PROPERTY_PREVIEW_DESERIALIZER_DESCRIPTOR_FIELDS: rt::Const<[DeserializerDescriptorField; 5]> =
    rt::Const::new([
        DeserializerDescriptorField {
            name: span::<i8, *const i8> { __data: c"name".as_ptr(), __size: 4, _of: std::marker::PhantomData },
            is_optional: false,
            deserializer: Some(PropertyPreviewDeserializerDescriptorClosure::__invoke),
        },
        DeserializerDescriptorField {
            name: span::<i8, *const i8> { __data: c"subtype".as_ptr(), __size: 7, _of: std::marker::PhantomData },
            is_optional: true,
            deserializer: Some(PropertyPreviewDeserializerDescriptorClosure_3::__invoke),
        },
        DeserializerDescriptorField {
            name: span::<i8, *const i8> { __data: c"type".as_ptr(), __size: 4, _of: std::marker::PhantomData },
            is_optional: false,
            deserializer: Some(PropertyPreviewDeserializerDescriptorClosure_2::__invoke),
        },
        DeserializerDescriptorField {
            name: span::<i8, *const i8> { __data: c"value".as_ptr(), __size: 5, _of: std::marker::PhantomData },
            is_optional: true,
            deserializer: Some(PropertyPreviewDeserializerDescriptorClosure_4::__invoke),
        },
        DeserializerDescriptorField {
            name: span::<i8, *const i8> { __data: c"valuePreview".as_ptr(), __size: 12, _of: std::marker::PhantomData },
            is_optional: true,
            deserializer: Some(PropertyPreviewDeserializerDescriptorClosure_5::__invoke),
        },
    ]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PropertyPreviewDeserializerDescriptorClosure {
    pub _empty: u8,
}

impl PropertyPreviewDeserializerDescriptorClosure {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraitsString16::deserialize(__state, &raw mut (*(__obj as *mut PropertyPreview)).m_name)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PropertyPreviewDeserializerDescriptorClosure_3 {
    pub _empty: u8,
}

impl PropertyPreviewDeserializerDescriptorClosure_3 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraits_2::deserialize(__state, &raw mut (*(__obj as *mut PropertyPreview)).m_subtype)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PropertyPreviewDeserializerDescriptorClosure_2 {
    pub _empty: u8,
}

impl PropertyPreviewDeserializerDescriptorClosure_2 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraitsString16::deserialize(__state, &raw mut (*(__obj as *mut PropertyPreview)).m_type)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PropertyPreviewDeserializerDescriptorClosure_4 {
    pub _empty: u8,
}

impl PropertyPreviewDeserializerDescriptorClosure_4 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraits_2::deserialize(__state, &raw mut (*(__obj as *mut PropertyPreview)).m_value)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PropertyPreviewDeserializerDescriptorClosure_5 {
    pub _empty: u8,
}

impl PropertyPreviewDeserializerDescriptorClosure_5 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraitsUniquePtr::<UniquePtrObjectPreview>::deserialize(
            __state,
            &raw mut (*(__obj as *mut PropertyPreview)).m_value_preview,
        )
    }
}

pub static PROPERTY_PREVIEW_DESERIALIZER_DESCRIPTOR_S_DESC: rt::Late<DeserializerDescriptor> = rt::Late::zeroed();

pub static PROPERTY_PREVIEW_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl PropertyPreview {
    pub unsafe fn append_serialized(this: *const Self, bytes: *mut VectorWasmType) {
        rt::local!(serializer = ContainerSerializer::construct(bytes, encode_indefinite_length_map_start()));
        v8_crdtp_serialize_field!(rt::literal(b"name\0"), &raw const (*this).m_name, serializer);
        v8_crdtp_serialize_field!(rt::literal(b"type\0"), &raw const (*this).m_type, serializer);
        ContainerSerializer::add_field_optional::<String16, ProtocolTypeTraitsString16>(
            serializer,
            make_span::<6>(rt::literal(b"value\0")),
            &raw const (*this).m_value,
        );
        ContainerSerializer::add_field_unique_ptr::<ObjectPreview, protocol_core::ProtocolTypeTraits<ObjectPreview>>(
            serializer,
            make_span::<13>(rt::literal(b"valuePreview\0")),
            (*this).m_value_preview,
        );
        ContainerSerializer::add_field_optional::<String16, ProtocolTypeTraitsString16>(
            serializer,
            make_span::<8>(rt::literal(b"subtype\0")),
            &raw const (*this).m_subtype,
        );
        ContainerSerializer::encode_stop(serializer);
    }
}

impl AppendSerialized for PropertyPreview {
    #[inline(always)]
    unsafe fn append_serialized(this: *const Self, bytes: *mut VectorWasmType) {
        PropertyPreview::append_serialized(this, bytes)
    }
}

impl EntryPreview {
    pub unsafe fn deserializer_descriptor() -> *const DeserializerDescriptor {
        if ENTRY_PREVIEW_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.begin() {
            DeserializerDescriptor::construct(
                ENTRY_PREVIEW_DESERIALIZER_DESCRIPTOR_S_DESC.start(),
                ENTRY_PREVIEW_DESERIALIZER_DESCRIPTOR_FIELDS.p() as *const DeserializerDescriptorField,
                size_of::<[DeserializerDescriptorField; 2]>() / size_of::<DeserializerDescriptorField>(),
            );
            ENTRY_PREVIEW_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.end();
        }
        ENTRY_PREVIEW_DESERIALIZER_DESCRIPTOR_S_DESC.p()
    }
}

impl Debugger::DeserializerDescriptor for EntryPreview {
    #[inline(always)]
    unsafe fn deserializer_descriptor() -> *const DeserializerDescriptor { EntryPreview::deserializer_descriptor() }
}

pub static ENTRY_PREVIEW_DESERIALIZER_DESCRIPTOR_FIELDS: rt::Const<[DeserializerDescriptorField; 2]> =
    rt::Const::new([
        DeserializerDescriptorField {
            name: span::<i8, *const i8> { __data: c"key".as_ptr(), __size: 3, _of: std::marker::PhantomData },
            is_optional: true,
            deserializer: Some(EntryPreviewDeserializerDescriptorClosure::__invoke),
        },
        DeserializerDescriptorField {
            name: span::<i8, *const i8> { __data: c"value".as_ptr(), __size: 5, _of: std::marker::PhantomData },
            is_optional: false,
            deserializer: Some(EntryPreviewDeserializerDescriptorClosure_2::__invoke),
        },
    ]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EntryPreviewDeserializerDescriptorClosure {
    pub _empty: u8,
}

impl EntryPreviewDeserializerDescriptorClosure {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraitsUniquePtr::<UniquePtrObjectPreview>::deserialize(
            __state,
            &raw mut (*(__obj as *mut EntryPreview)).m_key,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EntryPreviewDeserializerDescriptorClosure_2 {
    pub _empty: u8,
}

impl EntryPreviewDeserializerDescriptorClosure_2 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraitsUniquePtr::<UniquePtrObjectPreview>::deserialize(
            __state,
            &raw mut (*(__obj as *mut EntryPreview)).m_value,
        )
    }
}

pub static ENTRY_PREVIEW_DESERIALIZER_DESCRIPTOR_S_DESC: rt::Late<DeserializerDescriptor> = rt::Late::zeroed();

pub static ENTRY_PREVIEW_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl EntryPreview {
    pub unsafe fn append_serialized(this: *const Self, bytes: *mut VectorWasmType) {
        rt::local!(serializer = ContainerSerializer::construct(bytes, encode_indefinite_length_map_start()));
        ContainerSerializer::add_field_unique_ptr::<ObjectPreview, protocol_core::ProtocolTypeTraits<ObjectPreview>>(
            serializer,
            make_span::<4>(rt::literal(b"key\0")),
            (*this).m_key,
        );
        ContainerSerializer::add_field_unique_ptr::<ObjectPreview, protocol_core::ProtocolTypeTraits<ObjectPreview>>(
            serializer,
            make_span::<6>(rt::literal(b"value\0")),
            (*this).m_value,
        );
        ContainerSerializer::encode_stop(serializer);
    }
}

impl AppendSerialized for EntryPreview {
    #[inline(always)]
    unsafe fn append_serialized(this: *const Self, bytes: *mut VectorWasmType) {
        EntryPreview::append_serialized(this, bytes)
    }
}

impl PropertyDescriptor {
    pub unsafe fn deserializer_descriptor() -> *const DeserializerDescriptor {
        if PROPERTY_DESCRIPTOR_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.begin() {
            DeserializerDescriptor::construct(
                PROPERTY_DESCRIPTOR_DESERIALIZER_DESCRIPTOR_S_DESC.start(),
                PROPERTY_DESCRIPTOR_DESERIALIZER_DESCRIPTOR_FIELDS.p() as *const DeserializerDescriptorField,
                size_of::<[DeserializerDescriptorField; 10]>() / size_of::<DeserializerDescriptorField>(),
            );
            PROPERTY_DESCRIPTOR_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.end();
        }
        PROPERTY_DESCRIPTOR_DESERIALIZER_DESCRIPTOR_S_DESC.p()
    }
}

pub static PROPERTY_DESCRIPTOR_DESERIALIZER_DESCRIPTOR_FIELDS: rt::Const<[DeserializerDescriptorField; 10]> =
    rt::Const::new([
        DeserializerDescriptorField {
            name: span::<i8, *const i8> { __data: c"configurable".as_ptr(), __size: 12, _of: std::marker::PhantomData },
            is_optional: false,
            deserializer: Some(PropertyDescriptorDeserializerDescriptorClosure::__invoke),
        },
        DeserializerDescriptorField {
            name: span::<i8, *const i8> { __data: c"enumerable".as_ptr(), __size: 10, _of: std::marker::PhantomData },
            is_optional: false,
            deserializer: Some(PropertyDescriptorDeserializerDescriptorClosure_2::__invoke),
        },
        DeserializerDescriptorField {
            name: span::<i8, *const i8> { __data: c"get".as_ptr(), __size: 3, _of: std::marker::PhantomData },
            is_optional: true,
            deserializer: Some(PropertyDescriptorDeserializerDescriptorClosure_4::__invoke),
        },
        DeserializerDescriptorField {
            name: span::<i8, *const i8> { __data: c"isOwn".as_ptr(), __size: 5, _of: std::marker::PhantomData },
            is_optional: true,
            deserializer: Some(PropertyDescriptorDeserializerDescriptorClosure_5::__invoke),
        },
        DeserializerDescriptorField {
            name: span::<i8, *const i8> { __data: c"name".as_ptr(), __size: 4, _of: std::marker::PhantomData },
            is_optional: false,
            deserializer: Some(PropertyDescriptorDeserializerDescriptorClosure_3::__invoke),
        },
        DeserializerDescriptorField {
            name: span::<i8, *const i8> { __data: c"set".as_ptr(), __size: 3, _of: std::marker::PhantomData },
            is_optional: true,
            deserializer: Some(PropertyDescriptorDeserializerDescriptorClosure_6::__invoke),
        },
        DeserializerDescriptorField {
            name: span::<i8, *const i8> { __data: c"symbol".as_ptr(), __size: 6, _of: std::marker::PhantomData },
            is_optional: true,
            deserializer: Some(PropertyDescriptorDeserializerDescriptorClosure_7::__invoke),
        },
        DeserializerDescriptorField {
            name: span::<i8, *const i8> { __data: c"value".as_ptr(), __size: 5, _of: std::marker::PhantomData },
            is_optional: true,
            deserializer: Some(PropertyDescriptorDeserializerDescriptorClosure_8::__invoke),
        },
        DeserializerDescriptorField {
            name: span::<i8, *const i8> { __data: c"wasThrown".as_ptr(), __size: 9, _of: std::marker::PhantomData },
            is_optional: true,
            deserializer: Some(PropertyDescriptorDeserializerDescriptorClosure_9::__invoke),
        },
        DeserializerDescriptorField {
            name: span::<i8, *const i8> { __data: c"writable".as_ptr(), __size: 8, _of: std::marker::PhantomData },
            is_optional: true,
            deserializer: Some(PropertyDescriptorDeserializerDescriptorClosure_10::__invoke),
        },
    ]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PropertyDescriptorDeserializerDescriptorClosure {
    pub _empty: u8,
}

impl PropertyDescriptorDeserializerDescriptorClosure {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraitsBool::deserialize(__state, &raw mut (*(__obj as *mut PropertyDescriptor)).m_configurable)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PropertyDescriptorDeserializerDescriptorClosure_2 {
    pub _empty: u8,
}

impl PropertyDescriptorDeserializerDescriptorClosure_2 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraitsBool::deserialize(__state, &raw mut (*(__obj as *mut PropertyDescriptor)).m_enumerable)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PropertyDescriptorDeserializerDescriptorClosure_4 {
    pub _empty: u8,
}

impl PropertyDescriptorDeserializerDescriptorClosure_4 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraitsUniquePtr::<UniquePtrRemoteObject_2>::deserialize(
            __state,
            &raw mut (*(__obj as *mut PropertyDescriptor)).m_get,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PropertyDescriptorDeserializerDescriptorClosure_5 {
    pub _empty: u8,
}

impl PropertyDescriptorDeserializerDescriptorClosure_5 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraitsOptional::<optional<bool>>::deserialize(
            __state,
            &raw mut (*(__obj as *mut PropertyDescriptor)).m_is_own,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PropertyDescriptorDeserializerDescriptorClosure_3 {
    pub _empty: u8,
}

impl PropertyDescriptorDeserializerDescriptorClosure_3 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraitsString16::deserialize(__state, &raw mut (*(__obj as *mut PropertyDescriptor)).m_name)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PropertyDescriptorDeserializerDescriptorClosure_6 {
    pub _empty: u8,
}

impl PropertyDescriptorDeserializerDescriptorClosure_6 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraitsUniquePtr::<UniquePtrRemoteObject_2>::deserialize(
            __state,
            &raw mut (*(__obj as *mut PropertyDescriptor)).m_set,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PropertyDescriptorDeserializerDescriptorClosure_7 {
    pub _empty: u8,
}

impl PropertyDescriptorDeserializerDescriptorClosure_7 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraitsUniquePtr::<UniquePtrRemoteObject_2>::deserialize(
            __state,
            &raw mut (*(__obj as *mut PropertyDescriptor)).m_symbol,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PropertyDescriptorDeserializerDescriptorClosure_8 {
    pub _empty: u8,
}

impl PropertyDescriptorDeserializerDescriptorClosure_8 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraitsUniquePtr::<UniquePtrRemoteObject_2>::deserialize(
            __state,
            &raw mut (*(__obj as *mut PropertyDescriptor)).m_value,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PropertyDescriptorDeserializerDescriptorClosure_9 {
    pub _empty: u8,
}

impl PropertyDescriptorDeserializerDescriptorClosure_9 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraitsOptional::<optional<bool>>::deserialize(
            __state,
            &raw mut (*(__obj as *mut PropertyDescriptor)).m_was_thrown,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PropertyDescriptorDeserializerDescriptorClosure_10 {
    pub _empty: u8,
}

impl PropertyDescriptorDeserializerDescriptorClosure_10 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraitsOptional::<optional<bool>>::deserialize(
            __state,
            &raw mut (*(__obj as *mut PropertyDescriptor)).m_writable,
        )
    }
}

pub static PROPERTY_DESCRIPTOR_DESERIALIZER_DESCRIPTOR_S_DESC: rt::Late<DeserializerDescriptor> = rt::Late::zeroed();

pub static PROPERTY_DESCRIPTOR_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl PropertyDescriptor {
    pub unsafe fn append_serialized(this: *const Self, bytes: *mut VectorWasmType) {
        rt::local!(serializer = ContainerSerializer::construct(bytes, encode_indefinite_length_map_start()));
        v8_crdtp_serialize_field!(rt::literal(b"name\0"), &raw const (*this).m_name, serializer);
        ContainerSerializer::add_field_unique_ptr::<RemoteObject, protocol_core::ProtocolTypeTraits<RemoteObject>>(
            serializer,
            make_span::<6>(rt::literal(b"value\0")),
            (*this).m_value,
        );
        ContainerSerializer::add_field_optional_2::<bool, ProtocolTypeTraitsBool>(
            serializer,
            make_span::<9>(rt::literal(b"writable\0")),
            &raw const (*this).m_writable,
        );
        ContainerSerializer::add_field_unique_ptr::<RemoteObject, protocol_core::ProtocolTypeTraits<RemoteObject>>(
            serializer,
            make_span::<4>(rt::literal(b"get\0")),
            (*this).m_get,
        );
        ContainerSerializer::add_field_unique_ptr::<RemoteObject, protocol_core::ProtocolTypeTraits<RemoteObject>>(
            serializer,
            make_span::<4>(rt::literal(b"set\0")),
            (*this).m_set,
        );
        ContainerSerializer::add_field::<bool, ProtocolTypeTraitsBool>(
            serializer,
            make_span::<13>(rt::literal(b"configurable\0")),
            &raw const (*this).m_configurable,
        );
        ContainerSerializer::add_field::<bool, ProtocolTypeTraitsBool>(
            serializer,
            make_span::<11>(rt::literal(b"enumerable\0")),
            &raw const (*this).m_enumerable,
        );
        ContainerSerializer::add_field_optional_2::<bool, ProtocolTypeTraitsBool>(
            serializer,
            make_span::<10>(rt::literal(b"wasThrown\0")),
            &raw const (*this).m_was_thrown,
        );
        ContainerSerializer::add_field_optional_2::<bool, ProtocolTypeTraitsBool>(
            serializer,
            make_span::<6>(rt::literal(b"isOwn\0")),
            &raw const (*this).m_is_own,
        );
        ContainerSerializer::add_field_unique_ptr::<RemoteObject, protocol_core::ProtocolTypeTraits<RemoteObject>>(
            serializer,
            make_span::<7>(rt::literal(b"symbol\0")),
            (*this).m_symbol,
        );
        ContainerSerializer::encode_stop(serializer);
    }
}

impl AppendSerialized for PropertyDescriptor {
    #[inline(always)]
    unsafe fn append_serialized(this: *const Self, bytes: *mut VectorWasmType) {
        PropertyDescriptor::append_serialized(this, bytes)
    }
}

impl InternalPropertyDescriptor {
    pub unsafe fn deserializer_descriptor() -> *const DeserializerDescriptor {
        if INTERNAL_PROPERTY_DESCRIPTOR_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.begin() {
            DeserializerDescriptor::construct(
                INTERNAL_PROPERTY_DESCRIPTOR_DESERIALIZER_DESCRIPTOR_S_DESC.start(),
                INTERNAL_PROPERTY_DESCRIPTOR_DESERIALIZER_DESCRIPTOR_FIELDS.p() as *const DeserializerDescriptorField,
                size_of::<[DeserializerDescriptorField; 2]>() / size_of::<DeserializerDescriptorField>(),
            );
            INTERNAL_PROPERTY_DESCRIPTOR_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.end();
        }
        INTERNAL_PROPERTY_DESCRIPTOR_DESERIALIZER_DESCRIPTOR_S_DESC.p()
    }
}

pub static INTERNAL_PROPERTY_DESCRIPTOR_DESERIALIZER_DESCRIPTOR_FIELDS: rt::Const<[DeserializerDescriptorField; 2]> =
    rt::Const::new([
        DeserializerDescriptorField {
            name: span::<i8, *const i8> { __data: c"name".as_ptr(), __size: 4, _of: std::marker::PhantomData },
            is_optional: false,
            deserializer: Some(InternalPropertyDescriptorDeserializerDescriptorClosure::__invoke),
        },
        DeserializerDescriptorField {
            name: span::<i8, *const i8> { __data: c"value".as_ptr(), __size: 5, _of: std::marker::PhantomData },
            is_optional: true,
            deserializer: Some(InternalPropertyDescriptorDeserializerDescriptorClosure_2::__invoke),
        },
    ]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InternalPropertyDescriptorDeserializerDescriptorClosure {
    pub _empty: u8,
}

impl InternalPropertyDescriptorDeserializerDescriptorClosure {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraitsString16::deserialize(__state, &raw mut (*(__obj as *mut InternalPropertyDescriptor)).m_name)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InternalPropertyDescriptorDeserializerDescriptorClosure_2 {
    pub _empty: u8,
}

impl InternalPropertyDescriptorDeserializerDescriptorClosure_2 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraitsUniquePtr::<UniquePtrRemoteObject_2>::deserialize(
            __state,
            &raw mut (*(__obj as *mut InternalPropertyDescriptor)).m_value,
        )
    }
}

pub static INTERNAL_PROPERTY_DESCRIPTOR_DESERIALIZER_DESCRIPTOR_S_DESC: rt::Late<DeserializerDescriptor> =
    rt::Late::zeroed();

pub static INTERNAL_PROPERTY_DESCRIPTOR_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl InternalPropertyDescriptor {
    pub unsafe fn append_serialized(this: *const Self, bytes: *mut VectorWasmType) {
        rt::local!(serializer = ContainerSerializer::construct(bytes, encode_indefinite_length_map_start()));
        v8_crdtp_serialize_field!(rt::literal(b"name\0"), &raw const (*this).m_name, serializer);
        ContainerSerializer::add_field_unique_ptr::<RemoteObject, protocol_core::ProtocolTypeTraits<RemoteObject>>(
            serializer,
            make_span::<6>(rt::literal(b"value\0")),
            (*this).m_value,
        );
        ContainerSerializer::encode_stop(serializer);
    }
}

impl AppendSerialized for InternalPropertyDescriptor {
    #[inline(always)]
    unsafe fn append_serialized(this: *const Self, bytes: *mut VectorWasmType) {
        InternalPropertyDescriptor::append_serialized(this, bytes)
    }
}

impl PrivatePropertyDescriptor {
    pub unsafe fn deserializer_descriptor() -> *const DeserializerDescriptor {
        if PRIVATE_PROPERTY_DESCRIPTOR_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.begin() {
            DeserializerDescriptor::construct(
                PRIVATE_PROPERTY_DESCRIPTOR_DESERIALIZER_DESCRIPTOR_S_DESC.start(),
                PRIVATE_PROPERTY_DESCRIPTOR_DESERIALIZER_DESCRIPTOR_FIELDS.p() as *const DeserializerDescriptorField,
                size_of::<[DeserializerDescriptorField; 4]>() / size_of::<DeserializerDescriptorField>(),
            );
            PRIVATE_PROPERTY_DESCRIPTOR_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.end();
        }
        PRIVATE_PROPERTY_DESCRIPTOR_DESERIALIZER_DESCRIPTOR_S_DESC.p()
    }
}

pub static PRIVATE_PROPERTY_DESCRIPTOR_DESERIALIZER_DESCRIPTOR_FIELDS: rt::Const<[DeserializerDescriptorField; 4]> =
    rt::Const::new([
        DeserializerDescriptorField {
            name: span::<i8, *const i8> { __data: c"get".as_ptr(), __size: 3, _of: std::marker::PhantomData },
            is_optional: true,
            deserializer: Some(PrivatePropertyDescriptorDeserializerDescriptorClosure_2::__invoke),
        },
        DeserializerDescriptorField {
            name: span::<i8, *const i8> { __data: c"name".as_ptr(), __size: 4, _of: std::marker::PhantomData },
            is_optional: false,
            deserializer: Some(PrivatePropertyDescriptorDeserializerDescriptorClosure::__invoke),
        },
        DeserializerDescriptorField {
            name: span::<i8, *const i8> { __data: c"set".as_ptr(), __size: 3, _of: std::marker::PhantomData },
            is_optional: true,
            deserializer: Some(PrivatePropertyDescriptorDeserializerDescriptorClosure_3::__invoke),
        },
        DeserializerDescriptorField {
            name: span::<i8, *const i8> { __data: c"value".as_ptr(), __size: 5, _of: std::marker::PhantomData },
            is_optional: true,
            deserializer: Some(PrivatePropertyDescriptorDeserializerDescriptorClosure_4::__invoke),
        },
    ]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PrivatePropertyDescriptorDeserializerDescriptorClosure_2 {
    pub _empty: u8,
}

impl PrivatePropertyDescriptorDeserializerDescriptorClosure_2 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraitsUniquePtr::<UniquePtrRemoteObject_2>::deserialize(
            __state,
            &raw mut (*(__obj as *mut PrivatePropertyDescriptor)).m_get,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PrivatePropertyDescriptorDeserializerDescriptorClosure {
    pub _empty: u8,
}

impl PrivatePropertyDescriptorDeserializerDescriptorClosure {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraitsString16::deserialize(__state, &raw mut (*(__obj as *mut PrivatePropertyDescriptor)).m_name)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PrivatePropertyDescriptorDeserializerDescriptorClosure_3 {
    pub _empty: u8,
}

impl PrivatePropertyDescriptorDeserializerDescriptorClosure_3 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraitsUniquePtr::<UniquePtrRemoteObject_2>::deserialize(
            __state,
            &raw mut (*(__obj as *mut PrivatePropertyDescriptor)).m_set,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PrivatePropertyDescriptorDeserializerDescriptorClosure_4 {
    pub _empty: u8,
}

impl PrivatePropertyDescriptorDeserializerDescriptorClosure_4 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraitsUniquePtr::<UniquePtrRemoteObject_2>::deserialize(
            __state,
            &raw mut (*(__obj as *mut PrivatePropertyDescriptor)).m_value,
        )
    }
}

pub static PRIVATE_PROPERTY_DESCRIPTOR_DESERIALIZER_DESCRIPTOR_S_DESC: rt::Late<DeserializerDescriptor> =
    rt::Late::zeroed();

pub static PRIVATE_PROPERTY_DESCRIPTOR_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl PrivatePropertyDescriptor {
    pub unsafe fn append_serialized(this: *const Self, bytes: *mut VectorWasmType) {
        rt::local!(serializer = ContainerSerializer::construct(bytes, encode_indefinite_length_map_start()));
        v8_crdtp_serialize_field!(rt::literal(b"name\0"), &raw const (*this).m_name, serializer);
        ContainerSerializer::add_field_unique_ptr::<RemoteObject, protocol_core::ProtocolTypeTraits<RemoteObject>>(
            serializer,
            make_span::<6>(rt::literal(b"value\0")),
            (*this).m_value,
        );
        ContainerSerializer::add_field_unique_ptr::<RemoteObject, protocol_core::ProtocolTypeTraits<RemoteObject>>(
            serializer,
            make_span::<4>(rt::literal(b"get\0")),
            (*this).m_get,
        );
        ContainerSerializer::add_field_unique_ptr::<RemoteObject, protocol_core::ProtocolTypeTraits<RemoteObject>>(
            serializer,
            make_span::<4>(rt::literal(b"set\0")),
            (*this).m_set,
        );
        ContainerSerializer::encode_stop(serializer);
    }
}

impl AppendSerialized for PrivatePropertyDescriptor {
    #[inline(always)]
    unsafe fn append_serialized(this: *const Self, bytes: *mut VectorWasmType) {
        PrivatePropertyDescriptor::append_serialized(this, bytes)
    }
}

impl CallArgument {
    pub unsafe fn deserializer_descriptor() -> *const DeserializerDescriptor {
        if CALL_ARGUMENT_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.begin() {
            DeserializerDescriptor::construct(
                CALL_ARGUMENT_DESERIALIZER_DESCRIPTOR_S_DESC.start(),
                CALL_ARGUMENT_DESERIALIZER_DESCRIPTOR_FIELDS.p() as *const DeserializerDescriptorField,
                size_of::<[DeserializerDescriptorField; 3]>() / size_of::<DeserializerDescriptorField>(),
            );
            CALL_ARGUMENT_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.end();
        }
        CALL_ARGUMENT_DESERIALIZER_DESCRIPTOR_S_DESC.p()
    }
}

impl Debugger::DeserializerDescriptor for CallArgument {
    #[inline(always)]
    unsafe fn deserializer_descriptor() -> *const DeserializerDescriptor { CallArgument::deserializer_descriptor() }
}

pub static CALL_ARGUMENT_DESERIALIZER_DESCRIPTOR_FIELDS: rt::Const<[DeserializerDescriptorField; 3]> =
    rt::Const::new([
        DeserializerDescriptorField {
            name: span::<i8, *const i8> { __data: c"objectId".as_ptr(), __size: 8, _of: std::marker::PhantomData },
            is_optional: true,
            deserializer: Some(CallArgumentDeserializerDescriptorClosure_2::__invoke),
        },
        DeserializerDescriptorField {
            name: span::<i8, *const i8> {
                __data: c"unserializableValue".as_ptr(),
                __size: 19,
                _of: std::marker::PhantomData,
            },
            is_optional: true,
            deserializer: Some(CallArgumentDeserializerDescriptorClosure_3::__invoke),
        },
        DeserializerDescriptorField {
            name: span::<i8, *const i8> { __data: c"value".as_ptr(), __size: 5, _of: std::marker::PhantomData },
            is_optional: true,
            deserializer: Some(CallArgumentDeserializerDescriptorClosure::__invoke),
        },
    ]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallArgumentDeserializerDescriptorClosure_2 {
    pub _empty: u8,
}

impl CallArgumentDeserializerDescriptorClosure_2 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraits_2::deserialize(__state, &raw mut (*(__obj as *mut CallArgument)).m_object_id)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallArgumentDeserializerDescriptorClosure_3 {
    pub _empty: u8,
}

impl CallArgumentDeserializerDescriptorClosure_3 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraits_2::deserialize(__state, &raw mut (*(__obj as *mut CallArgument)).m_unserializable_value)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallArgumentDeserializerDescriptorClosure {
    pub _empty: u8,
}

impl CallArgumentDeserializerDescriptorClosure {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraitsValue::deserialize(__state, &raw mut (*(__obj as *mut CallArgument)).m_value)
    }
}

pub static CALL_ARGUMENT_DESERIALIZER_DESCRIPTOR_S_DESC: rt::Late<DeserializerDescriptor> = rt::Late::zeroed();

pub static CALL_ARGUMENT_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl CallArgument {
    pub unsafe fn append_serialized(this: *const Self, bytes: *mut VectorWasmType) {
        rt::local!(serializer = ContainerSerializer::construct(bytes, encode_indefinite_length_map_start()));
        ContainerSerializer::add_field_unique_ptr::<Value, ProtocolTypeTraits<Value>>(
            serializer,
            make_span::<6>(rt::literal(b"value\0")),
            (*this).m_value,
        );
        ContainerSerializer::add_field_optional::<String16, ProtocolTypeTraitsString16>(
            serializer,
            make_span::<20>(rt::literal(b"unserializableValue\0")),
            &raw const (*this).m_unserializable_value,
        );
        ContainerSerializer::add_field_optional::<String16, ProtocolTypeTraitsString16>(
            serializer,
            make_span::<9>(rt::literal(b"objectId\0")),
            &raw const (*this).m_object_id,
        );
        ContainerSerializer::encode_stop(serializer);
    }
}

impl ExecutionContextDescription {
    pub unsafe fn deserializer_descriptor() -> *const DeserializerDescriptor {
        if EXECUTION_CONTEXT_DESCRIPTION_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.begin() {
            DeserializerDescriptor::construct(
                EXECUTION_CONTEXT_DESCRIPTION_DESERIALIZER_DESCRIPTOR_S_DESC.start(),
                EXECUTION_CONTEXT_DESCRIPTION_DESERIALIZER_DESCRIPTOR_FIELDS.p() as *const DeserializerDescriptorField,
                size_of::<[DeserializerDescriptorField; 5]>() / size_of::<DeserializerDescriptorField>(),
            );
            EXECUTION_CONTEXT_DESCRIPTION_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.end();
        }
        EXECUTION_CONTEXT_DESCRIPTION_DESERIALIZER_DESCRIPTOR_S_DESC.p()
    }
}

pub static EXECUTION_CONTEXT_DESCRIPTION_DESERIALIZER_DESCRIPTOR_FIELDS: rt::Const<[DeserializerDescriptorField; 5]> =
    rt::Const::new([
        DeserializerDescriptorField {
            name: span::<i8, *const i8> { __data: c"auxData".as_ptr(), __size: 7, _of: std::marker::PhantomData },
            is_optional: true,
            deserializer: Some(ExecutionContextDescriptionDeserializerDescriptorClosure::__invoke),
        },
        DeserializerDescriptorField {
            name: span::<i8, *const i8> { __data: c"id".as_ptr(), __size: 2, _of: std::marker::PhantomData },
            is_optional: false,
            deserializer: Some(ExecutionContextDescriptionDeserializerDescriptorClosure_2::__invoke),
        },
        DeserializerDescriptorField {
            name: span::<i8, *const i8> { __data: c"name".as_ptr(), __size: 4, _of: std::marker::PhantomData },
            is_optional: false,
            deserializer: Some(ExecutionContextDescriptionDeserializerDescriptorClosure_3::__invoke),
        },
        DeserializerDescriptorField {
            name: span::<i8, *const i8> { __data: c"origin".as_ptr(), __size: 6, _of: std::marker::PhantomData },
            is_optional: false,
            deserializer: Some(ExecutionContextDescriptionDeserializerDescriptorClosure_4::__invoke),
        },
        DeserializerDescriptorField {
            name: span::<i8, *const i8> { __data: c"uniqueId".as_ptr(), __size: 8, _of: std::marker::PhantomData },
            is_optional: false,
            deserializer: Some(ExecutionContextDescriptionDeserializerDescriptorClosure_5::__invoke),
        },
    ]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExecutionContextDescriptionDeserializerDescriptorClosure {
    pub _empty: u8,
}

impl ExecutionContextDescriptionDeserializerDescriptorClosure {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraitsDictionaryValue::deserialize(
            __state,
            &raw mut (*(__obj as *mut ExecutionContextDescription)).m_aux_data,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExecutionContextDescriptionDeserializerDescriptorClosure_2 {
    pub _empty: u8,
}

impl ExecutionContextDescriptionDeserializerDescriptorClosure_2 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraitsI32::deserialize(__state, &raw mut (*(__obj as *mut ExecutionContextDescription)).m_id)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExecutionContextDescriptionDeserializerDescriptorClosure_3 {
    pub _empty: u8,
}

impl ExecutionContextDescriptionDeserializerDescriptorClosure_3 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraitsString16::deserialize(__state, &raw mut (*(__obj as *mut ExecutionContextDescription)).m_name)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExecutionContextDescriptionDeserializerDescriptorClosure_4 {
    pub _empty: u8,
}

impl ExecutionContextDescriptionDeserializerDescriptorClosure_4 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraitsString16::deserialize(
            __state,
            &raw mut (*(__obj as *mut ExecutionContextDescription)).m_origin,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExecutionContextDescriptionDeserializerDescriptorClosure_5 {
    pub _empty: u8,
}

impl ExecutionContextDescriptionDeserializerDescriptorClosure_5 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraitsString16::deserialize(
            __state,
            &raw mut (*(__obj as *mut ExecutionContextDescription)).m_unique_id,
        )
    }
}

pub static EXECUTION_CONTEXT_DESCRIPTION_DESERIALIZER_DESCRIPTOR_S_DESC: rt::Late<DeserializerDescriptor> =
    rt::Late::zeroed();

pub static EXECUTION_CONTEXT_DESCRIPTION_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl ExecutionContextDescription {
    pub unsafe fn append_serialized(this: *const Self, bytes: *mut VectorWasmType) {
        rt::local!(serializer = ContainerSerializer::construct(bytes, encode_indefinite_length_map_start()));
        ContainerSerializer::add_field::<i32, ProtocolTypeTraitsI32>(
            serializer,
            make_span::<3>(rt::literal(b"id\0")),
            &raw const (*this).m_id,
        );
        ContainerSerializer::add_field_2::<String16, ProtocolTypeTraitsString16>(
            serializer,
            make_span::<7>(rt::literal(b"origin\0")),
            &raw const (*this).m_origin,
        );
        v8_crdtp_serialize_field!(rt::literal(b"name\0"), &raw const (*this).m_name, serializer);
        ContainerSerializer::add_field_2::<String16, ProtocolTypeTraitsString16>(
            serializer,
            make_span::<9>(rt::literal(b"uniqueId\0")),
            &raw const (*this).m_unique_id,
        );
        ContainerSerializer::add_field_unique_ptr_dictionary_value(
            serializer,
            make_span::<8>(rt::literal(b"auxData\0")),
            (*this).m_aux_data,
        );
        ContainerSerializer::encode_stop(serializer);
    }
}

impl AppendSerialized for ExecutionContextDescription {
    #[inline(always)]
    unsafe fn append_serialized(this: *const Self, bytes: *mut VectorWasmType) {
        ExecutionContextDescription::append_serialized(this, bytes)
    }
}

impl ExceptionDetails {
    pub unsafe fn deserializer_descriptor() -> *const DeserializerDescriptor {
        if EXCEPTION_DETAILS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.begin() {
            DeserializerDescriptor::construct(
                EXCEPTION_DETAILS_DESERIALIZER_DESCRIPTOR_S_DESC.start(),
                EXCEPTION_DETAILS_DESERIALIZER_DESCRIPTOR_FIELDS.p() as *const DeserializerDescriptorField,
                size_of::<[DeserializerDescriptorField; 10]>() / size_of::<DeserializerDescriptorField>(),
            );
            EXCEPTION_DETAILS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.end();
        }
        EXCEPTION_DETAILS_DESERIALIZER_DESCRIPTOR_S_DESC.p()
    }
}

pub static EXCEPTION_DETAILS_DESERIALIZER_DESCRIPTOR_FIELDS: rt::Const<[DeserializerDescriptorField; 10]> =
    rt::Const::new([
        DeserializerDescriptorField {
            name: span::<i8, *const i8> { __data: c"columnNumber".as_ptr(), __size: 12, _of: std::marker::PhantomData },
            is_optional: false,
            deserializer: Some(ExceptionDetailsDeserializerDescriptorClosure::__invoke),
        },
        DeserializerDescriptorField {
            name: span::<i8, *const i8> { __data: c"exception".as_ptr(), __size: 9, _of: std::marker::PhantomData },
            is_optional: true,
            deserializer: Some(ExceptionDetailsDeserializerDescriptorClosure_6::__invoke),
        },
        DeserializerDescriptorField {
            name: span::<i8, *const i8> { __data: c"exceptionId".as_ptr(), __size: 11, _of: std::marker::PhantomData },
            is_optional: false,
            deserializer: Some(ExceptionDetailsDeserializerDescriptorClosure_2::__invoke),
        },
        DeserializerDescriptorField {
            name: span::<i8, *const i8> {
                __data: c"exceptionMetaData".as_ptr(),
                __size: 17,
                _of: std::marker::PhantomData,
            },
            is_optional: true,
            deserializer: Some(ExceptionDetailsDeserializerDescriptorClosure_3::__invoke),
        },
        DeserializerDescriptorField {
            name: span::<i8, *const i8> {
                __data: c"executionContextId".as_ptr(),
                __size: 18,
                _of: std::marker::PhantomData,
            },
            is_optional: true,
            deserializer: Some(ExceptionDetailsDeserializerDescriptorClosure_7::__invoke),
        },
        DeserializerDescriptorField {
            name: span::<i8, *const i8> { __data: c"lineNumber".as_ptr(), __size: 10, _of: std::marker::PhantomData },
            is_optional: false,
            deserializer: Some(ExceptionDetailsDeserializerDescriptorClosure_4::__invoke),
        },
        DeserializerDescriptorField {
            name: span::<i8, *const i8> { __data: c"scriptId".as_ptr(), __size: 8, _of: std::marker::PhantomData },
            is_optional: true,
            deserializer: Some(ExceptionDetailsDeserializerDescriptorClosure_8::__invoke),
        },
        DeserializerDescriptorField {
            name: span::<i8, *const i8> { __data: c"stackTrace".as_ptr(), __size: 10, _of: std::marker::PhantomData },
            is_optional: true,
            deserializer: Some(ExceptionDetailsDeserializerDescriptorClosure_9::__invoke),
        },
        DeserializerDescriptorField {
            name: span::<i8, *const i8> { __data: c"text".as_ptr(), __size: 4, _of: std::marker::PhantomData },
            is_optional: false,
            deserializer: Some(ExceptionDetailsDeserializerDescriptorClosure_5::__invoke),
        },
        DeserializerDescriptorField {
            name: span::<i8, *const i8> { __data: c"url".as_ptr(), __size: 3, _of: std::marker::PhantomData },
            is_optional: true,
            deserializer: Some(ExceptionDetailsDeserializerDescriptorClosure_10::__invoke),
        },
    ]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExceptionDetailsDeserializerDescriptorClosure {
    pub _empty: u8,
}

impl ExceptionDetailsDeserializerDescriptorClosure {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraitsI32::deserialize(__state, &raw mut (*(__obj as *mut ExceptionDetails)).m_column_number)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExceptionDetailsDeserializerDescriptorClosure_6 {
    pub _empty: u8,
}

impl ExceptionDetailsDeserializerDescriptorClosure_6 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraitsUniquePtr::<UniquePtrRemoteObject_2>::deserialize(
            __state,
            &raw mut (*(__obj as *mut ExceptionDetails)).m_exception,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExceptionDetailsDeserializerDescriptorClosure_2 {
    pub _empty: u8,
}

impl ExceptionDetailsDeserializerDescriptorClosure_2 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraitsI32::deserialize(__state, &raw mut (*(__obj as *mut ExceptionDetails)).m_exception_id)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExceptionDetailsDeserializerDescriptorClosure_3 {
    pub _empty: u8,
}

impl ExceptionDetailsDeserializerDescriptorClosure_3 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraitsDictionaryValue::deserialize(
            __state,
            &raw mut (*(__obj as *mut ExceptionDetails)).m_exception_meta_data,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExceptionDetailsDeserializerDescriptorClosure_7 {
    pub _empty: u8,
}

impl ExceptionDetailsDeserializerDescriptorClosure_7 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraitsOptional::<optional<i32>>::deserialize(
            __state,
            &raw mut (*(__obj as *mut ExceptionDetails)).m_execution_context_id,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExceptionDetailsDeserializerDescriptorClosure_4 {
    pub _empty: u8,
}

impl ExceptionDetailsDeserializerDescriptorClosure_4 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraitsI32::deserialize(__state, &raw mut (*(__obj as *mut ExceptionDetails)).m_line_number)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExceptionDetailsDeserializerDescriptorClosure_8 {
    pub _empty: u8,
}

impl ExceptionDetailsDeserializerDescriptorClosure_8 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraits_2::deserialize(__state, &raw mut (*(__obj as *mut ExceptionDetails)).m_script_id)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExceptionDetailsDeserializerDescriptorClosure_9 {
    pub _empty: u8,
}

impl ExceptionDetailsDeserializerDescriptorClosure_9 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraitsUniquePtr::<UniquePtrStackTrace_2>::deserialize_2(
            __state,
            &raw mut (*(__obj as *mut ExceptionDetails)).m_stack_trace,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExceptionDetailsDeserializerDescriptorClosure_5 {
    pub _empty: u8,
}

impl ExceptionDetailsDeserializerDescriptorClosure_5 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraitsString16::deserialize(__state, &raw mut (*(__obj as *mut ExceptionDetails)).m_text)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExceptionDetailsDeserializerDescriptorClosure_10 {
    pub _empty: u8,
}

impl ExceptionDetailsDeserializerDescriptorClosure_10 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraits_2::deserialize(__state, &raw mut (*(__obj as *mut ExceptionDetails)).m_url)
    }
}

pub static EXCEPTION_DETAILS_DESERIALIZER_DESCRIPTOR_S_DESC: rt::Late<DeserializerDescriptor> = rt::Late::zeroed();

pub static EXCEPTION_DETAILS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl ExceptionDetails {
    pub unsafe fn append_serialized(this: *const Self, bytes: *mut VectorWasmType) {
        rt::local!(serializer = ContainerSerializer::construct(bytes, encode_indefinite_length_map_start()));
        ContainerSerializer::add_field::<i32, ProtocolTypeTraitsI32>(
            serializer,
            make_span::<12>(rt::literal(b"exceptionId\0")),
            &raw const (*this).m_exception_id,
        );
        v8_crdtp_serialize_field!(rt::literal(b"text\0"), &raw const (*this).m_text, serializer);
        ContainerSerializer::add_field::<i32, ProtocolTypeTraitsI32>(
            serializer,
            make_span::<11>(rt::literal(b"lineNumber\0")),
            &raw const (*this).m_line_number,
        );
        ContainerSerializer::add_field::<i32, ProtocolTypeTraitsI32>(
            serializer,
            make_span::<13>(rt::literal(b"columnNumber\0")),
            &raw const (*this).m_column_number,
        );
        ContainerSerializer::add_field_optional::<String16, ProtocolTypeTraitsString16>(
            serializer,
            make_span::<9>(rt::literal(b"scriptId\0")),
            &raw const (*this).m_script_id,
        );
        ContainerSerializer::add_field_optional::<String16, ProtocolTypeTraitsString16>(
            serializer,
            make_span::<4>(rt::literal(b"url\0")),
            &raw const (*this).m_url,
        );
        ContainerSerializer::add_field_unique_ptr::<StackTrace, protocol_core::ProtocolTypeTraits<StackTrace>>(
            serializer,
            make_span::<11>(rt::literal(b"stackTrace\0")),
            (*this).m_stack_trace,
        );
        ContainerSerializer::add_field_unique_ptr::<RemoteObject, protocol_core::ProtocolTypeTraits<RemoteObject>>(
            serializer,
            make_span::<10>(rt::literal(b"exception\0")),
            (*this).m_exception,
        );
        ContainerSerializer::add_field_optional_2::<i32, ProtocolTypeTraitsI32>(
            serializer,
            make_span::<19>(rt::literal(b"executionContextId\0")),
            &raw const (*this).m_execution_context_id,
        );
        ContainerSerializer::add_field_unique_ptr_dictionary_value(
            serializer,
            make_span::<18>(rt::literal(b"exceptionMetaData\0")),
            (*this).m_exception_meta_data,
        );
        ContainerSerializer::encode_stop(serializer);
    }
}

impl AppendSerialized for ExceptionDetails {
    #[inline(always)]
    unsafe fn append_serialized(this: *const Self, bytes: *mut VectorWasmType) {
        ExceptionDetails::append_serialized(this, bytes)
    }
}

impl CallFrame {
    pub unsafe fn deserializer_descriptor() -> *const DeserializerDescriptor {
        if CALL_FRAME_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.begin() {
            DeserializerDescriptor::construct(
                CALL_FRAME_DESERIALIZER_DESCRIPTOR_S_DESC.start(),
                CALL_FRAME_DESERIALIZER_DESCRIPTOR_FIELDS.p() as *const DeserializerDescriptorField,
                size_of::<[DeserializerDescriptorField; 5]>() / size_of::<DeserializerDescriptorField>(),
            );
            CALL_FRAME_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.end();
        }
        CALL_FRAME_DESERIALIZER_DESCRIPTOR_S_DESC.p()
    }
}

impl Debugger::DeserializerDescriptor for CallFrame {
    #[inline(always)]
    unsafe fn deserializer_descriptor() -> *const DeserializerDescriptor { CallFrame::deserializer_descriptor() }
}

pub static CALL_FRAME_DESERIALIZER_DESCRIPTOR_FIELDS: rt::Const<[DeserializerDescriptorField; 5]> = rt::Const::new([
    DeserializerDescriptorField {
        name: span::<i8, *const i8> { __data: c"columnNumber".as_ptr(), __size: 12, _of: std::marker::PhantomData },
        is_optional: false,
        deserializer: Some(CallFrameDeserializerDescriptorClosure::__invoke),
    },
    DeserializerDescriptorField {
        name: span::<i8, *const i8> { __data: c"functionName".as_ptr(), __size: 12, _of: std::marker::PhantomData },
        is_optional: false,
        deserializer: Some(CallFrameDeserializerDescriptorClosure_2::__invoke),
    },
    DeserializerDescriptorField {
        name: span::<i8, *const i8> { __data: c"lineNumber".as_ptr(), __size: 10, _of: std::marker::PhantomData },
        is_optional: false,
        deserializer: Some(CallFrameDeserializerDescriptorClosure_3::__invoke),
    },
    DeserializerDescriptorField {
        name: span::<i8, *const i8> { __data: c"scriptId".as_ptr(), __size: 8, _of: std::marker::PhantomData },
        is_optional: false,
        deserializer: Some(CallFrameDeserializerDescriptorClosure_4::__invoke),
    },
    DeserializerDescriptorField {
        name: span::<i8, *const i8> { __data: c"url".as_ptr(), __size: 3, _of: std::marker::PhantomData },
        is_optional: false,
        deserializer: Some(CallFrameDeserializerDescriptorClosure_5::__invoke),
    },
]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallFrameDeserializerDescriptorClosure {
    pub _empty: u8,
}

impl CallFrameDeserializerDescriptorClosure {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraitsI32::deserialize(__state, &raw mut (*(__obj as *mut CallFrame)).m_column_number)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallFrameDeserializerDescriptorClosure_2 {
    pub _empty: u8,
}

impl CallFrameDeserializerDescriptorClosure_2 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraitsString16::deserialize(__state, &raw mut (*(__obj as *mut CallFrame)).m_function_name)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallFrameDeserializerDescriptorClosure_3 {
    pub _empty: u8,
}

impl CallFrameDeserializerDescriptorClosure_3 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraitsI32::deserialize(__state, &raw mut (*(__obj as *mut CallFrame)).m_line_number)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallFrameDeserializerDescriptorClosure_4 {
    pub _empty: u8,
}

impl CallFrameDeserializerDescriptorClosure_4 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraitsString16::deserialize(__state, &raw mut (*(__obj as *mut CallFrame)).m_script_id)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallFrameDeserializerDescriptorClosure_5 {
    pub _empty: u8,
}

impl CallFrameDeserializerDescriptorClosure_5 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraitsString16::deserialize(__state, &raw mut (*(__obj as *mut CallFrame)).m_url)
    }
}

pub static CALL_FRAME_DESERIALIZER_DESCRIPTOR_S_DESC: rt::Late<DeserializerDescriptor> = rt::Late::zeroed();

pub static CALL_FRAME_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl CallFrame {
    pub unsafe fn append_serialized(this: *const Self, bytes: *mut VectorWasmType) {
        rt::local!(serializer = ContainerSerializer::construct(bytes, encode_indefinite_length_map_start()));
        ContainerSerializer::add_field_2::<String16, ProtocolTypeTraitsString16>(
            serializer,
            make_span::<13>(rt::literal(b"functionName\0")),
            &raw const (*this).m_function_name,
        );
        ContainerSerializer::add_field_2::<String16, ProtocolTypeTraitsString16>(
            serializer,
            make_span::<9>(rt::literal(b"scriptId\0")),
            &raw const (*this).m_script_id,
        );
        ContainerSerializer::add_field_2::<String16, ProtocolTypeTraitsString16>(
            serializer,
            make_span::<4>(rt::literal(b"url\0")),
            &raw const (*this).m_url,
        );
        ContainerSerializer::add_field::<i32, ProtocolTypeTraitsI32>(
            serializer,
            make_span::<11>(rt::literal(b"lineNumber\0")),
            &raw const (*this).m_line_number,
        );
        ContainerSerializer::add_field::<i32, ProtocolTypeTraitsI32>(
            serializer,
            make_span::<13>(rt::literal(b"columnNumber\0")),
            &raw const (*this).m_column_number,
        );
        ContainerSerializer::encode_stop(serializer);
    }
}

impl AppendSerialized for CallFrame {
    #[inline(always)]
    unsafe fn append_serialized(this: *const Self, bytes: *mut VectorWasmType) {
        CallFrame::append_serialized(this, bytes)
    }
}

impl StackTrace {
    pub unsafe fn deserializer_descriptor() -> *const DeserializerDescriptor {
        if STACK_TRACE_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.begin() {
            DeserializerDescriptor::construct(
                STACK_TRACE_DESERIALIZER_DESCRIPTOR_S_DESC.start(),
                STACK_TRACE_DESERIALIZER_DESCRIPTOR_FIELDS.p() as *const DeserializerDescriptorField,
                size_of::<[DeserializerDescriptorField; 4]>() / size_of::<DeserializerDescriptorField>(),
            );
            STACK_TRACE_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.end();
        }
        STACK_TRACE_DESERIALIZER_DESCRIPTOR_S_DESC.p()
    }
}

impl Debugger::DeserializerDescriptor for StackTrace {
    #[inline(always)]
    unsafe fn deserializer_descriptor() -> *const DeserializerDescriptor { StackTrace::deserializer_descriptor() }
}

pub static STACK_TRACE_DESERIALIZER_DESCRIPTOR_FIELDS: rt::Const<[DeserializerDescriptorField; 4]> = rt::Const::new([
    DeserializerDescriptorField {
        name: span::<i8, *const i8> { __data: c"callFrames".as_ptr(), __size: 10, _of: std::marker::PhantomData },
        is_optional: false,
        deserializer: Some(StackTraceDeserializerDescriptorClosure::__invoke),
    },
    DeserializerDescriptorField {
        name: span::<i8, *const i8> { __data: c"description".as_ptr(), __size: 11, _of: std::marker::PhantomData },
        is_optional: true,
        deserializer: Some(StackTraceDeserializerDescriptorClosure_2::__invoke),
    },
    DeserializerDescriptorField {
        name: span::<i8, *const i8> { __data: c"parent".as_ptr(), __size: 6, _of: std::marker::PhantomData },
        is_optional: true,
        deserializer: Some(StackTraceDeserializerDescriptorClosure_3::__invoke),
    },
    DeserializerDescriptorField {
        name: span::<i8, *const i8> { __data: c"parentId".as_ptr(), __size: 8, _of: std::marker::PhantomData },
        is_optional: true,
        deserializer: Some(StackTraceDeserializerDescriptorClosure_4::__invoke),
    },
]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StackTraceDeserializerDescriptorClosure {
    pub _empty: u8,
}

impl StackTraceDeserializerDescriptorClosure {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraitsVectorUniquePtr::<UniquePtrCallFrameUniquePtrVector_2>::deserialize(
            __state,
            &raw mut (*(__obj as *mut StackTrace)).m_call_frames,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StackTraceDeserializerDescriptorClosure_2 {
    pub _empty: u8,
}

impl StackTraceDeserializerDescriptorClosure_2 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraits_2::deserialize(__state, &raw mut (*(__obj as *mut StackTrace)).m_description)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StackTraceDeserializerDescriptorClosure_3 {
    pub _empty: u8,
}

impl StackTraceDeserializerDescriptorClosure_3 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraitsUniquePtr::<UniquePtrStackTrace_2>::deserialize_2(
            __state,
            &raw mut (*(__obj as *mut StackTrace)).m_parent,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StackTraceDeserializerDescriptorClosure_4 {
    pub _empty: u8,
}

impl StackTraceDeserializerDescriptorClosure_4 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraitsUniquePtr::<UniquePtrStackTraceId_2>::deserialize(
            __state,
            &raw mut (*(__obj as *mut StackTrace)).m_parent_id,
        )
    }
}

pub static STACK_TRACE_DESERIALIZER_DESCRIPTOR_S_DESC: rt::Late<DeserializerDescriptor> = rt::Late::zeroed();

pub static STACK_TRACE_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl StackTrace {
    pub unsafe fn append_serialized(this: *const Self, bytes: *mut VectorWasmType) {
        rt::local!(serializer = ContainerSerializer::construct(bytes, encode_indefinite_length_map_start()));
        ContainerSerializer::add_field_optional::<String16, ProtocolTypeTraitsString16>(
            serializer,
            make_span::<12>(rt::literal(b"description\0")),
            &raw const (*this).m_description,
        );
        ContainerSerializer::add_field_unique_ptr::<VectorCallFrame_2, ProtocolTypeTraitsVector<VectorCallFrame_2>>(
            serializer,
            make_span::<11>(rt::literal(b"callFrames\0")),
            (*this).m_call_frames,
        );
        ContainerSerializer::add_field_unique_ptr::<Self, protocol_core::ProtocolTypeTraits<Self>>(
            serializer,
            make_span::<7>(rt::literal(b"parent\0")),
            (*this).m_parent,
        );
        ContainerSerializer::add_field_unique_ptr::<StackTraceId, protocol_core::ProtocolTypeTraits<StackTraceId>>(
            serializer,
            make_span::<9>(rt::literal(b"parentId\0")),
            (*this).m_parent_id,
        );
        ContainerSerializer::encode_stop(serializer);
    }
}

impl AppendSerialized for StackTrace {
    #[inline(always)]
    unsafe fn append_serialized(this: *const Self, bytes: *mut VectorWasmType) {
        StackTrace::append_serialized(this, bytes)
    }
}

impl Runtime::StackTrace {
    pub unsafe fn from_binary(data: *const u8, length: usize) -> UniquePtrStackTrace {
        UniquePtrStackTrace::from_unique_ptr_stack_trace(
            &mut rt::scoped(DeserializableProtocolObject::<StackTrace>::from_binary_stack_trace(data, length)).0,
        )
    }
}

impl StackTraceId {
    pub unsafe fn deserializer_descriptor() -> *const DeserializerDescriptor {
        if STACK_TRACE_ID_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.begin() {
            DeserializerDescriptor::construct(
                STACK_TRACE_ID_DESERIALIZER_DESCRIPTOR_S_DESC.start(),
                STACK_TRACE_ID_DESERIALIZER_DESCRIPTOR_FIELDS.p() as *const DeserializerDescriptorField,
                size_of::<[DeserializerDescriptorField; 2]>() / size_of::<DeserializerDescriptorField>(),
            );
            STACK_TRACE_ID_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.end();
        }
        STACK_TRACE_ID_DESERIALIZER_DESCRIPTOR_S_DESC.p()
    }
}

impl Debugger::DeserializerDescriptor for StackTraceId {
    #[inline(always)]
    unsafe fn deserializer_descriptor() -> *const DeserializerDescriptor { StackTraceId::deserializer_descriptor() }
}

pub static STACK_TRACE_ID_DESERIALIZER_DESCRIPTOR_FIELDS: rt::Const<[DeserializerDescriptorField; 2]> =
    rt::Const::new([
        DeserializerDescriptorField {
            name: span::<i8, *const i8> { __data: c"debuggerId".as_ptr(), __size: 10, _of: std::marker::PhantomData },
            is_optional: true,
            deserializer: Some(StackTraceIdDeserializerDescriptorClosure_2::__invoke),
        },
        DeserializerDescriptorField {
            name: span::<i8, *const i8> { __data: c"id".as_ptr(), __size: 2, _of: std::marker::PhantomData },
            is_optional: false,
            deserializer: Some(StackTraceIdDeserializerDescriptorClosure::__invoke),
        },
    ]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StackTraceIdDeserializerDescriptorClosure_2 {
    pub _empty: u8,
}

impl StackTraceIdDeserializerDescriptorClosure_2 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraits_2::deserialize(__state, &raw mut (*(__obj as *mut StackTraceId)).m_debugger_id)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StackTraceIdDeserializerDescriptorClosure {
    pub _empty: u8,
}

impl StackTraceIdDeserializerDescriptorClosure {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraitsString16::deserialize(__state, &raw mut (*(__obj as *mut StackTraceId)).m_id)
    }
}

pub static STACK_TRACE_ID_DESERIALIZER_DESCRIPTOR_S_DESC: rt::Late<DeserializerDescriptor> = rt::Late::zeroed();

pub static STACK_TRACE_ID_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl StackTraceId {
    pub unsafe fn append_serialized(this: *const Self, bytes: *mut VectorWasmType) {
        rt::local!(serializer = ContainerSerializer::construct(bytes, encode_indefinite_length_map_start()));
        ContainerSerializer::add_field_2::<String16, ProtocolTypeTraitsString16>(
            serializer,
            make_span::<3>(rt::literal(b"id\0")),
            &raw const (*this).m_id,
        );
        ContainerSerializer::add_field_optional::<String16, ProtocolTypeTraitsString16>(
            serializer,
            make_span::<11>(rt::literal(b"debuggerId\0")),
            &raw const (*this).m_debugger_id,
        );
        ContainerSerializer::encode_stop(serializer);
    }
}

impl AppendSerialized for StackTraceId {
    #[inline(always)]
    unsafe fn append_serialized(this: *const Self, bytes: *mut VectorWasmType) {
        StackTraceId::append_serialized(this, bytes)
    }
}

impl Runtime::StackTraceId {
    pub unsafe fn from_binary(data: *const u8, length: usize) -> UniquePtrStackTraceId {
        UniquePtrStackTraceId::from_unique_ptr_stack_trace_id(
            &mut rt::scoped(DeserializableProtocolObject::<StackTraceId>::from_binary(data, length)).0,
        )
    }
}

// ------------- Enum values from params.

pub static LOG: rt::Global<*const i8> = rt::Global::new(c"log".as_ptr());

pub static DEBUG: rt::Global<*const i8> = rt::Global::new(c"debug".as_ptr());

pub static INFO: rt::Global<*const i8> = rt::Global::new(c"info".as_ptr());

pub static ERROR: rt::Global<*const i8> = rt::Global::new(c"error".as_ptr());

pub static WARNING: rt::Global<*const i8> = rt::Global::new(c"warning".as_ptr());

pub static DIR: rt::Global<*const i8> = rt::Global::new(c"dir".as_ptr());

pub static DIRXML: rt::Global<*const i8> = rt::Global::new(c"dirxml".as_ptr());

pub static TABLE: rt::Global<*const i8> = rt::Global::new(c"table".as_ptr());

pub static TRACE: rt::Global<*const i8> = rt::Global::new(c"trace".as_ptr());

pub static CLEAR: rt::Global<*const i8> = rt::Global::new(c"clear".as_ptr());

pub static START_GROUP: rt::Global<*const i8> = rt::Global::new(c"startGroup".as_ptr());

pub static START_GROUP_COLLAPSED: rt::Global<*const i8> = rt::Global::new(c"startGroupCollapsed".as_ptr());

pub static END_GROUP: rt::Global<*const i8> = rt::Global::new(c"endGroup".as_ptr());

pub static ASSERT: rt::Global<*const i8> = rt::Global::new(c"assert".as_ptr());

pub static PROFILE: rt::Global<*const i8> = rt::Global::new(c"profile".as_ptr());

pub static PROFILE_END: rt::Global<*const i8> = rt::Global::new(c"profileEnd".as_ptr());

pub static COUNT: rt::Global<*const i8> = rt::Global::new(c"count".as_ptr());

pub static TIME_END: rt::Global<*const i8> = rt::Global::new(c"timeEnd".as_ptr());

impl Frontend {
    // ------------- Frontend notifications.

    pub unsafe fn binding_called(
        this: *mut Self,
        name: *const String16,
        payload: *const String16,
        execution_context_id: i32,
    ) {
        if (*this).frontend_channel.is_null() {
            return;
        }
        rt::object!(serializer = ObjectSerializer::construct());
        ObjectSerializer::add_field::<*const String16, String16, ProtocolTypeTraitsString16>(
            serializer,
            make_span::<5>(rt::literal(b"name\0")),
            name,
        );
        ObjectSerializer::add_field::<*const String16, String16, ProtocolTypeTraitsString16>(
            serializer,
            make_span::<8>(rt::literal(b"payload\0")),
            payload,
        );
        ObjectSerializer::add_field_2::<i32, ProtocolTypeTraitsI32>(
            serializer,
            make_span::<19>(rt::literal(b"executionContextId\0")),
            &raw const execution_context_id,
        );
        ((**((*this).frontend_channel as *const *const FrontendChannelVtable)).send_protocol_notification)(
            (*this).frontend_channel,
            rt::same_bytes(create_notification(
                c"Runtime.bindingCalled".as_ptr(),
                ObjectSerializer::finish(serializer),
            )),
        );
    }

    pub unsafe fn console_api_called(
        this: *mut Self,
        type_: *const String16,
        mut args: UniquePtrRemoteObjectUniquePtrVector,
        execution_context_id: i32,
        timestamp: f64,
        mut stack_trace: UniquePtrStackTrace_2,
        context: *mut optional_2<String16, OptionalMoveBaseString16>,
    ) {
        let _args = rt::guard(&raw mut args);
        let _stack_trace = rt::guard(&raw mut stack_trace);
        if (*this).frontend_channel.is_null() {
            return;
        }
        rt::object!(serializer = ObjectSerializer::construct());
        ObjectSerializer::add_field::<*const String16, String16, ProtocolTypeTraitsString16>(
            serializer,
            make_span::<5>(rt::literal(b"type\0")),
            type_,
        );
        ObjectSerializer::add_field::<
            UniquePtrRemoteObjectUniquePtrVector,
            VectorRemoteObject,
            ProtocolTypeTraitsVector<VectorRemoteObject>,
        >(serializer, make_span::<5>(rt::literal(b"args\0")), args);
        ObjectSerializer::add_field_2::<i32, ProtocolTypeTraitsI32>(
            serializer,
            make_span::<19>(rt::literal(b"executionContextId\0")),
            &raw const execution_context_id,
        );
        ObjectSerializer::add_field_2::<f64, ProtocolTypeTraitsF64>(
            serializer,
            make_span::<10>(rt::literal(b"timestamp\0")),
            &raw const timestamp,
        );
        ObjectSerializer::add_field::<UniquePtrStackTrace_2, StackTrace, protocol_core::ProtocolTypeTraits<StackTrace>>(
            serializer,
            make_span::<11>(rt::literal(b"stackTrace\0")),
            stack_trace,
        );
        ObjectSerializer::add_field_optional_2::<String16, ProtocolTypeTraitsString16>(
            serializer,
            make_span::<8>(rt::literal(b"context\0")),
            context,
        );
        ((**((*this).frontend_channel as *const *const FrontendChannelVtable)).send_protocol_notification)(
            (*this).frontend_channel,
            rt::same_bytes(create_notification(
                c"Runtime.consoleAPICalled".as_ptr(),
                ObjectSerializer::finish(serializer),
            )),
        );
    }

    pub unsafe fn exception_revoked(this: *mut Self, reason: *const String16, exception_id: i32) {
        if (*this).frontend_channel.is_null() {
            return;
        }
        rt::object!(serializer = ObjectSerializer::construct());
        ObjectSerializer::add_field::<*const String16, String16, ProtocolTypeTraitsString16>(
            serializer,
            make_span::<7>(rt::literal(b"reason\0")),
            reason,
        );
        ObjectSerializer::add_field_2::<i32, ProtocolTypeTraitsI32>(
            serializer,
            make_span::<12>(rt::literal(b"exceptionId\0")),
            &raw const exception_id,
        );
        ((**((*this).frontend_channel as *const *const FrontendChannelVtable)).send_protocol_notification)(
            (*this).frontend_channel,
            rt::same_bytes(create_notification(
                c"Runtime.exceptionRevoked".as_ptr(),
                ObjectSerializer::finish(serializer),
            )),
        );
    }

    pub unsafe fn exception_thrown(this: *mut Self, timestamp: f64, mut exception_details: UniquePtrExceptionDetails) {
        let _exception_details = rt::guard(&raw mut exception_details);
        if (*this).frontend_channel.is_null() {
            return;
        }
        rt::object!(serializer = ObjectSerializer::construct());
        ObjectSerializer::add_field_2::<f64, ProtocolTypeTraitsF64>(
            serializer,
            make_span::<10>(rt::literal(b"timestamp\0")),
            &raw const timestamp,
        );
        ObjectSerializer::add_field::<
            UniquePtrExceptionDetails,
            ExceptionDetails,
            protocol_core::ProtocolTypeTraits<ExceptionDetails>,
        >(serializer, make_span::<17>(rt::literal(b"exceptionDetails\0")), exception_details);
        ((**((*this).frontend_channel as *const *const FrontendChannelVtable)).send_protocol_notification)(
            (*this).frontend_channel,
            rt::same_bytes(create_notification(
                c"Runtime.exceptionThrown".as_ptr(),
                ObjectSerializer::finish(serializer),
            )),
        );
    }

    pub unsafe fn execution_context_created(this: *mut Self, mut context: UniquePtrExecutionContextDescription) {
        let _context = rt::guard(&raw mut context);
        if (*this).frontend_channel.is_null() {
            return;
        }
        rt::object!(serializer = ObjectSerializer::construct());
        ObjectSerializer::add_field::<
            UniquePtrExecutionContextDescription,
            ExecutionContextDescription,
            protocol_core::ProtocolTypeTraits<ExecutionContextDescription>,
        >(serializer, make_span::<8>(rt::literal(b"context\0")), context);
        ((**((*this).frontend_channel as *const *const FrontendChannelVtable)).send_protocol_notification)(
            (*this).frontend_channel,
            rt::same_bytes(create_notification(
                c"Runtime.executionContextCreated".as_ptr(),
                ObjectSerializer::finish(serializer),
            )),
        );
    }

    pub unsafe fn execution_context_destroyed(
        this: *mut Self,
        execution_context_id: i32,
        execution_context_unique_id: *const String16,
    ) {
        if (*this).frontend_channel.is_null() {
            return;
        }
        rt::object!(serializer = ObjectSerializer::construct());
        ObjectSerializer::add_field_2::<i32, ProtocolTypeTraitsI32>(
            serializer,
            make_span::<19>(rt::literal(b"executionContextId\0")),
            &raw const execution_context_id,
        );
        ObjectSerializer::add_field::<*const String16, String16, ProtocolTypeTraitsString16>(
            serializer,
            make_span::<25>(rt::literal(b"executionContextUniqueId\0")),
            execution_context_unique_id,
        );
        ((**((*this).frontend_channel as *const *const FrontendChannelVtable)).send_protocol_notification)(
            (*this).frontend_channel,
            rt::same_bytes(create_notification(
                c"Runtime.executionContextDestroyed".as_ptr(),
                ObjectSerializer::finish(serializer),
            )),
        );
    }

    pub unsafe fn execution_contexts_cleared(this: *mut Self) {
        if (*this).frontend_channel.is_null() {
            return;
        }
        ((**((*this).frontend_channel as *const *const FrontendChannelVtable)).send_protocol_notification)(
            (*this).frontend_channel,
            rt::same_bytes(create_notification(
                c"Runtime.executionContextsCleared".as_ptr(),
                UniquePtrSerializable::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>()),
            )),
        );
    }

    pub unsafe fn inspect_requested(
        this: *mut Self,
        mut object: UniquePtrRemoteObject_2,
        mut hints: UniquePtrDictionaryValue,
        execution_context_id: optional<i32>,
    ) {
        let _object = rt::guard(&raw mut object);
        let _hints = rt::guard(&raw mut hints);
        if (*this).frontend_channel.is_null() {
            return;
        }
        rt::object!(serializer = ObjectSerializer::construct());
        ObjectSerializer::add_field::<
            UniquePtrRemoteObject_2,
            RemoteObject,
            protocol_core::ProtocolTypeTraits<RemoteObject>,
        >(serializer, make_span::<7>(rt::literal(b"object\0")), object);
        ObjectSerializer::add_field_dictionary_value(serializer, make_span::<6>(rt::literal(b"hints\0")), hints);
        ObjectSerializer::add_field_optional::<i32, ProtocolTypeTraitsI32>(
            serializer,
            make_span::<19>(rt::literal(b"executionContextId\0")),
            &raw const execution_context_id,
        );
        ((**((*this).frontend_channel as *const *const FrontendChannelVtable)).send_protocol_notification)(
            (*this).frontend_channel,
            rt::same_bytes(create_notification(
                c"Runtime.inspectRequested".as_ptr(),
                ObjectSerializer::finish(serializer),
            )),
        );
    }

    pub unsafe fn flush(this: *mut Self) {
        ((**((*this).frontend_channel as *const *const FrontendChannelVtable)).flush_protocol_notifications)(
            (*this).frontend_channel,
        );
    }

    pub unsafe fn send_raw_notification(this: *mut Self, mut notification: UniquePtrSerializable) {
        let _notification = rt::guard(&raw mut notification);
        ((**((*this).frontend_channel as *const *const FrontendChannelVtable)).send_protocol_notification)(
            (*this).frontend_channel,
            rt::same_bytes(UniquePtrSerializable::new_move(&raw mut notification)),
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
        (*this).base.vptr = &raw const DOMAIN_DISPATCHER_IMPL_VTABLE.0.0.slots as *const rt::Table;
        (*this).m_backend = backend;
    }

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

impl Console::Construct<Backend> for DomainDispatcherImpl {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, frontend_channel: *mut FrontendChannel, backend: *mut Backend) {
        DomainDispatcherImpl::construct(this, frontend_channel, backend)
    }
}

/// This helper method with a static map of command methods (instance methods
/// of DomainDispatcherImpl declared just above) by their name is used immediately below,
/// in the DomainDispatcherImpl::dispatch method.
pub unsafe fn command_by_name(command_name: span<u8, *const u8>) -> rt::MemberFn {
    if COMMAND_BY_NAME_COMMANDS_GUARD.begin() {
        *COMMAND_BY_NAME_COMMANDS.p() = CommandByNameClosure::call(&CommandByNameClosure { _empty: 0 });
        COMMAND_BY_NAME_COMMANDS_GUARD.end();
    }
    find_by_first_with_default_value::<rt::MemberFn>(
        *COMMAND_BY_NAME_COMMANDS.p(),
        command_name,
        rt::zeroed!(rt::MemberFn),
    )
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommandByNameClosure {
    pub _empty: u8,
}

pub static COMMAND_BY_NAME_COMMANDS: rt::Global<*mut VectorU8SpanPairAllocatorMember> = rt::Global::zeroed();

pub static COMMAND_BY_NAME_COMMANDS_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl CommandByNameClosure {
    #[inline]
    pub unsafe fn call(this: *const Self) -> *mut VectorU8SpanPairAllocatorMember {
        let commands =
            rt::operator_new(size_of::<VectorU8SpanPairAllocatorMember>()) as *mut VectorU8SpanPairAllocatorMember;
        VectorU8SpanPairAllocatorMember::construct_from_initializer_list_initializer_list_4(
            commands,
            initializer_list::<PairU8SpanMember> {
                __begin: &[
                    PairU8SpanMember::with_u1_2(
                        span_from(c"addBinding".as_ptr()),
                        &mut rt::MemberFn::new(
                            DomainDispatcherImpl::add_binding
                                as unsafe fn(*mut DomainDispatcherImpl, *mut Dispatchable),
                        ),
                    ),
                    PairU8SpanMember::with_u1_2(
                        span_from(c"awaitPromise".as_ptr()),
                        &mut rt::MemberFn::new(
                            DomainDispatcherImpl::await_promise
                                as unsafe fn(*mut DomainDispatcherImpl, *mut Dispatchable),
                        ),
                    ),
                    PairU8SpanMember::with_u1_2(
                        span_from(c"callFunctionOn".as_ptr()),
                        &mut rt::MemberFn::new(
                            DomainDispatcherImpl::call_function_on
                                as unsafe fn(*mut DomainDispatcherImpl, *mut Dispatchable),
                        ),
                    ),
                    PairU8SpanMember::with_u1_2(
                        span_from(c"compileScript".as_ptr()),
                        &mut rt::MemberFn::new(
                            DomainDispatcherImpl::compile_script
                                as unsafe fn(*mut DomainDispatcherImpl, *mut Dispatchable),
                        ),
                    ),
                    PairU8SpanMember::with_u1_2(
                        span_from(c"disable".as_ptr()),
                        &mut rt::MemberFn::new(
                            DomainDispatcherImpl::disable as unsafe fn(*mut DomainDispatcherImpl, *mut Dispatchable),
                        ),
                    ),
                    PairU8SpanMember::with_u1_2(
                        span_from(c"discardConsoleEntries".as_ptr()),
                        &mut rt::MemberFn::new(
                            DomainDispatcherImpl::discard_console_entries
                                as unsafe fn(*mut DomainDispatcherImpl, *mut Dispatchable),
                        ),
                    ),
                    PairU8SpanMember::with_u1_2(
                        span_from(c"enable".as_ptr()),
                        &mut rt::MemberFn::new(
                            DomainDispatcherImpl::enable as unsafe fn(*mut DomainDispatcherImpl, *mut Dispatchable),
                        ),
                    ),
                    PairU8SpanMember::with_u1_2(
                        span_from(c"evaluate".as_ptr()),
                        &mut rt::MemberFn::new(
                            DomainDispatcherImpl::evaluate as unsafe fn(*mut DomainDispatcherImpl, *mut Dispatchable),
                        ),
                    ),
                    PairU8SpanMember::with_u1_2(
                        span_from(c"getExceptionDetails".as_ptr()),
                        &mut rt::MemberFn::new(
                            DomainDispatcherImpl::get_exception_details
                                as unsafe fn(*mut DomainDispatcherImpl, *mut Dispatchable),
                        ),
                    ),
                    PairU8SpanMember::with_u1_2(
                        span_from(c"getHeapUsage".as_ptr()),
                        &mut rt::MemberFn::new(
                            DomainDispatcherImpl::get_heap_usage
                                as unsafe fn(*mut DomainDispatcherImpl, *mut Dispatchable),
                        ),
                    ),
                    PairU8SpanMember::with_u1_2(
                        span_from(c"getIsolateId".as_ptr()),
                        &mut rt::MemberFn::new(
                            DomainDispatcherImpl::get_isolate_id
                                as unsafe fn(*mut DomainDispatcherImpl, *mut Dispatchable),
                        ),
                    ),
                    PairU8SpanMember::with_u1_2(
                        span_from(c"getProperties".as_ptr()),
                        &mut rt::MemberFn::new(
                            DomainDispatcherImpl::get_properties
                                as unsafe fn(*mut DomainDispatcherImpl, *mut Dispatchable),
                        ),
                    ),
                    PairU8SpanMember::with_u1_2(
                        span_from(c"globalLexicalScopeNames".as_ptr()),
                        &mut rt::MemberFn::new(
                            DomainDispatcherImpl::global_lexical_scope_names
                                as unsafe fn(*mut DomainDispatcherImpl, *mut Dispatchable),
                        ),
                    ),
                    PairU8SpanMember::with_u1_2(
                        span_from(c"queryObjects".as_ptr()),
                        &mut rt::MemberFn::new(
                            DomainDispatcherImpl::query_objects
                                as unsafe fn(*mut DomainDispatcherImpl, *mut Dispatchable),
                        ),
                    ),
                    PairU8SpanMember::with_u1_2(
                        span_from(c"releaseObject".as_ptr()),
                        &mut rt::MemberFn::new(
                            DomainDispatcherImpl::release_object
                                as unsafe fn(*mut DomainDispatcherImpl, *mut Dispatchable),
                        ),
                    ),
                    PairU8SpanMember::with_u1_2(
                        span_from(c"releaseObjectGroup".as_ptr()),
                        &mut rt::MemberFn::new(
                            DomainDispatcherImpl::release_object_group
                                as unsafe fn(*mut DomainDispatcherImpl, *mut Dispatchable),
                        ),
                    ),
                    PairU8SpanMember::with_u1_2(
                        span_from(c"removeBinding".as_ptr()),
                        &mut rt::MemberFn::new(
                            DomainDispatcherImpl::remove_binding
                                as unsafe fn(*mut DomainDispatcherImpl, *mut Dispatchable),
                        ),
                    ),
                    PairU8SpanMember::with_u1_2(
                        span_from(c"runIfWaitingForDebugger".as_ptr()),
                        &mut rt::MemberFn::new(
                            DomainDispatcherImpl::run_if_waiting_for_debugger
                                as unsafe fn(*mut DomainDispatcherImpl, *mut Dispatchable),
                        ),
                    ),
                    PairU8SpanMember::with_u1_2(
                        span_from(c"runScript".as_ptr()),
                        &mut rt::MemberFn::new(
                            DomainDispatcherImpl::run_script as unsafe fn(*mut DomainDispatcherImpl, *mut Dispatchable),
                        ),
                    ),
                    PairU8SpanMember::with_u1_2(
                        span_from(c"setCustomObjectFormatterEnabled".as_ptr()),
                        &mut rt::MemberFn::new(
                            DomainDispatcherImpl::set_custom_object_formatter_enabled
                                as unsafe fn(*mut DomainDispatcherImpl, *mut Dispatchable),
                        ),
                    ),
                    PairU8SpanMember::with_u1_2(
                        span_from(c"setMaxCallStackSizeToCapture".as_ptr()),
                        &mut rt::MemberFn::new(
                            DomainDispatcherImpl::set_max_call_stack_size_to_capture
                                as unsafe fn(*mut DomainDispatcherImpl, *mut Dispatchable),
                        ),
                    ),
                    PairU8SpanMember::with_u1_2(
                        span_from(c"terminateExecution".as_ptr()),
                        &mut rt::MemberFn::new(
                            DomainDispatcherImpl::terminate_execution
                                as unsafe fn(*mut DomainDispatcherImpl, *mut Dispatchable),
                        ),
                    ),
                ] as *const [PairU8SpanMember; 22] as *const PairU8SpanMember,
                __size: 22,
            },
        );
        commands
    }
}

impl DomainDispatcherImpl {
    pub unsafe fn dispatch(
        this: *mut Self,
        command_name: span<u8, *const u8>,
        dispatchable: *mut Dispatchable,
    ) -> bool {
        let handler = command_by_name(command_name);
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
    pub base_await_promise_callback: AwaitPromiseCallback,
    pub base_callback: DomainDispatcherCallback,
}

impl AwaitPromiseCallbackImpl {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        DomainDispatcherCallback::destroy(&raw mut (*this).base_callback);
        AwaitPromiseCallback::destroy(this as *mut AwaitPromiseCallback);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, mut backend_impl: UniquePtrWeakPtr, dispatchable: *mut Dispatchable) {
        let _backend_impl = rt::guard(&raw mut backend_impl);
        *(this as *mut AwaitPromiseCallback) = AwaitPromiseCallback::new();
        DomainDispatcherCallback::construct(
            &raw mut (*this).base_callback,
            UniquePtrWeakPtr::new_move(&raw mut backend_impl),
            dispatchable,
        );
        (*this).base_await_promise_callback.vptr =
            &raw const AWAIT_PROMISE_CALLBACK_IMPL_VTABLE.0.0.slots as *const rt::Table;
        (*this).base_callback.vptr = &raw const AWAIT_PROMISE_CALLBACK_IMPL_VTABLE.0.1.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn send_success(
        this: *mut Self,
        mut result: UniquePtrRemoteObject_2,
        mut exception_details: UniquePtrExceptionDetails,
    ) {
        let _result = rt::guard(&raw mut result);
        let _exception_details = rt::guard(&raw mut exception_details);
        rt::object!(serializer = ObjectSerializer::construct());
        ObjectSerializer::add_field::<
            UniquePtrRemoteObject_2,
            RemoteObject,
            protocol_core::ProtocolTypeTraits<RemoteObject>,
        >(serializer, make_span::<7>(rt::literal(b"result\0")), result);
        ObjectSerializer::add_field::<
            UniquePtrExceptionDetails,
            ExceptionDetails,
            protocol_core::ProtocolTypeTraits<ExceptionDetails>,
        >(serializer, make_span::<17>(rt::literal(b"exceptionDetails\0")), exception_details);
        {
            rt::temp!(t, DispatchResponse);
            DomainDispatcherCallback::send_if_active(
                &raw mut (*this).base_callback,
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
        DomainDispatcherCallback::fall_through_if_active(&raw mut (*this).base_callback);
    }

    #[inline]
    pub unsafe fn send_failure(this: *mut Self, response: *const DispatchResponse) {
        DomainDispatcherCallback::send_if_active(
            &raw mut (*this).base_callback,
            UniquePtrSerializable::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>()),
            response,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AwaitPromiseCallbackImplVtable {
    pub send_success: unsafe fn(*mut AwaitPromiseCallbackImpl, usize, usize),
    pub send_failure: unsafe fn(*mut AwaitPromiseCallbackImpl, *const DispatchResponse),
    pub fall_through: unsafe fn(*mut AwaitPromiseCallbackImpl),
    pub destroy: unsafe fn(*mut AwaitPromiseCallbackImpl),
    pub delete: unsafe fn(*mut AwaitPromiseCallbackImpl),
}

pub static AWAIT_PROMISE_CALLBACK_IMPL_VTABLE: rt::Const<(
    rt::VTable<AwaitPromiseCallbackImplVtable>,
    rt::VTable<DomainDispatcherCallbackVtable>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: AwaitPromiseCallbackImplVtable {
            send_success: |p0, p1, p2| unsafe {
                AwaitPromiseCallbackImpl::send_success(p0, rt::same_bytes(p1), rt::same_bytes(p2))
            },
            send_failure: AwaitPromiseCallbackImpl::send_failure,
            fall_through: AwaitPromiseCallbackImpl::fall_through,
            destroy: AwaitPromiseCallbackImpl::destroy,
            delete: |p0| unsafe {
                AwaitPromiseCallbackImpl::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(AwaitPromiseCallbackImpl, base_callback) as isize),
        type_info: std::ptr::null(),
        slots: DomainDispatcherCallbackVtable {
            destroy: |p0| unsafe {
                AwaitPromiseCallbackImpl::destroy(
                    (p0 as *mut u8).sub(offset_of!(AwaitPromiseCallbackImpl, base_callback))
                        as *mut AwaitPromiseCallbackImpl,
                )
            },
            delete: |p0| unsafe {
                AwaitPromiseCallbackImpl::destroy(
                    (p0 as *mut u8).sub(offset_of!(AwaitPromiseCallbackImpl, base_callback))
                        as *mut AwaitPromiseCallbackImpl,
                );
                rt::operator_delete(
                    (p0 as *mut u8).sub(offset_of!(AwaitPromiseCallbackImpl, base_callback)) as *mut rt::c_void
                );
            },
        },
    },
));

impl HeapProfiler::Construct for AwaitPromiseCallbackImpl {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, backend_impl: UniquePtrWeakPtr, dispatchable: *mut Dispatchable) {
        AwaitPromiseCallbackImpl::construct(this, backend_impl, dispatchable)
    }
}

pub trait SendSuccess: Sized {
    unsafe fn send_success(
        this: *mut Self,
        result: UniquePtrRemoteObject_2,
        exception_details: UniquePtrExceptionDetails,
    );
}

impl SendSuccess for AwaitPromiseCallbackImpl {
    #[inline(always)]
    unsafe fn send_success(
        this: *mut Self,
        result: UniquePtrRemoteObject_2,
        exception_details: UniquePtrExceptionDetails,
    ) {
        AwaitPromiseCallbackImpl::send_success(this, result, exception_details)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AwaitPromiseParams {
    pub promise_object_id: String16,
    pub return_by_value: optional<bool>,
    pub generate_preview: optional<bool>,
}

impl AwaitPromiseParams {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        String16::construct(&raw mut (*this).promise_object_id);
        (*this).return_by_value = optional::<bool>::new_bool();
        (*this).generate_preview = optional::<bool>::new_bool();
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { String16::destroy(&raw mut (*this).promise_object_id); }
}

impl rt::Destroy for AwaitPromiseParams {
    #[inline(always)]
    unsafe fn destroy(this: *mut AwaitPromiseParams) { AwaitPromiseParams::destroy(this) }
}

impl AwaitPromiseParams {
    pub unsafe fn deserializer_descriptor() -> *const DeserializerDescriptor {
        if AWAIT_PROMISE_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.begin() {
            DeserializerDescriptor::construct(
                AWAIT_PROMISE_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC.start(),
                AWAIT_PROMISE_PARAMS_DESERIALIZER_DESCRIPTOR_FIELDS.p() as *const DeserializerDescriptorField,
                size_of::<[DeserializerDescriptorField; 3]>() / size_of::<DeserializerDescriptorField>(),
            );
            AWAIT_PROMISE_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.end();
        }
        AWAIT_PROMISE_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC.p()
    }
}

impl Debugger::DeserializerDescriptor for AwaitPromiseParams {
    #[inline(always)]
    unsafe fn deserializer_descriptor() -> *const DeserializerDescriptor {
        AwaitPromiseParams::deserializer_descriptor()
    }
}

pub static AWAIT_PROMISE_PARAMS_DESERIALIZER_DESCRIPTOR_FIELDS: rt::Const<[DeserializerDescriptorField; 3]> =
    rt::Const::new([
        DeserializerDescriptorField {
            name: span::<i8, *const i8> {
                __data: c"generatePreview".as_ptr(),
                __size: 15,
                _of: std::marker::PhantomData,
            },
            is_optional: true,
            deserializer: Some(AwaitPromiseParamsDeserializerDescriptorClosure_2::__invoke),
        },
        DeserializerDescriptorField {
            name: span::<i8, *const i8> {
                __data: c"promiseObjectId".as_ptr(),
                __size: 15,
                _of: std::marker::PhantomData,
            },
            is_optional: false,
            deserializer: Some(AwaitPromiseParamsDeserializerDescriptorClosure::__invoke),
        },
        DeserializerDescriptorField {
            name: span::<i8, *const i8> {
                __data: c"returnByValue".as_ptr(),
                __size: 13,
                _of: std::marker::PhantomData,
            },
            is_optional: true,
            deserializer: Some(AwaitPromiseParamsDeserializerDescriptorClosure_3::__invoke),
        },
    ]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AwaitPromiseParamsDeserializerDescriptorClosure_2 {
    pub _empty: u8,
}

impl AwaitPromiseParamsDeserializerDescriptorClosure_2 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraitsOptional::<optional<bool>>::deserialize(
            __state,
            &raw mut (*(__obj as *mut AwaitPromiseParams)).generate_preview,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AwaitPromiseParamsDeserializerDescriptorClosure {
    pub _empty: u8,
}

impl AwaitPromiseParamsDeserializerDescriptorClosure {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraitsString16::deserialize(
            __state,
            &raw mut (*(__obj as *mut AwaitPromiseParams)).promise_object_id,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AwaitPromiseParamsDeserializerDescriptorClosure_3 {
    pub _empty: u8,
}

impl AwaitPromiseParamsDeserializerDescriptorClosure_3 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraitsOptional::<optional<bool>>::deserialize(
            __state,
            &raw mut (*(__obj as *mut AwaitPromiseParams)).return_by_value,
        )
    }
}

pub static AWAIT_PROMISE_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC: rt::Late<DeserializerDescriptor> = rt::Late::zeroed();

pub static AWAIT_PROMISE_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl DomainDispatcherImpl {
    pub unsafe fn await_promise(this: *mut Self, dispatchable: *mut Dispatchable) {
        // Prepare input parameters.
        rt::local!(deserializer, DeserializerState);
        {
            rt::temp!(t, UniquePtrDeferredMessage);
            *t.p() = DeferredMessage::from_span(Dispatchable::params(dispatchable));
            let object = (*t.live()).arrow() as *const DeferredMessage;
            ((**(object as *const *const DeferredMessageVtable)).make_deserializer)(deserializer, object);
        }
        let _deserializer = rt::guard(deserializer);
        rt::object!(params = AwaitPromiseParams::construct());
        if !DeserializableProtocolObject::<AwaitPromiseParams>::deserialize_with_value(deserializer, params) {
            DomainDispatcher::report_invalid_params(this as *mut DomainDispatcher, dispatchable, deserializer);
            return;
        }
        V8RuntimeAgentImpl::await_promise(
            (*this).m_backend as *mut V8RuntimeAgentImpl,
            &raw const (*params).promise_object_id,
            (*params).return_by_value,
            (*params).generate_preview,
            UniquePtrAwaitPromiseCallback::from_unique_ptr::<UniquePtrAwaitPromiseCallbackImpl, AwaitPromiseCallbackImpl>(
                &mut rt::scoped(make_unique_with_args_dispatchable::<AwaitPromiseCallbackImpl>(
                    &mut rt::scoped(DomainDispatcher::weak_ptr(this as *mut DomainDispatcher)).0,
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
    pub base_call_function_on_callback: CallFunctionOnCallback,
    pub base_callback: DomainDispatcherCallback,
}

impl CallFunctionOnCallbackImpl {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        DomainDispatcherCallback::destroy(&raw mut (*this).base_callback);
        CallFunctionOnCallback::destroy(this as *mut CallFunctionOnCallback);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, mut backend_impl: UniquePtrWeakPtr, dispatchable: *mut Dispatchable) {
        let _backend_impl = rt::guard(&raw mut backend_impl);
        *(this as *mut CallFunctionOnCallback) = CallFunctionOnCallback::new();
        DomainDispatcherCallback::construct(
            &raw mut (*this).base_callback,
            UniquePtrWeakPtr::new_move(&raw mut backend_impl),
            dispatchable,
        );
        (*this).base_call_function_on_callback.vptr =
            &raw const CALL_FUNCTION_ON_CALLBACK_IMPL_VTABLE.0.0.slots as *const rt::Table;
        (*this).base_callback.vptr = &raw const CALL_FUNCTION_ON_CALLBACK_IMPL_VTABLE.0.1.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn send_success(
        this: *mut Self,
        mut result: UniquePtrRemoteObject_2,
        mut exception_details: UniquePtrExceptionDetails,
    ) {
        let _result = rt::guard(&raw mut result);
        let _exception_details = rt::guard(&raw mut exception_details);
        rt::object!(serializer = ObjectSerializer::construct());
        ObjectSerializer::add_field::<
            UniquePtrRemoteObject_2,
            RemoteObject,
            protocol_core::ProtocolTypeTraits<RemoteObject>,
        >(serializer, make_span::<7>(rt::literal(b"result\0")), result);
        ObjectSerializer::add_field::<
            UniquePtrExceptionDetails,
            ExceptionDetails,
            protocol_core::ProtocolTypeTraits<ExceptionDetails>,
        >(serializer, make_span::<17>(rt::literal(b"exceptionDetails\0")), exception_details);
        {
            rt::temp!(t, DispatchResponse);
            DomainDispatcherCallback::send_if_active(
                &raw mut (*this).base_callback,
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
        DomainDispatcherCallback::fall_through_if_active(&raw mut (*this).base_callback);
    }

    #[inline]
    pub unsafe fn send_failure(this: *mut Self, response: *const DispatchResponse) {
        DomainDispatcherCallback::send_if_active(
            &raw mut (*this).base_callback,
            UniquePtrSerializable::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>()),
            response,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallFunctionOnCallbackImplVtable {
    pub send_success: unsafe fn(*mut CallFunctionOnCallbackImpl, usize, usize),
    pub send_failure: unsafe fn(*mut CallFunctionOnCallbackImpl, *const DispatchResponse),
    pub fall_through: unsafe fn(*mut CallFunctionOnCallbackImpl),
    pub destroy: unsafe fn(*mut CallFunctionOnCallbackImpl),
    pub delete: unsafe fn(*mut CallFunctionOnCallbackImpl),
}

pub static CALL_FUNCTION_ON_CALLBACK_IMPL_VTABLE: rt::Const<(
    rt::VTable<CallFunctionOnCallbackImplVtable>,
    rt::VTable<DomainDispatcherCallbackVtable>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: CallFunctionOnCallbackImplVtable {
            send_success: |p0, p1, p2| unsafe {
                CallFunctionOnCallbackImpl::send_success(p0, rt::same_bytes(p1), rt::same_bytes(p2))
            },
            send_failure: CallFunctionOnCallbackImpl::send_failure,
            fall_through: CallFunctionOnCallbackImpl::fall_through,
            destroy: CallFunctionOnCallbackImpl::destroy,
            delete: |p0| unsafe {
                CallFunctionOnCallbackImpl::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(CallFunctionOnCallbackImpl, base_callback) as isize),
        type_info: std::ptr::null(),
        slots: DomainDispatcherCallbackVtable {
            destroy: |p0| unsafe {
                CallFunctionOnCallbackImpl::destroy(
                    (p0 as *mut u8).sub(offset_of!(CallFunctionOnCallbackImpl, base_callback))
                        as *mut CallFunctionOnCallbackImpl,
                )
            },
            delete: |p0| unsafe {
                CallFunctionOnCallbackImpl::destroy(
                    (p0 as *mut u8).sub(offset_of!(CallFunctionOnCallbackImpl, base_callback))
                        as *mut CallFunctionOnCallbackImpl,
                );
                rt::operator_delete(
                    (p0 as *mut u8).sub(offset_of!(CallFunctionOnCallbackImpl, base_callback)) as *mut rt::c_void
                );
            },
        },
    },
));

impl HeapProfiler::Construct for CallFunctionOnCallbackImpl {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, backend_impl: UniquePtrWeakPtr, dispatchable: *mut Dispatchable) {
        CallFunctionOnCallbackImpl::construct(this, backend_impl, dispatchable)
    }
}

impl SendSuccess for CallFunctionOnCallbackImpl {
    #[inline(always)]
    unsafe fn send_success(
        this: *mut Self,
        result: UniquePtrRemoteObject_2,
        exception_details: UniquePtrExceptionDetails,
    ) {
        CallFunctionOnCallbackImpl::send_success(this, result, exception_details)
    }
}

pub trait SendFailure: Sized {
    unsafe fn send_failure(this: *mut Self, response: *const DispatchResponse);
}

impl SendFailure for CallFunctionOnCallbackImpl {
    #[inline(always)]
    unsafe fn send_failure(this: *mut Self, response: *const DispatchResponse) {
        CallFunctionOnCallbackImpl::send_failure(this, response)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallFunctionOnParams {
    pub function_declaration: String16,
    pub object_id: optional_2<String16, OptionalMoveBaseString16>,
    pub arguments: UniquePtrCallArgumentUniquePtrVector,
    pub silent: optional<bool>,
    pub return_by_value: optional<bool>,
    pub generate_preview: optional<bool>,
    pub user_gesture: optional<bool>,
    pub await_promise: optional<bool>,
    pub execution_context_id: optional<i32>,
    pub object_group: optional_2<String16, OptionalMoveBaseString16>,
    pub throw_on_side_effect: optional<bool>,
    pub unique_context_id: optional_2<String16, OptionalMoveBaseString16>,
    pub serialization_options: UniquePtrSerializationOptions,
}

impl CallFunctionOnParams {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        String16::construct(&raw mut (*this).function_declaration);
        (*this).object_id = optional_2::<String16, OptionalMoveBaseString16>::new();
        (*this).arguments = UniquePtrCallArgumentUniquePtrVector::new();
        (*this).silent = optional::<bool>::new_bool();
        (*this).return_by_value = optional::<bool>::new_bool();
        (*this).generate_preview = optional::<bool>::new_bool();
        (*this).user_gesture = optional::<bool>::new_bool();
        (*this).await_promise = optional::<bool>::new_bool();
        (*this).execution_context_id = optional::<i32>::new_2();
        (*this).object_group = optional_2::<String16, OptionalMoveBaseString16>::new();
        (*this).throw_on_side_effect = optional::<bool>::new_bool();
        (*this).unique_context_id = optional_2::<String16, OptionalMoveBaseString16>::new();
        (*this).serialization_options = UniquePtrSerializationOptions::new();
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        UniquePtrSerializationOptions::destroy::<(), (), ()>(&raw mut (*this).serialization_options);
        optional_2::<String16, OptionalMoveBaseString16>::destroy(&raw mut (*this).unique_context_id);
        optional_2::<String16, OptionalMoveBaseString16>::destroy(&raw mut (*this).object_group);
        UniquePtrCallArgumentUniquePtrVector::destroy_6(&raw mut (*this).arguments);
        optional_2::<String16, OptionalMoveBaseString16>::destroy(&raw mut (*this).object_id);
        String16::destroy(&raw mut (*this).function_declaration);
    }
}

impl rt::Destroy for CallFunctionOnParams {
    #[inline(always)]
    unsafe fn destroy(this: *mut CallFunctionOnParams) { CallFunctionOnParams::destroy(this) }
}

impl CallFunctionOnParams {
    pub unsafe fn deserializer_descriptor() -> *const DeserializerDescriptor {
        if CALL_FUNCTION_ON_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.begin() {
            DeserializerDescriptor::construct(
                CALL_FUNCTION_ON_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC.start(),
                CALL_FUNCTION_ON_PARAMS_DESERIALIZER_DESCRIPTOR_FIELDS.p() as *const DeserializerDescriptorField,
                size_of::<[DeserializerDescriptorField; 13]>() / size_of::<DeserializerDescriptorField>(),
            );
            CALL_FUNCTION_ON_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.end();
        }
        CALL_FUNCTION_ON_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC.p()
    }
}

impl Debugger::DeserializerDescriptor for CallFunctionOnParams {
    #[inline(always)]
    unsafe fn deserializer_descriptor() -> *const DeserializerDescriptor {
        CallFunctionOnParams::deserializer_descriptor()
    }
}

pub static CALL_FUNCTION_ON_PARAMS_DESERIALIZER_DESCRIPTOR_FIELDS: rt::Const<[DeserializerDescriptorField; 13]> =
    rt::Const::new([
        DeserializerDescriptorField {
            name: span::<i8, *const i8> { __data: c"arguments".as_ptr(), __size: 9, _of: std::marker::PhantomData },
            is_optional: true,
            deserializer: Some(CallFunctionOnParamsDeserializerDescriptorClosure_2::__invoke),
        },
        DeserializerDescriptorField {
            name: span::<i8, *const i8> { __data: c"awaitPromise".as_ptr(), __size: 12, _of: std::marker::PhantomData },
            is_optional: true,
            deserializer: Some(CallFunctionOnParamsDeserializerDescriptorClosure_3::__invoke),
        },
        DeserializerDescriptorField {
            name: span::<i8, *const i8> {
                __data: c"executionContextId".as_ptr(),
                __size: 18,
                _of: std::marker::PhantomData,
            },
            is_optional: true,
            deserializer: Some(CallFunctionOnParamsDeserializerDescriptorClosure_4::__invoke),
        },
        DeserializerDescriptorField {
            name: span::<i8, *const i8> {
                __data: c"functionDeclaration".as_ptr(),
                __size: 19,
                _of: std::marker::PhantomData,
            },
            is_optional: false,
            deserializer: Some(CallFunctionOnParamsDeserializerDescriptorClosure::__invoke),
        },
        DeserializerDescriptorField {
            name: span::<i8, *const i8> {
                __data: c"generatePreview".as_ptr(),
                __size: 15,
                _of: std::marker::PhantomData,
            },
            is_optional: true,
            deserializer: Some(CallFunctionOnParamsDeserializerDescriptorClosure_5::__invoke),
        },
        DeserializerDescriptorField {
            name: span::<i8, *const i8> { __data: c"objectGroup".as_ptr(), __size: 11, _of: std::marker::PhantomData },
            is_optional: true,
            deserializer: Some(CallFunctionOnParamsDeserializerDescriptorClosure_6::__invoke),
        },
        DeserializerDescriptorField {
            name: span::<i8, *const i8> { __data: c"objectId".as_ptr(), __size: 8, _of: std::marker::PhantomData },
            is_optional: true,
            deserializer: Some(CallFunctionOnParamsDeserializerDescriptorClosure_7::__invoke),
        },
        DeserializerDescriptorField {
            name: span::<i8, *const i8> {
                __data: c"returnByValue".as_ptr(),
                __size: 13,
                _of: std::marker::PhantomData,
            },
            is_optional: true,
            deserializer: Some(CallFunctionOnParamsDeserializerDescriptorClosure_8::__invoke),
        },
        DeserializerDescriptorField {
            name: span::<i8, *const i8> {
                __data: c"serializationOptions".as_ptr(),
                __size: 20,
                _of: std::marker::PhantomData,
            },
            is_optional: true,
            deserializer: Some(CallFunctionOnParamsDeserializerDescriptorClosure_9::__invoke),
        },
        DeserializerDescriptorField {
            name: span::<i8, *const i8> { __data: c"silent".as_ptr(), __size: 6, _of: std::marker::PhantomData },
            is_optional: true,
            deserializer: Some(CallFunctionOnParamsDeserializerDescriptorClosure_10::__invoke),
        },
        DeserializerDescriptorField {
            name: span::<i8, *const i8> {
                __data: c"throwOnSideEffect".as_ptr(),
                __size: 17,
                _of: std::marker::PhantomData,
            },
            is_optional: true,
            deserializer: Some(CallFunctionOnParamsDeserializerDescriptorClosure_11::__invoke),
        },
        DeserializerDescriptorField {
            name: span::<i8, *const i8> {
                __data: c"uniqueContextId".as_ptr(),
                __size: 15,
                _of: std::marker::PhantomData,
            },
            is_optional: true,
            deserializer: Some(CallFunctionOnParamsDeserializerDescriptorClosure_12::__invoke),
        },
        DeserializerDescriptorField {
            name: span::<i8, *const i8> { __data: c"userGesture".as_ptr(), __size: 11, _of: std::marker::PhantomData },
            is_optional: true,
            deserializer: Some(CallFunctionOnParamsDeserializerDescriptorClosure_13::__invoke),
        },
    ]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallFunctionOnParamsDeserializerDescriptorClosure_2 {
    pub _empty: u8,
}

impl CallFunctionOnParamsDeserializerDescriptorClosure_2 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraitsVectorUniquePtr::<UniquePtrCallArgumentUniquePtrVector>::deserialize_unique_ptr_vector_unique_ptr_ptr(__state, &raw mut (*(__obj as *mut CallFunctionOnParams)).arguments)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallFunctionOnParamsDeserializerDescriptorClosure_3 {
    pub _empty: u8,
}

impl CallFunctionOnParamsDeserializerDescriptorClosure_3 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraitsOptional::<optional<bool>>::deserialize(
            __state,
            &raw mut (*(__obj as *mut CallFunctionOnParams)).await_promise,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallFunctionOnParamsDeserializerDescriptorClosure_4 {
    pub _empty: u8,
}

impl CallFunctionOnParamsDeserializerDescriptorClosure_4 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraitsOptional::<optional<i32>>::deserialize(
            __state,
            &raw mut (*(__obj as *mut CallFunctionOnParams)).execution_context_id,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallFunctionOnParamsDeserializerDescriptorClosure {
    pub _empty: u8,
}

impl CallFunctionOnParamsDeserializerDescriptorClosure {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraitsString16::deserialize(
            __state,
            &raw mut (*(__obj as *mut CallFunctionOnParams)).function_declaration,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallFunctionOnParamsDeserializerDescriptorClosure_5 {
    pub _empty: u8,
}

impl CallFunctionOnParamsDeserializerDescriptorClosure_5 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraitsOptional::<optional<bool>>::deserialize(
            __state,
            &raw mut (*(__obj as *mut CallFunctionOnParams)).generate_preview,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallFunctionOnParamsDeserializerDescriptorClosure_6 {
    pub _empty: u8,
}

impl CallFunctionOnParamsDeserializerDescriptorClosure_6 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraits_2::deserialize(__state, &raw mut (*(__obj as *mut CallFunctionOnParams)).object_group)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallFunctionOnParamsDeserializerDescriptorClosure_7 {
    pub _empty: u8,
}

impl CallFunctionOnParamsDeserializerDescriptorClosure_7 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraits_2::deserialize(__state, &raw mut (*(__obj as *mut CallFunctionOnParams)).object_id)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallFunctionOnParamsDeserializerDescriptorClosure_8 {
    pub _empty: u8,
}

impl CallFunctionOnParamsDeserializerDescriptorClosure_8 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraitsOptional::<optional<bool>>::deserialize(
            __state,
            &raw mut (*(__obj as *mut CallFunctionOnParams)).return_by_value,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallFunctionOnParamsDeserializerDescriptorClosure_9 {
    pub _empty: u8,
}

impl CallFunctionOnParamsDeserializerDescriptorClosure_9 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraitsUniquePtr::<UniquePtrSerializationOptions>::deserialize(
            __state,
            &raw mut (*(__obj as *mut CallFunctionOnParams)).serialization_options,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallFunctionOnParamsDeserializerDescriptorClosure_10 {
    pub _empty: u8,
}

impl CallFunctionOnParamsDeserializerDescriptorClosure_10 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraitsOptional::<optional<bool>>::deserialize(
            __state,
            &raw mut (*(__obj as *mut CallFunctionOnParams)).silent,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallFunctionOnParamsDeserializerDescriptorClosure_11 {
    pub _empty: u8,
}

impl CallFunctionOnParamsDeserializerDescriptorClosure_11 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraitsOptional::<optional<bool>>::deserialize(
            __state,
            &raw mut (*(__obj as *mut CallFunctionOnParams)).throw_on_side_effect,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallFunctionOnParamsDeserializerDescriptorClosure_12 {
    pub _empty: u8,
}

impl CallFunctionOnParamsDeserializerDescriptorClosure_12 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraits_2::deserialize(__state, &raw mut (*(__obj as *mut CallFunctionOnParams)).unique_context_id)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallFunctionOnParamsDeserializerDescriptorClosure_13 {
    pub _empty: u8,
}

impl CallFunctionOnParamsDeserializerDescriptorClosure_13 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraitsOptional::<optional<bool>>::deserialize(
            __state,
            &raw mut (*(__obj as *mut CallFunctionOnParams)).user_gesture,
        )
    }
}

pub static CALL_FUNCTION_ON_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC: rt::Late<DeserializerDescriptor> =
    rt::Late::zeroed();

pub static CALL_FUNCTION_ON_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl DomainDispatcherImpl {
    pub unsafe fn call_function_on(this: *mut Self, dispatchable: *mut Dispatchable) {
        // Prepare input parameters.
        rt::local!(deserializer, DeserializerState);
        {
            rt::temp!(t, UniquePtrDeferredMessage);
            *t.p() = DeferredMessage::from_span(Dispatchable::params(dispatchable));
            let object = (*t.live()).arrow() as *const DeferredMessage;
            ((**(object as *const *const DeferredMessageVtable)).make_deserializer)(deserializer, object);
        }
        let _deserializer = rt::guard(deserializer);
        rt::object!(params = CallFunctionOnParams::construct());
        if !DeserializableProtocolObject::<CallFunctionOnParams>::deserialize_with_value(deserializer, params) {
            DomainDispatcher::report_invalid_params(this as *mut DomainDispatcher, dispatchable, deserializer);
            return;
        }
        {
            rt::temp!(t, optional_2<String16, OptionalMoveBaseString16>);
            rt::temp!(t_2, optional_2<String16, OptionalMoveBaseString16>);
            rt::temp!(t_3, optional_2<String16, OptionalMoveBaseString16>);
            rt::temp!(t_4, UniquePtrWeakPtr);
            rt::temp!(t_5, UniquePtrCallFunctionOnCallbackImpl);
            V8RuntimeAgentImpl::call_function_on(
                (*this).m_backend as *mut V8RuntimeAgentImpl,
                &raw const (*params).function_declaration,
                {
                    optional_2::<String16, OptionalMoveBaseString16>::construct_move_optional_move(
                        t.p(),
                        &raw mut (*params).object_id,
                    );
                    t.live()
                },
                UniquePtrCallArgumentUniquePtrVector::new_move(&raw mut (*params).arguments),
                (*params).silent,
                (*params).return_by_value,
                (*params).generate_preview,
                (*params).user_gesture,
                (*params).await_promise,
                (*params).execution_context_id,
                {
                    optional_2::<String16, OptionalMoveBaseString16>::construct_move_optional_move(
                        t_2.p(),
                        &raw mut (*params).object_group,
                    );
                    t_2.live()
                },
                (*params).throw_on_side_effect,
                {
                    optional_2::<String16, OptionalMoveBaseString16>::construct_move_optional_move(
                        t_3.p(),
                        &raw mut (*params).unique_context_id,
                    );
                    t_3.live()
                },
                UniquePtrSerializationOptions::new_move(&raw mut (*params).serialization_options),
                UniquePtrCallFunctionOnCallback::from_unique_ptr::<
                    UniquePtrCallFunctionOnCallbackImpl,
                    CallFunctionOnCallbackImpl,
                >({
                    *t_4.p() = DomainDispatcher::weak_ptr(this as *mut DomainDispatcher);
                    *t_5.p() =
                        make_unique_with_args_dispatchable::<CallFunctionOnCallbackImpl>(t_4.live(), dispatchable);
                    t_5.live()
                }),
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompileScriptParams {
    pub expression: String16,
    pub source_url: String16,
    pub persist_script: bool,
    pub execution_context_id: optional<i32>,
}

impl CompileScriptParams {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        String16::construct(&raw mut (*this).expression);
        String16::construct(&raw mut (*this).source_url);
        (*this).execution_context_id = optional::<i32>::new_2();
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        String16::destroy(&raw mut (*this).source_url);
        String16::destroy(&raw mut (*this).expression);
    }
}

impl rt::Destroy for CompileScriptParams {
    #[inline(always)]
    unsafe fn destroy(this: *mut CompileScriptParams) { CompileScriptParams::destroy(this) }
}

impl CompileScriptParams {
    pub unsafe fn deserializer_descriptor() -> *const DeserializerDescriptor {
        if COMPILE_SCRIPT_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.begin() {
            DeserializerDescriptor::construct(
                COMPILE_SCRIPT_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC.start(),
                COMPILE_SCRIPT_PARAMS_DESERIALIZER_DESCRIPTOR_FIELDS.p() as *const DeserializerDescriptorField,
                size_of::<[DeserializerDescriptorField; 4]>() / size_of::<DeserializerDescriptorField>(),
            );
            COMPILE_SCRIPT_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.end();
        }
        COMPILE_SCRIPT_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC.p()
    }
}

impl Debugger::DeserializerDescriptor for CompileScriptParams {
    #[inline(always)]
    unsafe fn deserializer_descriptor() -> *const DeserializerDescriptor {
        CompileScriptParams::deserializer_descriptor()
    }
}

pub static COMPILE_SCRIPT_PARAMS_DESERIALIZER_DESCRIPTOR_FIELDS: rt::Const<[DeserializerDescriptorField; 4]> =
    rt::Const::new([
        DeserializerDescriptorField {
            name: span::<i8, *const i8> {
                __data: c"executionContextId".as_ptr(),
                __size: 18,
                _of: std::marker::PhantomData,
            },
            is_optional: true,
            deserializer: Some(CompileScriptParamsDeserializerDescriptorClosure_4::__invoke),
        },
        DeserializerDescriptorField {
            name: span::<i8, *const i8> { __data: c"expression".as_ptr(), __size: 10, _of: std::marker::PhantomData },
            is_optional: false,
            deserializer: Some(CompileScriptParamsDeserializerDescriptorClosure::__invoke),
        },
        DeserializerDescriptorField {
            name: span::<i8, *const i8> {
                __data: c"persistScript".as_ptr(),
                __size: 13,
                _of: std::marker::PhantomData,
            },
            is_optional: false,
            deserializer: Some(CompileScriptParamsDeserializerDescriptorClosure_2::__invoke),
        },
        DeserializerDescriptorField {
            name: span::<i8, *const i8> { __data: c"sourceURL".as_ptr(), __size: 9, _of: std::marker::PhantomData },
            is_optional: false,
            deserializer: Some(CompileScriptParamsDeserializerDescriptorClosure_3::__invoke),
        },
    ]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompileScriptParamsDeserializerDescriptorClosure_4 {
    pub _empty: u8,
}

impl CompileScriptParamsDeserializerDescriptorClosure_4 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraitsOptional::<optional<i32>>::deserialize(
            __state,
            &raw mut (*(__obj as *mut CompileScriptParams)).execution_context_id,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompileScriptParamsDeserializerDescriptorClosure {
    pub _empty: u8,
}

impl CompileScriptParamsDeserializerDescriptorClosure {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraitsString16::deserialize(__state, &raw mut (*(__obj as *mut CompileScriptParams)).expression)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompileScriptParamsDeserializerDescriptorClosure_2 {
    pub _empty: u8,
}

impl CompileScriptParamsDeserializerDescriptorClosure_2 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraitsBool::deserialize(__state, &raw mut (*(__obj as *mut CompileScriptParams)).persist_script)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompileScriptParamsDeserializerDescriptorClosure_3 {
    pub _empty: u8,
}

impl CompileScriptParamsDeserializerDescriptorClosure_3 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraitsString16::deserialize(__state, &raw mut (*(__obj as *mut CompileScriptParams)).source_url)
    }
}

pub static COMPILE_SCRIPT_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC: rt::Late<DeserializerDescriptor> = rt::Late::zeroed();

pub static COMPILE_SCRIPT_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl DomainDispatcherImpl {
    pub unsafe fn compile_script(this: *mut Self, dispatchable: *mut Dispatchable) {
        // Prepare input parameters.
        rt::local!(deserializer, DeserializerState);
        {
            rt::temp!(t, UniquePtrDeferredMessage);
            *t.p() = DeferredMessage::from_span(Dispatchable::params(dispatchable));
            let object = (*t.live()).arrow() as *const DeferredMessage;
            ((**(object as *const *const DeferredMessageVtable)).make_deserializer)(deserializer, object);
        }
        let _deserializer = rt::guard(deserializer);
        rt::object!(params = CompileScriptParams::construct());
        if !DeserializableProtocolObject::<CompileScriptParams>::deserialize_with_value(deserializer, params) {
            DomainDispatcher::report_invalid_params(this as *mut DomainDispatcher, dispatchable, deserializer);
            return;
        }
        // Declare output parameters.
        rt::scoped!(optional_2<String16, OptionalMoveBaseString16>, out_script_id = optional_2::<String16, OptionalMoveBaseString16>::new());
        rt::scoped!(UniquePtrExceptionDetails, out_exception_details = UniquePtrExceptionDetails::new());
        rt::scoped!(UniquePtrWeakPtr, weak = DomainDispatcher::weak_ptr(this as *mut DomainDispatcher));
        rt::local!(response, DispatchResponse);
        V8RuntimeAgentImpl::compile_script(
            response,
            (*this).m_backend as *mut V8RuntimeAgentImpl,
            &raw const (*params).expression,
            &raw const (*params).source_url,
            (*params).persist_script,
            (*params).execution_context_id,
            &raw mut out_script_id,
            &raw mut out_exception_details,
        );
        let _response = rt::guard(response);
        if DispatchResponse::is_fall_through(response) {
            Dispatchable::dispatch_fall_through(dispatchable, DispatchResponse::message(response));
            return;
        }
        if !WeakPtr::get(weak.arrow()).is_null() {
            rt::scoped!(UniquePtrSerializable, result = UniquePtrSerializable::new());
            if DispatchResponse::is_success(response) {
                rt::object!(serializer = ObjectSerializer::construct());
                ObjectSerializer::add_field_optional_2::<String16, ProtocolTypeTraitsString16>(
                    serializer,
                    make_span::<9>(rt::literal(b"scriptId\0")),
                    &raw const out_script_id,
                );
                ObjectSerializer::add_field::<
                    UniquePtrExceptionDetails,
                    ExceptionDetails,
                    protocol_core::ProtocolTypeTraits<ExceptionDetails>,
                >(
                    serializer, make_span::<17>(rt::literal(b"exceptionDetails\0")), out_exception_details
                );
                UniquePtrSerializable::assign_move::<(), ()>(
                    &raw mut result,
                    &mut rt::scoped(ObjectSerializer::finish(serializer)).0,
                );
            } else {
                UniquePtrSerializable::assign_move::<(), ()>(
                    &raw mut result,
                    &mut rt::scoped(Serializable::from(&mut rt::scoped(VectorWasmType::new()).0)).0,
                );
            }
            DomainDispatcher::send_response(
                WeakPtr::get(weak.arrow()),
                Dispatchable::call_id(dispatchable),
                response,
                UniquePtrSerializable::new_move(&raw mut result),
            );
        }
    }

    pub unsafe fn disable(this: *mut Self, dispatchable: *mut Dispatchable) {
        // Prepare input parameters.

        rt::scoped!(UniquePtrWeakPtr, weak = DomainDispatcher::weak_ptr(this as *mut DomainDispatcher));
        rt::local!(response, DispatchResponse);
        V8RuntimeAgentImpl::disable(response, (*this).m_backend as *mut V8RuntimeAgentImpl);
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
                UniquePtrSerializable::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>()),
            );
        }
    }

    pub unsafe fn discard_console_entries(this: *mut Self, dispatchable: *mut Dispatchable) {
        // Prepare input parameters.

        rt::scoped!(UniquePtrWeakPtr, weak = DomainDispatcher::weak_ptr(this as *mut DomainDispatcher));
        rt::local!(response, DispatchResponse);
        V8RuntimeAgentImpl::discard_console_entries(response, (*this).m_backend as *mut V8RuntimeAgentImpl);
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
                UniquePtrSerializable::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>()),
            );
        }
    }

    pub unsafe fn enable(this: *mut Self, dispatchable: *mut Dispatchable) {
        // Prepare input parameters.

        rt::scoped!(UniquePtrWeakPtr, weak = DomainDispatcher::weak_ptr(this as *mut DomainDispatcher));
        rt::local!(response, DispatchResponse);
        V8RuntimeAgentImpl::enable(response, (*this).m_backend as *mut V8RuntimeAgentImpl);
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
                UniquePtrSerializable::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>()),
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EvaluateCallbackImpl {
    pub base_evaluate_callback: BackendEvaluateCallback,
    pub base_callback: DomainDispatcherCallback,
}

impl EvaluateCallbackImpl {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        DomainDispatcherCallback::destroy(&raw mut (*this).base_callback);
        BackendEvaluateCallback::destroy(this as *mut BackendEvaluateCallback);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, mut backend_impl: UniquePtrWeakPtr, dispatchable: *mut Dispatchable) {
        let _backend_impl = rt::guard(&raw mut backend_impl);
        *(this as *mut BackendEvaluateCallback) = BackendEvaluateCallback::new();
        DomainDispatcherCallback::construct(
            &raw mut (*this).base_callback,
            UniquePtrWeakPtr::new_move(&raw mut backend_impl),
            dispatchable,
        );
        (*this).base_evaluate_callback.vptr = &raw const EVALUATE_CALLBACK_IMPL_VTABLE.0.0.slots as *const rt::Table;
        (*this).base_callback.vptr = &raw const EVALUATE_CALLBACK_IMPL_VTABLE.0.1.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn send_success(
        this: *mut Self,
        mut result: UniquePtrRemoteObject_2,
        mut exception_details: UniquePtrExceptionDetails,
    ) {
        let _result = rt::guard(&raw mut result);
        let _exception_details = rt::guard(&raw mut exception_details);
        rt::object!(serializer = ObjectSerializer::construct());
        ObjectSerializer::add_field::<
            UniquePtrRemoteObject_2,
            RemoteObject,
            protocol_core::ProtocolTypeTraits<RemoteObject>,
        >(serializer, make_span::<7>(rt::literal(b"result\0")), result);
        ObjectSerializer::add_field::<
            UniquePtrExceptionDetails,
            ExceptionDetails,
            protocol_core::ProtocolTypeTraits<ExceptionDetails>,
        >(serializer, make_span::<17>(rt::literal(b"exceptionDetails\0")), exception_details);
        {
            rt::temp!(t, DispatchResponse);
            DomainDispatcherCallback::send_if_active(
                &raw mut (*this).base_callback,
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
        DomainDispatcherCallback::fall_through_if_active(&raw mut (*this).base_callback);
    }

    #[inline]
    pub unsafe fn send_failure(this: *mut Self, response: *const DispatchResponse) {
        DomainDispatcherCallback::send_if_active(
            &raw mut (*this).base_callback,
            UniquePtrSerializable::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>()),
            response,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EvaluateCallbackImplVtable {
    pub send_success: unsafe fn(*mut EvaluateCallbackImpl, usize, usize),
    pub send_failure: unsafe fn(*mut EvaluateCallbackImpl, *const DispatchResponse),
    pub fall_through: unsafe fn(*mut EvaluateCallbackImpl),
    pub destroy: unsafe fn(*mut EvaluateCallbackImpl),
    pub delete: unsafe fn(*mut EvaluateCallbackImpl),
}

pub static EVALUATE_CALLBACK_IMPL_VTABLE: rt::Const<(
    rt::VTable<EvaluateCallbackImplVtable>,
    rt::VTable<DomainDispatcherCallbackVtable>,
)> =
    rt::Const::new((
        rt::VTable {
            offset_to_top: 0,
            type_info: std::ptr::null(),
            slots: EvaluateCallbackImplVtable {
                send_success: |p0, p1, p2| unsafe {
                    EvaluateCallbackImpl::send_success(p0, rt::same_bytes(p1), rt::same_bytes(p2))
                },
                send_failure: EvaluateCallbackImpl::send_failure,
                fall_through: EvaluateCallbackImpl::fall_through,
                destroy: EvaluateCallbackImpl::destroy,
                delete: |p0| unsafe {
                    EvaluateCallbackImpl::destroy(p0);
                    rt::operator_delete(p0 as *mut rt::c_void);
                },
            },
        },
        rt::VTable {
            offset_to_top: -(offset_of!(EvaluateCallbackImpl, base_callback) as isize),
            type_info: std::ptr::null(),
            slots: DomainDispatcherCallbackVtable {
                destroy: |p0| unsafe {
                    EvaluateCallbackImpl::destroy((p0 as *mut u8).sub(offset_of!(EvaluateCallbackImpl, base_callback))
                        as *mut EvaluateCallbackImpl)
                },
                delete: |p0| unsafe {
                    EvaluateCallbackImpl::destroy((p0 as *mut u8).sub(offset_of!(EvaluateCallbackImpl, base_callback))
                        as *mut EvaluateCallbackImpl);
                    rt::operator_delete(
                        (p0 as *mut u8).sub(offset_of!(EvaluateCallbackImpl, base_callback)) as *mut rt::c_void
                    );
                },
            },
        },
    ));

impl HeapProfiler::Construct for EvaluateCallbackImpl {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, backend_impl: UniquePtrWeakPtr, dispatchable: *mut Dispatchable) {
        EvaluateCallbackImpl::construct(this, backend_impl, dispatchable)
    }
}

impl SendSuccess for EvaluateCallbackImpl {
    #[inline(always)]
    unsafe fn send_success(
        this: *mut Self,
        result: UniquePtrRemoteObject_2,
        exception_details: UniquePtrExceptionDetails,
    ) {
        EvaluateCallbackImpl::send_success(this, result, exception_details)
    }
}

impl SendFailure for EvaluateCallbackImpl {
    #[inline(always)]
    unsafe fn send_failure(this: *mut Self, response: *const DispatchResponse) {
        EvaluateCallbackImpl::send_failure(this, response)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EvaluateParams {
    pub expression: String16,
    pub object_group: optional_2<String16, OptionalMoveBaseString16>,
    pub include_command_line_api: optional<bool>,
    pub silent: optional<bool>,
    pub context_id: optional<i32>,
    pub return_by_value: optional<bool>,
    pub generate_preview: optional<bool>,
    pub user_gesture: optional<bool>,
    pub await_promise: optional<bool>,
    pub throw_on_side_effect: optional<bool>,
    pub timeout: optional<f64>,
    pub disable_breaks: optional<bool>,
    pub repl_mode: optional<bool>,
    pub allow_unsafe_eval_blocked_by_csp: optional<bool>,
    pub unique_context_id: optional_2<String16, OptionalMoveBaseString16>,
    pub serialization_options: UniquePtrSerializationOptions,
}

impl EvaluateParams {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        String16::construct(&raw mut (*this).expression);
        (*this).object_group = optional_2::<String16, OptionalMoveBaseString16>::new();
        (*this).include_command_line_api = optional::<bool>::new_bool();
        (*this).silent = optional::<bool>::new_bool();
        (*this).context_id = optional::<i32>::new_2();
        (*this).return_by_value = optional::<bool>::new_bool();
        (*this).generate_preview = optional::<bool>::new_bool();
        (*this).user_gesture = optional::<bool>::new_bool();
        (*this).await_promise = optional::<bool>::new_bool();
        (*this).throw_on_side_effect = optional::<bool>::new_bool();
        (*this).timeout = optional::<f64>::new_f64();
        (*this).disable_breaks = optional::<bool>::new_bool();
        (*this).repl_mode = optional::<bool>::new_bool();
        (*this).allow_unsafe_eval_blocked_by_csp = optional::<bool>::new_bool();
        (*this).unique_context_id = optional_2::<String16, OptionalMoveBaseString16>::new();
        (*this).serialization_options = UniquePtrSerializationOptions::new();
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        UniquePtrSerializationOptions::destroy::<(), (), ()>(&raw mut (*this).serialization_options);
        optional_2::<String16, OptionalMoveBaseString16>::destroy(&raw mut (*this).unique_context_id);
        optional_2::<String16, OptionalMoveBaseString16>::destroy(&raw mut (*this).object_group);
        String16::destroy(&raw mut (*this).expression);
    }
}

impl rt::Destroy for EvaluateParams {
    #[inline(always)]
    unsafe fn destroy(this: *mut EvaluateParams) { EvaluateParams::destroy(this) }
}

impl EvaluateParams {
    pub unsafe fn deserializer_descriptor() -> *const DeserializerDescriptor {
        if EVALUATE_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.begin() {
            DeserializerDescriptor::construct(
                EVALUATE_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC.start(),
                EVALUATE_PARAMS_DESERIALIZER_DESCRIPTOR_FIELDS.p() as *const DeserializerDescriptorField,
                size_of::<[DeserializerDescriptorField; 16]>() / size_of::<DeserializerDescriptorField>(),
            );
            EVALUATE_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.end();
        }
        EVALUATE_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC.p()
    }
}

impl Debugger::DeserializerDescriptor for EvaluateParams {
    #[inline(always)]
    unsafe fn deserializer_descriptor() -> *const DeserializerDescriptor { EvaluateParams::deserializer_descriptor() }
}

pub static EVALUATE_PARAMS_DESERIALIZER_DESCRIPTOR_FIELDS: rt::Const<[DeserializerDescriptorField; 16]> =
    rt::Const::new([
        DeserializerDescriptorField {
            name: span::<i8, *const i8> {
                __data: c"allowUnsafeEvalBlockedByCSP".as_ptr(),
                __size: 27,
                _of: std::marker::PhantomData,
            },
            is_optional: true,
            deserializer: Some(EvaluateParamsDeserializerDescriptorClosure_2::__invoke),
        },
        DeserializerDescriptorField {
            name: span::<i8, *const i8> { __data: c"awaitPromise".as_ptr(), __size: 12, _of: std::marker::PhantomData },
            is_optional: true,
            deserializer: Some(EvaluateParamsDeserializerDescriptorClosure_3::__invoke),
        },
        DeserializerDescriptorField {
            name: span::<i8, *const i8> { __data: c"contextId".as_ptr(), __size: 9, _of: std::marker::PhantomData },
            is_optional: true,
            deserializer: Some(EvaluateParamsDeserializerDescriptorClosure_4::__invoke),
        },
        DeserializerDescriptorField {
            name: span::<i8, *const i8> {
                __data: c"disableBreaks".as_ptr(),
                __size: 13,
                _of: std::marker::PhantomData,
            },
            is_optional: true,
            deserializer: Some(EvaluateParamsDeserializerDescriptorClosure_5::__invoke),
        },
        DeserializerDescriptorField {
            name: span::<i8, *const i8> { __data: c"expression".as_ptr(), __size: 10, _of: std::marker::PhantomData },
            is_optional: false,
            deserializer: Some(EvaluateParamsDeserializerDescriptorClosure::__invoke),
        },
        DeserializerDescriptorField {
            name: span::<i8, *const i8> {
                __data: c"generatePreview".as_ptr(),
                __size: 15,
                _of: std::marker::PhantomData,
            },
            is_optional: true,
            deserializer: Some(EvaluateParamsDeserializerDescriptorClosure_6::__invoke),
        },
        DeserializerDescriptorField {
            name: span::<i8, *const i8> {
                __data: c"includeCommandLineAPI".as_ptr(),
                __size: 21,
                _of: std::marker::PhantomData,
            },
            is_optional: true,
            deserializer: Some(EvaluateParamsDeserializerDescriptorClosure_7::__invoke),
        },
        DeserializerDescriptorField {
            name: span::<i8, *const i8> { __data: c"objectGroup".as_ptr(), __size: 11, _of: std::marker::PhantomData },
            is_optional: true,
            deserializer: Some(EvaluateParamsDeserializerDescriptorClosure_8::__invoke),
        },
        DeserializerDescriptorField {
            name: span::<i8, *const i8> { __data: c"replMode".as_ptr(), __size: 8, _of: std::marker::PhantomData },
            is_optional: true,
            deserializer: Some(EvaluateParamsDeserializerDescriptorClosure_9::__invoke),
        },
        DeserializerDescriptorField {
            name: span::<i8, *const i8> {
                __data: c"returnByValue".as_ptr(),
                __size: 13,
                _of: std::marker::PhantomData,
            },
            is_optional: true,
            deserializer: Some(EvaluateParamsDeserializerDescriptorClosure_10::__invoke),
        },
        DeserializerDescriptorField {
            name: span::<i8, *const i8> {
                __data: c"serializationOptions".as_ptr(),
                __size: 20,
                _of: std::marker::PhantomData,
            },
            is_optional: true,
            deserializer: Some(EvaluateParamsDeserializerDescriptorClosure_11::__invoke),
        },
        DeserializerDescriptorField {
            name: span::<i8, *const i8> { __data: c"silent".as_ptr(), __size: 6, _of: std::marker::PhantomData },
            is_optional: true,
            deserializer: Some(EvaluateParamsDeserializerDescriptorClosure_12::__invoke),
        },
        DeserializerDescriptorField {
            name: span::<i8, *const i8> {
                __data: c"throwOnSideEffect".as_ptr(),
                __size: 17,
                _of: std::marker::PhantomData,
            },
            is_optional: true,
            deserializer: Some(EvaluateParamsDeserializerDescriptorClosure_13::__invoke),
        },
        DeserializerDescriptorField {
            name: span::<i8, *const i8> { __data: c"timeout".as_ptr(), __size: 7, _of: std::marker::PhantomData },
            is_optional: true,
            deserializer: Some(EvaluateParamsDeserializerDescriptorClosure_14::__invoke),
        },
        DeserializerDescriptorField {
            name: span::<i8, *const i8> {
                __data: c"uniqueContextId".as_ptr(),
                __size: 15,
                _of: std::marker::PhantomData,
            },
            is_optional: true,
            deserializer: Some(EvaluateParamsDeserializerDescriptorClosure_15::__invoke),
        },
        DeserializerDescriptorField {
            name: span::<i8, *const i8> { __data: c"userGesture".as_ptr(), __size: 11, _of: std::marker::PhantomData },
            is_optional: true,
            deserializer: Some(EvaluateParamsDeserializerDescriptorClosure_16::__invoke),
        },
    ]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EvaluateParamsDeserializerDescriptorClosure_2 {
    pub _empty: u8,
}

impl EvaluateParamsDeserializerDescriptorClosure_2 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraitsOptional::<optional<bool>>::deserialize(
            __state,
            &raw mut (*(__obj as *mut EvaluateParams)).allow_unsafe_eval_blocked_by_csp,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EvaluateParamsDeserializerDescriptorClosure_3 {
    pub _empty: u8,
}

impl EvaluateParamsDeserializerDescriptorClosure_3 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraitsOptional::<optional<bool>>::deserialize(
            __state,
            &raw mut (*(__obj as *mut EvaluateParams)).await_promise,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EvaluateParamsDeserializerDescriptorClosure_4 {
    pub _empty: u8,
}

impl EvaluateParamsDeserializerDescriptorClosure_4 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraitsOptional::<optional<i32>>::deserialize(
            __state,
            &raw mut (*(__obj as *mut EvaluateParams)).context_id,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EvaluateParamsDeserializerDescriptorClosure_5 {
    pub _empty: u8,
}

impl EvaluateParamsDeserializerDescriptorClosure_5 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraitsOptional::<optional<bool>>::deserialize(
            __state,
            &raw mut (*(__obj as *mut EvaluateParams)).disable_breaks,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EvaluateParamsDeserializerDescriptorClosure {
    pub _empty: u8,
}

impl EvaluateParamsDeserializerDescriptorClosure {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraitsString16::deserialize(__state, &raw mut (*(__obj as *mut EvaluateParams)).expression)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EvaluateParamsDeserializerDescriptorClosure_6 {
    pub _empty: u8,
}

impl EvaluateParamsDeserializerDescriptorClosure_6 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraitsOptional::<optional<bool>>::deserialize(
            __state,
            &raw mut (*(__obj as *mut EvaluateParams)).generate_preview,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EvaluateParamsDeserializerDescriptorClosure_7 {
    pub _empty: u8,
}

impl EvaluateParamsDeserializerDescriptorClosure_7 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraitsOptional::<optional<bool>>::deserialize(
            __state,
            &raw mut (*(__obj as *mut EvaluateParams)).include_command_line_api,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EvaluateParamsDeserializerDescriptorClosure_8 {
    pub _empty: u8,
}

impl EvaluateParamsDeserializerDescriptorClosure_8 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraits_2::deserialize(__state, &raw mut (*(__obj as *mut EvaluateParams)).object_group)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EvaluateParamsDeserializerDescriptorClosure_9 {
    pub _empty: u8,
}

impl EvaluateParamsDeserializerDescriptorClosure_9 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraitsOptional::<optional<bool>>::deserialize(
            __state,
            &raw mut (*(__obj as *mut EvaluateParams)).repl_mode,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EvaluateParamsDeserializerDescriptorClosure_10 {
    pub _empty: u8,
}

impl EvaluateParamsDeserializerDescriptorClosure_10 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraitsOptional::<optional<bool>>::deserialize(
            __state,
            &raw mut (*(__obj as *mut EvaluateParams)).return_by_value,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EvaluateParamsDeserializerDescriptorClosure_11 {
    pub _empty: u8,
}

impl EvaluateParamsDeserializerDescriptorClosure_11 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraitsUniquePtr::<UniquePtrSerializationOptions>::deserialize(
            __state,
            &raw mut (*(__obj as *mut EvaluateParams)).serialization_options,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EvaluateParamsDeserializerDescriptorClosure_12 {
    pub _empty: u8,
}

impl EvaluateParamsDeserializerDescriptorClosure_12 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraitsOptional::<optional<bool>>::deserialize(
            __state,
            &raw mut (*(__obj as *mut EvaluateParams)).silent,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EvaluateParamsDeserializerDescriptorClosure_13 {
    pub _empty: u8,
}

impl EvaluateParamsDeserializerDescriptorClosure_13 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraitsOptional::<optional<bool>>::deserialize(
            __state,
            &raw mut (*(__obj as *mut EvaluateParams)).throw_on_side_effect,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EvaluateParamsDeserializerDescriptorClosure_14 {
    pub _empty: u8,
}

impl EvaluateParamsDeserializerDescriptorClosure_14 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraitsOptional::<optional<f64>>::deserialize(
            __state,
            &raw mut (*(__obj as *mut EvaluateParams)).timeout,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EvaluateParamsDeserializerDescriptorClosure_15 {
    pub _empty: u8,
}

impl EvaluateParamsDeserializerDescriptorClosure_15 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraits_2::deserialize(__state, &raw mut (*(__obj as *mut EvaluateParams)).unique_context_id)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EvaluateParamsDeserializerDescriptorClosure_16 {
    pub _empty: u8,
}

impl EvaluateParamsDeserializerDescriptorClosure_16 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraitsOptional::<optional<bool>>::deserialize(
            __state,
            &raw mut (*(__obj as *mut EvaluateParams)).user_gesture,
        )
    }
}

pub static EVALUATE_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC: rt::Late<DeserializerDescriptor> = rt::Late::zeroed();

pub static EVALUATE_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl DomainDispatcherImpl {
    pub unsafe fn evaluate(this: *mut Self, dispatchable: *mut Dispatchable) {
        // Prepare input parameters.
        rt::local!(deserializer, DeserializerState);
        {
            rt::temp!(t, UniquePtrDeferredMessage);
            *t.p() = DeferredMessage::from_span(Dispatchable::params(dispatchable));
            let object = (*t.live()).arrow() as *const DeferredMessage;
            ((**(object as *const *const DeferredMessageVtable)).make_deserializer)(deserializer, object);
        }
        let _deserializer = rt::guard(deserializer);
        rt::object!(params = EvaluateParams::construct());
        if !DeserializableProtocolObject::<EvaluateParams>::deserialize_with_value(deserializer, params) {
            DomainDispatcher::report_invalid_params(this as *mut DomainDispatcher, dispatchable, deserializer);
            return;
        }
        {
            rt::temp!(t, optional_2<String16, OptionalMoveBaseString16>);
            rt::temp!(t_2, optional_2<String16, OptionalMoveBaseString16>);
            rt::temp!(t_3, UniquePtrWeakPtr);
            rt::temp!(t_4, UniquePtrEvaluateCallbackImpl);
            V8RuntimeAgentImpl::evaluate(
                (*this).m_backend as *mut V8RuntimeAgentImpl,
                &raw const (*params).expression,
                {
                    optional_2::<String16, OptionalMoveBaseString16>::construct_move_optional_move(
                        t.p(),
                        &raw mut (*params).object_group,
                    );
                    t.live()
                },
                (*params).include_command_line_api,
                (*params).silent,
                (*params).context_id,
                (*params).return_by_value,
                (*params).generate_preview,
                (*params).user_gesture,
                (*params).await_promise,
                (*params).throw_on_side_effect,
                (*params).timeout,
                (*params).disable_breaks,
                (*params).repl_mode,
                (*params).allow_unsafe_eval_blocked_by_csp,
                {
                    optional_2::<String16, OptionalMoveBaseString16>::construct_move_optional_move(
                        t_2.p(),
                        &raw mut (*params).unique_context_id,
                    );
                    t_2.live()
                },
                UniquePtrSerializationOptions::new_move(&raw mut (*params).serialization_options),
                UniquePtrEvaluateCallback::from_unique_ptr::<UniquePtrEvaluateCallbackImpl, EvaluateCallbackImpl>({
                    *t_3.p() = DomainDispatcher::weak_ptr(this as *mut DomainDispatcher);
                    *t_4.p() = make_unique_with_args_dispatchable::<EvaluateCallbackImpl>(t_3.live(), dispatchable);
                    t_4.live()
                }),
            );
        }
    }

    pub unsafe fn get_isolate_id(this: *mut Self, dispatchable: *mut Dispatchable) {
        // Prepare input parameters.
        // Declare output parameters.
        rt::object!(out_id = String16::construct());
        rt::scoped!(UniquePtrWeakPtr, weak = DomainDispatcher::weak_ptr(this as *mut DomainDispatcher));
        rt::local!(response, DispatchResponse);
        V8RuntimeAgentImpl::get_isolate_id(response, (*this).m_backend as *mut V8RuntimeAgentImpl, out_id);
        let _response = rt::guard(response);
        if DispatchResponse::is_fall_through(response) {
            Dispatchable::dispatch_fall_through(dispatchable, DispatchResponse::message(response));
            return;
        }
        if !WeakPtr::get(weak.arrow()).is_null() {
            rt::scoped!(UniquePtrSerializable, result = UniquePtrSerializable::new());
            if DispatchResponse::is_success(response) {
                rt::object!(serializer = ObjectSerializer::construct());
                ObjectSerializer::add_field::<*const String16, String16, ProtocolTypeTraitsString16>(
                    serializer,
                    make_span::<3>(rt::literal(b"id\0")),
                    out_id,
                );
                UniquePtrSerializable::assign_move::<(), ()>(
                    &raw mut result,
                    &mut rt::scoped(ObjectSerializer::finish(serializer)).0,
                );
            } else {
                UniquePtrSerializable::assign_move::<(), ()>(
                    &raw mut result,
                    &mut rt::scoped(Serializable::from(&mut rt::scoped(VectorWasmType::new()).0)).0,
                );
            }
            DomainDispatcher::send_response(
                WeakPtr::get(weak.arrow()),
                Dispatchable::call_id(dispatchable),
                response,
                UniquePtrSerializable::new_move(&raw mut result),
            );
        }
    }

    pub unsafe fn get_heap_usage(this: *mut Self, dispatchable: *mut Dispatchable) {
        // Prepare input parameters.
        // Declare output parameters.
        let mut out_used_size = 0.0f64;
        let mut out_total_size = 0.0f64;
        let mut out_embedder_heap_used_size = 0.0f64;
        let mut out_backing_storage_size = 0.0f64;
        rt::scoped!(UniquePtrWeakPtr, weak = DomainDispatcher::weak_ptr(this as *mut DomainDispatcher));
        rt::local!(response, DispatchResponse);
        V8RuntimeAgentImpl::get_heap_usage(
            response,
            (*this).m_backend as *mut V8RuntimeAgentImpl,
            &raw mut out_used_size,
            &raw mut out_total_size,
            &raw mut out_embedder_heap_used_size,
            &raw mut out_backing_storage_size,
        );
        let _response = rt::guard(response);
        if DispatchResponse::is_fall_through(response) {
            Dispatchable::dispatch_fall_through(dispatchable, DispatchResponse::message(response));
            return;
        }
        if !WeakPtr::get(weak.arrow()).is_null() {
            rt::scoped!(UniquePtrSerializable, result = UniquePtrSerializable::new());
            if DispatchResponse::is_success(response) {
                rt::object!(serializer = ObjectSerializer::construct());
                ObjectSerializer::add_field_2::<f64, ProtocolTypeTraitsF64>(
                    serializer,
                    make_span::<9>(rt::literal(b"usedSize\0")),
                    &raw const out_used_size,
                );
                ObjectSerializer::add_field_2::<f64, ProtocolTypeTraitsF64>(
                    serializer,
                    make_span::<10>(rt::literal(b"totalSize\0")),
                    &raw const out_total_size,
                );
                ObjectSerializer::add_field_2::<f64, ProtocolTypeTraitsF64>(
                    serializer,
                    make_span::<21>(rt::literal(b"embedderHeapUsedSize\0")),
                    &raw const out_embedder_heap_used_size,
                );
                ObjectSerializer::add_field_2::<f64, ProtocolTypeTraitsF64>(
                    serializer,
                    make_span::<19>(rt::literal(b"backingStorageSize\0")),
                    &raw const out_backing_storage_size,
                );
                UniquePtrSerializable::assign_move::<(), ()>(
                    &raw mut result,
                    &mut rt::scoped(ObjectSerializer::finish(serializer)).0,
                );
            } else {
                UniquePtrSerializable::assign_move::<(), ()>(
                    &raw mut result,
                    &mut rt::scoped(Serializable::from(&mut rt::scoped(VectorWasmType::new()).0)).0,
                );
            }
            DomainDispatcher::send_response(
                WeakPtr::get(weak.arrow()),
                Dispatchable::call_id(dispatchable),
                response,
                UniquePtrSerializable::new_move(&raw mut result),
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GetPropertiesParams {
    pub object_id: String16,
    pub own_properties: optional<bool>,
    pub accessor_properties_only: optional<bool>,
    pub generate_preview: optional<bool>,
    pub non_indexed_properties_only: optional<bool>,
}

impl GetPropertiesParams {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        String16::construct(&raw mut (*this).object_id);
        (*this).own_properties = optional::<bool>::new_bool();
        (*this).accessor_properties_only = optional::<bool>::new_bool();
        (*this).generate_preview = optional::<bool>::new_bool();
        (*this).non_indexed_properties_only = optional::<bool>::new_bool();
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { String16::destroy(&raw mut (*this).object_id); }
}

impl rt::Destroy for GetPropertiesParams {
    #[inline(always)]
    unsafe fn destroy(this: *mut GetPropertiesParams) { GetPropertiesParams::destroy(this) }
}

impl GetPropertiesParams {
    pub unsafe fn deserializer_descriptor() -> *const DeserializerDescriptor {
        if GET_PROPERTIES_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.begin() {
            DeserializerDescriptor::construct(
                GET_PROPERTIES_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC.start(),
                GET_PROPERTIES_PARAMS_DESERIALIZER_DESCRIPTOR_FIELDS.p() as *const DeserializerDescriptorField,
                size_of::<[DeserializerDescriptorField; 5]>() / size_of::<DeserializerDescriptorField>(),
            );
            GET_PROPERTIES_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.end();
        }
        GET_PROPERTIES_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC.p()
    }
}

impl Debugger::DeserializerDescriptor for GetPropertiesParams {
    #[inline(always)]
    unsafe fn deserializer_descriptor() -> *const DeserializerDescriptor {
        GetPropertiesParams::deserializer_descriptor()
    }
}

pub static GET_PROPERTIES_PARAMS_DESERIALIZER_DESCRIPTOR_FIELDS: rt::Const<[DeserializerDescriptorField; 5]> =
    rt::Const::new([
        DeserializerDescriptorField {
            name: span::<i8, *const i8> {
                __data: c"accessorPropertiesOnly".as_ptr(),
                __size: 22,
                _of: std::marker::PhantomData,
            },
            is_optional: true,
            deserializer: Some(GetPropertiesParamsDeserializerDescriptorClosure_2::__invoke),
        },
        DeserializerDescriptorField {
            name: span::<i8, *const i8> {
                __data: c"generatePreview".as_ptr(),
                __size: 15,
                _of: std::marker::PhantomData,
            },
            is_optional: true,
            deserializer: Some(GetPropertiesParamsDeserializerDescriptorClosure_3::__invoke),
        },
        DeserializerDescriptorField {
            name: span::<i8, *const i8> {
                __data: c"nonIndexedPropertiesOnly".as_ptr(),
                __size: 24,
                _of: std::marker::PhantomData,
            },
            is_optional: true,
            deserializer: Some(GetPropertiesParamsDeserializerDescriptorClosure_4::__invoke),
        },
        DeserializerDescriptorField {
            name: span::<i8, *const i8> { __data: c"objectId".as_ptr(), __size: 8, _of: std::marker::PhantomData },
            is_optional: false,
            deserializer: Some(GetPropertiesParamsDeserializerDescriptorClosure::__invoke),
        },
        DeserializerDescriptorField {
            name: span::<i8, *const i8> {
                __data: c"ownProperties".as_ptr(),
                __size: 13,
                _of: std::marker::PhantomData,
            },
            is_optional: true,
            deserializer: Some(GetPropertiesParamsDeserializerDescriptorClosure_5::__invoke),
        },
    ]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GetPropertiesParamsDeserializerDescriptorClosure_2 {
    pub _empty: u8,
}

impl GetPropertiesParamsDeserializerDescriptorClosure_2 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraitsOptional::<optional<bool>>::deserialize(
            __state,
            &raw mut (*(__obj as *mut GetPropertiesParams)).accessor_properties_only,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GetPropertiesParamsDeserializerDescriptorClosure_3 {
    pub _empty: u8,
}

impl GetPropertiesParamsDeserializerDescriptorClosure_3 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraitsOptional::<optional<bool>>::deserialize(
            __state,
            &raw mut (*(__obj as *mut GetPropertiesParams)).generate_preview,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GetPropertiesParamsDeserializerDescriptorClosure_4 {
    pub _empty: u8,
}

impl GetPropertiesParamsDeserializerDescriptorClosure_4 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraitsOptional::<optional<bool>>::deserialize(
            __state,
            &raw mut (*(__obj as *mut GetPropertiesParams)).non_indexed_properties_only,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GetPropertiesParamsDeserializerDescriptorClosure {
    pub _empty: u8,
}

impl GetPropertiesParamsDeserializerDescriptorClosure {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraitsString16::deserialize(__state, &raw mut (*(__obj as *mut GetPropertiesParams)).object_id)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GetPropertiesParamsDeserializerDescriptorClosure_5 {
    pub _empty: u8,
}

impl GetPropertiesParamsDeserializerDescriptorClosure_5 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraitsOptional::<optional<bool>>::deserialize(
            __state,
            &raw mut (*(__obj as *mut GetPropertiesParams)).own_properties,
        )
    }
}

pub static GET_PROPERTIES_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC: rt::Late<DeserializerDescriptor> = rt::Late::zeroed();

pub static GET_PROPERTIES_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl DomainDispatcherImpl {
    pub unsafe fn get_properties(this: *mut Self, dispatchable: *mut Dispatchable) {
        // Prepare input parameters.
        rt::local!(deserializer, DeserializerState);
        {
            rt::temp!(t, UniquePtrDeferredMessage);
            *t.p() = DeferredMessage::from_span(Dispatchable::params(dispatchable));
            let object = (*t.live()).arrow() as *const DeferredMessage;
            ((**(object as *const *const DeferredMessageVtable)).make_deserializer)(deserializer, object);
        }
        let _deserializer = rt::guard(deserializer);
        rt::object!(params = GetPropertiesParams::construct());
        if !DeserializableProtocolObject::<GetPropertiesParams>::deserialize_with_value(deserializer, params) {
            DomainDispatcher::report_invalid_params(this as *mut DomainDispatcher, dispatchable, deserializer);
            return;
        }
        // Declare output parameters.
        rt::scoped!(
            UniquePtrPropertyDescriptorUniquePtrVector,
            out_result = UniquePtrPropertyDescriptorUniquePtrVector::new()
        );
        rt::scoped!(
            UniquePtrInternalPropertyDescriptorUniquePtrVector,
            out_internal_properties = UniquePtrInternalPropertyDescriptorUniquePtrVector::new()
        );
        rt::scoped!(
            UniquePtrPrivatePropertyDescriptorUniquePtrVector,
            out_private_properties = UniquePtrPrivatePropertyDescriptorUniquePtrVector::new()
        );
        rt::scoped!(UniquePtrExceptionDetails, out_exception_details = UniquePtrExceptionDetails::new());
        rt::scoped!(UniquePtrWeakPtr, weak = DomainDispatcher::weak_ptr(this as *mut DomainDispatcher));
        rt::local!(response, DispatchResponse);
        V8RuntimeAgentImpl::get_properties(
            response,
            (*this).m_backend as *mut V8RuntimeAgentImpl,
            &raw const (*params).object_id,
            (*params).own_properties,
            (*params).accessor_properties_only,
            (*params).generate_preview,
            (*params).non_indexed_properties_only,
            &raw mut out_result,
            &raw mut out_internal_properties,
            &raw mut out_private_properties,
            &raw mut out_exception_details,
        );
        let _response = rt::guard(response);
        if DispatchResponse::is_fall_through(response) {
            Dispatchable::dispatch_fall_through(dispatchable, DispatchResponse::message(response));
            return;
        }
        if !WeakPtr::get(weak.arrow()).is_null() {
            rt::scoped!(UniquePtrSerializable, result = UniquePtrSerializable::new());
            if DispatchResponse::is_success(response) {
                rt::object!(serializer = ObjectSerializer::construct());
                ObjectSerializer::add_field::<
                    UniquePtrPropertyDescriptorUniquePtrVector,
                    VectorPropertyDescriptorUniquePtrAllocator,
                    ProtocolTypeTraitsVector<VectorPropertyDescriptorUniquePtrAllocator>,
                >(serializer, make_span::<7>(rt::literal(b"result\0")), out_result);
                ObjectSerializer::add_field::<
                    UniquePtrInternalPropertyDescriptorUniquePtrVector,
                    VectorInternalPropertyDescriptor,
                    ProtocolTypeTraitsVector<VectorInternalPropertyDescriptor>,
                >(
                    serializer, make_span::<19>(rt::literal(b"internalProperties\0")), out_internal_properties
                );
                ObjectSerializer::add_field::<
                    UniquePtrPrivatePropertyDescriptorUniquePtrVector,
                    VectorPrivatePropertyDescriptor,
                    ProtocolTypeTraitsVector<VectorPrivatePropertyDescriptor>,
                >(
                    serializer, make_span::<18>(rt::literal(b"privateProperties\0")), out_private_properties
                );
                ObjectSerializer::add_field::<
                    UniquePtrExceptionDetails,
                    ExceptionDetails,
                    protocol_core::ProtocolTypeTraits<ExceptionDetails>,
                >(
                    serializer, make_span::<17>(rt::literal(b"exceptionDetails\0")), out_exception_details
                );
                UniquePtrSerializable::assign_move::<(), ()>(
                    &raw mut result,
                    &mut rt::scoped(ObjectSerializer::finish(serializer)).0,
                );
            } else {
                UniquePtrSerializable::assign_move::<(), ()>(
                    &raw mut result,
                    &mut rt::scoped(Serializable::from(&mut rt::scoped(VectorWasmType::new()).0)).0,
                );
            }
            DomainDispatcher::send_response(
                WeakPtr::get(weak.arrow()),
                Dispatchable::call_id(dispatchable),
                response,
                UniquePtrSerializable::new_move(&raw mut result),
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GlobalLexicalScopeNamesParams {
    pub execution_context_id: optional<i32>,
}

impl GlobalLexicalScopeNamesParams {
    #[inline]
    pub unsafe fn new() -> Self { Self { execution_context_id: optional::<i32>::new_2() } }

    pub unsafe fn deserializer_descriptor() -> *const DeserializerDescriptor {
        if GLOBAL_LEXICAL_SCOPE_NAMES_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.begin() {
            DeserializerDescriptor::construct(
                GLOBAL_LEXICAL_SCOPE_NAMES_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC.start(),
                GLOBAL_LEXICAL_SCOPE_NAMES_PARAMS_DESERIALIZER_DESCRIPTOR_FIELDS.p()
                    as *const DeserializerDescriptorField,
                size_of::<[DeserializerDescriptorField; 1]>() / size_of::<DeserializerDescriptorField>(),
            );
            GLOBAL_LEXICAL_SCOPE_NAMES_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.end();
        }
        GLOBAL_LEXICAL_SCOPE_NAMES_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC.p()
    }
}

impl Debugger::DeserializerDescriptor for GlobalLexicalScopeNamesParams {
    #[inline(always)]
    unsafe fn deserializer_descriptor() -> *const DeserializerDescriptor {
        GlobalLexicalScopeNamesParams::deserializer_descriptor()
    }
}

pub static GLOBAL_LEXICAL_SCOPE_NAMES_PARAMS_DESERIALIZER_DESCRIPTOR_FIELDS: rt::Const<
    [DeserializerDescriptorField; 1],
> = rt::Const::new([DeserializerDescriptorField {
    name: span::<i8, *const i8> { __data: c"executionContextId".as_ptr(), __size: 18, _of: std::marker::PhantomData },
    is_optional: true,
    deserializer: Some(GlobalLexicalScopeNamesParamsDeserializerDescriptorClosure::__invoke),
}]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GlobalLexicalScopeNamesParamsDeserializerDescriptorClosure {
    pub _empty: u8,
}

impl GlobalLexicalScopeNamesParamsDeserializerDescriptorClosure {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraitsOptional::<optional<i32>>::deserialize(
            __state,
            &raw mut (*(__obj as *mut GlobalLexicalScopeNamesParams)).execution_context_id,
        )
    }
}

pub static GLOBAL_LEXICAL_SCOPE_NAMES_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC: rt::Late<DeserializerDescriptor> =
    rt::Late::zeroed();

pub static GLOBAL_LEXICAL_SCOPE_NAMES_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD: rt::StaticGuard =
    rt::StaticGuard::new();

impl DomainDispatcherImpl {
    pub unsafe fn global_lexical_scope_names(this: *mut Self, dispatchable: *mut Dispatchable) {
        // Prepare input parameters.
        rt::local!(deserializer, DeserializerState);
        {
            rt::temp!(t, UniquePtrDeferredMessage);
            *t.p() = DeferredMessage::from_span(Dispatchable::params(dispatchable));
            let object = (*t.live()).arrow() as *const DeferredMessage;
            ((**(object as *const *const DeferredMessageVtable)).make_deserializer)(deserializer, object);
        }
        let _deserializer = rt::guard(deserializer);
        let mut params = GlobalLexicalScopeNamesParams::new();
        if !DeserializableProtocolObject::<GlobalLexicalScopeNamesParams>::deserialize_with_value(
            deserializer,
            &raw mut params,
        ) {
            DomainDispatcher::report_invalid_params(this as *mut DomainDispatcher, dispatchable, deserializer);
            return;
        }
        // Declare output parameters.
        rt::scoped!(UniquePtrString16Vector, out_names = UniquePtrString16Vector::new());
        rt::scoped!(UniquePtrWeakPtr, weak = DomainDispatcher::weak_ptr(this as *mut DomainDispatcher));
        rt::local!(response, DispatchResponse);
        V8RuntimeAgentImpl::global_lexical_scope_names(
            response,
            (*this).m_backend as *mut V8RuntimeAgentImpl,
            params.execution_context_id,
            &raw mut out_names,
        );
        let _response = rt::guard(response);
        if DispatchResponse::is_fall_through(response) {
            Dispatchable::dispatch_fall_through(dispatchable, DispatchResponse::message(response));
            return;
        }
        if !WeakPtr::get(weak.arrow()).is_null() {
            rt::scoped!(UniquePtrSerializable, result = UniquePtrSerializable::new());
            if DispatchResponse::is_success(response) {
                rt::object!(serializer = ObjectSerializer::construct());
                ObjectSerializer::add_field::<
                    UniquePtrString16Vector,
                    VectorString16Allocator,
                    ProtocolTypeTraitsVector<VectorString16Allocator>,
                >(serializer, make_span::<6>(rt::literal(b"names\0")), out_names);
                UniquePtrSerializable::assign_move::<(), ()>(
                    &raw mut result,
                    &mut rt::scoped(ObjectSerializer::finish(serializer)).0,
                );
            } else {
                UniquePtrSerializable::assign_move::<(), ()>(
                    &raw mut result,
                    &mut rt::scoped(Serializable::from(&mut rt::scoped(VectorWasmType::new()).0)).0,
                );
            }
            DomainDispatcher::send_response(
                WeakPtr::get(weak.arrow()),
                Dispatchable::call_id(dispatchable),
                response,
                UniquePtrSerializable::new_move(&raw mut result),
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct QueryObjectsParams {
    pub prototype_object_id: String16,
    pub object_group: optional_2<String16, OptionalMoveBaseString16>,
}

impl QueryObjectsParams {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        String16::construct(&raw mut (*this).prototype_object_id);
        (*this).object_group = optional_2::<String16, OptionalMoveBaseString16>::new();
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        optional_2::<String16, OptionalMoveBaseString16>::destroy(&raw mut (*this).object_group);
        String16::destroy(&raw mut (*this).prototype_object_id);
    }
}

impl rt::Destroy for QueryObjectsParams {
    #[inline(always)]
    unsafe fn destroy(this: *mut QueryObjectsParams) { QueryObjectsParams::destroy(this) }
}

impl QueryObjectsParams {
    pub unsafe fn deserializer_descriptor() -> *const DeserializerDescriptor {
        if QUERY_OBJECTS_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.begin() {
            DeserializerDescriptor::construct(
                QUERY_OBJECTS_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC.start(),
                QUERY_OBJECTS_PARAMS_DESERIALIZER_DESCRIPTOR_FIELDS.p() as *const DeserializerDescriptorField,
                size_of::<[DeserializerDescriptorField; 2]>() / size_of::<DeserializerDescriptorField>(),
            );
            QUERY_OBJECTS_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.end();
        }
        QUERY_OBJECTS_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC.p()
    }
}

impl Debugger::DeserializerDescriptor for QueryObjectsParams {
    #[inline(always)]
    unsafe fn deserializer_descriptor() -> *const DeserializerDescriptor {
        QueryObjectsParams::deserializer_descriptor()
    }
}

pub static QUERY_OBJECTS_PARAMS_DESERIALIZER_DESCRIPTOR_FIELDS: rt::Const<[DeserializerDescriptorField; 2]> =
    rt::Const::new([
        DeserializerDescriptorField {
            name: span::<i8, *const i8> { __data: c"objectGroup".as_ptr(), __size: 11, _of: std::marker::PhantomData },
            is_optional: true,
            deserializer: Some(QueryObjectsParamsDeserializerDescriptorClosure_2::__invoke),
        },
        DeserializerDescriptorField {
            name: span::<i8, *const i8> {
                __data: c"prototypeObjectId".as_ptr(),
                __size: 17,
                _of: std::marker::PhantomData,
            },
            is_optional: false,
            deserializer: Some(QueryObjectsParamsDeserializerDescriptorClosure::__invoke),
        },
    ]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct QueryObjectsParamsDeserializerDescriptorClosure_2 {
    pub _empty: u8,
}

impl QueryObjectsParamsDeserializerDescriptorClosure_2 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraits_2::deserialize(__state, &raw mut (*(__obj as *mut QueryObjectsParams)).object_group)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct QueryObjectsParamsDeserializerDescriptorClosure {
    pub _empty: u8,
}

impl QueryObjectsParamsDeserializerDescriptorClosure {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraitsString16::deserialize(
            __state,
            &raw mut (*(__obj as *mut QueryObjectsParams)).prototype_object_id,
        )
    }
}

pub static QUERY_OBJECTS_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC: rt::Late<DeserializerDescriptor> = rt::Late::zeroed();

pub static QUERY_OBJECTS_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl DomainDispatcherImpl {
    pub unsafe fn query_objects(this: *mut Self, dispatchable: *mut Dispatchable) {
        // Prepare input parameters.
        rt::local!(deserializer, DeserializerState);
        {
            rt::temp!(t, UniquePtrDeferredMessage);
            *t.p() = DeferredMessage::from_span(Dispatchable::params(dispatchable));
            let object = (*t.live()).arrow() as *const DeferredMessage;
            ((**(object as *const *const DeferredMessageVtable)).make_deserializer)(deserializer, object);
        }
        let _deserializer = rt::guard(deserializer);
        rt::object!(params = QueryObjectsParams::construct());
        if !DeserializableProtocolObject::<QueryObjectsParams>::deserialize_with_value(deserializer, params) {
            DomainDispatcher::report_invalid_params(this as *mut DomainDispatcher, dispatchable, deserializer);
            return;
        }
        // Declare output parameters.
        rt::scoped!(UniquePtrRemoteObject_2, out_objects = UniquePtrRemoteObject_2::new());
        rt::scoped!(UniquePtrWeakPtr, weak = DomainDispatcher::weak_ptr(this as *mut DomainDispatcher));
        rt::local!(response, DispatchResponse);
        {
            rt::temp!(t, optional_2<String16, OptionalMoveBaseString16>);
            V8RuntimeAgentImpl::query_objects(
                response,
                (*this).m_backend as *mut V8RuntimeAgentImpl,
                &raw const (*params).prototype_object_id,
                {
                    optional_2::<String16, OptionalMoveBaseString16>::construct_move_optional_move(
                        t.p(),
                        &raw mut (*params).object_group,
                    );
                    t.live()
                },
                &raw mut out_objects,
            );
        }
        let _response = rt::guard(response);
        if DispatchResponse::is_fall_through(response) {
            Dispatchable::dispatch_fall_through(dispatchable, DispatchResponse::message(response));
            return;
        }
        if !WeakPtr::get(weak.arrow()).is_null() {
            rt::scoped!(UniquePtrSerializable, result = UniquePtrSerializable::new());
            if DispatchResponse::is_success(response) {
                rt::object!(serializer = ObjectSerializer::construct());
                ObjectSerializer::add_field::<
                    UniquePtrRemoteObject_2,
                    RemoteObject,
                    protocol_core::ProtocolTypeTraits<RemoteObject>,
                >(serializer, make_span::<8>(rt::literal(b"objects\0")), out_objects);
                UniquePtrSerializable::assign_move::<(), ()>(
                    &raw mut result,
                    &mut rt::scoped(ObjectSerializer::finish(serializer)).0,
                );
            } else {
                UniquePtrSerializable::assign_move::<(), ()>(
                    &raw mut result,
                    &mut rt::scoped(Serializable::from(&mut rt::scoped(VectorWasmType::new()).0)).0,
                );
            }
            DomainDispatcher::send_response(
                WeakPtr::get(weak.arrow()),
                Dispatchable::call_id(dispatchable),
                response,
                UniquePtrSerializable::new_move(&raw mut result),
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReleaseObjectParams {
    pub object_id: String16,
}

impl ReleaseObjectParams {
    #[inline]
    pub unsafe fn construct(this: *mut Self) { String16::construct(&raw mut (*this).object_id); }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { String16::destroy(&raw mut (*this).object_id); }
}

impl rt::Destroy for ReleaseObjectParams {
    #[inline(always)]
    unsafe fn destroy(this: *mut ReleaseObjectParams) { ReleaseObjectParams::destroy(this) }
}

impl ReleaseObjectParams {
    pub unsafe fn deserializer_descriptor() -> *const DeserializerDescriptor {
        if RELEASE_OBJECT_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.begin() {
            DeserializerDescriptor::construct(
                RELEASE_OBJECT_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC.start(),
                RELEASE_OBJECT_PARAMS_DESERIALIZER_DESCRIPTOR_FIELDS.p() as *const DeserializerDescriptorField,
                size_of::<[DeserializerDescriptorField; 1]>() / size_of::<DeserializerDescriptorField>(),
            );
            RELEASE_OBJECT_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.end();
        }
        RELEASE_OBJECT_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC.p()
    }
}

impl Debugger::DeserializerDescriptor for ReleaseObjectParams {
    #[inline(always)]
    unsafe fn deserializer_descriptor() -> *const DeserializerDescriptor {
        ReleaseObjectParams::deserializer_descriptor()
    }
}

pub static RELEASE_OBJECT_PARAMS_DESERIALIZER_DESCRIPTOR_FIELDS: rt::Const<[DeserializerDescriptorField; 1]> =
    rt::Const::new([DeserializerDescriptorField {
        name: span::<i8, *const i8> { __data: c"objectId".as_ptr(), __size: 8, _of: std::marker::PhantomData },
        is_optional: false,
        deserializer: Some(ReleaseObjectParamsDeserializerDescriptorClosure::__invoke),
    }]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReleaseObjectParamsDeserializerDescriptorClosure {
    pub _empty: u8,
}

impl ReleaseObjectParamsDeserializerDescriptorClosure {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraitsString16::deserialize(__state, &raw mut (*(__obj as *mut ReleaseObjectParams)).object_id)
    }
}

pub static RELEASE_OBJECT_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC: rt::Late<DeserializerDescriptor> = rt::Late::zeroed();

pub static RELEASE_OBJECT_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl DomainDispatcherImpl {
    pub unsafe fn release_object(this: *mut Self, dispatchable: *mut Dispatchable) {
        // Prepare input parameters.
        rt::local!(deserializer, DeserializerState);
        {
            rt::temp!(t, UniquePtrDeferredMessage);
            *t.p() = DeferredMessage::from_span(Dispatchable::params(dispatchable));
            let object = (*t.live()).arrow() as *const DeferredMessage;
            ((**(object as *const *const DeferredMessageVtable)).make_deserializer)(deserializer, object);
        }
        let _deserializer = rt::guard(deserializer);
        rt::object!(params = ReleaseObjectParams::construct());
        if !DeserializableProtocolObject::<ReleaseObjectParams>::deserialize_with_value(deserializer, params) {
            DomainDispatcher::report_invalid_params(this as *mut DomainDispatcher, dispatchable, deserializer);
            return;
        }
        rt::scoped!(UniquePtrWeakPtr, weak = DomainDispatcher::weak_ptr(this as *mut DomainDispatcher));
        rt::local!(response, DispatchResponse);
        V8RuntimeAgentImpl::release_object(
            response,
            (*this).m_backend as *mut V8RuntimeAgentImpl,
            &raw const (*params).object_id,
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
                UniquePtrSerializable::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>()),
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReleaseObjectGroupParams {
    pub object_group: String16,
}

impl ReleaseObjectGroupParams {
    #[inline]
    pub unsafe fn construct(this: *mut Self) { String16::construct(&raw mut (*this).object_group); }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { String16::destroy(&raw mut (*this).object_group); }
}

impl rt::Destroy for ReleaseObjectGroupParams {
    #[inline(always)]
    unsafe fn destroy(this: *mut ReleaseObjectGroupParams) { ReleaseObjectGroupParams::destroy(this) }
}

impl ReleaseObjectGroupParams {
    pub unsafe fn deserializer_descriptor() -> *const DeserializerDescriptor {
        if RELEASE_OBJECT_GROUP_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.begin() {
            DeserializerDescriptor::construct(
                RELEASE_OBJECT_GROUP_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC.start(),
                RELEASE_OBJECT_GROUP_PARAMS_DESERIALIZER_DESCRIPTOR_FIELDS.p() as *const DeserializerDescriptorField,
                size_of::<[DeserializerDescriptorField; 1]>() / size_of::<DeserializerDescriptorField>(),
            );
            RELEASE_OBJECT_GROUP_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.end();
        }
        RELEASE_OBJECT_GROUP_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC.p()
    }
}

impl Debugger::DeserializerDescriptor for ReleaseObjectGroupParams {
    #[inline(always)]
    unsafe fn deserializer_descriptor() -> *const DeserializerDescriptor {
        ReleaseObjectGroupParams::deserializer_descriptor()
    }
}

pub static RELEASE_OBJECT_GROUP_PARAMS_DESERIALIZER_DESCRIPTOR_FIELDS: rt::Const<[DeserializerDescriptorField; 1]> =
    rt::Const::new([DeserializerDescriptorField {
        name: span::<i8, *const i8> { __data: c"objectGroup".as_ptr(), __size: 11, _of: std::marker::PhantomData },
        is_optional: false,
        deserializer: Some(ReleaseObjectGroupParamsDeserializerDescriptorClosure::__invoke),
    }]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReleaseObjectGroupParamsDeserializerDescriptorClosure {
    pub _empty: u8,
}

impl ReleaseObjectGroupParamsDeserializerDescriptorClosure {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraitsString16::deserialize(
            __state,
            &raw mut (*(__obj as *mut ReleaseObjectGroupParams)).object_group,
        )
    }
}

pub static RELEASE_OBJECT_GROUP_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC: rt::Late<DeserializerDescriptor> =
    rt::Late::zeroed();

pub static RELEASE_OBJECT_GROUP_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl DomainDispatcherImpl {
    pub unsafe fn release_object_group(this: *mut Self, dispatchable: *mut Dispatchable) {
        // Prepare input parameters.
        rt::local!(deserializer, DeserializerState);
        {
            rt::temp!(t, UniquePtrDeferredMessage);
            *t.p() = DeferredMessage::from_span(Dispatchable::params(dispatchable));
            let object = (*t.live()).arrow() as *const DeferredMessage;
            ((**(object as *const *const DeferredMessageVtable)).make_deserializer)(deserializer, object);
        }
        let _deserializer = rt::guard(deserializer);
        rt::object!(params = ReleaseObjectGroupParams::construct());
        if !DeserializableProtocolObject::<ReleaseObjectGroupParams>::deserialize_with_value(deserializer, params) {
            DomainDispatcher::report_invalid_params(this as *mut DomainDispatcher, dispatchable, deserializer);
            return;
        }
        rt::scoped!(UniquePtrWeakPtr, weak = DomainDispatcher::weak_ptr(this as *mut DomainDispatcher));
        rt::local!(response, DispatchResponse);
        V8RuntimeAgentImpl::release_object_group(
            response,
            (*this).m_backend as *mut V8RuntimeAgentImpl,
            &raw const (*params).object_group,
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
                UniquePtrSerializable::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>()),
            );
        }
    }

    pub unsafe fn run_if_waiting_for_debugger(this: *mut Self, dispatchable: *mut Dispatchable) {
        // Prepare input parameters.

        rt::scoped!(UniquePtrWeakPtr, weak = DomainDispatcher::weak_ptr(this as *mut DomainDispatcher));
        rt::local!(response, DispatchResponse);
        V8RuntimeAgentImpl::run_if_waiting_for_debugger(response, (*this).m_backend as *mut V8RuntimeAgentImpl);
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
                UniquePtrSerializable::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>()),
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunScriptCallbackImpl {
    pub base_run_script_callback: RunScriptCallback,
    pub base_callback: DomainDispatcherCallback,
}

impl RunScriptCallbackImpl {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        DomainDispatcherCallback::destroy(&raw mut (*this).base_callback);
        RunScriptCallback::destroy(this as *mut RunScriptCallback);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, mut backend_impl: UniquePtrWeakPtr, dispatchable: *mut Dispatchable) {
        let _backend_impl = rt::guard(&raw mut backend_impl);
        *(this as *mut RunScriptCallback) = RunScriptCallback::new();
        DomainDispatcherCallback::construct(
            &raw mut (*this).base_callback,
            UniquePtrWeakPtr::new_move(&raw mut backend_impl),
            dispatchable,
        );
        (*this).base_run_script_callback.vptr =
            &raw const RUN_SCRIPT_CALLBACK_IMPL_VTABLE.0.0.slots as *const rt::Table;
        (*this).base_callback.vptr = &raw const RUN_SCRIPT_CALLBACK_IMPL_VTABLE.0.1.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn send_success(
        this: *mut Self,
        mut result: UniquePtrRemoteObject_2,
        mut exception_details: UniquePtrExceptionDetails,
    ) {
        let _result = rt::guard(&raw mut result);
        let _exception_details = rt::guard(&raw mut exception_details);
        rt::object!(serializer = ObjectSerializer::construct());
        ObjectSerializer::add_field::<
            UniquePtrRemoteObject_2,
            RemoteObject,
            protocol_core::ProtocolTypeTraits<RemoteObject>,
        >(serializer, make_span::<7>(rt::literal(b"result\0")), result);
        ObjectSerializer::add_field::<
            UniquePtrExceptionDetails,
            ExceptionDetails,
            protocol_core::ProtocolTypeTraits<ExceptionDetails>,
        >(serializer, make_span::<17>(rt::literal(b"exceptionDetails\0")), exception_details);
        {
            rt::temp!(t, DispatchResponse);
            DomainDispatcherCallback::send_if_active(
                &raw mut (*this).base_callback,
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
        DomainDispatcherCallback::fall_through_if_active(&raw mut (*this).base_callback);
    }

    #[inline]
    pub unsafe fn send_failure(this: *mut Self, response: *const DispatchResponse) {
        DomainDispatcherCallback::send_if_active(
            &raw mut (*this).base_callback,
            UniquePtrSerializable::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>()),
            response,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunScriptCallbackImplVtable {
    pub send_success: unsafe fn(*mut RunScriptCallbackImpl, usize, usize),
    pub send_failure: unsafe fn(*mut RunScriptCallbackImpl, *const DispatchResponse),
    pub fall_through: unsafe fn(*mut RunScriptCallbackImpl),
    pub destroy: unsafe fn(*mut RunScriptCallbackImpl),
    pub delete: unsafe fn(*mut RunScriptCallbackImpl),
}

pub static RUN_SCRIPT_CALLBACK_IMPL_VTABLE: rt::Const<(
    rt::VTable<RunScriptCallbackImplVtable>,
    rt::VTable<DomainDispatcherCallbackVtable>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: RunScriptCallbackImplVtable {
            send_success: |p0, p1, p2| unsafe {
                RunScriptCallbackImpl::send_success(p0, rt::same_bytes(p1), rt::same_bytes(p2))
            },
            send_failure: RunScriptCallbackImpl::send_failure,
            fall_through: RunScriptCallbackImpl::fall_through,
            destroy: RunScriptCallbackImpl::destroy,
            delete: |p0| unsafe {
                RunScriptCallbackImpl::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(RunScriptCallbackImpl, base_callback) as isize),
        type_info: std::ptr::null(),
        slots: DomainDispatcherCallbackVtable {
            destroy: |p0| unsafe {
                RunScriptCallbackImpl::destroy(
                    (p0 as *mut u8).sub(offset_of!(RunScriptCallbackImpl, base_callback)) as *mut RunScriptCallbackImpl
                )
            },
            delete: |p0| unsafe {
                RunScriptCallbackImpl::destroy(
                    (p0 as *mut u8).sub(offset_of!(RunScriptCallbackImpl, base_callback)) as *mut RunScriptCallbackImpl
                );
                rt::operator_delete(
                    (p0 as *mut u8).sub(offset_of!(RunScriptCallbackImpl, base_callback)) as *mut rt::c_void
                );
            },
        },
    },
));

impl HeapProfiler::Construct for RunScriptCallbackImpl {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, backend_impl: UniquePtrWeakPtr, dispatchable: *mut Dispatchable) {
        RunScriptCallbackImpl::construct(this, backend_impl, dispatchable)
    }
}

impl SendSuccess for RunScriptCallbackImpl {
    #[inline(always)]
    unsafe fn send_success(
        this: *mut Self,
        result: UniquePtrRemoteObject_2,
        exception_details: UniquePtrExceptionDetails,
    ) {
        RunScriptCallbackImpl::send_success(this, result, exception_details)
    }
}

impl SendFailure for RunScriptCallbackImpl {
    #[inline(always)]
    unsafe fn send_failure(this: *mut Self, response: *const DispatchResponse) {
        RunScriptCallbackImpl::send_failure(this, response)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunScriptParams {
    pub script_id: String16,
    pub execution_context_id: optional<i32>,
    pub object_group: optional_2<String16, OptionalMoveBaseString16>,
    pub silent: optional<bool>,
    pub include_command_line_api: optional<bool>,
    pub return_by_value: optional<bool>,
    pub generate_preview: optional<bool>,
    pub await_promise: optional<bool>,
}

impl RunScriptParams {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        String16::construct(&raw mut (*this).script_id);
        (*this).execution_context_id = optional::<i32>::new_2();
        (*this).object_group = optional_2::<String16, OptionalMoveBaseString16>::new();
        (*this).silent = optional::<bool>::new_bool();
        (*this).include_command_line_api = optional::<bool>::new_bool();
        (*this).return_by_value = optional::<bool>::new_bool();
        (*this).generate_preview = optional::<bool>::new_bool();
        (*this).await_promise = optional::<bool>::new_bool();
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        optional_2::<String16, OptionalMoveBaseString16>::destroy(&raw mut (*this).object_group);
        String16::destroy(&raw mut (*this).script_id);
    }
}

impl rt::Destroy for RunScriptParams {
    #[inline(always)]
    unsafe fn destroy(this: *mut RunScriptParams) { RunScriptParams::destroy(this) }
}

impl RunScriptParams {
    pub unsafe fn deserializer_descriptor() -> *const DeserializerDescriptor {
        if RUN_SCRIPT_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.begin() {
            DeserializerDescriptor::construct(
                RUN_SCRIPT_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC.start(),
                RUN_SCRIPT_PARAMS_DESERIALIZER_DESCRIPTOR_FIELDS.p() as *const DeserializerDescriptorField,
                size_of::<[DeserializerDescriptorField; 8]>() / size_of::<DeserializerDescriptorField>(),
            );
            RUN_SCRIPT_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.end();
        }
        RUN_SCRIPT_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC.p()
    }
}

impl Debugger::DeserializerDescriptor for RunScriptParams {
    #[inline(always)]
    unsafe fn deserializer_descriptor() -> *const DeserializerDescriptor { RunScriptParams::deserializer_descriptor() }
}

pub static RUN_SCRIPT_PARAMS_DESERIALIZER_DESCRIPTOR_FIELDS: rt::Const<[DeserializerDescriptorField; 8]> =
    rt::Const::new([
        DeserializerDescriptorField {
            name: span::<i8, *const i8> { __data: c"awaitPromise".as_ptr(), __size: 12, _of: std::marker::PhantomData },
            is_optional: true,
            deserializer: Some(RunScriptParamsDeserializerDescriptorClosure_2::__invoke),
        },
        DeserializerDescriptorField {
            name: span::<i8, *const i8> {
                __data: c"executionContextId".as_ptr(),
                __size: 18,
                _of: std::marker::PhantomData,
            },
            is_optional: true,
            deserializer: Some(RunScriptParamsDeserializerDescriptorClosure_3::__invoke),
        },
        DeserializerDescriptorField {
            name: span::<i8, *const i8> {
                __data: c"generatePreview".as_ptr(),
                __size: 15,
                _of: std::marker::PhantomData,
            },
            is_optional: true,
            deserializer: Some(RunScriptParamsDeserializerDescriptorClosure_4::__invoke),
        },
        DeserializerDescriptorField {
            name: span::<i8, *const i8> {
                __data: c"includeCommandLineAPI".as_ptr(),
                __size: 21,
                _of: std::marker::PhantomData,
            },
            is_optional: true,
            deserializer: Some(RunScriptParamsDeserializerDescriptorClosure_5::__invoke),
        },
        DeserializerDescriptorField {
            name: span::<i8, *const i8> { __data: c"objectGroup".as_ptr(), __size: 11, _of: std::marker::PhantomData },
            is_optional: true,
            deserializer: Some(RunScriptParamsDeserializerDescriptorClosure_6::__invoke),
        },
        DeserializerDescriptorField {
            name: span::<i8, *const i8> {
                __data: c"returnByValue".as_ptr(),
                __size: 13,
                _of: std::marker::PhantomData,
            },
            is_optional: true,
            deserializer: Some(RunScriptParamsDeserializerDescriptorClosure_7::__invoke),
        },
        DeserializerDescriptorField {
            name: span::<i8, *const i8> { __data: c"scriptId".as_ptr(), __size: 8, _of: std::marker::PhantomData },
            is_optional: false,
            deserializer: Some(RunScriptParamsDeserializerDescriptorClosure::__invoke),
        },
        DeserializerDescriptorField {
            name: span::<i8, *const i8> { __data: c"silent".as_ptr(), __size: 6, _of: std::marker::PhantomData },
            is_optional: true,
            deserializer: Some(RunScriptParamsDeserializerDescriptorClosure_8::__invoke),
        },
    ]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunScriptParamsDeserializerDescriptorClosure_2 {
    pub _empty: u8,
}

impl RunScriptParamsDeserializerDescriptorClosure_2 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraitsOptional::<optional<bool>>::deserialize(
            __state,
            &raw mut (*(__obj as *mut RunScriptParams)).await_promise,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunScriptParamsDeserializerDescriptorClosure_3 {
    pub _empty: u8,
}

impl RunScriptParamsDeserializerDescriptorClosure_3 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraitsOptional::<optional<i32>>::deserialize(
            __state,
            &raw mut (*(__obj as *mut RunScriptParams)).execution_context_id,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunScriptParamsDeserializerDescriptorClosure_4 {
    pub _empty: u8,
}

impl RunScriptParamsDeserializerDescriptorClosure_4 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraitsOptional::<optional<bool>>::deserialize(
            __state,
            &raw mut (*(__obj as *mut RunScriptParams)).generate_preview,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunScriptParamsDeserializerDescriptorClosure_5 {
    pub _empty: u8,
}

impl RunScriptParamsDeserializerDescriptorClosure_5 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraitsOptional::<optional<bool>>::deserialize(
            __state,
            &raw mut (*(__obj as *mut RunScriptParams)).include_command_line_api,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunScriptParamsDeserializerDescriptorClosure_6 {
    pub _empty: u8,
}

impl RunScriptParamsDeserializerDescriptorClosure_6 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraits_2::deserialize(__state, &raw mut (*(__obj as *mut RunScriptParams)).object_group)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunScriptParamsDeserializerDescriptorClosure_7 {
    pub _empty: u8,
}

impl RunScriptParamsDeserializerDescriptorClosure_7 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraitsOptional::<optional<bool>>::deserialize(
            __state,
            &raw mut (*(__obj as *mut RunScriptParams)).return_by_value,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunScriptParamsDeserializerDescriptorClosure {
    pub _empty: u8,
}

impl RunScriptParamsDeserializerDescriptorClosure {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraitsString16::deserialize(__state, &raw mut (*(__obj as *mut RunScriptParams)).script_id)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunScriptParamsDeserializerDescriptorClosure_8 {
    pub _empty: u8,
}

impl RunScriptParamsDeserializerDescriptorClosure_8 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraitsOptional::<optional<bool>>::deserialize(
            __state,
            &raw mut (*(__obj as *mut RunScriptParams)).silent,
        )
    }
}

pub static RUN_SCRIPT_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC: rt::Late<DeserializerDescriptor> = rt::Late::zeroed();

pub static RUN_SCRIPT_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl DomainDispatcherImpl {
    pub unsafe fn run_script(this: *mut Self, dispatchable: *mut Dispatchable) {
        // Prepare input parameters.
        rt::local!(deserializer, DeserializerState);
        {
            rt::temp!(t, UniquePtrDeferredMessage);
            *t.p() = DeferredMessage::from_span(Dispatchable::params(dispatchable));
            let object = (*t.live()).arrow() as *const DeferredMessage;
            ((**(object as *const *const DeferredMessageVtable)).make_deserializer)(deserializer, object);
        }
        let _deserializer = rt::guard(deserializer);
        rt::object!(params = RunScriptParams::construct());
        if !DeserializableProtocolObject::<RunScriptParams>::deserialize_with_value(deserializer, params) {
            DomainDispatcher::report_invalid_params(this as *mut DomainDispatcher, dispatchable, deserializer);
            return;
        }
        {
            rt::temp!(t, optional_2<String16, OptionalMoveBaseString16>);
            rt::temp!(t_2, UniquePtrWeakPtr);
            rt::temp!(t_3, UniquePtrRunScriptCallbackImpl);
            V8RuntimeAgentImpl::run_script(
                (*this).m_backend as *mut V8RuntimeAgentImpl,
                &raw const (*params).script_id,
                (*params).execution_context_id,
                {
                    optional_2::<String16, OptionalMoveBaseString16>::construct_move_optional_move(
                        t.p(),
                        &raw mut (*params).object_group,
                    );
                    t.live()
                },
                (*params).silent,
                (*params).include_command_line_api,
                (*params).return_by_value,
                (*params).generate_preview,
                (*params).await_promise,
                UniquePtrRunScriptCallback::from_unique_ptr::<UniquePtrRunScriptCallbackImpl, RunScriptCallbackImpl>({
                    *t_2.p() = DomainDispatcher::weak_ptr(this as *mut DomainDispatcher);
                    *t_3.p() = make_unique_with_args_dispatchable::<RunScriptCallbackImpl>(t_2.live(), dispatchable);
                    t_3.live()
                }),
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SetCustomObjectFormatterEnabledParams {
    pub enabled: bool,
}

impl SetCustomObjectFormatterEnabledParams {
    pub unsafe fn deserializer_descriptor() -> *const DeserializerDescriptor {
        if SET_CUSTOM_OBJECT_FORMATTER_ENABLED_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.begin() {
            DeserializerDescriptor::construct(
                SET_CUSTOM_OBJECT_FORMATTER_ENABLED_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC.start(),
                SET_CUSTOM_OBJECT_FORMATTER_ENABLED_PARAMS_DESERIALIZER_DESCRIPTOR_FIELDS.p()
                    as *const DeserializerDescriptorField,
                size_of::<[DeserializerDescriptorField; 1]>() / size_of::<DeserializerDescriptorField>(),
            );
            SET_CUSTOM_OBJECT_FORMATTER_ENABLED_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.end();
        }
        SET_CUSTOM_OBJECT_FORMATTER_ENABLED_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC.p()
    }
}

impl Debugger::DeserializerDescriptor for SetCustomObjectFormatterEnabledParams {
    #[inline(always)]
    unsafe fn deserializer_descriptor() -> *const DeserializerDescriptor {
        SetCustomObjectFormatterEnabledParams::deserializer_descriptor()
    }
}

pub static SET_CUSTOM_OBJECT_FORMATTER_ENABLED_PARAMS_DESERIALIZER_DESCRIPTOR_FIELDS: rt::Const<
    [DeserializerDescriptorField; 1],
> = rt::Const::new([DeserializerDescriptorField {
    name: span::<i8, *const i8> { __data: c"enabled".as_ptr(), __size: 7, _of: std::marker::PhantomData },
    is_optional: false,
    deserializer: Some(SetCustomObjectFormatterEnabledParamsDeserializerDescriptorClosure::__invoke),
}]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SetCustomObjectFormatterEnabledParamsDeserializerDescriptorClosure {
    pub _empty: u8,
}

impl SetCustomObjectFormatterEnabledParamsDeserializerDescriptorClosure {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraitsBool::deserialize(
            __state,
            &raw mut (*(__obj as *mut SetCustomObjectFormatterEnabledParams)).enabled,
        )
    }
}

pub static SET_CUSTOM_OBJECT_FORMATTER_ENABLED_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC: rt::Late<DeserializerDescriptor> =
    rt::Late::zeroed();

pub static SET_CUSTOM_OBJECT_FORMATTER_ENABLED_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD: rt::StaticGuard =
    rt::StaticGuard::new();

impl DomainDispatcherImpl {
    pub unsafe fn set_custom_object_formatter_enabled(this: *mut Self, dispatchable: *mut Dispatchable) {
        // Prepare input parameters.
        rt::local!(deserializer, DeserializerState);
        {
            rt::temp!(t, UniquePtrDeferredMessage);
            *t.p() = DeferredMessage::from_span(Dispatchable::params(dispatchable));
            let object = (*t.live()).arrow() as *const DeferredMessage;
            ((**(object as *const *const DeferredMessageVtable)).make_deserializer)(deserializer, object);
        }
        let _deserializer = rt::guard(deserializer);
        let mut params = rt::room!(SetCustomObjectFormatterEnabledParams);
        if !DeserializableProtocolObject::<SetCustomObjectFormatterEnabledParams>::deserialize_with_value(
            deserializer,
            &raw mut params,
        ) {
            DomainDispatcher::report_invalid_params(this as *mut DomainDispatcher, dispatchable, deserializer);
            return;
        }
        rt::scoped!(UniquePtrWeakPtr, weak = DomainDispatcher::weak_ptr(this as *mut DomainDispatcher));
        rt::local!(response, DispatchResponse);
        V8RuntimeAgentImpl::set_custom_object_formatter_enabled(
            response,
            (*this).m_backend as *mut V8RuntimeAgentImpl,
            params.enabled,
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
                UniquePtrSerializable::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>()),
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SetMaxCallStackSizeToCaptureParams {
    pub size: i32,
}

impl SetMaxCallStackSizeToCaptureParams {
    pub unsafe fn deserializer_descriptor() -> *const DeserializerDescriptor {
        if SET_MAX_CALL_STACK_SIZE_TO_CAPTURE_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.begin() {
            DeserializerDescriptor::construct(
                SET_MAX_CALL_STACK_SIZE_TO_CAPTURE_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC.start(),
                SET_MAX_CALL_STACK_SIZE_TO_CAPTURE_PARAMS_DESERIALIZER_DESCRIPTOR_FIELDS.p()
                    as *const DeserializerDescriptorField,
                size_of::<[DeserializerDescriptorField; 1]>() / size_of::<DeserializerDescriptorField>(),
            );
            SET_MAX_CALL_STACK_SIZE_TO_CAPTURE_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.end();
        }
        SET_MAX_CALL_STACK_SIZE_TO_CAPTURE_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC.p()
    }
}

impl Debugger::DeserializerDescriptor for SetMaxCallStackSizeToCaptureParams {
    #[inline(always)]
    unsafe fn deserializer_descriptor() -> *const DeserializerDescriptor {
        SetMaxCallStackSizeToCaptureParams::deserializer_descriptor()
    }
}

pub static SET_MAX_CALL_STACK_SIZE_TO_CAPTURE_PARAMS_DESERIALIZER_DESCRIPTOR_FIELDS: rt::Const<
    [DeserializerDescriptorField; 1],
> = rt::Const::new([DeserializerDescriptorField {
    name: span::<i8, *const i8> { __data: c"size".as_ptr(), __size: 4, _of: std::marker::PhantomData },
    is_optional: false,
    deserializer: Some(SetMaxCallStackSizeToCaptureParamsDeserializerDescriptorClosure::__invoke),
}]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SetMaxCallStackSizeToCaptureParamsDeserializerDescriptorClosure {
    pub _empty: u8,
}

impl SetMaxCallStackSizeToCaptureParamsDeserializerDescriptorClosure {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraitsI32::deserialize(__state, &raw mut (*(__obj as *mut SetMaxCallStackSizeToCaptureParams)).size)
    }
}

pub static SET_MAX_CALL_STACK_SIZE_TO_CAPTURE_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC: rt::Late<DeserializerDescriptor> =
    rt::Late::zeroed();

pub static SET_MAX_CALL_STACK_SIZE_TO_CAPTURE_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD: rt::StaticGuard =
    rt::StaticGuard::new();

impl DomainDispatcherImpl {
    pub unsafe fn set_max_call_stack_size_to_capture(this: *mut Self, dispatchable: *mut Dispatchable) {
        // Prepare input parameters.
        rt::local!(deserializer, DeserializerState);
        {
            rt::temp!(t, UniquePtrDeferredMessage);
            *t.p() = DeferredMessage::from_span(Dispatchable::params(dispatchable));
            let object = (*t.live()).arrow() as *const DeferredMessage;
            ((**(object as *const *const DeferredMessageVtable)).make_deserializer)(deserializer, object);
        }
        let _deserializer = rt::guard(deserializer);
        let mut params = rt::room!(SetMaxCallStackSizeToCaptureParams);
        if !DeserializableProtocolObject::<SetMaxCallStackSizeToCaptureParams>::deserialize_with_value(
            deserializer,
            &raw mut params,
        ) {
            DomainDispatcher::report_invalid_params(this as *mut DomainDispatcher, dispatchable, deserializer);
            return;
        }
        rt::scoped!(UniquePtrWeakPtr, weak = DomainDispatcher::weak_ptr(this as *mut DomainDispatcher));
        rt::local!(response, DispatchResponse);
        V8RuntimeAgentImpl::set_max_call_stack_size_to_capture(
            response,
            (*this).m_backend as *mut V8RuntimeAgentImpl,
            params.size,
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
                UniquePtrSerializable::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>()),
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TerminateExecutionCallbackImpl {
    pub base_terminate_execution_callback: TerminateExecutionCallback,
    pub base_callback: DomainDispatcherCallback,
}

impl TerminateExecutionCallbackImpl {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        DomainDispatcherCallback::destroy(&raw mut (*this).base_callback);
        TerminateExecutionCallback::destroy(this as *mut TerminateExecutionCallback);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, mut backend_impl: UniquePtrWeakPtr, dispatchable: *mut Dispatchable) {
        let _backend_impl = rt::guard(&raw mut backend_impl);
        *(this as *mut TerminateExecutionCallback) = TerminateExecutionCallback::new();
        DomainDispatcherCallback::construct(
            &raw mut (*this).base_callback,
            UniquePtrWeakPtr::new_move(&raw mut backend_impl),
            dispatchable,
        );
        (*this).base_terminate_execution_callback.vptr =
            &raw const TERMINATE_EXECUTION_CALLBACK_IMPL_VTABLE.0.0.slots as *const rt::Table;
        (*this).base_callback.vptr = &raw const TERMINATE_EXECUTION_CALLBACK_IMPL_VTABLE.0.1.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn send_success(this: *mut Self) {
        rt::object!(serializer = ObjectSerializer::construct());
        {
            rt::temp!(t, DispatchResponse);
            DomainDispatcherCallback::send_if_active(
                &raw mut (*this).base_callback,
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
        DomainDispatcherCallback::fall_through_if_active(&raw mut (*this).base_callback);
    }

    #[inline]
    pub unsafe fn send_failure(this: *mut Self, response: *const DispatchResponse) {
        DomainDispatcherCallback::send_if_active(
            &raw mut (*this).base_callback,
            UniquePtrSerializable::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>()),
            response,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TerminateExecutionCallbackImplVtable {
    pub send_success: unsafe fn(*mut TerminateExecutionCallbackImpl),
    pub send_failure: unsafe fn(*mut TerminateExecutionCallbackImpl, *const DispatchResponse),
    pub fall_through: unsafe fn(*mut TerminateExecutionCallbackImpl),
    pub destroy: unsafe fn(*mut TerminateExecutionCallbackImpl),
    pub delete: unsafe fn(*mut TerminateExecutionCallbackImpl),
}

pub static TERMINATE_EXECUTION_CALLBACK_IMPL_VTABLE: rt::Const<(
    rt::VTable<TerminateExecutionCallbackImplVtable>,
    rt::VTable<DomainDispatcherCallbackVtable>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TerminateExecutionCallbackImplVtable {
            send_success: TerminateExecutionCallbackImpl::send_success,
            send_failure: TerminateExecutionCallbackImpl::send_failure,
            fall_through: TerminateExecutionCallbackImpl::fall_through,
            destroy: TerminateExecutionCallbackImpl::destroy,
            delete: |p0| unsafe {
                TerminateExecutionCallbackImpl::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(TerminateExecutionCallbackImpl, base_callback) as isize),
        type_info: std::ptr::null(),
        slots: DomainDispatcherCallbackVtable {
            destroy: |p0| unsafe {
                TerminateExecutionCallbackImpl::destroy(
                    (p0 as *mut u8).sub(offset_of!(TerminateExecutionCallbackImpl, base_callback))
                        as *mut TerminateExecutionCallbackImpl,
                )
            },
            delete: |p0| unsafe {
                TerminateExecutionCallbackImpl::destroy(
                    (p0 as *mut u8).sub(offset_of!(TerminateExecutionCallbackImpl, base_callback))
                        as *mut TerminateExecutionCallbackImpl,
                );
                rt::operator_delete(
                    (p0 as *mut u8).sub(offset_of!(TerminateExecutionCallbackImpl, base_callback)) as *mut rt::c_void
                );
            },
        },
    },
));

impl HeapProfiler::Construct for TerminateExecutionCallbackImpl {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, backend_impl: UniquePtrWeakPtr, dispatchable: *mut Dispatchable) {
        TerminateExecutionCallbackImpl::construct(this, backend_impl, dispatchable)
    }
}

impl DomainDispatcherImpl {
    pub unsafe fn terminate_execution(this: *mut Self, dispatchable: *mut Dispatchable) {
        // Prepare input parameters.

        V8RuntimeAgentImpl::terminate_execution(
            (*this).m_backend as *mut V8RuntimeAgentImpl,
            UniquePtrTerminateExecutionCallback::from_unique_ptr::<
                UniquePtrTerminateExecutionCallbackImpl,
                TerminateExecutionCallbackImpl,
            >(
                &mut rt::scoped(make_unique_with_args_dispatchable::<TerminateExecutionCallbackImpl>(
                    &mut rt::scoped(DomainDispatcher::weak_ptr(this as *mut DomainDispatcher)).0,
                    dispatchable,
                ))
                .0,
            ),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AddBindingParams {
    pub name: String16,
    pub execution_context_id: optional<i32>,
    pub execution_context_name: optional_2<String16, OptionalMoveBaseString16>,
}

impl AddBindingParams {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        String16::construct(&raw mut (*this).name);
        (*this).execution_context_id = optional::<i32>::new_2();
        (*this).execution_context_name = optional_2::<String16, OptionalMoveBaseString16>::new();
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        optional_2::<String16, OptionalMoveBaseString16>::destroy(&raw mut (*this).execution_context_name);
        String16::destroy(&raw mut (*this).name);
    }
}

impl rt::Destroy for AddBindingParams {
    #[inline(always)]
    unsafe fn destroy(this: *mut AddBindingParams) { AddBindingParams::destroy(this) }
}

impl AddBindingParams {
    pub unsafe fn deserializer_descriptor() -> *const DeserializerDescriptor {
        if ADD_BINDING_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.begin() {
            DeserializerDescriptor::construct(
                ADD_BINDING_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC.start(),
                ADD_BINDING_PARAMS_DESERIALIZER_DESCRIPTOR_FIELDS.p() as *const DeserializerDescriptorField,
                size_of::<[DeserializerDescriptorField; 3]>() / size_of::<DeserializerDescriptorField>(),
            );
            ADD_BINDING_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.end();
        }
        ADD_BINDING_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC.p()
    }
}

impl Debugger::DeserializerDescriptor for AddBindingParams {
    #[inline(always)]
    unsafe fn deserializer_descriptor() -> *const DeserializerDescriptor { AddBindingParams::deserializer_descriptor() }
}

pub static ADD_BINDING_PARAMS_DESERIALIZER_DESCRIPTOR_FIELDS: rt::Const<[DeserializerDescriptorField; 3]> =
    rt::Const::new([
        DeserializerDescriptorField {
            name: span::<i8, *const i8> {
                __data: c"executionContextId".as_ptr(),
                __size: 18,
                _of: std::marker::PhantomData,
            },
            is_optional: true,
            deserializer: Some(AddBindingParamsDeserializerDescriptorClosure_2::__invoke),
        },
        DeserializerDescriptorField {
            name: span::<i8, *const i8> {
                __data: c"executionContextName".as_ptr(),
                __size: 20,
                _of: std::marker::PhantomData,
            },
            is_optional: true,
            deserializer: Some(AddBindingParamsDeserializerDescriptorClosure_3::__invoke),
        },
        DeserializerDescriptorField {
            name: span::<i8, *const i8> { __data: c"name".as_ptr(), __size: 4, _of: std::marker::PhantomData },
            is_optional: false,
            deserializer: Some(AddBindingParamsDeserializerDescriptorClosure::__invoke),
        },
    ]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AddBindingParamsDeserializerDescriptorClosure_2 {
    pub _empty: u8,
}

impl AddBindingParamsDeserializerDescriptorClosure_2 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraitsOptional::<optional<i32>>::deserialize(
            __state,
            &raw mut (*(__obj as *mut AddBindingParams)).execution_context_id,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AddBindingParamsDeserializerDescriptorClosure_3 {
    pub _empty: u8,
}

impl AddBindingParamsDeserializerDescriptorClosure_3 {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraits_2::deserialize(__state, &raw mut (*(__obj as *mut AddBindingParams)).execution_context_name)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AddBindingParamsDeserializerDescriptorClosure {
    pub _empty: u8,
}

impl AddBindingParamsDeserializerDescriptorClosure {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraitsString16::deserialize(__state, &raw mut (*(__obj as *mut AddBindingParams)).name)
    }
}

pub static ADD_BINDING_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC: rt::Late<DeserializerDescriptor> = rt::Late::zeroed();

pub static ADD_BINDING_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl DomainDispatcherImpl {
    pub unsafe fn add_binding(this: *mut Self, dispatchable: *mut Dispatchable) {
        // Prepare input parameters.
        rt::local!(deserializer, DeserializerState);
        {
            rt::temp!(t, UniquePtrDeferredMessage);
            *t.p() = DeferredMessage::from_span(Dispatchable::params(dispatchable));
            let object = (*t.live()).arrow() as *const DeferredMessage;
            ((**(object as *const *const DeferredMessageVtable)).make_deserializer)(deserializer, object);
        }
        let _deserializer = rt::guard(deserializer);
        rt::object!(params = AddBindingParams::construct());
        if !DeserializableProtocolObject::<AddBindingParams>::deserialize_with_value(deserializer, params) {
            DomainDispatcher::report_invalid_params(this as *mut DomainDispatcher, dispatchable, deserializer);
            return;
        }
        rt::scoped!(UniquePtrWeakPtr, weak = DomainDispatcher::weak_ptr(this as *mut DomainDispatcher));
        rt::local!(response, DispatchResponse);
        {
            rt::temp!(t, optional_2<String16, OptionalMoveBaseString16>);
            V8RuntimeAgentImpl::add_binding_string16(
                response,
                (*this).m_backend as *mut V8RuntimeAgentImpl,
                &raw const (*params).name,
                (*params).execution_context_id,
                {
                    optional_2::<String16, OptionalMoveBaseString16>::construct_move_optional_move(
                        t.p(),
                        &raw mut (*params).execution_context_name,
                    );
                    t.live()
                },
            );
        }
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
                UniquePtrSerializable::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>()),
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RemoveBindingParams {
    pub name: String16,
}

impl RemoveBindingParams {
    #[inline]
    pub unsafe fn construct(this: *mut Self) { String16::construct(&raw mut (*this).name); }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { String16::destroy(&raw mut (*this).name); }
}

impl rt::Destroy for RemoveBindingParams {
    #[inline(always)]
    unsafe fn destroy(this: *mut RemoveBindingParams) { RemoveBindingParams::destroy(this) }
}

impl RemoveBindingParams {
    pub unsafe fn deserializer_descriptor() -> *const DeserializerDescriptor {
        if REMOVE_BINDING_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.begin() {
            DeserializerDescriptor::construct(
                REMOVE_BINDING_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC.start(),
                REMOVE_BINDING_PARAMS_DESERIALIZER_DESCRIPTOR_FIELDS.p() as *const DeserializerDescriptorField,
                size_of::<[DeserializerDescriptorField; 1]>() / size_of::<DeserializerDescriptorField>(),
            );
            REMOVE_BINDING_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.end();
        }
        REMOVE_BINDING_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC.p()
    }
}

impl Debugger::DeserializerDescriptor for RemoveBindingParams {
    #[inline(always)]
    unsafe fn deserializer_descriptor() -> *const DeserializerDescriptor {
        RemoveBindingParams::deserializer_descriptor()
    }
}

pub static REMOVE_BINDING_PARAMS_DESERIALIZER_DESCRIPTOR_FIELDS: rt::Const<[DeserializerDescriptorField; 1]> =
    rt::Const::new([DeserializerDescriptorField {
        name: span::<i8, *const i8> { __data: c"name".as_ptr(), __size: 4, _of: std::marker::PhantomData },
        is_optional: false,
        deserializer: Some(RemoveBindingParamsDeserializerDescriptorClosure::__invoke),
    }]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RemoveBindingParamsDeserializerDescriptorClosure {
    pub _empty: u8,
}

impl RemoveBindingParamsDeserializerDescriptorClosure {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraitsString16::deserialize(__state, &raw mut (*(__obj as *mut RemoveBindingParams)).name)
    }
}

pub static REMOVE_BINDING_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC: rt::Late<DeserializerDescriptor> = rt::Late::zeroed();

pub static REMOVE_BINDING_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl DomainDispatcherImpl {
    pub unsafe fn remove_binding(this: *mut Self, dispatchable: *mut Dispatchable) {
        // Prepare input parameters.
        rt::local!(deserializer, DeserializerState);
        {
            rt::temp!(t, UniquePtrDeferredMessage);
            *t.p() = DeferredMessage::from_span(Dispatchable::params(dispatchable));
            let object = (*t.live()).arrow() as *const DeferredMessage;
            ((**(object as *const *const DeferredMessageVtable)).make_deserializer)(deserializer, object);
        }
        let _deserializer = rt::guard(deserializer);
        rt::object!(params = RemoveBindingParams::construct());
        if !DeserializableProtocolObject::<RemoveBindingParams>::deserialize_with_value(deserializer, params) {
            DomainDispatcher::report_invalid_params(this as *mut DomainDispatcher, dispatchable, deserializer);
            return;
        }
        rt::scoped!(UniquePtrWeakPtr, weak = DomainDispatcher::weak_ptr(this as *mut DomainDispatcher));
        rt::local!(response, DispatchResponse);
        V8RuntimeAgentImpl::remove_binding(
            response,
            (*this).m_backend as *mut V8RuntimeAgentImpl,
            &raw const (*params).name,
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
                UniquePtrSerializable::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>()),
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GetExceptionDetailsParams {
    pub error_object_id: String16,
}

impl GetExceptionDetailsParams {
    #[inline]
    pub unsafe fn construct(this: *mut Self) { String16::construct(&raw mut (*this).error_object_id); }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { String16::destroy(&raw mut (*this).error_object_id); }
}

impl rt::Destroy for GetExceptionDetailsParams {
    #[inline(always)]
    unsafe fn destroy(this: *mut GetExceptionDetailsParams) { GetExceptionDetailsParams::destroy(this) }
}

impl GetExceptionDetailsParams {
    pub unsafe fn deserializer_descriptor() -> *const DeserializerDescriptor {
        if GET_EXCEPTION_DETAILS_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.begin() {
            DeserializerDescriptor::construct(
                GET_EXCEPTION_DETAILS_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC.start(),
                GET_EXCEPTION_DETAILS_PARAMS_DESERIALIZER_DESCRIPTOR_FIELDS.p() as *const DeserializerDescriptorField,
                size_of::<[DeserializerDescriptorField; 1]>() / size_of::<DeserializerDescriptorField>(),
            );
            GET_EXCEPTION_DETAILS_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.end();
        }
        GET_EXCEPTION_DETAILS_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC.p()
    }
}

impl Debugger::DeserializerDescriptor for GetExceptionDetailsParams {
    #[inline(always)]
    unsafe fn deserializer_descriptor() -> *const DeserializerDescriptor {
        GetExceptionDetailsParams::deserializer_descriptor()
    }
}

pub static GET_EXCEPTION_DETAILS_PARAMS_DESERIALIZER_DESCRIPTOR_FIELDS: rt::Const<[DeserializerDescriptorField; 1]> =
    rt::Const::new([DeserializerDescriptorField {
        name: span::<i8, *const i8> { __data: c"errorObjectId".as_ptr(), __size: 13, _of: std::marker::PhantomData },
        is_optional: false,
        deserializer: Some(GetExceptionDetailsParamsDeserializerDescriptorClosure::__invoke),
    }]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GetExceptionDetailsParamsDeserializerDescriptorClosure {
    pub _empty: u8,
}

impl GetExceptionDetailsParamsDeserializerDescriptorClosure {
    #[inline]
    pub unsafe fn __invoke(__state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        Self::call(std::ptr::null::<Self>(), __state, __obj)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __state: *mut DeserializerState, __obj: *mut rt::c_void) -> bool {
        ProtocolTypeTraitsString16::deserialize(
            __state,
            &raw mut (*(__obj as *mut GetExceptionDetailsParams)).error_object_id,
        )
    }
}

pub static GET_EXCEPTION_DETAILS_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC: rt::Late<DeserializerDescriptor> =
    rt::Late::zeroed();

pub static GET_EXCEPTION_DETAILS_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl DomainDispatcherImpl {
    pub unsafe fn get_exception_details(this: *mut Self, dispatchable: *mut Dispatchable) {
        // Prepare input parameters.
        rt::local!(deserializer, DeserializerState);
        {
            rt::temp!(t, UniquePtrDeferredMessage);
            *t.p() = DeferredMessage::from_span(Dispatchable::params(dispatchable));
            let object = (*t.live()).arrow() as *const DeferredMessage;
            ((**(object as *const *const DeferredMessageVtable)).make_deserializer)(deserializer, object);
        }
        let _deserializer = rt::guard(deserializer);
        rt::object!(params = GetExceptionDetailsParams::construct());
        if !DeserializableProtocolObject::<GetExceptionDetailsParams>::deserialize_with_value(deserializer, params) {
            DomainDispatcher::report_invalid_params(this as *mut DomainDispatcher, dispatchable, deserializer);
            return;
        }
        // Declare output parameters.
        rt::scoped!(UniquePtrExceptionDetails, out_exception_details = UniquePtrExceptionDetails::new());
        rt::scoped!(UniquePtrWeakPtr, weak = DomainDispatcher::weak_ptr(this as *mut DomainDispatcher));
        rt::local!(response, DispatchResponse);
        V8RuntimeAgentImpl::get_exception_details(
            response,
            (*this).m_backend as *mut V8RuntimeAgentImpl,
            &raw const (*params).error_object_id,
            &raw mut out_exception_details,
        );
        let _response = rt::guard(response);
        if DispatchResponse::is_fall_through(response) {
            Dispatchable::dispatch_fall_through(dispatchable, DispatchResponse::message(response));
            return;
        }
        if !WeakPtr::get(weak.arrow()).is_null() {
            rt::scoped!(UniquePtrSerializable, result = UniquePtrSerializable::new());
            if DispatchResponse::is_success(response) {
                rt::object!(serializer = ObjectSerializer::construct());
                ObjectSerializer::add_field::<
                    UniquePtrExceptionDetails,
                    ExceptionDetails,
                    protocol_core::ProtocolTypeTraits<ExceptionDetails>,
                >(
                    serializer, make_span::<17>(rt::literal(b"exceptionDetails\0")), out_exception_details
                );
                UniquePtrSerializable::assign_move::<(), ()>(
                    &raw mut result,
                    &mut rt::scoped(ObjectSerializer::finish(serializer)).0,
                );
            } else {
                UniquePtrSerializable::assign_move::<(), ()>(
                    &raw mut result,
                    &mut rt::scoped(Serializable::from(&mut rt::scoped(VectorWasmType::new()).0)).0,
                );
            }
            DomainDispatcher::send_response(
                WeakPtr::get(weak.arrow()),
                Dispatchable::call_id(dispatchable),
                response,
                UniquePtrSerializable::new_move(&raw mut result),
            );
        }
    }
}

/// This helper method (with a static map of redirects) is used from Dispatcher::wire
/// immediately below.
pub unsafe fn sorted_redirects() -> *const VectorU8SpanPairAllocatorU8 {
    if SORTED_REDIRECTS_REDIRECTS_GUARD.begin() {
        *SORTED_REDIRECTS_REDIRECTS.p() = SortedRedirectsClosure::call(&SortedRedirectsClosure { _empty: 0 });
        SORTED_REDIRECTS_REDIRECTS_GUARD.end();
    }
    *SORTED_REDIRECTS_REDIRECTS.p()
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SortedRedirectsClosure {
    pub _empty: u8,
}

pub static SORTED_REDIRECTS_REDIRECTS: rt::Global<*mut VectorU8SpanPairAllocatorU8> = rt::Global::zeroed();

pub static SORTED_REDIRECTS_REDIRECTS_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl SortedRedirectsClosure {
    #[inline]
    pub unsafe fn call(this: *const Self) -> *mut VectorU8SpanPairAllocatorU8 {
        let redirects = rt::operator_new(size_of::<VectorU8SpanPairAllocatorU8>()) as *mut VectorU8SpanPairAllocatorU8;
        VectorU8SpanPairAllocatorU8::construct_from_initializer_list_initializer_list_4(
            redirects,
            initializer_list::<PairU8SpanU8> {
                __begin: &[PairU8SpanU8::with_u1(
                    span_from(c"Runtime.setAsyncCallStackDepth".as_ptr()),
                    span_from(c"Debugger.setAsyncCallStackDepth".as_ptr()),
                )] as *const [PairU8SpanU8; 1] as *const PairU8SpanU8,
                __size: 1,
            },
        );
        redirects
    }
}

impl Dispatcher {
    pub unsafe fn wire(uber: *mut UberDispatcher, backend: *mut Backend) {
        rt::scoped!(
            UniquePtrDomainDispatcherImpl_5,
            dispatcher =
                make_unique_frontend_channel::<Backend, DomainDispatcherImpl>(UberDispatcher::channel(uber), backend)
        );
        UberDispatcher::wire_backend(
            uber,
            span_from(c"Runtime".as_ptr()),
            sorted_redirects(),
            UniquePtrDomainDispatcher::from_unique_ptr::<UniquePtrDomainDispatcherImpl_5, DomainDispatcherImpl>(
                &raw mut dispatcher,
            ),
        );
    }
}
