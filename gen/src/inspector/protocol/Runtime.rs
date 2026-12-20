// Copyright 2016 The Chromium Authors
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From gen/src/inspector/protocol/Runtime.cpp, gen/src/inspector/protocol/Runtime.h

use crate::gen_::include::inspector::Runtime;
use crate::gen_::src::inspector::protocol::Protocol::{
    DictionaryValue, ProtocolTypeTraits, ProtocolTypeTraitsDictionaryValue, ProtocolTypeTraitsValue, Value,
};
use crate::lib::initializer_list::{InitializerListU8, initializer_list};
use crate::lib::memory::{
    ConstructWithBackendImpl, ConstructWithFrontendChannel, Delete, UniquePtrString16Vector, allocator, default_delete,
    make_unique_frontend_channel, make_unique_with_args_dispatchable, unique_ptr,
};
use crate::lib::optional::{OptionalString16, optional};
use crate::lib::span::span;
use crate::lib::utility::{PairU8SpanU8, pair};
use crate::lib::vector::{
    VectorCallArgument, VectorCallFrame_2, VectorEntryPreview, VectorInternalPropertyDescriptor,
    VectorPrivatePropertyDescriptor, VectorPropertyDescriptor, VectorPropertyPreview, VectorRemoteObject, VectorU8Pair,
    vector,
};
use crate::src::inspector::string_16::String16;
use crate::src::inspector::string_util::ProtocolTypeTraitsString16;
use crate::src::inspector::v8_runtime_agent_impl::{SendFailure, SendSuccess, V8RuntimeAgentImpl};
use crate::third_party::inspector_protocol::crdtp::protocol_core;
use crate::third_party::inspector_protocol::crdtp::cbor::encode_indefinite_length_map_start;
use crate::third_party::inspector_protocol::crdtp::dispatch::{
    DispatchResponse, Dispatchable, DomainDispatcher, DomainDispatcherCallback, DomainDispatcherCallbackVtable,
    UberDispatcher, WeakPtr, create_notification,
};
use crate::third_party::inspector_protocol::crdtp::find_by_first::find_by_first_with_default_value_member_5;
use crate::third_party::inspector_protocol::crdtp::frontend_channel::FrontendChannel;
use crate::third_party::inspector_protocol::crdtp::protocol_core::{
    AppendSerialized, Construct, ContainerSerializer, DeferredMessage, DeserializableProtocolObject,
    DeserializerDescriptor, DeserializerDescriptorField, DeserializerDescriptor_2, DeserializerState, New,
    ObjectSerializer, ProtocolObject, ProtocolTypeTraitsBool, ProtocolTypeTraitsF64, ProtocolTypeTraitsI32,
    ProtocolTypeTraitsOptional, ProtocolTypeTraitsUniquePtr, ProtocolTypeTraitsUniquePtrVectorUniquePtr,
    ProtocolTypeTraitsVector, v8_crdtp_serialize_field,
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
    pub m_additional_parameters: unique_ptr<DictionaryValue, default_delete<DictionaryValue>>,
}

impl SerializationOptions {
    #[inline]
    pub unsafe fn get_serialization(ret: *mut String16, this: *mut Self) {
        *ret = String16::new_copy(&raw const (*this).m_serialization);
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
    pub append_serialized: unsafe fn(*const SerializationOptions, *mut vector<u8, allocator<u8>>),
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
    pub m_value: unique_ptr<Value, default_delete<Value>>,
    pub m_object_id: OptionalString16,
    pub m_weak_local_object_reference: optional<i32>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeepSerializedValueBuilder<const STATE: i32> {
    pub m_result: unique_ptr<DeepSerializedValue, default_delete<DeepSerializedValue>>,
}

impl DeepSerializedValueBuilder<2> {
    #[inline]
    pub unsafe fn build(this: *mut Self) -> unique_ptr<DeepSerializedValue, default_delete<DeepSerializedValue>> {
        unique_ptr::<DeepSerializedValue, default_delete<DeepSerializedValue>>::new_move(&raw mut (*this).m_result)
    }
}

impl DeepSerializedValueBuilder<0> {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            m_result: unique_ptr::<DeepSerializedValue, default_delete<DeepSerializedValue>>::with_p(rt::new_at(
                rt::operator_new(size_of::<DeepSerializedValue>()) as *mut DeepSerializedValue,
                DeepSerializedValue::new(),
            )),
        }
    }

    #[inline]
    pub unsafe fn cast_state(this: *mut Self) -> *mut DeepSerializedValueBuilder<2> {
        this as *mut DeepSerializedValueBuilder<2>
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        unique_ptr::<DeepSerializedValue, default_delete<DeepSerializedValue>>::destroy::<(), (), ()>(
            &raw mut (*this).m_result,
        );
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
    pub append_serialized: unsafe fn(*const DeepSerializedValue, *mut vector<u8, allocator<u8>>),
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
    pub m_subtype: OptionalString16,
    pub m_class_name: OptionalString16,
    pub m_value: unique_ptr<Value, default_delete<Value>>,
    pub m_unserializable_value: OptionalString16,
    pub m_description: OptionalString16,
    pub m_deep_serialized_value: unique_ptr<DeepSerializedValue, default_delete<DeepSerializedValue>>,
    pub m_object_id: OptionalString16,
    pub m_preview: unique_ptr<ObjectPreview, default_delete<ObjectPreview>>,
    pub m_custom_preview: unique_ptr<CustomPreview, default_delete<CustomPreview>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RemoteObjectBuilder<const STATE: i32> {
    pub m_result: unique_ptr<RemoteObject, default_delete<RemoteObject>>,
}

impl RemoteObjectBuilder<2> {
    #[inline]
    pub unsafe fn build(this: *mut Self) -> unique_ptr<RemoteObject, default_delete<RemoteObject>> {
        unique_ptr::<RemoteObject, default_delete<RemoteObject>>::new_move(&raw mut (*this).m_result)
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
    pub unsafe fn set_value(this: *mut Self, mut value: unique_ptr<Value, default_delete<Value>>) -> *mut Self {
        let _value = rt::guard(&raw mut value);
        RemoteObject::set_value(
            (*this).m_result.arrow(),
            unique_ptr::<Value, default_delete<Value>>::new_move(&raw mut value),
        );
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
        Self { m_result: unique_ptr::<RemoteObject, default_delete<RemoteObject>>::with_p(p) }
    }

    #[inline]
    pub unsafe fn cast_state(this: *mut Self) -> *mut RemoteObjectBuilder<2> { this as *mut RemoteObjectBuilder<2> }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        unique_ptr::<RemoteObject, default_delete<RemoteObject>>::destroy::<(), (), ()>(&raw mut (*this).m_result);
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
        *ret = String16::new_copy(&raw const (*this).m_type);
    }

    #[inline]
    pub unsafe fn get_class_name(ret: *mut String16, this: *const Self, default_value: *const String16) {
        OptionalString16::value_or::<*const String16>(ret, &raw const (*this).m_class_name, default_value);
    }

    #[inline]
    pub unsafe fn has_value(this: *mut Self) -> bool { (*this).m_value.to_bool() }

    #[inline]
    pub unsafe fn has_unserializable_value(this: *mut Self) -> bool {
        OptionalString16::to_bool(&raw const (*this).m_unserializable_value)
    }

    #[inline]
    pub unsafe fn get_unserializable_value(ret: *mut String16, this: *const Self, default_value: *const String16) {
        OptionalString16::value_or::<*const String16>(ret, &raw const (*this).m_unserializable_value, default_value);
    }

    #[inline]
    pub unsafe fn get_description(ret: *mut String16, this: *const Self, default_value: *const String16) {
        OptionalString16::value_or::<*const String16>(ret, &raw const (*this).m_description, default_value);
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
    pub append_serialized: unsafe fn(*const RemoteObject, *mut vector<u8, allocator<u8>>),
    pub destroy: unsafe fn(*mut RemoteObject),
    pub delete: unsafe fn(*mut RemoteObject),
}

#[cfg(not(feature = "libv8.so"))]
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
    pub m_body_getter_id: OptionalString16,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CustomPreviewBuilder<const STATE: i32> {
    pub m_result: unique_ptr<CustomPreview, default_delete<CustomPreview>>,
}

impl CustomPreviewBuilder<2> {
    #[inline]
    pub unsafe fn build(this: *mut Self) -> unique_ptr<CustomPreview, default_delete<CustomPreview>> {
        unique_ptr::<CustomPreview, default_delete<CustomPreview>>::new_move(&raw mut (*this).m_result)
    }
}

impl CustomPreviewBuilder<0> {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            m_result: unique_ptr::<CustomPreview, default_delete<CustomPreview>>::with_p(rt::new_at(
                rt::operator_new(size_of::<CustomPreview>()) as *mut CustomPreview,
                CustomPreview::new(),
            )),
        }
    }

    #[inline]
    pub unsafe fn cast_state(this: *mut Self) -> *mut CustomPreviewBuilder<2> { this as *mut CustomPreviewBuilder<2> }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        unique_ptr::<CustomPreview, default_delete<CustomPreview>>::destroy::<(), (), ()>(&raw mut (*this).m_result);
    }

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
    pub append_serialized: unsafe fn(*const CustomPreview, *mut vector<u8, allocator<u8>>),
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
    pub m_subtype: OptionalString16,
    pub m_description: OptionalString16,
    pub m_overflow: bool,
    pub m_properties: unique_ptr<VectorPropertyPreview, default_delete<VectorPropertyPreview>>,
    pub m_entries: unique_ptr<VectorEntryPreview, default_delete<VectorEntryPreview>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectPreviewBuilder<const STATE: i32> {
    pub m_result: unique_ptr<ObjectPreview, default_delete<ObjectPreview>>,
}

impl ObjectPreviewBuilder<14> {
    #[inline]
    pub unsafe fn build(this: *mut Self) -> unique_ptr<ObjectPreview, default_delete<ObjectPreview>> {
        unique_ptr::<ObjectPreview, default_delete<ObjectPreview>>::new_move(&raw mut (*this).m_result)
    }
}

impl ObjectPreviewBuilder<0> {
    #[inline]
    pub unsafe fn new() -> Self {
        let p = rt::operator_new(size_of::<ObjectPreview>()) as *mut ObjectPreview;
        ObjectPreview::construct(p);
        Self { m_result: unique_ptr::<ObjectPreview, default_delete<ObjectPreview>>::with_p(p) }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        unique_ptr::<ObjectPreview, default_delete<ObjectPreview>>::destroy::<(), (), ()>(&raw mut (*this).m_result);
    }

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
        *ret = String16::new_copy(&raw const (*this).m_type);
    }

    #[inline]
    pub unsafe fn get_description(ret: *mut String16, this: *const Self, default_value: *const String16) {
        OptionalString16::value_or::<*const String16>(ret, &raw const (*this).m_description, default_value);
    }

    #[inline]
    pub unsafe fn get_properties(this: *mut Self) -> *mut VectorPropertyPreview { (*this).m_properties.get() }

