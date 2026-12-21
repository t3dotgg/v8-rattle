// Copyright 2016 The Chromium Authors
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From gen/src/inspector/protocol/Runtime.cpp, gen/src/inspector/protocol/Runtime.h

use std::ptr;
use crate::gen_::include::inspector::Runtime;
use crate::gen_::src::inspector::protocol::Protocol::{
    DictionaryValue, ProtocolTypeTraits, ProtocolTypeTraitsDictionaryValue, ProtocolTypeTraitsValue, Value,
};
use crate::lib::initializer_list::{InitializerListU8, initializer_list};
use crate::lib::memory::{UniquePtrString16Vector, allocator, default_delete, unique_ptr};
use crate::lib::optional::{OptionalString16, optional_2};
use crate::lib::span::span;
use crate::lib::utility::pair;
use crate::lib::vector::{
    VectorCallArgument, VectorCallFrame_2, VectorEntryPreview, VectorInternalPropertyDescriptor,
    VectorPrivatePropertyDescriptor, VectorPropertyDescriptor, VectorPropertyPreview, VectorRemoteObject,
    VectorU8PairMember, VectorU8PairU8, vector,
};
use crate::src::copies::lib::memory::{
    make_unique_domain_dispatcher_impl_5, make_unique_with_args_await_promise_callback_impl,
    make_unique_with_args_call_function_on_callback_impl, make_unique_with_args_evaluate_callback_impl,
    make_unique_with_args_run_script_callback_impl, make_unique_with_args_terminate_execution_callback_impl,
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
use crate::third_party::inspector_protocol::crdtp::find_by_first::find_by_first_with_default_value;
use crate::third_party::inspector_protocol::crdtp::frontend_channel::FrontendChannel;
use crate::third_party::inspector_protocol::crdtp::protocol_core::{
    AppendSerialized, ContainerSerializer, DeferredMessage, DeserializableProtocolObject, DeserializerDescriptor,
    DeserializerDescriptorField, DeserializerDescriptor_2, DeserializerState, New, ObjectSerializer, ProtocolObject,
    ProtocolTypeTraitsBool, ProtocolTypeTraitsF64, ProtocolTypeTraitsI32, ProtocolTypeTraitsOptional,
    ProtocolTypeTraitsUniquePtr, ProtocolTypeTraitsUniquePtrVectorUniquePtr, ProtocolTypeTraitsVector,
    v8_crdtp_serialize_field,
};
use crate::third_party::inspector_protocol::crdtp::serializable::Serializable;
use crate::third_party::inspector_protocol::crdtp::span::{make_span, span_from};
use rt::offset_of;
use rt::{Place as _, Ptr, Text as _};

// ------------- Type and builder declarations.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SerializationOptions {
    pub base: ProtocolObject<SerializationOptions>,
    pub m_serialization: String16,
    pub m_max_depth: optional_2<i32>,
    pub m_additional_parameters: unique_ptr<DictionaryValue, default_delete<DictionaryValue>>,
}

rt::derives!(SerializationOptions, base: ProtocolObject<SerializationOptions>);

impl SerializationOptions {
    #[inline]
    pub unsafe fn get_serialization(&self, ret: Ptr<String16>) {
        *ret.m() = String16::new_copy(self.m_serialization.p());
    }

    #[inline]
    pub unsafe fn get_max_depth(&self, mut default_value: i32) -> i32 { self.m_max_depth.value_or(default_value.p()) }

    #[inline]
    pub unsafe fn get_additional_parameters(&self, default_value: Ptr<DictionaryValue>) -> Ptr<DictionaryValue> {
        if self.m_additional_parameters.to_bool() { self.m_additional_parameters.get() } else { default_value }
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
        type_info: ptr::null(),
        slots: SerializationOptionsVtable {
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
pub struct DeepSerializedValue {
    pub base: ProtocolObject<DeepSerializedValue>,
    pub m_type: String16,
    pub m_value: unique_ptr<Value, default_delete<Value>>,
    pub m_object_id: OptionalString16,
    pub m_weak_local_object_reference: optional_2<i32>,
}

rt::derives!(DeepSerializedValue, base: ProtocolObject<DeepSerializedValue>);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeepSerializedValueBuilder<const STATE: i32> {
    pub m_result: unique_ptr<DeepSerializedValue, default_delete<DeepSerializedValue>>,
}

impl DeepSerializedValueBuilder<2> {
    #[inline]
    pub unsafe fn build(&self) -> unique_ptr<DeepSerializedValue, default_delete<DeepSerializedValue>> {
        unique_ptr::new_move(self.m_result.p())
    }
}

impl DeepSerializedValueBuilder<0> {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            m_result: unique_ptr::with_ptr(rt::new_at(
                rt::operator_new(size_of::<DeepSerializedValue>()).cast::<DeepSerializedValue>(),
                DeepSerializedValue::new(),
            )),
        }
    }

    #[inline]
    pub unsafe fn cast_state(&self) -> Ptr<DeepSerializedValueBuilder<2>> { self.p().cast() }

    #[inline]
    pub unsafe fn destroy(&self) { self.m_result.destroy::<(), (), (), ()>(); }

    /// Defined below
    #[inline]
    pub unsafe fn set_type(&self, value: Ptr<String16>) -> Ptr<DeepSerializedValueBuilder<2>> {
        self.m_result.set_type(value);
        self.cast_state()
    }
}

impl rt::Destroy for DeepSerializedValueBuilder<0> {
    #[inline(always)]
    unsafe fn destroy(this: *mut DeepSerializedValueBuilder<0>) { DeepSerializedValueBuilder::<0>::destroy(&*this) }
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
        type_info: ptr::null(),
        slots: DeepSerializedValueVtable {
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

rt::derives!(RemoteObject, base_protocol_object: ProtocolObject<RemoteObject>);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RemoteObjectBuilder<const STATE: i32> {
    pub m_result: unique_ptr<RemoteObject, default_delete<RemoteObject>>,
}

impl RemoteObjectBuilder<2> {
    #[inline]
    pub unsafe fn build(&self) -> unique_ptr<RemoteObject, default_delete<RemoteObject>> {
        unique_ptr::new_move(self.m_result.p())
    }

    /// Defined below
    #[inline]
    pub unsafe fn set_subtype(&self, value: Ptr<String16>) -> Ptr<Self> {
        self.m_result.set_subtype(value);
        self.p()
    }

    /// Defined below
    #[inline]
    pub unsafe fn set_class_name(&self, value: Ptr<String16>) -> Ptr<Self> {
        self.m_result.set_class_name(value);
        self.p()
    }

    /// Defined below
    #[inline]
    pub unsafe fn set_value(&self, mut value: unique_ptr<Value, default_delete<Value>>) -> Ptr<Self> {
        let _value = rt::guard(value.p());
        self.m_result.set_value(unique_ptr::new_move(value.p()));
        self.p()
    }

    /// Defined below
    #[inline]
    pub unsafe fn set_unserializable_value(&self, value: Ptr<String16>) -> Ptr<Self> {
        self.m_result.set_unserializable_value(value);
        self.p()
    }

    /// Defined below
    #[inline]
    pub unsafe fn set_description(&self, value: Ptr<String16>) -> Ptr<Self> {
        self.m_result.set_description(value);
        self.p()
    }
}

impl RemoteObjectBuilder<0> {
    #[inline]
    pub unsafe fn new() -> Self {
        let p = rt::operator_new(size_of::<RemoteObject>()).cast::<RemoteObject>();
        p.construct();
        Self { m_result: unique_ptr::with_ptr(p) }
    }

    #[inline]
    pub unsafe fn cast_state(&self) -> Ptr<RemoteObjectBuilder<2>> { self.p().cast() }

    #[inline]
    pub unsafe fn destroy(&self) { self.m_result.destroy::<(), (), (), ()>(); }

    /// Defined below
    #[inline]
    pub unsafe fn set_type(&self, value: Ptr<String16>) -> Ptr<RemoteObjectBuilder<2>> {
        self.m_result.set_type(value);
        self.cast_state()
    }
}

impl rt::Destroy for RemoteObjectBuilder<0> {
    #[inline(always)]
    unsafe fn destroy(this: *mut RemoteObjectBuilder<0>) { RemoteObjectBuilder::<0>::destroy(&*this) }
}

impl RemoteObject {
    #[inline]
    pub unsafe fn get_type(&self, ret: Ptr<String16>) { *ret.m() = String16::new_copy(self.m_type.p()); }

    #[inline]
    pub unsafe fn get_class_name(&self, ret: Ptr<String16>, default_value: Ptr<String16>) {
        self.m_class_name.value_or_string16(ret, default_value);
    }

    #[inline]
    pub unsafe fn has_value(&self) -> bool { self.m_value.to_bool() }

    #[inline]
    pub unsafe fn has_unserializable_value(&self) -> bool { self.m_unserializable_value.to_bool() }

    #[inline]
    pub unsafe fn get_unserializable_value(&self, ret: Ptr<String16>, default_value: Ptr<String16>) {
        self.m_unserializable_value.value_or_string16(ret, default_value);
    }

    #[inline]
    pub unsafe fn get_description(&self, ret: Ptr<String16>, default_value: Ptr<String16>) {
        self.m_description.value_or_string16(ret, default_value);
    }

    #[inline]
    pub unsafe fn has_preview(&self) -> bool { self.m_preview.to_bool() }

    #[inline]
    pub unsafe fn has_custom_preview(&self) -> bool { self.m_custom_preview.to_bool() }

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
            type_info: ptr::null(),
            slots: RemoteObjectVtable {
                append_serialized: |p0, p1| unsafe { (*p0).append_serialized(Ptr::new(p1)) },
                destroy: |p0| unsafe { (*p0).destroy() },
                delete: |p0| unsafe {
                    (*p0).destroy();
                    rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
                },
            },
        },
        rt::VTable {
            offset_to_top: -(offset_of!(RemoteObject, base_remote_object) as isize),
            type_info: ptr::null(),
            slots: Runtime::RemoteObjectVtable {
                append_serialized: |p0, p1| unsafe {
                    Ptr::new(p0 as *mut u8)
                        .sub(offset_of!(RemoteObject, base_remote_object))
                        .cast::<RemoteObject>()
                        .append_serialized(Ptr::new(p1))
                },
                destroy: |p0| unsafe {
                    Ptr::new(p0 as *mut u8)
                        .sub(offset_of!(RemoteObject, base_remote_object))
                        .cast::<RemoteObject>()
                        .destroy()
                },
                delete: |p0| unsafe {
                    Ptr::new(p0 as *mut u8)
                        .sub(offset_of!(RemoteObject, base_remote_object))
                        .cast::<RemoteObject>()
                        .destroy();
                    rt::operator_delete(
                        Ptr::new(p0 as *mut u8).sub(offset_of!(RemoteObject, base_remote_object)).cast::<rt::c_void>(),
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

rt::derives!(CustomPreview, base: ProtocolObject<CustomPreview>);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CustomPreviewBuilder<const STATE: i32> {
    pub m_result: unique_ptr<CustomPreview, default_delete<CustomPreview>>,
}

impl CustomPreviewBuilder<2> {
    #[inline]
    pub unsafe fn build(&self) -> unique_ptr<CustomPreview, default_delete<CustomPreview>> {
        unique_ptr::new_move(self.m_result.p())
    }
}

impl CustomPreviewBuilder<0> {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            m_result: unique_ptr::with_ptr(rt::new_at(
                rt::operator_new(size_of::<CustomPreview>()).cast::<CustomPreview>(),
                CustomPreview::new(),
            )),
        }
    }

    #[inline]
    pub unsafe fn cast_state(&self) -> Ptr<CustomPreviewBuilder<2>> { self.p().cast() }

    #[inline]
    pub unsafe fn destroy(&self) { self.m_result.destroy::<(), (), (), ()>(); }

    /// Defined below
    #[inline]
    pub unsafe fn set_header(&self, value: Ptr<String16>) -> Ptr<CustomPreviewBuilder<2>> {
        self.m_result.set_header(value);
        self.cast_state()
    }
}

impl rt::Destroy for CustomPreviewBuilder<0> {
    #[inline(always)]
    unsafe fn destroy(this: *mut CustomPreviewBuilder<0>) { CustomPreviewBuilder::<0>::destroy(&*this) }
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
    type_info: ptr::null(),
    slots: CustomPreviewVtable {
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
pub struct ObjectPreview {
    pub base: ProtocolObject<ObjectPreview>,
    pub m_type: String16,
    pub m_subtype: OptionalString16,
    pub m_description: OptionalString16,
    pub m_overflow: bool,
    pub m_properties: unique_ptr<VectorPropertyPreview, default_delete<VectorPropertyPreview>>,
    pub m_entries: unique_ptr<VectorEntryPreview, default_delete<VectorEntryPreview>>,
}

rt::derives!(ObjectPreview, base: ProtocolObject<ObjectPreview>);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectPreviewBuilder<const STATE: i32> {
    pub m_result: unique_ptr<ObjectPreview, default_delete<ObjectPreview>>,
}

impl ObjectPreviewBuilder<14> {
    #[inline]
    pub unsafe fn build(&self) -> unique_ptr<ObjectPreview, default_delete<ObjectPreview>> {
        unique_ptr::new_move(self.m_result.p())
    }
}

impl ObjectPreviewBuilder<0> {
    #[inline]
    pub unsafe fn new() -> Self {
        let p = rt::operator_new(size_of::<ObjectPreview>()).cast::<ObjectPreview>();
        p.construct();
        Self { m_result: unique_ptr::with_ptr(p) }
    }

    #[inline]
    pub unsafe fn destroy(&self) { self.m_result.destroy::<(), (), (), ()>(); }

    /// Defined below
    #[inline]
    pub unsafe fn set_type(&self, value: Ptr<String16>) -> Ptr<ObjectPreviewBuilder<2>> {
        self.m_result.set_type(value);
        self.cast_state::<2>()
    }
}

impl<const STATE: i32> ObjectPreviewBuilder<STATE> {
    #[inline]
    pub unsafe fn cast_state<const N: i32>(&self) -> Ptr<ObjectPreviewBuilder<N>> { self.p().cast() }
}

impl rt::Destroy for ObjectPreviewBuilder<0> {
    #[inline(always)]
    unsafe fn destroy(this: *mut ObjectPreviewBuilder<0>) { ObjectPreviewBuilder::<0>::destroy(&*this) }
}

impl ObjectPreview {
    #[inline]
    pub unsafe fn get_type(&self, ret: Ptr<String16>) { *ret.m() = String16::new_copy(self.m_type.p()); }

    #[inline]
    pub unsafe fn get_description(&self, ret: Ptr<String16>, default_value: Ptr<String16>) {
        self.m_description.value_or_string16(ret, default_value);
    }

    #[inline]
    pub unsafe fn get_properties(&self) -> Ptr<VectorPropertyPreview> { self.m_properties.get() }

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
    type_info: ptr::null(),
    slots: ObjectPreviewVtable {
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
pub struct PropertyPreview {
    pub base: ProtocolObject<PropertyPreview>,
    pub m_name: String16,
    pub m_type: String16,
    pub m_value: OptionalString16,
    pub m_value_preview: unique_ptr<ObjectPreview, default_delete<ObjectPreview>>,
    pub m_subtype: OptionalString16,
}

rt::derives!(PropertyPreview, base: ProtocolObject<PropertyPreview>);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PropertyPreviewBuilder<const STATE: i32> {
    pub m_result: unique_ptr<PropertyPreview, default_delete<PropertyPreview>>,
}

impl PropertyPreviewBuilder<6> {
    #[inline]
    pub unsafe fn build(&self) -> unique_ptr<PropertyPreview, default_delete<PropertyPreview>> {
        unique_ptr::new_move(self.m_result.p())
    }
}

impl PropertyPreviewBuilder<0> {
    #[inline]
    pub unsafe fn new() -> Self {
        let p = rt::operator_new(size_of::<PropertyPreview>()).cast::<PropertyPreview>();
        p.construct();
        Self { m_result: unique_ptr::with_ptr(p) }
    }

    #[inline]
    pub unsafe fn destroy(&self) { self.m_result.destroy::<(), (), (), ()>(); }

    /// Defined below
    #[inline]
    pub unsafe fn set_name(&self, value: Ptr<String16>) -> Ptr<PropertyPreviewBuilder<2>> {
        self.m_result.set_name(value);
        self.cast_state::<2>()
    }
}

impl<const STATE: i32> PropertyPreviewBuilder<STATE> {
    #[inline]
    pub unsafe fn cast_state<const N: i32>(&self) -> Ptr<PropertyPreviewBuilder<N>> { self.p().cast() }

    /// Defined below
    #[inline]
    pub unsafe fn set_value(&self, value: Ptr<String16>) -> Ptr<Self> {
        self.m_result.set_value(value);
        self.p()
    }
}

impl rt::Destroy for PropertyPreviewBuilder<0> {
    #[inline(always)]
    unsafe fn destroy(this: *mut PropertyPreviewBuilder<0>) { PropertyPreviewBuilder::<0>::destroy(&*this) }
}

impl PropertyPreview {
    #[inline]
    pub unsafe fn get_name(&self, ret: Ptr<String16>) { *ret.m() = String16::new_copy(self.m_name.p()); }

    #[inline]
    pub unsafe fn get_value_preview(&self, default_value: Ptr<ObjectPreview>) -> Ptr<ObjectPreview> {
        if self.m_value_preview.to_bool() { self.m_value_preview.get() } else { default_value }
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
    type_info: ptr::null(),
    slots: PropertyPreviewVtable {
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
pub struct EntryPreview {
    pub base: ProtocolObject<EntryPreview>,
    pub m_key: unique_ptr<ObjectPreview, default_delete<ObjectPreview>>,
    pub m_value: unique_ptr<ObjectPreview, default_delete<ObjectPreview>>,
}

rt::derives!(EntryPreview, base: ProtocolObject<EntryPreview>);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EntryPreviewBuilder<const STATE: i32> {
    pub m_result: unique_ptr<EntryPreview, default_delete<EntryPreview>>,
}

impl EntryPreviewBuilder<2> {
    #[inline]
    pub unsafe fn build(&self) -> unique_ptr<EntryPreview, default_delete<EntryPreview>> {
        unique_ptr::new_move(self.m_result.p())
    }
}

impl EntryPreviewBuilder<0> {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            m_result: unique_ptr::with_ptr(rt::new_at(
                rt::operator_new(size_of::<EntryPreview>()).cast::<EntryPreview>(),
                EntryPreview::new(),
            )),
        }
    }

    #[inline]
    pub unsafe fn cast_state(&self) -> Ptr<EntryPreviewBuilder<2>> { self.p().cast() }

    #[inline]
    pub unsafe fn destroy(&self) { self.m_result.destroy::<(), (), (), ()>(); }

    /// Defined below
    #[inline]
    pub unsafe fn set_value(
        &self,
        mut value: unique_ptr<ObjectPreview, default_delete<ObjectPreview>>,
    ) -> Ptr<EntryPreviewBuilder<2>> {
        let _value = rt::guard(value.p());
        self.m_result.set_value(unique_ptr::new_move(value.p()));
        self.cast_state()
    }
}

impl rt::Destroy for EntryPreviewBuilder<0> {
    #[inline(always)]
    unsafe fn destroy(this: *mut EntryPreviewBuilder<0>) { EntryPreviewBuilder::<0>::destroy(&*this) }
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
    type_info: ptr::null(),
    slots: EntryPreviewVtable {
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
pub struct PropertyDescriptor {
    pub base: ProtocolObject<PropertyDescriptor>,
    pub m_name: String16,
    pub m_value: unique_ptr<RemoteObject, default_delete<RemoteObject>>,
    pub m_writable: optional_2<bool>,
    pub m_get: unique_ptr<RemoteObject, default_delete<RemoteObject>>,
    pub m_set: unique_ptr<RemoteObject, default_delete<RemoteObject>>,
    pub m_configurable: bool,
    pub m_enumerable: bool,
    pub m_was_thrown: optional_2<bool>,
    pub m_is_own: optional_2<bool>,
    pub m_symbol: unique_ptr<RemoteObject, default_delete<RemoteObject>>,
}

rt::derives!(PropertyDescriptor, base: ProtocolObject<PropertyDescriptor>);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PropertyDescriptorBuilder<const STATE: i32> {
    pub m_result: unique_ptr<PropertyDescriptor, default_delete<PropertyDescriptor>>,
}

impl PropertyDescriptorBuilder<14> {
    #[inline]
    pub unsafe fn build(&self) -> unique_ptr<PropertyDescriptor, default_delete<PropertyDescriptor>> {
        unique_ptr::new_move(self.m_result.p())
    }

    /// Defined below
    #[inline]
    pub unsafe fn set_is_own(&self, value: bool) -> Ptr<Self> {
        self.m_result.set_is_own(value);
        self.p()
    }
}

impl PropertyDescriptorBuilder<0> {
    #[inline]
    pub unsafe fn new() -> Self {
        let p = rt::operator_new(size_of::<PropertyDescriptor>()).cast::<PropertyDescriptor>();
        p.construct();
        Self { m_result: unique_ptr::with_ptr(p) }
    }

    #[inline]
    pub unsafe fn destroy(&self) { self.m_result.destroy::<(), (), (), ()>(); }

    /// Defined below
    #[inline]
    pub unsafe fn set_name(&self, value: Ptr<String16>) -> Ptr<PropertyDescriptorBuilder<2>> {
        self.m_result.set_name(value);
        self.cast_state::<2>()
    }
}

impl<const STATE: i32> PropertyDescriptorBuilder<STATE> {
    #[inline]
    pub unsafe fn cast_state<const N: i32>(&self) -> Ptr<PropertyDescriptorBuilder<N>> { self.p().cast() }
}

impl rt::Destroy for PropertyDescriptorBuilder<0> {
    #[inline(always)]
    unsafe fn destroy(this: *mut PropertyDescriptorBuilder<0>) { PropertyDescriptorBuilder::<0>::destroy(&*this) }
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
        type_info: ptr::null(),
        slots: PropertyDescriptorVtable {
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
pub struct InternalPropertyDescriptor {
    pub base: ProtocolObject<InternalPropertyDescriptor>,
    pub m_name: String16,
    pub m_value: unique_ptr<RemoteObject, default_delete<RemoteObject>>,
}

rt::derives!(InternalPropertyDescriptor, base: ProtocolObject<InternalPropertyDescriptor>);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InternalPropertyDescriptorBuilder<const STATE: i32> {
    pub m_result: unique_ptr<InternalPropertyDescriptor, default_delete<InternalPropertyDescriptor>>,
}

impl InternalPropertyDescriptorBuilder<2> {
    #[inline]
    pub unsafe fn build(&self) -> unique_ptr<InternalPropertyDescriptor, default_delete<InternalPropertyDescriptor>> {
        unique_ptr::new_move(self.m_result.p())
    }

    /// Defined below
    #[inline]
    pub unsafe fn set_value(&self, mut value: unique_ptr<RemoteObject, default_delete<RemoteObject>>) -> Ptr<Self> {
        let _value = rt::guard(value.p());
        self.m_result.set_value(unique_ptr::new_move(value.p()));
        self.p()
    }
}

impl InternalPropertyDescriptorBuilder<0> {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            m_result: unique_ptr::with_ptr(rt::new_at(
                rt::operator_new(size_of::<InternalPropertyDescriptor>()).cast::<InternalPropertyDescriptor>(),
                InternalPropertyDescriptor::new(),
            )),
        }
    }

    #[inline]
    pub unsafe fn cast_state(&self) -> Ptr<InternalPropertyDescriptorBuilder<2>> { self.p().cast() }

    #[inline]
    pub unsafe fn destroy(&self) { self.m_result.destroy::<(), (), (), ()>(); }

    /// Defined below
    #[inline]
    pub unsafe fn set_name(&self, value: Ptr<String16>) -> Ptr<InternalPropertyDescriptorBuilder<2>> {
        self.m_result.set_name(value);
        self.cast_state()
    }
}

impl rt::Destroy for InternalPropertyDescriptorBuilder<0> {
    #[inline(always)]
    unsafe fn destroy(this: *mut InternalPropertyDescriptorBuilder<0>) {
        InternalPropertyDescriptorBuilder::<0>::destroy(&*this)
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
        type_info: ptr::null(),
        slots: InternalPropertyDescriptorVtable {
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
pub struct PrivatePropertyDescriptor {
    pub base: ProtocolObject<PrivatePropertyDescriptor>,
    pub m_name: String16,
    pub m_value: unique_ptr<RemoteObject, default_delete<RemoteObject>>,
    pub m_get: unique_ptr<RemoteObject, default_delete<RemoteObject>>,
    pub m_set: unique_ptr<RemoteObject, default_delete<RemoteObject>>,
}

rt::derives!(PrivatePropertyDescriptor, base: ProtocolObject<PrivatePropertyDescriptor>);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PrivatePropertyDescriptorBuilder<const STATE: i32> {
    pub m_result: unique_ptr<PrivatePropertyDescriptor, default_delete<PrivatePropertyDescriptor>>,
}

impl PrivatePropertyDescriptorBuilder<2> {
    #[inline]
    pub unsafe fn build(&self) -> unique_ptr<PrivatePropertyDescriptor, default_delete<PrivatePropertyDescriptor>> {
        unique_ptr::new_move(self.m_result.p())
    }
}

impl PrivatePropertyDescriptorBuilder<0> {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            m_result: unique_ptr::with_ptr(rt::new_at(
                rt::operator_new(size_of::<PrivatePropertyDescriptor>()).cast::<PrivatePropertyDescriptor>(),
                PrivatePropertyDescriptor::new(),
            )),
        }
    }

    #[inline]
    pub unsafe fn cast_state(&self) -> Ptr<PrivatePropertyDescriptorBuilder<2>> { self.p().cast() }

    #[inline]
    pub unsafe fn destroy(&self) { self.m_result.destroy::<(), (), (), ()>(); }

    /// Defined below
    #[inline]
    pub unsafe fn set_name(&self, value: Ptr<String16>) -> Ptr<PrivatePropertyDescriptorBuilder<2>> {
        self.m_result.set_name(value);
        self.cast_state()
    }
}

impl rt::Destroy for PrivatePropertyDescriptorBuilder<0> {
    #[inline(always)]
    unsafe fn destroy(this: *mut PrivatePropertyDescriptorBuilder<0>) {
        PrivatePropertyDescriptorBuilder::<0>::destroy(&*this)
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
        type_info: ptr::null(),
        slots: PrivatePropertyDescriptorVtable {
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
pub struct CallArgument {
    pub base: ProtocolObject<CallArgument>,
    pub m_value: unique_ptr<Value, default_delete<Value>>,
    pub m_unserializable_value: OptionalString16,
    pub m_object_id: OptionalString16,
}

rt::derives!(CallArgument, base: ProtocolObject<CallArgument>);

impl CallArgument {
    #[inline]
    pub unsafe fn has_value(&self) -> bool { self.m_value.to_bool() }

    #[inline]
    pub unsafe fn get_value(&self, default_value: Ptr<Value>) -> Ptr<Value> {
        if self.m_value.to_bool() { self.m_value.get() } else { default_value }
    }

    #[inline]
    pub unsafe fn has_unserializable_value(&self) -> bool { self.m_unserializable_value.to_bool() }

    #[inline]
    pub unsafe fn get_unserializable_value(&self, ret: Ptr<String16>, default_value: Ptr<String16>) {
        self.m_unserializable_value.value_or_string16(ret, default_value);
    }

    #[inline]
    pub unsafe fn has_object_id(&self) -> bool { self.m_object_id.to_bool() }

    #[inline]
    pub unsafe fn get_object_id(&self, ret: Ptr<String16>, default_value: Ptr<String16>) {
        self.m_object_id.value_or_string16(ret, default_value);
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
    type_info: ptr::null(),
    slots: CallArgumentVtable {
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
pub struct ExecutionContextDescription {
    pub base: ProtocolObject<ExecutionContextDescription>,
    pub m_id: i32,
    pub m_origin: String16,
    pub m_name: String16,
    pub m_unique_id: String16,
    pub m_aux_data: unique_ptr<DictionaryValue, default_delete<DictionaryValue>>,
}

rt::derives!(ExecutionContextDescription, base: ProtocolObject<ExecutionContextDescription>);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExecutionContextDescriptionBuilder<const STATE: i32> {
    pub m_result: unique_ptr<ExecutionContextDescription, default_delete<ExecutionContextDescription>>,
}

impl ExecutionContextDescriptionBuilder<30> {
    #[inline]
    pub unsafe fn build(&self) -> unique_ptr<ExecutionContextDescription, default_delete<ExecutionContextDescription>> {
        unique_ptr::new_move(self.m_result.p())
    }
}

impl ExecutionContextDescriptionBuilder<0> {
    #[inline]
    pub unsafe fn new() -> Self {
        let p = rt::operator_new(size_of::<ExecutionContextDescription>()).cast::<ExecutionContextDescription>();
        p.construct();
        Self { m_result: unique_ptr::with_ptr(p) }
    }

    #[inline]
    pub unsafe fn destroy(&self) { self.m_result.destroy::<(), (), (), ()>(); }

    /// Defined below
    #[inline]
    pub unsafe fn set_id(&self, value: i32) -> Ptr<ExecutionContextDescriptionBuilder<2>> {
        self.m_result.set_id(value);
        self.cast_state::<2>()
    }
}

impl<const STATE: i32> ExecutionContextDescriptionBuilder<STATE> {
    #[inline]
    pub unsafe fn cast_state<const N: i32>(&self) -> Ptr<ExecutionContextDescriptionBuilder<N>> { self.p().cast() }
}

impl rt::Destroy for ExecutionContextDescriptionBuilder<0> {
    #[inline(always)]
    unsafe fn destroy(this: *mut ExecutionContextDescriptionBuilder<0>) {
        ExecutionContextDescriptionBuilder::<0>::destroy(&*this)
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
        type_info: ptr::null(),
        slots: ExecutionContextDescriptionVtable {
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
    pub m_execution_context_id: optional_2<i32>,
    pub m_exception_meta_data: unique_ptr<DictionaryValue, default_delete<DictionaryValue>>,
}

rt::derives!(ExceptionDetails, base: ProtocolObject<ExceptionDetails>);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExceptionDetailsBuilder<const STATE: i32> {
    pub m_result: unique_ptr<ExceptionDetails, default_delete<ExceptionDetails>>,
}

impl ExceptionDetailsBuilder<30> {
    #[inline]
    pub unsafe fn build(&self) -> unique_ptr<ExceptionDetails, default_delete<ExceptionDetails>> {
        unique_ptr::new_move(self.m_result.p())
    }
}

impl ExceptionDetailsBuilder<0> {
    #[inline]
    pub unsafe fn new() -> Self {
        let p = rt::operator_new(size_of::<ExceptionDetails>()).cast::<ExceptionDetails>();
        p.construct();
        Self { m_result: unique_ptr::with_ptr(p) }
    }

    #[inline]
    pub unsafe fn destroy(&self) { self.m_result.destroy::<(), (), (), ()>(); }

    /// Defined below
    #[inline]
    pub unsafe fn set_exception_id(&self, value: i32) -> Ptr<ExceptionDetailsBuilder<2>> {
        self.m_result.set_exception_id(value);
        self.cast_state::<2>()
    }
}

impl<const STATE: i32> ExceptionDetailsBuilder<STATE> {
    #[inline]
    pub unsafe fn cast_state<const N: i32>(&self) -> Ptr<ExceptionDetailsBuilder<N>> { self.p().cast() }
}

impl rt::Destroy for ExceptionDetailsBuilder<0> {
    #[inline(always)]
    unsafe fn destroy(this: *mut ExceptionDetailsBuilder<0>) { ExceptionDetailsBuilder::<0>::destroy(&*this) }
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
    type_info: ptr::null(),
    slots: ExceptionDetailsVtable {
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
pub struct CallFrame {
    pub base: ProtocolObject<CallFrame>,
    pub m_function_name: String16,
    pub m_script_id: String16,
    pub m_url: String16,
    pub m_line_number: i32,
    pub m_column_number: i32,
}

rt::derives!(CallFrame, base: ProtocolObject<CallFrame>);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallFrameBuilder<const STATE: i32> {
    pub m_result: unique_ptr<CallFrame, default_delete<CallFrame>>,
}

impl CallFrameBuilder<62> {
    #[inline]
    pub unsafe fn build(&self) -> unique_ptr<CallFrame, default_delete<CallFrame>> {
        unique_ptr::new_move(self.m_result.p())
    }
}

impl CallFrameBuilder<0> {
    #[inline]
    pub unsafe fn new() -> Self {
        let p = rt::operator_new(size_of::<CallFrame>()).cast::<CallFrame>();
        p.construct();
        Self { m_result: unique_ptr::with_ptr(p) }
    }

    #[inline]
    pub unsafe fn destroy(&self) { self.m_result.destroy::<(), (), (), ()>(); }

    /// Defined below
    #[inline]
    pub unsafe fn set_function_name(&self, value: Ptr<String16>) -> Ptr<CallFrameBuilder<2>> {
        self.m_result.set_function_name(value);
        self.cast_state::<2>()
    }
}

impl<const STATE: i32> CallFrameBuilder<STATE> {
    #[inline]
    pub unsafe fn cast_state<const N: i32>(&self) -> Ptr<CallFrameBuilder<N>> { self.p().cast() }
}

impl rt::Destroy for CallFrameBuilder<0> {
    #[inline(always)]
    unsafe fn destroy(this: *mut CallFrameBuilder<0>) { CallFrameBuilder::<0>::destroy(&*this) }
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
    type_info: ptr::null(),
    slots: CallFrameVtable {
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
pub struct StackTrace {
    pub base_protocol_object: ProtocolObject<StackTrace>,
    pub base_stack_trace: Runtime::StackTrace,
    pub m_description: OptionalString16,
    pub m_call_frames: unique_ptr<VectorCallFrame_2, default_delete<VectorCallFrame_2>>,
    pub m_parent: unique_ptr<StackTrace, default_delete<StackTrace>>,
    pub m_parent_id: unique_ptr<StackTraceId, default_delete<StackTraceId>>,
}

rt::derives!(StackTrace, base_protocol_object: ProtocolObject<StackTrace>);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StackTraceBuilder<const STATE: i32> {
    pub m_result: unique_ptr<StackTrace, default_delete<StackTrace>>,
}

impl StackTraceBuilder<2> {
    #[inline]
    pub unsafe fn build(&self) -> unique_ptr<StackTrace, default_delete<StackTrace>> {
        unique_ptr::new_move(self.m_result.p())
    }
}

impl StackTraceBuilder<0> {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            m_result: unique_ptr::with_ptr(rt::new_at(
                rt::operator_new(size_of::<StackTrace>()).cast::<StackTrace>(),
                StackTrace::new(),
            )),
        }
    }

    #[inline]
    pub unsafe fn cast_state(&self) -> Ptr<StackTraceBuilder<2>> { self.p().cast() }

    #[inline]
    pub unsafe fn destroy(&self) { self.m_result.destroy::<(), (), (), ()>(); }

    /// Defined below
    #[inline]
    pub unsafe fn set_call_frames(
        &self,
        mut value: unique_ptr<VectorCallFrame_2, default_delete<VectorCallFrame_2>>,
    ) -> Ptr<StackTraceBuilder<2>> {
        let _value = rt::guard(value.p());
        self.m_result.set_call_frames(unique_ptr::new_move(value.p()));
        self.cast_state()
    }
}

impl rt::Destroy for StackTraceBuilder<0> {
    #[inline(always)]
    unsafe fn destroy(this: *mut StackTraceBuilder<0>) { StackTraceBuilder::<0>::destroy(&*this) }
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
            type_info: ptr::null(),
            slots: StackTraceVtable {
                append_serialized: |p0, p1| unsafe { (*p0).append_serialized(Ptr::new(p1)) },
                destroy: |p0| unsafe { (*p0).destroy() },
                delete: |p0| unsafe {
                    (*p0).destroy();
                    rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
                },
            },
        },
        rt::VTable {
            offset_to_top: -(offset_of!(StackTrace, base_stack_trace) as isize),
            type_info: ptr::null(),
            slots: Runtime::StackTraceVtable {
                append_serialized: |p0, p1| unsafe {
                    Ptr::new(p0 as *mut u8)
                        .sub(offset_of!(StackTrace, base_stack_trace))
                        .cast::<StackTrace>()
                        .append_serialized(Ptr::new(p1))
                },
                destroy: |p0| unsafe {
                    Ptr::new(p0 as *mut u8).sub(offset_of!(StackTrace, base_stack_trace)).cast::<StackTrace>().destroy()
                },
                delete: |p0| unsafe {
                    Ptr::new(p0 as *mut u8)
                        .sub(offset_of!(StackTrace, base_stack_trace))
                        .cast::<StackTrace>()
                        .destroy();
                    rt::operator_delete(
                        Ptr::new(p0 as *mut u8).sub(offset_of!(StackTrace, base_stack_trace)).cast::<rt::c_void>(),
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

rt::derives!(StackTraceId, base_protocol_object: ProtocolObject<StackTraceId>);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StackTraceIdBuilder<const STATE: i32> {
    pub m_result: unique_ptr<StackTraceId, default_delete<StackTraceId>>,
}

impl StackTraceIdBuilder<2> {
    #[inline]
    pub unsafe fn build(&self) -> unique_ptr<StackTraceId, default_delete<StackTraceId>> {
        unique_ptr::new_move(self.m_result.p())
    }

    /// Defined below
    #[inline]
    pub unsafe fn set_debugger_id(&self, value: Ptr<String16>) -> Ptr<Self> {
        self.m_result.set_debugger_id(value);
        self.p()
    }
}

impl StackTraceIdBuilder<0> {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            m_result: unique_ptr::with_ptr(rt::new_at(
                rt::operator_new(size_of::<StackTraceId>()).cast::<StackTraceId>(),
                StackTraceId::new(),
            )),
        }
    }

    #[inline]
    pub unsafe fn cast_state(&self) -> Ptr<StackTraceIdBuilder<2>> { self.p().cast() }

    #[inline]
    pub unsafe fn destroy(&self) { self.m_result.destroy::<(), (), (), ()>(); }

    /// Defined below
    #[inline]
    pub unsafe fn set_id(&self, value: Ptr<String16>) -> Ptr<StackTraceIdBuilder<2>> {
        self.m_result.set_id(value);
        self.cast_state()
    }
}

impl rt::Destroy for StackTraceIdBuilder<0> {
    #[inline(always)]
    unsafe fn destroy(this: *mut StackTraceIdBuilder<0>) { StackTraceIdBuilder::<0>::destroy(&*this) }
}

impl StackTraceId {
    #[inline]
    pub unsafe fn get_id(&self, ret: Ptr<String16>) { *ret.m() = String16::new_copy(self.m_id.p()); }

    #[inline]
    pub unsafe fn has_debugger_id(&self) -> bool { self.m_debugger_id.to_bool() }

    #[inline]
    pub unsafe fn get_debugger_id(&self, ret: Ptr<String16>, default_value: Ptr<String16>) {
        self.m_debugger_id.value_or_string16(ret, default_value);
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
            type_info: ptr::null(),
            slots: StackTraceIdVtable {
                append_serialized: |p0, p1| unsafe { (*p0).append_serialized(Ptr::new(p1)) },
                destroy: |p0| unsafe { (*p0).destroy() },
                delete: |p0| unsafe {
                    (*p0).destroy();
                    rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
                },
            },
        },
        rt::VTable {
            offset_to_top: -(offset_of!(StackTraceId, base_stack_trace_id) as isize),
            type_info: ptr::null(),
            slots: Runtime::StackTraceIdVtable {
                append_serialized: |p0, p1| unsafe {
                    Ptr::new(p0 as *mut u8)
                        .sub(offset_of!(StackTraceId, base_stack_trace_id))
                        .cast::<StackTraceId>()
                        .append_serialized(Ptr::new(p1))
                },
                destroy: |p0| unsafe {
                    Ptr::new(p0 as *mut u8)
                        .sub(offset_of!(StackTraceId, base_stack_trace_id))
                        .cast::<StackTraceId>()
                        .destroy()
                },
                delete: |p0| unsafe {
                    Ptr::new(p0 as *mut u8)
                        .sub(offset_of!(StackTraceId, base_stack_trace_id))
                        .cast::<StackTraceId>()
                        .destroy();
                    rt::operator_delete(
                        Ptr::new(p0 as *mut u8).sub(offset_of!(StackTraceId, base_stack_trace_id)).cast::<rt::c_void>(),
                    );
                },
            },
        },
    ));

impl SerializationOptions {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<SerializationOptionsVtable>>()).delete)(self.p().raw()) }

    /// Defined below
    /// ------------- Type and builder method definitions.
    ///
    /// These methods separate from the type declaration because of
    /// https://github.com/llvm/llvm-project/issues/59966. The DevTools protocol has
    /// mutually recursive types, so we cannot simply reorder the types.
    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(SERIALIZATION_OPTIONS_VTABLE));
        self.m_additional_parameters.destroy::<(), (), (), ()>();
        self.m_serialization.destroy();
        ProtocolObject::<Self>::destroy(self);
    }

    /// Defined below
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self {
            base: ProtocolObject::<Self>::new(),
            m_serialization: String16::new(),
            m_max_depth: optional_2::new(),
            m_additional_parameters: unique_ptr::new(),
        };
        this.vptr = Ptr::new(rt::table!(SERIALIZATION_OPTIONS_VTABLE));
        this
    }
}

rt::forward!(SerializationOptions as New: new() -> Self = Self::new);

impl DeepSerializedValue {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<DeepSerializedValueVtable>>()).delete)(self.p().raw()) }

    /// Defined below
    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(DEEP_SERIALIZED_VALUE_VTABLE));
        self.m_object_id.destroy();
        self.m_value.destroy::<(), (), (), ()>();
        self.m_type.destroy();
        ProtocolObject::<Self>::destroy(self);
    }

    /// Defined below
    #[inline]
    pub unsafe fn set_type(&self, value: Ptr<String16>) { self.m_type.assign(value); }

    /// Defined below
    #[inline]
    pub unsafe fn set_value(&self, mut value: unique_ptr<Value, default_delete<Value>>) {
        let _value = rt::guard(value.p());
        self.m_value.assign_move::<(), (), ()>(value.p());
    }

    /// Defined below
    #[inline]
    pub unsafe fn set_weak_local_object_reference(&self, value: i32) {
        self.m().m_weak_local_object_reference = optional_2::from_value_2(value);
    }

    /// Defined below
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self {
            base: ProtocolObject::<Self>::new(),
            m_type: String16::new(),
            m_value: unique_ptr::new(),
            m_object_id: OptionalString16::new(),
            m_weak_local_object_reference: optional_2::new(),
        };
        this.vptr = Ptr::new(rt::table!(DEEP_SERIALIZED_VALUE_VTABLE));
        this
    }
}

rt::forward!(DeepSerializedValue as New: new() -> Self = Self::new);

impl RemoteObject {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<RemoteObjectVtable>>()).delete)(self.p().raw()) }

    /// Defined below
    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(REMOTE_OBJECT_VTABLE));
        self.m().base_remote_object.vptr = Ptr::new(rt::table!(REMOTE_OBJECT_VTABLE, 1));
        self.m_custom_preview.destroy::<(), (), (), ()>();
        self.m_preview.destroy::<(), (), (), ()>();
        self.m_object_id.destroy();
        self.m_deep_serialized_value.destroy::<(), (), (), ()>();
        self.m_description.destroy();
        self.m_unserializable_value.destroy();
        self.m_value.destroy::<(), (), (), ()>();
        self.m_class_name.destroy();
        self.m_subtype.destroy();
        self.m_type.destroy();
        rt::base_after!(self.p(), ProtocolObject<Self>, Runtime::RemoteObject).destroy();
        ProtocolObject::<Self>::destroy(self);
    }

    /// Defined below
    #[inline]
    pub unsafe fn set_type(&self, value: Ptr<String16>) { self.m_type.assign(value); }

    /// Defined below
    #[inline]
    pub unsafe fn set_subtype(&self, value: Ptr<String16>) { self.m_subtype.assign_value(value); }

    /// Defined below
    #[inline]
    pub unsafe fn set_class_name(&self, value: Ptr<String16>) { self.m_class_name.assign_value(value); }

    /// Defined below
    #[inline]
    pub unsafe fn set_value(&self, mut value: unique_ptr<Value, default_delete<Value>>) {
        let _value = rt::guard(value.p());
        self.m_value.assign_move::<(), (), ()>(value.p());
    }

    /// Defined below
    #[inline]
    pub unsafe fn set_unserializable_value(&self, value: Ptr<String16>) {
        self.m_unserializable_value.assign_value(value);
    }

    /// Defined below
    #[inline]
    pub unsafe fn set_description(&self, value: Ptr<String16>) { self.m_description.assign_value(value); }

    /// Defined below
    #[inline]
    pub unsafe fn set_deep_serialized_value(
        &self,
        mut value: unique_ptr<DeepSerializedValue, default_delete<DeepSerializedValue>>,
    ) {
        let _value = rt::guard(value.p());
        self.m_deep_serialized_value.assign_move::<(), (), ()>(value.p());
    }

    /// Defined below
    #[inline]
    pub unsafe fn set_object_id(&self, value: Ptr<String16>) { self.m_object_id.assign_value(value); }

    /// Defined below
    #[inline]
    pub unsafe fn set_preview(&self, mut value: unique_ptr<ObjectPreview, default_delete<ObjectPreview>>) {
        let _value = rt::guard(value.p());
        self.m_preview.assign_move::<(), (), ()>(value.p());
    }

    /// Defined below
    #[inline]
    pub unsafe fn set_custom_preview(&self, mut value: unique_ptr<CustomPreview, default_delete<CustomPreview>>) {
        let _value = rt::guard(value.p());
        self.m_custom_preview.assign_move::<(), (), ()>(value.p());
    }

    /// Defined below
    #[inline]
    pub unsafe fn construct(&self) {
        *self.p().cast::<ProtocolObject<Self>>().m() = ProtocolObject::<Self>::new();
        *rt::base_after!(self.p(), ProtocolObject<Self>, Runtime::RemoteObject).m() = Runtime::RemoteObject::new();
        self.m().vptr = Ptr::new(rt::table!(REMOTE_OBJECT_VTABLE));
        self.m().base_remote_object.vptr = Ptr::new(rt::table!(REMOTE_OBJECT_VTABLE, 1));
        self.m().m_type = String16::new();
        self.m().m_subtype = OptionalString16::new();
        self.m().m_class_name = OptionalString16::new();
        self.m().m_value = unique_ptr::<Value, default_delete<Value>>::new();
        self.m().m_unserializable_value = OptionalString16::new();
        self.m().m_description = OptionalString16::new();
        self.m().m_deep_serialized_value =
            unique_ptr::<DeepSerializedValue, default_delete<DeepSerializedValue>>::new();
        self.m().m_object_id = OptionalString16::new();
        self.m().m_preview = unique_ptr::<ObjectPreview, default_delete<ObjectPreview>>::new();
        self.m().m_custom_preview = unique_ptr::<CustomPreview, default_delete<CustomPreview>>::new();
    }
}

impl CustomPreview {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<CustomPreviewVtable>>()).delete)(self.p().raw()) }

    /// Defined below
    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(CUSTOM_PREVIEW_VTABLE));
        self.m_body_getter_id.destroy();
        self.m_header.destroy();
        ProtocolObject::<Self>::destroy(self);
    }

    /// Defined below
    #[inline]
    pub unsafe fn set_header(&self, value: Ptr<String16>) { self.m_header.assign(value); }

    /// Defined below
    #[inline]
    pub unsafe fn set_body_getter_id(&self, value: Ptr<String16>) { self.m_body_getter_id.assign_value(value); }

    /// Defined below
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self {
            base: ProtocolObject::<Self>::new(),
            m_header: String16::new(),
            m_body_getter_id: OptionalString16::new(),
        };
        this.vptr = Ptr::new(rt::table!(CUSTOM_PREVIEW_VTABLE));
        this
    }
}

rt::forward!(CustomPreview as New: new() -> Self = Self::new);

impl ObjectPreview {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<ObjectPreviewVtable>>()).delete)(self.p().raw()) }

    /// Defined below
    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(OBJECT_PREVIEW_VTABLE));
        self.m_entries.destroy::<(), (), (), ()>();
        self.m_properties.destroy::<(), (), (), ()>();
        self.m_description.destroy();
        self.m_subtype.destroy();
        self.m_type.destroy();
        ProtocolObject::<Self>::destroy(self);
    }

    /// Defined below
    #[inline]
    pub unsafe fn set_type(&self, value: Ptr<String16>) { self.m_type.assign(value); }

    /// Defined below
    #[inline]
    pub unsafe fn set_subtype(&self, value: Ptr<String16>) { self.m_subtype.assign_value(value); }

    /// Defined below
    #[inline]
    pub unsafe fn set_description(&self, value: Ptr<String16>) { self.m_description.assign_value(value); }

    /// Defined below
    #[inline]
    pub unsafe fn set_overflow(&self, value: bool) { self.m().m_overflow = value; }

    /// Defined below
    #[inline]
    pub unsafe fn set_properties(
        &self,
        mut value: unique_ptr<VectorPropertyPreview, default_delete<VectorPropertyPreview>>,
    ) {
        let _value = rt::guard(value.p());
        self.m_properties.assign_move::<(), (), ()>(value.p());
    }

    /// Defined below
    #[inline]
    pub unsafe fn set_entries(&self, mut value: unique_ptr<VectorEntryPreview, default_delete<VectorEntryPreview>>) {
        let _value = rt::guard(value.p());
        self.m_entries.assign_move::<(), (), ()>(value.p());
    }
}

impl ObjectPreviewBuilder<2> {
    /// Defined below
    #[inline]
    pub unsafe fn set_description(&self, value: Ptr<String16>) -> Ptr<Self> {
        self.m_result.set_description(value);
        self.p()
    }

    /// Defined below
    #[inline]
    pub unsafe fn set_overflow(&self, value: bool) -> Ptr<ObjectPreviewBuilder<6>> {
        self.m_result.set_overflow(value);
        self.cast_state::<6>()
    }
}

impl ObjectPreviewBuilder<6> {
    /// Defined below
    #[inline]
    pub unsafe fn set_properties(
        &self,
        mut value: unique_ptr<VectorPropertyPreview, default_delete<VectorPropertyPreview>>,
    ) -> Ptr<ObjectPreviewBuilder<14>> {
        let _value = rt::guard(value.p());
        self.m_result.set_properties(unique_ptr::new_move(value.p()));
        self.cast_state::<14>()
    }
}

impl ObjectPreview {
    /// Defined below
    #[inline]
    pub unsafe fn construct(&self) {
        *self.p().cast::<ProtocolObject<Self>>().m() = ProtocolObject::<Self>::new();
        self.m().vptr = Ptr::new(rt::table!(OBJECT_PREVIEW_VTABLE));
        self.m().m_type = String16::new();
        self.m().m_subtype = OptionalString16::new();
        self.m().m_description = OptionalString16::new();
        self.m().m_properties = unique_ptr::<VectorPropertyPreview, default_delete<VectorPropertyPreview>>::new();
        self.m().m_entries = unique_ptr::<VectorEntryPreview, default_delete<VectorEntryPreview>>::new();
        self.m().m_overflow = false;
    }
}

impl PropertyPreview {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<PropertyPreviewVtable>>()).delete)(self.p().raw()) }

    /// Defined below
    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(PROPERTY_PREVIEW_VTABLE));
        self.m_subtype.destroy();
        self.m_value_preview.destroy::<(), (), (), ()>();
        self.m_value.destroy();
        self.m_type.destroy();
        self.m_name.destroy();
        ProtocolObject::<Self>::destroy(self);
    }

    /// Defined below
    #[inline]
    pub unsafe fn set_name(&self, value: Ptr<String16>) { self.m_name.assign(value); }

    /// Defined below
    #[inline]
    pub unsafe fn set_type(&self, value: Ptr<String16>) { self.m_type.assign(value); }

    /// Defined below
    #[inline]
    pub unsafe fn set_value(&self, value: Ptr<String16>) { self.m_value.assign_value(value); }

    /// Defined below
    #[inline]
    pub unsafe fn set_value_preview(&self, mut value: unique_ptr<ObjectPreview, default_delete<ObjectPreview>>) {
        let _value = rt::guard(value.p());
        self.m_value_preview.assign_move::<(), (), ()>(value.p());
    }

    /// Defined below
    #[inline]
    pub unsafe fn set_subtype(&self, value: Ptr<String16>) { self.m_subtype.assign_value(value); }
}

impl PropertyPreviewBuilder<2> {
    /// Defined below
    #[inline]
    pub unsafe fn set_type(&self, value: Ptr<String16>) -> Ptr<PropertyPreviewBuilder<6>> {
        self.m_result.set_type(value);
        self.cast_state::<6>()
    }
}

impl PropertyPreview {
    /// Defined below
    #[inline]
    pub unsafe fn construct(&self) {
        *self.p().cast::<ProtocolObject<Self>>().m() = ProtocolObject::<Self>::new();
        self.m().vptr = Ptr::new(rt::table!(PROPERTY_PREVIEW_VTABLE));
        self.m().m_name = String16::new();
        self.m().m_type = String16::new();
        self.m().m_value = OptionalString16::new();
        self.m().m_value_preview = unique_ptr::<ObjectPreview, default_delete<ObjectPreview>>::new();
        self.m().m_subtype = OptionalString16::new();
    }
}

impl EntryPreview {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<EntryPreviewVtable>>()).delete)(self.p().raw()) }

    /// Defined below
    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(ENTRY_PREVIEW_VTABLE));
        self.m_value.destroy::<(), (), (), ()>();
        self.m_key.destroy::<(), (), (), ()>();
        ProtocolObject::<Self>::destroy(self);
    }

    /// Defined below
    #[inline]
    pub unsafe fn set_key(&self, mut value: unique_ptr<ObjectPreview, default_delete<ObjectPreview>>) {
        let _value = rt::guard(value.p());
        self.m_key.assign_move::<(), (), ()>(value.p());
    }

    /// Defined below
    #[inline]
    pub unsafe fn set_value(&self, mut value: unique_ptr<ObjectPreview, default_delete<ObjectPreview>>) {
        let _value = rt::guard(value.p());
        self.m_value.assign_move::<(), (), ()>(value.p());
    }

    /// Defined below
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this =
            Self { base: ProtocolObject::<Self>::new(), m_key: unique_ptr::new(), m_value: unique_ptr::new() };
        this.vptr = Ptr::new(rt::table!(ENTRY_PREVIEW_VTABLE));
        this
    }
}

rt::forward!(EntryPreview as New: new() -> Self = Self::new);

impl PropertyDescriptor {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<PropertyDescriptorVtable>>()).delete)(self.p().raw()) }

    /// Defined below
    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(PROPERTY_DESCRIPTOR_VTABLE));
        self.m_symbol.destroy::<(), (), (), ()>();
        self.m_set.destroy::<(), (), (), ()>();
        self.m_get.destroy::<(), (), (), ()>();
        self.m_value.destroy::<(), (), (), ()>();
        self.m_name.destroy();
        ProtocolObject::<Self>::destroy(self);
    }

    /// Defined below
    #[inline]
    pub unsafe fn set_name(&self, value: Ptr<String16>) { self.m_name.assign(value); }

    /// Defined below
    #[inline]
    pub unsafe fn set_value(&self, mut value: unique_ptr<RemoteObject, default_delete<RemoteObject>>) {
        let _value = rt::guard(value.p());
        self.m_value.assign_move::<(), (), ()>(value.p());
    }

    /// Defined below
    #[inline]
    pub unsafe fn set_writable(&self, value: bool) { self.m().m_writable = optional_2::from_value_2(value); }

    /// Defined below
    #[inline]
    pub unsafe fn set_get(&self, mut value: unique_ptr<RemoteObject, default_delete<RemoteObject>>) {
        let _value = rt::guard(value.p());
        self.m_get.assign_move::<(), (), ()>(value.p());
    }

    /// Defined below
    #[inline]
    pub unsafe fn set_set(&self, mut value: unique_ptr<RemoteObject, default_delete<RemoteObject>>) {
        let _value = rt::guard(value.p());
        self.m_set.assign_move::<(), (), ()>(value.p());
    }

    /// Defined below
    #[inline]
    pub unsafe fn set_configurable(&self, value: bool) { self.m().m_configurable = value; }

    /// Defined below
    #[inline]
    pub unsafe fn set_enumerable(&self, value: bool) { self.m().m_enumerable = value; }

    /// Defined below
    #[inline]
    pub unsafe fn set_was_thrown(&self, value: bool) { self.m().m_was_thrown = optional_2::from_value_2(value); }

    /// Defined below
    #[inline]
    pub unsafe fn set_is_own(&self, value: bool) { self.m().m_is_own = optional_2::from_value_2(value); }

    /// Defined below
    #[inline]
    pub unsafe fn set_symbol(&self, mut value: unique_ptr<RemoteObject, default_delete<RemoteObject>>) {
        let _value = rt::guard(value.p());
        self.m_symbol.assign_move::<(), (), ()>(value.p());
    }
}

impl PropertyDescriptorBuilder<2> {
    /// Defined below
    #[inline]
    pub unsafe fn set_configurable(&self, value: bool) -> Ptr<PropertyDescriptorBuilder<6>> {
        self.m_result.set_configurable(value);
        self.cast_state::<6>()
    }
}

impl PropertyDescriptorBuilder<6> {
    /// Defined below
    #[inline]
    pub unsafe fn set_enumerable(&self, value: bool) -> Ptr<PropertyDescriptorBuilder<14>> {
        self.m_result.set_enumerable(value);
        self.cast_state::<14>()
    }
}

impl PropertyDescriptor {
    /// Defined below
    #[inline]
    pub unsafe fn construct(&self) {
        *self.p().cast::<ProtocolObject<Self>>().m() = ProtocolObject::<Self>::new();
        self.m().vptr = Ptr::new(rt::table!(PROPERTY_DESCRIPTOR_VTABLE));
        self.m().m_name = String16::new();
        self.m().m_value = unique_ptr::<RemoteObject, default_delete<RemoteObject>>::new();
        self.m().m_writable = optional_2::<bool>::new();
        self.m().m_get = unique_ptr::<RemoteObject, default_delete<RemoteObject>>::new();
        self.m().m_set = unique_ptr::<RemoteObject, default_delete<RemoteObject>>::new();
        self.m().m_was_thrown = optional_2::<bool>::new();
        self.m().m_is_own = optional_2::<bool>::new();
        self.m().m_symbol = unique_ptr::<RemoteObject, default_delete<RemoteObject>>::new();
        self.m().m_configurable = false;
        self.m().m_enumerable = false;
    }
}

impl InternalPropertyDescriptor {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<InternalPropertyDescriptorVtable>>()).delete)(self.p().raw()) }

    /// Defined below
    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(INTERNAL_PROPERTY_DESCRIPTOR_VTABLE));
        self.m_value.destroy::<(), (), (), ()>();
        self.m_name.destroy();
        ProtocolObject::<Self>::destroy(self);
    }

    /// Defined below
    #[inline]
    pub unsafe fn set_name(&self, value: Ptr<String16>) { self.m_name.assign(value); }

    /// Defined below
    #[inline]
    pub unsafe fn set_value(&self, mut value: unique_ptr<RemoteObject, default_delete<RemoteObject>>) {
        let _value = rt::guard(value.p());
        self.m_value.assign_move::<(), (), ()>(value.p());
    }

    /// Defined below
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this =
            Self { base: ProtocolObject::<Self>::new(), m_name: String16::new(), m_value: unique_ptr::new() };
        this.vptr = Ptr::new(rt::table!(INTERNAL_PROPERTY_DESCRIPTOR_VTABLE));
        this
    }
}

impl PrivatePropertyDescriptor {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<PrivatePropertyDescriptorVtable>>()).delete)(self.p().raw()) }

    /// Defined below
    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(PRIVATE_PROPERTY_DESCRIPTOR_VTABLE));
        self.m_set.destroy::<(), (), (), ()>();
        self.m_get.destroy::<(), (), (), ()>();
        self.m_value.destroy::<(), (), (), ()>();
        self.m_name.destroy();
        ProtocolObject::<Self>::destroy(self);
    }

    /// Defined below
    #[inline]
    pub unsafe fn set_name(&self, value: Ptr<String16>) { self.m_name.assign(value); }

    /// Defined below
    #[inline]
    pub unsafe fn set_value(&self, mut value: unique_ptr<RemoteObject, default_delete<RemoteObject>>) {
        let _value = rt::guard(value.p());
        self.m_value.assign_move::<(), (), ()>(value.p());
    }

    /// Defined below
    #[inline]
    pub unsafe fn set_get(&self, mut value: unique_ptr<RemoteObject, default_delete<RemoteObject>>) {
        let _value = rt::guard(value.p());
        self.m_get.assign_move::<(), (), ()>(value.p());
    }

    /// Defined below
    #[inline]
    pub unsafe fn set_set(&self, mut value: unique_ptr<RemoteObject, default_delete<RemoteObject>>) {
        let _value = rt::guard(value.p());
        self.m_set.assign_move::<(), (), ()>(value.p());
    }

    /// Defined below
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self {
            base: ProtocolObject::<Self>::new(),
            m_name: String16::new(),
            m_value: unique_ptr::new(),
            m_get: unique_ptr::new(),
            m_set: unique_ptr::new(),
        };
        this.vptr = Ptr::new(rt::table!(PRIVATE_PROPERTY_DESCRIPTOR_VTABLE));
        this
    }
}

impl CallArgument {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<CallArgumentVtable>>()).delete)(self.p().raw()) }

    /// Defined below
    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(CALL_ARGUMENT_VTABLE));
        self.m_object_id.destroy();
        self.m_unserializable_value.destroy();
        self.m_value.destroy::<(), (), (), ()>();
        ProtocolObject::<Self>::destroy(self);
    }

    /// Defined below
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self {
            base: ProtocolObject::<Self>::new(),
            m_value: unique_ptr::new(),
            m_unserializable_value: OptionalString16::new(),
            m_object_id: OptionalString16::new(),
        };
        this.vptr = Ptr::new(rt::table!(CALL_ARGUMENT_VTABLE));
        this
    }
}

rt::forward!(CallArgument as New: new() -> Self = Self::new);

impl ExecutionContextDescription {
    #[inline(always)]
    pub unsafe fn delete(&self) {
        ((*self.p().cast::<Ptr<ExecutionContextDescriptionVtable>>()).delete)(self.p().raw())
    }

    /// Defined below
    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(EXECUTION_CONTEXT_DESCRIPTION_VTABLE));
        self.m_aux_data.destroy::<(), (), (), ()>();
        self.m_unique_id.destroy();
        self.m_name.destroy();
        self.m_origin.destroy();
        ProtocolObject::<Self>::destroy(self);
    }

    /// Defined below
    #[inline]
    pub unsafe fn set_id(&self, value: i32) { self.m().m_id = value; }

    /// Defined below
    #[inline]
    pub unsafe fn set_origin(&self, value: Ptr<String16>) { self.m_origin.assign(value); }

    /// Defined below
    #[inline]
    pub unsafe fn set_name(&self, value: Ptr<String16>) { self.m_name.assign(value); }

    /// Defined below
    #[inline]
    pub unsafe fn set_unique_id(&self, value: Ptr<String16>) { self.m_unique_id.assign(value); }

    /// Defined below
    #[inline]
    pub unsafe fn set_aux_data(&self, mut value: unique_ptr<DictionaryValue, default_delete<DictionaryValue>>) {
        let _value = rt::guard(value.p());
        self.m_aux_data.assign_move::<(), (), ()>(value.p());
    }
}

impl ExecutionContextDescriptionBuilder<10> {
    /// Defined below
    #[inline]
    pub unsafe fn set_origin(&self, value: Ptr<String16>) -> Ptr<ExecutionContextDescriptionBuilder<14>> {
        self.m_result.set_origin(value);
        self.cast_state::<14>()
    }
}

impl ExecutionContextDescriptionBuilder<2> {
    /// Defined below
    #[inline]
    pub unsafe fn set_name(&self, value: Ptr<String16>) -> Ptr<ExecutionContextDescriptionBuilder<10>> {
        self.m_result.set_name(value);
        self.cast_state::<10>()
    }
}

impl ExecutionContextDescriptionBuilder<14> {
    /// Defined below
    #[inline]
    pub unsafe fn set_unique_id(&self, value: Ptr<String16>) -> Ptr<ExecutionContextDescriptionBuilder<30>> {
        self.m_result.set_unique_id(value);
        self.cast_state::<30>()
    }
}

impl ExecutionContextDescription {
    /// Defined below
    #[inline]
    pub unsafe fn construct(&self) {
        *self.p().cast::<ProtocolObject<Self>>().m() = ProtocolObject::<Self>::new();
        self.m().vptr = Ptr::new(rt::table!(EXECUTION_CONTEXT_DESCRIPTION_VTABLE));
        self.m().m_origin = String16::new();
        self.m().m_name = String16::new();
        self.m().m_unique_id = String16::new();
        self.m().m_aux_data = unique_ptr::<DictionaryValue, default_delete<DictionaryValue>>::new();
        self.m().m_id = 0;
    }
}

impl ExceptionDetails {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<ExceptionDetailsVtable>>()).delete)(self.p().raw()) }

    /// Defined below
    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(EXCEPTION_DETAILS_VTABLE));
        self.m_exception_meta_data.destroy::<(), (), (), ()>();
        self.m_exception.destroy::<(), (), (), ()>();
        self.m_stack_trace.destroy::<(), (), (), ()>();
        self.m_url.destroy();
        self.m_script_id.destroy();
        self.m_text.destroy();
        ProtocolObject::<Self>::destroy(self);
    }

    /// Defined below
    #[inline]
    pub unsafe fn set_exception_id(&self, value: i32) { self.m().m_exception_id = value; }

    /// Defined below
    #[inline]
    pub unsafe fn set_text(&self, value: Ptr<String16>) { self.m_text.assign(value); }

    /// Defined below
    #[inline]
    pub unsafe fn set_line_number(&self, value: i32) { self.m().m_line_number = value; }

    /// Defined below
    #[inline]
    pub unsafe fn set_column_number(&self, value: i32) { self.m().m_column_number = value; }

    /// Defined below
    #[inline]
    pub unsafe fn set_script_id(&self, value: Ptr<String16>) { self.m_script_id.assign_value(value); }

    /// Defined below
    #[inline]
    pub unsafe fn set_url(&self, value: Ptr<String16>) { self.m_url.assign_value(value); }

    /// Defined below
    #[inline]
    pub unsafe fn set_stack_trace(&self, mut value: unique_ptr<StackTrace, default_delete<StackTrace>>) {
        let _value = rt::guard(value.p());
        self.m_stack_trace.assign_move::<(), (), ()>(value.p());
    }

    /// Defined below
    #[inline]
    pub unsafe fn set_exception(&self, mut value: unique_ptr<RemoteObject, default_delete<RemoteObject>>) {
        let _value = rt::guard(value.p());
        self.m_exception.assign_move::<(), (), ()>(value.p());
    }

    /// Defined below
    #[inline]
    pub unsafe fn set_execution_context_id(&self, value: i32) {
        self.m().m_execution_context_id = optional_2::from_value_2(value);
    }

    /// Defined below
    #[inline]
    pub unsafe fn set_exception_meta_data(
        &self,
        mut value: unique_ptr<DictionaryValue, default_delete<DictionaryValue>>,
    ) {
        let _value = rt::guard(value.p());
        self.m_exception_meta_data.assign_move::<(), (), ()>(value.p());
    }
}

impl ExceptionDetailsBuilder<2> {
    /// Defined below
    #[inline]
    pub unsafe fn set_text(&self, value: Ptr<String16>) -> Ptr<ExceptionDetailsBuilder<6>> {
        self.m_result.set_text(value);
        self.cast_state::<6>()
    }
}

impl ExceptionDetailsBuilder<6> {
    /// Defined below
    #[inline]
    pub unsafe fn set_line_number(&self, value: i32) -> Ptr<ExceptionDetailsBuilder<14>> {
        self.m_result.set_line_number(value);
        self.cast_state::<14>()
    }
}

impl ExceptionDetailsBuilder<14> {
    /// Defined below
    #[inline]
    pub unsafe fn set_column_number(&self, value: i32) -> Ptr<ExceptionDetailsBuilder<30>> {
        self.m_result.set_column_number(value);
        self.cast_state::<30>()
    }
}

impl ExceptionDetails {
    /// Defined below
    #[inline]
    pub unsafe fn construct(&self) {
        *self.p().cast::<ProtocolObject<Self>>().m() = ProtocolObject::<Self>::new();
        self.m().vptr = Ptr::new(rt::table!(EXCEPTION_DETAILS_VTABLE));
        self.m().m_text = String16::new();
        self.m().m_script_id = OptionalString16::new();
        self.m().m_url = OptionalString16::new();
        self.m().m_stack_trace = unique_ptr::<StackTrace, default_delete<StackTrace>>::new();
        self.m().m_exception = unique_ptr::<RemoteObject, default_delete<RemoteObject>>::new();
        self.m().m_execution_context_id = optional_2::<i32>::new();
        self.m().m_exception_meta_data = unique_ptr::<DictionaryValue, default_delete<DictionaryValue>>::new();
        self.m().m_exception_id = 0;
        self.m().m_line_number = 0;
        self.m().m_column_number = 0;
    }
}

impl CallFrame {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<CallFrameVtable>>()).delete)(self.p().raw()) }

    /// Defined below
    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(CALL_FRAME_VTABLE));
        self.m_url.destroy();
        self.m_script_id.destroy();
        self.m_function_name.destroy();
        ProtocolObject::<Self>::destroy(self);
    }

    /// Defined below
    #[inline]
    pub unsafe fn set_function_name(&self, value: Ptr<String16>) { self.m_function_name.assign(value); }

    /// Defined below
    #[inline]
    pub unsafe fn set_script_id(&self, value: Ptr<String16>) { self.m_script_id.assign(value); }

    /// Defined below
    #[inline]
    pub unsafe fn set_url(&self, value: Ptr<String16>) { self.m_url.assign(value); }

    /// Defined below
    #[inline]
    pub unsafe fn set_line_number(&self, value: i32) { self.m().m_line_number = value; }

    /// Defined below
    #[inline]
    pub unsafe fn set_column_number(&self, value: i32) { self.m().m_column_number = value; }
}

impl CallFrameBuilder<2> {
    /// Defined below
    #[inline]
    pub unsafe fn set_script_id(&self, value: Ptr<String16>) -> Ptr<CallFrameBuilder<6>> {
        self.m_result.set_script_id(value);
        self.cast_state::<6>()
    }
}

impl CallFrameBuilder<6> {
    /// Defined below
    #[inline]
    pub unsafe fn set_url(&self, value: Ptr<String16>) -> Ptr<CallFrameBuilder<14>> {
        self.m_result.set_url(value);
        self.cast_state::<14>()
    }
}

impl CallFrameBuilder<14> {
    /// Defined below
    #[inline]
    pub unsafe fn set_line_number(&self, value: i32) -> Ptr<CallFrameBuilder<30>> {
        self.m_result.set_line_number(value);
        self.cast_state::<30>()
    }
}

impl CallFrameBuilder<30> {
    /// Defined below
    #[inline]
    pub unsafe fn set_column_number(&self, value: i32) -> Ptr<CallFrameBuilder<62>> {
        self.m_result.set_column_number(value);
        self.cast_state::<62>()
    }
}

impl CallFrame {
    /// Defined below
    #[inline]
    pub unsafe fn construct(&self) {
        *self.p().cast::<ProtocolObject<Self>>().m() = ProtocolObject::<Self>::new();
        self.m().vptr = Ptr::new(rt::table!(CALL_FRAME_VTABLE));
        self.m().m_function_name = String16::new();
        self.m().m_script_id = String16::new();
        self.m().m_url = String16::new();
        self.m().m_line_number = 0;
        self.m().m_column_number = 0;
    }
}

impl StackTrace {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<StackTraceVtable>>()).delete)(self.p().raw()) }

    /// Defined below
    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(STACK_TRACE_VTABLE));
        self.m().base_stack_trace.vptr = Ptr::new(rt::table!(STACK_TRACE_VTABLE, 1));
        self.m_parent_id.destroy::<(), (), (), ()>();
        self.m_parent.destroy::<(), (), (), ()>();
        self.m_call_frames.destroy::<(), (), (), ()>();
        self.m_description.destroy();
        rt::base_after!(self.p(), ProtocolObject<Self>, Runtime::StackTrace).destroy();
        ProtocolObject::<Self>::destroy(self);
    }

    /// Defined below
    #[inline]
    pub unsafe fn set_description(&self, value: Ptr<String16>) { self.m_description.assign_value(value); }

    /// Defined below
    #[inline]
    pub unsafe fn set_call_frames(&self, mut value: unique_ptr<VectorCallFrame_2, default_delete<VectorCallFrame_2>>) {
        let _value = rt::guard(value.p());
        self.m_call_frames.assign_move::<(), (), ()>(value.p());
    }

    /// Defined below
    #[inline]
    pub unsafe fn set_parent(&self, mut value: unique_ptr<Self, default_delete<Self>>) {
        let _value = rt::guard(value.p());
        self.m_parent.assign_move::<(), (), ()>(value.p());
    }

    /// Defined below
    #[inline]
    pub unsafe fn set_parent_id(&self, mut value: unique_ptr<StackTraceId, default_delete<StackTraceId>>) {
        let _value = rt::guard(value.p());
        self.m_parent_id.assign_move::<(), (), ()>(value.p());
    }

    /// Defined below
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self {
            base_protocol_object: ProtocolObject::<Self>::new(),
            base_stack_trace: Runtime::StackTrace::new(),
            m_description: OptionalString16::new(),
            m_call_frames: unique_ptr::new(),
            m_parent: unique_ptr::new(),
            m_parent_id: unique_ptr::new(),
        };
        this.vptr = Ptr::new(rt::table!(STACK_TRACE_VTABLE));
        this.base_stack_trace.vptr = Ptr::new(rt::table!(STACK_TRACE_VTABLE, 1));
        this
    }
}

rt::forward!(StackTrace as New: new() -> Self = Self::new);

impl StackTraceId {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<StackTraceIdVtable>>()).delete)(self.p().raw()) }

    /// Defined below
    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(STACK_TRACE_ID_VTABLE));
        self.m().base_stack_trace_id.vptr = Ptr::new(rt::table!(STACK_TRACE_ID_VTABLE, 1));
        self.m_debugger_id.destroy();
        self.m_id.destroy();
        rt::base_after!(self.p(), ProtocolObject<Self>, Runtime::StackTraceId).destroy();
        ProtocolObject::<Self>::destroy(self);
    }

    /// Defined below
    #[inline]
    pub unsafe fn set_id(&self, value: Ptr<String16>) { self.m_id.assign(value); }

    /// Defined below
    #[inline]
    pub unsafe fn set_debugger_id(&self, value: Ptr<String16>) { self.m_debugger_id.assign_value(value); }

    /// Defined below
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self {
            base_protocol_object: ProtocolObject::<Self>::new(),
            base_stack_trace_id: Runtime::StackTraceId::new(),
            m_id: String16::new(),
            m_debugger_id: OptionalString16::new(),
        };
        this.vptr = Ptr::new(rt::table!(STACK_TRACE_ID_VTABLE));
        this.base_stack_trace_id.vptr = Ptr::new(rt::table!(STACK_TRACE_ID_VTABLE, 1));
        this
    }
}

rt::forward!(StackTraceId as New: new() -> Self = Self::new);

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
pub struct AwaitPromiseCallback {
    pub vptr: Ptr<rt::Table>,
}

impl AwaitPromiseCallback {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<AwaitPromiseCallbackVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) {}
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
    pub vptr: Ptr<rt::Table>,
}

impl CallFunctionOnCallback {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<CallFunctionOnCallbackVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) {}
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
    pub vptr: Ptr<rt::Table>,
}

impl BackendEvaluateCallback {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<BackendEvaluateCallbackVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) {}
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
    pub vptr: Ptr<rt::Table>,
}

impl RunScriptCallback {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<RunScriptCallbackVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) {}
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
    pub vptr: Ptr<rt::Table>,
}

impl TerminateExecutionCallback {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<TerminateExecutionCallbackVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) {}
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
    pub unsafe fn destroy(&self) {}
}

impl AwaitPromiseCallback {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: Ptr::new(rt::table!(AWAIT_PROMISE_CALLBACK_VTABLE)) } }
}

pub static AWAIT_PROMISE_CALLBACK_VTABLE: rt::Const<(rt::VTable<AwaitPromiseCallbackVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: AwaitPromiseCallbackVtable {
            send_success: |p0, p1, p2| rt::pure_virtual(),
            send_failure: |p0, p1| rt::pure_virtual(),
            fall_through: |p0| rt::pure_virtual(),
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
        },
    },));

impl CallFunctionOnCallback {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: Ptr::new(rt::table!(CALL_FUNCTION_ON_CALLBACK_VTABLE)) } }
}

pub static CALL_FUNCTION_ON_CALLBACK_VTABLE: rt::Const<(rt::VTable<CallFunctionOnCallbackVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: CallFunctionOnCallbackVtable {
            send_success: |p0, p1, p2| rt::pure_virtual(),
            send_failure: |p0, p1| rt::pure_virtual(),
            fall_through: |p0| rt::pure_virtual(),
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
        },
    },));

impl BackendEvaluateCallback {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: Ptr::new(rt::table!(BACKEND_EVALUATE_CALLBACK_VTABLE)) } }
}

pub static BACKEND_EVALUATE_CALLBACK_VTABLE: rt::Const<(rt::VTable<BackendEvaluateCallbackVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: BackendEvaluateCallbackVtable {
            send_success: |p0, p1, p2| rt::pure_virtual(),
            send_failure: |p0, p1| rt::pure_virtual(),
            fall_through: |p0| rt::pure_virtual(),
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
        },
    },));

impl RunScriptCallback {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: Ptr::new(rt::table!(RUN_SCRIPT_CALLBACK_VTABLE)) } }
}

pub static RUN_SCRIPT_CALLBACK_VTABLE: rt::Const<(rt::VTable<RunScriptCallbackVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: RunScriptCallbackVtable {
            send_success: |p0, p1, p2| rt::pure_virtual(),
            send_failure: |p0, p1| rt::pure_virtual(),
            fall_through: |p0| rt::pure_virtual(),
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
        },
    },));

impl TerminateExecutionCallback {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: Ptr::new(rt::table!(TERMINATE_EXECUTION_CALLBACK_VTABLE)) } }
}

pub static TERMINATE_EXECUTION_CALLBACK_VTABLE: rt::Const<(rt::VTable<TerminateExecutionCallbackVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: TerminateExecutionCallbackVtable {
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
        optional_2<f64>,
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
    type_info: ptr::null(),
    slots: BackendVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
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

pub static DOMAIN_NAME: rt::Const<[i8; 8]> = rt::Const::new(rt::chars(b"Runtime"));

pub static COMMAND_PREFIX: rt::Const<[i8; 9]> = rt::Const::new(rt::chars(b"Runtime."));

pub static METAINFO_VERSION: rt::Const<[i8; 4]> = rt::Const::new(rt::chars(b"1.3"));

pub static SERIALIZATION_ENUM_DEEP: rt::Global<Ptr<i8>> = rt::Global::new(Ptr::new(c"deep".as_ptr()));

pub static SERIALIZATION_ENUM_JSON: rt::Global<Ptr<i8>> = rt::Global::new(Ptr::new(c"json".as_ptr()));

pub static ID_ONLY: rt::Global<Ptr<i8>> = rt::Global::new(Ptr::new(c"idOnly".as_ptr()));

impl SerializationOptions {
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

rt::forward!(SerializationOptions as DeserializerDescriptor_2: deserializer_descriptor() -> Ptr<DeserializerDescriptor> = Self::deserializer_descriptor);

pub static DESERIALIZER_DESCRIPTOR_FIELDS: rt::Const<[DeserializerDescriptorField; 3]> = rt::Const::new([
    DeserializerDescriptorField {
        name: span::<i8> { __data: Ptr::new(c"additionalParameters".as_ptr()), __size: 20 },
        is_optional: true,
        deserializer: Some(SerializationOptionsDeserializerDescriptorClosure::__invoke_plain),
    },
    DeserializerDescriptorField {
        name: span::<i8> { __data: Ptr::new(c"maxDepth".as_ptr()), __size: 8 },
        is_optional: true,
        deserializer: Some(SerializationOptionsDeserializerDescriptorClosure_2::__invoke_plain),
    },
    DeserializerDescriptorField {
        name: span::<i8> { __data: Ptr::new(c"serialization".as_ptr()), __size: 13 },
        is_optional: false,
        deserializer: Some(SerializationOptionsDeserializerDescriptorClosure_3::__invoke_plain),
    },
]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SerializationOptionsDeserializerDescriptorClosure {
    pub _empty: u8,
}

impl SerializationOptionsDeserializerDescriptorClosure {
    #[inline]
    pub unsafe fn __invoke(__state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        rt::zeroed!(Self).call(__state, __obj)
    }

    pub unsafe fn __invoke_plain(p0: *mut DeserializerState, p1: *mut rt::c_void) -> bool {
        Self::__invoke(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn call(&self, __state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        ProtocolTypeTraitsDictionaryValue::deserialize(
            __state,
            __obj.cast::<SerializationOptions>().m_additional_parameters.p(),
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
    pub unsafe fn __invoke(__state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        rt::zeroed!(Self).call(__state, __obj)
    }

    pub unsafe fn __invoke_plain(p0: *mut DeserializerState, p1: *mut rt::c_void) -> bool {
        Self::__invoke(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn call(&self, __state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        ProtocolTypeTraitsOptional::<optional_2<i32>>::deserialize(
            __state,
            __obj.cast::<SerializationOptions>().m_max_depth.p(),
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
    pub unsafe fn __invoke(__state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        rt::zeroed!(Self).call(__state, __obj)
    }

    pub unsafe fn __invoke_plain(p0: *mut DeserializerState, p1: *mut rt::c_void) -> bool {
        Self::__invoke(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn call(&self, __state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        ProtocolTypeTraitsString16::deserialize(__state, __obj.cast::<SerializationOptions>().m_serialization.p())
    }
}

pub static S_DESC: rt::Late<DeserializerDescriptor> = rt::Late::zeroed();

pub static S_DESC_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl SerializationOptions {
    pub unsafe fn append_serialized(&self, bytes: Ptr<vector<u8, allocator<u8>>>) {
        rt::local!(serializer = ContainerSerializer::construct(bytes, encode_indefinite_length_map_start()));
        serializer.add_field::<_, ProtocolTypeTraitsString16>(
            make_span::<14>(Ptr::new(rt::literal(b"serialization\0"))),
            self.m_serialization.p(),
        );
        serializer.add_field_optional_2::<_, ProtocolTypeTraitsI32>(
            make_span::<9>(Ptr::new(rt::literal(b"maxDepth\0"))),
            self.m_max_depth.p(),
        );
        serializer.add_field_unique_ptr_dictionary_value(
            make_span::<21>(Ptr::new(rt::literal(b"additionalParameters\0"))),
            self.m_additional_parameters,
        );
        serializer.encode_stop();
    }
}

pub static TYPE_ENUM_UNDEFINED: rt::Global<Ptr<i8>> = rt::Global::new(Ptr::new(c"undefined".as_ptr()));

pub static TYPE_ENUM_NULL: rt::Global<Ptr<i8>> = rt::Global::new(Ptr::new(c"null".as_ptr()));

pub static TYPE_ENUM_STRING: rt::Global<Ptr<i8>> = rt::Global::new(Ptr::new(c"string".as_ptr()));

pub static TYPE_ENUM_NUMBER: rt::Global<Ptr<i8>> = rt::Global::new(Ptr::new(c"number".as_ptr()));

pub static TYPE_ENUM_BOOLEAN: rt::Global<Ptr<i8>> = rt::Global::new(Ptr::new(c"boolean".as_ptr()));

pub static TYPE_ENUM_BIGINT: rt::Global<Ptr<i8>> = rt::Global::new(Ptr::new(c"bigint".as_ptr()));

pub static TYPE_ENUM_REGEXP: rt::Global<Ptr<i8>> = rt::Global::new(Ptr::new(c"regexp".as_ptr()));

pub static TYPE_ENUM_DATE: rt::Global<Ptr<i8>> = rt::Global::new(Ptr::new(c"date".as_ptr()));

pub static TYPE_ENUM_SYMBOL: rt::Global<Ptr<i8>> = rt::Global::new(Ptr::new(c"symbol".as_ptr()));

pub static TYPE_ENUM_ARRAY: rt::Global<Ptr<i8>> = rt::Global::new(Ptr::new(c"array".as_ptr()));

pub static TYPE_ENUM_OBJECT: rt::Global<Ptr<i8>> = rt::Global::new(Ptr::new(c"object".as_ptr()));

pub static TYPE_ENUM_FUNCTION: rt::Global<Ptr<i8>> = rt::Global::new(Ptr::new(c"function".as_ptr()));

pub static TYPE_ENUM_MAP: rt::Global<Ptr<i8>> = rt::Global::new(Ptr::new(c"map".as_ptr()));

pub static TYPE_ENUM_SET: rt::Global<Ptr<i8>> = rt::Global::new(Ptr::new(c"set".as_ptr()));

pub static TYPE_ENUM_WEAKMAP: rt::Global<Ptr<i8>> = rt::Global::new(Ptr::new(c"weakmap".as_ptr()));

pub static TYPE_ENUM_WEAKSET: rt::Global<Ptr<i8>> = rt::Global::new(Ptr::new(c"weakset".as_ptr()));

pub static TYPE_ENUM_ERROR: rt::Global<Ptr<i8>> = rt::Global::new(Ptr::new(c"error".as_ptr()));

pub static TYPE_ENUM_PROXY: rt::Global<Ptr<i8>> = rt::Global::new(Ptr::new(c"proxy".as_ptr()));

pub static TYPE_ENUM_PROMISE: rt::Global<Ptr<i8>> = rt::Global::new(Ptr::new(c"promise".as_ptr()));

pub static TYPE_ENUM_TYPEDARRAY: rt::Global<Ptr<i8>> = rt::Global::new(Ptr::new(c"typedarray".as_ptr()));

pub static TYPE_ENUM_ARRAYBUFFER: rt::Global<Ptr<i8>> = rt::Global::new(Ptr::new(c"arraybuffer".as_ptr()));

pub static TYPE_ENUM_NODE: rt::Global<Ptr<i8>> = rt::Global::new(Ptr::new(c"node".as_ptr()));

pub static TYPE_ENUM_WINDOW: rt::Global<Ptr<i8>> = rt::Global::new(Ptr::new(c"window".as_ptr()));

pub static TYPE_ENUM_GENERATOR: rt::Global<Ptr<i8>> = rt::Global::new(Ptr::new(c"generator".as_ptr()));

impl DeepSerializedValue {
    pub unsafe fn deserializer_descriptor() -> Ptr<DeserializerDescriptor> {
        if DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.begin() {
            DESERIALIZER_DESCRIPTOR_S_DESC.start().construct(
                DEEP_SERIALIZED_VALUE_DESERIALIZER_DESCRIPTOR_FIELDS.p().cast(),
                rt::len(DEEP_SERIALIZED_VALUE_DESERIALIZER_DESCRIPTOR_FIELDS.p()),
            );
            DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.end();
        }
        DESERIALIZER_DESCRIPTOR_S_DESC.p()
    }
}

rt::forward!(DeepSerializedValue as DeserializerDescriptor_2: deserializer_descriptor() -> Ptr<DeserializerDescriptor> = Self::deserializer_descriptor);

pub static DEEP_SERIALIZED_VALUE_DESERIALIZER_DESCRIPTOR_FIELDS: rt::Const<[DeserializerDescriptorField; 4]> =
    rt::Const::new([
        DeserializerDescriptorField {
            name: span::<i8> { __data: Ptr::new(c"objectId".as_ptr()), __size: 8 },
            is_optional: true,
            deserializer: Some(DeepSerializedValueDeserializerDescriptorClosure::__invoke_plain),
        },
        DeserializerDescriptorField {
            name: span::<i8> { __data: Ptr::new(c"type".as_ptr()), __size: 4 },
            is_optional: false,
            deserializer: Some(DeepSerializedValueDeserializerDescriptorClosure_2::__invoke_plain),
        },
        DeserializerDescriptorField {
            name: span::<i8> { __data: Ptr::new(c"value".as_ptr()), __size: 5 },
            is_optional: true,
            deserializer: Some(DeepSerializedValueDeserializerDescriptorClosure_3::__invoke_plain),
        },
        DeserializerDescriptorField {
            name: span::<i8> { __data: Ptr::new(c"weakLocalObjectReference".as_ptr()), __size: 24 },
            is_optional: true,
            deserializer: Some(DeepSerializedValueDeserializerDescriptorClosure_4::__invoke_plain),
        },
    ]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeepSerializedValueDeserializerDescriptorClosure {
    pub _empty: u8,
}

impl DeepSerializedValueDeserializerDescriptorClosure {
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
            __obj.cast::<DeepSerializedValue>().m_object_id.p(),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeepSerializedValueDeserializerDescriptorClosure_2 {
    pub _empty: u8,
}

impl DeepSerializedValueDeserializerDescriptorClosure_2 {
    #[inline]
    pub unsafe fn __invoke(__state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        rt::zeroed!(Self).call(__state, __obj)
    }

    pub unsafe fn __invoke_plain(p0: *mut DeserializerState, p1: *mut rt::c_void) -> bool {
        Self::__invoke(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn call(&self, __state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        ProtocolTypeTraitsString16::deserialize(__state, __obj.cast::<DeepSerializedValue>().m_type.p())
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeepSerializedValueDeserializerDescriptorClosure_3 {
    pub _empty: u8,
}

impl DeepSerializedValueDeserializerDescriptorClosure_3 {
    #[inline]
    pub unsafe fn __invoke(__state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        rt::zeroed!(Self).call(__state, __obj)
    }

    pub unsafe fn __invoke_plain(p0: *mut DeserializerState, p1: *mut rt::c_void) -> bool {
        Self::__invoke(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn call(&self, __state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        ProtocolTypeTraitsValue::deserialize(__state, __obj.cast::<DeepSerializedValue>().m_value.p())
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeepSerializedValueDeserializerDescriptorClosure_4 {
    pub _empty: u8,
}

impl DeepSerializedValueDeserializerDescriptorClosure_4 {
    #[inline]
    pub unsafe fn __invoke(__state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        rt::zeroed!(Self).call(__state, __obj)
    }

    pub unsafe fn __invoke_plain(p0: *mut DeserializerState, p1: *mut rt::c_void) -> bool {
        Self::__invoke(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn call(&self, __state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        ProtocolTypeTraitsOptional::<optional_2<i32>>::deserialize(
            __state,
            __obj.cast::<DeepSerializedValue>().m_weak_local_object_reference.p(),
        )
    }
}

pub static DESERIALIZER_DESCRIPTOR_S_DESC: rt::Late<DeserializerDescriptor> = rt::Late::zeroed();

pub static DESERIALIZER_DESCRIPTOR_S_DESC_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl DeepSerializedValue {
    pub unsafe fn append_serialized(&self, bytes: Ptr<vector<u8, allocator<u8>>>) {
        rt::local!(serializer = ContainerSerializer::construct(bytes, encode_indefinite_length_map_start()));
        v8_crdtp_serialize_field!(Ptr::new(rt::literal(b"type\0")), self.m_type.p(), serializer);
        v8_crdtp_serialize_field!(
            Ptr::new(rt::literal(b"value\0")),
            self.m_value,
            serializer,
            ProtocolTypeTraits<Value>
        );
        serializer.add_field_optional::<_, ProtocolTypeTraitsString16>(
            make_span::<9>(Ptr::new(rt::literal(b"objectId\0"))),
            self.m_object_id.p(),
        );
        serializer.add_field_optional_2::<_, ProtocolTypeTraitsI32>(
            make_span::<25>(Ptr::new(rt::literal(b"weakLocalObjectReference\0"))),
            self.m_weak_local_object_reference.p(),
        );
        serializer.encode_stop();
    }
}

rt::forward!(DeepSerializedValue as AppendSerialized: append_serialized(&self, bytes: Ptr<vector<u8, allocator<u8>>>) = Self::append_serialized);

pub static REMOTE_OBJECT_TYPE_ENUM_OBJECT: rt::Global<Ptr<i8>> = rt::Global::new(Ptr::new(c"object".as_ptr()));

pub static REMOTE_OBJECT_TYPE_ENUM_FUNCTION: rt::Global<Ptr<i8>> = rt::Global::new(Ptr::new(c"function".as_ptr()));

pub static REMOTE_OBJECT_TYPE_ENUM_UNDEFINED: rt::Global<Ptr<i8>> = rt::Global::new(Ptr::new(c"undefined".as_ptr()));

pub static REMOTE_OBJECT_TYPE_ENUM_STRING: rt::Global<Ptr<i8>> = rt::Global::new(Ptr::new(c"string".as_ptr()));

pub static REMOTE_OBJECT_TYPE_ENUM_NUMBER: rt::Global<Ptr<i8>> = rt::Global::new(Ptr::new(c"number".as_ptr()));

pub static REMOTE_OBJECT_TYPE_ENUM_BOOLEAN: rt::Global<Ptr<i8>> = rt::Global::new(Ptr::new(c"boolean".as_ptr()));

pub static REMOTE_OBJECT_TYPE_ENUM_SYMBOL: rt::Global<Ptr<i8>> = rt::Global::new(Ptr::new(c"symbol".as_ptr()));

pub static REMOTE_OBJECT_TYPE_ENUM_BIGINT: rt::Global<Ptr<i8>> = rt::Global::new(Ptr::new(c"bigint".as_ptr()));

pub static SUBTYPE_ENUM_ARRAY: rt::Global<Ptr<i8>> = rt::Global::new(Ptr::new(c"array".as_ptr()));

pub static SUBTYPE_ENUM_NULL: rt::Global<Ptr<i8>> = rt::Global::new(Ptr::new(c"null".as_ptr()));

pub static SUBTYPE_ENUM_NODE: rt::Global<Ptr<i8>> = rt::Global::new(Ptr::new(c"node".as_ptr()));

pub static SUBTYPE_ENUM_REGEXP: rt::Global<Ptr<i8>> = rt::Global::new(Ptr::new(c"regexp".as_ptr()));

pub static SUBTYPE_ENUM_DATE: rt::Global<Ptr<i8>> = rt::Global::new(Ptr::new(c"date".as_ptr()));

pub static SUBTYPE_ENUM_MAP: rt::Global<Ptr<i8>> = rt::Global::new(Ptr::new(c"map".as_ptr()));

pub static SUBTYPE_ENUM_SET: rt::Global<Ptr<i8>> = rt::Global::new(Ptr::new(c"set".as_ptr()));

pub static SUBTYPE_ENUM_WEAKMAP: rt::Global<Ptr<i8>> = rt::Global::new(Ptr::new(c"weakmap".as_ptr()));

pub static SUBTYPE_ENUM_WEAKSET: rt::Global<Ptr<i8>> = rt::Global::new(Ptr::new(c"weakset".as_ptr()));

pub static SUBTYPE_ENUM_ITERATOR: rt::Global<Ptr<i8>> = rt::Global::new(Ptr::new(c"iterator".as_ptr()));

pub static SUBTYPE_ENUM_GENERATOR: rt::Global<Ptr<i8>> = rt::Global::new(Ptr::new(c"generator".as_ptr()));

pub static SUBTYPE_ENUM_ERROR: rt::Global<Ptr<i8>> = rt::Global::new(Ptr::new(c"error".as_ptr()));

pub static SUBTYPE_ENUM_PROXY: rt::Global<Ptr<i8>> = rt::Global::new(Ptr::new(c"proxy".as_ptr()));

pub static SUBTYPE_ENUM_PROMISE: rt::Global<Ptr<i8>> = rt::Global::new(Ptr::new(c"promise".as_ptr()));

pub static SUBTYPE_ENUM_TYPEDARRAY: rt::Global<Ptr<i8>> = rt::Global::new(Ptr::new(c"typedarray".as_ptr()));

pub static SUBTYPE_ENUM_ARRAYBUFFER: rt::Global<Ptr<i8>> = rt::Global::new(Ptr::new(c"arraybuffer".as_ptr()));

pub static SUBTYPE_ENUM_DATAVIEW: rt::Global<Ptr<i8>> = rt::Global::new(Ptr::new(c"dataview".as_ptr()));

pub static SUBTYPE_ENUM_WEBASSEMBLYMEMORY: rt::Global<Ptr<i8>> =
    rt::Global::new(Ptr::new(c"webassemblymemory".as_ptr()));

pub static SUBTYPE_ENUM_WASMVALUE: rt::Global<Ptr<i8>> = rt::Global::new(Ptr::new(c"wasmvalue".as_ptr()));

pub static SUBTYPE_ENUM_DEFERREDMODULE: rt::Global<Ptr<i8>> = rt::Global::new(Ptr::new(c"deferredmodule".as_ptr()));

pub static SUBTYPE_ENUM_TRUSTEDTYPE: rt::Global<Ptr<i8>> = rt::Global::new(Ptr::new(c"trustedtype".as_ptr()));

impl RemoteObject {
    pub unsafe fn deserializer_descriptor() -> Ptr<DeserializerDescriptor> {
        if REMOTE_OBJECT_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.begin() {
            REMOTE_OBJECT_DESERIALIZER_DESCRIPTOR_S_DESC.start().construct(
                REMOTE_OBJECT_DESERIALIZER_DESCRIPTOR_FIELDS.p().cast(),
                rt::len(REMOTE_OBJECT_DESERIALIZER_DESCRIPTOR_FIELDS.p()),
            );
            REMOTE_OBJECT_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.end();
        }
        REMOTE_OBJECT_DESERIALIZER_DESCRIPTOR_S_DESC.p()
    }
}

rt::forward!(RemoteObject as DeserializerDescriptor_2: deserializer_descriptor() -> Ptr<DeserializerDescriptor> = Self::deserializer_descriptor);

pub static REMOTE_OBJECT_DESERIALIZER_DESCRIPTOR_FIELDS: rt::Const<[DeserializerDescriptorField; 10]> =
    rt::Const::new([
        DeserializerDescriptorField {
            name: span::<i8> { __data: Ptr::new(c"className".as_ptr()), __size: 9 },
            is_optional: true,
            deserializer: Some(RemoteObjectDeserializerDescriptorClosure::__invoke_plain),
        },
        DeserializerDescriptorField {
            name: span::<i8> { __data: Ptr::new(c"customPreview".as_ptr()), __size: 13 },
            is_optional: true,
            deserializer: Some(RemoteObjectDeserializerDescriptorClosure_2::__invoke_plain),
        },
        DeserializerDescriptorField {
            name: span::<i8> { __data: Ptr::new(c"deepSerializedValue".as_ptr()), __size: 19 },
            is_optional: true,
            deserializer: Some(RemoteObjectDeserializerDescriptorClosure_3::__invoke_plain),
        },
        DeserializerDescriptorField {
            name: span::<i8> { __data: Ptr::new(c"description".as_ptr()), __size: 11 },
            is_optional: true,
            deserializer: Some(RemoteObjectDeserializerDescriptorClosure_4::__invoke_plain),
        },
        DeserializerDescriptorField {
            name: span::<i8> { __data: Ptr::new(c"objectId".as_ptr()), __size: 8 },
            is_optional: true,
            deserializer: Some(RemoteObjectDeserializerDescriptorClosure_5::__invoke_plain),
        },
        DeserializerDescriptorField {
            name: span::<i8> { __data: Ptr::new(c"preview".as_ptr()), __size: 7 },
            is_optional: true,
            deserializer: Some(RemoteObjectDeserializerDescriptorClosure_6::__invoke_plain),
        },
        DeserializerDescriptorField {
            name: span::<i8> { __data: Ptr::new(c"subtype".as_ptr()), __size: 7 },
            is_optional: true,
            deserializer: Some(RemoteObjectDeserializerDescriptorClosure_7::__invoke_plain),
        },
        DeserializerDescriptorField {
            name: span::<i8> { __data: Ptr::new(c"type".as_ptr()), __size: 4 },
            is_optional: false,
            deserializer: Some(RemoteObjectDeserializerDescriptorClosure_8::__invoke_plain),
        },
        DeserializerDescriptorField {
            name: span::<i8> { __data: Ptr::new(c"unserializableValue".as_ptr()), __size: 19 },
            is_optional: true,
            deserializer: Some(RemoteObjectDeserializerDescriptorClosure_9::__invoke_plain),
        },
        DeserializerDescriptorField {
            name: span::<i8> { __data: Ptr::new(c"value".as_ptr()), __size: 5 },
            is_optional: true,
            deserializer: Some(RemoteObjectDeserializerDescriptorClosure_10::__invoke_plain),
        },
    ]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RemoteObjectDeserializerDescriptorClosure {
    pub _empty: u8,
}

impl RemoteObjectDeserializerDescriptorClosure {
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
            __obj.cast::<RemoteObject>().m_class_name.p(),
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
    pub unsafe fn __invoke(__state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        rt::zeroed!(Self).call(__state, __obj)
    }

    pub unsafe fn __invoke_plain(p0: *mut DeserializerState, p1: *mut rt::c_void) -> bool {
        Self::__invoke(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn call(&self, __state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        ProtocolTypeTraitsUniquePtr::<unique_ptr<CustomPreview, default_delete<CustomPreview>>>::deserialize(
            __state,
            __obj.cast::<RemoteObject>().m_custom_preview.p(),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RemoteObjectDeserializerDescriptorClosure_3 {
    pub _empty: u8,
}

impl RemoteObjectDeserializerDescriptorClosure_3 {
    #[inline]
    pub unsafe fn __invoke(__state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        rt::zeroed!(Self).call(__state, __obj)
    }

    pub unsafe fn __invoke_plain(p0: *mut DeserializerState, p1: *mut rt::c_void) -> bool {
        Self::__invoke(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn call(&self, __state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        ProtocolTypeTraitsUniquePtr::<unique_ptr<DeepSerializedValue, default_delete<DeepSerializedValue>>>::deserialize(
            __state,
            __obj.cast::<RemoteObject>().m_deep_serialized_value.p(),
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
            __obj.cast::<RemoteObject>().m_description.p(),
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
            __obj.cast::<RemoteObject>().m_object_id.p(),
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
    pub unsafe fn __invoke(__state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        rt::zeroed!(Self).call(__state, __obj)
    }

    pub unsafe fn __invoke_plain(p0: *mut DeserializerState, p1: *mut rt::c_void) -> bool {
        Self::__invoke(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn call(&self, __state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        ProtocolTypeTraitsUniquePtr::<unique_ptr<ObjectPreview, default_delete<ObjectPreview>>>::deserialize(
            __state,
            __obj.cast::<RemoteObject>().m_preview.p(),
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
    pub unsafe fn __invoke(__state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        rt::zeroed!(Self).call(__state, __obj)
    }

    pub unsafe fn __invoke_plain(p0: *mut DeserializerState, p1: *mut rt::c_void) -> bool {
        Self::__invoke(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn call(&self, __state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        ProtocolTypeTraitsOptional::<OptionalString16>::deserialize(__state, __obj.cast::<RemoteObject>().m_subtype.p())
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RemoteObjectDeserializerDescriptorClosure_8 {
    pub _empty: u8,
}

impl RemoteObjectDeserializerDescriptorClosure_8 {
    #[inline]
    pub unsafe fn __invoke(__state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        rt::zeroed!(Self).call(__state, __obj)
    }

    pub unsafe fn __invoke_plain(p0: *mut DeserializerState, p1: *mut rt::c_void) -> bool {
        Self::__invoke(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn call(&self, __state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        ProtocolTypeTraitsString16::deserialize(__state, __obj.cast::<RemoteObject>().m_type.p())
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RemoteObjectDeserializerDescriptorClosure_9 {
    pub _empty: u8,
}

impl RemoteObjectDeserializerDescriptorClosure_9 {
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
            __obj.cast::<RemoteObject>().m_unserializable_value.p(),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RemoteObjectDeserializerDescriptorClosure_10 {
    pub _empty: u8,
}

impl RemoteObjectDeserializerDescriptorClosure_10 {
    #[inline]
    pub unsafe fn __invoke(__state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        rt::zeroed!(Self).call(__state, __obj)
    }

    pub unsafe fn __invoke_plain(p0: *mut DeserializerState, p1: *mut rt::c_void) -> bool {
        Self::__invoke(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn call(&self, __state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        ProtocolTypeTraitsValue::deserialize(__state, __obj.cast::<RemoteObject>().m_value.p())
    }
}

pub static REMOTE_OBJECT_DESERIALIZER_DESCRIPTOR_S_DESC: rt::Late<DeserializerDescriptor> = rt::Late::zeroed();

pub static REMOTE_OBJECT_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl RemoteObject {
    pub unsafe fn append_serialized(&self, bytes: Ptr<vector<u8, allocator<u8>>>) {
        rt::local!(serializer = ContainerSerializer::construct(bytes, encode_indefinite_length_map_start()));
        v8_crdtp_serialize_field!(Ptr::new(rt::literal(b"type\0")), self.m_type.p(), serializer);
        serializer.add_field_optional::<_, ProtocolTypeTraitsString16>(
            make_span::<8>(Ptr::new(rt::literal(b"subtype\0"))),
            self.m_subtype.p(),
        );
        serializer.add_field_optional::<_, ProtocolTypeTraitsString16>(
            make_span::<10>(Ptr::new(rt::literal(b"className\0"))),
            self.m_class_name.p(),
        );
        v8_crdtp_serialize_field!(
            Ptr::new(rt::literal(b"value\0")),
            self.m_value,
            serializer,
            ProtocolTypeTraits<Value>
        );
        serializer.add_field_optional::<_, ProtocolTypeTraitsString16>(
            make_span::<20>(Ptr::new(rt::literal(b"unserializableValue\0"))),
            self.m_unserializable_value.p(),
        );
        serializer.add_field_optional::<_, ProtocolTypeTraitsString16>(
            make_span::<12>(Ptr::new(rt::literal(b"description\0"))),
            self.m_description.p(),
        );
        serializer.add_field_unique_ptr::<_, protocol_core::ProtocolTypeTraits<DeepSerializedValue>>(
            make_span::<20>(Ptr::new(rt::literal(b"deepSerializedValue\0"))),
            self.m_deep_serialized_value,
        );
        serializer.add_field_optional::<_, ProtocolTypeTraitsString16>(
            make_span::<9>(Ptr::new(rt::literal(b"objectId\0"))),
            self.m_object_id.p(),
        );
        serializer.add_field_unique_ptr::<_, protocol_core::ProtocolTypeTraits<ObjectPreview>>(
            make_span::<8>(Ptr::new(rt::literal(b"preview\0"))),
            self.m_preview,
        );
        serializer.add_field_unique_ptr::<_, protocol_core::ProtocolTypeTraits<CustomPreview>>(
            make_span::<14>(Ptr::new(rt::literal(b"customPreview\0"))),
            self.m_custom_preview,
        );
        serializer.encode_stop();
    }
}

rt::forward!(RemoteObject as AppendSerialized: append_serialized(&self, bytes: Ptr<vector<u8, allocator<u8>>>) = Self::append_serialized);

impl Runtime::RemoteObject {
    pub unsafe fn from_binary(data: Ptr<u8>, length: usize) -> unique_ptr<Self, default_delete<Self>> {
        unique_ptr::from_unique_ptr_2::<_, ProtocolObject<RemoteObject>>(Ptr::to(
            &mut rt::scoped(DeserializableProtocolObject::<RemoteObject>::from_binary_remote_object(data, length)).0,
        ))
    }
}

impl CustomPreview {
    pub unsafe fn deserializer_descriptor() -> Ptr<DeserializerDescriptor> {
        if CUSTOM_PREVIEW_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.begin() {
            CUSTOM_PREVIEW_DESERIALIZER_DESCRIPTOR_S_DESC.start().construct(
                CUSTOM_PREVIEW_DESERIALIZER_DESCRIPTOR_FIELDS.p().cast(),
                rt::len(CUSTOM_PREVIEW_DESERIALIZER_DESCRIPTOR_FIELDS.p()),
            );
            CUSTOM_PREVIEW_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.end();
        }
        CUSTOM_PREVIEW_DESERIALIZER_DESCRIPTOR_S_DESC.p()
    }
}

rt::forward!(CustomPreview as DeserializerDescriptor_2: deserializer_descriptor() -> Ptr<DeserializerDescriptor> = Self::deserializer_descriptor);

pub static CUSTOM_PREVIEW_DESERIALIZER_DESCRIPTOR_FIELDS: rt::Const<[DeserializerDescriptorField; 2]> =
    rt::Const::new([
        DeserializerDescriptorField {
            name: span::<i8> { __data: Ptr::new(c"bodyGetterId".as_ptr()), __size: 12 },
            is_optional: true,
            deserializer: Some(CustomPreviewDeserializerDescriptorClosure::__invoke_plain),
        },
        DeserializerDescriptorField {
            name: span::<i8> { __data: Ptr::new(c"header".as_ptr()), __size: 6 },
            is_optional: false,
            deserializer: Some(CustomPreviewDeserializerDescriptorClosure_2::__invoke_plain),
        },
    ]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CustomPreviewDeserializerDescriptorClosure {
    pub _empty: u8,
}

impl CustomPreviewDeserializerDescriptorClosure {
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
            __obj.cast::<CustomPreview>().m_body_getter_id.p(),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CustomPreviewDeserializerDescriptorClosure_2 {
    pub _empty: u8,
}

impl CustomPreviewDeserializerDescriptorClosure_2 {
    #[inline]
    pub unsafe fn __invoke(__state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        rt::zeroed!(Self).call(__state, __obj)
    }

    pub unsafe fn __invoke_plain(p0: *mut DeserializerState, p1: *mut rt::c_void) -> bool {
        Self::__invoke(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn call(&self, __state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        ProtocolTypeTraitsString16::deserialize(__state, __obj.cast::<CustomPreview>().m_header.p())
    }
}

pub static CUSTOM_PREVIEW_DESERIALIZER_DESCRIPTOR_S_DESC: rt::Late<DeserializerDescriptor> = rt::Late::zeroed();

pub static CUSTOM_PREVIEW_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl CustomPreview {
    pub unsafe fn append_serialized(&self, bytes: Ptr<vector<u8, allocator<u8>>>) {
        rt::local!(serializer = ContainerSerializer::construct(bytes, encode_indefinite_length_map_start()));
        serializer.add_field::<_, ProtocolTypeTraitsString16>(
            make_span::<7>(Ptr::new(rt::literal(b"header\0"))),
            self.m_header.p(),
        );
        serializer.add_field_optional::<_, ProtocolTypeTraitsString16>(
            make_span::<13>(Ptr::new(rt::literal(b"bodyGetterId\0"))),
            self.m_body_getter_id.p(),
        );
        serializer.encode_stop();
    }
}

rt::forward!(CustomPreview as AppendSerialized: append_serialized(&self, bytes: Ptr<vector<u8, allocator<u8>>>) = Self::append_serialized);

pub static OBJECT_PREVIEW_TYPE_ENUM_OBJECT: rt::Global<Ptr<i8>> = rt::Global::new(Ptr::new(c"object".as_ptr()));

pub static OBJECT_PREVIEW_TYPE_ENUM_FUNCTION: rt::Global<Ptr<i8>> = rt::Global::new(Ptr::new(c"function".as_ptr()));

pub static OBJECT_PREVIEW_TYPE_ENUM_UNDEFINED: rt::Global<Ptr<i8>> = rt::Global::new(Ptr::new(c"undefined".as_ptr()));

pub static OBJECT_PREVIEW_TYPE_ENUM_STRING: rt::Global<Ptr<i8>> = rt::Global::new(Ptr::new(c"string".as_ptr()));

pub static OBJECT_PREVIEW_TYPE_ENUM_NUMBER: rt::Global<Ptr<i8>> = rt::Global::new(Ptr::new(c"number".as_ptr()));

pub static OBJECT_PREVIEW_TYPE_ENUM_BOOLEAN: rt::Global<Ptr<i8>> = rt::Global::new(Ptr::new(c"boolean".as_ptr()));

pub static OBJECT_PREVIEW_TYPE_ENUM_SYMBOL: rt::Global<Ptr<i8>> = rt::Global::new(Ptr::new(c"symbol".as_ptr()));

pub static OBJECT_PREVIEW_TYPE_ENUM_BIGINT: rt::Global<Ptr<i8>> = rt::Global::new(Ptr::new(c"bigint".as_ptr()));

pub static OBJECT_PREVIEW_SUBTYPE_ENUM_ARRAY: rt::Global<Ptr<i8>> = rt::Global::new(Ptr::new(c"array".as_ptr()));

pub static OBJECT_PREVIEW_SUBTYPE_ENUM_NULL: rt::Global<Ptr<i8>> = rt::Global::new(Ptr::new(c"null".as_ptr()));

pub static OBJECT_PREVIEW_SUBTYPE_ENUM_NODE: rt::Global<Ptr<i8>> = rt::Global::new(Ptr::new(c"node".as_ptr()));

pub static OBJECT_PREVIEW_SUBTYPE_ENUM_REGEXP: rt::Global<Ptr<i8>> = rt::Global::new(Ptr::new(c"regexp".as_ptr()));

pub static OBJECT_PREVIEW_SUBTYPE_ENUM_DATE: rt::Global<Ptr<i8>> = rt::Global::new(Ptr::new(c"date".as_ptr()));

pub static OBJECT_PREVIEW_SUBTYPE_ENUM_MAP: rt::Global<Ptr<i8>> = rt::Global::new(Ptr::new(c"map".as_ptr()));

pub static OBJECT_PREVIEW_SUBTYPE_ENUM_SET: rt::Global<Ptr<i8>> = rt::Global::new(Ptr::new(c"set".as_ptr()));

pub static OBJECT_PREVIEW_SUBTYPE_ENUM_WEAKMAP: rt::Global<Ptr<i8>> = rt::Global::new(Ptr::new(c"weakmap".as_ptr()));

pub static OBJECT_PREVIEW_SUBTYPE_ENUM_WEAKSET: rt::Global<Ptr<i8>> = rt::Global::new(Ptr::new(c"weakset".as_ptr()));

pub static OBJECT_PREVIEW_SUBTYPE_ENUM_ITERATOR: rt::Global<Ptr<i8>> = rt::Global::new(Ptr::new(c"iterator".as_ptr()));

pub static OBJECT_PREVIEW_SUBTYPE_ENUM_GENERATOR: rt::Global<Ptr<i8>> =
    rt::Global::new(Ptr::new(c"generator".as_ptr()));

pub static OBJECT_PREVIEW_SUBTYPE_ENUM_ERROR: rt::Global<Ptr<i8>> = rt::Global::new(Ptr::new(c"error".as_ptr()));

pub static OBJECT_PREVIEW_SUBTYPE_ENUM_PROXY: rt::Global<Ptr<i8>> = rt::Global::new(Ptr::new(c"proxy".as_ptr()));

pub static OBJECT_PREVIEW_SUBTYPE_ENUM_PROMISE: rt::Global<Ptr<i8>> = rt::Global::new(Ptr::new(c"promise".as_ptr()));

pub static OBJECT_PREVIEW_SUBTYPE_ENUM_TYPEDARRAY: rt::Global<Ptr<i8>> =
    rt::Global::new(Ptr::new(c"typedarray".as_ptr()));

pub static OBJECT_PREVIEW_SUBTYPE_ENUM_ARRAYBUFFER: rt::Global<Ptr<i8>> =
    rt::Global::new(Ptr::new(c"arraybuffer".as_ptr()));

pub static OBJECT_PREVIEW_SUBTYPE_ENUM_DATAVIEW: rt::Global<Ptr<i8>> = rt::Global::new(Ptr::new(c"dataview".as_ptr()));

pub static OBJECT_PREVIEW_SUBTYPE_ENUM_WEBASSEMBLYMEMORY: rt::Global<Ptr<i8>> =
    rt::Global::new(Ptr::new(c"webassemblymemory".as_ptr()));

pub static OBJECT_PREVIEW_SUBTYPE_ENUM_WASMVALUE: rt::Global<Ptr<i8>> =
    rt::Global::new(Ptr::new(c"wasmvalue".as_ptr()));

pub static OBJECT_PREVIEW_SUBTYPE_ENUM_DEFERREDMODULE: rt::Global<Ptr<i8>> =
    rt::Global::new(Ptr::new(c"deferredmodule".as_ptr()));

pub static OBJECT_PREVIEW_SUBTYPE_ENUM_TRUSTEDTYPE: rt::Global<Ptr<i8>> =
    rt::Global::new(Ptr::new(c"trustedtype".as_ptr()));

impl ObjectPreview {
    pub unsafe fn deserializer_descriptor() -> Ptr<DeserializerDescriptor> {
        if OBJECT_PREVIEW_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.begin() {
            OBJECT_PREVIEW_DESERIALIZER_DESCRIPTOR_S_DESC.start().construct(
                OBJECT_PREVIEW_DESERIALIZER_DESCRIPTOR_FIELDS.p().cast(),
                rt::len(OBJECT_PREVIEW_DESERIALIZER_DESCRIPTOR_FIELDS.p()),
            );
            OBJECT_PREVIEW_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.end();
        }
        OBJECT_PREVIEW_DESERIALIZER_DESCRIPTOR_S_DESC.p()
    }
}

rt::forward!(ObjectPreview as DeserializerDescriptor_2: deserializer_descriptor() -> Ptr<DeserializerDescriptor> = Self::deserializer_descriptor);

pub static OBJECT_PREVIEW_DESERIALIZER_DESCRIPTOR_FIELDS: rt::Const<[DeserializerDescriptorField; 6]> =
    rt::Const::new([
        DeserializerDescriptorField {
            name: span::<i8> { __data: Ptr::new(c"description".as_ptr()), __size: 11 },
            is_optional: true,
            deserializer: Some(ObjectPreviewDeserializerDescriptorClosure::__invoke_plain),
        },
        DeserializerDescriptorField {
            name: span::<i8> { __data: Ptr::new(c"entries".as_ptr()), __size: 7 },
            is_optional: true,
            deserializer: Some(ObjectPreviewDeserializerDescriptorClosure_2::__invoke_plain),
        },
        DeserializerDescriptorField {
            name: span::<i8> { __data: Ptr::new(c"overflow".as_ptr()), __size: 8 },
            is_optional: false,
            deserializer: Some(ObjectPreviewDeserializerDescriptorClosure_3::__invoke_plain),
        },
        DeserializerDescriptorField {
            name: span::<i8> { __data: Ptr::new(c"properties".as_ptr()), __size: 10 },
            is_optional: false,
            deserializer: Some(ObjectPreviewDeserializerDescriptorClosure_4::__invoke_plain),
        },
        DeserializerDescriptorField {
            name: span::<i8> { __data: Ptr::new(c"subtype".as_ptr()), __size: 7 },
            is_optional: true,
            deserializer: Some(ObjectPreviewDeserializerDescriptorClosure_5::__invoke_plain),
        },
        DeserializerDescriptorField {
            name: span::<i8> { __data: Ptr::new(c"type".as_ptr()), __size: 4 },
            is_optional: false,
            deserializer: Some(ObjectPreviewDeserializerDescriptorClosure_6::__invoke_plain),
        },
    ]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectPreviewDeserializerDescriptorClosure {
    pub _empty: u8,
}

impl ObjectPreviewDeserializerDescriptorClosure {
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
            __obj.cast::<ObjectPreview>().m_description.p(),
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
    pub unsafe fn __invoke(__state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        rt::zeroed!(Self).call(__state, __obj)
    }

    pub unsafe fn __invoke_plain(p0: *mut DeserializerState, p1: *mut rt::c_void) -> bool {
        Self::__invoke(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn call(&self, __state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        ProtocolTypeTraitsUniquePtrVectorUniquePtr::<unique_ptr<VectorEntryPreview, default_delete<VectorEntryPreview>>>::deserialize(__state, __obj.cast::<ObjectPreview>().m_entries.p())
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectPreviewDeserializerDescriptorClosure_3 {
    pub _empty: u8,
}

impl ObjectPreviewDeserializerDescriptorClosure_3 {
    #[inline]
    pub unsafe fn __invoke(__state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        rt::zeroed!(Self).call(__state, __obj)
    }

    pub unsafe fn __invoke_plain(p0: *mut DeserializerState, p1: *mut rt::c_void) -> bool {
        Self::__invoke(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn call(&self, __state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        ProtocolTypeTraitsBool::deserialize(__state, __obj.cast::<ObjectPreview>().m_overflow.p())
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectPreviewDeserializerDescriptorClosure_4 {
    pub _empty: u8,
}

impl ObjectPreviewDeserializerDescriptorClosure_4 {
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
            unique_ptr<VectorPropertyPreview, default_delete<VectorPropertyPreview>>,
        >::deserialize(__state, __obj.cast::<ObjectPreview>().m_properties.p())
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectPreviewDeserializerDescriptorClosure_5 {
    pub _empty: u8,
}

impl ObjectPreviewDeserializerDescriptorClosure_5 {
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
            __obj.cast::<ObjectPreview>().m_subtype.p(),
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
    pub unsafe fn __invoke(__state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        rt::zeroed!(Self).call(__state, __obj)
    }

    pub unsafe fn __invoke_plain(p0: *mut DeserializerState, p1: *mut rt::c_void) -> bool {
        Self::__invoke(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn call(&self, __state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        ProtocolTypeTraitsString16::deserialize(__state, __obj.cast::<ObjectPreview>().m_type.p())
    }
}

pub static OBJECT_PREVIEW_DESERIALIZER_DESCRIPTOR_S_DESC: rt::Late<DeserializerDescriptor> = rt::Late::zeroed();

pub static OBJECT_PREVIEW_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl ObjectPreview {
    pub unsafe fn append_serialized(&self, bytes: Ptr<vector<u8, allocator<u8>>>) {
        rt::local!(serializer = ContainerSerializer::construct(bytes, encode_indefinite_length_map_start()));
        v8_crdtp_serialize_field!(Ptr::new(rt::literal(b"type\0")), self.m_type.p(), serializer);
        serializer.add_field_optional::<_, ProtocolTypeTraitsString16>(
            make_span::<8>(Ptr::new(rt::literal(b"subtype\0"))),
            self.m_subtype.p(),
        );
        serializer.add_field_optional::<_, ProtocolTypeTraitsString16>(
            make_span::<12>(Ptr::new(rt::literal(b"description\0"))),
            self.m_description.p(),
        );
        serializer.add_field_2::<_, ProtocolTypeTraitsBool>(
            make_span::<9>(Ptr::new(rt::literal(b"overflow\0"))),
            self.m_overflow.p(),
        );
        serializer.add_field_unique_ptr::<_, ProtocolTypeTraitsVector<VectorPropertyPreview>>(
            make_span::<11>(Ptr::new(rt::literal(b"properties\0"))),
            self.m_properties,
        );
        serializer.add_field_unique_ptr::<_, ProtocolTypeTraitsVector<VectorEntryPreview>>(
            make_span::<8>(Ptr::new(rt::literal(b"entries\0"))),
            self.m_entries,
        );
        serializer.encode_stop();
    }
}

rt::forward!(ObjectPreview as AppendSerialized: append_serialized(&self, bytes: Ptr<vector<u8, allocator<u8>>>) = Self::append_serialized);

pub static PROPERTY_PREVIEW_TYPE_ENUM_OBJECT: rt::Global<Ptr<i8>> = rt::Global::new(Ptr::new(c"object".as_ptr()));

pub static PROPERTY_PREVIEW_TYPE_ENUM_FUNCTION: rt::Global<Ptr<i8>> = rt::Global::new(Ptr::new(c"function".as_ptr()));

pub static PROPERTY_PREVIEW_TYPE_ENUM_UNDEFINED: rt::Global<Ptr<i8>> = rt::Global::new(Ptr::new(c"undefined".as_ptr()));

pub static PROPERTY_PREVIEW_TYPE_ENUM_STRING: rt::Global<Ptr<i8>> = rt::Global::new(Ptr::new(c"string".as_ptr()));

pub static PROPERTY_PREVIEW_TYPE_ENUM_NUMBER: rt::Global<Ptr<i8>> = rt::Global::new(Ptr::new(c"number".as_ptr()));

pub static PROPERTY_PREVIEW_TYPE_ENUM_BOOLEAN: rt::Global<Ptr<i8>> = rt::Global::new(Ptr::new(c"boolean".as_ptr()));

pub static PROPERTY_PREVIEW_TYPE_ENUM_SYMBOL: rt::Global<Ptr<i8>> = rt::Global::new(Ptr::new(c"symbol".as_ptr()));

pub static TYPE_ENUM_ACCESSOR: rt::Global<Ptr<i8>> = rt::Global::new(Ptr::new(c"accessor".as_ptr()));

pub static PROPERTY_PREVIEW_TYPE_ENUM_BIGINT: rt::Global<Ptr<i8>> = rt::Global::new(Ptr::new(c"bigint".as_ptr()));

pub static PROPERTY_PREVIEW_SUBTYPE_ENUM_ARRAY: rt::Global<Ptr<i8>> = rt::Global::new(Ptr::new(c"array".as_ptr()));

pub static PROPERTY_PREVIEW_SUBTYPE_ENUM_NULL: rt::Global<Ptr<i8>> = rt::Global::new(Ptr::new(c"null".as_ptr()));

pub static PROPERTY_PREVIEW_SUBTYPE_ENUM_NODE: rt::Global<Ptr<i8>> = rt::Global::new(Ptr::new(c"node".as_ptr()));

pub static PROPERTY_PREVIEW_SUBTYPE_ENUM_REGEXP: rt::Global<Ptr<i8>> = rt::Global::new(Ptr::new(c"regexp".as_ptr()));

pub static PROPERTY_PREVIEW_SUBTYPE_ENUM_DATE: rt::Global<Ptr<i8>> = rt::Global::new(Ptr::new(c"date".as_ptr()));

pub static PROPERTY_PREVIEW_SUBTYPE_ENUM_MAP: rt::Global<Ptr<i8>> = rt::Global::new(Ptr::new(c"map".as_ptr()));

pub static PROPERTY_PREVIEW_SUBTYPE_ENUM_SET: rt::Global<Ptr<i8>> = rt::Global::new(Ptr::new(c"set".as_ptr()));

pub static PROPERTY_PREVIEW_SUBTYPE_ENUM_WEAKMAP: rt::Global<Ptr<i8>> = rt::Global::new(Ptr::new(c"weakmap".as_ptr()));

pub static PROPERTY_PREVIEW_SUBTYPE_ENUM_WEAKSET: rt::Global<Ptr<i8>> = rt::Global::new(Ptr::new(c"weakset".as_ptr()));

pub static PROPERTY_PREVIEW_SUBTYPE_ENUM_ITERATOR: rt::Global<Ptr<i8>> =
    rt::Global::new(Ptr::new(c"iterator".as_ptr()));

pub static PROPERTY_PREVIEW_SUBTYPE_ENUM_GENERATOR: rt::Global<Ptr<i8>> =
    rt::Global::new(Ptr::new(c"generator".as_ptr()));

pub static PROPERTY_PREVIEW_SUBTYPE_ENUM_ERROR: rt::Global<Ptr<i8>> = rt::Global::new(Ptr::new(c"error".as_ptr()));

pub static PROPERTY_PREVIEW_SUBTYPE_ENUM_PROXY: rt::Global<Ptr<i8>> = rt::Global::new(Ptr::new(c"proxy".as_ptr()));

pub static PROPERTY_PREVIEW_SUBTYPE_ENUM_PROMISE: rt::Global<Ptr<i8>> = rt::Global::new(Ptr::new(c"promise".as_ptr()));

pub static PROPERTY_PREVIEW_SUBTYPE_ENUM_TYPEDARRAY: rt::Global<Ptr<i8>> =
    rt::Global::new(Ptr::new(c"typedarray".as_ptr()));

pub static PROPERTY_PREVIEW_SUBTYPE_ENUM_ARRAYBUFFER: rt::Global<Ptr<i8>> =
    rt::Global::new(Ptr::new(c"arraybuffer".as_ptr()));

pub static PROPERTY_PREVIEW_SUBTYPE_ENUM_DATAVIEW: rt::Global<Ptr<i8>> =
    rt::Global::new(Ptr::new(c"dataview".as_ptr()));

pub static PROPERTY_PREVIEW_SUBTYPE_ENUM_WEBASSEMBLYMEMORY: rt::Global<Ptr<i8>> =
    rt::Global::new(Ptr::new(c"webassemblymemory".as_ptr()));

pub static PROPERTY_PREVIEW_SUBTYPE_ENUM_WASMVALUE: rt::Global<Ptr<i8>> =
    rt::Global::new(Ptr::new(c"wasmvalue".as_ptr()));

pub static PROPERTY_PREVIEW_SUBTYPE_ENUM_DEFERREDMODULE: rt::Global<Ptr<i8>> =
    rt::Global::new(Ptr::new(c"deferredmodule".as_ptr()));

pub static PROPERTY_PREVIEW_SUBTYPE_ENUM_TRUSTEDTYPE: rt::Global<Ptr<i8>> =
    rt::Global::new(Ptr::new(c"trustedtype".as_ptr()));

impl PropertyPreview {
    pub unsafe fn deserializer_descriptor() -> Ptr<DeserializerDescriptor> {
        if PROPERTY_PREVIEW_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.begin() {
            PROPERTY_PREVIEW_DESERIALIZER_DESCRIPTOR_S_DESC.start().construct(
                PROPERTY_PREVIEW_DESERIALIZER_DESCRIPTOR_FIELDS.p().cast(),
                rt::len(PROPERTY_PREVIEW_DESERIALIZER_DESCRIPTOR_FIELDS.p()),
            );
            PROPERTY_PREVIEW_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.end();
        }
        PROPERTY_PREVIEW_DESERIALIZER_DESCRIPTOR_S_DESC.p()
    }
}

rt::forward!(PropertyPreview as DeserializerDescriptor_2: deserializer_descriptor() -> Ptr<DeserializerDescriptor> = Self::deserializer_descriptor);

pub static PROPERTY_PREVIEW_DESERIALIZER_DESCRIPTOR_FIELDS: rt::Const<[DeserializerDescriptorField; 5]> =
    rt::Const::new([
        DeserializerDescriptorField {
            name: span::<i8> { __data: Ptr::new(c"name".as_ptr()), __size: 4 },
            is_optional: false,
            deserializer: Some(PropertyPreviewDeserializerDescriptorClosure::__invoke_plain),
        },
        DeserializerDescriptorField {
            name: span::<i8> { __data: Ptr::new(c"subtype".as_ptr()), __size: 7 },
            is_optional: true,
            deserializer: Some(PropertyPreviewDeserializerDescriptorClosure_2::__invoke_plain),
        },
        DeserializerDescriptorField {
            name: span::<i8> { __data: Ptr::new(c"type".as_ptr()), __size: 4 },
            is_optional: false,
            deserializer: Some(PropertyPreviewDeserializerDescriptorClosure_3::__invoke_plain),
        },
        DeserializerDescriptorField {
            name: span::<i8> { __data: Ptr::new(c"value".as_ptr()), __size: 5 },
            is_optional: true,
            deserializer: Some(PropertyPreviewDeserializerDescriptorClosure_4::__invoke_plain),
        },
        DeserializerDescriptorField {
            name: span::<i8> { __data: Ptr::new(c"valuePreview".as_ptr()), __size: 12 },
            is_optional: true,
            deserializer: Some(PropertyPreviewDeserializerDescriptorClosure_5::__invoke_plain),
        },
    ]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PropertyPreviewDeserializerDescriptorClosure {
    pub _empty: u8,
}

impl PropertyPreviewDeserializerDescriptorClosure {
    #[inline]
    pub unsafe fn __invoke(__state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        rt::zeroed!(Self).call(__state, __obj)
    }

    pub unsafe fn __invoke_plain(p0: *mut DeserializerState, p1: *mut rt::c_void) -> bool {
        Self::__invoke(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn call(&self, __state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        ProtocolTypeTraitsString16::deserialize(__state, __obj.cast::<PropertyPreview>().m_name.p())
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PropertyPreviewDeserializerDescriptorClosure_2 {
    pub _empty: u8,
}

impl PropertyPreviewDeserializerDescriptorClosure_2 {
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
            __obj.cast::<PropertyPreview>().m_subtype.p(),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PropertyPreviewDeserializerDescriptorClosure_3 {
    pub _empty: u8,
}

impl PropertyPreviewDeserializerDescriptorClosure_3 {
    #[inline]
    pub unsafe fn __invoke(__state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        rt::zeroed!(Self).call(__state, __obj)
    }

    pub unsafe fn __invoke_plain(p0: *mut DeserializerState, p1: *mut rt::c_void) -> bool {
        Self::__invoke(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn call(&self, __state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        ProtocolTypeTraitsString16::deserialize(__state, __obj.cast::<PropertyPreview>().m_type.p())
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PropertyPreviewDeserializerDescriptorClosure_4 {
    pub _empty: u8,
}

impl PropertyPreviewDeserializerDescriptorClosure_4 {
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
            __obj.cast::<PropertyPreview>().m_value.p(),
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
    pub unsafe fn __invoke(__state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        rt::zeroed!(Self).call(__state, __obj)
    }

    pub unsafe fn __invoke_plain(p0: *mut DeserializerState, p1: *mut rt::c_void) -> bool {
        Self::__invoke(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn call(&self, __state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        ProtocolTypeTraitsUniquePtr::<unique_ptr<ObjectPreview, default_delete<ObjectPreview>>>::deserialize(
            __state,
            __obj.cast::<PropertyPreview>().m_value_preview.p(),
        )
    }
}

pub static PROPERTY_PREVIEW_DESERIALIZER_DESCRIPTOR_S_DESC: rt::Late<DeserializerDescriptor> = rt::Late::zeroed();

pub static PROPERTY_PREVIEW_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl PropertyPreview {
    pub unsafe fn append_serialized(&self, bytes: Ptr<vector<u8, allocator<u8>>>) {
        rt::local!(serializer = ContainerSerializer::construct(bytes, encode_indefinite_length_map_start()));
        v8_crdtp_serialize_field!(Ptr::new(rt::literal(b"name\0")), self.m_name.p(), serializer);
        v8_crdtp_serialize_field!(Ptr::new(rt::literal(b"type\0")), self.m_type.p(), serializer);
        serializer.add_field_optional::<_, ProtocolTypeTraitsString16>(
            make_span::<6>(Ptr::new(rt::literal(b"value\0"))),
            self.m_value.p(),
        );
        serializer.add_field_unique_ptr::<_, protocol_core::ProtocolTypeTraits<ObjectPreview>>(
            make_span::<13>(Ptr::new(rt::literal(b"valuePreview\0"))),
            self.m_value_preview,
        );
        serializer.add_field_optional::<_, ProtocolTypeTraitsString16>(
            make_span::<8>(Ptr::new(rt::literal(b"subtype\0"))),
            self.m_subtype.p(),
        );
        serializer.encode_stop();
    }
}

rt::forward!(PropertyPreview as AppendSerialized: append_serialized(&self, bytes: Ptr<vector<u8, allocator<u8>>>) = Self::append_serialized);

impl EntryPreview {
    pub unsafe fn deserializer_descriptor() -> Ptr<DeserializerDescriptor> {
        if ENTRY_PREVIEW_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.begin() {
            ENTRY_PREVIEW_DESERIALIZER_DESCRIPTOR_S_DESC.start().construct(
                ENTRY_PREVIEW_DESERIALIZER_DESCRIPTOR_FIELDS.p().cast(),
                rt::len(ENTRY_PREVIEW_DESERIALIZER_DESCRIPTOR_FIELDS.p()),
            );
            ENTRY_PREVIEW_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.end();
        }
        ENTRY_PREVIEW_DESERIALIZER_DESCRIPTOR_S_DESC.p()
    }
}

rt::forward!(EntryPreview as DeserializerDescriptor_2: deserializer_descriptor() -> Ptr<DeserializerDescriptor> = Self::deserializer_descriptor);

pub static ENTRY_PREVIEW_DESERIALIZER_DESCRIPTOR_FIELDS: rt::Const<[DeserializerDescriptorField; 2]> =
    rt::Const::new([
        DeserializerDescriptorField {
            name: span::<i8> { __data: Ptr::new(c"key".as_ptr()), __size: 3 },
            is_optional: true,
            deserializer: Some(EntryPreviewDeserializerDescriptorClosure::__invoke_plain),
        },
        DeserializerDescriptorField {
            name: span::<i8> { __data: Ptr::new(c"value".as_ptr()), __size: 5 },
            is_optional: false,
            deserializer: Some(EntryPreviewDeserializerDescriptorClosure_2::__invoke_plain),
        },
    ]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EntryPreviewDeserializerDescriptorClosure {
    pub _empty: u8,
}

impl EntryPreviewDeserializerDescriptorClosure {
    #[inline]
    pub unsafe fn __invoke(__state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        rt::zeroed!(Self).call(__state, __obj)
    }

    pub unsafe fn __invoke_plain(p0: *mut DeserializerState, p1: *mut rt::c_void) -> bool {
        Self::__invoke(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn call(&self, __state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        ProtocolTypeTraitsUniquePtr::<unique_ptr<ObjectPreview, default_delete<ObjectPreview>>>::deserialize(
            __state,
            __obj.cast::<EntryPreview>().m_key.p(),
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
    pub unsafe fn __invoke(__state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        rt::zeroed!(Self).call(__state, __obj)
    }

    pub unsafe fn __invoke_plain(p0: *mut DeserializerState, p1: *mut rt::c_void) -> bool {
        Self::__invoke(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn call(&self, __state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        ProtocolTypeTraitsUniquePtr::<unique_ptr<ObjectPreview, default_delete<ObjectPreview>>>::deserialize(
            __state,
            __obj.cast::<EntryPreview>().m_value.p(),
        )
    }
}

pub static ENTRY_PREVIEW_DESERIALIZER_DESCRIPTOR_S_DESC: rt::Late<DeserializerDescriptor> = rt::Late::zeroed();

pub static ENTRY_PREVIEW_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl EntryPreview {
    pub unsafe fn append_serialized(&self, bytes: Ptr<vector<u8, allocator<u8>>>) {
        rt::local!(serializer = ContainerSerializer::construct(bytes, encode_indefinite_length_map_start()));
        serializer.add_field_unique_ptr::<_, protocol_core::ProtocolTypeTraits<ObjectPreview>>(
            make_span::<4>(Ptr::new(rt::literal(b"key\0"))),
            self.m_key,
        );
        v8_crdtp_serialize_field!(
            Ptr::new(rt::literal(b"value\0")),
            self.m_value,
            serializer,
            protocol_core::ProtocolTypeTraits<ObjectPreview>
        );
        serializer.encode_stop();
    }
}

rt::forward!(EntryPreview as AppendSerialized: append_serialized(&self, bytes: Ptr<vector<u8, allocator<u8>>>) = Self::append_serialized);

impl PropertyDescriptor {
    pub unsafe fn deserializer_descriptor() -> Ptr<DeserializerDescriptor> {
        if PROPERTY_DESCRIPTOR_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.begin() {
            PROPERTY_DESCRIPTOR_DESERIALIZER_DESCRIPTOR_S_DESC.start().construct(
                PROPERTY_DESCRIPTOR_DESERIALIZER_DESCRIPTOR_FIELDS.p().cast(),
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
            name: span::<i8> { __data: Ptr::new(c"configurable".as_ptr()), __size: 12 },
            is_optional: false,
            deserializer: Some(PropertyDescriptorDeserializerDescriptorClosure::__invoke_plain),
        },
        DeserializerDescriptorField {
            name: span::<i8> { __data: Ptr::new(c"enumerable".as_ptr()), __size: 10 },
            is_optional: false,
            deserializer: Some(PropertyDescriptorDeserializerDescriptorClosure_2::__invoke_plain),
        },
        DeserializerDescriptorField {
            name: span::<i8> { __data: Ptr::new(c"get".as_ptr()), __size: 3 },
            is_optional: true,
            deserializer: Some(PropertyDescriptorDeserializerDescriptorClosure_3::__invoke_plain),
        },
        DeserializerDescriptorField {
            name: span::<i8> { __data: Ptr::new(c"isOwn".as_ptr()), __size: 5 },
            is_optional: true,
            deserializer: Some(PropertyDescriptorDeserializerDescriptorClosure_4::__invoke_plain),
        },
        DeserializerDescriptorField {
            name: span::<i8> { __data: Ptr::new(c"name".as_ptr()), __size: 4 },
            is_optional: false,
            deserializer: Some(PropertyDescriptorDeserializerDescriptorClosure_5::__invoke_plain),
        },
        DeserializerDescriptorField {
            name: span::<i8> { __data: Ptr::new(c"set".as_ptr()), __size: 3 },
            is_optional: true,
            deserializer: Some(PropertyDescriptorDeserializerDescriptorClosure_6::__invoke_plain),
        },
        DeserializerDescriptorField {
            name: span::<i8> { __data: Ptr::new(c"symbol".as_ptr()), __size: 6 },
            is_optional: true,
            deserializer: Some(PropertyDescriptorDeserializerDescriptorClosure_7::__invoke_plain),
        },
        DeserializerDescriptorField {
            name: span::<i8> { __data: Ptr::new(c"value".as_ptr()), __size: 5 },
            is_optional: true,
            deserializer: Some(PropertyDescriptorDeserializerDescriptorClosure_8::__invoke_plain),
        },
        DeserializerDescriptorField {
            name: span::<i8> { __data: Ptr::new(c"wasThrown".as_ptr()), __size: 9 },
            is_optional: true,
            deserializer: Some(PropertyDescriptorDeserializerDescriptorClosure_9::__invoke_plain),
        },
        DeserializerDescriptorField {
            name: span::<i8> { __data: Ptr::new(c"writable".as_ptr()), __size: 8 },
            is_optional: true,
            deserializer: Some(PropertyDescriptorDeserializerDescriptorClosure_10::__invoke_plain),
        },
    ]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PropertyDescriptorDeserializerDescriptorClosure {
    pub _empty: u8,
}

impl PropertyDescriptorDeserializerDescriptorClosure {
    #[inline]
    pub unsafe fn __invoke(__state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        rt::zeroed!(Self).call(__state, __obj)
    }

    pub unsafe fn __invoke_plain(p0: *mut DeserializerState, p1: *mut rt::c_void) -> bool {
        Self::__invoke(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn call(&self, __state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        ProtocolTypeTraitsBool::deserialize(__state, __obj.cast::<PropertyDescriptor>().m_configurable.p())
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PropertyDescriptorDeserializerDescriptorClosure_2 {
    pub _empty: u8,
}

impl PropertyDescriptorDeserializerDescriptorClosure_2 {
    #[inline]
    pub unsafe fn __invoke(__state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        rt::zeroed!(Self).call(__state, __obj)
    }

    pub unsafe fn __invoke_plain(p0: *mut DeserializerState, p1: *mut rt::c_void) -> bool {
        Self::__invoke(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn call(&self, __state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        ProtocolTypeTraitsBool::deserialize(__state, __obj.cast::<PropertyDescriptor>().m_enumerable.p())
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PropertyDescriptorDeserializerDescriptorClosure_3 {
    pub _empty: u8,
}

impl PropertyDescriptorDeserializerDescriptorClosure_3 {
    #[inline]
    pub unsafe fn __invoke(__state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        rt::zeroed!(Self).call(__state, __obj)
    }

    pub unsafe fn __invoke_plain(p0: *mut DeserializerState, p1: *mut rt::c_void) -> bool {
        Self::__invoke(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn call(&self, __state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        ProtocolTypeTraitsUniquePtr::<unique_ptr<RemoteObject, default_delete<RemoteObject>>>::deserialize(
            __state,
            __obj.cast::<PropertyDescriptor>().m_get.p(),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PropertyDescriptorDeserializerDescriptorClosure_4 {
    pub _empty: u8,
}

impl PropertyDescriptorDeserializerDescriptorClosure_4 {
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
            __obj.cast::<PropertyDescriptor>().m_is_own.p(),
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
    pub unsafe fn __invoke(__state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        rt::zeroed!(Self).call(__state, __obj)
    }

    pub unsafe fn __invoke_plain(p0: *mut DeserializerState, p1: *mut rt::c_void) -> bool {
        Self::__invoke(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn call(&self, __state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        ProtocolTypeTraitsString16::deserialize(__state, __obj.cast::<PropertyDescriptor>().m_name.p())
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PropertyDescriptorDeserializerDescriptorClosure_6 {
    pub _empty: u8,
}

impl PropertyDescriptorDeserializerDescriptorClosure_6 {
    #[inline]
    pub unsafe fn __invoke(__state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        rt::zeroed!(Self).call(__state, __obj)
    }

    pub unsafe fn __invoke_plain(p0: *mut DeserializerState, p1: *mut rt::c_void) -> bool {
        Self::__invoke(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn call(&self, __state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        ProtocolTypeTraitsUniquePtr::<unique_ptr<RemoteObject, default_delete<RemoteObject>>>::deserialize(
            __state,
            __obj.cast::<PropertyDescriptor>().m_set.p(),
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
    pub unsafe fn __invoke(__state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        rt::zeroed!(Self).call(__state, __obj)
    }

    pub unsafe fn __invoke_plain(p0: *mut DeserializerState, p1: *mut rt::c_void) -> bool {
        Self::__invoke(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn call(&self, __state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        ProtocolTypeTraitsUniquePtr::<unique_ptr<RemoteObject, default_delete<RemoteObject>>>::deserialize(
            __state,
            __obj.cast::<PropertyDescriptor>().m_symbol.p(),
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
    pub unsafe fn __invoke(__state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        rt::zeroed!(Self).call(__state, __obj)
    }

    pub unsafe fn __invoke_plain(p0: *mut DeserializerState, p1: *mut rt::c_void) -> bool {
        Self::__invoke(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn call(&self, __state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        ProtocolTypeTraitsUniquePtr::<unique_ptr<RemoteObject, default_delete<RemoteObject>>>::deserialize(
            __state,
            __obj.cast::<PropertyDescriptor>().m_value.p(),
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
            __obj.cast::<PropertyDescriptor>().m_was_thrown.p(),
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
            __obj.cast::<PropertyDescriptor>().m_writable.p(),
        )
    }
}

pub static PROPERTY_DESCRIPTOR_DESERIALIZER_DESCRIPTOR_S_DESC: rt::Late<DeserializerDescriptor> = rt::Late::zeroed();

pub static PROPERTY_DESCRIPTOR_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl PropertyDescriptor {
    pub unsafe fn append_serialized(&self, bytes: Ptr<vector<u8, allocator<u8>>>) {
        rt::local!(serializer = ContainerSerializer::construct(bytes, encode_indefinite_length_map_start()));
        v8_crdtp_serialize_field!(Ptr::new(rt::literal(b"name\0")), self.m_name.p(), serializer);
        v8_crdtp_serialize_field!(
            Ptr::new(rt::literal(b"value\0")),
            self.m_value,
            serializer,
            protocol_core::ProtocolTypeTraits<RemoteObject>
        );
        serializer.add_field_optional_2::<_, ProtocolTypeTraitsBool>(
            make_span::<9>(Ptr::new(rt::literal(b"writable\0"))),
            self.m_writable.p(),
        );
        serializer.add_field_unique_ptr::<_, protocol_core::ProtocolTypeTraits<RemoteObject>>(
            make_span::<4>(Ptr::new(rt::literal(b"get\0"))),
            self.m_get,
        );
        serializer.add_field_unique_ptr::<_, protocol_core::ProtocolTypeTraits<RemoteObject>>(
            make_span::<4>(Ptr::new(rt::literal(b"set\0"))),
            self.m_set,
        );
        serializer.add_field_2::<_, ProtocolTypeTraitsBool>(
            make_span::<13>(Ptr::new(rt::literal(b"configurable\0"))),
            self.m_configurable.p(),
        );
        serializer.add_field_2::<_, ProtocolTypeTraitsBool>(
            make_span::<11>(Ptr::new(rt::literal(b"enumerable\0"))),
            self.m_enumerable.p(),
        );
        serializer.add_field_optional_2::<_, ProtocolTypeTraitsBool>(
            make_span::<10>(Ptr::new(rt::literal(b"wasThrown\0"))),
            self.m_was_thrown.p(),
        );
        serializer.add_field_optional_2::<_, ProtocolTypeTraitsBool>(
            make_span::<6>(Ptr::new(rt::literal(b"isOwn\0"))),
            self.m_is_own.p(),
        );
        serializer.add_field_unique_ptr::<_, protocol_core::ProtocolTypeTraits<RemoteObject>>(
            make_span::<7>(Ptr::new(rt::literal(b"symbol\0"))),
            self.m_symbol,
        );
        serializer.encode_stop();
    }
}

rt::forward!(PropertyDescriptor as AppendSerialized: append_serialized(&self, bytes: Ptr<vector<u8, allocator<u8>>>) = Self::append_serialized);

impl InternalPropertyDescriptor {
    pub unsafe fn deserializer_descriptor() -> Ptr<DeserializerDescriptor> {
        if INTERNAL_PROPERTY_DESCRIPTOR_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.begin() {
            INTERNAL_PROPERTY_DESCRIPTOR_DESERIALIZER_DESCRIPTOR_S_DESC.start().construct(
                INTERNAL_PROPERTY_DESCRIPTOR_DESERIALIZER_DESCRIPTOR_FIELDS.p().cast(),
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
            name: span::<i8> { __data: Ptr::new(c"name".as_ptr()), __size: 4 },
            is_optional: false,
            deserializer: Some(InternalPropertyDescriptorDeserializerDescriptorClosure::__invoke_plain),
        },
        DeserializerDescriptorField {
            name: span::<i8> { __data: Ptr::new(c"value".as_ptr()), __size: 5 },
            is_optional: true,
            deserializer: Some(InternalPropertyDescriptorDeserializerDescriptorClosure_2::__invoke_plain),
        },
    ]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InternalPropertyDescriptorDeserializerDescriptorClosure {
    pub _empty: u8,
}

impl InternalPropertyDescriptorDeserializerDescriptorClosure {
    #[inline]
    pub unsafe fn __invoke(__state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        rt::zeroed!(Self).call(__state, __obj)
    }

    pub unsafe fn __invoke_plain(p0: *mut DeserializerState, p1: *mut rt::c_void) -> bool {
        Self::__invoke(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn call(&self, __state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        ProtocolTypeTraitsString16::deserialize(__state, __obj.cast::<InternalPropertyDescriptor>().m_name.p())
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InternalPropertyDescriptorDeserializerDescriptorClosure_2 {
    pub _empty: u8,
}

impl InternalPropertyDescriptorDeserializerDescriptorClosure_2 {
    #[inline]
    pub unsafe fn __invoke(__state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        rt::zeroed!(Self).call(__state, __obj)
    }

    pub unsafe fn __invoke_plain(p0: *mut DeserializerState, p1: *mut rt::c_void) -> bool {
        Self::__invoke(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn call(&self, __state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        ProtocolTypeTraitsUniquePtr::<unique_ptr<RemoteObject, default_delete<RemoteObject>>>::deserialize(
            __state,
            __obj.cast::<InternalPropertyDescriptor>().m_value.p(),
        )
    }
}

pub static INTERNAL_PROPERTY_DESCRIPTOR_DESERIALIZER_DESCRIPTOR_S_DESC: rt::Late<DeserializerDescriptor> =
    rt::Late::zeroed();

pub static INTERNAL_PROPERTY_DESCRIPTOR_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl InternalPropertyDescriptor {
    pub unsafe fn append_serialized(&self, bytes: Ptr<vector<u8, allocator<u8>>>) {
        rt::local!(serializer = ContainerSerializer::construct(bytes, encode_indefinite_length_map_start()));
        v8_crdtp_serialize_field!(Ptr::new(rt::literal(b"name\0")), self.m_name.p(), serializer);
        v8_crdtp_serialize_field!(
            Ptr::new(rt::literal(b"value\0")),
            self.m_value,
            serializer,
            protocol_core::ProtocolTypeTraits<RemoteObject>
        );
        serializer.encode_stop();
    }
}

rt::forward!(InternalPropertyDescriptor as AppendSerialized: append_serialized(&self, bytes: Ptr<vector<u8, allocator<u8>>>) = Self::append_serialized);

impl PrivatePropertyDescriptor {
    pub unsafe fn deserializer_descriptor() -> Ptr<DeserializerDescriptor> {
        if PRIVATE_PROPERTY_DESCRIPTOR_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.begin() {
            PRIVATE_PROPERTY_DESCRIPTOR_DESERIALIZER_DESCRIPTOR_S_DESC.start().construct(
                PRIVATE_PROPERTY_DESCRIPTOR_DESERIALIZER_DESCRIPTOR_FIELDS.p().cast(),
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
            name: span::<i8> { __data: Ptr::new(c"get".as_ptr()), __size: 3 },
            is_optional: true,
            deserializer: Some(PrivatePropertyDescriptorDeserializerDescriptorClosure::__invoke_plain),
        },
        DeserializerDescriptorField {
            name: span::<i8> { __data: Ptr::new(c"name".as_ptr()), __size: 4 },
            is_optional: false,
            deserializer: Some(PrivatePropertyDescriptorDeserializerDescriptorClosure_2::__invoke_plain),
        },
        DeserializerDescriptorField {
            name: span::<i8> { __data: Ptr::new(c"set".as_ptr()), __size: 3 },
            is_optional: true,
            deserializer: Some(PrivatePropertyDescriptorDeserializerDescriptorClosure_3::__invoke_plain),
        },
        DeserializerDescriptorField {
            name: span::<i8> { __data: Ptr::new(c"value".as_ptr()), __size: 5 },
            is_optional: true,
            deserializer: Some(PrivatePropertyDescriptorDeserializerDescriptorClosure_4::__invoke_plain),
        },
    ]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PrivatePropertyDescriptorDeserializerDescriptorClosure {
    pub _empty: u8,
}

impl PrivatePropertyDescriptorDeserializerDescriptorClosure {
    #[inline]
    pub unsafe fn __invoke(__state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        rt::zeroed!(Self).call(__state, __obj)
    }

    pub unsafe fn __invoke_plain(p0: *mut DeserializerState, p1: *mut rt::c_void) -> bool {
        Self::__invoke(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn call(&self, __state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        ProtocolTypeTraitsUniquePtr::<unique_ptr<RemoteObject, default_delete<RemoteObject>>>::deserialize(
            __state,
            __obj.cast::<PrivatePropertyDescriptor>().m_get.p(),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PrivatePropertyDescriptorDeserializerDescriptorClosure_2 {
    pub _empty: u8,
}

impl PrivatePropertyDescriptorDeserializerDescriptorClosure_2 {
    #[inline]
    pub unsafe fn __invoke(__state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        rt::zeroed!(Self).call(__state, __obj)
    }

    pub unsafe fn __invoke_plain(p0: *mut DeserializerState, p1: *mut rt::c_void) -> bool {
        Self::__invoke(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn call(&self, __state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        ProtocolTypeTraitsString16::deserialize(__state, __obj.cast::<PrivatePropertyDescriptor>().m_name.p())
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PrivatePropertyDescriptorDeserializerDescriptorClosure_3 {
    pub _empty: u8,
}

impl PrivatePropertyDescriptorDeserializerDescriptorClosure_3 {
    #[inline]
    pub unsafe fn __invoke(__state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        rt::zeroed!(Self).call(__state, __obj)
    }

    pub unsafe fn __invoke_plain(p0: *mut DeserializerState, p1: *mut rt::c_void) -> bool {
        Self::__invoke(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn call(&self, __state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        ProtocolTypeTraitsUniquePtr::<unique_ptr<RemoteObject, default_delete<RemoteObject>>>::deserialize(
            __state,
            __obj.cast::<PrivatePropertyDescriptor>().m_set.p(),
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
    pub unsafe fn __invoke(__state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        rt::zeroed!(Self).call(__state, __obj)
    }

    pub unsafe fn __invoke_plain(p0: *mut DeserializerState, p1: *mut rt::c_void) -> bool {
        Self::__invoke(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn call(&self, __state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        ProtocolTypeTraitsUniquePtr::<unique_ptr<RemoteObject, default_delete<RemoteObject>>>::deserialize(
            __state,
            __obj.cast::<PrivatePropertyDescriptor>().m_value.p(),
        )
    }
}

pub static PRIVATE_PROPERTY_DESCRIPTOR_DESERIALIZER_DESCRIPTOR_S_DESC: rt::Late<DeserializerDescriptor> =
    rt::Late::zeroed();

pub static PRIVATE_PROPERTY_DESCRIPTOR_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl PrivatePropertyDescriptor {
    pub unsafe fn append_serialized(&self, bytes: Ptr<vector<u8, allocator<u8>>>) {
        rt::local!(serializer = ContainerSerializer::construct(bytes, encode_indefinite_length_map_start()));
        v8_crdtp_serialize_field!(Ptr::new(rt::literal(b"name\0")), self.m_name.p(), serializer);
        v8_crdtp_serialize_field!(
            Ptr::new(rt::literal(b"value\0")),
            self.m_value,
            serializer,
            protocol_core::ProtocolTypeTraits<RemoteObject>
        );
        serializer.add_field_unique_ptr::<_, protocol_core::ProtocolTypeTraits<RemoteObject>>(
            make_span::<4>(Ptr::new(rt::literal(b"get\0"))),
            self.m_get,
        );
        serializer.add_field_unique_ptr::<_, protocol_core::ProtocolTypeTraits<RemoteObject>>(
            make_span::<4>(Ptr::new(rt::literal(b"set\0"))),
            self.m_set,
        );
        serializer.encode_stop();
    }
}

rt::forward!(PrivatePropertyDescriptor as AppendSerialized: append_serialized(&self, bytes: Ptr<vector<u8, allocator<u8>>>) = Self::append_serialized);

impl CallArgument {
    pub unsafe fn deserializer_descriptor() -> Ptr<DeserializerDescriptor> {
        if CALL_ARGUMENT_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.begin() {
            CALL_ARGUMENT_DESERIALIZER_DESCRIPTOR_S_DESC.start().construct(
                CALL_ARGUMENT_DESERIALIZER_DESCRIPTOR_FIELDS.p().cast(),
                rt::len(CALL_ARGUMENT_DESERIALIZER_DESCRIPTOR_FIELDS.p()),
            );
            CALL_ARGUMENT_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.end();
        }
        CALL_ARGUMENT_DESERIALIZER_DESCRIPTOR_S_DESC.p()
    }
}

rt::forward!(CallArgument as DeserializerDescriptor_2: deserializer_descriptor() -> Ptr<DeserializerDescriptor> = Self::deserializer_descriptor);

pub static CALL_ARGUMENT_DESERIALIZER_DESCRIPTOR_FIELDS: rt::Const<[DeserializerDescriptorField; 3]> =
    rt::Const::new([
        DeserializerDescriptorField {
            name: span::<i8> { __data: Ptr::new(c"objectId".as_ptr()), __size: 8 },
            is_optional: true,
            deserializer: Some(CallArgumentDeserializerDescriptorClosure::__invoke_plain),
        },
        DeserializerDescriptorField {
            name: span::<i8> { __data: Ptr::new(c"unserializableValue".as_ptr()), __size: 19 },
            is_optional: true,
            deserializer: Some(CallArgumentDeserializerDescriptorClosure_2::__invoke_plain),
        },
        DeserializerDescriptorField {
            name: span::<i8> { __data: Ptr::new(c"value".as_ptr()), __size: 5 },
            is_optional: true,
            deserializer: Some(CallArgumentDeserializerDescriptorClosure_3::__invoke_plain),
        },
    ]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallArgumentDeserializerDescriptorClosure {
    pub _empty: u8,
}

impl CallArgumentDeserializerDescriptorClosure {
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
            __obj.cast::<CallArgument>().m_object_id.p(),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallArgumentDeserializerDescriptorClosure_2 {
    pub _empty: u8,
}

impl CallArgumentDeserializerDescriptorClosure_2 {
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
            __obj.cast::<CallArgument>().m_unserializable_value.p(),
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
    pub unsafe fn __invoke(__state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        rt::zeroed!(Self).call(__state, __obj)
    }

    pub unsafe fn __invoke_plain(p0: *mut DeserializerState, p1: *mut rt::c_void) -> bool {
        Self::__invoke(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn call(&self, __state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        ProtocolTypeTraitsValue::deserialize(__state, __obj.cast::<CallArgument>().m_value.p())
    }
}

pub static CALL_ARGUMENT_DESERIALIZER_DESCRIPTOR_S_DESC: rt::Late<DeserializerDescriptor> = rt::Late::zeroed();

pub static CALL_ARGUMENT_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl CallArgument {
    pub unsafe fn append_serialized(&self, bytes: Ptr<vector<u8, allocator<u8>>>) {
        rt::local!(serializer = ContainerSerializer::construct(bytes, encode_indefinite_length_map_start()));
        v8_crdtp_serialize_field!(
            Ptr::new(rt::literal(b"value\0")),
            self.m_value,
            serializer,
            ProtocolTypeTraits<Value>
        );
        serializer.add_field_optional::<_, ProtocolTypeTraitsString16>(
            make_span::<20>(Ptr::new(rt::literal(b"unserializableValue\0"))),
            self.m_unserializable_value.p(),
        );
        serializer.add_field_optional::<_, ProtocolTypeTraitsString16>(
            make_span::<9>(Ptr::new(rt::literal(b"objectId\0"))),
            self.m_object_id.p(),
        );
        serializer.encode_stop();
    }
}

impl ExecutionContextDescription {
    pub unsafe fn deserializer_descriptor() -> Ptr<DeserializerDescriptor> {
        if EXECUTION_CONTEXT_DESCRIPTION_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.begin() {
            EXECUTION_CONTEXT_DESCRIPTION_DESERIALIZER_DESCRIPTOR_S_DESC.start().construct(
                EXECUTION_CONTEXT_DESCRIPTION_DESERIALIZER_DESCRIPTOR_FIELDS.p().cast(),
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
            name: span::<i8> { __data: Ptr::new(c"auxData".as_ptr()), __size: 7 },
            is_optional: true,
            deserializer: Some(ExecutionContextDescriptionDeserializerDescriptorClosure::__invoke_plain),
        },
        DeserializerDescriptorField {
            name: span::<i8> { __data: Ptr::new(c"id".as_ptr()), __size: 2 },
            is_optional: false,
            deserializer: Some(ExecutionContextDescriptionDeserializerDescriptorClosure_2::__invoke_plain),
        },
        DeserializerDescriptorField {
            name: span::<i8> { __data: Ptr::new(c"name".as_ptr()), __size: 4 },
            is_optional: false,
            deserializer: Some(ExecutionContextDescriptionDeserializerDescriptorClosure_3::__invoke_plain),
        },
        DeserializerDescriptorField {
            name: span::<i8> { __data: Ptr::new(c"origin".as_ptr()), __size: 6 },
            is_optional: false,
            deserializer: Some(ExecutionContextDescriptionDeserializerDescriptorClosure_4::__invoke_plain),
        },
        DeserializerDescriptorField {
            name: span::<i8> { __data: Ptr::new(c"uniqueId".as_ptr()), __size: 8 },
            is_optional: false,
            deserializer: Some(ExecutionContextDescriptionDeserializerDescriptorClosure_5::__invoke_plain),
        },
    ]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExecutionContextDescriptionDeserializerDescriptorClosure {
    pub _empty: u8,
}

impl ExecutionContextDescriptionDeserializerDescriptorClosure {
    #[inline]
    pub unsafe fn __invoke(__state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        rt::zeroed!(Self).call(__state, __obj)
    }

    pub unsafe fn __invoke_plain(p0: *mut DeserializerState, p1: *mut rt::c_void) -> bool {
        Self::__invoke(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn call(&self, __state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        ProtocolTypeTraitsDictionaryValue::deserialize(
            __state,
            __obj.cast::<ExecutionContextDescription>().m_aux_data.p(),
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
    pub unsafe fn __invoke(__state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        rt::zeroed!(Self).call(__state, __obj)
    }

    pub unsafe fn __invoke_plain(p0: *mut DeserializerState, p1: *mut rt::c_void) -> bool {
        Self::__invoke(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn call(&self, __state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        ProtocolTypeTraitsI32::deserialize(__state, __obj.cast::<ExecutionContextDescription>().m_id.p())
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExecutionContextDescriptionDeserializerDescriptorClosure_3 {
    pub _empty: u8,
}

impl ExecutionContextDescriptionDeserializerDescriptorClosure_3 {
    #[inline]
    pub unsafe fn __invoke(__state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        rt::zeroed!(Self).call(__state, __obj)
    }

    pub unsafe fn __invoke_plain(p0: *mut DeserializerState, p1: *mut rt::c_void) -> bool {
        Self::__invoke(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn call(&self, __state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        ProtocolTypeTraitsString16::deserialize(__state, __obj.cast::<ExecutionContextDescription>().m_name.p())
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExecutionContextDescriptionDeserializerDescriptorClosure_4 {
    pub _empty: u8,
}

impl ExecutionContextDescriptionDeserializerDescriptorClosure_4 {
    #[inline]
    pub unsafe fn __invoke(__state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        rt::zeroed!(Self).call(__state, __obj)
    }

    pub unsafe fn __invoke_plain(p0: *mut DeserializerState, p1: *mut rt::c_void) -> bool {
        Self::__invoke(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn call(&self, __state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        ProtocolTypeTraitsString16::deserialize(__state, __obj.cast::<ExecutionContextDescription>().m_origin.p())
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExecutionContextDescriptionDeserializerDescriptorClosure_5 {
    pub _empty: u8,
}

impl ExecutionContextDescriptionDeserializerDescriptorClosure_5 {
    #[inline]
    pub unsafe fn __invoke(__state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        rt::zeroed!(Self).call(__state, __obj)
    }

    pub unsafe fn __invoke_plain(p0: *mut DeserializerState, p1: *mut rt::c_void) -> bool {
        Self::__invoke(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn call(&self, __state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        ProtocolTypeTraitsString16::deserialize(__state, __obj.cast::<ExecutionContextDescription>().m_unique_id.p())
    }
}

pub static EXECUTION_CONTEXT_DESCRIPTION_DESERIALIZER_DESCRIPTOR_S_DESC: rt::Late<DeserializerDescriptor> =
    rt::Late::zeroed();

pub static EXECUTION_CONTEXT_DESCRIPTION_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl ExecutionContextDescription {
    pub unsafe fn append_serialized(&self, bytes: Ptr<vector<u8, allocator<u8>>>) {
        rt::local!(serializer = ContainerSerializer::construct(bytes, encode_indefinite_length_map_start()));
        serializer
            .add_field_2::<_, ProtocolTypeTraitsI32>(make_span::<3>(Ptr::new(rt::literal(b"id\0"))), self.m_id.p());
        serializer.add_field::<_, ProtocolTypeTraitsString16>(
            make_span::<7>(Ptr::new(rt::literal(b"origin\0"))),
            self.m_origin.p(),
        );
        v8_crdtp_serialize_field!(Ptr::new(rt::literal(b"name\0")), self.m_name.p(), serializer);
        serializer.add_field::<_, ProtocolTypeTraitsString16>(
            make_span::<9>(Ptr::new(rt::literal(b"uniqueId\0"))),
            self.m_unique_id.p(),
        );
        serializer.add_field_unique_ptr_dictionary_value(
            make_span::<8>(Ptr::new(rt::literal(b"auxData\0"))),
            self.m_aux_data,
        );
        serializer.encode_stop();
    }
}

rt::forward!(ExecutionContextDescription as AppendSerialized: append_serialized(&self, bytes: Ptr<vector<u8, allocator<u8>>>) = Self::append_serialized);

impl ExceptionDetails {
    pub unsafe fn deserializer_descriptor() -> Ptr<DeserializerDescriptor> {
        if EXCEPTION_DETAILS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.begin() {
            EXCEPTION_DETAILS_DESERIALIZER_DESCRIPTOR_S_DESC.start().construct(
                EXCEPTION_DETAILS_DESERIALIZER_DESCRIPTOR_FIELDS.p().cast(),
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
            name: span::<i8> { __data: Ptr::new(c"columnNumber".as_ptr()), __size: 12 },
            is_optional: false,
            deserializer: Some(ExceptionDetailsDeserializerDescriptorClosure::__invoke_plain),
        },
        DeserializerDescriptorField {
            name: span::<i8> { __data: Ptr::new(c"exception".as_ptr()), __size: 9 },
            is_optional: true,
            deserializer: Some(ExceptionDetailsDeserializerDescriptorClosure_2::__invoke_plain),
        },
        DeserializerDescriptorField {
            name: span::<i8> { __data: Ptr::new(c"exceptionId".as_ptr()), __size: 11 },
            is_optional: false,
            deserializer: Some(ExceptionDetailsDeserializerDescriptorClosure_3::__invoke_plain),
        },
        DeserializerDescriptorField {
            name: span::<i8> { __data: Ptr::new(c"exceptionMetaData".as_ptr()), __size: 17 },
            is_optional: true,
            deserializer: Some(ExceptionDetailsDeserializerDescriptorClosure_4::__invoke_plain),
        },
        DeserializerDescriptorField {
            name: span::<i8> { __data: Ptr::new(c"executionContextId".as_ptr()), __size: 18 },
            is_optional: true,
            deserializer: Some(ExceptionDetailsDeserializerDescriptorClosure_5::__invoke_plain),
        },
        DeserializerDescriptorField {
            name: span::<i8> { __data: Ptr::new(c"lineNumber".as_ptr()), __size: 10 },
            is_optional: false,
            deserializer: Some(ExceptionDetailsDeserializerDescriptorClosure_6::__invoke_plain),
        },
        DeserializerDescriptorField {
            name: span::<i8> { __data: Ptr::new(c"scriptId".as_ptr()), __size: 8 },
            is_optional: true,
            deserializer: Some(ExceptionDetailsDeserializerDescriptorClosure_7::__invoke_plain),
        },
        DeserializerDescriptorField {
            name: span::<i8> { __data: Ptr::new(c"stackTrace".as_ptr()), __size: 10 },
            is_optional: true,
            deserializer: Some(ExceptionDetailsDeserializerDescriptorClosure_8::__invoke_plain),
        },
        DeserializerDescriptorField {
            name: span::<i8> { __data: Ptr::new(c"text".as_ptr()), __size: 4 },
            is_optional: false,
            deserializer: Some(ExceptionDetailsDeserializerDescriptorClosure_9::__invoke_plain),
        },
        DeserializerDescriptorField {
            name: span::<i8> { __data: Ptr::new(c"url".as_ptr()), __size: 3 },
            is_optional: true,
            deserializer: Some(ExceptionDetailsDeserializerDescriptorClosure_10::__invoke_plain),
        },
    ]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExceptionDetailsDeserializerDescriptorClosure {
    pub _empty: u8,
}

impl ExceptionDetailsDeserializerDescriptorClosure {
    #[inline]
    pub unsafe fn __invoke(__state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        rt::zeroed!(Self).call(__state, __obj)
    }

    pub unsafe fn __invoke_plain(p0: *mut DeserializerState, p1: *mut rt::c_void) -> bool {
        Self::__invoke(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn call(&self, __state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        ProtocolTypeTraitsI32::deserialize(__state, __obj.cast::<ExceptionDetails>().m_column_number.p())
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExceptionDetailsDeserializerDescriptorClosure_2 {
    pub _empty: u8,
}

impl ExceptionDetailsDeserializerDescriptorClosure_2 {
    #[inline]
    pub unsafe fn __invoke(__state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        rt::zeroed!(Self).call(__state, __obj)
    }

    pub unsafe fn __invoke_plain(p0: *mut DeserializerState, p1: *mut rt::c_void) -> bool {
        Self::__invoke(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn call(&self, __state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        ProtocolTypeTraitsUniquePtr::<unique_ptr<RemoteObject, default_delete<RemoteObject>>>::deserialize(
            __state,
            __obj.cast::<ExceptionDetails>().m_exception.p(),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExceptionDetailsDeserializerDescriptorClosure_3 {
    pub _empty: u8,
}

impl ExceptionDetailsDeserializerDescriptorClosure_3 {
    #[inline]
    pub unsafe fn __invoke(__state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        rt::zeroed!(Self).call(__state, __obj)
    }

    pub unsafe fn __invoke_plain(p0: *mut DeserializerState, p1: *mut rt::c_void) -> bool {
        Self::__invoke(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn call(&self, __state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        ProtocolTypeTraitsI32::deserialize(__state, __obj.cast::<ExceptionDetails>().m_exception_id.p())
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExceptionDetailsDeserializerDescriptorClosure_4 {
    pub _empty: u8,
}

impl ExceptionDetailsDeserializerDescriptorClosure_4 {
    #[inline]
    pub unsafe fn __invoke(__state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        rt::zeroed!(Self).call(__state, __obj)
    }

    pub unsafe fn __invoke_plain(p0: *mut DeserializerState, p1: *mut rt::c_void) -> bool {
        Self::__invoke(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn call(&self, __state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        ProtocolTypeTraitsDictionaryValue::deserialize(
            __state,
            __obj.cast::<ExceptionDetails>().m_exception_meta_data.p(),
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
    pub unsafe fn __invoke(__state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        rt::zeroed!(Self).call(__state, __obj)
    }

    pub unsafe fn __invoke_plain(p0: *mut DeserializerState, p1: *mut rt::c_void) -> bool {
        Self::__invoke(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn call(&self, __state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        ProtocolTypeTraitsOptional::<optional_2<i32>>::deserialize(
            __state,
            __obj.cast::<ExceptionDetails>().m_execution_context_id.p(),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExceptionDetailsDeserializerDescriptorClosure_6 {
    pub _empty: u8,
}

impl ExceptionDetailsDeserializerDescriptorClosure_6 {
    #[inline]
    pub unsafe fn __invoke(__state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        rt::zeroed!(Self).call(__state, __obj)
    }

    pub unsafe fn __invoke_plain(p0: *mut DeserializerState, p1: *mut rt::c_void) -> bool {
        Self::__invoke(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn call(&self, __state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        ProtocolTypeTraitsI32::deserialize(__state, __obj.cast::<ExceptionDetails>().m_line_number.p())
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExceptionDetailsDeserializerDescriptorClosure_7 {
    pub _empty: u8,
}

impl ExceptionDetailsDeserializerDescriptorClosure_7 {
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
            __obj.cast::<ExceptionDetails>().m_script_id.p(),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExceptionDetailsDeserializerDescriptorClosure_8 {
    pub _empty: u8,
}

impl ExceptionDetailsDeserializerDescriptorClosure_8 {
    #[inline]
    pub unsafe fn __invoke(__state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        rt::zeroed!(Self).call(__state, __obj)
    }

    pub unsafe fn __invoke_plain(p0: *mut DeserializerState, p1: *mut rt::c_void) -> bool {
        Self::__invoke(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn call(&self, __state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        ProtocolTypeTraitsUniquePtr::<unique_ptr<StackTrace, default_delete<StackTrace>>>::deserialize(
            __state,
            __obj.cast::<ExceptionDetails>().m_stack_trace.p(),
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
    pub unsafe fn __invoke(__state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        rt::zeroed!(Self).call(__state, __obj)
    }

    pub unsafe fn __invoke_plain(p0: *mut DeserializerState, p1: *mut rt::c_void) -> bool {
        Self::__invoke(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn call(&self, __state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        ProtocolTypeTraitsString16::deserialize(__state, __obj.cast::<ExceptionDetails>().m_text.p())
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExceptionDetailsDeserializerDescriptorClosure_10 {
    pub _empty: u8,
}

impl ExceptionDetailsDeserializerDescriptorClosure_10 {
    #[inline]
    pub unsafe fn __invoke(__state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        rt::zeroed!(Self).call(__state, __obj)
    }

    pub unsafe fn __invoke_plain(p0: *mut DeserializerState, p1: *mut rt::c_void) -> bool {
        Self::__invoke(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn call(&self, __state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        ProtocolTypeTraitsOptional::<OptionalString16>::deserialize(__state, __obj.cast::<ExceptionDetails>().m_url.p())
    }
}

pub static EXCEPTION_DETAILS_DESERIALIZER_DESCRIPTOR_S_DESC: rt::Late<DeserializerDescriptor> = rt::Late::zeroed();

pub static EXCEPTION_DETAILS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl ExceptionDetails {
    pub unsafe fn append_serialized(&self, bytes: Ptr<vector<u8, allocator<u8>>>) {
        rt::local!(serializer = ContainerSerializer::construct(bytes, encode_indefinite_length_map_start()));
        serializer.add_field_2::<_, ProtocolTypeTraitsI32>(
            make_span::<12>(Ptr::new(rt::literal(b"exceptionId\0"))),
            self.m_exception_id.p(),
        );
        v8_crdtp_serialize_field!(Ptr::new(rt::literal(b"text\0")), self.m_text.p(), serializer);
        serializer.add_field_2::<_, ProtocolTypeTraitsI32>(
            make_span::<11>(Ptr::new(rt::literal(b"lineNumber\0"))),
            self.m_line_number.p(),
        );
        serializer.add_field_2::<_, ProtocolTypeTraitsI32>(
            make_span::<13>(Ptr::new(rt::literal(b"columnNumber\0"))),
            self.m_column_number.p(),
        );
        serializer.add_field_optional::<_, ProtocolTypeTraitsString16>(
            make_span::<9>(Ptr::new(rt::literal(b"scriptId\0"))),
            self.m_script_id.p(),
        );
        serializer.add_field_optional::<_, ProtocolTypeTraitsString16>(
            make_span::<4>(Ptr::new(rt::literal(b"url\0"))),
            self.m_url.p(),
        );
        serializer.add_field_unique_ptr::<_, protocol_core::ProtocolTypeTraits<StackTrace>>(
            make_span::<11>(Ptr::new(rt::literal(b"stackTrace\0"))),
            self.m_stack_trace,
        );
        serializer.add_field_unique_ptr::<_, protocol_core::ProtocolTypeTraits<RemoteObject>>(
            make_span::<10>(Ptr::new(rt::literal(b"exception\0"))),
            self.m_exception,
        );
        serializer.add_field_optional_2::<_, ProtocolTypeTraitsI32>(
            make_span::<19>(Ptr::new(rt::literal(b"executionContextId\0"))),
            self.m_execution_context_id.p(),
        );
        serializer.add_field_unique_ptr_dictionary_value(
            make_span::<18>(Ptr::new(rt::literal(b"exceptionMetaData\0"))),
            self.m_exception_meta_data,
        );
        serializer.encode_stop();
    }
}

rt::forward!(ExceptionDetails as AppendSerialized: append_serialized(&self, bytes: Ptr<vector<u8, allocator<u8>>>) = Self::append_serialized);

impl CallFrame {
    pub unsafe fn deserializer_descriptor() -> Ptr<DeserializerDescriptor> {
        if CALL_FRAME_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.begin() {
            CALL_FRAME_DESERIALIZER_DESCRIPTOR_S_DESC.start().construct(
                CALL_FRAME_DESERIALIZER_DESCRIPTOR_FIELDS.p().cast(),
                rt::len(CALL_FRAME_DESERIALIZER_DESCRIPTOR_FIELDS.p()),
            );
            CALL_FRAME_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.end();
        }
        CALL_FRAME_DESERIALIZER_DESCRIPTOR_S_DESC.p()
    }
}

rt::forward!(CallFrame as DeserializerDescriptor_2: deserializer_descriptor() -> Ptr<DeserializerDescriptor> = Self::deserializer_descriptor);

pub static CALL_FRAME_DESERIALIZER_DESCRIPTOR_FIELDS: rt::Const<[DeserializerDescriptorField; 5]> = rt::Const::new([
    DeserializerDescriptorField {
        name: span::<i8> { __data: Ptr::new(c"columnNumber".as_ptr()), __size: 12 },
        is_optional: false,
        deserializer: Some(CallFrameDeserializerDescriptorClosure::__invoke_plain),
    },
    DeserializerDescriptorField {
        name: span::<i8> { __data: Ptr::new(c"functionName".as_ptr()), __size: 12 },
        is_optional: false,
        deserializer: Some(CallFrameDeserializerDescriptorClosure_2::__invoke_plain),
    },
    DeserializerDescriptorField {
        name: span::<i8> { __data: Ptr::new(c"lineNumber".as_ptr()), __size: 10 },
        is_optional: false,
        deserializer: Some(CallFrameDeserializerDescriptorClosure_3::__invoke_plain),
    },
    DeserializerDescriptorField {
        name: span::<i8> { __data: Ptr::new(c"scriptId".as_ptr()), __size: 8 },
        is_optional: false,
        deserializer: Some(CallFrameDeserializerDescriptorClosure_4::__invoke_plain),
    },
    DeserializerDescriptorField {
        name: span::<i8> { __data: Ptr::new(c"url".as_ptr()), __size: 3 },
        is_optional: false,
        deserializer: Some(CallFrameDeserializerDescriptorClosure_5::__invoke_plain),
    },
]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallFrameDeserializerDescriptorClosure {
    pub _empty: u8,
}

impl CallFrameDeserializerDescriptorClosure {
    #[inline]
    pub unsafe fn __invoke(__state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        rt::zeroed!(Self).call(__state, __obj)
    }

    pub unsafe fn __invoke_plain(p0: *mut DeserializerState, p1: *mut rt::c_void) -> bool {
        Self::__invoke(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn call(&self, __state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        ProtocolTypeTraitsI32::deserialize(__state, __obj.cast::<CallFrame>().m_column_number.p())
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallFrameDeserializerDescriptorClosure_2 {
    pub _empty: u8,
}

impl CallFrameDeserializerDescriptorClosure_2 {
    #[inline]
    pub unsafe fn __invoke(__state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        rt::zeroed!(Self).call(__state, __obj)
    }

    pub unsafe fn __invoke_plain(p0: *mut DeserializerState, p1: *mut rt::c_void) -> bool {
        Self::__invoke(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn call(&self, __state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        ProtocolTypeTraitsString16::deserialize(__state, __obj.cast::<CallFrame>().m_function_name.p())
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallFrameDeserializerDescriptorClosure_3 {
    pub _empty: u8,
}

impl CallFrameDeserializerDescriptorClosure_3 {
    #[inline]
    pub unsafe fn __invoke(__state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        rt::zeroed!(Self).call(__state, __obj)
    }

    pub unsafe fn __invoke_plain(p0: *mut DeserializerState, p1: *mut rt::c_void) -> bool {
        Self::__invoke(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn call(&self, __state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        ProtocolTypeTraitsI32::deserialize(__state, __obj.cast::<CallFrame>().m_line_number.p())
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallFrameDeserializerDescriptorClosure_4 {
    pub _empty: u8,
}

impl CallFrameDeserializerDescriptorClosure_4 {
    #[inline]
    pub unsafe fn __invoke(__state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        rt::zeroed!(Self).call(__state, __obj)
    }

    pub unsafe fn __invoke_plain(p0: *mut DeserializerState, p1: *mut rt::c_void) -> bool {
        Self::__invoke(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn call(&self, __state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        ProtocolTypeTraitsString16::deserialize(__state, __obj.cast::<CallFrame>().m_script_id.p())
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallFrameDeserializerDescriptorClosure_5 {
    pub _empty: u8,
}

impl CallFrameDeserializerDescriptorClosure_5 {
    #[inline]
    pub unsafe fn __invoke(__state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        rt::zeroed!(Self).call(__state, __obj)
    }

    pub unsafe fn __invoke_plain(p0: *mut DeserializerState, p1: *mut rt::c_void) -> bool {
        Self::__invoke(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn call(&self, __state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        ProtocolTypeTraitsString16::deserialize(__state, __obj.cast::<CallFrame>().m_url.p())
    }
}

pub static CALL_FRAME_DESERIALIZER_DESCRIPTOR_S_DESC: rt::Late<DeserializerDescriptor> = rt::Late::zeroed();

pub static CALL_FRAME_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl CallFrame {
    pub unsafe fn append_serialized(&self, bytes: Ptr<vector<u8, allocator<u8>>>) {
        rt::local!(serializer = ContainerSerializer::construct(bytes, encode_indefinite_length_map_start()));
        serializer.add_field::<_, ProtocolTypeTraitsString16>(
            make_span::<13>(Ptr::new(rt::literal(b"functionName\0"))),
            self.m_function_name.p(),
        );
        serializer.add_field::<_, ProtocolTypeTraitsString16>(
            make_span::<9>(Ptr::new(rt::literal(b"scriptId\0"))),
            self.m_script_id.p(),
        );
        serializer.add_field::<_, ProtocolTypeTraitsString16>(
            make_span::<4>(Ptr::new(rt::literal(b"url\0"))),
            self.m_url.p(),
        );
        serializer.add_field_2::<_, ProtocolTypeTraitsI32>(
            make_span::<11>(Ptr::new(rt::literal(b"lineNumber\0"))),
            self.m_line_number.p(),
        );
        serializer.add_field_2::<_, ProtocolTypeTraitsI32>(
            make_span::<13>(Ptr::new(rt::literal(b"columnNumber\0"))),
            self.m_column_number.p(),
        );
        serializer.encode_stop();
    }
}

rt::forward!(CallFrame as AppendSerialized: append_serialized(&self, bytes: Ptr<vector<u8, allocator<u8>>>) = Self::append_serialized);

impl StackTrace {
    pub unsafe fn deserializer_descriptor() -> Ptr<DeserializerDescriptor> {
        if STACK_TRACE_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.begin() {
            STACK_TRACE_DESERIALIZER_DESCRIPTOR_S_DESC.start().construct(
                STACK_TRACE_DESERIALIZER_DESCRIPTOR_FIELDS.p().cast(),
                rt::len(STACK_TRACE_DESERIALIZER_DESCRIPTOR_FIELDS.p()),
            );
            STACK_TRACE_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.end();
        }
        STACK_TRACE_DESERIALIZER_DESCRIPTOR_S_DESC.p()
    }
}

rt::forward!(StackTrace as DeserializerDescriptor_2: deserializer_descriptor() -> Ptr<DeserializerDescriptor> = Self::deserializer_descriptor);

pub static STACK_TRACE_DESERIALIZER_DESCRIPTOR_FIELDS: rt::Const<[DeserializerDescriptorField; 4]> = rt::Const::new([
    DeserializerDescriptorField {
        name: span::<i8> { __data: Ptr::new(c"callFrames".as_ptr()), __size: 10 },
        is_optional: false,
        deserializer: Some(StackTraceDeserializerDescriptorClosure::__invoke_plain),
    },
    DeserializerDescriptorField {
        name: span::<i8> { __data: Ptr::new(c"description".as_ptr()), __size: 11 },
        is_optional: true,
        deserializer: Some(StackTraceDeserializerDescriptorClosure_2::__invoke_plain),
    },
    DeserializerDescriptorField {
        name: span::<i8> { __data: Ptr::new(c"parent".as_ptr()), __size: 6 },
        is_optional: true,
        deserializer: Some(StackTraceDeserializerDescriptorClosure_3::__invoke_plain),
    },
    DeserializerDescriptorField {
        name: span::<i8> { __data: Ptr::new(c"parentId".as_ptr()), __size: 8 },
        is_optional: true,
        deserializer: Some(StackTraceDeserializerDescriptorClosure_4::__invoke_plain),
    },
]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StackTraceDeserializerDescriptorClosure {
    pub _empty: u8,
}

impl StackTraceDeserializerDescriptorClosure {
    #[inline]
    pub unsafe fn __invoke(__state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        rt::zeroed!(Self).call(__state, __obj)
    }

    pub unsafe fn __invoke_plain(p0: *mut DeserializerState, p1: *mut rt::c_void) -> bool {
        Self::__invoke(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn call(&self, __state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        ProtocolTypeTraitsUniquePtrVectorUniquePtr::<unique_ptr<VectorCallFrame_2, default_delete<VectorCallFrame_2>>>::deserialize(__state, __obj.cast::<StackTrace>().m_call_frames.p())
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StackTraceDeserializerDescriptorClosure_2 {
    pub _empty: u8,
}

impl StackTraceDeserializerDescriptorClosure_2 {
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
            __obj.cast::<StackTrace>().m_description.p(),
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
    pub unsafe fn __invoke(__state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        rt::zeroed!(Self).call(__state, __obj)
    }

    pub unsafe fn __invoke_plain(p0: *mut DeserializerState, p1: *mut rt::c_void) -> bool {
        Self::__invoke(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn call(&self, __state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        ProtocolTypeTraitsUniquePtr::<unique_ptr<StackTrace, default_delete<StackTrace>>>::deserialize(
            __state,
            __obj.cast::<StackTrace>().m_parent.p(),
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
    pub unsafe fn __invoke(__state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        rt::zeroed!(Self).call(__state, __obj)
    }

    pub unsafe fn __invoke_plain(p0: *mut DeserializerState, p1: *mut rt::c_void) -> bool {
        Self::__invoke(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn call(&self, __state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        ProtocolTypeTraitsUniquePtr::<unique_ptr<StackTraceId, default_delete<StackTraceId>>>::deserialize(
            __state,
            __obj.cast::<StackTrace>().m_parent_id.p(),
        )
    }
}

pub static STACK_TRACE_DESERIALIZER_DESCRIPTOR_S_DESC: rt::Late<DeserializerDescriptor> = rt::Late::zeroed();

pub static STACK_TRACE_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl StackTrace {
    pub unsafe fn append_serialized(&self, bytes: Ptr<vector<u8, allocator<u8>>>) {
        rt::local!(serializer = ContainerSerializer::construct(bytes, encode_indefinite_length_map_start()));
        serializer.add_field_optional::<_, ProtocolTypeTraitsString16>(
            make_span::<12>(Ptr::new(rt::literal(b"description\0"))),
            self.m_description.p(),
        );
        serializer.add_field_unique_ptr::<_, ProtocolTypeTraitsVector<VectorCallFrame_2>>(
            make_span::<11>(Ptr::new(rt::literal(b"callFrames\0"))),
            self.m_call_frames,
        );
        serializer.add_field_unique_ptr::<_, protocol_core::ProtocolTypeTraits<Self>>(
            make_span::<7>(Ptr::new(rt::literal(b"parent\0"))),
            self.m_parent,
        );
        serializer.add_field_unique_ptr::<_, protocol_core::ProtocolTypeTraits<StackTraceId>>(
            make_span::<9>(Ptr::new(rt::literal(b"parentId\0"))),
            self.m_parent_id,
        );
        serializer.encode_stop();
    }
}

rt::forward!(StackTrace as AppendSerialized: append_serialized(&self, bytes: Ptr<vector<u8, allocator<u8>>>) = Self::append_serialized);

impl Runtime::StackTrace {
    pub unsafe fn from_binary(data: Ptr<u8>, length: usize) -> unique_ptr<Self, default_delete<Self>> {
        unique_ptr::from_unique_ptr_2::<_, ProtocolObject<StackTrace>>(Ptr::to(
            &mut rt::scoped(DeserializableProtocolObject::<StackTrace>::from_binary(data, length)).0,
        ))
    }
}

impl StackTraceId {
    pub unsafe fn deserializer_descriptor() -> Ptr<DeserializerDescriptor> {
        if STACK_TRACE_ID_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.begin() {
            STACK_TRACE_ID_DESERIALIZER_DESCRIPTOR_S_DESC.start().construct(
                STACK_TRACE_ID_DESERIALIZER_DESCRIPTOR_FIELDS.p().cast(),
                rt::len(STACK_TRACE_ID_DESERIALIZER_DESCRIPTOR_FIELDS.p()),
            );
            STACK_TRACE_ID_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.end();
        }
        STACK_TRACE_ID_DESERIALIZER_DESCRIPTOR_S_DESC.p()
    }
}

rt::forward!(StackTraceId as DeserializerDescriptor_2: deserializer_descriptor() -> Ptr<DeserializerDescriptor> = Self::deserializer_descriptor);

pub static STACK_TRACE_ID_DESERIALIZER_DESCRIPTOR_FIELDS: rt::Const<[DeserializerDescriptorField; 2]> =
    rt::Const::new([
        DeserializerDescriptorField {
            name: span::<i8> { __data: Ptr::new(c"debuggerId".as_ptr()), __size: 10 },
            is_optional: true,
            deserializer: Some(StackTraceIdDeserializerDescriptorClosure::__invoke_plain),
        },
        DeserializerDescriptorField {
            name: span::<i8> { __data: Ptr::new(c"id".as_ptr()), __size: 2 },
            is_optional: false,
            deserializer: Some(StackTraceIdDeserializerDescriptorClosure_2::__invoke_plain),
        },
    ]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StackTraceIdDeserializerDescriptorClosure {
    pub _empty: u8,
}

impl StackTraceIdDeserializerDescriptorClosure {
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
            __obj.cast::<StackTraceId>().m_debugger_id.p(),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StackTraceIdDeserializerDescriptorClosure_2 {
    pub _empty: u8,
}

impl StackTraceIdDeserializerDescriptorClosure_2 {
    #[inline]
    pub unsafe fn __invoke(__state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        rt::zeroed!(Self).call(__state, __obj)
    }

    pub unsafe fn __invoke_plain(p0: *mut DeserializerState, p1: *mut rt::c_void) -> bool {
        Self::__invoke(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn call(&self, __state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        ProtocolTypeTraitsString16::deserialize(__state, __obj.cast::<StackTraceId>().m_id.p())
    }
}

pub static STACK_TRACE_ID_DESERIALIZER_DESCRIPTOR_S_DESC: rt::Late<DeserializerDescriptor> = rt::Late::zeroed();

pub static STACK_TRACE_ID_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl StackTraceId {
    pub unsafe fn append_serialized(&self, bytes: Ptr<vector<u8, allocator<u8>>>) {
        rt::local!(serializer = ContainerSerializer::construct(bytes, encode_indefinite_length_map_start()));
        serializer
            .add_field::<_, ProtocolTypeTraitsString16>(make_span::<3>(Ptr::new(rt::literal(b"id\0"))), self.m_id.p());
        serializer.add_field_optional::<_, ProtocolTypeTraitsString16>(
            make_span::<11>(Ptr::new(rt::literal(b"debuggerId\0"))),
            self.m_debugger_id.p(),
        );
        serializer.encode_stop();
    }
}

rt::forward!(StackTraceId as AppendSerialized: append_serialized(&self, bytes: Ptr<vector<u8, allocator<u8>>>) = Self::append_serialized);

impl Runtime::StackTraceId {
    pub unsafe fn from_binary(data: Ptr<u8>, length: usize) -> unique_ptr<Self, default_delete<Self>> {
        unique_ptr::from_unique_ptr_2::<_, ProtocolObject<StackTraceId>>(Ptr::to(
            &mut rt::scoped(DeserializableProtocolObject::<StackTraceId>::from_binary(data, length)).0,
        ))
    }
}

// ------------- Enum values from params.

pub static LOG: rt::Global<Ptr<i8>> = rt::Global::new(Ptr::new(c"log".as_ptr()));

pub static DEBUG: rt::Global<Ptr<i8>> = rt::Global::new(Ptr::new(c"debug".as_ptr()));

pub static INFO: rt::Global<Ptr<i8>> = rt::Global::new(Ptr::new(c"info".as_ptr()));

pub static ERROR: rt::Global<Ptr<i8>> = rt::Global::new(Ptr::new(c"error".as_ptr()));

pub static WARNING: rt::Global<Ptr<i8>> = rt::Global::new(Ptr::new(c"warning".as_ptr()));

pub static DIR: rt::Global<Ptr<i8>> = rt::Global::new(Ptr::new(c"dir".as_ptr()));

pub static DIRXML: rt::Global<Ptr<i8>> = rt::Global::new(Ptr::new(c"dirxml".as_ptr()));

pub static TABLE: rt::Global<Ptr<i8>> = rt::Global::new(Ptr::new(c"table".as_ptr()));

pub static TRACE: rt::Global<Ptr<i8>> = rt::Global::new(Ptr::new(c"trace".as_ptr()));

pub static CLEAR: rt::Global<Ptr<i8>> = rt::Global::new(Ptr::new(c"clear".as_ptr()));

pub static START_GROUP: rt::Global<Ptr<i8>> = rt::Global::new(Ptr::new(c"startGroup".as_ptr()));

pub static START_GROUP_COLLAPSED: rt::Global<Ptr<i8>> = rt::Global::new(Ptr::new(c"startGroupCollapsed".as_ptr()));

pub static END_GROUP: rt::Global<Ptr<i8>> = rt::Global::new(Ptr::new(c"endGroup".as_ptr()));

pub static ASSERT: rt::Global<Ptr<i8>> = rt::Global::new(Ptr::new(c"assert".as_ptr()));

pub static PROFILE: rt::Global<Ptr<i8>> = rt::Global::new(Ptr::new(c"profile".as_ptr()));

pub static PROFILE_END: rt::Global<Ptr<i8>> = rt::Global::new(Ptr::new(c"profileEnd".as_ptr()));

pub static COUNT: rt::Global<Ptr<i8>> = rt::Global::new(Ptr::new(c"count".as_ptr()));

pub static TIME_END: rt::Global<Ptr<i8>> = rt::Global::new(Ptr::new(c"timeEnd".as_ptr()));

impl Frontend {
    // ------------- Frontend notifications.

    pub unsafe fn binding_called(&self, name: Ptr<String16>, payload: Ptr<String16>, execution_context_id: i32) {
        if self.frontend_channel.is_null() {
            return;
        }
        rt::object!(serializer = ObjectSerializer::construct());
        serializer
            .add_field::<_, _, ProtocolTypeTraitsString16>(make_span::<5>(Ptr::new(rt::literal(b"name\0"))), name);
        serializer.add_field::<_, _, ProtocolTypeTraitsString16>(
            make_span::<8>(Ptr::new(rt::literal(b"payload\0"))),
            payload,
        );
        serializer.add_field_2::<_, ProtocolTypeTraitsI32>(
            make_span::<19>(Ptr::new(rt::literal(b"executionContextId\0"))),
            execution_context_id.p(),
        );
        self.frontend_channel
            .send_protocol_notification(create_notification(c"Runtime.bindingCalled".p(), serializer.finish()));
    }

    pub unsafe fn console_api_called(
        &self,
        type_: Ptr<String16>,
        mut args: unique_ptr<VectorRemoteObject, default_delete<VectorRemoteObject>>,
        execution_context_id: i32,
        timestamp: f64,
        mut stack_trace: unique_ptr<StackTrace, default_delete<StackTrace>>,
        context: Ptr<OptionalString16>,
    ) {
        let _args = rt::guard(args.p());
        let _stack_trace = rt::guard(stack_trace.p());
        if self.frontend_channel.is_null() {
            return;
        }
        rt::object!(serializer = ObjectSerializer::construct());
        serializer
            .add_field::<_, _, ProtocolTypeTraitsString16>(make_span::<5>(Ptr::new(rt::literal(b"type\0"))), type_);
        serializer.add_field::<_, _, ProtocolTypeTraitsVector<VectorRemoteObject>>(
            make_span::<5>(Ptr::new(rt::literal(b"args\0"))),
            args,
        );
        serializer.add_field_2::<_, ProtocolTypeTraitsI32>(
            make_span::<19>(Ptr::new(rt::literal(b"executionContextId\0"))),
            execution_context_id.p(),
        );
        serializer.add_field_2::<_, ProtocolTypeTraitsF64>(
            make_span::<10>(Ptr::new(rt::literal(b"timestamp\0"))),
            timestamp.p(),
        );
        serializer.add_field::<_, _, protocol_core::ProtocolTypeTraits<StackTrace>>(
            make_span::<11>(Ptr::new(rt::literal(b"stackTrace\0"))),
            stack_trace,
        );
        serializer.add_field_optional_2::<_, ProtocolTypeTraitsString16>(
            make_span::<8>(Ptr::new(rt::literal(b"context\0"))),
            context,
        );
        self.frontend_channel
            .send_protocol_notification(create_notification(c"Runtime.consoleAPICalled".p(), serializer.finish()));
    }

    pub unsafe fn exception_revoked(&self, reason: Ptr<String16>, exception_id: i32) {
        if self.frontend_channel.is_null() {
            return;
        }
        rt::object!(serializer = ObjectSerializer::construct());
        serializer
            .add_field::<_, _, ProtocolTypeTraitsString16>(make_span::<7>(Ptr::new(rt::literal(b"reason\0"))), reason);
        serializer.add_field_2::<_, ProtocolTypeTraitsI32>(
            make_span::<12>(Ptr::new(rt::literal(b"exceptionId\0"))),
            exception_id.p(),
        );
        self.frontend_channel
            .send_protocol_notification(create_notification(c"Runtime.exceptionRevoked".p(), serializer.finish()));
    }

    pub unsafe fn exception_thrown(
        &self,
        timestamp: f64,
        mut exception_details: unique_ptr<ExceptionDetails, default_delete<ExceptionDetails>>,
    ) {
        let _exception_details = rt::guard(exception_details.p());
        if self.frontend_channel.is_null() {
            return;
        }
        rt::object!(serializer = ObjectSerializer::construct());
        serializer.add_field_2::<_, ProtocolTypeTraitsF64>(
            make_span::<10>(Ptr::new(rt::literal(b"timestamp\0"))),
            timestamp.p(),
        );
        serializer.add_field::<_, _, protocol_core::ProtocolTypeTraits<ExceptionDetails>>(
            make_span::<17>(Ptr::new(rt::literal(b"exceptionDetails\0"))),
            exception_details,
        );
        self.frontend_channel
            .send_protocol_notification(create_notification(c"Runtime.exceptionThrown".p(), serializer.finish()));
    }

    pub unsafe fn execution_context_created(
        &self,
        mut context: unique_ptr<ExecutionContextDescription, default_delete<ExecutionContextDescription>>,
    ) {
        let _context = rt::guard(context.p());
        if self.frontend_channel.is_null() {
            return;
        }
        rt::object!(serializer = ObjectSerializer::construct());
        serializer.add_field::<_, _, protocol_core::ProtocolTypeTraits<ExecutionContextDescription>>(
            make_span::<8>(Ptr::new(rt::literal(b"context\0"))),
            context,
        );
        self.frontend_channel.send_protocol_notification(create_notification(
            c"Runtime.executionContextCreated".p(),
            serializer.finish(),
        ));
    }

    pub unsafe fn execution_context_destroyed(
        &self,
        execution_context_id: i32,
        execution_context_unique_id: Ptr<String16>,
    ) {
        if self.frontend_channel.is_null() {
            return;
        }
        rt::object!(serializer = ObjectSerializer::construct());
        serializer.add_field_2::<_, ProtocolTypeTraitsI32>(
            make_span::<19>(Ptr::new(rt::literal(b"executionContextId\0"))),
            execution_context_id.p(),
        );
        serializer.add_field::<_, _, ProtocolTypeTraitsString16>(
            make_span::<25>(Ptr::new(rt::literal(b"executionContextUniqueId\0"))),
            execution_context_unique_id,
        );
        self.frontend_channel.send_protocol_notification(create_notification(
            c"Runtime.executionContextDestroyed".p(),
            serializer.finish(),
        ));
    }

    pub unsafe fn execution_contexts_cleared(&self) {
        if self.frontend_channel.is_null() {
            return;
        }
        self.frontend_channel.send_protocol_notification(create_notification(
            c"Runtime.executionContextsCleared".p(),
            unique_ptr::from_ptrrtcvoid(Ptr::null()),
        ));
    }

    pub unsafe fn inspect_requested(
        &self,
        mut object: unique_ptr<RemoteObject, default_delete<RemoteObject>>,
        mut hints: unique_ptr<DictionaryValue, default_delete<DictionaryValue>>,
        execution_context_id: optional_2<i32>,
    ) {
        let _object = rt::guard(object.p());
        let _hints = rt::guard(hints.p());
        if self.frontend_channel.is_null() {
            return;
        }
        rt::object!(serializer = ObjectSerializer::construct());
        serializer.add_field::<_, _, protocol_core::ProtocolTypeTraits<RemoteObject>>(
            make_span::<7>(Ptr::new(rt::literal(b"object\0"))),
            object,
        );
        serializer.add_field_dictionary_value(make_span::<6>(Ptr::new(rt::literal(b"hints\0"))), hints);
        serializer.add_field_optional::<_, ProtocolTypeTraitsI32>(
            make_span::<19>(Ptr::new(rt::literal(b"executionContextId\0"))),
            execution_context_id.p(),
        );
        self.frontend_channel
            .send_protocol_notification(create_notification(c"Runtime.inspectRequested".p(), serializer.finish()));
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

    pub unsafe fn await_promise_plain(p0: *mut Self, p1: *mut Dispatchable) { (*p0).await_promise(Ptr::new(p1)) }

    pub unsafe fn call_function_on_plain(p0: *mut Self, p1: *mut Dispatchable) { (*p0).call_function_on(Ptr::new(p1)) }

    pub unsafe fn compile_script_plain(p0: *mut Self, p1: *mut Dispatchable) { (*p0).compile_script(Ptr::new(p1)) }

    pub unsafe fn disable_plain(p0: *mut Self, p1: *mut Dispatchable) { (*p0).disable(Ptr::new(p1)) }

    pub unsafe fn discard_console_entries_plain(p0: *mut Self, p1: *mut Dispatchable) {
        (*p0).discard_console_entries(Ptr::new(p1))
    }

    pub unsafe fn enable_plain(p0: *mut Self, p1: *mut Dispatchable) { (*p0).enable(Ptr::new(p1)) }

    pub unsafe fn evaluate_plain(p0: *mut Self, p1: *mut Dispatchable) { (*p0).evaluate(Ptr::new(p1)) }

    pub unsafe fn get_isolate_id_plain(p0: *mut Self, p1: *mut Dispatchable) { (*p0).get_isolate_id(Ptr::new(p1)) }

    pub unsafe fn get_heap_usage_plain(p0: *mut Self, p1: *mut Dispatchable) { (*p0).get_heap_usage(Ptr::new(p1)) }

    pub unsafe fn get_properties_plain(p0: *mut Self, p1: *mut Dispatchable) { (*p0).get_properties(Ptr::new(p1)) }

    pub unsafe fn global_lexical_scope_names_plain(p0: *mut Self, p1: *mut Dispatchable) {
        (*p0).global_lexical_scope_names(Ptr::new(p1))
    }

    pub unsafe fn query_objects_plain(p0: *mut Self, p1: *mut Dispatchable) { (*p0).query_objects(Ptr::new(p1)) }

    pub unsafe fn release_object_plain(p0: *mut Self, p1: *mut Dispatchable) { (*p0).release_object(Ptr::new(p1)) }

    pub unsafe fn release_object_group_plain(p0: *mut Self, p1: *mut Dispatchable) {
        (*p0).release_object_group(Ptr::new(p1))
    }

    pub unsafe fn run_if_waiting_for_debugger_plain(p0: *mut Self, p1: *mut Dispatchable) {
        (*p0).run_if_waiting_for_debugger(Ptr::new(p1))
    }

    pub unsafe fn run_script_plain(p0: *mut Self, p1: *mut Dispatchable) { (*p0).run_script(Ptr::new(p1)) }

    pub unsafe fn set_custom_object_formatter_enabled_plain(p0: *mut Self, p1: *mut Dispatchable) {
        (*p0).set_custom_object_formatter_enabled(Ptr::new(p1))
    }

    pub unsafe fn set_max_call_stack_size_to_capture_plain(p0: *mut Self, p1: *mut Dispatchable) {
        (*p0).set_max_call_stack_size_to_capture(Ptr::new(p1))
    }

    pub unsafe fn terminate_execution_plain(p0: *mut Self, p1: *mut Dispatchable) {
        (*p0).terminate_execution(Ptr::new(p1))
    }

    pub unsafe fn add_binding_plain(p0: *mut Self, p1: *mut Dispatchable) { (*p0).add_binding(Ptr::new(p1)) }

    pub unsafe fn remove_binding_plain(p0: *mut Self, p1: *mut Dispatchable) { (*p0).remove_binding(Ptr::new(p1)) }

    pub unsafe fn get_exception_details_plain(p0: *mut Self, p1: *mut Dispatchable) {
        (*p0).get_exception_details(Ptr::new(p1))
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
                    span_from(c"addBinding".p()),
                    Ptr::to(&mut rt::MemberFn::new(
                        DomainDispatcherImpl::add_binding_plain
                            as unsafe fn(*mut DomainDispatcherImpl, *mut Dispatchable),
                    )),
                ),
                pair::<span<u8>, rt::MemberFn>::with_u1_2(
                    span_from(c"awaitPromise".p()),
                    Ptr::to(&mut rt::MemberFn::new(
                        DomainDispatcherImpl::await_promise_plain
                            as unsafe fn(*mut DomainDispatcherImpl, *mut Dispatchable),
                    )),
                ),
                pair::<span<u8>, rt::MemberFn>::with_u1_2(
                    span_from(c"callFunctionOn".p()),
                    Ptr::to(&mut rt::MemberFn::new(
                        DomainDispatcherImpl::call_function_on_plain
                            as unsafe fn(*mut DomainDispatcherImpl, *mut Dispatchable),
                    )),
                ),
                pair::<span<u8>, rt::MemberFn>::with_u1_2(
                    span_from(c"compileScript".p()),
                    Ptr::to(&mut rt::MemberFn::new(
                        DomainDispatcherImpl::compile_script_plain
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
                    span_from(c"discardConsoleEntries".p()),
                    Ptr::to(&mut rt::MemberFn::new(
                        DomainDispatcherImpl::discard_console_entries_plain
                            as unsafe fn(*mut DomainDispatcherImpl, *mut Dispatchable),
                    )),
                ),
                pair::<span<u8>, rt::MemberFn>::with_u1_2(
                    span_from(c"enable".p()),
                    Ptr::to(&mut rt::MemberFn::new(
                        DomainDispatcherImpl::enable_plain as unsafe fn(*mut DomainDispatcherImpl, *mut Dispatchable),
                    )),
                ),
                pair::<span<u8>, rt::MemberFn>::with_u1_2(
                    span_from(c"evaluate".p()),
                    Ptr::to(&mut rt::MemberFn::new(
                        DomainDispatcherImpl::evaluate_plain as unsafe fn(*mut DomainDispatcherImpl, *mut Dispatchable),
                    )),
                ),
                pair::<span<u8>, rt::MemberFn>::with_u1_2(
                    span_from(c"getExceptionDetails".p()),
                    Ptr::to(&mut rt::MemberFn::new(
                        DomainDispatcherImpl::get_exception_details_plain
                            as unsafe fn(*mut DomainDispatcherImpl, *mut Dispatchable),
                    )),
                ),
                pair::<span<u8>, rt::MemberFn>::with_u1_2(
                    span_from(c"getHeapUsage".p()),
                    Ptr::to(&mut rt::MemberFn::new(
                        DomainDispatcherImpl::get_heap_usage_plain
                            as unsafe fn(*mut DomainDispatcherImpl, *mut Dispatchable),
                    )),
                ),
                pair::<span<u8>, rt::MemberFn>::with_u1_2(
                    span_from(c"getIsolateId".p()),
                    Ptr::to(&mut rt::MemberFn::new(
                        DomainDispatcherImpl::get_isolate_id_plain
                            as unsafe fn(*mut DomainDispatcherImpl, *mut Dispatchable),
                    )),
                ),
                pair::<span<u8>, rt::MemberFn>::with_u1_2(
                    span_from(c"getProperties".p()),
                    Ptr::to(&mut rt::MemberFn::new(
                        DomainDispatcherImpl::get_properties_plain
                            as unsafe fn(*mut DomainDispatcherImpl, *mut Dispatchable),
                    )),
                ),
                pair::<span<u8>, rt::MemberFn>::with_u1_2(
                    span_from(c"globalLexicalScopeNames".p()),
                    Ptr::to(&mut rt::MemberFn::new(
                        DomainDispatcherImpl::global_lexical_scope_names_plain
                            as unsafe fn(*mut DomainDispatcherImpl, *mut Dispatchable),
                    )),
                ),
                pair::<span<u8>, rt::MemberFn>::with_u1_2(
                    span_from(c"queryObjects".p()),
                    Ptr::to(&mut rt::MemberFn::new(
                        DomainDispatcherImpl::query_objects_plain
                            as unsafe fn(*mut DomainDispatcherImpl, *mut Dispatchable),
                    )),
                ),
                pair::<span<u8>, rt::MemberFn>::with_u1_2(
                    span_from(c"releaseObject".p()),
                    Ptr::to(&mut rt::MemberFn::new(
                        DomainDispatcherImpl::release_object_plain
                            as unsafe fn(*mut DomainDispatcherImpl, *mut Dispatchable),
                    )),
                ),
                pair::<span<u8>, rt::MemberFn>::with_u1_2(
                    span_from(c"releaseObjectGroup".p()),
                    Ptr::to(&mut rt::MemberFn::new(
                        DomainDispatcherImpl::release_object_group_plain
                            as unsafe fn(*mut DomainDispatcherImpl, *mut Dispatchable),
                    )),
                ),
                pair::<span<u8>, rt::MemberFn>::with_u1_2(
                    span_from(c"removeBinding".p()),
                    Ptr::to(&mut rt::MemberFn::new(
                        DomainDispatcherImpl::remove_binding_plain
                            as unsafe fn(*mut DomainDispatcherImpl, *mut Dispatchable),
                    )),
                ),
                pair::<span<u8>, rt::MemberFn>::with_u1_2(
                    span_from(c"runIfWaitingForDebugger".p()),
                    Ptr::to(&mut rt::MemberFn::new(
                        DomainDispatcherImpl::run_if_waiting_for_debugger_plain
                            as unsafe fn(*mut DomainDispatcherImpl, *mut Dispatchable),
                    )),
                ),
                pair::<span<u8>, rt::MemberFn>::with_u1_2(
                    span_from(c"runScript".p()),
                    Ptr::to(&mut rt::MemberFn::new(
                        DomainDispatcherImpl::run_script_plain
                            as unsafe fn(*mut DomainDispatcherImpl, *mut Dispatchable),
                    )),
                ),
                pair::<span<u8>, rt::MemberFn>::with_u1_2(
                    span_from(c"setCustomObjectFormatterEnabled".p()),
                    Ptr::to(&mut rt::MemberFn::new(
                        DomainDispatcherImpl::set_custom_object_formatter_enabled_plain
                            as unsafe fn(*mut DomainDispatcherImpl, *mut Dispatchable),
                    )),
                ),
                pair::<span<u8>, rt::MemberFn>::with_u1_2(
                    span_from(c"setMaxCallStackSizeToCapture".p()),
                    Ptr::to(&mut rt::MemberFn::new(
                        DomainDispatcherImpl::set_max_call_stack_size_to_capture_plain
                            as unsafe fn(*mut DomainDispatcherImpl, *mut Dispatchable),
                    )),
                ),
                pair::<span<u8>, rt::MemberFn>::with_u1_2(
                    span_from(c"terminateExecution".p()),
                    Ptr::to(&mut rt::MemberFn::new(
                        DomainDispatcherImpl::terminate_execution_plain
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
pub struct AwaitPromiseCallbackImpl {
    pub base_await_promise_callback: AwaitPromiseCallback,
    pub base_callback: DomainDispatcherCallback,
}

rt::derives!(AwaitPromiseCallbackImpl, base_await_promise_callback: AwaitPromiseCallback);

impl AwaitPromiseCallbackImpl {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<AwaitPromiseCallbackImplVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) {
        rt::base_after!(self.p(), AwaitPromiseCallback, DomainDispatcherCallback).destroy();
        AwaitPromiseCallback::destroy(self);
    }

    #[inline]
    pub unsafe fn construct(
        &self,
        mut backend_impl: unique_ptr<WeakPtr, default_delete<WeakPtr>>,
        dispatchable: Ptr<Dispatchable>,
    ) {
        let _backend_impl = rt::guard(backend_impl.p());
        *self.p().cast::<AwaitPromiseCallback>().m() = AwaitPromiseCallback::new();
        rt::base_after!(self.p(), AwaitPromiseCallback, DomainDispatcherCallback)
            .construct(unique_ptr::new_move(backend_impl.p()), dispatchable);
        self.m().vptr = Ptr::new(rt::table!(AWAIT_PROMISE_CALLBACK_IMPL_VTABLE));
        self.m().base_callback.vptr = Ptr::new(rt::table!(AWAIT_PROMISE_CALLBACK_IMPL_VTABLE, 1));
    }

    #[inline]
    pub unsafe fn send_success(
        &self,
        mut result: unique_ptr<RemoteObject, default_delete<RemoteObject>>,
        mut exception_details: unique_ptr<ExceptionDetails, default_delete<ExceptionDetails>>,
    ) {
        let _result = rt::guard(result.p());
        let _exception_details = rt::guard(exception_details.p());
        rt::object!(serializer = ObjectSerializer::construct());
        serializer.add_field::<_, _, protocol_core::ProtocolTypeTraits<RemoteObject>>(
            make_span::<7>(Ptr::new(rt::literal(b"result\0"))),
            result,
        );
        serializer.add_field::<_, _, protocol_core::ProtocolTypeTraits<ExceptionDetails>>(
            make_span::<17>(Ptr::new(rt::literal(b"exceptionDetails\0"))),
            exception_details,
        );
        rt::temp!(t, DispatchResponse);
        rt::base_after!(self.p(), AwaitPromiseCallback, DomainDispatcherCallback).send_if_active(
            serializer.finish(),
            {
                DispatchResponse::success(t.p());
                t.live()
            },
        );
    }

    #[inline]
    pub unsafe fn fall_through(&self) {
        rt::base_after!(self.p(), AwaitPromiseCallback, DomainDispatcherCallback).fall_through_if_active();
    }

    #[inline]
    pub unsafe fn send_failure(&self, response: Ptr<DispatchResponse>) {
        rt::dcheck!(response.is_error());
        rt::base_after!(self.p(), AwaitPromiseCallback, DomainDispatcherCallback)
            .send_if_active(unique_ptr::from_ptrrtcvoid(Ptr::null()), response);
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
        type_info: ptr::null(),
        slots: AwaitPromiseCallbackImplVtable {
            send_success: |p0, p1, p2| unsafe { (*p0).send_success(rt::same_bytes(p1), rt::same_bytes(p2)) },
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
        offset_to_top: -(offset_of!(AwaitPromiseCallbackImpl, base_callback) as isize),
        type_info: ptr::null(),
        slots: DomainDispatcherCallbackVtable {
            destroy: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(AwaitPromiseCallbackImpl, base_callback))
                    .cast::<AwaitPromiseCallbackImpl>()
                    .destroy()
            },
            delete: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(AwaitPromiseCallbackImpl, base_callback))
                    .cast::<AwaitPromiseCallbackImpl>()
                    .destroy();
                rt::operator_delete(
                    Ptr::new(p0 as *mut u8)
                        .sub(offset_of!(AwaitPromiseCallbackImpl, base_callback))
                        .cast::<rt::c_void>(),
                );
            },
        },
    },
));

rt::forward!(AwaitPromiseCallbackImpl as SendSuccess: send_success(&self, result: unique_ptr<RemoteObject, default_delete<RemoteObject>>, exception_details: unique_ptr<ExceptionDetails, default_delete<ExceptionDetails>>) = Self::send_success);
rt::forward!(AwaitPromiseCallbackImpl as SendFailure: send_failure(&self, response: Ptr<DispatchResponse>) = Self::send_failure);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AwaitPromiseParams {
    pub promise_object_id: String16,
    pub return_by_value: optional_2<bool>,
    pub generate_preview: optional_2<bool>,
}

impl AwaitPromiseParams {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            promise_object_id: String16::new(),
            return_by_value: optional_2::new(),
            generate_preview: optional_2::new(),
        }
    }

    #[inline]
    pub unsafe fn destroy(&self) { self.promise_object_id.destroy(); }
}

impl rt::Destroy for AwaitPromiseParams {
    #[inline(always)]
    unsafe fn destroy(this: *mut AwaitPromiseParams) { AwaitPromiseParams::destroy(&*this) }
}

impl AwaitPromiseParams {
    pub unsafe fn deserializer_descriptor() -> Ptr<DeserializerDescriptor> {
        if AWAIT_PROMISE_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.begin() {
            AWAIT_PROMISE_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC.start().construct(
                AWAIT_PROMISE_PARAMS_DESERIALIZER_DESCRIPTOR_FIELDS.p().cast(),
                rt::len(AWAIT_PROMISE_PARAMS_DESERIALIZER_DESCRIPTOR_FIELDS.p()),
            );
            AWAIT_PROMISE_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.end();
        }
        AWAIT_PROMISE_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC.p()
    }
}

rt::forward!(AwaitPromiseParams as DeserializerDescriptor_2: deserializer_descriptor() -> Ptr<DeserializerDescriptor> = Self::deserializer_descriptor);

pub static AWAIT_PROMISE_PARAMS_DESERIALIZER_DESCRIPTOR_FIELDS: rt::Const<[DeserializerDescriptorField; 3]> =
    rt::Const::new([
        DeserializerDescriptorField {
            name: span::<i8> { __data: Ptr::new(c"generatePreview".as_ptr()), __size: 15 },
            is_optional: true,
            deserializer: Some(AwaitPromiseParamsDeserializerDescriptorClosure::__invoke_plain),
        },
        DeserializerDescriptorField {
            name: span::<i8> { __data: Ptr::new(c"promiseObjectId".as_ptr()), __size: 15 },
            is_optional: false,
            deserializer: Some(AwaitPromiseParamsDeserializerDescriptorClosure_2::__invoke_plain),
        },
        DeserializerDescriptorField {
            name: span::<i8> { __data: Ptr::new(c"returnByValue".as_ptr()), __size: 13 },
            is_optional: true,
            deserializer: Some(AwaitPromiseParamsDeserializerDescriptorClosure_3::__invoke_plain),
        },
    ]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AwaitPromiseParamsDeserializerDescriptorClosure {
    pub _empty: u8,
}

impl AwaitPromiseParamsDeserializerDescriptorClosure {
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
            __obj.cast::<AwaitPromiseParams>().generate_preview.p(),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AwaitPromiseParamsDeserializerDescriptorClosure_2 {
    pub _empty: u8,
}

impl AwaitPromiseParamsDeserializerDescriptorClosure_2 {
    #[inline]
    pub unsafe fn __invoke(__state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        rt::zeroed!(Self).call(__state, __obj)
    }

    pub unsafe fn __invoke_plain(p0: *mut DeserializerState, p1: *mut rt::c_void) -> bool {
        Self::__invoke(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn call(&self, __state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        ProtocolTypeTraitsString16::deserialize(__state, __obj.cast::<AwaitPromiseParams>().promise_object_id.p())
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AwaitPromiseParamsDeserializerDescriptorClosure_3 {
    pub _empty: u8,
}

impl AwaitPromiseParamsDeserializerDescriptorClosure_3 {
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
            __obj.cast::<AwaitPromiseParams>().return_by_value.p(),
        )
    }
}

pub static AWAIT_PROMISE_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC: rt::Late<DeserializerDescriptor> = rt::Late::zeroed();

pub static AWAIT_PROMISE_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl DomainDispatcherImpl {
    pub unsafe fn await_promise(&self, dispatchable: Ptr<Dispatchable>) {
        // Prepare input parameters.
        rt::local!(deserializer, DeserializerState);
        rt::scoped(DeferredMessage::from_span(dispatchable.params())).0.make_deserializer(deserializer);
        let _deserializer = rt::guard(deserializer);
        rt::scoped!(AwaitPromiseParams, params = AwaitPromiseParams::new());
        if !DeserializableProtocolObject::deserialize_with_value(deserializer, params.p()) {
            self.report_invalid_params(dispatchable, deserializer);
            return;
        }
        self.m_backend.cast::<V8RuntimeAgentImpl>().await_promise(
            params.promise_object_id.p(),
            params.return_by_value,
            params.generate_preview,
            unique_ptr::<AwaitPromiseCallback, default_delete<AwaitPromiseCallback>>::from_unique_ptr(Ptr::to(
                &mut rt::scoped(make_unique_with_args_await_promise_callback_impl(
                    Ptr::to(&mut rt::scoped(self.weak_ptr()).0),
                    dispatchable,
                ))
                .0,
            )),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallFunctionOnCallbackImpl {
    pub base_call_function_on_callback: CallFunctionOnCallback,
    pub base_callback: DomainDispatcherCallback,
}

rt::derives!(CallFunctionOnCallbackImpl, base_call_function_on_callback: CallFunctionOnCallback);

impl CallFunctionOnCallbackImpl {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<CallFunctionOnCallbackImplVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) {
        rt::base_after!(self.p(), CallFunctionOnCallback, DomainDispatcherCallback).destroy();
        CallFunctionOnCallback::destroy(self);
    }

    #[inline]
    pub unsafe fn construct(
        &self,
        mut backend_impl: unique_ptr<WeakPtr, default_delete<WeakPtr>>,
        dispatchable: Ptr<Dispatchable>,
    ) {
        let _backend_impl = rt::guard(backend_impl.p());
        *self.p().cast::<CallFunctionOnCallback>().m() = CallFunctionOnCallback::new();
        rt::base_after!(self.p(), CallFunctionOnCallback, DomainDispatcherCallback)
            .construct(unique_ptr::new_move(backend_impl.p()), dispatchable);
        self.m().vptr = Ptr::new(rt::table!(CALL_FUNCTION_ON_CALLBACK_IMPL_VTABLE));
        self.m().base_callback.vptr = Ptr::new(rt::table!(CALL_FUNCTION_ON_CALLBACK_IMPL_VTABLE, 1));
    }

    #[inline]
    pub unsafe fn send_success(
        &self,
        mut result: unique_ptr<RemoteObject, default_delete<RemoteObject>>,
        mut exception_details: unique_ptr<ExceptionDetails, default_delete<ExceptionDetails>>,
    ) {
        let _result = rt::guard(result.p());
        let _exception_details = rt::guard(exception_details.p());
        rt::object!(serializer = ObjectSerializer::construct());
        serializer.add_field::<_, _, protocol_core::ProtocolTypeTraits<RemoteObject>>(
            make_span::<7>(Ptr::new(rt::literal(b"result\0"))),
            result,
        );
        serializer.add_field::<_, _, protocol_core::ProtocolTypeTraits<ExceptionDetails>>(
            make_span::<17>(Ptr::new(rt::literal(b"exceptionDetails\0"))),
            exception_details,
        );
        rt::temp!(t, DispatchResponse);
        rt::base_after!(self.p(), CallFunctionOnCallback, DomainDispatcherCallback).send_if_active(
            serializer.finish(),
            {
                DispatchResponse::success(t.p());
                t.live()
            },
        );
    }

    #[inline]
    pub unsafe fn fall_through(&self) {
        rt::base_after!(self.p(), CallFunctionOnCallback, DomainDispatcherCallback).fall_through_if_active();
    }

    #[inline]
    pub unsafe fn send_failure(&self, response: Ptr<DispatchResponse>) {
        rt::dcheck!(response.is_error());
        rt::base_after!(self.p(), CallFunctionOnCallback, DomainDispatcherCallback)
            .send_if_active(unique_ptr::from_ptrrtcvoid(Ptr::null()), response);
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
        type_info: ptr::null(),
        slots: CallFunctionOnCallbackImplVtable {
            send_success: |p0, p1, p2| unsafe { (*p0).send_success(rt::same_bytes(p1), rt::same_bytes(p2)) },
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
        offset_to_top: -(offset_of!(CallFunctionOnCallbackImpl, base_callback) as isize),
        type_info: ptr::null(),
        slots: DomainDispatcherCallbackVtable {
            destroy: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(CallFunctionOnCallbackImpl, base_callback))
                    .cast::<CallFunctionOnCallbackImpl>()
                    .destroy()
            },
            delete: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(CallFunctionOnCallbackImpl, base_callback))
                    .cast::<CallFunctionOnCallbackImpl>()
                    .destroy();
                rt::operator_delete(
                    Ptr::new(p0 as *mut u8)
                        .sub(offset_of!(CallFunctionOnCallbackImpl, base_callback))
                        .cast::<rt::c_void>(),
                );
            },
        },
    },
));

rt::forward!(CallFunctionOnCallbackImpl as SendSuccess: send_success(&self, result: unique_ptr<RemoteObject, default_delete<RemoteObject>>, exception_details: unique_ptr<ExceptionDetails, default_delete<ExceptionDetails>>) = Self::send_success);
rt::forward!(CallFunctionOnCallbackImpl as SendFailure: send_failure(&self, response: Ptr<DispatchResponse>) = Self::send_failure);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallFunctionOnParams {
    pub function_declaration: String16,
    pub object_id: OptionalString16,
    pub arguments: unique_ptr<VectorCallArgument, default_delete<VectorCallArgument>>,
    pub silent: optional_2<bool>,
    pub return_by_value: optional_2<bool>,
    pub generate_preview: optional_2<bool>,
    pub user_gesture: optional_2<bool>,
    pub await_promise: optional_2<bool>,
    pub execution_context_id: optional_2<i32>,
    pub object_group: OptionalString16,
    pub throw_on_side_effect: optional_2<bool>,
    pub unique_context_id: OptionalString16,
    pub serialization_options: unique_ptr<SerializationOptions, default_delete<SerializationOptions>>,
}

impl CallFunctionOnParams {
    #[inline]
    pub unsafe fn construct(&self) {
        self.m().function_declaration = String16::new();
        self.m().object_id = OptionalString16::new();
        self.m().arguments = unique_ptr::<VectorCallArgument, default_delete<VectorCallArgument>>::new();
        self.m().silent = optional_2::<bool>::new();
        self.m().return_by_value = optional_2::<bool>::new();
        self.m().generate_preview = optional_2::<bool>::new();
        self.m().user_gesture = optional_2::<bool>::new();
        self.m().await_promise = optional_2::<bool>::new();
        self.m().execution_context_id = optional_2::<i32>::new();
        self.m().object_group = OptionalString16::new();
        self.m().throw_on_side_effect = optional_2::<bool>::new();
        self.m().unique_context_id = OptionalString16::new();
        self.m().serialization_options =
            unique_ptr::<SerializationOptions, default_delete<SerializationOptions>>::new();
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.serialization_options.destroy::<(), (), (), ()>();
        self.unique_context_id.destroy();
        self.object_group.destroy();
        self.arguments.destroy::<(), (), (), ()>();
        self.object_id.destroy();
        self.function_declaration.destroy();
    }
}

impl rt::Destroy for CallFunctionOnParams {
    #[inline(always)]
    unsafe fn destroy(this: *mut CallFunctionOnParams) { CallFunctionOnParams::destroy(&*this) }
}

impl CallFunctionOnParams {
    pub unsafe fn deserializer_descriptor() -> Ptr<DeserializerDescriptor> {
        if CALL_FUNCTION_ON_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.begin() {
            CALL_FUNCTION_ON_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC.start().construct(
                CALL_FUNCTION_ON_PARAMS_DESERIALIZER_DESCRIPTOR_FIELDS.p().cast(),
                rt::len(CALL_FUNCTION_ON_PARAMS_DESERIALIZER_DESCRIPTOR_FIELDS.p()),
            );
            CALL_FUNCTION_ON_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.end();
        }
        CALL_FUNCTION_ON_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC.p()
    }
}

rt::forward!(CallFunctionOnParams as DeserializerDescriptor_2: deserializer_descriptor() -> Ptr<DeserializerDescriptor> = Self::deserializer_descriptor);

pub static CALL_FUNCTION_ON_PARAMS_DESERIALIZER_DESCRIPTOR_FIELDS: rt::Const<[DeserializerDescriptorField; 13]> =
    rt::Const::new([
        DeserializerDescriptorField {
            name: span::<i8> { __data: Ptr::new(c"arguments".as_ptr()), __size: 9 },
            is_optional: true,
            deserializer: Some(CallFunctionOnParamsDeserializerDescriptorClosure::__invoke_plain),
        },
        DeserializerDescriptorField {
            name: span::<i8> { __data: Ptr::new(c"awaitPromise".as_ptr()), __size: 12 },
            is_optional: true,
            deserializer: Some(CallFunctionOnParamsDeserializerDescriptorClosure_2::__invoke_plain),
        },
        DeserializerDescriptorField {
            name: span::<i8> { __data: Ptr::new(c"executionContextId".as_ptr()), __size: 18 },
            is_optional: true,
            deserializer: Some(CallFunctionOnParamsDeserializerDescriptorClosure_3::__invoke_plain),
        },
        DeserializerDescriptorField {
            name: span::<i8> { __data: Ptr::new(c"functionDeclaration".as_ptr()), __size: 19 },
            is_optional: false,
            deserializer: Some(CallFunctionOnParamsDeserializerDescriptorClosure_4::__invoke_plain),
        },
        DeserializerDescriptorField {
            name: span::<i8> { __data: Ptr::new(c"generatePreview".as_ptr()), __size: 15 },
            is_optional: true,
            deserializer: Some(CallFunctionOnParamsDeserializerDescriptorClosure_5::__invoke_plain),
        },
        DeserializerDescriptorField {
            name: span::<i8> { __data: Ptr::new(c"objectGroup".as_ptr()), __size: 11 },
            is_optional: true,
            deserializer: Some(CallFunctionOnParamsDeserializerDescriptorClosure_6::__invoke_plain),
        },
        DeserializerDescriptorField {
            name: span::<i8> { __data: Ptr::new(c"objectId".as_ptr()), __size: 8 },
            is_optional: true,
            deserializer: Some(CallFunctionOnParamsDeserializerDescriptorClosure_7::__invoke_plain),
        },
        DeserializerDescriptorField {
            name: span::<i8> { __data: Ptr::new(c"returnByValue".as_ptr()), __size: 13 },
            is_optional: true,
            deserializer: Some(CallFunctionOnParamsDeserializerDescriptorClosure_8::__invoke_plain),
        },
        DeserializerDescriptorField {
            name: span::<i8> { __data: Ptr::new(c"serializationOptions".as_ptr()), __size: 20 },
            is_optional: true,
            deserializer: Some(CallFunctionOnParamsDeserializerDescriptorClosure_9::__invoke_plain),
        },
        DeserializerDescriptorField {
            name: span::<i8> { __data: Ptr::new(c"silent".as_ptr()), __size: 6 },
            is_optional: true,
            deserializer: Some(CallFunctionOnParamsDeserializerDescriptorClosure_10::__invoke_plain),
        },
        DeserializerDescriptorField {
            name: span::<i8> { __data: Ptr::new(c"throwOnSideEffect".as_ptr()), __size: 17 },
            is_optional: true,
            deserializer: Some(CallFunctionOnParamsDeserializerDescriptorClosure_11::__invoke_plain),
        },
        DeserializerDescriptorField {
            name: span::<i8> { __data: Ptr::new(c"uniqueContextId".as_ptr()), __size: 15 },
            is_optional: true,
            deserializer: Some(CallFunctionOnParamsDeserializerDescriptorClosure_12::__invoke_plain),
        },
        DeserializerDescriptorField {
            name: span::<i8> { __data: Ptr::new(c"userGesture".as_ptr()), __size: 11 },
            is_optional: true,
            deserializer: Some(CallFunctionOnParamsDeserializerDescriptorClosure_13::__invoke_plain),
        },
    ]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallFunctionOnParamsDeserializerDescriptorClosure {
    pub _empty: u8,
}

impl CallFunctionOnParamsDeserializerDescriptorClosure {
    #[inline]
    pub unsafe fn __invoke(__state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        rt::zeroed!(Self).call(__state, __obj)
    }

    pub unsafe fn __invoke_plain(p0: *mut DeserializerState, p1: *mut rt::c_void) -> bool {
        Self::__invoke(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn call(&self, __state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        ProtocolTypeTraitsUniquePtrVectorUniquePtr::<unique_ptr<VectorCallArgument, default_delete<VectorCallArgument>>>::deserialize(__state, __obj.cast::<CallFunctionOnParams>().arguments.p())
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallFunctionOnParamsDeserializerDescriptorClosure_2 {
    pub _empty: u8,
}

impl CallFunctionOnParamsDeserializerDescriptorClosure_2 {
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
            __obj.cast::<CallFunctionOnParams>().await_promise.p(),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallFunctionOnParamsDeserializerDescriptorClosure_3 {
    pub _empty: u8,
}

impl CallFunctionOnParamsDeserializerDescriptorClosure_3 {
    #[inline]
    pub unsafe fn __invoke(__state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        rt::zeroed!(Self).call(__state, __obj)
    }

    pub unsafe fn __invoke_plain(p0: *mut DeserializerState, p1: *mut rt::c_void) -> bool {
        Self::__invoke(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn call(&self, __state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        ProtocolTypeTraitsOptional::<optional_2<i32>>::deserialize(
            __state,
            __obj.cast::<CallFunctionOnParams>().execution_context_id.p(),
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
    pub unsafe fn __invoke(__state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        rt::zeroed!(Self).call(__state, __obj)
    }

    pub unsafe fn __invoke_plain(p0: *mut DeserializerState, p1: *mut rt::c_void) -> bool {
        Self::__invoke(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn call(&self, __state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        ProtocolTypeTraitsString16::deserialize(__state, __obj.cast::<CallFunctionOnParams>().function_declaration.p())
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallFunctionOnParamsDeserializerDescriptorClosure_5 {
    pub _empty: u8,
}

impl CallFunctionOnParamsDeserializerDescriptorClosure_5 {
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
            __obj.cast::<CallFunctionOnParams>().generate_preview.p(),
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
            __obj.cast::<CallFunctionOnParams>().object_group.p(),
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
            __obj.cast::<CallFunctionOnParams>().object_id.p(),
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
            __obj.cast::<CallFunctionOnParams>().return_by_value.p(),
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
    pub unsafe fn __invoke(__state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        rt::zeroed!(Self).call(__state, __obj)
    }

    pub unsafe fn __invoke_plain(p0: *mut DeserializerState, p1: *mut rt::c_void) -> bool {
        Self::__invoke(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn call(&self, __state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        ProtocolTypeTraitsUniquePtr::<unique_ptr<SerializationOptions, default_delete<SerializationOptions>>>::deserialize(__state, __obj.cast::<CallFunctionOnParams>().serialization_options.p())
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallFunctionOnParamsDeserializerDescriptorClosure_10 {
    pub _empty: u8,
}

impl CallFunctionOnParamsDeserializerDescriptorClosure_10 {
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
            __obj.cast::<CallFunctionOnParams>().silent.p(),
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
            __obj.cast::<CallFunctionOnParams>().throw_on_side_effect.p(),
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
            __obj.cast::<CallFunctionOnParams>().unique_context_id.p(),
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
            __obj.cast::<CallFunctionOnParams>().user_gesture.p(),
        )
    }
}

pub static CALL_FUNCTION_ON_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC: rt::Late<DeserializerDescriptor> =
    rt::Late::zeroed();

pub static CALL_FUNCTION_ON_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl DomainDispatcherImpl {
    pub unsafe fn call_function_on(&self, dispatchable: Ptr<Dispatchable>) {
        // Prepare input parameters.
        rt::local!(deserializer, DeserializerState);
        rt::scoped(DeferredMessage::from_span(dispatchable.params())).0.make_deserializer(deserializer);
        let _deserializer = rt::guard(deserializer);
        rt::object!(params = CallFunctionOnParams::construct());
        if !DeserializableProtocolObject::deserialize_with_value(deserializer, params) {
            self.report_invalid_params(dispatchable, deserializer);
            return;
        }
        let m_backend = self.m_backend;
        rt::object!(t = OptionalString16::construct_move(params.object_id.p()));
        rt::temp!(t_2, OptionalString16);
        rt::temp!(t_3, OptionalString16);
        rt::temp!(t_4, unique_ptr<WeakPtr, default_delete<WeakPtr>>);
        rt::temp!(t_5, unique_ptr<CallFunctionOnCallbackImpl, default_delete<CallFunctionOnCallbackImpl>>);
        m_backend.cast::<V8RuntimeAgentImpl>().call_function_on(
            params.function_declaration.p(),
            t,
            unique_ptr::new_move(params.arguments.p()),
            params.silent,
            params.return_by_value,
            params.generate_preview,
            params.user_gesture,
            params.await_promise,
            params.execution_context_id,
            {
                t_2.p().construct_move(params.object_group.p());
                t_2.live()
            },
            params.throw_on_side_effect,
            {
                t_3.p().construct_move(params.unique_context_id.p());
                t_3.live()
            },
            unique_ptr::new_move(params.serialization_options.p()),
            unique_ptr::<CallFunctionOnCallback, default_delete<CallFunctionOnCallback>>::from_unique_ptr::<
                CallFunctionOnCallbackImpl,
            >({
                *t_4.p().m() = self.weak_ptr();
                *t_5.p().m() = make_unique_with_args_call_function_on_callback_impl(t_4.live(), dispatchable);
                t_5.live()
            }),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompileScriptParams {
    pub expression: String16,
    pub source_url: String16,
    pub persist_script: bool,
    pub execution_context_id: optional_2<i32>,
}

impl CompileScriptParams {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            expression: String16::new(),
            source_url: String16::new(),
            persist_script: false,
            execution_context_id: optional_2::new(),
        }
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.source_url.destroy();
        self.expression.destroy();
    }
}

impl rt::Destroy for CompileScriptParams {
    #[inline(always)]
    unsafe fn destroy(this: *mut CompileScriptParams) { CompileScriptParams::destroy(&*this) }
}

impl CompileScriptParams {
    pub unsafe fn deserializer_descriptor() -> Ptr<DeserializerDescriptor> {
        if COMPILE_SCRIPT_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.begin() {
            COMPILE_SCRIPT_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC.start().construct(
                COMPILE_SCRIPT_PARAMS_DESERIALIZER_DESCRIPTOR_FIELDS.p().cast(),
                rt::len(COMPILE_SCRIPT_PARAMS_DESERIALIZER_DESCRIPTOR_FIELDS.p()),
            );
            COMPILE_SCRIPT_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.end();
        }
        COMPILE_SCRIPT_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC.p()
    }
}

rt::forward!(CompileScriptParams as DeserializerDescriptor_2: deserializer_descriptor() -> Ptr<DeserializerDescriptor> = Self::deserializer_descriptor);

pub static COMPILE_SCRIPT_PARAMS_DESERIALIZER_DESCRIPTOR_FIELDS: rt::Const<[DeserializerDescriptorField; 4]> =
    rt::Const::new([
        DeserializerDescriptorField {
            name: span::<i8> { __data: Ptr::new(c"executionContextId".as_ptr()), __size: 18 },
            is_optional: true,
            deserializer: Some(CompileScriptParamsDeserializerDescriptorClosure::__invoke_plain),
        },
        DeserializerDescriptorField {
            name: span::<i8> { __data: Ptr::new(c"expression".as_ptr()), __size: 10 },
            is_optional: false,
            deserializer: Some(CompileScriptParamsDeserializerDescriptorClosure_2::__invoke_plain),
        },
        DeserializerDescriptorField {
            name: span::<i8> { __data: Ptr::new(c"persistScript".as_ptr()), __size: 13 },
            is_optional: false,
            deserializer: Some(CompileScriptParamsDeserializerDescriptorClosure_3::__invoke_plain),
        },
        DeserializerDescriptorField {
            name: span::<i8> { __data: Ptr::new(c"sourceURL".as_ptr()), __size: 9 },
            is_optional: false,
            deserializer: Some(CompileScriptParamsDeserializerDescriptorClosure_4::__invoke_plain),
        },
    ]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompileScriptParamsDeserializerDescriptorClosure {
    pub _empty: u8,
}

impl CompileScriptParamsDeserializerDescriptorClosure {
    #[inline]
    pub unsafe fn __invoke(__state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        rt::zeroed!(Self).call(__state, __obj)
    }

    pub unsafe fn __invoke_plain(p0: *mut DeserializerState, p1: *mut rt::c_void) -> bool {
        Self::__invoke(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn call(&self, __state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        ProtocolTypeTraitsOptional::<optional_2<i32>>::deserialize(
            __state,
            __obj.cast::<CompileScriptParams>().execution_context_id.p(),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompileScriptParamsDeserializerDescriptorClosure_2 {
    pub _empty: u8,
}

impl CompileScriptParamsDeserializerDescriptorClosure_2 {
    #[inline]
    pub unsafe fn __invoke(__state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        rt::zeroed!(Self).call(__state, __obj)
    }

    pub unsafe fn __invoke_plain(p0: *mut DeserializerState, p1: *mut rt::c_void) -> bool {
        Self::__invoke(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn call(&self, __state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        ProtocolTypeTraitsString16::deserialize(__state, __obj.cast::<CompileScriptParams>().expression.p())
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompileScriptParamsDeserializerDescriptorClosure_3 {
    pub _empty: u8,
}

impl CompileScriptParamsDeserializerDescriptorClosure_3 {
    #[inline]
    pub unsafe fn __invoke(__state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        rt::zeroed!(Self).call(__state, __obj)
    }

    pub unsafe fn __invoke_plain(p0: *mut DeserializerState, p1: *mut rt::c_void) -> bool {
        Self::__invoke(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn call(&self, __state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        ProtocolTypeTraitsBool::deserialize(__state, __obj.cast::<CompileScriptParams>().persist_script.p())
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompileScriptParamsDeserializerDescriptorClosure_4 {
    pub _empty: u8,
}

impl CompileScriptParamsDeserializerDescriptorClosure_4 {
    #[inline]
    pub unsafe fn __invoke(__state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        rt::zeroed!(Self).call(__state, __obj)
    }

    pub unsafe fn __invoke_plain(p0: *mut DeserializerState, p1: *mut rt::c_void) -> bool {
        Self::__invoke(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn call(&self, __state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        ProtocolTypeTraitsString16::deserialize(__state, __obj.cast::<CompileScriptParams>().source_url.p())
    }
}

pub static COMPILE_SCRIPT_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC: rt::Late<DeserializerDescriptor> = rt::Late::zeroed();

pub static COMPILE_SCRIPT_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl DomainDispatcherImpl {
    pub unsafe fn compile_script(&self, dispatchable: Ptr<Dispatchable>) {
        // Prepare input parameters.
        rt::local!(deserializer, DeserializerState);
        rt::scoped(DeferredMessage::from_span(dispatchable.params())).0.make_deserializer(deserializer);
        let _deserializer = rt::guard(deserializer);
        rt::scoped!(CompileScriptParams, params = CompileScriptParams::new());
        if !DeserializableProtocolObject::deserialize_with_value(deserializer, params.p()) {
            self.report_invalid_params(dispatchable, deserializer);
            return;
        }
        // Declare output parameters.
        rt::scoped!(OptionalString16, out_script_id = OptionalString16::new());
        rt::scoped!(unique_ptr<ExceptionDetails, default_delete<ExceptionDetails>>, out_exception_details = unique_ptr::<ExceptionDetails, default_delete<ExceptionDetails>>::new());
        rt::scoped!(unique_ptr<WeakPtr, default_delete<WeakPtr>>, weak = self.weak_ptr());
        rt::local!(response, DispatchResponse);
        self.m_backend.cast::<V8RuntimeAgentImpl>().compile_script(
            response,
            params.expression.p(),
            params.source_url.p(),
            params.persist_script,
            params.execution_context_id,
            out_script_id.p(),
            out_exception_details.p(),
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
                serializer.add_field_optional_2::<_, ProtocolTypeTraitsString16>(
                    make_span::<9>(Ptr::new(rt::literal(b"scriptId\0"))),
                    out_script_id.p(),
                );
                serializer.add_field::<_, _, protocol_core::ProtocolTypeTraits<ExceptionDetails>>(
                    make_span::<17>(Ptr::new(rt::literal(b"exceptionDetails\0"))),
                    out_exception_details,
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

    pub unsafe fn disable(&self, dispatchable: Ptr<Dispatchable>) {
        // Prepare input parameters.

        rt::scoped!(unique_ptr<WeakPtr, default_delete<WeakPtr>>, weak = self.weak_ptr());
        rt::local!(response, DispatchResponse);
        self.m_backend.cast::<V8RuntimeAgentImpl>().disable(response);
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

    pub unsafe fn discard_console_entries(&self, dispatchable: Ptr<Dispatchable>) {
        // Prepare input parameters.

        rt::scoped!(unique_ptr<WeakPtr, default_delete<WeakPtr>>, weak = self.weak_ptr());
        rt::local!(response, DispatchResponse);
        self.m_backend.cast::<V8RuntimeAgentImpl>().discard_console_entries(response);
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
        self.m_backend.cast::<V8RuntimeAgentImpl>().enable(response);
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
pub struct EvaluateCallbackImpl {
    pub base_evaluate_callback: BackendEvaluateCallback,
    pub base_callback: DomainDispatcherCallback,
}

rt::derives!(EvaluateCallbackImpl, base_evaluate_callback: BackendEvaluateCallback);

impl EvaluateCallbackImpl {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<EvaluateCallbackImplVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) {
        rt::base_after!(self.p(), BackendEvaluateCallback, DomainDispatcherCallback).destroy();
        BackendEvaluateCallback::destroy(self);
    }

    #[inline]
    pub unsafe fn construct(
        &self,
        mut backend_impl: unique_ptr<WeakPtr, default_delete<WeakPtr>>,
        dispatchable: Ptr<Dispatchable>,
    ) {
        let _backend_impl = rt::guard(backend_impl.p());
        *self.p().cast::<BackendEvaluateCallback>().m() = BackendEvaluateCallback::new();
        rt::base_after!(self.p(), BackendEvaluateCallback, DomainDispatcherCallback)
            .construct(unique_ptr::new_move(backend_impl.p()), dispatchable);
        self.m().vptr = Ptr::new(rt::table!(EVALUATE_CALLBACK_IMPL_VTABLE));
        self.m().base_callback.vptr = Ptr::new(rt::table!(EVALUATE_CALLBACK_IMPL_VTABLE, 1));
    }

    #[inline]
    pub unsafe fn send_success(
        &self,
        mut result: unique_ptr<RemoteObject, default_delete<RemoteObject>>,
        mut exception_details: unique_ptr<ExceptionDetails, default_delete<ExceptionDetails>>,
    ) {
        let _result = rt::guard(result.p());
        let _exception_details = rt::guard(exception_details.p());
        rt::object!(serializer = ObjectSerializer::construct());
        serializer.add_field::<_, _, protocol_core::ProtocolTypeTraits<RemoteObject>>(
            make_span::<7>(Ptr::new(rt::literal(b"result\0"))),
            result,
        );
        serializer.add_field::<_, _, protocol_core::ProtocolTypeTraits<ExceptionDetails>>(
            make_span::<17>(Ptr::new(rt::literal(b"exceptionDetails\0"))),
            exception_details,
        );
        rt::temp!(t, DispatchResponse);
        rt::base_after!(self.p(), BackendEvaluateCallback, DomainDispatcherCallback).send_if_active(
            serializer.finish(),
            {
                DispatchResponse::success(t.p());
                t.live()
            },
        );
    }

    #[inline]
    pub unsafe fn fall_through(&self) {
        rt::base_after!(self.p(), BackendEvaluateCallback, DomainDispatcherCallback).fall_through_if_active();
    }

    #[inline]
    pub unsafe fn send_failure(&self, response: Ptr<DispatchResponse>) {
        rt::dcheck!(response.is_error());
        rt::base_after!(self.p(), BackendEvaluateCallback, DomainDispatcherCallback)
            .send_if_active(unique_ptr::from_ptrrtcvoid(Ptr::null()), response);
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
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: EvaluateCallbackImplVtable {
            send_success: |p0, p1, p2| unsafe { (*p0).send_success(rt::same_bytes(p1), rt::same_bytes(p2)) },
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
        offset_to_top: -(offset_of!(EvaluateCallbackImpl, base_callback) as isize),
        type_info: ptr::null(),
        slots: DomainDispatcherCallbackVtable {
            destroy: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(EvaluateCallbackImpl, base_callback))
                    .cast::<EvaluateCallbackImpl>()
                    .destroy()
            },
            delete: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(EvaluateCallbackImpl, base_callback))
                    .cast::<EvaluateCallbackImpl>()
                    .destroy();
                rt::operator_delete(
                    Ptr::new(p0 as *mut u8).sub(offset_of!(EvaluateCallbackImpl, base_callback)).cast::<rt::c_void>(),
                );
            },
        },
    },
));

rt::forward!(EvaluateCallbackImpl as SendSuccess: send_success(&self, result: unique_ptr<RemoteObject, default_delete<RemoteObject>>, exception_details: unique_ptr<ExceptionDetails, default_delete<ExceptionDetails>>) = Self::send_success);
rt::forward!(EvaluateCallbackImpl as SendFailure: send_failure(&self, response: Ptr<DispatchResponse>) = Self::send_failure);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EvaluateParams {
    pub expression: String16,
    pub object_group: OptionalString16,
    pub include_command_line_api: optional_2<bool>,
    pub silent: optional_2<bool>,
    pub context_id: optional_2<i32>,
    pub return_by_value: optional_2<bool>,
    pub generate_preview: optional_2<bool>,
    pub user_gesture: optional_2<bool>,
    pub await_promise: optional_2<bool>,
    pub throw_on_side_effect: optional_2<bool>,
    pub timeout: optional_2<f64>,
    pub disable_breaks: optional_2<bool>,
    pub repl_mode: optional_2<bool>,
    pub allow_unsafe_eval_blocked_by_csp: optional_2<bool>,
    pub unique_context_id: OptionalString16,
    pub serialization_options: unique_ptr<SerializationOptions, default_delete<SerializationOptions>>,
}

impl EvaluateParams {
    #[inline]
    pub unsafe fn construct(&self) {
        self.m().expression = String16::new();
        self.m().object_group = OptionalString16::new();
        self.m().include_command_line_api = optional_2::<bool>::new();
        self.m().silent = optional_2::<bool>::new();
        self.m().context_id = optional_2::<i32>::new();
        self.m().return_by_value = optional_2::<bool>::new();
        self.m().generate_preview = optional_2::<bool>::new();
        self.m().user_gesture = optional_2::<bool>::new();
        self.m().await_promise = optional_2::<bool>::new();
        self.m().throw_on_side_effect = optional_2::<bool>::new();
        self.m().timeout = optional_2::<f64>::new();
        self.m().disable_breaks = optional_2::<bool>::new();
        self.m().repl_mode = optional_2::<bool>::new();
        self.m().allow_unsafe_eval_blocked_by_csp = optional_2::<bool>::new();
        self.m().unique_context_id = OptionalString16::new();
        self.m().serialization_options =
            unique_ptr::<SerializationOptions, default_delete<SerializationOptions>>::new();
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.serialization_options.destroy::<(), (), (), ()>();
        self.unique_context_id.destroy();
        self.object_group.destroy();
        self.expression.destroy();
    }
}

impl rt::Destroy for EvaluateParams {
    #[inline(always)]
    unsafe fn destroy(this: *mut EvaluateParams) { EvaluateParams::destroy(&*this) }
}

impl EvaluateParams {
    pub unsafe fn deserializer_descriptor() -> Ptr<DeserializerDescriptor> {
        if EVALUATE_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.begin() {
            EVALUATE_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC.start().construct(
                EVALUATE_PARAMS_DESERIALIZER_DESCRIPTOR_FIELDS.p().cast(),
                rt::len(EVALUATE_PARAMS_DESERIALIZER_DESCRIPTOR_FIELDS.p()),
            );
            EVALUATE_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.end();
        }
        EVALUATE_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC.p()
    }
}

rt::forward!(EvaluateParams as DeserializerDescriptor_2: deserializer_descriptor() -> Ptr<DeserializerDescriptor> = Self::deserializer_descriptor);

pub static EVALUATE_PARAMS_DESERIALIZER_DESCRIPTOR_FIELDS: rt::Const<[DeserializerDescriptorField; 16]> =
    rt::Const::new([
        DeserializerDescriptorField {
            name: span::<i8> { __data: Ptr::new(c"allowUnsafeEvalBlockedByCSP".as_ptr()), __size: 27 },
            is_optional: true,
            deserializer: Some(EvaluateParamsDeserializerDescriptorClosure::__invoke_plain),
        },
        DeserializerDescriptorField {
            name: span::<i8> { __data: Ptr::new(c"awaitPromise".as_ptr()), __size: 12 },
            is_optional: true,
            deserializer: Some(EvaluateParamsDeserializerDescriptorClosure_2::__invoke_plain),
        },
        DeserializerDescriptorField {
            name: span::<i8> { __data: Ptr::new(c"contextId".as_ptr()), __size: 9 },
            is_optional: true,
            deserializer: Some(EvaluateParamsDeserializerDescriptorClosure_3::__invoke_plain),
        },
        DeserializerDescriptorField {
            name: span::<i8> { __data: Ptr::new(c"disableBreaks".as_ptr()), __size: 13 },
            is_optional: true,
            deserializer: Some(EvaluateParamsDeserializerDescriptorClosure_4::__invoke_plain),
        },
        DeserializerDescriptorField {
            name: span::<i8> { __data: Ptr::new(c"expression".as_ptr()), __size: 10 },
            is_optional: false,
            deserializer: Some(EvaluateParamsDeserializerDescriptorClosure_5::__invoke_plain),
        },
        DeserializerDescriptorField {
            name: span::<i8> { __data: Ptr::new(c"generatePreview".as_ptr()), __size: 15 },
            is_optional: true,
            deserializer: Some(EvaluateParamsDeserializerDescriptorClosure_6::__invoke_plain),
        },
        DeserializerDescriptorField {
            name: span::<i8> { __data: Ptr::new(c"includeCommandLineAPI".as_ptr()), __size: 21 },
            is_optional: true,
            deserializer: Some(EvaluateParamsDeserializerDescriptorClosure_7::__invoke_plain),
        },
        DeserializerDescriptorField {
            name: span::<i8> { __data: Ptr::new(c"objectGroup".as_ptr()), __size: 11 },
            is_optional: true,
            deserializer: Some(EvaluateParamsDeserializerDescriptorClosure_8::__invoke_plain),
        },
        DeserializerDescriptorField {
            name: span::<i8> { __data: Ptr::new(c"replMode".as_ptr()), __size: 8 },
            is_optional: true,
            deserializer: Some(EvaluateParamsDeserializerDescriptorClosure_9::__invoke_plain),
        },
        DeserializerDescriptorField {
            name: span::<i8> { __data: Ptr::new(c"returnByValue".as_ptr()), __size: 13 },
            is_optional: true,
            deserializer: Some(EvaluateParamsDeserializerDescriptorClosure_10::__invoke_plain),
        },
        DeserializerDescriptorField {
            name: span::<i8> { __data: Ptr::new(c"serializationOptions".as_ptr()), __size: 20 },
            is_optional: true,
            deserializer: Some(EvaluateParamsDeserializerDescriptorClosure_11::__invoke_plain),
        },
        DeserializerDescriptorField {
            name: span::<i8> { __data: Ptr::new(c"silent".as_ptr()), __size: 6 },
            is_optional: true,
            deserializer: Some(EvaluateParamsDeserializerDescriptorClosure_12::__invoke_plain),
        },
        DeserializerDescriptorField {
            name: span::<i8> { __data: Ptr::new(c"throwOnSideEffect".as_ptr()), __size: 17 },
            is_optional: true,
            deserializer: Some(EvaluateParamsDeserializerDescriptorClosure_13::__invoke_plain),
        },
        DeserializerDescriptorField {
            name: span::<i8> { __data: Ptr::new(c"timeout".as_ptr()), __size: 7 },
            is_optional: true,
            deserializer: Some(EvaluateParamsDeserializerDescriptorClosure_14::__invoke_plain),
        },
        DeserializerDescriptorField {
            name: span::<i8> { __data: Ptr::new(c"uniqueContextId".as_ptr()), __size: 15 },
            is_optional: true,
            deserializer: Some(EvaluateParamsDeserializerDescriptorClosure_15::__invoke_plain),
        },
        DeserializerDescriptorField {
            name: span::<i8> { __data: Ptr::new(c"userGesture".as_ptr()), __size: 11 },
            is_optional: true,
            deserializer: Some(EvaluateParamsDeserializerDescriptorClosure_16::__invoke_plain),
        },
    ]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EvaluateParamsDeserializerDescriptorClosure {
    pub _empty: u8,
}

impl EvaluateParamsDeserializerDescriptorClosure {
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
            __obj.cast::<EvaluateParams>().allow_unsafe_eval_blocked_by_csp.p(),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EvaluateParamsDeserializerDescriptorClosure_2 {
    pub _empty: u8,
}

impl EvaluateParamsDeserializerDescriptorClosure_2 {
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
            __obj.cast::<EvaluateParams>().await_promise.p(),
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
    pub unsafe fn __invoke(__state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        rt::zeroed!(Self).call(__state, __obj)
    }

    pub unsafe fn __invoke_plain(p0: *mut DeserializerState, p1: *mut rt::c_void) -> bool {
        Self::__invoke(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn call(&self, __state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        ProtocolTypeTraitsOptional::<optional_2<i32>>::deserialize(
            __state,
            __obj.cast::<EvaluateParams>().context_id.p(),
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
            __obj.cast::<EvaluateParams>().disable_breaks.p(),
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
    pub unsafe fn __invoke(__state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        rt::zeroed!(Self).call(__state, __obj)
    }

    pub unsafe fn __invoke_plain(p0: *mut DeserializerState, p1: *mut rt::c_void) -> bool {
        Self::__invoke(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn call(&self, __state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        ProtocolTypeTraitsString16::deserialize(__state, __obj.cast::<EvaluateParams>().expression.p())
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EvaluateParamsDeserializerDescriptorClosure_6 {
    pub _empty: u8,
}

impl EvaluateParamsDeserializerDescriptorClosure_6 {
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
            __obj.cast::<EvaluateParams>().generate_preview.p(),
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
            __obj.cast::<EvaluateParams>().include_command_line_api.p(),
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
            __obj.cast::<EvaluateParams>().object_group.p(),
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
            __obj.cast::<EvaluateParams>().repl_mode.p(),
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
            __obj.cast::<EvaluateParams>().return_by_value.p(),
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
    pub unsafe fn __invoke(__state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        rt::zeroed!(Self).call(__state, __obj)
    }

    pub unsafe fn __invoke_plain(p0: *mut DeserializerState, p1: *mut rt::c_void) -> bool {
        Self::__invoke(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn call(&self, __state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        ProtocolTypeTraitsUniquePtr::<unique_ptr<SerializationOptions, default_delete<SerializationOptions>>>::deserialize(__state, __obj.cast::<EvaluateParams>().serialization_options.p())
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EvaluateParamsDeserializerDescriptorClosure_12 {
    pub _empty: u8,
}

impl EvaluateParamsDeserializerDescriptorClosure_12 {
    #[inline]
    pub unsafe fn __invoke(__state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        rt::zeroed!(Self).call(__state, __obj)
    }

    pub unsafe fn __invoke_plain(p0: *mut DeserializerState, p1: *mut rt::c_void) -> bool {
        Self::__invoke(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn call(&self, __state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        ProtocolTypeTraitsOptional::<optional_2<bool>>::deserialize(__state, __obj.cast::<EvaluateParams>().silent.p())
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EvaluateParamsDeserializerDescriptorClosure_13 {
    pub _empty: u8,
}

impl EvaluateParamsDeserializerDescriptorClosure_13 {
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
            __obj.cast::<EvaluateParams>().throw_on_side_effect.p(),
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
    pub unsafe fn __invoke(__state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        rt::zeroed!(Self).call(__state, __obj)
    }

    pub unsafe fn __invoke_plain(p0: *mut DeserializerState, p1: *mut rt::c_void) -> bool {
        Self::__invoke(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn call(&self, __state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        ProtocolTypeTraitsOptional::<optional_2<f64>>::deserialize(__state, __obj.cast::<EvaluateParams>().timeout.p())
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EvaluateParamsDeserializerDescriptorClosure_15 {
    pub _empty: u8,
}

impl EvaluateParamsDeserializerDescriptorClosure_15 {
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
            __obj.cast::<EvaluateParams>().unique_context_id.p(),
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
            __obj.cast::<EvaluateParams>().user_gesture.p(),
        )
    }
}

pub static EVALUATE_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC: rt::Late<DeserializerDescriptor> = rt::Late::zeroed();

pub static EVALUATE_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl DomainDispatcherImpl {
    pub unsafe fn evaluate(&self, dispatchable: Ptr<Dispatchable>) {
        // Prepare input parameters.
        rt::local!(deserializer, DeserializerState);
        rt::scoped(DeferredMessage::from_span(dispatchable.params())).0.make_deserializer(deserializer);
        let _deserializer = rt::guard(deserializer);
        rt::object!(params = EvaluateParams::construct());
        if !DeserializableProtocolObject::deserialize_with_value(deserializer, params) {
            self.report_invalid_params(dispatchable, deserializer);
            return;
        }
        let m_backend = self.m_backend;
        rt::object!(t = OptionalString16::construct_move(params.object_group.p()));
        rt::temp!(t_2, OptionalString16);
        rt::temp!(t_3, unique_ptr<WeakPtr, default_delete<WeakPtr>>);
        rt::temp!(t_4, unique_ptr<EvaluateCallbackImpl, default_delete<EvaluateCallbackImpl>>);
        m_backend.cast::<V8RuntimeAgentImpl>().evaluate(
            params.expression.p(),
            t,
            params.include_command_line_api,
            params.silent,
            params.context_id,
            params.return_by_value,
            params.generate_preview,
            params.user_gesture,
            params.await_promise,
            params.throw_on_side_effect,
            params.timeout,
            params.disable_breaks,
            params.repl_mode,
            params.allow_unsafe_eval_blocked_by_csp,
            {
                t_2.p().construct_move(params.unique_context_id.p());
                t_2.live()
            },
            unique_ptr::new_move(params.serialization_options.p()),
            unique_ptr::<BackendEvaluateCallback, default_delete<BackendEvaluateCallback>>::from_unique_ptr::<
                EvaluateCallbackImpl,
            >({
                *t_3.p().m() = self.weak_ptr();
                *t_4.p().m() = make_unique_with_args_evaluate_callback_impl(t_3.live(), dispatchable);
                t_4.live()
            }),
        );
    }

    pub unsafe fn get_isolate_id(&self, dispatchable: Ptr<Dispatchable>) {
        // Prepare input parameters.
        // Declare output parameters.
        rt::scoped!(String16, out_id = String16::new());
        rt::scoped!(unique_ptr<WeakPtr, default_delete<WeakPtr>>, weak = self.weak_ptr());
        rt::local!(response, DispatchResponse);
        self.m_backend.cast::<V8RuntimeAgentImpl>().get_isolate_id(response, out_id.p());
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
                    make_span::<3>(Ptr::new(rt::literal(b"id\0"))),
                    out_id.p(),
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

    pub unsafe fn get_heap_usage(&self, dispatchable: Ptr<Dispatchable>) {
        // Prepare input parameters.
        // Declare output parameters.
        let mut out_used_size = 0.0f64;
        let mut out_total_size = 0.0f64;
        let mut out_embedder_heap_used_size = 0.0f64;
        let mut out_backing_storage_size = 0.0f64;
        rt::scoped!(unique_ptr<WeakPtr, default_delete<WeakPtr>>, weak = self.weak_ptr());
        rt::local!(response, DispatchResponse);
        self.m_backend.cast::<V8RuntimeAgentImpl>().get_heap_usage(
            response,
            out_used_size.p(),
            out_total_size.p(),
            out_embedder_heap_used_size.p(),
            out_backing_storage_size.p(),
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
                serializer.add_field_2::<_, ProtocolTypeTraitsF64>(
                    make_span::<9>(Ptr::new(rt::literal(b"usedSize\0"))),
                    out_used_size.p(),
                );
                serializer.add_field_2::<_, ProtocolTypeTraitsF64>(
                    make_span::<10>(Ptr::new(rt::literal(b"totalSize\0"))),
                    out_total_size.p(),
                );
                serializer.add_field_2::<_, ProtocolTypeTraitsF64>(
                    make_span::<21>(Ptr::new(rt::literal(b"embedderHeapUsedSize\0"))),
                    out_embedder_heap_used_size.p(),
                );
                serializer.add_field_2::<_, ProtocolTypeTraitsF64>(
                    make_span::<19>(Ptr::new(rt::literal(b"backingStorageSize\0"))),
                    out_backing_storage_size.p(),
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
pub struct GetPropertiesParams {
    pub object_id: String16,
    pub own_properties: optional_2<bool>,
    pub accessor_properties_only: optional_2<bool>,
    pub generate_preview: optional_2<bool>,
    pub non_indexed_properties_only: optional_2<bool>,
}

impl GetPropertiesParams {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            object_id: String16::new(),
            own_properties: optional_2::new(),
            accessor_properties_only: optional_2::new(),
            generate_preview: optional_2::new(),
            non_indexed_properties_only: optional_2::new(),
        }
    }

    #[inline]
    pub unsafe fn destroy(&self) { self.object_id.destroy(); }
}

impl rt::Destroy for GetPropertiesParams {
    #[inline(always)]
    unsafe fn destroy(this: *mut GetPropertiesParams) { GetPropertiesParams::destroy(&*this) }
}

impl GetPropertiesParams {
    pub unsafe fn deserializer_descriptor() -> Ptr<DeserializerDescriptor> {
        if GET_PROPERTIES_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.begin() {
            GET_PROPERTIES_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC.start().construct(
                GET_PROPERTIES_PARAMS_DESERIALIZER_DESCRIPTOR_FIELDS.p().cast(),
                rt::len(GET_PROPERTIES_PARAMS_DESERIALIZER_DESCRIPTOR_FIELDS.p()),
            );
            GET_PROPERTIES_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.end();
        }
        GET_PROPERTIES_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC.p()
    }
}

rt::forward!(GetPropertiesParams as DeserializerDescriptor_2: deserializer_descriptor() -> Ptr<DeserializerDescriptor> = Self::deserializer_descriptor);

pub static GET_PROPERTIES_PARAMS_DESERIALIZER_DESCRIPTOR_FIELDS: rt::Const<[DeserializerDescriptorField; 5]> =
    rt::Const::new([
        DeserializerDescriptorField {
            name: span::<i8> { __data: Ptr::new(c"accessorPropertiesOnly".as_ptr()), __size: 22 },
            is_optional: true,
            deserializer: Some(GetPropertiesParamsDeserializerDescriptorClosure::__invoke_plain),
        },
        DeserializerDescriptorField {
            name: span::<i8> { __data: Ptr::new(c"generatePreview".as_ptr()), __size: 15 },
            is_optional: true,
            deserializer: Some(GetPropertiesParamsDeserializerDescriptorClosure_2::__invoke_plain),
        },
        DeserializerDescriptorField {
            name: span::<i8> { __data: Ptr::new(c"nonIndexedPropertiesOnly".as_ptr()), __size: 24 },
            is_optional: true,
            deserializer: Some(GetPropertiesParamsDeserializerDescriptorClosure_3::__invoke_plain),
        },
        DeserializerDescriptorField {
            name: span::<i8> { __data: Ptr::new(c"objectId".as_ptr()), __size: 8 },
            is_optional: false,
            deserializer: Some(GetPropertiesParamsDeserializerDescriptorClosure_4::__invoke_plain),
        },
        DeserializerDescriptorField {
            name: span::<i8> { __data: Ptr::new(c"ownProperties".as_ptr()), __size: 13 },
            is_optional: true,
            deserializer: Some(GetPropertiesParamsDeserializerDescriptorClosure_5::__invoke_plain),
        },
    ]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GetPropertiesParamsDeserializerDescriptorClosure {
    pub _empty: u8,
}

impl GetPropertiesParamsDeserializerDescriptorClosure {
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
            __obj.cast::<GetPropertiesParams>().accessor_properties_only.p(),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GetPropertiesParamsDeserializerDescriptorClosure_2 {
    pub _empty: u8,
}

impl GetPropertiesParamsDeserializerDescriptorClosure_2 {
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
            __obj.cast::<GetPropertiesParams>().generate_preview.p(),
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
            __obj.cast::<GetPropertiesParams>().non_indexed_properties_only.p(),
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
    pub unsafe fn __invoke(__state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        rt::zeroed!(Self).call(__state, __obj)
    }

    pub unsafe fn __invoke_plain(p0: *mut DeserializerState, p1: *mut rt::c_void) -> bool {
        Self::__invoke(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn call(&self, __state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        ProtocolTypeTraitsString16::deserialize(__state, __obj.cast::<GetPropertiesParams>().object_id.p())
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GetPropertiesParamsDeserializerDescriptorClosure_5 {
    pub _empty: u8,
}

impl GetPropertiesParamsDeserializerDescriptorClosure_5 {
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
            __obj.cast::<GetPropertiesParams>().own_properties.p(),
        )
    }
}

pub static GET_PROPERTIES_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC: rt::Late<DeserializerDescriptor> = rt::Late::zeroed();

pub static GET_PROPERTIES_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl DomainDispatcherImpl {
    pub unsafe fn get_properties(&self, dispatchable: Ptr<Dispatchable>) {
        // Prepare input parameters.
        rt::local!(deserializer, DeserializerState);
        rt::scoped(DeferredMessage::from_span(dispatchable.params())).0.make_deserializer(deserializer);
        let _deserializer = rt::guard(deserializer);
        rt::scoped!(GetPropertiesParams, params = GetPropertiesParams::new());
        if !DeserializableProtocolObject::deserialize_with_value(deserializer, params.p()) {
            self.report_invalid_params(dispatchable, deserializer);
            return;
        }
        // Declare output parameters.
        rt::scoped!(unique_ptr<VectorPropertyDescriptor, default_delete<VectorPropertyDescriptor>>, out_result = unique_ptr::<VectorPropertyDescriptor, default_delete<VectorPropertyDescriptor>>::new());
        rt::scoped!(unique_ptr<VectorInternalPropertyDescriptor, default_delete<VectorInternalPropertyDescriptor>>, out_internal_properties = unique_ptr::<VectorInternalPropertyDescriptor, default_delete<VectorInternalPropertyDescriptor>>::new());
        rt::scoped!(unique_ptr<VectorPrivatePropertyDescriptor, default_delete<VectorPrivatePropertyDescriptor>>, out_private_properties = unique_ptr::<VectorPrivatePropertyDescriptor, default_delete<VectorPrivatePropertyDescriptor>>::new());
        rt::scoped!(unique_ptr<ExceptionDetails, default_delete<ExceptionDetails>>, out_exception_details = unique_ptr::<ExceptionDetails, default_delete<ExceptionDetails>>::new());
        rt::scoped!(unique_ptr<WeakPtr, default_delete<WeakPtr>>, weak = self.weak_ptr());
        rt::local!(response, DispatchResponse);
        self.m_backend.cast::<V8RuntimeAgentImpl>().get_properties(
            response,
            params.object_id.p(),
            params.own_properties,
            params.accessor_properties_only,
            params.generate_preview,
            params.non_indexed_properties_only,
            out_result.p(),
            out_internal_properties.p(),
            out_private_properties.p(),
            out_exception_details.p(),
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
                serializer.add_field::<_, _, ProtocolTypeTraitsVector<VectorPropertyDescriptor>>(
                    make_span::<7>(Ptr::new(rt::literal(b"result\0"))),
                    out_result,
                );
                serializer.add_field::<_, _, ProtocolTypeTraitsVector<VectorInternalPropertyDescriptor>>(
                    make_span::<19>(Ptr::new(rt::literal(b"internalProperties\0"))),
                    out_internal_properties,
                );
                serializer.add_field::<_, _, ProtocolTypeTraitsVector<VectorPrivatePropertyDescriptor>>(
                    make_span::<18>(Ptr::new(rt::literal(b"privateProperties\0"))),
                    out_private_properties,
                );
                serializer.add_field::<_, _, protocol_core::ProtocolTypeTraits<ExceptionDetails>>(
                    make_span::<17>(Ptr::new(rt::literal(b"exceptionDetails\0"))),
                    out_exception_details,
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
pub struct GlobalLexicalScopeNamesParams {
    pub execution_context_id: optional_2<i32>,
}

impl GlobalLexicalScopeNamesParams {
    #[inline]
    pub unsafe fn new() -> Self { Self { execution_context_id: optional_2::new() } }

    pub unsafe fn deserializer_descriptor() -> Ptr<DeserializerDescriptor> {
        if GLOBAL_LEXICAL_SCOPE_NAMES_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.begin() {
            GLOBAL_LEXICAL_SCOPE_NAMES_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC.start().construct(
                GLOBAL_LEXICAL_SCOPE_NAMES_PARAMS_DESERIALIZER_DESCRIPTOR_FIELDS.p().cast(),
                rt::len(GLOBAL_LEXICAL_SCOPE_NAMES_PARAMS_DESERIALIZER_DESCRIPTOR_FIELDS.p()),
            );
            GLOBAL_LEXICAL_SCOPE_NAMES_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.end();
        }
        GLOBAL_LEXICAL_SCOPE_NAMES_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC.p()
    }
}

rt::forward!(GlobalLexicalScopeNamesParams as DeserializerDescriptor_2: deserializer_descriptor() -> Ptr<DeserializerDescriptor> = Self::deserializer_descriptor);

pub static GLOBAL_LEXICAL_SCOPE_NAMES_PARAMS_DESERIALIZER_DESCRIPTOR_FIELDS: rt::Const<
    [DeserializerDescriptorField; 1],
> = rt::Const::new([DeserializerDescriptorField {
    name: span::<i8> { __data: Ptr::new(c"executionContextId".as_ptr()), __size: 18 },
    is_optional: true,
    deserializer: Some(GlobalLexicalScopeNamesParamsDeserializerDescriptorClosure::__invoke_plain),
}]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GlobalLexicalScopeNamesParamsDeserializerDescriptorClosure {
    pub _empty: u8,
}

impl GlobalLexicalScopeNamesParamsDeserializerDescriptorClosure {
    #[inline]
    pub unsafe fn __invoke(__state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        rt::zeroed!(Self).call(__state, __obj)
    }

    pub unsafe fn __invoke_plain(p0: *mut DeserializerState, p1: *mut rt::c_void) -> bool {
        Self::__invoke(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn call(&self, __state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        ProtocolTypeTraitsOptional::<optional_2<i32>>::deserialize(
            __state,
            __obj.cast::<GlobalLexicalScopeNamesParams>().execution_context_id.p(),
        )
    }
}

pub static GLOBAL_LEXICAL_SCOPE_NAMES_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC: rt::Late<DeserializerDescriptor> =
    rt::Late::zeroed();

pub static GLOBAL_LEXICAL_SCOPE_NAMES_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD: rt::StaticGuard =
    rt::StaticGuard::new();

impl DomainDispatcherImpl {
    pub unsafe fn global_lexical_scope_names(&self, dispatchable: Ptr<Dispatchable>) {
        // Prepare input parameters.
        rt::local!(deserializer, DeserializerState);
        rt::scoped(DeferredMessage::from_span(dispatchable.params())).0.make_deserializer(deserializer);
        let _deserializer = rt::guard(deserializer);
        let mut params = GlobalLexicalScopeNamesParams::new();
        if !DeserializableProtocolObject::deserialize_with_value(deserializer, params.p()) {
            self.report_invalid_params(dispatchable, deserializer);
            return;
        }
        // Declare output parameters.
        rt::scoped!(UniquePtrString16Vector, out_names = UniquePtrString16Vector::new());
        rt::scoped!(unique_ptr<WeakPtr, default_delete<WeakPtr>>, weak = self.weak_ptr());
        rt::local!(response, DispatchResponse);
        self.m_backend.cast::<V8RuntimeAgentImpl>().global_lexical_scope_names(
            response,
            params.execution_context_id,
            out_names.p(),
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
                serializer.add_field::<_, _, ProtocolTypeTraitsVector<vector<String16, allocator<String16>>>>(
                    make_span::<6>(Ptr::new(rt::literal(b"names\0"))),
                    out_names,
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
pub struct QueryObjectsParams {
    pub prototype_object_id: String16,
    pub object_group: OptionalString16,
}

impl QueryObjectsParams {
    #[inline]
    pub unsafe fn new() -> Self { Self { prototype_object_id: String16::new(), object_group: OptionalString16::new() } }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.object_group.destroy();
        self.prototype_object_id.destroy();
    }
}

impl rt::Destroy for QueryObjectsParams {
    #[inline(always)]
    unsafe fn destroy(this: *mut QueryObjectsParams) { QueryObjectsParams::destroy(&*this) }
}

impl QueryObjectsParams {
    pub unsafe fn deserializer_descriptor() -> Ptr<DeserializerDescriptor> {
        if QUERY_OBJECTS_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.begin() {
            QUERY_OBJECTS_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC.start().construct(
                QUERY_OBJECTS_PARAMS_DESERIALIZER_DESCRIPTOR_FIELDS.p().cast(),
                rt::len(QUERY_OBJECTS_PARAMS_DESERIALIZER_DESCRIPTOR_FIELDS.p()),
            );
            QUERY_OBJECTS_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.end();
        }
        QUERY_OBJECTS_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC.p()
    }
}

rt::forward!(QueryObjectsParams as DeserializerDescriptor_2: deserializer_descriptor() -> Ptr<DeserializerDescriptor> = Self::deserializer_descriptor);

pub static QUERY_OBJECTS_PARAMS_DESERIALIZER_DESCRIPTOR_FIELDS: rt::Const<[DeserializerDescriptorField; 2]> =
    rt::Const::new([
        DeserializerDescriptorField {
            name: span::<i8> { __data: Ptr::new(c"objectGroup".as_ptr()), __size: 11 },
            is_optional: true,
            deserializer: Some(QueryObjectsParamsDeserializerDescriptorClosure::__invoke_plain),
        },
        DeserializerDescriptorField {
            name: span::<i8> { __data: Ptr::new(c"prototypeObjectId".as_ptr()), __size: 17 },
            is_optional: false,
            deserializer: Some(QueryObjectsParamsDeserializerDescriptorClosure_2::__invoke_plain),
        },
    ]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct QueryObjectsParamsDeserializerDescriptorClosure {
    pub _empty: u8,
}

impl QueryObjectsParamsDeserializerDescriptorClosure {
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
            __obj.cast::<QueryObjectsParams>().object_group.p(),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct QueryObjectsParamsDeserializerDescriptorClosure_2 {
    pub _empty: u8,
}

impl QueryObjectsParamsDeserializerDescriptorClosure_2 {
    #[inline]
    pub unsafe fn __invoke(__state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        rt::zeroed!(Self).call(__state, __obj)
    }

    pub unsafe fn __invoke_plain(p0: *mut DeserializerState, p1: *mut rt::c_void) -> bool {
        Self::__invoke(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn call(&self, __state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        ProtocolTypeTraitsString16::deserialize(__state, __obj.cast::<QueryObjectsParams>().prototype_object_id.p())
    }
}

pub static QUERY_OBJECTS_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC: rt::Late<DeserializerDescriptor> = rt::Late::zeroed();

pub static QUERY_OBJECTS_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl DomainDispatcherImpl {
    pub unsafe fn query_objects(&self, dispatchable: Ptr<Dispatchable>) {
        // Prepare input parameters.
        rt::local!(deserializer, DeserializerState);
        rt::scoped(DeferredMessage::from_span(dispatchable.params())).0.make_deserializer(deserializer);
        let _deserializer = rt::guard(deserializer);
        rt::scoped!(QueryObjectsParams, params = QueryObjectsParams::new());
        if !DeserializableProtocolObject::deserialize_with_value(deserializer, params.p()) {
            self.report_invalid_params(dispatchable, deserializer);
            return;
        }
        // Declare output parameters.
        rt::scoped!(unique_ptr<RemoteObject, default_delete<RemoteObject>>, out_objects = unique_ptr::<RemoteObject, default_delete<RemoteObject>>::new());
        rt::scoped!(unique_ptr<WeakPtr, default_delete<WeakPtr>>, weak = self.weak_ptr());
        rt::local!(response, DispatchResponse);
        {
            let m_backend = self.m_backend;
            rt::object!(t = OptionalString16::construct_move(params.object_group.p()));
            m_backend.cast::<V8RuntimeAgentImpl>().query_objects(
                response,
                params.prototype_object_id.p(),
                t,
                out_objects.p(),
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
                serializer.add_field::<_, _, protocol_core::ProtocolTypeTraits<RemoteObject>>(
                    make_span::<8>(Ptr::new(rt::literal(b"objects\0"))),
                    out_objects,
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
pub struct ReleaseObjectParams {
    pub object_id: String16,
}

impl ReleaseObjectParams {
    #[inline]
    pub unsafe fn new() -> Self { Self { object_id: String16::new() } }

    #[inline]
    pub unsafe fn destroy(&self) { self.object_id.destroy(); }
}

impl rt::Destroy for ReleaseObjectParams {
    #[inline(always)]
    unsafe fn destroy(this: *mut ReleaseObjectParams) { ReleaseObjectParams::destroy(&*this) }
}

impl ReleaseObjectParams {
    pub unsafe fn deserializer_descriptor() -> Ptr<DeserializerDescriptor> {
        if RELEASE_OBJECT_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.begin() {
            RELEASE_OBJECT_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC.start().construct(
                RELEASE_OBJECT_PARAMS_DESERIALIZER_DESCRIPTOR_FIELDS.p().cast(),
                rt::len(RELEASE_OBJECT_PARAMS_DESERIALIZER_DESCRIPTOR_FIELDS.p()),
            );
            RELEASE_OBJECT_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.end();
        }
        RELEASE_OBJECT_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC.p()
    }
}

rt::forward!(ReleaseObjectParams as DeserializerDescriptor_2: deserializer_descriptor() -> Ptr<DeserializerDescriptor> = Self::deserializer_descriptor);

pub static RELEASE_OBJECT_PARAMS_DESERIALIZER_DESCRIPTOR_FIELDS: rt::Const<[DeserializerDescriptorField; 1]> =
    rt::Const::new([DeserializerDescriptorField {
        name: span::<i8> { __data: Ptr::new(c"objectId".as_ptr()), __size: 8 },
        is_optional: false,
        deserializer: Some(ReleaseObjectParamsDeserializerDescriptorClosure::__invoke_plain),
    }]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReleaseObjectParamsDeserializerDescriptorClosure {
    pub _empty: u8,
}

impl ReleaseObjectParamsDeserializerDescriptorClosure {
    #[inline]
    pub unsafe fn __invoke(__state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        rt::zeroed!(Self).call(__state, __obj)
    }

    pub unsafe fn __invoke_plain(p0: *mut DeserializerState, p1: *mut rt::c_void) -> bool {
        Self::__invoke(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn call(&self, __state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        ProtocolTypeTraitsString16::deserialize(__state, __obj.cast::<ReleaseObjectParams>().object_id.p())
    }
}

pub static RELEASE_OBJECT_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC: rt::Late<DeserializerDescriptor> = rt::Late::zeroed();

pub static RELEASE_OBJECT_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl DomainDispatcherImpl {
    pub unsafe fn release_object(&self, dispatchable: Ptr<Dispatchable>) {
        // Prepare input parameters.
        rt::local!(deserializer, DeserializerState);
        rt::scoped(DeferredMessage::from_span(dispatchable.params())).0.make_deserializer(deserializer);
        let _deserializer = rt::guard(deserializer);
        rt::scoped!(ReleaseObjectParams, params = ReleaseObjectParams::new());
        if !DeserializableProtocolObject::deserialize_with_value(deserializer, params.p()) {
            self.report_invalid_params(dispatchable, deserializer);
            return;
        }
        rt::scoped!(unique_ptr<WeakPtr, default_delete<WeakPtr>>, weak = self.weak_ptr());
        rt::local!(response, DispatchResponse);
        self.m_backend.cast::<V8RuntimeAgentImpl>().release_object(response, params.object_id.p());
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
pub struct ReleaseObjectGroupParams {
    pub object_group: String16,
}

impl ReleaseObjectGroupParams {
    #[inline]
    pub unsafe fn new() -> Self { Self { object_group: String16::new() } }

    #[inline]
    pub unsafe fn destroy(&self) { self.object_group.destroy(); }
}

impl rt::Destroy for ReleaseObjectGroupParams {
    #[inline(always)]
    unsafe fn destroy(this: *mut ReleaseObjectGroupParams) { ReleaseObjectGroupParams::destroy(&*this) }
}

impl ReleaseObjectGroupParams {
    pub unsafe fn deserializer_descriptor() -> Ptr<DeserializerDescriptor> {
        if RELEASE_OBJECT_GROUP_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.begin() {
            RELEASE_OBJECT_GROUP_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC.start().construct(
                RELEASE_OBJECT_GROUP_PARAMS_DESERIALIZER_DESCRIPTOR_FIELDS.p().cast(),
                rt::len(RELEASE_OBJECT_GROUP_PARAMS_DESERIALIZER_DESCRIPTOR_FIELDS.p()),
            );
            RELEASE_OBJECT_GROUP_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.end();
        }
        RELEASE_OBJECT_GROUP_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC.p()
    }
}

rt::forward!(ReleaseObjectGroupParams as DeserializerDescriptor_2: deserializer_descriptor() -> Ptr<DeserializerDescriptor> = Self::deserializer_descriptor);

pub static RELEASE_OBJECT_GROUP_PARAMS_DESERIALIZER_DESCRIPTOR_FIELDS: rt::Const<[DeserializerDescriptorField; 1]> =
    rt::Const::new([DeserializerDescriptorField {
        name: span::<i8> { __data: Ptr::new(c"objectGroup".as_ptr()), __size: 11 },
        is_optional: false,
        deserializer: Some(ReleaseObjectGroupParamsDeserializerDescriptorClosure::__invoke_plain),
    }]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReleaseObjectGroupParamsDeserializerDescriptorClosure {
    pub _empty: u8,
}

impl ReleaseObjectGroupParamsDeserializerDescriptorClosure {
    #[inline]
    pub unsafe fn __invoke(__state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        rt::zeroed!(Self).call(__state, __obj)
    }

    pub unsafe fn __invoke_plain(p0: *mut DeserializerState, p1: *mut rt::c_void) -> bool {
        Self::__invoke(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn call(&self, __state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        ProtocolTypeTraitsString16::deserialize(__state, __obj.cast::<ReleaseObjectGroupParams>().object_group.p())
    }
}

pub static RELEASE_OBJECT_GROUP_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC: rt::Late<DeserializerDescriptor> =
    rt::Late::zeroed();

pub static RELEASE_OBJECT_GROUP_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl DomainDispatcherImpl {
    pub unsafe fn release_object_group(&self, dispatchable: Ptr<Dispatchable>) {
        // Prepare input parameters.
        rt::local!(deserializer, DeserializerState);
        rt::scoped(DeferredMessage::from_span(dispatchable.params())).0.make_deserializer(deserializer);
        let _deserializer = rt::guard(deserializer);
        rt::scoped!(ReleaseObjectGroupParams, params = ReleaseObjectGroupParams::new());
        if !DeserializableProtocolObject::deserialize_with_value(deserializer, params.p()) {
            self.report_invalid_params(dispatchable, deserializer);
            return;
        }
        rt::scoped!(unique_ptr<WeakPtr, default_delete<WeakPtr>>, weak = self.weak_ptr());
        rt::local!(response, DispatchResponse);
        self.m_backend.cast::<V8RuntimeAgentImpl>().release_object_group(response, params.object_group.p());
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

    pub unsafe fn run_if_waiting_for_debugger(&self, dispatchable: Ptr<Dispatchable>) {
        // Prepare input parameters.

        rt::scoped!(unique_ptr<WeakPtr, default_delete<WeakPtr>>, weak = self.weak_ptr());
        rt::local!(response, DispatchResponse);
        self.m_backend.cast::<V8RuntimeAgentImpl>().run_if_waiting_for_debugger(response);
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
pub struct RunScriptCallbackImpl {
    pub base_run_script_callback: RunScriptCallback,
    pub base_callback: DomainDispatcherCallback,
}

rt::derives!(RunScriptCallbackImpl, base_run_script_callback: RunScriptCallback);

impl RunScriptCallbackImpl {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<RunScriptCallbackImplVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) {
        rt::base_after!(self.p(), RunScriptCallback, DomainDispatcherCallback).destroy();
        RunScriptCallback::destroy(self);
    }

    #[inline]
    pub unsafe fn construct(
        &self,
        mut backend_impl: unique_ptr<WeakPtr, default_delete<WeakPtr>>,
        dispatchable: Ptr<Dispatchable>,
    ) {
        let _backend_impl = rt::guard(backend_impl.p());
        *self.p().cast::<RunScriptCallback>().m() = RunScriptCallback::new();
        rt::base_after!(self.p(), RunScriptCallback, DomainDispatcherCallback)
            .construct(unique_ptr::new_move(backend_impl.p()), dispatchable);
        self.m().vptr = Ptr::new(rt::table!(RUN_SCRIPT_CALLBACK_IMPL_VTABLE));
        self.m().base_callback.vptr = Ptr::new(rt::table!(RUN_SCRIPT_CALLBACK_IMPL_VTABLE, 1));
    }

    #[inline]
    pub unsafe fn send_success(
        &self,
        mut result: unique_ptr<RemoteObject, default_delete<RemoteObject>>,
        mut exception_details: unique_ptr<ExceptionDetails, default_delete<ExceptionDetails>>,
    ) {
        let _result = rt::guard(result.p());
        let _exception_details = rt::guard(exception_details.p());
        rt::object!(serializer = ObjectSerializer::construct());
        serializer.add_field::<_, _, protocol_core::ProtocolTypeTraits<RemoteObject>>(
            make_span::<7>(Ptr::new(rt::literal(b"result\0"))),
            result,
        );
        serializer.add_field::<_, _, protocol_core::ProtocolTypeTraits<ExceptionDetails>>(
            make_span::<17>(Ptr::new(rt::literal(b"exceptionDetails\0"))),
            exception_details,
        );
        rt::temp!(t, DispatchResponse);
        rt::base_after!(self.p(), RunScriptCallback, DomainDispatcherCallback).send_if_active(serializer.finish(), {
            DispatchResponse::success(t.p());
            t.live()
        });
    }

    #[inline]
    pub unsafe fn fall_through(&self) {
        rt::base_after!(self.p(), RunScriptCallback, DomainDispatcherCallback).fall_through_if_active();
    }

    #[inline]
    pub unsafe fn send_failure(&self, response: Ptr<DispatchResponse>) {
        rt::dcheck!(response.is_error());
        rt::base_after!(self.p(), RunScriptCallback, DomainDispatcherCallback)
            .send_if_active(unique_ptr::from_ptrrtcvoid(Ptr::null()), response);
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
        type_info: ptr::null(),
        slots: RunScriptCallbackImplVtable {
            send_success: |p0, p1, p2| unsafe { (*p0).send_success(rt::same_bytes(p1), rt::same_bytes(p2)) },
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
        offset_to_top: -(offset_of!(RunScriptCallbackImpl, base_callback) as isize),
        type_info: ptr::null(),
        slots: DomainDispatcherCallbackVtable {
            destroy: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(RunScriptCallbackImpl, base_callback))
                    .cast::<RunScriptCallbackImpl>()
                    .destroy()
            },
            delete: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(RunScriptCallbackImpl, base_callback))
                    .cast::<RunScriptCallbackImpl>()
                    .destroy();
                rt::operator_delete(
                    Ptr::new(p0 as *mut u8).sub(offset_of!(RunScriptCallbackImpl, base_callback)).cast::<rt::c_void>(),
                );
            },
        },
    },
));

rt::forward!(RunScriptCallbackImpl as SendSuccess: send_success(&self, result: unique_ptr<RemoteObject, default_delete<RemoteObject>>, exception_details: unique_ptr<ExceptionDetails, default_delete<ExceptionDetails>>) = Self::send_success);
rt::forward!(RunScriptCallbackImpl as SendFailure: send_failure(&self, response: Ptr<DispatchResponse>) = Self::send_failure);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunScriptParams {
    pub script_id: String16,
    pub execution_context_id: optional_2<i32>,
    pub object_group: OptionalString16,
    pub silent: optional_2<bool>,
    pub include_command_line_api: optional_2<bool>,
    pub return_by_value: optional_2<bool>,
    pub generate_preview: optional_2<bool>,
    pub await_promise: optional_2<bool>,
}

impl RunScriptParams {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            script_id: String16::new(),
            execution_context_id: optional_2::new(),
            object_group: OptionalString16::new(),
            silent: optional_2::new(),
            include_command_line_api: optional_2::new(),
            return_by_value: optional_2::new(),
            generate_preview: optional_2::new(),
            await_promise: optional_2::new(),
        }
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.object_group.destroy();
        self.script_id.destroy();
    }
}

impl rt::Destroy for RunScriptParams {
    #[inline(always)]
    unsafe fn destroy(this: *mut RunScriptParams) { RunScriptParams::destroy(&*this) }
}

impl RunScriptParams {
    pub unsafe fn deserializer_descriptor() -> Ptr<DeserializerDescriptor> {
        if RUN_SCRIPT_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.begin() {
            RUN_SCRIPT_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC.start().construct(
                RUN_SCRIPT_PARAMS_DESERIALIZER_DESCRIPTOR_FIELDS.p().cast(),
                rt::len(RUN_SCRIPT_PARAMS_DESERIALIZER_DESCRIPTOR_FIELDS.p()),
            );
            RUN_SCRIPT_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.end();
        }
        RUN_SCRIPT_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC.p()
    }
}

rt::forward!(RunScriptParams as DeserializerDescriptor_2: deserializer_descriptor() -> Ptr<DeserializerDescriptor> = Self::deserializer_descriptor);

pub static RUN_SCRIPT_PARAMS_DESERIALIZER_DESCRIPTOR_FIELDS: rt::Const<[DeserializerDescriptorField; 8]> =
    rt::Const::new([
        DeserializerDescriptorField {
            name: span::<i8> { __data: Ptr::new(c"awaitPromise".as_ptr()), __size: 12 },
            is_optional: true,
            deserializer: Some(RunScriptParamsDeserializerDescriptorClosure::__invoke_plain),
        },
        DeserializerDescriptorField {
            name: span::<i8> { __data: Ptr::new(c"executionContextId".as_ptr()), __size: 18 },
            is_optional: true,
            deserializer: Some(RunScriptParamsDeserializerDescriptorClosure_2::__invoke_plain),
        },
        DeserializerDescriptorField {
            name: span::<i8> { __data: Ptr::new(c"generatePreview".as_ptr()), __size: 15 },
            is_optional: true,
            deserializer: Some(RunScriptParamsDeserializerDescriptorClosure_3::__invoke_plain),
        },
        DeserializerDescriptorField {
            name: span::<i8> { __data: Ptr::new(c"includeCommandLineAPI".as_ptr()), __size: 21 },
            is_optional: true,
            deserializer: Some(RunScriptParamsDeserializerDescriptorClosure_4::__invoke_plain),
        },
        DeserializerDescriptorField {
            name: span::<i8> { __data: Ptr::new(c"objectGroup".as_ptr()), __size: 11 },
            is_optional: true,
            deserializer: Some(RunScriptParamsDeserializerDescriptorClosure_5::__invoke_plain),
        },
        DeserializerDescriptorField {
            name: span::<i8> { __data: Ptr::new(c"returnByValue".as_ptr()), __size: 13 },
            is_optional: true,
            deserializer: Some(RunScriptParamsDeserializerDescriptorClosure_6::__invoke_plain),
        },
        DeserializerDescriptorField {
            name: span::<i8> { __data: Ptr::new(c"scriptId".as_ptr()), __size: 8 },
            is_optional: false,
            deserializer: Some(RunScriptParamsDeserializerDescriptorClosure_7::__invoke_plain),
        },
        DeserializerDescriptorField {
            name: span::<i8> { __data: Ptr::new(c"silent".as_ptr()), __size: 6 },
            is_optional: true,
            deserializer: Some(RunScriptParamsDeserializerDescriptorClosure_8::__invoke_plain),
        },
    ]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunScriptParamsDeserializerDescriptorClosure {
    pub _empty: u8,
}

impl RunScriptParamsDeserializerDescriptorClosure {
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
            __obj.cast::<RunScriptParams>().await_promise.p(),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunScriptParamsDeserializerDescriptorClosure_2 {
    pub _empty: u8,
}

impl RunScriptParamsDeserializerDescriptorClosure_2 {
    #[inline]
    pub unsafe fn __invoke(__state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        rt::zeroed!(Self).call(__state, __obj)
    }

    pub unsafe fn __invoke_plain(p0: *mut DeserializerState, p1: *mut rt::c_void) -> bool {
        Self::__invoke(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn call(&self, __state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        ProtocolTypeTraitsOptional::<optional_2<i32>>::deserialize(
            __state,
            __obj.cast::<RunScriptParams>().execution_context_id.p(),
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
            __obj.cast::<RunScriptParams>().generate_preview.p(),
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
            __obj.cast::<RunScriptParams>().include_command_line_api.p(),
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
            __obj.cast::<RunScriptParams>().object_group.p(),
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
            __obj.cast::<RunScriptParams>().return_by_value.p(),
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
    pub unsafe fn __invoke(__state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        rt::zeroed!(Self).call(__state, __obj)
    }

    pub unsafe fn __invoke_plain(p0: *mut DeserializerState, p1: *mut rt::c_void) -> bool {
        Self::__invoke(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn call(&self, __state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        ProtocolTypeTraitsString16::deserialize(__state, __obj.cast::<RunScriptParams>().script_id.p())
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunScriptParamsDeserializerDescriptorClosure_8 {
    pub _empty: u8,
}

impl RunScriptParamsDeserializerDescriptorClosure_8 {
    #[inline]
    pub unsafe fn __invoke(__state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        rt::zeroed!(Self).call(__state, __obj)
    }

    pub unsafe fn __invoke_plain(p0: *mut DeserializerState, p1: *mut rt::c_void) -> bool {
        Self::__invoke(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn call(&self, __state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        ProtocolTypeTraitsOptional::<optional_2<bool>>::deserialize(__state, __obj.cast::<RunScriptParams>().silent.p())
    }
}

pub static RUN_SCRIPT_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC: rt::Late<DeserializerDescriptor> = rt::Late::zeroed();

pub static RUN_SCRIPT_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl DomainDispatcherImpl {
    pub unsafe fn run_script(&self, dispatchable: Ptr<Dispatchable>) {
        // Prepare input parameters.
        rt::local!(deserializer, DeserializerState);
        rt::scoped(DeferredMessage::from_span(dispatchable.params())).0.make_deserializer(deserializer);
        let _deserializer = rt::guard(deserializer);
        rt::scoped!(RunScriptParams, params = RunScriptParams::new());
        if !DeserializableProtocolObject::deserialize_with_value(deserializer, params.p()) {
            self.report_invalid_params(dispatchable, deserializer);
            return;
        }
        let m_backend = self.m_backend;
        let execution_context_id = params.execution_context_id;
        rt::object!(t = OptionalString16::construct_move(params.object_group.p()));
        rt::temp!(t_2, unique_ptr<WeakPtr, default_delete<WeakPtr>>);
        rt::temp!(t_3, unique_ptr<RunScriptCallbackImpl, default_delete<RunScriptCallbackImpl>>);
        m_backend.cast::<V8RuntimeAgentImpl>().run_script(params.script_id.p(), execution_context_id, t, params.silent, params.include_command_line_api, params.return_by_value, params.generate_preview, params.await_promise, unique_ptr::<RunScriptCallback, default_delete<RunScriptCallback>>::from_unique_ptr::<RunScriptCallbackImpl>({
            *t_2.p().m() = self.weak_ptr();
            *t_3.p().m() = make_unique_with_args_run_script_callback_impl(t_2.live(), dispatchable);
            t_3.live()
        }));
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SetCustomObjectFormatterEnabledParams {
    pub enabled: bool,
}

impl SetCustomObjectFormatterEnabledParams {
    pub unsafe fn deserializer_descriptor() -> Ptr<DeserializerDescriptor> {
        if SET_CUSTOM_OBJECT_FORMATTER_ENABLED_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.begin() {
            SET_CUSTOM_OBJECT_FORMATTER_ENABLED_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC.start().construct(
                SET_CUSTOM_OBJECT_FORMATTER_ENABLED_PARAMS_DESERIALIZER_DESCRIPTOR_FIELDS.p().cast(),
                rt::len(SET_CUSTOM_OBJECT_FORMATTER_ENABLED_PARAMS_DESERIALIZER_DESCRIPTOR_FIELDS.p()),
            );
            SET_CUSTOM_OBJECT_FORMATTER_ENABLED_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.end();
        }
        SET_CUSTOM_OBJECT_FORMATTER_ENABLED_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC.p()
    }
}

rt::forward!(SetCustomObjectFormatterEnabledParams as DeserializerDescriptor_2: deserializer_descriptor() -> Ptr<DeserializerDescriptor> = Self::deserializer_descriptor);

pub static SET_CUSTOM_OBJECT_FORMATTER_ENABLED_PARAMS_DESERIALIZER_DESCRIPTOR_FIELDS: rt::Const<
    [DeserializerDescriptorField; 1],
> = rt::Const::new([DeserializerDescriptorField {
    name: span::<i8> { __data: Ptr::new(c"enabled".as_ptr()), __size: 7 },
    is_optional: false,
    deserializer: Some(SetCustomObjectFormatterEnabledParamsDeserializerDescriptorClosure::__invoke_plain),
}]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SetCustomObjectFormatterEnabledParamsDeserializerDescriptorClosure {
    pub _empty: u8,
}

impl SetCustomObjectFormatterEnabledParamsDeserializerDescriptorClosure {
    #[inline]
    pub unsafe fn __invoke(__state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        rt::zeroed!(Self).call(__state, __obj)
    }

    pub unsafe fn __invoke_plain(p0: *mut DeserializerState, p1: *mut rt::c_void) -> bool {
        Self::__invoke(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn call(&self, __state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        ProtocolTypeTraitsBool::deserialize(__state, __obj.cast::<SetCustomObjectFormatterEnabledParams>().enabled.p())
    }
}

pub static SET_CUSTOM_OBJECT_FORMATTER_ENABLED_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC: rt::Late<DeserializerDescriptor> =
    rt::Late::zeroed();

pub static SET_CUSTOM_OBJECT_FORMATTER_ENABLED_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD: rt::StaticGuard =
    rt::StaticGuard::new();

impl DomainDispatcherImpl {
    pub unsafe fn set_custom_object_formatter_enabled(&self, dispatchable: Ptr<Dispatchable>) {
        // Prepare input parameters.
        rt::local!(deserializer, DeserializerState);
        rt::scoped(DeferredMessage::from_span(dispatchable.params())).0.make_deserializer(deserializer);
        let _deserializer = rt::guard(deserializer);
        let mut params = rt::room!(SetCustomObjectFormatterEnabledParams);
        if !DeserializableProtocolObject::deserialize_with_value(deserializer, params.p()) {
            self.report_invalid_params(dispatchable, deserializer);
            return;
        }
        rt::scoped!(unique_ptr<WeakPtr, default_delete<WeakPtr>>, weak = self.weak_ptr());
        rt::local!(response, DispatchResponse);
        self.m_backend.cast::<V8RuntimeAgentImpl>().set_custom_object_formatter_enabled(response, params.enabled);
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
pub struct SetMaxCallStackSizeToCaptureParams {
    pub size: i32,
}

impl SetMaxCallStackSizeToCaptureParams {
    pub unsafe fn deserializer_descriptor() -> Ptr<DeserializerDescriptor> {
        if SET_MAX_CALL_STACK_SIZE_TO_CAPTURE_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.begin() {
            SET_MAX_CALL_STACK_SIZE_TO_CAPTURE_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC.start().construct(
                SET_MAX_CALL_STACK_SIZE_TO_CAPTURE_PARAMS_DESERIALIZER_DESCRIPTOR_FIELDS.p().cast(),
                rt::len(SET_MAX_CALL_STACK_SIZE_TO_CAPTURE_PARAMS_DESERIALIZER_DESCRIPTOR_FIELDS.p()),
            );
            SET_MAX_CALL_STACK_SIZE_TO_CAPTURE_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.end();
        }
        SET_MAX_CALL_STACK_SIZE_TO_CAPTURE_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC.p()
    }
}

rt::forward!(SetMaxCallStackSizeToCaptureParams as DeserializerDescriptor_2: deserializer_descriptor() -> Ptr<DeserializerDescriptor> = Self::deserializer_descriptor);

pub static SET_MAX_CALL_STACK_SIZE_TO_CAPTURE_PARAMS_DESERIALIZER_DESCRIPTOR_FIELDS: rt::Const<
    [DeserializerDescriptorField; 1],
> = rt::Const::new([DeserializerDescriptorField {
    name: span::<i8> { __data: Ptr::new(c"size".as_ptr()), __size: 4 },
    is_optional: false,
    deserializer: Some(SetMaxCallStackSizeToCaptureParamsDeserializerDescriptorClosure::__invoke_plain),
}]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SetMaxCallStackSizeToCaptureParamsDeserializerDescriptorClosure {
    pub _empty: u8,
}

impl SetMaxCallStackSizeToCaptureParamsDeserializerDescriptorClosure {
    #[inline]
    pub unsafe fn __invoke(__state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        rt::zeroed!(Self).call(__state, __obj)
    }

    pub unsafe fn __invoke_plain(p0: *mut DeserializerState, p1: *mut rt::c_void) -> bool {
        Self::__invoke(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn call(&self, __state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        ProtocolTypeTraitsI32::deserialize(__state, __obj.cast::<SetMaxCallStackSizeToCaptureParams>().size.p())
    }
}

pub static SET_MAX_CALL_STACK_SIZE_TO_CAPTURE_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC: rt::Late<DeserializerDescriptor> =
    rt::Late::zeroed();

pub static SET_MAX_CALL_STACK_SIZE_TO_CAPTURE_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD: rt::StaticGuard =
    rt::StaticGuard::new();

impl DomainDispatcherImpl {
    pub unsafe fn set_max_call_stack_size_to_capture(&self, dispatchable: Ptr<Dispatchable>) {
        // Prepare input parameters.
        rt::local!(deserializer, DeserializerState);
        rt::scoped(DeferredMessage::from_span(dispatchable.params())).0.make_deserializer(deserializer);
        let _deserializer = rt::guard(deserializer);
        let mut params = rt::room!(SetMaxCallStackSizeToCaptureParams);
        if !DeserializableProtocolObject::deserialize_with_value(deserializer, params.p()) {
            self.report_invalid_params(dispatchable, deserializer);
            return;
        }
        rt::scoped!(unique_ptr<WeakPtr, default_delete<WeakPtr>>, weak = self.weak_ptr());
        rt::local!(response, DispatchResponse);
        self.m_backend.cast::<V8RuntimeAgentImpl>().set_max_call_stack_size_to_capture(response, params.size);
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
pub struct TerminateExecutionCallbackImpl {
    pub base_terminate_execution_callback: TerminateExecutionCallback,
    pub base_callback: DomainDispatcherCallback,
}

rt::derives!(TerminateExecutionCallbackImpl, base_terminate_execution_callback: TerminateExecutionCallback);

impl TerminateExecutionCallbackImpl {
    #[inline(always)]
    pub unsafe fn delete(&self) {
        ((*self.p().cast::<Ptr<TerminateExecutionCallbackImplVtable>>()).delete)(self.p().raw())
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        rt::base_after!(self.p(), TerminateExecutionCallback, DomainDispatcherCallback).destroy();
        TerminateExecutionCallback::destroy(self);
    }

    #[inline]
    pub unsafe fn construct(
        &self,
        mut backend_impl: unique_ptr<WeakPtr, default_delete<WeakPtr>>,
        dispatchable: Ptr<Dispatchable>,
    ) {
        let _backend_impl = rt::guard(backend_impl.p());
        *self.p().cast::<TerminateExecutionCallback>().m() = TerminateExecutionCallback::new();
        rt::base_after!(self.p(), TerminateExecutionCallback, DomainDispatcherCallback)
            .construct(unique_ptr::new_move(backend_impl.p()), dispatchable);
        self.m().vptr = Ptr::new(rt::table!(TERMINATE_EXECUTION_CALLBACK_IMPL_VTABLE));
        self.m().base_callback.vptr = Ptr::new(rt::table!(TERMINATE_EXECUTION_CALLBACK_IMPL_VTABLE, 1));
    }

    #[inline]
    pub unsafe fn send_success(&self) {
        rt::object!(serializer = ObjectSerializer::construct());
        rt::temp!(t, DispatchResponse);
        rt::base_after!(self.p(), TerminateExecutionCallback, DomainDispatcherCallback).send_if_active(
            serializer.finish(),
            {
                DispatchResponse::success(t.p());
                t.live()
            },
        );
    }

    #[inline]
    pub unsafe fn fall_through(&self) {
        rt::base_after!(self.p(), TerminateExecutionCallback, DomainDispatcherCallback).fall_through_if_active();
    }

    #[inline]
    pub unsafe fn send_failure(&self, response: Ptr<DispatchResponse>) {
        rt::dcheck!(response.is_error());
        rt::base_after!(self.p(), TerminateExecutionCallback, DomainDispatcherCallback)
            .send_if_active(unique_ptr::from_ptrrtcvoid(Ptr::null()), response);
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
        type_info: ptr::null(),
        slots: TerminateExecutionCallbackImplVtable {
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
        offset_to_top: -(offset_of!(TerminateExecutionCallbackImpl, base_callback) as isize),
        type_info: ptr::null(),
        slots: DomainDispatcherCallbackVtable {
            destroy: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(TerminateExecutionCallbackImpl, base_callback))
                    .cast::<TerminateExecutionCallbackImpl>()
                    .destroy()
            },
            delete: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(TerminateExecutionCallbackImpl, base_callback))
                    .cast::<TerminateExecutionCallbackImpl>()
                    .destroy();
                rt::operator_delete(
                    Ptr::new(p0 as *mut u8)
                        .sub(offset_of!(TerminateExecutionCallbackImpl, base_callback))
                        .cast::<rt::c_void>(),
                );
            },
        },
    },
));

impl DomainDispatcherImpl {
    pub unsafe fn terminate_execution(&self, dispatchable: Ptr<Dispatchable>) {
        // Prepare input parameters.

        self.m_backend.cast::<V8RuntimeAgentImpl>().terminate_execution(unique_ptr::<
            TerminateExecutionCallback,
            default_delete<TerminateExecutionCallback>,
        >::from_unique_ptr(Ptr::to(
            &mut rt::scoped(make_unique_with_args_terminate_execution_callback_impl(
                Ptr::to(&mut rt::scoped(self.weak_ptr()).0),
                dispatchable,
            ))
            .0,
        )));
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AddBindingParams {
    pub name: String16,
    pub execution_context_id: optional_2<i32>,
    pub execution_context_name: OptionalString16,
}

impl AddBindingParams {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            name: String16::new(),
            execution_context_id: optional_2::new(),
            execution_context_name: OptionalString16::new(),
        }
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.execution_context_name.destroy();
        self.name.destroy();
    }
}

impl rt::Destroy for AddBindingParams {
    #[inline(always)]
    unsafe fn destroy(this: *mut AddBindingParams) { AddBindingParams::destroy(&*this) }
}

impl AddBindingParams {
    pub unsafe fn deserializer_descriptor() -> Ptr<DeserializerDescriptor> {
        if ADD_BINDING_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.begin() {
            ADD_BINDING_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC.start().construct(
                ADD_BINDING_PARAMS_DESERIALIZER_DESCRIPTOR_FIELDS.p().cast(),
                rt::len(ADD_BINDING_PARAMS_DESERIALIZER_DESCRIPTOR_FIELDS.p()),
            );
            ADD_BINDING_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.end();
        }
        ADD_BINDING_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC.p()
    }
}

rt::forward!(AddBindingParams as DeserializerDescriptor_2: deserializer_descriptor() -> Ptr<DeserializerDescriptor> = Self::deserializer_descriptor);

pub static ADD_BINDING_PARAMS_DESERIALIZER_DESCRIPTOR_FIELDS: rt::Const<[DeserializerDescriptorField; 3]> =
    rt::Const::new([
        DeserializerDescriptorField {
            name: span::<i8> { __data: Ptr::new(c"executionContextId".as_ptr()), __size: 18 },
            is_optional: true,
            deserializer: Some(AddBindingParamsDeserializerDescriptorClosure::__invoke_plain),
        },
        DeserializerDescriptorField {
            name: span::<i8> { __data: Ptr::new(c"executionContextName".as_ptr()), __size: 20 },
            is_optional: true,
            deserializer: Some(AddBindingParamsDeserializerDescriptorClosure_2::__invoke_plain),
        },
        DeserializerDescriptorField {
            name: span::<i8> { __data: Ptr::new(c"name".as_ptr()), __size: 4 },
            is_optional: false,
            deserializer: Some(AddBindingParamsDeserializerDescriptorClosure_3::__invoke_plain),
        },
    ]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AddBindingParamsDeserializerDescriptorClosure {
    pub _empty: u8,
}

impl AddBindingParamsDeserializerDescriptorClosure {
    #[inline]
    pub unsafe fn __invoke(__state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        rt::zeroed!(Self).call(__state, __obj)
    }

    pub unsafe fn __invoke_plain(p0: *mut DeserializerState, p1: *mut rt::c_void) -> bool {
        Self::__invoke(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn call(&self, __state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        ProtocolTypeTraitsOptional::<optional_2<i32>>::deserialize(
            __state,
            __obj.cast::<AddBindingParams>().execution_context_id.p(),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AddBindingParamsDeserializerDescriptorClosure_2 {
    pub _empty: u8,
}

impl AddBindingParamsDeserializerDescriptorClosure_2 {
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
            __obj.cast::<AddBindingParams>().execution_context_name.p(),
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
    pub unsafe fn __invoke(__state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        rt::zeroed!(Self).call(__state, __obj)
    }

    pub unsafe fn __invoke_plain(p0: *mut DeserializerState, p1: *mut rt::c_void) -> bool {
        Self::__invoke(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn call(&self, __state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        ProtocolTypeTraitsString16::deserialize(__state, __obj.cast::<AddBindingParams>().name.p())
    }
}

pub static ADD_BINDING_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC: rt::Late<DeserializerDescriptor> = rt::Late::zeroed();

pub static ADD_BINDING_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl DomainDispatcherImpl {
    pub unsafe fn add_binding(&self, dispatchable: Ptr<Dispatchable>) {
        // Prepare input parameters.
        rt::local!(deserializer, DeserializerState);
        rt::scoped(DeferredMessage::from_span(dispatchable.params())).0.make_deserializer(deserializer);
        let _deserializer = rt::guard(deserializer);
        rt::scoped!(AddBindingParams, params = AddBindingParams::new());
        if !DeserializableProtocolObject::deserialize_with_value(deserializer, params.p()) {
            self.report_invalid_params(dispatchable, deserializer);
            return;
        }
        rt::scoped!(unique_ptr<WeakPtr, default_delete<WeakPtr>>, weak = self.weak_ptr());
        rt::local!(response, DispatchResponse);
        {
            let m_backend = self.m_backend;
            let execution_context_id = params.execution_context_id;
            rt::object!(t = OptionalString16::construct_move(params.execution_context_name.p()));
            m_backend.cast::<V8RuntimeAgentImpl>().add_binding_string16(
                response,
                params.name.p(),
                execution_context_id,
                t,
            );
        }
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
pub struct RemoveBindingParams {
    pub name: String16,
}

impl RemoveBindingParams {
    #[inline]
    pub unsafe fn new() -> Self { Self { name: String16::new() } }

    #[inline]
    pub unsafe fn destroy(&self) { self.name.destroy(); }
}

impl rt::Destroy for RemoveBindingParams {
    #[inline(always)]
    unsafe fn destroy(this: *mut RemoveBindingParams) { RemoveBindingParams::destroy(&*this) }
}

impl RemoveBindingParams {
    pub unsafe fn deserializer_descriptor() -> Ptr<DeserializerDescriptor> {
        if REMOVE_BINDING_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.begin() {
            REMOVE_BINDING_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC.start().construct(
                REMOVE_BINDING_PARAMS_DESERIALIZER_DESCRIPTOR_FIELDS.p().cast(),
                rt::len(REMOVE_BINDING_PARAMS_DESERIALIZER_DESCRIPTOR_FIELDS.p()),
            );
            REMOVE_BINDING_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.end();
        }
        REMOVE_BINDING_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC.p()
    }
}

rt::forward!(RemoveBindingParams as DeserializerDescriptor_2: deserializer_descriptor() -> Ptr<DeserializerDescriptor> = Self::deserializer_descriptor);

pub static REMOVE_BINDING_PARAMS_DESERIALIZER_DESCRIPTOR_FIELDS: rt::Const<[DeserializerDescriptorField; 1]> =
    rt::Const::new([DeserializerDescriptorField {
        name: span::<i8> { __data: Ptr::new(c"name".as_ptr()), __size: 4 },
        is_optional: false,
        deserializer: Some(RemoveBindingParamsDeserializerDescriptorClosure::__invoke_plain),
    }]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RemoveBindingParamsDeserializerDescriptorClosure {
    pub _empty: u8,
}

impl RemoveBindingParamsDeserializerDescriptorClosure {
    #[inline]
    pub unsafe fn __invoke(__state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        rt::zeroed!(Self).call(__state, __obj)
    }

    pub unsafe fn __invoke_plain(p0: *mut DeserializerState, p1: *mut rt::c_void) -> bool {
        Self::__invoke(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn call(&self, __state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        ProtocolTypeTraitsString16::deserialize(__state, __obj.cast::<RemoveBindingParams>().name.p())
    }
}

pub static REMOVE_BINDING_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC: rt::Late<DeserializerDescriptor> = rt::Late::zeroed();

pub static REMOVE_BINDING_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl DomainDispatcherImpl {
    pub unsafe fn remove_binding(&self, dispatchable: Ptr<Dispatchable>) {
        // Prepare input parameters.
        rt::local!(deserializer, DeserializerState);
        rt::scoped(DeferredMessage::from_span(dispatchable.params())).0.make_deserializer(deserializer);
        let _deserializer = rt::guard(deserializer);
        rt::scoped!(RemoveBindingParams, params = RemoveBindingParams::new());
        if !DeserializableProtocolObject::deserialize_with_value(deserializer, params.p()) {
            self.report_invalid_params(dispatchable, deserializer);
            return;
        }
        rt::scoped!(unique_ptr<WeakPtr, default_delete<WeakPtr>>, weak = self.weak_ptr());
        rt::local!(response, DispatchResponse);
        self.m_backend.cast::<V8RuntimeAgentImpl>().remove_binding(response, params.name.p());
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
pub struct GetExceptionDetailsParams {
    pub error_object_id: String16,
}

impl GetExceptionDetailsParams {
    #[inline]
    pub unsafe fn new() -> Self { Self { error_object_id: String16::new() } }

    #[inline]
    pub unsafe fn destroy(&self) { self.error_object_id.destroy(); }
}

impl rt::Destroy for GetExceptionDetailsParams {
    #[inline(always)]
    unsafe fn destroy(this: *mut GetExceptionDetailsParams) { GetExceptionDetailsParams::destroy(&*this) }
}

impl GetExceptionDetailsParams {
    pub unsafe fn deserializer_descriptor() -> Ptr<DeserializerDescriptor> {
        if GET_EXCEPTION_DETAILS_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.begin() {
            GET_EXCEPTION_DETAILS_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC.start().construct(
                GET_EXCEPTION_DETAILS_PARAMS_DESERIALIZER_DESCRIPTOR_FIELDS.p().cast(),
                rt::len(GET_EXCEPTION_DETAILS_PARAMS_DESERIALIZER_DESCRIPTOR_FIELDS.p()),
            );
            GET_EXCEPTION_DETAILS_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD.end();
        }
        GET_EXCEPTION_DETAILS_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC.p()
    }
}

rt::forward!(GetExceptionDetailsParams as DeserializerDescriptor_2: deserializer_descriptor() -> Ptr<DeserializerDescriptor> = Self::deserializer_descriptor);

pub static GET_EXCEPTION_DETAILS_PARAMS_DESERIALIZER_DESCRIPTOR_FIELDS: rt::Const<[DeserializerDescriptorField; 1]> =
    rt::Const::new([DeserializerDescriptorField {
        name: span::<i8> { __data: Ptr::new(c"errorObjectId".as_ptr()), __size: 13 },
        is_optional: false,
        deserializer: Some(GetExceptionDetailsParamsDeserializerDescriptorClosure::__invoke_plain),
    }]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GetExceptionDetailsParamsDeserializerDescriptorClosure {
    pub _empty: u8,
}

impl GetExceptionDetailsParamsDeserializerDescriptorClosure {
    #[inline]
    pub unsafe fn __invoke(__state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        rt::zeroed!(Self).call(__state, __obj)
    }

    pub unsafe fn __invoke_plain(p0: *mut DeserializerState, p1: *mut rt::c_void) -> bool {
        Self::__invoke(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn call(&self, __state: Ptr<DeserializerState>, __obj: Ptr<rt::c_void>) -> bool {
        ProtocolTypeTraitsString16::deserialize(__state, __obj.cast::<GetExceptionDetailsParams>().error_object_id.p())
    }
}

pub static GET_EXCEPTION_DETAILS_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC: rt::Late<DeserializerDescriptor> =
    rt::Late::zeroed();

pub static GET_EXCEPTION_DETAILS_PARAMS_DESERIALIZER_DESCRIPTOR_S_DESC_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl DomainDispatcherImpl {
    pub unsafe fn get_exception_details(&self, dispatchable: Ptr<Dispatchable>) {
        // Prepare input parameters.
        rt::local!(deserializer, DeserializerState);
        rt::scoped(DeferredMessage::from_span(dispatchable.params())).0.make_deserializer(deserializer);
        let _deserializer = rt::guard(deserializer);
        rt::scoped!(GetExceptionDetailsParams, params = GetExceptionDetailsParams::new());
        if !DeserializableProtocolObject::deserialize_with_value(deserializer, params.p()) {
            self.report_invalid_params(dispatchable, deserializer);
            return;
        }
        // Declare output parameters.
        rt::scoped!(unique_ptr<ExceptionDetails, default_delete<ExceptionDetails>>, out_exception_details = unique_ptr::<ExceptionDetails, default_delete<ExceptionDetails>>::new());
        rt::scoped!(unique_ptr<WeakPtr, default_delete<WeakPtr>>, weak = self.weak_ptr());
        rt::local!(response, DispatchResponse);
        self.m_backend.cast::<V8RuntimeAgentImpl>().get_exception_details(
            response,
            params.error_object_id.p(),
            out_exception_details.p(),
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
                serializer.add_field::<_, _, protocol_core::ProtocolTypeTraits<ExceptionDetails>>(
                    make_span::<17>(Ptr::new(rt::literal(b"exceptionDetails\0"))),
                    out_exception_details,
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

/// This helper method (with a static map of redirects) is used from Dispatcher::wire
/// immediately below.
pub unsafe fn sorted_redirects() -> Ptr<VectorU8PairU8> {
    if SORTED_REDIRECTS_REDIRECTS_GUARD.begin() {
        let redirects = rt::new_at(
            rt::operator_new(size_of::<VectorU8PairU8>()).cast::<VectorU8PairU8>(),
            VectorU8PairU8::from_initializer_list_initializer_list(InitializerListU8::of(&[pair::with_u1(
                span_from(c"Runtime.setAsyncCallStackDepth".p()),
                span_from(c"Debugger.setAsyncCallStackDepth".p()),
            )])),
        );
        *SORTED_REDIRECTS_REDIRECTS.p().m() = redirects;
        SORTED_REDIRECTS_REDIRECTS_GUARD.end();
    }
    *SORTED_REDIRECTS_REDIRECTS.p()
}

pub static SORTED_REDIRECTS_REDIRECTS: rt::Global<Ptr<VectorU8PairU8>> = rt::Global::zeroed();

pub static SORTED_REDIRECTS_REDIRECTS_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl Dispatcher {
    pub unsafe fn wire(uber: Ptr<UberDispatcher>, backend: Ptr<Backend>) {
        rt::scoped!(unique_ptr<DomainDispatcherImpl, default_delete<DomainDispatcherImpl>>, dispatcher = make_unique_domain_dispatcher_impl_5(uber.channel(), backend));
        uber.wire_backend(
            span_from(c"Runtime".p()),
            sorted_redirects(),
            unique_ptr::<DomainDispatcher, default_delete<DomainDispatcher>>::from_unique_ptr(dispatcher.p()),
        );
    }
}

#[cfg(feature = "libv8.so")]
#[path = "../../../../embed/gen/src/inspector/protocol/Runtime.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