    #[inline]
    pub unsafe fn create() -> ObjectPreviewBuilder<0> { ObjectPreviewBuilder::<0>::new() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectPreviewVtable {
    pub append_serialized: unsafe fn(*const ObjectPreview, *mut vector<u8, allocator<u8>>),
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
    pub m_value: OptionalString16,
    pub m_value_preview: unique_ptr<ObjectPreview, default_delete<ObjectPreview>>,
    pub m_subtype: OptionalString16,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PropertyPreviewBuilder<const STATE: i32> {
    pub m_result: unique_ptr<PropertyPreview, default_delete<PropertyPreview>>,
}

impl PropertyPreviewBuilder<6> {
    #[inline]
    pub unsafe fn build(this: *mut Self) -> unique_ptr<PropertyPreview, default_delete<PropertyPreview>> {
        unique_ptr::<PropertyPreview, default_delete<PropertyPreview>>::new_move(&raw mut (*this).m_result)
    }
}

impl PropertyPreviewBuilder<0> {
    #[inline]
    pub unsafe fn new() -> Self {
        let p = rt::operator_new(size_of::<PropertyPreview>()) as *mut PropertyPreview;
        PropertyPreview::construct(p);
        Self { m_result: unique_ptr::<PropertyPreview, default_delete<PropertyPreview>>::with_p(p) }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        unique_ptr::<PropertyPreview, default_delete<PropertyPreview>>::destroy::<(), (), ()>(
            &raw mut (*this).m_result,
        );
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
        *ret = String16::new_copy(&raw const (*this).m_name);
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
    pub append_serialized: unsafe fn(*const PropertyPreview, *mut vector<u8, allocator<u8>>),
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
    pub m_key: unique_ptr<ObjectPreview, default_delete<ObjectPreview>>,
    pub m_value: unique_ptr<ObjectPreview, default_delete<ObjectPreview>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EntryPreviewBuilder<const STATE: i32> {
    pub m_result: unique_ptr<EntryPreview, default_delete<EntryPreview>>,
}

impl EntryPreviewBuilder<2> {
    #[inline]
    pub unsafe fn build(this: *mut Self) -> unique_ptr<EntryPreview, default_delete<EntryPreview>> {
        unique_ptr::<EntryPreview, default_delete<EntryPreview>>::new_move(&raw mut (*this).m_result)
    }
}

impl EntryPreviewBuilder<0> {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            m_result: unique_ptr::<EntryPreview, default_delete<EntryPreview>>::with_p(rt::new_at(
                rt::operator_new(size_of::<EntryPreview>()) as *mut EntryPreview,
                EntryPreview::new(),
            )),
        }
    }

    #[inline]
    pub unsafe fn cast_state(this: *mut Self) -> *mut EntryPreviewBuilder<2> { this as *mut EntryPreviewBuilder<2> }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        unique_ptr::<EntryPreview, default_delete<EntryPreview>>::destroy::<(), (), ()>(&raw mut (*this).m_result);
    }

    /// Defined below
    #[inline]
    pub unsafe fn set_value(
        this: *mut Self,
        mut value: unique_ptr<ObjectPreview, default_delete<ObjectPreview>>,
    ) -> *mut EntryPreviewBuilder<2> {
        let _value = rt::guard(&raw mut value);
        EntryPreview::set_value(
            (*this).m_result.arrow(),
            unique_ptr::<ObjectPreview, default_delete<ObjectPreview>>::new_move(&raw mut value),
        );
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
    pub append_serialized: unsafe fn(*const EntryPreview, *mut vector<u8, allocator<u8>>),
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
    pub m_value: unique_ptr<RemoteObject, default_delete<RemoteObject>>,
    pub m_writable: optional<bool>,
    pub m_get: unique_ptr<RemoteObject, default_delete<RemoteObject>>,
    pub m_set: unique_ptr<RemoteObject, default_delete<RemoteObject>>,
    pub m_configurable: bool,
    pub m_enumerable: bool,
    pub m_was_thrown: optional<bool>,
    pub m_is_own: optional<bool>,
    pub m_symbol: unique_ptr<RemoteObject, default_delete<RemoteObject>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PropertyDescriptorBuilder<const STATE: i32> {
    pub m_result: unique_ptr<PropertyDescriptor, default_delete<PropertyDescriptor>>,
}

impl PropertyDescriptorBuilder<14> {
    #[inline]
    pub unsafe fn build(this: *mut Self) -> unique_ptr<PropertyDescriptor, default_delete<PropertyDescriptor>> {
        unique_ptr::<PropertyDescriptor, default_delete<PropertyDescriptor>>::new_move(&raw mut (*this).m_result)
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
        Self { m_result: unique_ptr::<PropertyDescriptor, default_delete<PropertyDescriptor>>::with_p(p) }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        unique_ptr::<PropertyDescriptor, default_delete<PropertyDescriptor>>::destroy::<(), (), ()>(
            &raw mut (*this).m_result,
        );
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
    pub append_serialized: unsafe fn(*const PropertyDescriptor, *mut vector<u8, allocator<u8>>),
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
    pub m_value: unique_ptr<RemoteObject, default_delete<RemoteObject>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InternalPropertyDescriptorBuilder<const STATE: i32> {
    pub m_result: unique_ptr<InternalPropertyDescriptor, default_delete<InternalPropertyDescriptor>>,
}

impl InternalPropertyDescriptorBuilder<2> {
    #[inline]
    pub unsafe fn build(
        this: *mut Self,
    ) -> unique_ptr<InternalPropertyDescriptor, default_delete<InternalPropertyDescriptor>> {
        unique_ptr::<InternalPropertyDescriptor, default_delete<InternalPropertyDescriptor>>::new_move(
            &raw mut (*this).m_result,
        )
    }

    /// Defined below
    #[inline]
    pub unsafe fn set_value(
        this: *mut Self,
        mut value: unique_ptr<RemoteObject, default_delete<RemoteObject>>,
    ) -> *mut Self {
        let _value = rt::guard(&raw mut value);
        InternalPropertyDescriptor::set_value(
            (*this).m_result.arrow(),
            unique_ptr::<RemoteObject, default_delete<RemoteObject>>::new_move(&raw mut value),
        );
        this
    }
}

impl InternalPropertyDescriptorBuilder<0> {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            m_result: unique_ptr::<InternalPropertyDescriptor, default_delete<InternalPropertyDescriptor>>::with_p(
                rt::new_at(
                    rt::operator_new(size_of::<InternalPropertyDescriptor>()) as *mut InternalPropertyDescriptor,
                    InternalPropertyDescriptor::new(),
                ),
            ),
        }
    }

    #[inline]
    pub unsafe fn cast_state(this: *mut Self) -> *mut InternalPropertyDescriptorBuilder<2> {
        this as *mut InternalPropertyDescriptorBuilder<2>
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        unique_ptr::<InternalPropertyDescriptor, default_delete<InternalPropertyDescriptor>>::destroy::<(), (), ()>(
            &raw mut (*this).m_result,
        );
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
    pub append_serialized: unsafe fn(*const InternalPropertyDescriptor, *mut vector<u8, allocator<u8>>),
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
    pub m_value: unique_ptr<RemoteObject, default_delete<RemoteObject>>,
    pub m_get: unique_ptr<RemoteObject, default_delete<RemoteObject>>,
    pub m_set: unique_ptr<RemoteObject, default_delete<RemoteObject>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PrivatePropertyDescriptorBuilder<const STATE: i32> {
    pub m_result: unique_ptr<PrivatePropertyDescriptor, default_delete<PrivatePropertyDescriptor>>,
}

impl PrivatePropertyDescriptorBuilder<2> {
    #[inline]
    pub unsafe fn build(
        this: *mut Self,
    ) -> unique_ptr<PrivatePropertyDescriptor, default_delete<PrivatePropertyDescriptor>> {
        unique_ptr::<PrivatePropertyDescriptor, default_delete<PrivatePropertyDescriptor>>::new_move(
            &raw mut (*this).m_result,
        )
    }
}

impl PrivatePropertyDescriptorBuilder<0> {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            m_result: unique_ptr::<PrivatePropertyDescriptor, default_delete<PrivatePropertyDescriptor>>::with_p(
                rt::new_at(
                    rt::operator_new(size_of::<PrivatePropertyDescriptor>()) as *mut PrivatePropertyDescriptor,
                    PrivatePropertyDescriptor::new(),
                ),
            ),
        }
    }

    #[inline]
    pub unsafe fn cast_state(this: *mut Self) -> *mut PrivatePropertyDescriptorBuilder<2> {
        this as *mut PrivatePropertyDescriptorBuilder<2>
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        unique_ptr::<PrivatePropertyDescriptor, default_delete<PrivatePropertyDescriptor>>::destroy::<(), (), ()>(
            &raw mut (*this).m_result,
        );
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
    pub append_serialized: unsafe fn(*const PrivatePropertyDescriptor, *mut vector<u8, allocator<u8>>),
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
    pub m_value: unique_ptr<Value, default_delete<Value>>,
    pub m_unserializable_value: OptionalString16,
    pub m_object_id: OptionalString16,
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
        OptionalString16::to_bool(&raw const (*this).m_unserializable_value)
    }

    #[inline]
    pub unsafe fn get_unserializable_value(ret: *mut String16, this: *const Self, default_value: *const String16) {
        OptionalString16::value_or::<*const String16>(ret, &raw const (*this).m_unserializable_value, default_value);
    }

    #[inline]
    pub unsafe fn has_object_id(this: *mut Self) -> bool { OptionalString16::to_bool(&raw const (*this).m_object_id) }

    #[inline]
    pub unsafe fn get_object_id(ret: *mut String16, this: *const Self, default_value: *const String16) {
        OptionalString16::value_or::<*const String16>(ret, &raw const (*this).m_object_id, default_value);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallArgumentVtable {
    pub append_serialized: unsafe fn(*const CallArgument, *mut vector<u8, allocator<u8>>),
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
    pub m_aux_data: unique_ptr<DictionaryValue, default_delete<DictionaryValue>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExecutionContextDescriptionBuilder<const STATE: i32> {
    pub m_result: unique_ptr<ExecutionContextDescription, default_delete<ExecutionContextDescription>>,
}

impl ExecutionContextDescriptionBuilder<30> {
    #[inline]
    pub unsafe fn build(
        this: *mut Self,
    ) -> unique_ptr<ExecutionContextDescription, default_delete<ExecutionContextDescription>> {
        unique_ptr::<ExecutionContextDescription, default_delete<ExecutionContextDescription>>::new_move(
            &raw mut (*this).m_result,
        )
    }
}

impl ExecutionContextDescriptionBuilder<0> {
    #[inline]
    pub unsafe fn new() -> Self {
        let p = rt::operator_new(size_of::<ExecutionContextDescription>()) as *mut ExecutionContextDescription;
        ExecutionContextDescription::construct(p);
        Self {
            m_result: unique_ptr::<ExecutionContextDescription, default_delete<ExecutionContextDescription>>::with_p(p),
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        unique_ptr::<ExecutionContextDescription, default_delete<ExecutionContextDescription>>::destroy::<(), (), ()>(
            &raw mut (*this).m_result,
        );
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
    pub append_serialized: unsafe fn(*const ExecutionContextDescription, *mut vector<u8, allocator<u8>>),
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
    pub m_script_id: OptionalString16,
    pub m_url: OptionalString16,
    pub m_stack_trace: unique_ptr<StackTrace, default_delete<StackTrace>>,
    pub m_exception: unique_ptr<RemoteObject, default_delete<RemoteObject>>,
    pub m_execution_context_id: optional<i32>,
    pub m_exception_meta_data: unique_ptr<DictionaryValue, default_delete<DictionaryValue>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExceptionDetailsBuilder<const STATE: i32> {
    pub m_result: unique_ptr<ExceptionDetails, default_delete<ExceptionDetails>>,
}

impl ExceptionDetailsBuilder<30> {
    #[inline]
    pub unsafe fn build(this: *mut Self) -> unique_ptr<ExceptionDetails, default_delete<ExceptionDetails>> {
        unique_ptr::<ExceptionDetails, default_delete<ExceptionDetails>>::new_move(&raw mut (*this).m_result)
    }
}

impl ExceptionDetailsBuilder<0> {
    #[inline]
    pub unsafe fn new() -> Self {
        let p = rt::operator_new(size_of::<ExceptionDetails>()) as *mut ExceptionDetails;
        ExceptionDetails::construct(p);
        Self { m_result: unique_ptr::<ExceptionDetails, default_delete<ExceptionDetails>>::with_p(p) }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        unique_ptr::<ExceptionDetails, default_delete<ExceptionDetails>>::destroy::<(), (), ()>(
            &raw mut (*this).m_result,
        );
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
    pub append_serialized: unsafe fn(*const ExceptionDetails, *mut vector<u8, allocator<u8>>),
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
    pub m_result: unique_ptr<CallFrame, default_delete<CallFrame>>,
}

impl CallFrameBuilder<62> {
    #[inline]
    pub unsafe fn build(this: *mut Self) -> unique_ptr<CallFrame, default_delete<CallFrame>> {
        unique_ptr::<CallFrame, default_delete<CallFrame>>::new_move(&raw mut (*this).m_result)
    }
}

impl CallFrameBuilder<0> {
    #[inline]
    pub unsafe fn new() -> Self {
        let p = rt::operator_new(size_of::<CallFrame>()) as *mut CallFrame;
        CallFrame::construct(p);
        Self { m_result: unique_ptr::<CallFrame, default_delete<CallFrame>>::with_p(p) }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        unique_ptr::<CallFrame, default_delete<CallFrame>>::destroy::<(), (), ()>(&raw mut (*this).m_result);
    }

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
    pub append_serialized: unsafe fn(*const CallFrame, *mut vector<u8, allocator<u8>>),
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
    pub m_description: OptionalString16,
    pub m_call_frames: unique_ptr<VectorCallFrame_2, default_delete<VectorCallFrame_2>>,
    pub m_parent: unique_ptr<StackTrace, default_delete<StackTrace>>,
    pub m_parent_id: unique_ptr<StackTraceId, default_delete<StackTraceId>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StackTraceBuilder<const STATE: i32> {
    pub m_result: unique_ptr<StackTrace, default_delete<StackTrace>>,
}

impl StackTraceBuilder<2> {
    #[inline]
    pub unsafe fn build(this: *mut Self) -> unique_ptr<StackTrace, default_delete<StackTrace>> {
        unique_ptr::<StackTrace, default_delete<StackTrace>>::new_move(&raw mut (*this).m_result)
    }
}

impl StackTraceBuilder<0> {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            m_result: unique_ptr::<StackTrace, default_delete<StackTrace>>::with_p(rt::new_at(
                rt::operator_new(size_of::<StackTrace>()) as *mut StackTrace,
                StackTrace::new(),
            )),
        }
    }

    #[inline]
    pub unsafe fn cast_state(this: *mut Self) -> *mut StackTraceBuilder<2> { this as *mut StackTraceBuilder<2> }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        unique_ptr::<StackTrace, default_delete<StackTrace>>::destroy::<(), (), ()>(&raw mut (*this).m_result);
    }

    /// Defined below
    #[inline]
    pub unsafe fn set_call_frames(
        this: *mut Self,
        mut value: unique_ptr<VectorCallFrame_2, default_delete<VectorCallFrame_2>>,
    ) -> *mut StackTraceBuilder<2> {
        let _value = rt::guard(&raw mut value);
        StackTrace::set_call_frames(
            (*this).m_result.arrow(),
            unique_ptr::<VectorCallFrame_2, default_delete<VectorCallFrame_2>>::new_move(&raw mut value),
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
    pub append_serialized: unsafe fn(*const StackTrace, *mut vector<u8, allocator<u8>>),
    pub destroy: unsafe fn(*mut StackTrace),
    pub delete: unsafe fn(*mut StackTrace),
}

#[cfg(not(feature = "libv8.so"))]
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
    pub m_debugger_id: OptionalString16,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StackTraceIdBuilder<const STATE: i32> {
    pub m_result: unique_ptr<StackTraceId, default_delete<StackTraceId>>,
}

impl StackTraceIdBuilder<2> {
    #[inline]
    pub unsafe fn build(this: *mut Self) -> unique_ptr<StackTraceId, default_delete<StackTraceId>> {
        unique_ptr::<StackTraceId, default_delete<StackTraceId>>::new_move(&raw mut (*this).m_result)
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
        Self {
            m_result: unique_ptr::<StackTraceId, default_delete<StackTraceId>>::with_p(rt::new_at(
                rt::operator_new(size_of::<StackTraceId>()) as *mut StackTraceId,
                StackTraceId::new(),
            )),
        }
    }

    #[inline]
    pub unsafe fn cast_state(this: *mut Self) -> *mut StackTraceIdBuilder<2> { this as *mut StackTraceIdBuilder<2> }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        unique_ptr::<StackTraceId, default_delete<StackTraceId>>::destroy::<(), (), ()>(&raw mut (*this).m_result);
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
    pub unsafe fn get_id(ret: *mut String16, this: *mut Self) { *ret = String16::new_copy(&raw const (*this).m_id); }

    #[inline]
    pub unsafe fn has_debugger_id(this: *mut Self) -> bool {
        OptionalString16::to_bool(&raw const (*this).m_debugger_id)
    }

    #[inline]
    pub unsafe fn get_debugger_id(ret: *mut String16, this: *const Self, default_value: *const String16) {
        OptionalString16::value_or::<*const String16>(ret, &raw const (*this).m_debugger_id, default_value);
    }

    #[inline]
    pub unsafe fn create() -> StackTraceIdBuilder<0> { StackTraceIdBuilder::<0>::new() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StackTraceIdVtable {
    pub append_serialized: unsafe fn(*const StackTraceId, *mut vector<u8, allocator<u8>>),
    pub destroy: unsafe fn(*mut StackTraceId),
    pub delete: unsafe fn(*mut StackTraceId),
}

#[cfg(not(feature = "libv8.so"))]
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
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const SerializationOptionsVtable)).delete)(this) }

    /// Defined below
    /// ------------- Type and builder method definitions.
    ///
    /// These methods separate from the type declaration because of
    /// https://github.com/llvm/llvm-project/issues/59966. The DevTools protocol has
    /// mutually recursive types, so we cannot simply reorder the types.
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.base.vptr = rt::table!(SERIALIZATION_OPTIONS_VTABLE);
        unique_ptr::<DictionaryValue, default_delete<DictionaryValue>>::destroy::<(), (), ()>(
            &raw mut (*this).m_additional_parameters,
        );
        String16::destroy(&raw mut (*this).m_serialization);
        ProtocolObject::<Self>::destroy(this as *mut ProtocolObject<Self>);
    }
}

rt::forward!(SerializationOptions as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

impl SerializationOptions {
    /// Defined below
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self {
            base: ProtocolObject::<Self>::new(),
            m_serialization: String16::new(),
            m_max_depth: optional::<i32>::new_2(),
            m_additional_parameters: unique_ptr::<DictionaryValue, default_delete<DictionaryValue>>::new(),
        };
        this.base.base.vptr = rt::table!(SERIALIZATION_OPTIONS_VTABLE);
        this
    }
}

rt::forward!(SerializationOptions as New: new() -> Self = Self::new);

impl DeepSerializedValue {
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const DeepSerializedValueVtable)).delete)(this) }

    /// Defined below
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.base.vptr = rt::table!(DEEP_SERIALIZED_VALUE_VTABLE);
        OptionalString16::destroy(&raw mut (*this).m_object_id);
        unique_ptr::<Value, default_delete<Value>>::destroy::<(), (), ()>(&raw mut (*this).m_value);
        String16::destroy(&raw mut (*this).m_type);
        ProtocolObject::<Self>::destroy(this as *mut ProtocolObject<Self>);
    }
}

rt::forward!(DeepSerializedValue as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

impl DeepSerializedValue {
    /// Defined below
    #[inline]
    pub unsafe fn set_type(this: *mut Self, value: *const String16) {
        String16::assign(&raw mut (*this).m_type, value);
    }

    /// Defined below
    #[inline]
    pub unsafe fn set_value(this: *mut Self, mut value: unique_ptr<Value, default_delete<Value>>) {
        let _value = rt::guard(&raw mut value);
        unique_ptr::<Value, default_delete<Value>>::assign_move::<(), (), ()>(&raw mut (*this).m_value, &raw mut value);
    }

    /// Defined below
    #[inline]
    pub unsafe fn set_weak_local_object_reference(this: *mut Self, value: i32) {
        (*this).m_weak_local_object_reference = optional::<i32>::from_v_ref(value);
    }

    /// Defined below
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self {
            base: ProtocolObject::<Self>::new(),
            m_type: String16::new(),
            m_value: unique_ptr::<Value, default_delete<Value>>::new(),
            m_object_id: OptionalString16::new(),
            m_weak_local_object_reference: optional::<i32>::new_2(),
        };
        this.base.base.vptr = rt::table!(DEEP_SERIALIZED_VALUE_VTABLE);
        this
    }
}

rt::forward!(DeepSerializedValue as New: new() -> Self = Self::new);

impl RemoteObject {
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const RemoteObjectVtable)).delete)(this) }

    /// Defined below
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base_protocol_object.base.vptr = rt::table!(REMOTE_OBJECT_VTABLE);
        (*this).base_remote_object.base.vptr = rt::table!(REMOTE_OBJECT_VTABLE, 1);
        unique_ptr::<CustomPreview, default_delete<CustomPreview>>::destroy::<(), (), ()>(
            &raw mut (*this).m_custom_preview,
        );
        unique_ptr::<ObjectPreview, default_delete<ObjectPreview>>::destroy::<(), (), ()>(&raw mut (*this).m_preview);
        OptionalString16::destroy(&raw mut (*this).m_object_id);
        unique_ptr::<DeepSerializedValue, default_delete<DeepSerializedValue>>::destroy::<(), (), ()>(
            &raw mut (*this).m_deep_serialized_value,
        );
        OptionalString16::destroy(&raw mut (*this).m_description);
        OptionalString16::destroy(&raw mut (*this).m_unserializable_value);
        unique_ptr::<Value, default_delete<Value>>::destroy::<(), (), ()>(&raw mut (*this).m_value);
        OptionalString16::destroy(&raw mut (*this).m_class_name);
        OptionalString16::destroy(&raw mut (*this).m_subtype);
        String16::destroy(&raw mut (*this).m_type);
        Runtime::RemoteObject::destroy(rt::base_after::<ProtocolObject<Self>, _, _>(this));
        ProtocolObject::<Self>::destroy(this as *mut ProtocolObject<Self>);
    }
}

rt::forward!(RemoteObject as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

impl RemoteObject {
    /// Defined below
    #[inline]
    pub unsafe fn set_type(this: *mut Self, value: *const String16) {
        String16::assign(&raw mut (*this).m_type, value);
    }

    /// Defined below
    #[inline]
    pub unsafe fn set_subtype(this: *mut Self, value: *const String16) {
        OptionalString16::assign_v(&raw mut (*this).m_subtype, value);
    }

    /// Defined below
    #[inline]
    pub unsafe fn set_class_name(this: *mut Self, value: *const String16) {
        OptionalString16::assign_v(&raw mut (*this).m_class_name, value);
    }

    /// Defined below
    #[inline]
    pub unsafe fn set_value(this: *mut Self, mut value: unique_ptr<Value, default_delete<Value>>) {
        let _value = rt::guard(&raw mut value);
        unique_ptr::<Value, default_delete<Value>>::assign_move::<(), (), ()>(&raw mut (*this).m_value, &raw mut value);
    }

    /// Defined below
    #[inline]
    pub unsafe fn set_unserializable_value(this: *mut Self, value: *const String16) {
        OptionalString16::assign_v(&raw mut (*this).m_unserializable_value, value);
    }

    /// Defined below
    #[inline]
    pub unsafe fn set_description(this: *mut Self, value: *const String16) {
        OptionalString16::assign_v(&raw mut (*this).m_description, value);
    }

    /// Defined below
    #[inline]
    pub unsafe fn set_deep_serialized_value(
        this: *mut Self,
        mut value: unique_ptr<DeepSerializedValue, default_delete<DeepSerializedValue>>,
    ) {
        let _value = rt::guard(&raw mut value);
        unique_ptr::<DeepSerializedValue, default_delete<DeepSerializedValue>>::assign_move::<(), (), ()>(
            &raw mut (*this).m_deep_serialized_value,
            &raw mut value,
        );
    }

    /// Defined below
    #[inline]
    pub unsafe fn set_object_id(this: *mut Self, value: *const String16) {
        OptionalString16::assign_v(&raw mut (*this).m_object_id, value);
    }

    /// Defined below
    #[inline]
    pub unsafe fn set_preview(this: *mut Self, mut value: unique_ptr<ObjectPreview, default_delete<ObjectPreview>>) {
        let _value = rt::guard(&raw mut value);
        unique_ptr::<ObjectPreview, default_delete<ObjectPreview>>::assign_move::<(), (), ()>(
            &raw mut (*this).m_preview,
            &raw mut value,
        );
    }

    /// Defined below
    #[inline]
    pub unsafe fn set_custom_preview(
        this: *mut Self,
        mut value: unique_ptr<CustomPreview, default_delete<CustomPreview>>,
    ) {
        let _value = rt::guard(&raw mut value);
        unique_ptr::<CustomPreview, default_delete<CustomPreview>>::assign_move::<(), (), ()>(
            &raw mut (*this).m_custom_preview,
            &raw mut value,
        );
    }

    /// Defined below
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        *(this as *mut ProtocolObject<Self>) = ProtocolObject::<Self>::new();
        *rt::base_after::<ProtocolObject<Self>, _, Runtime::RemoteObject>(this) = Runtime::RemoteObject::new();
        (*this).base_protocol_object.base.vptr = rt::table!(REMOTE_OBJECT_VTABLE);
        (*this).base_remote_object.base.vptr = rt::table!(REMOTE_OBJECT_VTABLE, 1);
        (*this).m_type = String16::new();
        (*this).m_subtype = OptionalString16::new();
        (*this).m_class_name = OptionalString16::new();
        (*this).m_value = unique_ptr::<Value, default_delete<Value>>::new();
        (*this).m_unserializable_value = OptionalString16::new();
        (*this).m_description = OptionalString16::new();
        (*this).m_deep_serialized_value = unique_ptr::<DeepSerializedValue, default_delete<DeepSerializedValue>>::new();
        (*this).m_object_id = OptionalString16::new();
        (*this).m_preview = unique_ptr::<ObjectPreview, default_delete<ObjectPreview>>::new();
        (*this).m_custom_preview = unique_ptr::<CustomPreview, default_delete<CustomPreview>>::new();
    }
}

rt::forward!(RemoteObject as Construct: construct(this: *mut Self) = Self::construct);

impl CustomPreview {
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const CustomPreviewVtable)).delete)(this) }

    /// Defined below
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.base.vptr = rt::table!(CUSTOM_PREVIEW_VTABLE);
        OptionalString16::destroy(&raw mut (*this).m_body_getter_id);
        String16::destroy(&raw mut (*this).m_header);
        ProtocolObject::<Self>::destroy(this as *mut ProtocolObject<Self>);
    }
}

rt::forward!(CustomPreview as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

impl CustomPreview {
    /// Defined below
    #[inline]
    pub unsafe fn set_header(this: *mut Self, value: *const String16) {
        String16::assign(&raw mut (*this).m_header, value);
    }

    /// Defined below
    #[inline]
    pub unsafe fn set_body_getter_id(this: *mut Self, value: *const String16) {
        OptionalString16::assign_v(&raw mut (*this).m_body_getter_id, value);
    }

    /// Defined below
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self {
            base: ProtocolObject::<Self>::new(),
            m_header: String16::new(),
            m_body_getter_id: OptionalString16::new(),
        };
        this.base.base.vptr = rt::table!(CUSTOM_PREVIEW_VTABLE);
        this
    }
}

rt::forward!(CustomPreview as New: new() -> Self = Self::new);

impl ObjectPreview {
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const ObjectPreviewVtable)).delete)(this) }

    /// Defined below
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.base.vptr = rt::table!(OBJECT_PREVIEW_VTABLE);
        unique_ptr::<VectorEntryPreview, default_delete<VectorEntryPreview>>::destroy_4(&raw mut (*this).m_entries);
        unique_ptr::<VectorPropertyPreview, default_delete<VectorPropertyPreview>>::destroy_4(
            &raw mut (*this).m_properties,
        );
        OptionalString16::destroy(&raw mut (*this).m_description);
        OptionalString16::destroy(&raw mut (*this).m_subtype);
        String16::destroy(&raw mut (*this).m_type);
        ProtocolObject::<Self>::destroy(this as *mut ProtocolObject<Self>);
    }
}

rt::forward!(ObjectPreview as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

impl ObjectPreview {
    /// Defined below
    #[inline]
    pub unsafe fn set_type(this: *mut Self, value: *const String16) {
        String16::assign(&raw mut (*this).m_type, value);
    }

    /// Defined below
    #[inline]
    pub unsafe fn set_subtype(this: *mut Self, value: *const String16) {
        OptionalString16::assign_v(&raw mut (*this).m_subtype, value);
    }

    /// Defined below
    #[inline]
    pub unsafe fn set_description(this: *mut Self, value: *const String16) {
        OptionalString16::assign_v(&raw mut (*this).m_description, value);
    }

    /// Defined below
    #[inline]
    pub unsafe fn set_overflow(this: *mut Self, value: bool) { (*this).m_overflow = value; }

    /// Defined below
    #[inline]
    pub unsafe fn set_properties(
        this: *mut Self,
        mut value: unique_ptr<VectorPropertyPreview, default_delete<VectorPropertyPreview>>,
    ) {
        let _value = rt::guard(&raw mut value);
        unique_ptr::<VectorPropertyPreview, default_delete<VectorPropertyPreview>>::assign_move_vector(
            &raw mut (*this).m_properties,
            &raw mut value,
        );
    }

    /// Defined below
    #[inline]
    pub unsafe fn set_entries(
        this: *mut Self,
        mut value: unique_ptr<VectorEntryPreview, default_delete<VectorEntryPreview>>,
    ) {
        let _value = rt::guard(&raw mut value);
        unique_ptr::<VectorEntryPreview, default_delete<VectorEntryPreview>>::assign_move_vector(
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
        mut value: unique_ptr<VectorPropertyPreview, default_delete<VectorPropertyPreview>>,
    ) -> *mut ObjectPreviewBuilder<14> {
        let _value = rt::guard(&raw mut value);
        ObjectPreview::set_properties(
            (*this).m_result.arrow(),
            unique_ptr::<VectorPropertyPreview, default_delete<VectorPropertyPreview>>::new_move(&raw mut value),
        );
        Self::cast_state::<14>(this)
    }
}

impl ObjectPreview {
    /// Defined below
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        *(this as *mut ProtocolObject<Self>) = ProtocolObject::<Self>::new();
        (*this).base.base.vptr = rt::table!(OBJECT_PREVIEW_VTABLE);
        (*this).m_type = String16::new();
        (*this).m_subtype = OptionalString16::new();
        (*this).m_description = OptionalString16::new();
        (*this).m_properties = unique_ptr::<VectorPropertyPreview, default_delete<VectorPropertyPreview>>::new();
        (*this).m_entries = unique_ptr::<VectorEntryPreview, default_delete<VectorEntryPreview>>::new();
        (*this).m_overflow = false;
    }
}

rt::forward!(ObjectPreview as Construct: construct(this: *mut Self) = Self::construct);

impl PropertyPreview {
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const PropertyPreviewVtable)).delete)(this) }

    /// Defined below
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.base.vptr = rt::table!(PROPERTY_PREVIEW_VTABLE);
        OptionalString16::destroy(&raw mut (*this).m_subtype);
        unique_ptr::<ObjectPreview, default_delete<ObjectPreview>>::destroy::<(), (), ()>(
            &raw mut (*this).m_value_preview,
        );
        OptionalString16::destroy(&raw mut (*this).m_value);
        String16::destroy(&raw mut (*this).m_type);
        String16::destroy(&raw mut (*this).m_name);
        ProtocolObject::<Self>::destroy(this as *mut ProtocolObject<Self>);
    }
}

rt::forward!(PropertyPreview as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

impl PropertyPreview {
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
        OptionalString16::assign_v(&raw mut (*this).m_value, value);
    }

    /// Defined below
    #[inline]
    pub unsafe fn set_value_preview(
        this: *mut Self,
        mut value: unique_ptr<ObjectPreview, default_delete<ObjectPreview>>,
    ) {
        let _value = rt::guard(&raw mut value);
        unique_ptr::<ObjectPreview, default_delete<ObjectPreview>>::assign_move::<(), (), ()>(
            &raw mut (*this).m_value_preview,
            &raw mut value,
        );
    }

    /// Defined below
    #[inline]
    pub unsafe fn set_subtype(this: *mut Self, value: *const String16) {
        OptionalString16::assign_v(&raw mut (*this).m_subtype, value);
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
        (*this).base.base.vptr = rt::table!(PROPERTY_PREVIEW_VTABLE);
        (*this).m_name = String16::new();
        (*this).m_type = String16::new();
        (*this).m_value = OptionalString16::new();
        (*this).m_value_preview = unique_ptr::<ObjectPreview, default_delete<ObjectPreview>>::new();
        (*this).m_subtype = OptionalString16::new();
    }
}

rt::forward!(PropertyPreview as Construct: construct(this: *mut Self) = Self::construct);

impl EntryPreview {
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const EntryPreviewVtable)).delete)(this) }

    /// Defined below
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.base.vptr = rt::table!(ENTRY_PREVIEW_VTABLE);
        unique_ptr::<ObjectPreview, default_delete<ObjectPreview>>::destroy::<(), (), ()>(&raw mut (*this).m_value);
        unique_ptr::<ObjectPreview, default_delete<ObjectPreview>>::destroy::<(), (), ()>(&raw mut (*this).m_key);
        ProtocolObject::<Self>::destroy(this as *mut ProtocolObject<Self>);
    }
}

rt::forward!(EntryPreview as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

impl EntryPreview {
    /// Defined below
    #[inline]
    pub unsafe fn set_key(this: *mut Self, mut value: unique_ptr<ObjectPreview, default_delete<ObjectPreview>>) {
        let _value = rt::guard(&raw mut value);
        unique_ptr::<ObjectPreview, default_delete<ObjectPreview>>::assign_move::<(), (), ()>(
            &raw mut (*this).m_key,
            &raw mut value,
        );
    }

    /// Defined below
    #[inline]
    pub unsafe fn set_value(this: *mut Self, mut value: unique_ptr<ObjectPreview, default_delete<ObjectPreview>>) {
        let _value = rt::guard(&raw mut value);
        unique_ptr::<ObjectPreview, default_delete<ObjectPreview>>::assign_move::<(), (), ()>(
            &raw mut (*this).m_value,
            &raw mut value,
        );
    }

    /// Defined below
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self {
            base: ProtocolObject::<Self>::new(),
            m_key: unique_ptr::<ObjectPreview, default_delete<ObjectPreview>>::new(),
            m_value: unique_ptr::<ObjectPreview, default_delete<ObjectPreview>>::new(),
        };
        this.base.base.vptr = rt::table!(ENTRY_PREVIEW_VTABLE);
        this
    }
}

rt::forward!(EntryPreview as New: new() -> Self = Self::new);

impl PropertyDescriptor {
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const PropertyDescriptorVtable)).delete)(this) }

    /// Defined below
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.base.vptr = rt::table!(PROPERTY_DESCRIPTOR_VTABLE);
        unique_ptr::<RemoteObject, default_delete<RemoteObject>>::destroy::<(), (), ()>(&raw mut (*this).m_symbol);
        unique_ptr::<RemoteObject, default_delete<RemoteObject>>::destroy::<(), (), ()>(&raw mut (*this).m_set);
        unique_ptr::<RemoteObject, default_delete<RemoteObject>>::destroy::<(), (), ()>(&raw mut (*this).m_get);
        unique_ptr::<RemoteObject, default_delete<RemoteObject>>::destroy::<(), (), ()>(&raw mut (*this).m_value);
        String16::destroy(&raw mut (*this).m_name);
        ProtocolObject::<Self>::destroy(this as *mut ProtocolObject<Self>);
    }
}

rt::forward!(PropertyDescriptor as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

impl PropertyDescriptor {
    /// Defined below
    #[inline]
    pub unsafe fn set_name(this: *mut Self, value: *const String16) {
        String16::assign(&raw mut (*this).m_name, value);
    }

    /// Defined below
    #[inline]
    pub unsafe fn set_value(this: *mut Self, mut value: unique_ptr<RemoteObject, default_delete<RemoteObject>>) {
        let _value = rt::guard(&raw mut value);
        unique_ptr::<RemoteObject, default_delete<RemoteObject>>::assign_move::<(), (), ()>(
            &raw mut (*this).m_value,
            &raw mut value,
        );
    }

    /// Defined below
    #[inline]
    pub unsafe fn set_writable(this: *mut Self, value: bool) {
        (*this).m_writable = optional::<bool>::from_v_ref(value);
    }

    /// Defined below
    #[inline]
    pub unsafe fn set_get(this: *mut Self, mut value: unique_ptr<RemoteObject, default_delete<RemoteObject>>) {
        let _value = rt::guard(&raw mut value);
        unique_ptr::<RemoteObject, default_delete<RemoteObject>>::assign_move::<(), (), ()>(
            &raw mut (*this).m_get,
            &raw mut value,
        );
    }

    /// Defined below
    #[inline]
    pub unsafe fn set_set(this: *mut Self, mut value: unique_ptr<RemoteObject, default_delete<RemoteObject>>) {
        let _value = rt::guard(&raw mut value);
        unique_ptr::<RemoteObject, default_delete<RemoteObject>>::assign_move::<(), (), ()>(
            &raw mut (*this).m_set,
            &raw mut value,
        );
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
    pub unsafe fn set_symbol(this: *mut Self, mut value: unique_ptr<RemoteObject, default_delete<RemoteObject>>) {
        let _value = rt::guard(&raw mut value);
        unique_ptr::<RemoteObject, default_delete<RemoteObject>>::assign_move::<(), (), ()>(
            &raw mut (*this).m_symbol,
            &raw mut value,
        );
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
        (*this).base.base.vptr = rt::table!(PROPERTY_DESCRIPTOR_VTABLE);
        (*this).m_name = String16::new();
        (*this).m_value = unique_ptr::<RemoteObject, default_delete<RemoteObject>>::new();
        (*this).m_writable = optional::<bool>::new_bool();
        (*this).m_get = unique_ptr::<RemoteObject, default_delete<RemoteObject>>::new();
        (*this).m_set = unique_ptr::<RemoteObject, default_delete<RemoteObject>>::new();
        (*this).m_was_thrown = optional::<bool>::new_bool();
        (*this).m_is_own = optional::<bool>::new_bool();
        (*this).m_symbol = unique_ptr::<RemoteObject, default_delete<RemoteObject>>::new();
        (*this).m_configurable = false;
        (*this).m_enumerable = false;
    }
}

impl InternalPropertyDescriptor {
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) {
        ((**(this as *const *const InternalPropertyDescriptorVtable)).delete)(this)
    }

    /// Defined below
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.base.vptr = rt::table!(INTERNAL_PROPERTY_DESCRIPTOR_VTABLE);
        unique_ptr::<RemoteObject, default_delete<RemoteObject>>::destroy::<(), (), ()>(&raw mut (*this).m_value);
        String16::destroy(&raw mut (*this).m_name);
        ProtocolObject::<Self>::destroy(this as *mut ProtocolObject<Self>);
    }
}

rt::forward!(InternalPropertyDescriptor as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

impl InternalPropertyDescriptor {
    /// Defined below
    #[inline]
    pub unsafe fn set_name(this: *mut Self, value: *const String16) {
        String16::assign(&raw mut (*this).m_name, value);
    }

    /// Defined below
    #[inline]
    pub unsafe fn set_value(this: *mut Self, mut value: unique_ptr<RemoteObject, default_delete<RemoteObject>>) {
        let _value = rt::guard(&raw mut value);
        unique_ptr::<RemoteObject, default_delete<RemoteObject>>::assign_move::<(), (), ()>(
            &raw mut (*this).m_value,
            &raw mut value,
        );
    }

    /// Defined below
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self {
            base: ProtocolObject::<Self>::new(),
            m_name: String16::new(),
            m_value: unique_ptr::<RemoteObject, default_delete<RemoteObject>>::new(),
        };
        this.base.base.vptr = rt::table!(INTERNAL_PROPERTY_DESCRIPTOR_VTABLE);
        this
    }
}

impl PrivatePropertyDescriptor {
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const PrivatePropertyDescriptorVtable)).delete)(this) }

    /// Defined below
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.base.vptr = rt::table!(PRIVATE_PROPERTY_DESCRIPTOR_VTABLE);
        unique_ptr::<RemoteObject, default_delete<RemoteObject>>::destroy::<(), (), ()>(&raw mut (*this).m_set);
        unique_ptr::<RemoteObject, default_delete<RemoteObject>>::destroy::<(), (), ()>(&raw mut (*this).m_get);
        unique_ptr::<RemoteObject, default_delete<RemoteObject>>::destroy::<(), (), ()>(&raw mut (*this).m_value);
        String16::destroy(&raw mut (*this).m_name);
        ProtocolObject::<Self>::destroy(this as *mut ProtocolObject<Self>);
    }
}

rt::forward!(PrivatePropertyDescriptor as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

impl PrivatePropertyDescriptor {
    /// Defined below
    #[inline]
    pub unsafe fn set_name(this: *mut Self, value: *const String16) {
        String16::assign(&raw mut (*this).m_name, value);
    }

    /// Defined below
    #[inline]
    pub unsafe fn set_value(this: *mut Self, mut value: unique_ptr<RemoteObject, default_delete<RemoteObject>>) {
        let _value = rt::guard(&raw mut value);
        unique_ptr::<RemoteObject, default_delete<RemoteObject>>::assign_move::<(), (), ()>(
            &raw mut (*this).m_value,
            &raw mut value,
        );
    }

    /// Defined below
    #[inline]
    pub unsafe fn set_get(this: *mut Self, mut value: unique_ptr<RemoteObject, default_delete<RemoteObject>>) {
        let _value = rt::guard(&raw mut value);
        unique_ptr::<RemoteObject, default_delete<RemoteObject>>::assign_move::<(), (), ()>(
            &raw mut (*this).m_get,
            &raw mut value,
        );
    }

    /// Defined below
    #[inline]
    pub unsafe fn set_set(this: *mut Self, mut value: unique_ptr<RemoteObject, default_delete<RemoteObject>>) {
        let _value = rt::guard(&raw mut value);
        unique_ptr::<RemoteObject, default_delete<RemoteObject>>::assign_move::<(), (), ()>(
            &raw mut (*this).m_set,
            &raw mut value,
        );
    }

    /// Defined below
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self {
            base: ProtocolObject::<Self>::new(),
            m_name: String16::new(),
            m_value: unique_ptr::<RemoteObject, default_delete<RemoteObject>>::new(),
            m_get: unique_ptr::<RemoteObject, default_delete<RemoteObject>>::new(),
            m_set: unique_ptr::<RemoteObject, default_delete<RemoteObject>>::new(),
        };
        this.base.base.vptr = rt::table!(PRIVATE_PROPERTY_DESCRIPTOR_VTABLE);
        this
    }
}

impl CallArgument {
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const CallArgumentVtable)).delete)(this) }

    /// Defined below
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.base.vptr = rt::table!(CALL_ARGUMENT_VTABLE);
        OptionalString16::destroy(&raw mut (*this).m_object_id);
        OptionalString16::destroy(&raw mut (*this).m_unserializable_value);
        unique_ptr::<Value, default_delete<Value>>::destroy::<(), (), ()>(&raw mut (*this).m_value);
        ProtocolObject::<Self>::destroy(this as *mut ProtocolObject<Self>);
    }
}

rt::forward!(CallArgument as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

impl CallArgument {
    /// Defined below
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self {
            base: ProtocolObject::<Self>::new(),
            m_value: unique_ptr::<Value, default_delete<Value>>::new(),
            m_unserializable_value: OptionalString16::new(),
            m_object_id: OptionalString16::new(),
        };
        this.base.base.vptr = rt::table!(CALL_ARGUMENT_VTABLE);
        this
    }
}

rt::forward!(CallArgument as New: new() -> Self = Self::new);

impl ExecutionContextDescription {
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) {
        ((**(this as *const *const ExecutionContextDescriptionVtable)).delete)(this)
    }

    /// Defined below
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.base.vptr = rt::table!(EXECUTION_CONTEXT_DESCRIPTION_VTABLE);
        unique_ptr::<DictionaryValue, default_delete<DictionaryValue>>::destroy::<(), (), ()>(
            &raw mut (*this).m_aux_data,
        );
        String16::destroy(&raw mut (*this).m_unique_id);
        String16::destroy(&raw mut (*this).m_name);
        String16::destroy(&raw mut (*this).m_origin);
        ProtocolObject::<Self>::destroy(this as *mut ProtocolObject<Self>);
    }
}

rt::forward!(ExecutionContextDescription as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

impl ExecutionContextDescription {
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
    pub unsafe fn set_aux_data(
        this: *mut Self,
        mut value: unique_ptr<DictionaryValue, default_delete<DictionaryValue>>,
    ) {
        let _value = rt::guard(&raw mut value);
        unique_ptr::<DictionaryValue, default_delete<DictionaryValue>>::assign_move::<(), (), ()>(
            &raw mut (*this).m_aux_data,
            &raw mut value,
        );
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
        (*this).base.base.vptr = rt::table!(EXECUTION_CONTEXT_DESCRIPTION_VTABLE);
        (*this).m_origin = String16::new();
        (*this).m_name = String16::new();
        (*this).m_unique_id = String16::new();
        (*this).m_aux_data = unique_ptr::<DictionaryValue, default_delete<DictionaryValue>>::new();
        (*this).m_id = 0;
    }
}

impl ExceptionDetails {
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const ExceptionDetailsVtable)).delete)(this) }

    /// Defined below
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.base.vptr = rt::table!(EXCEPTION_DETAILS_VTABLE);
        unique_ptr::<DictionaryValue, default_delete<DictionaryValue>>::destroy::<(), (), ()>(
            &raw mut (*this).m_exception_meta_data,
        );
        unique_ptr::<RemoteObject, default_delete<RemoteObject>>::destroy::<(), (), ()>(&raw mut (*this).m_exception);
        unique_ptr::<StackTrace, default_delete<StackTrace>>::destroy::<(), (), ()>(&raw mut (*this).m_stack_trace);
        OptionalString16::destroy(&raw mut (*this).m_url);
        OptionalString16::destroy(&raw mut (*this).m_script_id);
        String16::destroy(&raw mut (*this).m_text);
        ProtocolObject::<Self>::destroy(this as *mut ProtocolObject<Self>);
    }
}

rt::forward!(ExceptionDetails as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

impl ExceptionDetails {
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
        OptionalString16::assign_v(&raw mut (*this).m_script_id, value);
    }

    /// Defined below
    #[inline]
    pub unsafe fn set_url(this: *mut Self, value: *const String16) {
        OptionalString16::assign_v(&raw mut (*this).m_url, value);
    }

    /// Defined below
    #[inline]
    pub unsafe fn set_stack_trace(this: *mut Self, mut value: unique_ptr<StackTrace, default_delete<StackTrace>>) {
        let _value = rt::guard(&raw mut value);
        unique_ptr::<StackTrace, default_delete<StackTrace>>::assign_move::<(), (), ()>(
            &raw mut (*this).m_stack_trace,
            &raw mut value,
        );
    }

    /// Defined below
    #[inline]
    pub unsafe fn set_exception(this: *mut Self, mut value: unique_ptr<RemoteObject, default_delete<RemoteObject>>) {
        let _value = rt::guard(&raw mut value);
        unique_ptr::<RemoteObject, default_delete<RemoteObject>>::assign_move::<(), (), ()>(
            &raw mut (*this).m_exception,
            &raw mut value,
        );
    }

    /// Defined below
    #[inline]
    pub unsafe fn set_execution_context_id(this: *mut Self, value: i32) {
        (*this).m_execution_context_id = optional::<i32>::from_v_ref(value);
    }

    /// Defined below
    #[inline]
    pub unsafe fn set_exception_meta_data(
        this: *mut Self,
        mut value: unique_ptr<DictionaryValue, default_delete<DictionaryValue>>,
    ) {
        let _value = rt::guard(&raw mut value);
        unique_ptr::<DictionaryValue, default_delete<DictionaryValue>>::assign_move::<(), (), ()>(
            &raw mut (*this).m_exception_meta_data,
            &raw mut value,
        );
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
        (*this).base.base.vptr = rt::table!(EXCEPTION_DETAILS_VTABLE);
        (*this).m_text = String16::new();
        (*this).m_script_id = OptionalString16::new();
        (*this).m_url = OptionalString16::new();
        (*this).m_stack_trace = unique_ptr::<StackTrace, default_delete<StackTrace>>::new();
        (*this).m_exception = unique_ptr::<RemoteObject, default_delete<RemoteObject>>::new();
        (*this).m_execution_context_id = optional::<i32>::new_2();
        (*this).m_exception_meta_data = unique_ptr::<DictionaryValue, default_delete<DictionaryValue>>::new();
        (*this).m_exception_id = 0;
        (*this).m_line_number = 0;
        (*this).m_column_number = 0;
    }
}

impl CallFrame {
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const CallFrameVtable)).delete)(this) }

    /// Defined below
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.base.vptr = rt::table!(CALL_FRAME_VTABLE);
        String16::destroy(&raw mut (*this).m_url);
        String16::destroy(&raw mut (*this).m_script_id);
        String16::destroy(&raw mut (*this).m_function_name);
        ProtocolObject::<Self>::destroy(this as *mut ProtocolObject<Self>);
    }
}

rt::forward!(CallFrame as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

impl CallFrame {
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
        (*this).base.base.vptr = rt::table!(CALL_FRAME_VTABLE);
        (*this).m_function_name = String16::new();
        (*this).m_script_id = String16::new();
        (*this).m_url = String16::new();
        (*this).m_line_number = 0;
        (*this).m_column_number = 0;
    }
}

rt::forward!(CallFrame as Construct: construct(this: *mut Self) = Self::construct);

impl StackTrace {
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const StackTraceVtable)).delete)(this) }

    /// Defined below
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base_protocol_object.base.vptr = rt::table!(STACK_TRACE_VTABLE);
        (*this).base_stack_trace.base.vptr = rt::table!(STACK_TRACE_VTABLE, 1);
        unique_ptr::<StackTraceId, default_delete<StackTraceId>>::destroy::<(), (), ()>(&raw mut (*this).m_parent_id);
        unique_ptr::<Self, default_delete<Self>>::destroy::<(), (), ()>(&raw mut (*this).m_parent);
        unique_ptr::<VectorCallFrame_2, default_delete<VectorCallFrame_2>>::destroy_4(&raw mut (*this).m_call_frames);
        OptionalString16::destroy(&raw mut (*this).m_description);
        Runtime::StackTrace::destroy(rt::base_after::<ProtocolObject<Self>, _, _>(this));
        ProtocolObject::<Self>::destroy(this as *mut ProtocolObject<Self>);
    }
}

rt::forward!(StackTrace as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

impl StackTrace {
    /// Defined below
    #[inline]
    pub unsafe fn set_description(this: *mut Self, value: *const String16) {
        OptionalString16::assign_v(&raw mut (*this).m_description, value);
    }

    /// Defined below
    #[inline]
    pub unsafe fn set_call_frames(
        this: *mut Self,
        mut value: unique_ptr<VectorCallFrame_2, default_delete<VectorCallFrame_2>>,
    ) {
        let _value = rt::guard(&raw mut value);
        unique_ptr::<VectorCallFrame_2, default_delete<VectorCallFrame_2>>::assign_move_vector(
            &raw mut (*this).m_call_frames,
            &raw mut value,
        );
    }

    /// Defined below
    #[inline]
    pub unsafe fn set_parent(this: *mut Self, mut value: unique_ptr<Self, default_delete<Self>>) {
        let _value = rt::guard(&raw mut value);
        unique_ptr::<Self, default_delete<Self>>::assign_move::<(), (), ()>(&raw mut (*this).m_parent, &raw mut value);
    }

    /// Defined below
    #[inline]
    pub unsafe fn set_parent_id(this: *mut Self, mut value: unique_ptr<StackTraceId, default_delete<StackTraceId>>) {
        let _value = rt::guard(&raw mut value);
        unique_ptr::<StackTraceId, default_delete<StackTraceId>>::assign_move::<(), (), ()>(
            &raw mut (*this).m_parent_id,
            &raw mut value,
        );
    }

    /// Defined below
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self {
            base_protocol_object: ProtocolObject::<Self>::new(),
            base_stack_trace: Runtime::StackTrace::new(),
            m_description: OptionalString16::new(),
            m_call_frames: unique_ptr::<VectorCallFrame_2, default_delete<VectorCallFrame_2>>::new(),
            m_parent: unique_ptr::<Self, default_delete<Self>>::new(),
            m_parent_id: unique_ptr::<StackTraceId, default_delete<StackTraceId>>::new(),
        };
        this.base_protocol_object.base.vptr = rt::table!(STACK_TRACE_VTABLE);
        this.base_stack_trace.base.vptr = rt::table!(STACK_TRACE_VTABLE, 1);
        this
    }
}

rt::forward!(StackTrace as New: new() -> Self = Self::new);

impl StackTraceId {
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const StackTraceIdVtable)).delete)(this) }

    /// Defined below
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base_protocol_object.base.vptr = rt::table!(STACK_TRACE_ID_VTABLE);
        (*this).base_stack_trace_id.base.vptr = rt::table!(STACK_TRACE_ID_VTABLE, 1);
        OptionalString16::destroy(&raw mut (*this).m_debugger_id);
        String16::destroy(&raw mut (*this).m_id);
        Runtime::StackTraceId::destroy(rt::base_after::<ProtocolObject<Self>, _, _>(this));
        ProtocolObject::<Self>::destroy(this as *mut ProtocolObject<Self>);
    }
}

rt::forward!(StackTraceId as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

impl StackTraceId {
    /// Defined below
    #[inline]
    pub unsafe fn set_id(this: *mut Self, value: *const String16) { String16::assign(&raw mut (*this).m_id, value); }

    /// Defined below
    #[inline]
    pub unsafe fn set_debugger_id(this: *mut Self, value: *const String16) {
        OptionalString16::assign_v(&raw mut (*this).m_debugger_id, value);
    }

    /// Defined below
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self {
            base_protocol_object: ProtocolObject::<Self>::new(),
            base_stack_trace_id: Runtime::StackTraceId::new(),
            m_id: String16::new(),
            m_debugger_id: OptionalString16::new(),
        };
        this.base_protocol_object.base.vptr = rt::table!(STACK_TRACE_ID_VTABLE);
        this.base_stack_trace_id.base.vptr = rt::table!(STACK_TRACE_ID_VTABLE, 1);
        this
    }
}

rt::forward!(StackTraceId as New: new() -> Self = Self::new);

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
pub struct AwaitPromiseCallback {
    pub vptr: *const rt::Table,
}

impl AwaitPromiseCallback {
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const AwaitPromiseCallbackVtable)).delete)(this) }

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
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const CallFunctionOnCallbackVtable)).delete)(this) }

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
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const BackendEvaluateCallbackVtable)).delete)(this) }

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
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const RunScriptCallbackVtable)).delete)(this) }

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
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) {
        ((**(this as *const *const TerminateExecutionCallbackVtable)).delete)(this)
    }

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
    pub unsafe fn new() -> Self { Self { vptr: rt::table!(AWAIT_PROMISE_CALLBACK_VTABLE) } }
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
    pub unsafe fn new() -> Self { Self { vptr: rt::table!(CALL_FUNCTION_ON_CALLBACK_VTABLE) } }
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
    pub unsafe fn new() -> Self { Self { vptr: rt::table!(BACKEND_EVALUATE_CALLBACK_VTABLE) } }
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
    pub unsafe fn new() -> Self { Self { vptr: rt::table!(RUN_SCRIPT_CALLBACK_VTABLE) } }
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
    pub unsafe fn new() -> Self { Self { vptr: rt::table!(TERMINATE_EXECUTION_CALLBACK_VTABLE) } }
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
        *mut OptionalString16,
        usize,
        u16,
        u16,
        u16,
        u16,
        u16,
        usize,
        *mut OptionalString16,
        u16,
        *mut OptionalString16,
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
        *mut OptionalString16,
        *mut unique_ptr<ExceptionDetails, default_delete<ExceptionDetails>>,
    ),
    pub disable: unsafe fn(*mut DispatchResponse, *mut Backend),
    pub discard_console_entries: unsafe fn(*mut DispatchResponse, *mut Backend),
    pub enable: unsafe fn(*mut DispatchResponse, *mut Backend),
    pub evaluate: unsafe fn(
        *mut Backend,
        *const String16,
        *mut OptionalString16,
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
        *mut OptionalString16,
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
        *mut unique_ptr<VectorPropertyDescriptor, default_delete<VectorPropertyDescriptor>>,
        *mut unique_ptr<VectorInternalPropertyDescriptor, default_delete<VectorInternalPropertyDescriptor>>,
        *mut unique_ptr<VectorPrivatePropertyDescriptor, default_delete<VectorPrivatePropertyDescriptor>>,
        *mut unique_ptr<ExceptionDetails, default_delete<ExceptionDetails>>,
    ),
    pub global_lexical_scope_names: unsafe fn(*mut DispatchResponse, *mut Backend, usize, *mut UniquePtrString16Vector),
    pub query_objects: unsafe fn(
        *mut DispatchResponse,
        *mut Backend,
        *const String16,
        *mut OptionalString16,
        *mut unique_ptr<RemoteObject, default_delete<RemoteObject>>,
    ),
    pub release_object: unsafe fn(*mut DispatchResponse, *mut Backend, *const String16),
    pub release_object_group: unsafe fn(*mut DispatchResponse, *mut Backend, *const String16),
    pub run_if_waiting_for_debugger: unsafe fn(*mut DispatchResponse, *mut Backend),
    pub run_script:
        unsafe fn(*mut Backend, *const String16, usize, *mut OptionalString16, u16, u16, u16, u16, u16, usize),
    pub set_custom_object_formatter_enabled: unsafe fn(*mut DispatchResponse, *mut Backend, bool),
    pub set_max_call_stack_size_to_capture: unsafe fn(*mut DispatchResponse, *mut Backend, i32),
    pub terminate_execution: unsafe fn(*mut Backend, usize),
    pub add_binding: unsafe fn(*mut DispatchResponse, *mut Backend, *const String16, usize, *mut OptionalString16),
    pub remove_binding: unsafe fn(*mut DispatchResponse, *mut Backend, *const String16),
    pub get_exception_details: unsafe fn(
        *mut DispatchResponse,
        *mut Backend,
        *const String16,
        *mut unique_ptr<ExceptionDetails, default_delete<ExceptionDetails>>,
    ),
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

rt::forward!(AwaitPromiseCallback as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);
rt::forward!(CallFunctionOnCallback as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);
rt::forward!(BackendEvaluateCallback as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);
rt::forward!(RunScriptCallback as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);
rt::forward!(TerminateExecutionCallback as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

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
                rt::len(DESERIALIZER_DESCRIPTOR_FIELDS.p()),
            );
            S_DESC_GUARD.end();
        }
        S_DESC.p()
    }
}

rt::forward!(SerializationOptions as DeserializerDescriptor_2: deserializer_descriptor() -> *const DeserializerDescriptor = Self::deserializer_descriptor);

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
    pub unsafe fn append_serialized(this: *const Self, bytes: *mut vector<u8, allocator<u8>>) {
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
                rt::len(DEEP_SERIALIZED_VALUE_DESERIALIZER_DESCRIPTOR_FIELDS.p()),
            );
            DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.end();
        }
        DESERIALIZER_DESCRIPTOR_S_DESC.p()
    }
}

rt::forward!(DeepSerializedValue as DeserializerDescriptor_2: deserializer_descriptor() -> *const DeserializerDescriptor = Self::deserializer_descriptor);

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
        ProtocolTypeTraitsOptional::<OptionalString16>::deserialize(
            __state,
            &raw mut (*(__obj as *mut DeepSerializedValue)).m_object_id,
        )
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
    pub unsafe fn append_serialized(this: *const Self, bytes: *mut vector<u8, allocator<u8>>) {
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

rt::forward!(DeepSerializedValue as AppendSerialized: append_serialized(this: *const Self, bytes: *mut vector<u8, allocator<u8>>) = Self::append_serialized);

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
                rt::len(REMOTE_OBJECT_DESERIALIZER_DESCRIPTOR_FIELDS.p()),
            );
            REMOTE_OBJECT_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.end();
        }
        REMOTE_OBJECT_DESERIALIZER_DESCRIPTOR_S_DESC.p()
    }
}

rt::forward!(RemoteObject as DeserializerDescriptor_2: deserializer_descriptor() -> *const DeserializerDescriptor = Self::deserializer_descriptor);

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
        ProtocolTypeTraitsOptional::<OptionalString16>::deserialize(
            __state,
            &raw mut (*(__obj as *mut RemoteObject)).m_class_name,
        )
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
        ProtocolTypeTraitsUniquePtr::<unique_ptr<CustomPreview, default_delete<CustomPreview>>>::deserialize(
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
        ProtocolTypeTraitsUniquePtr::<unique_ptr<DeepSerializedValue, default_delete<DeepSerializedValue>>>::deserialize(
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
        ProtocolTypeTraitsOptional::<OptionalString16>::deserialize(
            __state,
            &raw mut (*(__obj as *mut RemoteObject)).m_description,
        )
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
        ProtocolTypeTraitsOptional::<OptionalString16>::deserialize(
            __state,
            &raw mut (*(__obj as *mut RemoteObject)).m_object_id,
        )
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
        ProtocolTypeTraitsUniquePtr::<unique_ptr<ObjectPreview, default_delete<ObjectPreview>>>::deserialize_2(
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
        ProtocolTypeTraitsOptional::<OptionalString16>::deserialize(
            __state,
            &raw mut (*(__obj as *mut RemoteObject)).m_subtype,
        )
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
        ProtocolTypeTraitsOptional::<OptionalString16>::deserialize(
            __state,
            &raw mut (*(__obj as *mut RemoteObject)).m_unserializable_value,
        )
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
    pub unsafe fn append_serialized(this: *const Self, bytes: *mut vector<u8, allocator<u8>>) {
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

rt::forward!(RemoteObject as AppendSerialized: append_serialized(this: *const Self, bytes: *mut vector<u8, allocator<u8>>) = Self::append_serialized);

impl Runtime::RemoteObject {
    pub unsafe fn from_binary(data: *const u8, length: usize) -> unique_ptr<Self, default_delete<Self>> {
        unique_ptr::from_unique_ptr_2::<RemoteObject, ProtocolObject<RemoteObject>>(
            &mut rt::scoped(DeserializableProtocolObject::<RemoteObject>::from_binary_remote_object(data, length)).0,
        )
    }
}

impl CustomPreview {
    pub unsafe fn deserializer_descriptor() -> *const DeserializerDescriptor {
        if CUSTOM_PREVIEW_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.begin() {
            DeserializerDescriptor::construct(
                CUSTOM_PREVIEW_DESERIALIZER_DESCRIPTOR_S_DESC.start(),
                CUSTOM_PREVIEW_DESERIALIZER_DESCRIPTOR_FIELDS.p() as *const DeserializerDescriptorField,
                rt::len(CUSTOM_PREVIEW_DESERIALIZER_DESCRIPTOR_FIELDS.p()),
            );
            CUSTOM_PREVIEW_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.end();
        }
        CUSTOM_PREVIEW_DESERIALIZER_DESCRIPTOR_S_DESC.p()
    }
}

rt::forward!(CustomPreview as DeserializerDescriptor_2: deserializer_descriptor() -> *const DeserializerDescriptor = Self::deserializer_descriptor);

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
        ProtocolTypeTraitsOptional::<OptionalString16>::deserialize(
            __state,
            &raw mut (*(__obj as *mut CustomPreview)).m_body_getter_id,
        )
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
    pub unsafe fn append_serialized(this: *const Self, bytes: *mut vector<u8, allocator<u8>>) {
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

rt::forward!(CustomPreview as AppendSerialized: append_serialized(this: *const Self, bytes: *mut vector<u8, allocator<u8>>) = Self::append_serialized);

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
                rt::len(OBJECT_PREVIEW_DESERIALIZER_DESCRIPTOR_FIELDS.p()),
            );
            OBJECT_PREVIEW_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.end();
        }
        OBJECT_PREVIEW_DESERIALIZER_DESCRIPTOR_S_DESC.p()
    }
}

rt::forward!(ObjectPreview as DeserializerDescriptor_2: deserializer_descriptor() -> *const DeserializerDescriptor = Self::deserializer_descriptor);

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
        ProtocolTypeTraitsOptional::<OptionalString16>::deserialize(
            __state,
            &raw mut (*(__obj as *mut ObjectPreview)).m_description,
        )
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
        ProtocolTypeTraitsUniquePtrVectorUniquePtr::<unique_ptr<VectorEntryPreview, default_delete<VectorEntryPreview>>>::deserialize(__state, &raw mut (*(__obj as *mut ObjectPreview)).m_entries)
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
        ProtocolTypeTraitsUniquePtrVectorUniquePtr::<
            unique_ptr<VectorPropertyPreview, default_delete<VectorPropertyPreview>>,
        >::deserialize_unique_ptr_vector_unique_ptr_ptr(
            __state, &raw mut (*(__obj as *mut ObjectPreview)).m_properties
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
        ProtocolTypeTraitsOptional::<OptionalString16>::deserialize(
            __state,
            &raw mut (*(__obj as *mut ObjectPreview)).m_subtype,
        )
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
    pub unsafe fn append_serialized(this: *const Self, bytes: *mut vector<u8, allocator<u8>>) {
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

rt::forward!(ObjectPreview as AppendSerialized: append_serialized(this: *const Self, bytes: *mut vector<u8, allocator<u8>>) = Self::append_serialized);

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
                rt::len(PROPERTY_PREVIEW_DESERIALIZER_DESCRIPTOR_FIELDS.p()),
            );
            PROPERTY_PREVIEW_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.end();
        }
        PROPERTY_PREVIEW_DESERIALIZER_DESCRIPTOR_S_DESC.p()
    }
}

rt::forward!(PropertyPreview as DeserializerDescriptor_2: deserializer_descriptor() -> *const DeserializerDescriptor = Self::deserializer_descriptor);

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
        ProtocolTypeTraitsOptional::<OptionalString16>::deserialize(
            __state,
            &raw mut (*(__obj as *mut PropertyPreview)).m_subtype,
        )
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
        ProtocolTypeTraitsOptional::<OptionalString16>::deserialize(
            __state,
            &raw mut (*(__obj as *mut PropertyPreview)).m_value,
        )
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
        ProtocolTypeTraitsUniquePtr::<unique_ptr<ObjectPreview, default_delete<ObjectPreview>>>::deserialize_2(
            __state,
            &raw mut (*(__obj as *mut PropertyPreview)).m_value_preview,
        )
    }
}

pub static PROPERTY_PREVIEW_DESERIALIZER_DESCRIPTOR_S_DESC: rt::Late<DeserializerDescriptor> = rt::Late::zeroed();

pub static PROPERTY_PREVIEW_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl PropertyPreview {
    pub unsafe fn append_serialized(this: *const Self, bytes: *mut vector<u8, allocator<u8>>) {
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

rt::forward!(PropertyPreview as AppendSerialized: append_serialized(this: *const Self, bytes: *mut vector<u8, allocator<u8>>) = Self::append_serialized);

impl EntryPreview {
    pub unsafe fn deserializer_descriptor() -> *const DeserializerDescriptor {
        if ENTRY_PREVIEW_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.begin() {
            DeserializerDescriptor::construct(
                ENTRY_PREVIEW_DESERIALIZER_DESCRIPTOR_S_DESC.start(),
                ENTRY_PREVIEW_DESERIALIZER_DESCRIPTOR_FIELDS.p() as *const DeserializerDescriptorField,
                rt::len(ENTRY_PREVIEW_DESERIALIZER_DESCRIPTOR_FIELDS.p()),
            );
            ENTRY_PREVIEW_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.end();
        }
        ENTRY_PREVIEW_DESERIALIZER_DESCRIPTOR_S_DESC.p()
    }
}

rt::forward!(EntryPreview as DeserializerDescriptor_2: deserializer_descriptor() -> *const DeserializerDescriptor = Self::deserializer_descriptor);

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
        ProtocolTypeTraitsUniquePtr::<unique_ptr<ObjectPreview, default_delete<ObjectPreview>>>::deserialize_2(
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
        ProtocolTypeTraitsUniquePtr::<unique_ptr<ObjectPreview, default_delete<ObjectPreview>>>::deserialize_2(
            __state,
            &raw mut (*(__obj as *mut EntryPreview)).m_value,
        )
    }
}

pub static ENTRY_PREVIEW_DESERIALIZER_DESCRIPTOR_S_DESC: rt::Late<DeserializerDescriptor> = rt::Late::zeroed();

pub static ENTRY_PREVIEW_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl EntryPreview {
    pub unsafe fn append_serialized(this: *const Self, bytes: *mut vector<u8, allocator<u8>>) {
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

rt::forward!(EntryPreview as AppendSerialized: append_serialized(this: *const Self, bytes: *mut vector<u8, allocator<u8>>) = Self::append_serialized);

impl PropertyDescriptor {
    pub unsafe fn deserializer_descriptor() -> *const DeserializerDescriptor {
        if PROPERTY_DESCRIPTOR_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.begin() {
            DeserializerDescriptor::construct(
                PROPERTY_DESCRIPTOR_DESERIALIZER_DESCRIPTOR_S_DESC.start(),
                PROPERTY_DESCRIPTOR_DESERIALIZER_DESCRIPTOR_FIELDS.p() as *const DeserializerDescriptorField,
                rt::len(PROPERTY_DESCRIPTOR_DESERIALIZER_DESCRIPTOR_FIELDS.p()),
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
        ProtocolTypeTraitsUniquePtr::<unique_ptr<RemoteObject, default_delete<RemoteObject>>>::deserialize_2(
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
        ProtocolTypeTraitsUniquePtr::<unique_ptr<RemoteObject, default_delete<RemoteObject>>>::deserialize_2(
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
        ProtocolTypeTraitsUniquePtr::<unique_ptr<RemoteObject, default_delete<RemoteObject>>>::deserialize_2(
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
        ProtocolTypeTraitsUniquePtr::<unique_ptr<RemoteObject, default_delete<RemoteObject>>>::deserialize_2(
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
    pub unsafe fn append_serialized(this: *const Self, bytes: *mut vector<u8, allocator<u8>>) {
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

rt::forward!(PropertyDescriptor as AppendSerialized: append_serialized(this: *const Self, bytes: *mut vector<u8, allocator<u8>>) = Self::append_serialized);

impl InternalPropertyDescriptor {
    pub unsafe fn deserializer_descriptor() -> *const DeserializerDescriptor {
        if INTERNAL_PROPERTY_DESCRIPTOR_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.begin() {
            DeserializerDescriptor::construct(
                INTERNAL_PROPERTY_DESCRIPTOR_DESERIALIZER_DESCRIPTOR_S_DESC.start(),
                INTERNAL_PROPERTY_DESCRIPTOR_DESERIALIZER_DESCRIPTOR_FIELDS.p() as *const DeserializerDescriptorField,
                rt::len(INTERNAL_PROPERTY_DESCRIPTOR_DESERIALIZER_DESCRIPTOR_FIELDS.p()),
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
        ProtocolTypeTraitsUniquePtr::<unique_ptr<RemoteObject, default_delete<RemoteObject>>>::deserialize_2(
            __state,
            &raw mut (*(__obj as *mut InternalPropertyDescriptor)).m_value,
        )
    }
}

pub static INTERNAL_PROPERTY_DESCRIPTOR_DESERIALIZER_DESCRIPTOR_S_DESC: rt::Late<DeserializerDescriptor> =
    rt::Late::zeroed();

pub static INTERNAL_PROPERTY_DESCRIPTOR_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl InternalPropertyDescriptor {
    pub unsafe fn append_serialized(this: *const Self, bytes: *mut vector<u8, allocator<u8>>) {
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

rt::forward!(InternalPropertyDescriptor as AppendSerialized: append_serialized(this: *const Self, bytes: *mut vector<u8, allocator<u8>>) = Self::append_serialized);

impl PrivatePropertyDescriptor {
    pub unsafe fn deserializer_descriptor() -> *const DeserializerDescriptor {
        if PRIVATE_PROPERTY_DESCRIPTOR_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.begin() {
            DeserializerDescriptor::construct(
                PRIVATE_PROPERTY_DESCRIPTOR_DESERIALIZER_DESCRIPTOR_S_DESC.start(),
                PRIVATE_PROPERTY_DESCRIPTOR_DESERIALIZER_DESCRIPTOR_FIELDS.p() as *const DeserializerDescriptorField,
                rt::len(PRIVATE_PROPERTY_DESCRIPTOR_DESERIALIZER_DESCRIPTOR_FIELDS.p()),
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
        ProtocolTypeTraitsUniquePtr::<unique_ptr<RemoteObject, default_delete<RemoteObject>>>::deserialize_2(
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
        ProtocolTypeTraitsUniquePtr::<unique_ptr<RemoteObject, default_delete<RemoteObject>>>::deserialize_2(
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
        ProtocolTypeTraitsUniquePtr::<unique_ptr<RemoteObject, default_delete<RemoteObject>>>::deserialize_2(
            __state,
            &raw mut (*(__obj as *mut PrivatePropertyDescriptor)).m_value,
        )
    }
}

pub static PRIVATE_PROPERTY_DESCRIPTOR_DESERIALIZER_DESCRIPTOR_S_DESC: rt::Late<DeserializerDescriptor> =
    rt::Late::zeroed();

pub static PRIVATE_PROPERTY_DESCRIPTOR_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl PrivatePropertyDescriptor {
    pub unsafe fn append_serialized(this: *const Self, bytes: *mut vector<u8, allocator<u8>>) {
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

rt::forward!(PrivatePropertyDescriptor as AppendSerialized: append_serialized(this: *const Self, bytes: *mut vector<u8, allocator<u8>>) = Self::append_serialized);

impl CallArgument {
    pub unsafe fn deserializer_descriptor() -> *const DeserializerDescriptor {
        if CALL_ARGUMENT_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.begin() {
            DeserializerDescriptor::construct(
                CALL_ARGUMENT_DESERIALIZER_DESCRIPTOR_S_DESC.start(),
                CALL_ARGUMENT_DESERIALIZER_DESCRIPTOR_FIELDS.p() as *const DeserializerDescriptorField,
                rt::len(CALL_ARGUMENT_DESERIALIZER_DESCRIPTOR_FIELDS.p()),
            );
            CALL_ARGUMENT_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.end();
        }
        CALL_ARGUMENT_DESERIALIZER_DESCRIPTOR_S_DESC.p()
    }
}

rt::forward!(CallArgument as DeserializerDescriptor_2: deserializer_descriptor() -> *const DeserializerDescriptor = Self::deserializer_descriptor);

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
        ProtocolTypeTraitsOptional::<OptionalString16>::deserialize(
            __state,
            &raw mut (*(__obj as *mut CallArgument)).m_object_id,
        )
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
        ProtocolTypeTraitsOptional::<OptionalString16>::deserialize(
            __state,
            &raw mut (*(__obj as *mut CallArgument)).m_unserializable_value,
        )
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
    pub unsafe fn append_serialized(this: *const Self, bytes: *mut vector<u8, allocator<u8>>) {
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
                rt::len(EXECUTION_CONTEXT_DESCRIPTION_DESERIALIZER_DESCRIPTOR_FIELDS.p()),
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
    pub unsafe fn append_serialized(this: *const Self, bytes: *mut vector<u8, allocator<u8>>) {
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

rt::forward!(ExecutionContextDescription as AppendSerialized: append_serialized(this: *const Self, bytes: *mut vector<u8, allocator<u8>>) = Self::append_serialized);

impl ExceptionDetails {
    pub unsafe fn deserializer_descriptor() -> *const DeserializerDescriptor {
        if EXCEPTION_DETAILS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.begin() {
            DeserializerDescriptor::construct(
                EXCEPTION_DETAILS_DESERIALIZER_DESCRIPTOR_S_DESC.start(),
                EXCEPTION_DETAILS_DESERIALIZER_DESCRIPTOR_FIELDS.p() as *const DeserializerDescriptorField,
                rt::len(EXCEPTION_DETAILS_DESERIALIZER_DESCRIPTOR_FIELDS.p()),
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
        ProtocolTypeTraitsUniquePtr::<unique_ptr<RemoteObject, default_delete<RemoteObject>>>::deserialize_2(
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
        ProtocolTypeTraitsOptional::<OptionalString16>::deserialize(
            __state,
            &raw mut (*(__obj as *mut ExceptionDetails)).m_script_id,
        )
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
        ProtocolTypeTraitsUniquePtr::<unique_ptr<StackTrace, default_delete<StackTrace>>>::deserialize(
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
        ProtocolTypeTraitsOptional::<OptionalString16>::deserialize(
            __state,
            &raw mut (*(__obj as *mut ExceptionDetails)).m_url,
        )
    }
}

pub static EXCEPTION_DETAILS_DESERIALIZER_DESCRIPTOR_S_DESC: rt::Late<DeserializerDescriptor> = rt::Late::zeroed();

pub static EXCEPTION_DETAILS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl ExceptionDetails {
    pub unsafe fn append_serialized(this: *const Self, bytes: *mut vector<u8, allocator<u8>>) {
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

rt::forward!(ExceptionDetails as AppendSerialized: append_serialized(this: *const Self, bytes: *mut vector<u8, allocator<u8>>) = Self::append_serialized);

impl CallFrame {
    pub unsafe fn deserializer_descriptor() -> *const DeserializerDescriptor {
        if CALL_FRAME_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.begin() {
            DeserializerDescriptor::construct(
                CALL_FRAME_DESERIALIZER_DESCRIPTOR_S_DESC.start(),
                CALL_FRAME_DESERIALIZER_DESCRIPTOR_FIELDS.p() as *const DeserializerDescriptorField,
                rt::len(CALL_FRAME_DESERIALIZER_DESCRIPTOR_FIELDS.p()),
            );
            CALL_FRAME_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.end();
        }
        CALL_FRAME_DESERIALIZER_DESCRIPTOR_S_DESC.p()
    }
}

rt::forward!(CallFrame as DeserializerDescriptor_2: deserializer_descriptor() -> *const DeserializerDescriptor = Self::deserializer_descriptor);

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
    pub unsafe fn append_serialized(this: *const Self, bytes: *mut vector<u8, allocator<u8>>) {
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

rt::forward!(CallFrame as AppendSerialized: append_serialized(this: *const Self, bytes: *mut vector<u8, allocator<u8>>) = Self::append_serialized);

impl StackTrace {
    pub unsafe fn deserializer_descriptor() -> *const DeserializerDescriptor {
        if STACK_TRACE_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.begin() {
            DeserializerDescriptor::construct(
                STACK_TRACE_DESERIALIZER_DESCRIPTOR_S_DESC.start(),
                STACK_TRACE_DESERIALIZER_DESCRIPTOR_FIELDS.p() as *const DeserializerDescriptorField,
                rt::len(STACK_TRACE_DESERIALIZER_DESCRIPTOR_FIELDS.p()),
            );
            STACK_TRACE_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.end();
        }
        STACK_TRACE_DESERIALIZER_DESCRIPTOR_S_DESC.p()
    }
}

rt::forward!(StackTrace as DeserializerDescriptor_2: deserializer_descriptor() -> *const DeserializerDescriptor = Self::deserializer_descriptor);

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
        ProtocolTypeTraitsUniquePtrVectorUniquePtr::<unique_ptr<VectorCallFrame_2, default_delete<VectorCallFrame_2>>>::deserialize_unique_ptr_vector_unique_ptr_ptr(__state, &raw mut (*(__obj as *mut StackTrace)).m_call_frames)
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
        ProtocolTypeTraitsOptional::<OptionalString16>::deserialize(
            __state,
            &raw mut (*(__obj as *mut StackTrace)).m_description,
        )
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
        ProtocolTypeTraitsUniquePtr::<unique_ptr<StackTrace, default_delete<StackTrace>>>::deserialize(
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
        ProtocolTypeTraitsUniquePtr::<unique_ptr<StackTraceId, default_delete<StackTraceId>>>::deserialize(
            __state,
            &raw mut (*(__obj as *mut StackTrace)).m_parent_id,
        )
    }
}

pub static STACK_TRACE_DESERIALIZER_DESCRIPTOR_S_DESC: rt::Late<DeserializerDescriptor> = rt::Late::zeroed();

pub static STACK_TRACE_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl StackTrace {
    pub unsafe fn append_serialized(this: *const Self, bytes: *mut vector<u8, allocator<u8>>) {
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

rt::forward!(StackTrace as AppendSerialized: append_serialized(this: *const Self, bytes: *mut vector<u8, allocator<u8>>) = Self::append_serialized);

impl Runtime::StackTrace {
    pub unsafe fn from_binary(data: *const u8, length: usize) -> unique_ptr<Self, default_delete<Self>> {
        unique_ptr::from_unique_ptr_2::<StackTrace, ProtocolObject<StackTrace>>(
            &mut rt::scoped(DeserializableProtocolObject::<StackTrace>::from_binary(data, length)).0,
        )
    }
}

impl StackTraceId {
    pub unsafe fn deserializer_descriptor() -> *const DeserializerDescriptor {
        if STACK_TRACE_ID_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.begin() {
            DeserializerDescriptor::construct(
                STACK_TRACE_ID_DESERIALIZER_DESCRIPTOR_S_DESC.start(),
                STACK_TRACE_ID_DESERIALIZER_DESCRIPTOR_FIELDS.p() as *const DeserializerDescriptorField,
                rt::len(STACK_TRACE_ID_DESERIALIZER_DESCRIPTOR_FIELDS.p()),
            );
            STACK_TRACE_ID_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.end();
        }
        STACK_TRACE_ID_DESERIALIZER_DESCRIPTOR_S_DESC.p()
    }
}

rt::forward!(StackTraceId as DeserializerDescriptor_2: deserializer_descriptor() -> *const DeserializerDescriptor = Self::deserializer_descriptor);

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
        ProtocolTypeTraitsOptional::<OptionalString16>::deserialize(
            __state,
            &raw mut (*(__obj as *mut StackTraceId)).m_debugger_id,
        )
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
    pub unsafe fn append_serialized(this: *const Self, bytes: *mut vector<u8, allocator<u8>>) {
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

rt::forward!(StackTraceId as AppendSerialized: append_serialized(this: *const Self, bytes: *mut vector<u8, allocator<u8>>) = Self::append_serialized);

impl Runtime::StackTraceId {
    pub unsafe fn from_binary(data: *const u8, length: usize) -> unique_ptr<Self, default_delete<Self>> {
        unique_ptr::from_unique_ptr_2::<StackTraceId, ProtocolObject<StackTraceId>>(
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
        FrontendChannel::send_protocol_notification(
            (*this).frontend_channel,
            create_notification(c"Runtime.bindingCalled".as_ptr(), ObjectSerializer::finish(serializer)),
        );
    }

    pub unsafe fn console_api_called(
        this: *mut Self,
        type_: *const String16,
        mut args: unique_ptr<VectorRemoteObject, default_delete<VectorRemoteObject>>,
        execution_context_id: i32,
        timestamp: f64,
        mut stack_trace: unique_ptr<StackTrace, default_delete<StackTrace>>,
        context: *mut OptionalString16,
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
            unique_ptr<VectorRemoteObject, default_delete<VectorRemoteObject>>,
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
        ObjectSerializer::add_field::<
            unique_ptr<StackTrace, default_delete<StackTrace>>,
            StackTrace,
            protocol_core::ProtocolTypeTraits<StackTrace>,
        >(serializer, make_span::<11>(rt::literal(b"stackTrace\0")), stack_trace);
        ObjectSerializer::add_field_optional_2::<String16, ProtocolTypeTraitsString16>(
            serializer,
            make_span::<8>(rt::literal(b"context\0")),
            context,
        );
        FrontendChannel::send_protocol_notification(
            (*this).frontend_channel,
            create_notification(c"Runtime.consoleAPICalled".as_ptr(), ObjectSerializer::finish(serializer)),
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
        FrontendChannel::send_protocol_notification(
            (*this).frontend_channel,
            create_notification(c"Runtime.exceptionRevoked".as_ptr(), ObjectSerializer::finish(serializer)),
        );
    }

    pub unsafe fn exception_thrown(
        this: *mut Self,
        timestamp: f64,
        mut exception_details: unique_ptr<ExceptionDetails, default_delete<ExceptionDetails>>,
    ) {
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
            unique_ptr<ExceptionDetails, default_delete<ExceptionDetails>>,
            ExceptionDetails,
            protocol_core::ProtocolTypeTraits<ExceptionDetails>,
        >(serializer, make_span::<17>(rt::literal(b"exceptionDetails\0")), exception_details);
        FrontendChannel::send_protocol_notification(
            (*this).frontend_channel,
            create_notification(c"Runtime.exceptionThrown".as_ptr(), ObjectSerializer::finish(serializer)),
        );
    }

    pub unsafe fn execution_context_created(
        this: *mut Self,
        mut context: unique_ptr<ExecutionContextDescription, default_delete<ExecutionContextDescription>>,
    ) {
        let _context = rt::guard(&raw mut context);
        if (*this).frontend_channel.is_null() {
            return;
        }
        rt::object!(serializer = ObjectSerializer::construct());
        ObjectSerializer::add_field::<
            unique_ptr<ExecutionContextDescription, default_delete<ExecutionContextDescription>>,
            ExecutionContextDescription,
            protocol_core::ProtocolTypeTraits<ExecutionContextDescription>,
        >(serializer, make_span::<8>(rt::literal(b"context\0")), context);
        FrontendChannel::send_protocol_notification(
            (*this).frontend_channel,
            create_notification(c"Runtime.executionContextCreated".as_ptr(), ObjectSerializer::finish(serializer)),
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
        FrontendChannel::send_protocol_notification(
            (*this).frontend_channel,
            create_notification(c"Runtime.executionContextDestroyed".as_ptr(), ObjectSerializer::finish(serializer)),
        );
    }

    pub unsafe fn execution_contexts_cleared(this: *mut Self) {
        if (*this).frontend_channel.is_null() {
            return;
        }
        FrontendChannel::send_protocol_notification(
            (*this).frontend_channel,
            create_notification(
                c"Runtime.executionContextsCleared".as_ptr(),
                unique_ptr::<Serializable, default_delete<Serializable>>::from_mutrtcvoid(std::ptr::null_mut::<
                    rt::c_void,
                >()),
            ),
        );
    }

    pub unsafe fn inspect_requested(
        this: *mut Self,
        mut object: unique_ptr<RemoteObject, default_delete<RemoteObject>>,
        mut hints: unique_ptr<DictionaryValue, default_delete<DictionaryValue>>,
        execution_context_id: optional<i32>,
    ) {
        let _object = rt::guard(&raw mut object);
        let _hints = rt::guard(&raw mut hints);
        if (*this).frontend_channel.is_null() {
            return;
        }
        rt::object!(serializer = ObjectSerializer::construct());
        ObjectSerializer::add_field::<
            unique_ptr<RemoteObject, default_delete<RemoteObject>>,
            RemoteObject,
            protocol_core::ProtocolTypeTraits<RemoteObject>,
        >(serializer, make_span::<7>(rt::literal(b"object\0")), object);
        ObjectSerializer::add_field_dictionary_value(serializer, make_span::<6>(rt::literal(b"hints\0")), hints);
        ObjectSerializer::add_field_optional::<i32, ProtocolTypeTraitsI32>(
            serializer,
            make_span::<19>(rt::literal(b"executionContextId\0")),
            &raw const execution_context_id,
        );
        FrontendChannel::send_protocol_notification(
            (*this).frontend_channel,
            create_notification(c"Runtime.inspectRequested".as_ptr(), ObjectSerializer::finish(serializer)),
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
                    span_from(c"addBinding".as_ptr()),
                    &mut rt::MemberFn::new(
                        DomainDispatcherImpl::add_binding as unsafe fn(*mut DomainDispatcherImpl, *mut Dispatchable),
                    ),
                ),
                pair::<span<u8, *const u8>, rt::MemberFn>::with_u1_2(
                    span_from(c"awaitPromise".as_ptr()),
                    &mut rt::MemberFn::new(
                        DomainDispatcherImpl::await_promise as unsafe fn(*mut DomainDispatcherImpl, *mut Dispatchable),
                    ),
                ),
                pair::<span<u8, *const u8>, rt::MemberFn>::with_u1_2(
                    span_from(c"callFunctionOn".as_ptr()),
                    &mut rt::MemberFn::new(
                        DomainDispatcherImpl::call_function_on
                            as unsafe fn(*mut DomainDispatcherImpl, *mut Dispatchable),
                    ),
                ),
                pair::<span<u8, *const u8>, rt::MemberFn>::with_u1_2(
                    span_from(c"compileScript".as_ptr()),
                    &mut rt::MemberFn::new(
                        DomainDispatcherImpl::compile_script as unsafe fn(*mut DomainDispatcherImpl, *mut Dispatchable),
                    ),
                ),
                pair::<span<u8, *const u8>, rt::MemberFn>::with_u1_2(
                    span_from(c"disable".as_ptr()),
                    &mut rt::MemberFn::new(
                        DomainDispatcherImpl::disable as unsafe fn(*mut DomainDispatcherImpl, *mut Dispatchable),
                    ),
                ),
                pair::<span<u8, *const u8>, rt::MemberFn>::with_u1_2(
                    span_from(c"discardConsoleEntries".as_ptr()),
                    &mut rt::MemberFn::new(
                        DomainDispatcherImpl::discard_console_entries
                            as unsafe fn(*mut DomainDispatcherImpl, *mut Dispatchable),
                    ),
                ),
                pair::<span<u8, *const u8>, rt::MemberFn>::with_u1_2(
                    span_from(c"enable".as_ptr()),
                    &mut rt::MemberFn::new(
                        DomainDispatcherImpl::enable as unsafe fn(*mut DomainDispatcherImpl, *mut Dispatchable),
                    ),
                ),
                pair::<span<u8, *const u8>, rt::MemberFn>::with_u1_2(
                    span_from(c"evaluate".as_ptr()),
                    &mut rt::MemberFn::new(
                        DomainDispatcherImpl::evaluate as unsafe fn(*mut DomainDispatcherImpl, *mut Dispatchable),
                    ),
                ),
                pair::<span<u8, *const u8>, rt::MemberFn>::with_u1_2(
                    span_from(c"getExceptionDetails".as_ptr()),
                    &mut rt::MemberFn::new(
                        DomainDispatcherImpl::get_exception_details
                            as unsafe fn(*mut DomainDispatcherImpl, *mut Dispatchable),
                    ),
                ),
                pair::<span<u8, *const u8>, rt::MemberFn>::with_u1_2(
                    span_from(c"getHeapUsage".as_ptr()),
                    &mut rt::MemberFn::new(
                        DomainDispatcherImpl::get_heap_usage as unsafe fn(*mut DomainDispatcherImpl, *mut Dispatchable),
                    ),
                ),
                pair::<span<u8, *const u8>, rt::MemberFn>::with_u1_2(
                    span_from(c"getIsolateId".as_ptr()),
                    &mut rt::MemberFn::new(
                        DomainDispatcherImpl::get_isolate_id as unsafe fn(*mut DomainDispatcherImpl, *mut Dispatchable),
                    ),
                ),
                pair::<span<u8, *const u8>, rt::MemberFn>::with_u1_2(
                    span_from(c"getProperties".as_ptr()),
                    &mut rt::MemberFn::new(
                        DomainDispatcherImpl::get_properties as unsafe fn(*mut DomainDispatcherImpl, *mut Dispatchable),
                    ),
                ),
                pair::<span<u8, *const u8>, rt::MemberFn>::with_u1_2(
                    span_from(c"globalLexicalScopeNames".as_ptr()),
                    &mut rt::MemberFn::new(
                        DomainDispatcherImpl::global_lexical_scope_names
                            as unsafe fn(*mut DomainDispatcherImpl, *mut Dispatchable),
                    ),
                ),
                pair::<span<u8, *const u8>, rt::MemberFn>::with_u1_2(
                    span_from(c"queryObjects".as_ptr()),
                    &mut rt::MemberFn::new(
                        DomainDispatcherImpl::query_objects as unsafe fn(*mut DomainDispatcherImpl, *mut Dispatchable),
                    ),
                ),
                pair::<span<u8, *const u8>, rt::MemberFn>::with_u1_2(
                    span_from(c"releaseObject".as_ptr()),
                    &mut rt::MemberFn::new(
                        DomainDispatcherImpl::release_object as unsafe fn(*mut DomainDispatcherImpl, *mut Dispatchable),
                    ),
                ),
                pair::<span<u8, *const u8>, rt::MemberFn>::with_u1_2(
                    span_from(c"releaseObjectGroup".as_ptr()),
                    &mut rt::MemberFn::new(
                        DomainDispatcherImpl::release_object_group
                            as unsafe fn(*mut DomainDispatcherImpl, *mut Dispatchable),
                    ),
                ),
                pair::<span<u8, *const u8>, rt::MemberFn>::with_u1_2(
                    span_from(c"removeBinding".as_ptr()),
                    &mut rt::MemberFn::new(
                        DomainDispatcherImpl::remove_binding as unsafe fn(*mut DomainDispatcherImpl, *mut Dispatchable),
                    ),
                ),
                pair::<span<u8, *const u8>, rt::MemberFn>::with_u1_2(
                    span_from(c"runIfWaitingForDebugger".as_ptr()),
                    &mut rt::MemberFn::new(
                        DomainDispatcherImpl::run_if_waiting_for_debugger
                            as unsafe fn(*mut DomainDispatcherImpl, *mut Dispatchable),
                    ),
                ),
                pair::<span<u8, *const u8>, rt::MemberFn>::with_u1_2(
                    span_from(c"runScript".as_ptr()),
                    &mut rt::MemberFn::new(
                        DomainDispatcherImpl::run_script as unsafe fn(*mut DomainDispatcherImpl, *mut Dispatchable),
                    ),
                ),
                pair::<span<u8, *const u8>, rt::MemberFn>::with_u1_2(
                    span_from(c"setCustomObjectFormatterEnabled".as_ptr()),
                    &mut rt::MemberFn::new(
                        DomainDispatcherImpl::set_custom_object_formatter_enabled
                            as unsafe fn(*mut DomainDispatcherImpl, *mut Dispatchable),
                    ),
                ),
                pair::<span<u8, *const u8>, rt::MemberFn>::with_u1_2(
                    span_from(c"setMaxCallStackSizeToCapture".as_ptr()),
                    &mut rt::MemberFn::new(
                        DomainDispatcherImpl::set_max_call_stack_size_to_capture
                            as unsafe fn(*mut DomainDispatcherImpl, *mut Dispatchable),
                    ),
                ),
                pair::<span<u8, *const u8>, rt::MemberFn>::with_u1_2(
                    span_from(c"terminateExecution".as_ptr()),
                    &mut rt::MemberFn::new(
                        DomainDispatcherImpl::terminate_execution
                            as unsafe fn(*mut DomainDispatcherImpl, *mut Dispatchable),
                    ),
                ),
            ])),
        );
        *COMMAND_BY_NAME_COMMANDS.p() = commands;
        COMMAND_BY_NAME_COMMANDS_GUARD.end();
    }
    find_by_first_with_default_value_member_5(*COMMAND_BY_NAME_COMMANDS.p(), command_name, rt::zeroed!(rt::MemberFn))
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
pub struct AwaitPromiseCallbackImpl {
    pub base_await_promise_callback: AwaitPromiseCallback,
    pub base_callback: DomainDispatcherCallback,
}

impl AwaitPromiseCallbackImpl {
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const AwaitPromiseCallbackImplVtable)).delete)(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        DomainDispatcherCallback::destroy(rt::base_after::<AwaitPromiseCallback, _, _>(this));
        AwaitPromiseCallback::destroy(this as *mut AwaitPromiseCallback);
    }
}

rt::forward!(AwaitPromiseCallbackImpl as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

impl AwaitPromiseCallbackImpl {
    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        mut backend_impl: unique_ptr<WeakPtr, default_delete<WeakPtr>>,
        dispatchable: *mut Dispatchable,
    ) {
        let _backend_impl = rt::guard(&raw mut backend_impl);
        *(this as *mut AwaitPromiseCallback) = AwaitPromiseCallback::new();
        DomainDispatcherCallback::construct(
            rt::base_after::<AwaitPromiseCallback, _, _>(this),
            unique_ptr::<WeakPtr, default_delete<WeakPtr>>::new_move(&raw mut backend_impl),
            dispatchable,
        );
        (*this).base_await_promise_callback.vptr = rt::table!(AWAIT_PROMISE_CALLBACK_IMPL_VTABLE);
        (*this).base_callback.vptr = rt::table!(AWAIT_PROMISE_CALLBACK_IMPL_VTABLE, 1);
    }

    #[inline]
    pub unsafe fn send_success(
        this: *mut Self,
        mut result: unique_ptr<RemoteObject, default_delete<RemoteObject>>,
        mut exception_details: unique_ptr<ExceptionDetails, default_delete<ExceptionDetails>>,
    ) {
        let _result = rt::guard(&raw mut result);
        let _exception_details = rt::guard(&raw mut exception_details);
        rt::object!(serializer = ObjectSerializer::construct());
        ObjectSerializer::add_field::<
            unique_ptr<RemoteObject, default_delete<RemoteObject>>,
            RemoteObject,
            protocol_core::ProtocolTypeTraits<RemoteObject>,
        >(serializer, make_span::<7>(rt::literal(b"result\0")), result);
        ObjectSerializer::add_field::<
            unique_ptr<ExceptionDetails, default_delete<ExceptionDetails>>,
            ExceptionDetails,
            protocol_core::ProtocolTypeTraits<ExceptionDetails>,
        >(serializer, make_span::<17>(rt::literal(b"exceptionDetails\0")), exception_details);
        {
            rt::temp!(t, DispatchResponse);
            DomainDispatcherCallback::send_if_active(
                rt::base_after::<AwaitPromiseCallback, _, _>(this),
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
        DomainDispatcherCallback::fall_through_if_active(rt::base_after::<AwaitPromiseCallback, _, _>(this));
    }

    #[inline]
    pub unsafe fn send_failure(this: *mut Self, response: *const DispatchResponse) {
        DomainDispatcherCallback::send_if_active(
            rt::base_after::<AwaitPromiseCallback, _, _>(this),
            unique_ptr::<Serializable, default_delete<Serializable>>::from_mutrtcvoid(
                std::ptr::null_mut::<rt::c_void>(),
            ),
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

rt::forward!(AwaitPromiseCallbackImpl as ConstructWithBackendImpl: construct(this: *mut Self, backend_impl: unique_ptr<WeakPtr, default_delete<WeakPtr>>, dispatchable: *mut Dispatchable) = Self::construct);
rt::forward!(AwaitPromiseCallbackImpl as SendSuccess: send_success(this: *mut Self, result: unique_ptr<RemoteObject, default_delete<RemoteObject>>, exception_details: unique_ptr<ExceptionDetails, default_delete<ExceptionDetails>>) = Self::send_success);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AwaitPromiseParams {
    pub promise_object_id: String16,
    pub return_by_value: optional<bool>,
    pub generate_preview: optional<bool>,
}

impl AwaitPromiseParams {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            promise_object_id: String16::new(),
            return_by_value: optional::<bool>::new_bool(),
            generate_preview: optional::<bool>::new_bool(),
        }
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
                rt::len(AWAIT_PROMISE_PARAMS_DESERIALIZER_DESCRIPTOR_FIELDS.p()),
            );
            AWAIT_PROMISE_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.end();
        }
        AWAIT_PROMISE_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC.p()
    }
}

rt::forward!(AwaitPromiseParams as DeserializerDescriptor_2: deserializer_descriptor() -> *const DeserializerDescriptor = Self::deserializer_descriptor);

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
        DeferredMessage::make_deserializer(
            deserializer,
            rt::scoped(DeferredMessage::from_span(Dispatchable::params(dispatchable))).0.arrow(),
        );
        let _deserializer = rt::guard(deserializer);
        rt::scoped!(AwaitPromiseParams, params = AwaitPromiseParams::new());
        if !DeserializableProtocolObject::<AwaitPromiseParams>::deserialize_with_value(deserializer, &raw mut params) {
            DomainDispatcher::report_invalid_params(this as *mut DomainDispatcher, dispatchable, deserializer);
            return;
        }
        V8RuntimeAgentImpl::await_promise(
            (*this).m_backend as *mut V8RuntimeAgentImpl,
            &raw const params.promise_object_id,
            params.return_by_value,
            params.generate_preview,
            unique_ptr::<AwaitPromiseCallback, default_delete<AwaitPromiseCallback>>::from_unique_ptr::<
                unique_ptr<AwaitPromiseCallbackImpl, default_delete<AwaitPromiseCallbackImpl>>,
                AwaitPromiseCallbackImpl,
            >(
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
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) {
        ((**(this as *const *const CallFunctionOnCallbackImplVtable)).delete)(this)
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        DomainDispatcherCallback::destroy(rt::base_after::<CallFunctionOnCallback, _, _>(this));
        CallFunctionOnCallback::destroy(this as *mut CallFunctionOnCallback);
    }
}

rt::forward!(CallFunctionOnCallbackImpl as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

impl CallFunctionOnCallbackImpl {
    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        mut backend_impl: unique_ptr<WeakPtr, default_delete<WeakPtr>>,
        dispatchable: *mut Dispatchable,
    ) {
        let _backend_impl = rt::guard(&raw mut backend_impl);
        *(this as *mut CallFunctionOnCallback) = CallFunctionOnCallback::new();
        DomainDispatcherCallback::construct(
            rt::base_after::<CallFunctionOnCallback, _, _>(this),
            unique_ptr::<WeakPtr, default_delete<WeakPtr>>::new_move(&raw mut backend_impl),
            dispatchable,
        );
        (*this).base_call_function_on_callback.vptr = rt::table!(CALL_FUNCTION_ON_CALLBACK_IMPL_VTABLE);
        (*this).base_callback.vptr = rt::table!(CALL_FUNCTION_ON_CALLBACK_IMPL_VTABLE, 1);
    }

    #[inline]
    pub unsafe fn send_success(
        this: *mut Self,
        mut result: unique_ptr<RemoteObject, default_delete<RemoteObject>>,
        mut exception_details: unique_ptr<ExceptionDetails, default_delete<ExceptionDetails>>,
    ) {
        let _result = rt::guard(&raw mut result);
        let _exception_details = rt::guard(&raw mut exception_details);
        rt::object!(serializer = ObjectSerializer::construct());
        ObjectSerializer::add_field::<
            unique_ptr<RemoteObject, default_delete<RemoteObject>>,
            RemoteObject,
            protocol_core::ProtocolTypeTraits<RemoteObject>,
        >(serializer, make_span::<7>(rt::literal(b"result\0")), result);
        ObjectSerializer::add_field::<
            unique_ptr<ExceptionDetails, default_delete<ExceptionDetails>>,
            ExceptionDetails,
            protocol_core::ProtocolTypeTraits<ExceptionDetails>,
        >(serializer, make_span::<17>(rt::literal(b"exceptionDetails\0")), exception_details);
        {
            rt::temp!(t, DispatchResponse);
            DomainDispatcherCallback::send_if_active(
                rt::base_after::<CallFunctionOnCallback, _, _>(this),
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
        DomainDispatcherCallback::fall_through_if_active(rt::base_after::<CallFunctionOnCallback, _, _>(this));
    }

    #[inline]
    pub unsafe fn send_failure(this: *mut Self, response: *const DispatchResponse) {
        DomainDispatcherCallback::send_if_active(
            rt::base_after::<CallFunctionOnCallback, _, _>(this),
            unique_ptr::<Serializable, default_delete<Serializable>>::from_mutrtcvoid(
                std::ptr::null_mut::<rt::c_void>(),
            ),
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

rt::forward!(CallFunctionOnCallbackImpl as ConstructWithBackendImpl: construct(this: *mut Self, backend_impl: unique_ptr<WeakPtr, default_delete<WeakPtr>>, dispatchable: *mut Dispatchable) = Self::construct);
rt::forward!(CallFunctionOnCallbackImpl as SendSuccess: send_success(this: *mut Self, result: unique_ptr<RemoteObject, default_delete<RemoteObject>>, exception_details: unique_ptr<ExceptionDetails, default_delete<ExceptionDetails>>) = Self::send_success);
rt::forward!(CallFunctionOnCallbackImpl as SendFailure: send_failure(this: *mut Self, response: *const DispatchResponse) = Self::send_failure);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallFunctionOnParams {
    pub function_declaration: String16,
    pub object_id: OptionalString16,
    pub arguments: unique_ptr<VectorCallArgument, default_delete<VectorCallArgument>>,
    pub silent: optional<bool>,
    pub return_by_value: optional<bool>,
    pub generate_preview: optional<bool>,
    pub user_gesture: optional<bool>,
    pub await_promise: optional<bool>,
    pub execution_context_id: optional<i32>,
    pub object_group: OptionalString16,
    pub throw_on_side_effect: optional<bool>,
    pub unique_context_id: OptionalString16,
    pub serialization_options: unique_ptr<SerializationOptions, default_delete<SerializationOptions>>,
}

impl CallFunctionOnParams {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        (*this).function_declaration = String16::new();
        (*this).object_id = OptionalString16::new();
        (*this).arguments = unique_ptr::<VectorCallArgument, default_delete<VectorCallArgument>>::new();
        (*this).silent = optional::<bool>::new_bool();
        (*this).return_by_value = optional::<bool>::new_bool();
        (*this).generate_preview = optional::<bool>::new_bool();
        (*this).user_gesture = optional::<bool>::new_bool();
        (*this).await_promise = optional::<bool>::new_bool();
        (*this).execution_context_id = optional::<i32>::new_2();
        (*this).object_group = OptionalString16::new();
        (*this).throw_on_side_effect = optional::<bool>::new_bool();
        (*this).unique_context_id = OptionalString16::new();
        (*this).serialization_options = unique_ptr::<SerializationOptions, default_delete<SerializationOptions>>::new();
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        unique_ptr::<SerializationOptions, default_delete<SerializationOptions>>::destroy::<(), (), ()>(
            &raw mut (*this).serialization_options,
        );
        OptionalString16::destroy(&raw mut (*this).unique_context_id);
        OptionalString16::destroy(&raw mut (*this).object_group);
        unique_ptr::<VectorCallArgument, default_delete<VectorCallArgument>>::destroy_4(&raw mut (*this).arguments);
        OptionalString16::destroy(&raw mut (*this).object_id);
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
                rt::len(CALL_FUNCTION_ON_PARAMS_DESERIALIZER_DESCRIPTOR_FIELDS.p()),
            );
            CALL_FUNCTION_ON_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.end();
        }
        CALL_FUNCTION_ON_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC.p()
    }
}

rt::forward!(CallFunctionOnParams as DeserializerDescriptor_2: deserializer_descriptor() -> *const DeserializerDescriptor = Self::deserializer_descriptor);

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
        ProtocolTypeTraitsUniquePtrVectorUniquePtr::<unique_ptr<VectorCallArgument, default_delete<VectorCallArgument>>>::deserialize(__state, &raw mut (*(__obj as *mut CallFunctionOnParams)).arguments)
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
        ProtocolTypeTraitsOptional::<OptionalString16>::deserialize(
            __state,
            &raw mut (*(__obj as *mut CallFunctionOnParams)).object_group,
        )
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
        ProtocolTypeTraitsOptional::<OptionalString16>::deserialize(
            __state,
            &raw mut (*(__obj as *mut CallFunctionOnParams)).object_id,
        )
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
        ProtocolTypeTraitsUniquePtr::<unique_ptr<SerializationOptions, default_delete<SerializationOptions>>>::deserialize(__state, &raw mut (*(__obj as *mut CallFunctionOnParams)).serialization_options)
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
        ProtocolTypeTraitsOptional::<OptionalString16>::deserialize(
            __state,
            &raw mut (*(__obj as *mut CallFunctionOnParams)).unique_context_id,
        )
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
        DeferredMessage::make_deserializer(
            deserializer,
            rt::scoped(DeferredMessage::from_span(Dispatchable::params(dispatchable))).0.arrow(),
        );
        let _deserializer = rt::guard(deserializer);
        rt::object!(params = CallFunctionOnParams::construct());
        if !DeserializableProtocolObject::<CallFunctionOnParams>::deserialize_with_value(deserializer, params) {
            DomainDispatcher::report_invalid_params(this as *mut DomainDispatcher, dispatchable, deserializer);
            return;
        }
        {
            rt::temp!(t, OptionalString16);
            rt::temp!(t_2, OptionalString16);
            rt::temp!(t_3, OptionalString16);
            rt::temp!(t_4, unique_ptr<WeakPtr, default_delete<WeakPtr>>);
            rt::temp!(t_5, unique_ptr<CallFunctionOnCallbackImpl, default_delete<CallFunctionOnCallbackImpl>>);
            V8RuntimeAgentImpl::call_function_on(
                (*this).m_backend as *mut V8RuntimeAgentImpl,
                &raw const (*params).function_declaration,
                {
                    OptionalString16::construct_move(t.p(), &raw mut (*params).object_id);
                    t.live()
                },
                unique_ptr::<VectorCallArgument, default_delete<VectorCallArgument>>::new_move(
                    &raw mut (*params).arguments,
                ),
                (*params).silent,
                (*params).return_by_value,
                (*params).generate_preview,
                (*params).user_gesture,
                (*params).await_promise,
                (*params).execution_context_id,
                {
                    OptionalString16::construct_move(t_2.p(), &raw mut (*params).object_group);
                    t_2.live()
                },
                (*params).throw_on_side_effect,
                {
                    OptionalString16::construct_move(t_3.p(), &raw mut (*params).unique_context_id);
                    t_3.live()
                },
                unique_ptr::<SerializationOptions, default_delete<SerializationOptions>>::new_move(
                    &raw mut (*params).serialization_options,
                ),
                unique_ptr::<CallFunctionOnCallback, default_delete<CallFunctionOnCallback>>::from_unique_ptr::<
                    unique_ptr<CallFunctionOnCallbackImpl, default_delete<CallFunctionOnCallbackImpl>>,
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
    pub unsafe fn new() -> Self {
        Self {
            expression: String16::new(),
            source_url: String16::new(),
            persist_script: false,
            execution_context_id: optional::<i32>::new_2(),
        }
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
                rt::len(COMPILE_SCRIPT_PARAMS_DESERIALIZER_DESCRIPTOR_FIELDS.p()),
            );
            COMPILE_SCRIPT_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.end();
        }
        COMPILE_SCRIPT_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC.p()
    }
}

rt::forward!(CompileScriptParams as DeserializerDescriptor_2: deserializer_descriptor() -> *const DeserializerDescriptor = Self::deserializer_descriptor);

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
        DeferredMessage::make_deserializer(
            deserializer,
            rt::scoped(DeferredMessage::from_span(Dispatchable::params(dispatchable))).0.arrow(),
        );
        let _deserializer = rt::guard(deserializer);
        rt::scoped!(CompileScriptParams, params = CompileScriptParams::new());
        if !DeserializableProtocolObject::<CompileScriptParams>::deserialize_with_value(deserializer, &raw mut params) {
            DomainDispatcher::report_invalid_params(this as *mut DomainDispatcher, dispatchable, deserializer);
            return;
        }
        // Declare output parameters.
        rt::scoped!(OptionalString16, out_script_id = OptionalString16::new());
        rt::scoped!(unique_ptr<ExceptionDetails, default_delete<ExceptionDetails>>, out_exception_details = unique_ptr::<ExceptionDetails, default_delete<ExceptionDetails>>::new());
        rt::scoped!(unique_ptr<WeakPtr, default_delete<WeakPtr>>, weak = DomainDispatcher::weak_ptr(this as *mut DomainDispatcher));
        rt::local!(response, DispatchResponse);
        V8RuntimeAgentImpl::compile_script(
            response,
            (*this).m_backend as *mut V8RuntimeAgentImpl,
            &raw const params.expression,
            &raw const params.source_url,
            params.persist_script,
            params.execution_context_id,
            &raw mut out_script_id,
            &raw mut out_exception_details,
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
                ObjectSerializer::add_field_optional_2::<String16, ProtocolTypeTraitsString16>(
                    serializer,
                    make_span::<9>(rt::literal(b"scriptId\0")),
                    &raw const out_script_id,
                );
                ObjectSerializer::add_field::<
                    unique_ptr<ExceptionDetails, default_delete<ExceptionDetails>>,
                    ExceptionDetails,
                    protocol_core::ProtocolTypeTraits<ExceptionDetails>,
                >(
                    serializer, make_span::<17>(rt::literal(b"exceptionDetails\0")), out_exception_details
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

    pub unsafe fn disable(this: *mut Self, dispatchable: *mut Dispatchable) {
        // Prepare input parameters.

        rt::scoped!(unique_ptr<WeakPtr, default_delete<WeakPtr>>, weak = DomainDispatcher::weak_ptr(this as *mut DomainDispatcher));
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
                unique_ptr::<Serializable, default_delete<Serializable>>::from_mutrtcvoid(std::ptr::null_mut::<
                    rt::c_void,
                >()),
            );
        }
    }

    pub unsafe fn discard_console_entries(this: *mut Self, dispatchable: *mut Dispatchable) {
        // Prepare input parameters.

        rt::scoped!(unique_ptr<WeakPtr, default_delete<WeakPtr>>, weak = DomainDispatcher::weak_ptr(this as *mut DomainDispatcher));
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
                unique_ptr::<Serializable, default_delete<Serializable>>::from_mutrtcvoid(std::ptr::null_mut::<
                    rt::c_void,
                >()),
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
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const EvaluateCallbackImplVtable)).delete)(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        DomainDispatcherCallback::destroy(rt::base_after::<BackendEvaluateCallback, _, _>(this));
        BackendEvaluateCallback::destroy(this as *mut BackendEvaluateCallback);
    }
}

rt::forward!(EvaluateCallbackImpl as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

impl EvaluateCallbackImpl {
    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        mut backend_impl: unique_ptr<WeakPtr, default_delete<WeakPtr>>,
        dispatchable: *mut Dispatchable,
    ) {
        let _backend_impl = rt::guard(&raw mut backend_impl);
        *(this as *mut BackendEvaluateCallback) = BackendEvaluateCallback::new();
        DomainDispatcherCallback::construct(
            rt::base_after::<BackendEvaluateCallback, _, _>(this),
            unique_ptr::<WeakPtr, default_delete<WeakPtr>>::new_move(&raw mut backend_impl),
            dispatchable,
        );
        (*this).base_evaluate_callback.vptr = rt::table!(EVALUATE_CALLBACK_IMPL_VTABLE);
        (*this).base_callback.vptr = rt::table!(EVALUATE_CALLBACK_IMPL_VTABLE, 1);
    }

    #[inline]
    pub unsafe fn send_success(
        this: *mut Self,
        mut result: unique_ptr<RemoteObject, default_delete<RemoteObject>>,
        mut exception_details: unique_ptr<ExceptionDetails, default_delete<ExceptionDetails>>,
    ) {
        let _result = rt::guard(&raw mut result);
        let _exception_details = rt::guard(&raw mut exception_details);
        rt::object!(serializer = ObjectSerializer::construct());
        ObjectSerializer::add_field::<
            unique_ptr<RemoteObject, default_delete<RemoteObject>>,
            RemoteObject,
            protocol_core::ProtocolTypeTraits<RemoteObject>,
        >(serializer, make_span::<7>(rt::literal(b"result\0")), result);
        ObjectSerializer::add_field::<
            unique_ptr<ExceptionDetails, default_delete<ExceptionDetails>>,
            ExceptionDetails,
            protocol_core::ProtocolTypeTraits<ExceptionDetails>,
        >(serializer, make_span::<17>(rt::literal(b"exceptionDetails\0")), exception_details);
        {
            rt::temp!(t, DispatchResponse);
            DomainDispatcherCallback::send_if_active(
                rt::base_after::<BackendEvaluateCallback, _, _>(this),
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
        DomainDispatcherCallback::fall_through_if_active(rt::base_after::<BackendEvaluateCallback, _, _>(this));
    }

    #[inline]
    pub unsafe fn send_failure(this: *mut Self, response: *const DispatchResponse) {
        DomainDispatcherCallback::send_if_active(
            rt::base_after::<BackendEvaluateCallback, _, _>(this),
            unique_ptr::<Serializable, default_delete<Serializable>>::from_mutrtcvoid(
                std::ptr::null_mut::<rt::c_void>(),
            ),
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

rt::forward!(EvaluateCallbackImpl as ConstructWithBackendImpl: construct(this: *mut Self, backend_impl: unique_ptr<WeakPtr, default_delete<WeakPtr>>, dispatchable: *mut Dispatchable) = Self::construct);
rt::forward!(EvaluateCallbackImpl as SendSuccess: send_success(this: *mut Self, result: unique_ptr<RemoteObject, default_delete<RemoteObject>>, exception_details: unique_ptr<ExceptionDetails, default_delete<ExceptionDetails>>) = Self::send_success);
rt::forward!(EvaluateCallbackImpl as SendFailure: send_failure(this: *mut Self, response: *const DispatchResponse) = Self::send_failure);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EvaluateParams {
    pub expression: String16,
    pub object_group: OptionalString16,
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
    pub unique_context_id: OptionalString16,
    pub serialization_options: unique_ptr<SerializationOptions, default_delete<SerializationOptions>>,
}

impl EvaluateParams {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        (*this).expression = String16::new();
        (*this).object_group = OptionalString16::new();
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
        (*this).unique_context_id = OptionalString16::new();
        (*this).serialization_options = unique_ptr::<SerializationOptions, default_delete<SerializationOptions>>::new();
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        unique_ptr::<SerializationOptions, default_delete<SerializationOptions>>::destroy::<(), (), ()>(
            &raw mut (*this).serialization_options,
        );
        OptionalString16::destroy(&raw mut (*this).unique_context_id);
        OptionalString16::destroy(&raw mut (*this).object_group);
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
                rt::len(EVALUATE_PARAMS_DESERIALIZER_DESCRIPTOR_FIELDS.p()),
            );
            EVALUATE_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.end();
        }
        EVALUATE_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC.p()
    }
}

rt::forward!(EvaluateParams as DeserializerDescriptor_2: deserializer_descriptor() -> *const DeserializerDescriptor = Self::deserializer_descriptor);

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
        ProtocolTypeTraitsOptional::<OptionalString16>::deserialize(
            __state,
            &raw mut (*(__obj as *mut EvaluateParams)).object_group,
        )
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
        ProtocolTypeTraitsUniquePtr::<unique_ptr<SerializationOptions, default_delete<SerializationOptions>>>::deserialize(__state, &raw mut (*(__obj as *mut EvaluateParams)).serialization_options)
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
        ProtocolTypeTraitsOptional::<OptionalString16>::deserialize(
            __state,
            &raw mut (*(__obj as *mut EvaluateParams)).unique_context_id,
        )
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
        DeferredMessage::make_deserializer(
            deserializer,
            rt::scoped(DeferredMessage::from_span(Dispatchable::params(dispatchable))).0.arrow(),
        );
        let _deserializer = rt::guard(deserializer);
        rt::object!(params = EvaluateParams::construct());
        if !DeserializableProtocolObject::<EvaluateParams>::deserialize_with_value(deserializer, params) {
            DomainDispatcher::report_invalid_params(this as *mut DomainDispatcher, dispatchable, deserializer);
            return;
        }
        {
            rt::temp!(t, OptionalString16);
            rt::temp!(t_2, OptionalString16);
            rt::temp!(t_3, unique_ptr<WeakPtr, default_delete<WeakPtr>>);
            rt::temp!(t_4, unique_ptr<EvaluateCallbackImpl, default_delete<EvaluateCallbackImpl>>);
            V8RuntimeAgentImpl::evaluate(
                (*this).m_backend as *mut V8RuntimeAgentImpl,
                &raw const (*params).expression,
                {
                    OptionalString16::construct_move(t.p(), &raw mut (*params).object_group);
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
                    OptionalString16::construct_move(t_2.p(), &raw mut (*params).unique_context_id);
                    t_2.live()
                },
                unique_ptr::<SerializationOptions, default_delete<SerializationOptions>>::new_move(
                    &raw mut (*params).serialization_options,
                ),
                unique_ptr::<BackendEvaluateCallback, default_delete<BackendEvaluateCallback>>::from_unique_ptr::<
                    unique_ptr<EvaluateCallbackImpl, default_delete<EvaluateCallbackImpl>>,
                    EvaluateCallbackImpl,
                >({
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
        rt::scoped!(String16, out_id = String16::new());
        rt::scoped!(unique_ptr<WeakPtr, default_delete<WeakPtr>>, weak = DomainDispatcher::weak_ptr(this as *mut DomainDispatcher));
        rt::local!(response, DispatchResponse);
        V8RuntimeAgentImpl::get_isolate_id(response, (*this).m_backend as *mut V8RuntimeAgentImpl, &raw mut out_id);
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
                    make_span::<3>(rt::literal(b"id\0")),
                    &raw const out_id,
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

    pub unsafe fn get_heap_usage(this: *mut Self, dispatchable: *mut Dispatchable) {
        // Prepare input parameters.
        // Declare output parameters.
        let mut out_used_size = 0.0f64;
        let mut out_total_size = 0.0f64;
        let mut out_embedder_heap_used_size = 0.0f64;
        let mut out_backing_storage_size = 0.0f64;
        rt::scoped!(unique_ptr<WeakPtr, default_delete<WeakPtr>>, weak = DomainDispatcher::weak_ptr(this as *mut DomainDispatcher));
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
            rt::scoped!(unique_ptr<Serializable, default_delete<Serializable>>, result = unique_ptr::<Serializable, default_delete<Serializable>>::new());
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
pub struct GetPropertiesParams {
    pub object_id: String16,
    pub own_properties: optional<bool>,
    pub accessor_properties_only: optional<bool>,
    pub generate_preview: optional<bool>,
    pub non_indexed_properties_only: optional<bool>,
}

impl GetPropertiesParams {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            object_id: String16::new(),
            own_properties: optional::<bool>::new_bool(),
            accessor_properties_only: optional::<bool>::new_bool(),
            generate_preview: optional::<bool>::new_bool(),
            non_indexed_properties_only: optional::<bool>::new_bool(),
        }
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
                rt::len(GET_PROPERTIES_PARAMS_DESERIALIZER_DESCRIPTOR_FIELDS.p()),
            );
            GET_PROPERTIES_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.end();
        }
        GET_PROPERTIES_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC.p()
    }
}

rt::forward!(GetPropertiesParams as DeserializerDescriptor_2: deserializer_descriptor() -> *const DeserializerDescriptor = Self::deserializer_descriptor);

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
        DeferredMessage::make_deserializer(
            deserializer,
            rt::scoped(DeferredMessage::from_span(Dispatchable::params(dispatchable))).0.arrow(),
        );
        let _deserializer = rt::guard(deserializer);
        rt::scoped!(GetPropertiesParams, params = GetPropertiesParams::new());
        if !DeserializableProtocolObject::<GetPropertiesParams>::deserialize_with_value(deserializer, &raw mut params) {
            DomainDispatcher::report_invalid_params(this as *mut DomainDispatcher, dispatchable, deserializer);
            return;
        }
        // Declare output parameters.
        rt::scoped!(unique_ptr<VectorPropertyDescriptor, default_delete<VectorPropertyDescriptor>>, out_result = unique_ptr::<VectorPropertyDescriptor, default_delete<VectorPropertyDescriptor>>::new());
        rt::scoped!(unique_ptr<VectorInternalPropertyDescriptor, default_delete<VectorInternalPropertyDescriptor>>, out_internal_properties = unique_ptr::<VectorInternalPropertyDescriptor, default_delete<VectorInternalPropertyDescriptor>>::new());
        rt::scoped!(unique_ptr<VectorPrivatePropertyDescriptor, default_delete<VectorPrivatePropertyDescriptor>>, out_private_properties = unique_ptr::<VectorPrivatePropertyDescriptor, default_delete<VectorPrivatePropertyDescriptor>>::new());
        rt::scoped!(unique_ptr<ExceptionDetails, default_delete<ExceptionDetails>>, out_exception_details = unique_ptr::<ExceptionDetails, default_delete<ExceptionDetails>>::new());
        rt::scoped!(unique_ptr<WeakPtr, default_delete<WeakPtr>>, weak = DomainDispatcher::weak_ptr(this as *mut DomainDispatcher));
        rt::local!(response, DispatchResponse);
        V8RuntimeAgentImpl::get_properties(
            response,
            (*this).m_backend as *mut V8RuntimeAgentImpl,
            &raw const params.object_id,
            params.own_properties,
            params.accessor_properties_only,
            params.generate_preview,
            params.non_indexed_properties_only,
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
            rt::scoped!(unique_ptr<Serializable, default_delete<Serializable>>, result = unique_ptr::<Serializable, default_delete<Serializable>>::new());
            if DispatchResponse::is_success(response) {
                rt::object!(serializer = ObjectSerializer::construct());
                ObjectSerializer::add_field::<
                    unique_ptr<VectorPropertyDescriptor, default_delete<VectorPropertyDescriptor>>,
                    VectorPropertyDescriptor,
                    ProtocolTypeTraitsVector<VectorPropertyDescriptor>,
                >(serializer, make_span::<7>(rt::literal(b"result\0")), out_result);
                ObjectSerializer::add_field::<
                    unique_ptr<VectorInternalPropertyDescriptor, default_delete<VectorInternalPropertyDescriptor>>,
                    VectorInternalPropertyDescriptor,
                    ProtocolTypeTraitsVector<VectorInternalPropertyDescriptor>,
                >(
                    serializer, make_span::<19>(rt::literal(b"internalProperties\0")), out_internal_properties
                );
                ObjectSerializer::add_field::<
                    unique_ptr<VectorPrivatePropertyDescriptor, default_delete<VectorPrivatePropertyDescriptor>>,
                    VectorPrivatePropertyDescriptor,
                    ProtocolTypeTraitsVector<VectorPrivatePropertyDescriptor>,
                >(
                    serializer, make_span::<18>(rt::literal(b"privateProperties\0")), out_private_properties
                );
                ObjectSerializer::add_field::<
                    unique_ptr<ExceptionDetails, default_delete<ExceptionDetails>>,
                    ExceptionDetails,
                    protocol_core::ProtocolTypeTraits<ExceptionDetails>,
                >(
                    serializer, make_span::<17>(rt::literal(b"exceptionDetails\0")), out_exception_details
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
                rt::len(GLOBAL_LEXICAL_SCOPE_NAMES_PARAMS_DESERIALIZER_DESCRIPTOR_FIELDS.p()),
            );
            GLOBAL_LEXICAL_SCOPE_NAMES_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.end();
        }
        GLOBAL_LEXICAL_SCOPE_NAMES_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC.p()
    }
}

rt::forward!(GlobalLexicalScopeNamesParams as DeserializerDescriptor_2: deserializer_descriptor() -> *const DeserializerDescriptor = Self::deserializer_descriptor);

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
        DeferredMessage::make_deserializer(
            deserializer,
            rt::scoped(DeferredMessage::from_span(Dispatchable::params(dispatchable))).0.arrow(),
        );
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
        rt::scoped!(unique_ptr<WeakPtr, default_delete<WeakPtr>>, weak = DomainDispatcher::weak_ptr(this as *mut DomainDispatcher));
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
            rt::scoped!(unique_ptr<Serializable, default_delete<Serializable>>, result = unique_ptr::<Serializable, default_delete<Serializable>>::new());
            if DispatchResponse::is_success(response) {
                rt::object!(serializer = ObjectSerializer::construct());
                ObjectSerializer::add_field::<
                    UniquePtrString16Vector,
                    vector<String16, allocator<String16>>,
                    ProtocolTypeTraitsVector<vector<String16, allocator<String16>>>,
                >(serializer, make_span::<6>(rt::literal(b"names\0")), out_names);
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
pub struct QueryObjectsParams {
    pub prototype_object_id: String16,
    pub object_group: OptionalString16,
}

impl QueryObjectsParams {
    #[inline]
    pub unsafe fn new() -> Self { Self { prototype_object_id: String16::new(), object_group: OptionalString16::new() } }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        OptionalString16::destroy(&raw mut (*this).object_group);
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
                rt::len(QUERY_OBJECTS_PARAMS_DESERIALIZER_DESCRIPTOR_FIELDS.p()),
            );
            QUERY_OBJECTS_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.end();
        }
        QUERY_OBJECTS_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC.p()
    }
}

rt::forward!(QueryObjectsParams as DeserializerDescriptor_2: deserializer_descriptor() -> *const DeserializerDescriptor = Self::deserializer_descriptor);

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
        ProtocolTypeTraitsOptional::<OptionalString16>::deserialize(
            __state,
            &raw mut (*(__obj as *mut QueryObjectsParams)).object_group,
        )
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
        DeferredMessage::make_deserializer(
            deserializer,
            rt::scoped(DeferredMessage::from_span(Dispatchable::params(dispatchable))).0.arrow(),
        );
        let _deserializer = rt::guard(deserializer);
        rt::scoped!(QueryObjectsParams, params = QueryObjectsParams::new());
        if !DeserializableProtocolObject::<QueryObjectsParams>::deserialize_with_value(deserializer, &raw mut params) {
            DomainDispatcher::report_invalid_params(this as *mut DomainDispatcher, dispatchable, deserializer);
            return;
        }
        // Declare output parameters.
        rt::scoped!(unique_ptr<RemoteObject, default_delete<RemoteObject>>, out_objects = unique_ptr::<RemoteObject, default_delete<RemoteObject>>::new());
        rt::scoped!(unique_ptr<WeakPtr, default_delete<WeakPtr>>, weak = DomainDispatcher::weak_ptr(this as *mut DomainDispatcher));
        rt::local!(response, DispatchResponse);
        {
            rt::temp!(t, OptionalString16);
            V8RuntimeAgentImpl::query_objects(
                response,
                (*this).m_backend as *mut V8RuntimeAgentImpl,
                &raw const params.prototype_object_id,
                {
                    OptionalString16::construct_move(t.p(), &raw mut params.object_group);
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
            rt::scoped!(unique_ptr<Serializable, default_delete<Serializable>>, result = unique_ptr::<Serializable, default_delete<Serializable>>::new());
            if DispatchResponse::is_success(response) {
                rt::object!(serializer = ObjectSerializer::construct());
                ObjectSerializer::add_field::<
                    unique_ptr<RemoteObject, default_delete<RemoteObject>>,
                    RemoteObject,
                    protocol_core::ProtocolTypeTraits<RemoteObject>,
                >(serializer, make_span::<8>(rt::literal(b"objects\0")), out_objects);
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
pub struct ReleaseObjectParams {
    pub object_id: String16,
}

impl ReleaseObjectParams {
    #[inline]
    pub unsafe fn new() -> Self { Self { object_id: String16::new() } }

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
                rt::len(RELEASE_OBJECT_PARAMS_DESERIALIZER_DESCRIPTOR_FIELDS.p()),
            );
            RELEASE_OBJECT_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.end();
        }
        RELEASE_OBJECT_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC.p()
    }
}

rt::forward!(ReleaseObjectParams as DeserializerDescriptor_2: deserializer_descriptor() -> *const DeserializerDescriptor = Self::deserializer_descriptor);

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
        DeferredMessage::make_deserializer(
            deserializer,
            rt::scoped(DeferredMessage::from_span(Dispatchable::params(dispatchable))).0.arrow(),
        );
        let _deserializer = rt::guard(deserializer);
        rt::scoped!(ReleaseObjectParams, params = ReleaseObjectParams::new());
        if !DeserializableProtocolObject::<ReleaseObjectParams>::deserialize_with_value(deserializer, &raw mut params) {
            DomainDispatcher::report_invalid_params(this as *mut DomainDispatcher, dispatchable, deserializer);
            return;
        }
        rt::scoped!(unique_ptr<WeakPtr, default_delete<WeakPtr>>, weak = DomainDispatcher::weak_ptr(this as *mut DomainDispatcher));
        rt::local!(response, DispatchResponse);
        V8RuntimeAgentImpl::release_object(
            response,
            (*this).m_backend as *mut V8RuntimeAgentImpl,
            &raw const params.object_id,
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
pub struct ReleaseObjectGroupParams {
    pub object_group: String16,
}

impl ReleaseObjectGroupParams {
    #[inline]
    pub unsafe fn new() -> Self { Self { object_group: String16::new() } }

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
                rt::len(RELEASE_OBJECT_GROUP_PARAMS_DESERIALIZER_DESCRIPTOR_FIELDS.p()),
            );
            RELEASE_OBJECT_GROUP_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.end();
        }
        RELEASE_OBJECT_GROUP_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC.p()
    }
}

rt::forward!(ReleaseObjectGroupParams as DeserializerDescriptor_2: deserializer_descriptor() -> *const DeserializerDescriptor = Self::deserializer_descriptor);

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
        DeferredMessage::make_deserializer(
            deserializer,
            rt::scoped(DeferredMessage::from_span(Dispatchable::params(dispatchable))).0.arrow(),
        );
        let _deserializer = rt::guard(deserializer);
        rt::scoped!(ReleaseObjectGroupParams, params = ReleaseObjectGroupParams::new());
        if !DeserializableProtocolObject::<ReleaseObjectGroupParams>::deserialize_with_value(
            deserializer,
            &raw mut params,
        ) {
            DomainDispatcher::report_invalid_params(this as *mut DomainDispatcher, dispatchable, deserializer);
            return;
        }
        rt::scoped!(unique_ptr<WeakPtr, default_delete<WeakPtr>>, weak = DomainDispatcher::weak_ptr(this as *mut DomainDispatcher));
        rt::local!(response, DispatchResponse);
        V8RuntimeAgentImpl::release_object_group(
            response,
            (*this).m_backend as *mut V8RuntimeAgentImpl,
            &raw const params.object_group,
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

    pub unsafe fn run_if_waiting_for_debugger(this: *mut Self, dispatchable: *mut Dispatchable) {
        // Prepare input parameters.

        rt::scoped!(unique_ptr<WeakPtr, default_delete<WeakPtr>>, weak = DomainDispatcher::weak_ptr(this as *mut DomainDispatcher));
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
                unique_ptr::<Serializable, default_delete<Serializable>>::from_mutrtcvoid(std::ptr::null_mut::<
                    rt::c_void,
                >()),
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
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const RunScriptCallbackImplVtable)).delete)(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        DomainDispatcherCallback::destroy(rt::base_after::<RunScriptCallback, _, _>(this));
        RunScriptCallback::destroy(this as *mut RunScriptCallback);
    }
}

rt::forward!(RunScriptCallbackImpl as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

impl RunScriptCallbackImpl {
    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        mut backend_impl: unique_ptr<WeakPtr, default_delete<WeakPtr>>,
        dispatchable: *mut Dispatchable,
    ) {
        let _backend_impl = rt::guard(&raw mut backend_impl);
        *(this as *mut RunScriptCallback) = RunScriptCallback::new();
        DomainDispatcherCallback::construct(
            rt::base_after::<RunScriptCallback, _, _>(this),
            unique_ptr::<WeakPtr, default_delete<WeakPtr>>::new_move(&raw mut backend_impl),
            dispatchable,
        );
        (*this).base_run_script_callback.vptr = rt::table!(RUN_SCRIPT_CALLBACK_IMPL_VTABLE);
        (*this).base_callback.vptr = rt::table!(RUN_SCRIPT_CALLBACK_IMPL_VTABLE, 1);
    }

    #[inline]
    pub unsafe fn send_success(
        this: *mut Self,
        mut result: unique_ptr<RemoteObject, default_delete<RemoteObject>>,
        mut exception_details: unique_ptr<ExceptionDetails, default_delete<ExceptionDetails>>,
    ) {
        let _result = rt::guard(&raw mut result);
        let _exception_details = rt::guard(&raw mut exception_details);
        rt::object!(serializer = ObjectSerializer::construct());
        ObjectSerializer::add_field::<
            unique_ptr<RemoteObject, default_delete<RemoteObject>>,
            RemoteObject,
            protocol_core::ProtocolTypeTraits<RemoteObject>,
        >(serializer, make_span::<7>(rt::literal(b"result\0")), result);
        ObjectSerializer::add_field::<
            unique_ptr<ExceptionDetails, default_delete<ExceptionDetails>>,
            ExceptionDetails,
            protocol_core::ProtocolTypeTraits<ExceptionDetails>,
        >(serializer, make_span::<17>(rt::literal(b"exceptionDetails\0")), exception_details);
        {
            rt::temp!(t, DispatchResponse);
            DomainDispatcherCallback::send_if_active(
                rt::base_after::<RunScriptCallback, _, _>(this),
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
        DomainDispatcherCallback::fall_through_if_active(rt::base_after::<RunScriptCallback, _, _>(this));
    }

    #[inline]
    pub unsafe fn send_failure(this: *mut Self, response: *const DispatchResponse) {
        DomainDispatcherCallback::send_if_active(
            rt::base_after::<RunScriptCallback, _, _>(this),
            unique_ptr::<Serializable, default_delete<Serializable>>::from_mutrtcvoid(
                std::ptr::null_mut::<rt::c_void>(),
            ),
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

rt::forward!(RunScriptCallbackImpl as ConstructWithBackendImpl: construct(this: *mut Self, backend_impl: unique_ptr<WeakPtr, default_delete<WeakPtr>>, dispatchable: *mut Dispatchable) = Self::construct);
rt::forward!(RunScriptCallbackImpl as SendSuccess: send_success(this: *mut Self, result: unique_ptr<RemoteObject, default_delete<RemoteObject>>, exception_details: unique_ptr<ExceptionDetails, default_delete<ExceptionDetails>>) = Self::send_success);
rt::forward!(RunScriptCallbackImpl as SendFailure: send_failure(this: *mut Self, response: *const DispatchResponse) = Self::send_failure);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunScriptParams {
    pub script_id: String16,
    pub execution_context_id: optional<i32>,
    pub object_group: OptionalString16,
    pub silent: optional<bool>,
    pub include_command_line_api: optional<bool>,
    pub return_by_value: optional<bool>,
    pub generate_preview: optional<bool>,
    pub await_promise: optional<bool>,
}

impl RunScriptParams {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            script_id: String16::new(),
            execution_context_id: optional::<i32>::new_2(),
            object_group: OptionalString16::new(),
            silent: optional::<bool>::new_bool(),
            include_command_line_api: optional::<bool>::new_bool(),
            return_by_value: optional::<bool>::new_bool(),
            generate_preview: optional::<bool>::new_bool(),
            await_promise: optional::<bool>::new_bool(),
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        OptionalString16::destroy(&raw mut (*this).object_group);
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
                rt::len(RUN_SCRIPT_PARAMS_DESERIALIZER_DESCRIPTOR_FIELDS.p()),
            );
            RUN_SCRIPT_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.end();
        }
        RUN_SCRIPT_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC.p()
    }
}

rt::forward!(RunScriptParams as DeserializerDescriptor_2: deserializer_descriptor() -> *const DeserializerDescriptor = Self::deserializer_descriptor);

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
        ProtocolTypeTraitsOptional::<OptionalString16>::deserialize(
            __state,
            &raw mut (*(__obj as *mut RunScriptParams)).object_group,
        )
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
        DeferredMessage::make_deserializer(
            deserializer,
            rt::scoped(DeferredMessage::from_span(Dispatchable::params(dispatchable))).0.arrow(),
        );
        let _deserializer = rt::guard(deserializer);
        rt::scoped!(RunScriptParams, params = RunScriptParams::new());
        if !DeserializableProtocolObject::<RunScriptParams>::deserialize_with_value(deserializer, &raw mut params) {
            DomainDispatcher::report_invalid_params(this as *mut DomainDispatcher, dispatchable, deserializer);
            return;
        }
        {
            rt::temp!(t, OptionalString16);
            rt::temp!(t_2, unique_ptr<WeakPtr, default_delete<WeakPtr>>);
            rt::temp!(t_3, unique_ptr<RunScriptCallbackImpl, default_delete<RunScriptCallbackImpl>>);
            V8RuntimeAgentImpl::run_script(
                (*this).m_backend as *mut V8RuntimeAgentImpl,
                &raw const params.script_id,
                params.execution_context_id,
                {
                    OptionalString16::construct_move(t.p(), &raw mut params.object_group);
                    t.live()
                },
                params.silent,
                params.include_command_line_api,
                params.return_by_value,
                params.generate_preview,
                params.await_promise,
                unique_ptr::<RunScriptCallback, default_delete<RunScriptCallback>>::from_unique_ptr::<
                    unique_ptr<RunScriptCallbackImpl, default_delete<RunScriptCallbackImpl>>,
                    RunScriptCallbackImpl,
                >({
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
                rt::len(SET_CUSTOM_OBJECT_FORMATTER_ENABLED_PARAMS_DESERIALIZER_DESCRIPTOR_FIELDS.p()),
            );
            SET_CUSTOM_OBJECT_FORMATTER_ENABLED_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.end();
        }
        SET_CUSTOM_OBJECT_FORMATTER_ENABLED_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC.p()
    }
}

rt::forward!(SetCustomObjectFormatterEnabledParams as DeserializerDescriptor_2: deserializer_descriptor() -> *const DeserializerDescriptor = Self::deserializer_descriptor);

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
        DeferredMessage::make_deserializer(
            deserializer,
            rt::scoped(DeferredMessage::from_span(Dispatchable::params(dispatchable))).0.arrow(),
        );
        let _deserializer = rt::guard(deserializer);
        let mut params = rt::room!(SetCustomObjectFormatterEnabledParams);
        if !DeserializableProtocolObject::<SetCustomObjectFormatterEnabledParams>::deserialize_with_value(
            deserializer,
            &raw mut params,
        ) {
            DomainDispatcher::report_invalid_params(this as *mut DomainDispatcher, dispatchable, deserializer);
            return;
        }
        rt::scoped!(unique_ptr<WeakPtr, default_delete<WeakPtr>>, weak = DomainDispatcher::weak_ptr(this as *mut DomainDispatcher));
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
                unique_ptr::<Serializable, default_delete<Serializable>>::from_mutrtcvoid(std::ptr::null_mut::<
                    rt::c_void,
                >()),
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
                rt::len(SET_MAX_CALL_STACK_SIZE_TO_CAPTURE_PARAMS_DESERIALIZER_DESCRIPTOR_FIELDS.p()),
            );
            SET_MAX_CALL_STACK_SIZE_TO_CAPTURE_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.end();
        }
        SET_MAX_CALL_STACK_SIZE_TO_CAPTURE_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC.p()
    }
}

rt::forward!(SetMaxCallStackSizeToCaptureParams as DeserializerDescriptor_2: deserializer_descriptor() -> *const DeserializerDescriptor = Self::deserializer_descriptor);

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
        DeferredMessage::make_deserializer(
            deserializer,
            rt::scoped(DeferredMessage::from_span(Dispatchable::params(dispatchable))).0.arrow(),
        );
        let _deserializer = rt::guard(deserializer);
        let mut params = rt::room!(SetMaxCallStackSizeToCaptureParams);
        if !DeserializableProtocolObject::<SetMaxCallStackSizeToCaptureParams>::deserialize_with_value(
            deserializer,
            &raw mut params,
        ) {
            DomainDispatcher::report_invalid_params(this as *mut DomainDispatcher, dispatchable, deserializer);
            return;
        }
        rt::scoped!(unique_ptr<WeakPtr, default_delete<WeakPtr>>, weak = DomainDispatcher::weak_ptr(this as *mut DomainDispatcher));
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
                unique_ptr::<Serializable, default_delete<Serializable>>::from_mutrtcvoid(std::ptr::null_mut::<
                    rt::c_void,
                >()),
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
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) {
        ((**(this as *const *const TerminateExecutionCallbackImplVtable)).delete)(this)
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        DomainDispatcherCallback::destroy(rt::base_after::<TerminateExecutionCallback, _, _>(this));
        TerminateExecutionCallback::destroy(this as *mut TerminateExecutionCallback);
    }
}

rt::forward!(TerminateExecutionCallbackImpl as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

impl TerminateExecutionCallbackImpl {
    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        mut backend_impl: unique_ptr<WeakPtr, default_delete<WeakPtr>>,
        dispatchable: *mut Dispatchable,
    ) {
        let _backend_impl = rt::guard(&raw mut backend_impl);
        *(this as *mut TerminateExecutionCallback) = TerminateExecutionCallback::new();
        DomainDispatcherCallback::construct(
            rt::base_after::<TerminateExecutionCallback, _, _>(this),
            unique_ptr::<WeakPtr, default_delete<WeakPtr>>::new_move(&raw mut backend_impl),
            dispatchable,
        );
        (*this).base_terminate_execution_callback.vptr = rt::table!(TERMINATE_EXECUTION_CALLBACK_IMPL_VTABLE);
        (*this).base_callback.vptr = rt::table!(TERMINATE_EXECUTION_CALLBACK_IMPL_VTABLE, 1);
    }

    #[inline]
    pub unsafe fn send_success(this: *mut Self) {
        rt::object!(serializer = ObjectSerializer::construct());
        {
            rt::temp!(t, DispatchResponse);
            DomainDispatcherCallback::send_if_active(
                rt::base_after::<TerminateExecutionCallback, _, _>(this),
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
        DomainDispatcherCallback::fall_through_if_active(rt::base_after::<TerminateExecutionCallback, _, _>(this));
    }

    #[inline]
    pub unsafe fn send_failure(this: *mut Self, response: *const DispatchResponse) {
        DomainDispatcherCallback::send_if_active(
            rt::base_after::<TerminateExecutionCallback, _, _>(this),
            unique_ptr::<Serializable, default_delete<Serializable>>::from_mutrtcvoid(
                std::ptr::null_mut::<rt::c_void>(),
            ),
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

rt::forward!(TerminateExecutionCallbackImpl as ConstructWithBackendImpl: construct(this: *mut Self, backend_impl: unique_ptr<WeakPtr, default_delete<WeakPtr>>, dispatchable: *mut Dispatchable) = Self::construct);

impl DomainDispatcherImpl {
    pub unsafe fn terminate_execution(this: *mut Self, dispatchable: *mut Dispatchable) {
        // Prepare input parameters.

        V8RuntimeAgentImpl::terminate_execution(
            (*this).m_backend as *mut V8RuntimeAgentImpl,
            unique_ptr::<TerminateExecutionCallback, default_delete<TerminateExecutionCallback>>::from_unique_ptr::<
                unique_ptr<TerminateExecutionCallbackImpl, default_delete<TerminateExecutionCallbackImpl>>,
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
    pub execution_context_name: OptionalString16,
}

impl AddBindingParams {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            name: String16::new(),
            execution_context_id: optional::<i32>::new_2(),
            execution_context_name: OptionalString16::new(),
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        OptionalString16::destroy(&raw mut (*this).execution_context_name);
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
                rt::len(ADD_BINDING_PARAMS_DESERIALIZER_DESCRIPTOR_FIELDS.p()),
            );
            ADD_BINDING_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.end();
        }
        ADD_BINDING_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC.p()
    }
}

rt::forward!(AddBindingParams as DeserializerDescriptor_2: deserializer_descriptor() -> *const DeserializerDescriptor = Self::deserializer_descriptor);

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
        ProtocolTypeTraitsOptional::<OptionalString16>::deserialize(
            __state,
            &raw mut (*(__obj as *mut AddBindingParams)).execution_context_name,
        )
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
        DeferredMessage::make_deserializer(
            deserializer,
            rt::scoped(DeferredMessage::from_span(Dispatchable::params(dispatchable))).0.arrow(),
        );
        let _deserializer = rt::guard(deserializer);
        rt::scoped!(AddBindingParams, params = AddBindingParams::new());
        if !DeserializableProtocolObject::<AddBindingParams>::deserialize_with_value(deserializer, &raw mut params) {
            DomainDispatcher::report_invalid_params(this as *mut DomainDispatcher, dispatchable, deserializer);
            return;
        }
        rt::scoped!(unique_ptr<WeakPtr, default_delete<WeakPtr>>, weak = DomainDispatcher::weak_ptr(this as *mut DomainDispatcher));
        rt::local!(response, DispatchResponse);
        {
            rt::temp!(t, OptionalString16);
            V8RuntimeAgentImpl::add_binding_string16(
                response,
                (*this).m_backend as *mut V8RuntimeAgentImpl,
                &raw const params.name,
                params.execution_context_id,
                {
                    OptionalString16::construct_move(t.p(), &raw mut params.execution_context_name);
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
                unique_ptr::<Serializable, default_delete<Serializable>>::from_mutrtcvoid(std::ptr::null_mut::<
                    rt::c_void,
                >()),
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
    pub unsafe fn new() -> Self { Self { name: String16::new() } }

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
                rt::len(REMOVE_BINDING_PARAMS_DESERIALIZER_DESCRIPTOR_FIELDS.p()),
            );
            REMOVE_BINDING_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.end();
        }
        REMOVE_BINDING_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC.p()
    }
}

rt::forward!(RemoveBindingParams as DeserializerDescriptor_2: deserializer_descriptor() -> *const DeserializerDescriptor = Self::deserializer_descriptor);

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
        DeferredMessage::make_deserializer(
            deserializer,
            rt::scoped(DeferredMessage::from_span(Dispatchable::params(dispatchable))).0.arrow(),
        );
        let _deserializer = rt::guard(deserializer);
        rt::scoped!(RemoveBindingParams, params = RemoveBindingParams::new());
        if !DeserializableProtocolObject::<RemoveBindingParams>::deserialize_with_value(deserializer, &raw mut params) {
            DomainDispatcher::report_invalid_params(this as *mut DomainDispatcher, dispatchable, deserializer);
            return;
        }
        rt::scoped!(unique_ptr<WeakPtr, default_delete<WeakPtr>>, weak = DomainDispatcher::weak_ptr(this as *mut DomainDispatcher));
        rt::local!(response, DispatchResponse);
        V8RuntimeAgentImpl::remove_binding(
            response,
            (*this).m_backend as *mut V8RuntimeAgentImpl,
            &raw const params.name,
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
pub struct GetExceptionDetailsParams {
    pub error_object_id: String16,
}

impl GetExceptionDetailsParams {
    #[inline]
    pub unsafe fn new() -> Self { Self { error_object_id: String16::new() } }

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
                rt::len(GET_EXCEPTION_DETAILS_PARAMS_DESERIALIZER_DESCRIPTOR_FIELDS.p()),
            );
            GET_EXCEPTION_DETAILS_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.end();
        }
        GET_EXCEPTION_DETAILS_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC.p()
    }
}

rt::forward!(GetExceptionDetailsParams as DeserializerDescriptor_2: deserializer_descriptor() -> *const DeserializerDescriptor = Self::deserializer_descriptor);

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
        DeferredMessage::make_deserializer(
            deserializer,
            rt::scoped(DeferredMessage::from_span(Dispatchable::params(dispatchable))).0.arrow(),
        );
        let _deserializer = rt::guard(deserializer);
        rt::scoped!(GetExceptionDetailsParams, params = GetExceptionDetailsParams::new());
        if !DeserializableProtocolObject::<GetExceptionDetailsParams>::deserialize_with_value(
            deserializer,
            &raw mut params,
        ) {
            DomainDispatcher::report_invalid_params(this as *mut DomainDispatcher, dispatchable, deserializer);
            return;
        }
        // Declare output parameters.
        rt::scoped!(unique_ptr<ExceptionDetails, default_delete<ExceptionDetails>>, out_exception_details = unique_ptr::<ExceptionDetails, default_delete<ExceptionDetails>>::new());
        rt::scoped!(unique_ptr<WeakPtr, default_delete<WeakPtr>>, weak = DomainDispatcher::weak_ptr(this as *mut DomainDispatcher));
        rt::local!(response, DispatchResponse);
        V8RuntimeAgentImpl::get_exception_details(
            response,
            (*this).m_backend as *mut V8RuntimeAgentImpl,
            &raw const params.error_object_id,
            &raw mut out_exception_details,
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
                    unique_ptr<ExceptionDetails, default_delete<ExceptionDetails>>,
                    ExceptionDetails,
                    protocol_core::ProtocolTypeTraits<ExceptionDetails>,
                >(
                    serializer, make_span::<17>(rt::literal(b"exceptionDetails\0")), out_exception_details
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

/// This helper method (with a static map of redirects) is used from Dispatcher::wire
/// immediately below.
pub unsafe fn sorted_redirects() -> *const vector<PairU8SpanU8, allocator<PairU8SpanU8>> {
    if SORTED_REDIRECTS_REDIRECTS_GUARD.begin() {
        let redirects = rt::new_at(
            rt::operator_new(size_of::<vector<PairU8SpanU8, allocator<PairU8SpanU8>>>())
                as *mut vector<PairU8SpanU8, allocator<PairU8SpanU8>>,
            vector::<PairU8SpanU8, allocator<PairU8SpanU8>>::from_initializer_list_initializer_list_5(
                initializer_list::of(&[PairU8SpanU8::with_u1(
                    span_from(c"Runtime.setAsyncCallStackDepth".as_ptr()),
                    span_from(c"Debugger.setAsyncCallStackDepth".as_ptr()),
                )]),
            ),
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
            span_from(c"Runtime".as_ptr()),
            sorted_redirects(),
            unique_ptr::<DomainDispatcher, default_delete<DomainDispatcher>>::from_unique_ptr::<
                unique_ptr<DomainDispatcherImpl, default_delete<DomainDispatcherImpl>>,
                DomainDispatcherImpl,
            >(&raw mut dispatcher),
        );
    }
}

#[cfg(feature = "libv8.so")]
#[path = "../../../../embed/gen/src/inspector/protocol/Runtime.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
