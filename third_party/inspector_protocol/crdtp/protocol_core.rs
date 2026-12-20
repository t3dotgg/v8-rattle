// Copyright 2020 The Chromium Authors
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From third_party/inspector_protocol/crdtp/protocol_core.cc, third_party/inspector_protocol/crdtp/protocol_core.h

use crate::experimental::fuzztests::modules_fuzztest::Destroy;
use crate::experimental::redline::core_::tunable::Call;
use crate::gen_::src::inspector::protocol::{Debugger, Protocol, Runtime};
use crate::gen_::src::inspector::protocol::Console::{AppendSerialized, ConsoleMessage};
use crate::gen_::src::inspector::protocol::Debugger::{
    BreakLocation, CallFrame, Construct, DebugSymbols, Location, LocationRange, New, ResolvedBreakpoint, Scope,
    ScriptPosition, SearchMatch, WasmDisassemblyChunk,
};
use crate::gen_::src::inspector::protocol::HeapProfiler::{
    SamplingHeapProfile, SamplingHeapProfileNode, SamplingHeapProfileSample,
};
use crate::gen_::src::inspector::protocol::Profiler::{
    CoverageRange, FunctionCoverage, PositionTickInfo, Profile, ProfileNode, ScriptCoverage,
};
use crate::gen_::src::inspector::protocol::Protocol::{DictionaryValue, Value};
use crate::gen_::src::inspector::protocol::Runtime::{
    CallArgument, CustomPreview, DeepSerializedValue, EntryPreview, ExceptionDetails, ExecutionContextDescription,
    InternalPropertyDescriptor, ObjectPreview, PrivatePropertyDescriptor, PropertyDescriptor, PropertyPreview,
    RemoteObject, SerializationOptions, StackTrace, StackTraceId,
};
use crate::gen_::src::inspector::protocol::Schema::Domain;
use crate::include::v8_inspector;
use crate::lib::iterator::__wrap_iter;
use crate::lib::memory::{
    Construct_3, Reset, UniquePtrDeferredMessage, UniquePtrDictionaryValue, UniquePtrI32Vector,
    UniquePtrIncomingDeferredMessage, UniquePtrOutgoingDeferredMessage, UniquePtrSerializable, UniquePtrStackTrace_2,
    allocator, allocator_traits, default_delete, make_unique, make_unique_with_args_2, make_unique_with_args_move_4,
    shared_ptr, unique_ptr,
};
use crate::lib::optional::{
    OptionalMoveBaseString16, __optional_destruct_base, __optional_move_base, __optional_storage_base, optional,
    optional_2,
};
use crate::lib::span::span;
use crate::lib::split_buffer::__split_buffer;
use crate::lib::string::{add_str_move, basic_string};
use crate::lib::tuple::{IGNORE_STATIC, __ignore_type};
use crate::lib::vector::{VectorI32Allocator, VectorI8SpanAllocator, VectorString16Allocator, VectorWasmType, vector};
use crate::src::copies::lib::algorithm::lower_bound_deserializer_descriptor_field;
use crate::src::copies::lib::memory::make_unique_incoming_deferred_message;
use crate::src::d8::d8_platforms;
use crate::src::inspector::string_16::String16;
use crate::src::inspector::string_util::ProtocolTypeTraitsString16;
use crate::third_party::inspector_protocol::crdtp::cbor::{
    CBORTokenTag, CBORTokenizer, EnvelopeEncoder, encode_double, encode_false, encode_indefinite_length_array_start,
    encode_indefinite_length_map_start, encode_int32, encode_stop, encode_string8, encode_true,
};
use crate::third_party::inspector_protocol::crdtp::serializable::{Serializable, SerializableVtable};
use crate::third_party::inspector_protocol::crdtp::span::{span_equals_i8, span_less_than_i8};
use crate::third_party::inspector_protocol::crdtp::status::{Error, Status, StatusOr};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeserializerState {
    pub storage: shared_ptr<VectorWasmType, *const VectorWasmType>,
    pub tokenizer: CBORTokenizer,
    pub status: Status,
    pub field_path: VectorI8SpanAllocator,
}

impl DeserializerState {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        VectorI8SpanAllocator::destroy(&raw mut (*this).field_path);
        CBORTokenizer::destroy(&raw mut (*this).tokenizer);
        shared_ptr::<VectorWasmType, *const VectorWasmType>::destroy(&raw mut (*this).storage);
    }

    #[inline]
    pub unsafe fn storage(this: *const Self) -> *const shared_ptr<VectorWasmType, *const VectorWasmType> {
        &raw const (*this).storage
    }

    #[inline]
    pub unsafe fn tokenizer(this: *mut Self) -> *mut CBORTokenizer { &raw mut (*this).tokenizer }
}

impl rt::Destroy for DeserializerState {
    #[inline(always)]
    unsafe fn destroy(this: *mut DeserializerState) { DeserializerState::destroy(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProtocolTypeTraitsBool {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProtocolTypeTraitsI32 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProtocolTypeTraitsF64 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ContainerSerializer {
    pub bytes: *mut VectorWasmType,
    pub envelope: EnvelopeEncoder,
}

impl ContainerSerializer {
    #[inline]
    pub unsafe fn add_field<T: Copy, U: Copy>(this: *mut Self, field_name: span<i8, *const i8>, value: *const T)
    where
        U: Serialize<T>,
    {
        encode_string8(
            span::<u8, *const u8>::with_first(field_name.data() as *const u8, field_name.size()),
            (*this).bytes,
        );
        <U as Serialize<T>>::serialize(*value, (*this).bytes);
    }

    #[inline]
    pub unsafe fn add_field_2<T: Copy, U: Copy>(this: *mut Self, field_name: span<i8, *const i8>, value: *const T)
    where
        U: Protocol::Serialize<T>,
    {
        encode_string8(
            span::<u8, *const u8>::with_first(field_name.data() as *const u8, field_name.size()),
            (*this).bytes,
        );
        <U as Protocol::Serialize<T>>::serialize(value, (*this).bytes);
    }

    #[inline]
    pub unsafe fn add_field_optional_2<T: Copy, U: Copy>(
        this: *mut Self,
        field_name: span<i8, *const i8>,
        value: *const optional<T>,
    ) where
        U: Serialize<T>,
    {
        if !(*value).base.base.base.base.base.has_value() {
            return;
        }
        Self::add_field::<T, U>(this, field_name, optional::<T>::value(value));
    }

    #[inline]
    pub unsafe fn add_field_optional<T: Copy, U: Copy>(
        this: *mut Self,
        field_name: span<i8, *const i8>,
        value: *const optional_2<T, __optional_move_base<T, __optional_destruct_base<T>>>,
    ) where
        U: Protocol::Serialize<T>,
    {
        if !__optional_storage_base::<T, __optional_destruct_base<T>>::has_value_2(
            &raw const (*value).base.base.base.base.base,
        ) {
            return;
        }
        Self::add_field_2::<T, U>(
            this,
            field_name,
            optional_2::<T, __optional_move_base<T, __optional_destruct_base<T>>>::value(value),
        );
    }

    #[inline]
    pub unsafe fn add_field_unique_ptr<T: Copy, U: Copy>(
        this: *mut Self,
        field_name: span<i8, *const i8>,
        value: unique_ptr<T, default_delete<T>>,
    ) where
        U: Protocol::Serialize<T>,
    {
        if !value.to_bool() {
            return;
        }
        Self::add_field_2::<T, U>(this, field_name, value.deref());
    }

    #[inline]
    pub unsafe fn add_field_dictionary_value(
        this: *mut Self,
        field_name: span<i8, *const i8>,
        value: *const DictionaryValue,
    ) {
        encode_string8(
            span::<u8, *const u8>::with_first(field_name.data() as *const u8, field_name.size()),
            (*this).bytes,
        );
        Protocol::ProtocolTypeTraits::<DictionaryValue>::serialize(value as *const Value, (*this).bytes);
    }

    #[inline]
    pub unsafe fn add_field_unique_ptr_dictionary_value(
        this: *mut Self,
        field_name: span<i8, *const i8>,
        value: UniquePtrDictionaryValue,
    ) {
        if !value.to_bool() {
            return;
        }
        Self::add_field_dictionary_value(this, field_name, value.deref());
    }
}

pub trait AddField<T, T_2, U>: Sized {
    unsafe fn add_field(this: *mut ContainerSerializer, field_name: span<i8, *const i8>, value: T);
}

impl<T: Copy, U: Copy> AddField<*const T, T, U> for ContainerSerializer
where
    U: Protocol::Serialize<T>,
{
    #[inline(always)]
    unsafe fn add_field(this: *mut Self, field_name: span<i8, *const i8>, value: *const T) {
        ContainerSerializer::add_field_2::<T, U>(this, field_name, value)
    }
}

impl<T: Copy, U: Copy> AddField<unique_ptr<T, default_delete<T>>, T, U> for ContainerSerializer
where
    U: Protocol::Serialize<T>,
{
    #[inline(always)]
    unsafe fn add_field(this: *mut Self, field_name: span<i8, *const i8>, value: unique_ptr<T, default_delete<T>>) {
        ContainerSerializer::add_field_unique_ptr::<T, U>(this, field_name, value)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectSerializer {
    pub owned_bytes: VectorWasmType,
    pub serializer: ContainerSerializer,
}

impl ObjectSerializer {
    #[inline]
    pub unsafe fn add_field_2<T: Copy, U: Copy>(this: *mut Self, name: span<i8, *const i8>, field: *const T)
    where
        U: Serialize<T>,
    {
        ContainerSerializer::add_field::<T, U>(&raw mut (*this).serializer, name, field);
    }

    #[inline]
    pub unsafe fn add_field_optional<T: Copy, U: Copy>(
        this: *mut Self,
        name: span<i8, *const i8>,
        field: *const optional<T>,
    ) where
        U: Serialize<T>,
    {
        ContainerSerializer::add_field_optional_2::<T, U>(&raw mut (*this).serializer, name, field);
    }

    #[inline]
    pub unsafe fn add_field_optional_2<T: Copy, U: Copy>(
        this: *mut Self,
        name: span<i8, *const i8>,
        field: *const optional_2<T, __optional_move_base<T, __optional_destruct_base<T>>>,
    ) where
        U: Protocol::Serialize<T>,
    {
        ContainerSerializer::add_field_optional::<T, U>(&raw mut (*this).serializer, name, field);
    }

    #[inline]
    pub unsafe fn add_field<T: Copy, U: Copy, V: Copy>(this: *mut Self, name: span<i8, *const i8>, field: T)
    where
        ContainerSerializer: AddField<T, U, V>,
    {
        <ContainerSerializer as AddField<T, U, V>>::add_field(&raw mut (*this).serializer, name, field);
    }

    #[inline]
    pub unsafe fn add_field_dictionary_value(
        this: *mut Self,
        name: span<i8, *const i8>,
        field: UniquePtrDictionaryValue,
    ) {
        ContainerSerializer::add_field_unique_ptr_dictionary_value(&raw mut (*this).serializer, name, field);
    }
}

impl rt::Destroy for ObjectSerializer {
    #[inline(always)]
    unsafe fn destroy(this: *mut ObjectSerializer) { ObjectSerializer::destroy(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeserializerDescriptor {
    pub fields: *const DeserializerDescriptorField,
    pub field_count: usize,
    pub mandatory_field_mask: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeserializerDescriptorField {
    pub name: span<i8, *const i8>,
    pub is_optional: bool,
    pub deserializer: Option<unsafe fn(*mut DeserializerState, *mut rt::c_void) -> bool>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProtocolTypeTraitsVector<T> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<T>,
}

impl<T: Copy> ProtocolTypeTraitsVector<vector<T, allocator<T>>> {
    #[inline]
    pub unsafe fn deserialize<U: Copy>(state: *mut DeserializerState, value: *mut vector<T, allocator<T>>) -> bool
    where
        __split_buffer<T>: rt::Destroy,
        allocator_traits<allocator<T>>: Construct_3<allocator<T>, T>,
        U: Deserialize_2<T>,
    {
        let tokenizer = DeserializerState::tokenizer(state);
        if matches!(CBORTokenizer::token_tag(tokenizer), CBORTokenTag::ENVELOPE) {
            CBORTokenizer::enter_envelope(tokenizer);
        }
        if !matches!(CBORTokenizer::token_tag(tokenizer), CBORTokenTag::ARRAY_START) {
            DeserializerState::register_error(state, Error::CBOR_ARRAY_START_EXPECTED);
            return false;
        }
        CBORTokenizer::next(tokenizer);
        while !matches!(CBORTokenizer::token_tag(tokenizer), CBORTokenTag::STOP) {
            vector::<T, allocator<T>>::emplace_back_3(value);
            if !<U as Deserialize_2<T>>::deserialize(state, vector::<T, allocator<T>>::back(value)) {
                return false;
            }
            CBORTokenizer::next(tokenizer);
        }
        true
    }

    #[inline]
    pub unsafe fn serialize<U: Copy>(value: *const vector<T, allocator<T>>, bytes: *mut VectorWasmType)
    where
        U: Serialize<T>,
    {
        rt::local!(
            container_serializer = ContainerSerializer::construct(bytes, encode_indefinite_length_array_start())
        );
        for item in
            rt::each(vector::<T, allocator<T>>::begin_const(value).__i, vector::<T, allocator<T>>::end_const(value).__i)
        {
            <U as Serialize<T>>::serialize(*item, bytes);
        }
        ContainerSerializer::encode_stop(container_serializer);
    }
}

impl<T: Copy>
    ProtocolTypeTraitsVector<vector<unique_ptr<T, default_delete<T>>, allocator<unique_ptr<T, default_delete<T>>>>>
{
    #[inline]
    pub unsafe fn deserialize_unique_ptr_vector_ptr(
        state: *mut DeserializerState,
        value: *mut vector<unique_ptr<T, default_delete<T>>, allocator<unique_ptr<T, default_delete<T>>>>,
    ) -> bool
    where
        __split_buffer<unique_ptr<T, default_delete<T>>>: rt::Destroy,
        unique_ptr<T, default_delete<T>>: rt::Destroy + Reset<T, (), (), ()>,
        T: New + Debugger::DeserializerDescriptor,
    {
        let tokenizer = DeserializerState::tokenizer(state);
        if matches!(CBORTokenizer::token_tag(tokenizer), CBORTokenTag::ENVELOPE) {
            CBORTokenizer::enter_envelope(tokenizer);
        }
        if !matches!(CBORTokenizer::token_tag(tokenizer), CBORTokenTag::ARRAY_START) {
            DeserializerState::register_error(state, Error::CBOR_ARRAY_START_EXPECTED);
            return false;
        }
        CBORTokenizer::next(tokenizer);
        while !matches!(CBORTokenizer::token_tag(tokenizer), CBORTokenTag::STOP) {
            vector::<unique_ptr<T, default_delete<T>>, allocator<unique_ptr<T, default_delete<T>>>>::emplace_back_3(
                value,
            );
            if !ProtocolTypeTraitsUniquePtr::<unique_ptr<T, default_delete<T>>>::deserialize_2(
                state,
                vector::<unique_ptr<T, default_delete<T>>, allocator<unique_ptr<T, default_delete<T>>>>::back(value),
            ) {
                return false;
            }
            CBORTokenizer::next(tokenizer);
        }
        true
    }
}

impl ProtocolTypeTraitsVector<VectorString16Allocator> {
    #[inline]
    pub unsafe fn deserialize_void(state: *mut DeserializerState, value: *mut VectorString16Allocator) -> bool {
        let tokenizer = DeserializerState::tokenizer(state);
        if matches!(CBORTokenizer::token_tag(tokenizer), CBORTokenTag::ENVELOPE) {
            CBORTokenizer::enter_envelope(tokenizer);
        }
        if !matches!(CBORTokenizer::token_tag(tokenizer), CBORTokenTag::ARRAY_START) {
            DeserializerState::register_error(state, Error::CBOR_ARRAY_START_EXPECTED);
            return false;
        }
        CBORTokenizer::next(tokenizer);
        while !matches!(CBORTokenizer::token_tag(tokenizer), CBORTokenTag::STOP) {
            VectorString16Allocator::emplace_back_2(value);
            if !ProtocolTypeTraitsString16::deserialize(state, VectorString16Allocator::back(value)) {
                return false;
            }
            CBORTokenizer::next(tokenizer);
        }
        true
    }

    #[inline]
    pub unsafe fn serialize_string16(value: *const VectorString16Allocator, bytes: *mut VectorWasmType) {
        rt::local!(
            container_serializer = ContainerSerializer::construct(bytes, encode_indefinite_length_array_start())
        );
        for item in
            rt::each(VectorString16Allocator::begin_const(value).__i, VectorString16Allocator::end_const(value).__i)
        {
            ProtocolTypeTraitsString16::serialize(item, bytes);
        }
        ContainerSerializer::encode_stop(container_serializer);
    }
}

pub trait Deserialize<T>: Sized {
    unsafe fn deserialize(state: *mut DeserializerState, value: *mut vector<T, allocator<T>>) -> bool;
}

impl Deserialize<i32> for ProtocolTypeTraitsVector<VectorI32Allocator> {
    #[inline(always)]
    unsafe fn deserialize(state: *mut DeserializerState, value: *mut VectorI32Allocator) -> bool {
        ProtocolTypeTraitsVector::<VectorI32Allocator>::deserialize::<ProtocolTypeTraitsI32>(state, value)
    }
}

impl<T: Copy> Deserialize<unique_ptr<T, default_delete<T>>>
    for ProtocolTypeTraitsVector<vector<unique_ptr<T, default_delete<T>>, allocator<unique_ptr<T, default_delete<T>>>>>
where
    __split_buffer<unique_ptr<T, default_delete<T>>>: rt::Destroy,
    unique_ptr<T, default_delete<T>>: rt::Destroy + Reset<T, (), (), ()>,
    T: Construct + Debugger::DeserializerDescriptor,
{
    #[inline(always)]
    unsafe fn deserialize(
        state: *mut DeserializerState,
        value: *mut vector<unique_ptr<T, default_delete<T>>, allocator<unique_ptr<T, default_delete<T>>>>,
    ) -> bool {
        ProtocolTypeTraitsVector::<vector<unique_ptr<T, default_delete<T>>, allocator<unique_ptr<T, default_delete<T>>>>>::deserialize::<ProtocolTypeTraitsUniquePtr<unique_ptr<T, default_delete<T>>>>(state, value)
    }
}

impl Deserialize<String16> for ProtocolTypeTraitsVector<VectorString16Allocator> {
    #[inline(always)]
    unsafe fn deserialize(state: *mut DeserializerState, value: *mut VectorString16Allocator) -> bool {
        ProtocolTypeTraitsVector::<VectorString16Allocator>::deserialize_void(state, value)
    }
}

impl Protocol::Serialize<VectorI32Allocator> for ProtocolTypeTraitsVector<VectorI32Allocator> {
    #[inline(always)]
    unsafe fn serialize(value: *const VectorI32Allocator, bytes: *mut VectorWasmType) {
        ProtocolTypeTraitsVector::<VectorI32Allocator>::serialize::<ProtocolTypeTraitsI32>(value, bytes)
    }
}

impl<T: Copy> Protocol::Serialize<vector<unique_ptr<T, default_delete<T>>, allocator<unique_ptr<T, default_delete<T>>>>>
    for ProtocolTypeTraitsVector<vector<unique_ptr<T, default_delete<T>>, allocator<unique_ptr<T, default_delete<T>>>>>
where
    T: AppendSerialized,
{
    #[inline(always)]
    unsafe fn serialize(
        value: *const vector<unique_ptr<T, default_delete<T>>, allocator<unique_ptr<T, default_delete<T>>>>,
        bytes: *mut VectorWasmType,
    ) {
        ProtocolTypeTraitsVector::<vector<unique_ptr<T, default_delete<T>>, allocator<unique_ptr<T, default_delete<T>>>>>::serialize::<ProtocolTypeTraitsUniquePtr<unique_ptr<T, default_delete<T>>>>(value, bytes)
    }
}

impl Protocol::Serialize<VectorString16Allocator> for ProtocolTypeTraitsVector<VectorString16Allocator> {
    #[inline(always)]
    unsafe fn serialize(value: *const VectorString16Allocator, bytes: *mut VectorWasmType) {
        ProtocolTypeTraitsVector::<VectorString16Allocator>::serialize_string16(value, bytes)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProtocolTypeTraitsVectorUniquePtr<T> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<T>,
}

impl ProtocolTypeTraitsVectorUniquePtr<UniquePtrI32Vector> {
    #[inline]
    pub unsafe fn deserialize_void(state: *mut DeserializerState, value: *mut UniquePtrI32Vector) -> bool {
        rt::scoped!(UniquePtrI32Vector, res = make_unique::<VectorI32Allocator>(VectorI32Allocator::new()));
        if !ProtocolTypeTraitsVector::<VectorI32Allocator>::deserialize::<ProtocolTypeTraitsI32>(state, res.get()) {
            return false;
        }
        UniquePtrI32Vector::assign_move_i32(value, &raw mut res);
        true
    }
}

impl<T: Copy>
    ProtocolTypeTraitsVectorUniquePtr<unique_ptr<vector<T, allocator<T>>, default_delete<vector<T, allocator<T>>>>>
{
    #[inline]
    pub unsafe fn deserialize(
        state: *mut DeserializerState,
        value: *mut unique_ptr<vector<T, allocator<T>>, default_delete<vector<T, allocator<T>>>>,
    ) -> bool
    where
        unique_ptr<vector<T, allocator<T>>, default_delete<vector<T, allocator<T>>>>: rt::Destroy,
        ProtocolTypeTraitsVector<vector<T, allocator<T>>>: Deserialize<T>,
        T: Destroy<(), (), (), 0, 0, 0>,
    {
        rt::scoped!(
            unique_ptr<vector<T, allocator<T>>, default_delete<vector<T, allocator<T>>>>,
            res = make_unique::<vector<T, allocator<T>>>(vector::<T, allocator<T>>::new())
        );
        if !<ProtocolTypeTraitsVector<vector<T, allocator<T>>> as Deserialize<T>>::deserialize(state, res.get()) {
            return false;
        }
        unique_ptr::<vector<T, allocator<T>>, default_delete<vector<T, allocator<T>>>>::assign_move_vector_unique_ptr_move(value, &raw mut res);
        true
    }
}

impl<T: Copy>
    ProtocolTypeTraitsVectorUniquePtr<
        unique_ptr<
            vector<unique_ptr<T, default_delete<T>>, allocator<unique_ptr<T, default_delete<T>>>>,
            default_delete<vector<unique_ptr<T, default_delete<T>>, allocator<unique_ptr<T, default_delete<T>>>>>,
        >,
    >
{
    #[inline]
    pub unsafe fn deserialize_unique_ptr_vector_unique_ptr_ptr(
        state: *mut DeserializerState,
        value: *mut unique_ptr<
            vector<unique_ptr<T, default_delete<T>>, allocator<unique_ptr<T, default_delete<T>>>>,
            default_delete<vector<unique_ptr<T, default_delete<T>>, allocator<unique_ptr<T, default_delete<T>>>>>,
        >,
    ) -> bool
    where
        __split_buffer<unique_ptr<T, default_delete<T>>>: rt::Destroy,
        unique_ptr<T, default_delete<T>>: rt::Destroy + Reset<T, (), (), ()>,
        unique_ptr<
            vector<unique_ptr<T, default_delete<T>>, allocator<unique_ptr<T, default_delete<T>>>>,
            default_delete<vector<unique_ptr<T, default_delete<T>>, allocator<unique_ptr<T, default_delete<T>>>>>,
        >: rt::Destroy,
        T: New + Debugger::DeserializerDescriptor,
    {
        rt::scoped!(
            unique_ptr<
                vector<unique_ptr<T, default_delete<T>>, allocator<unique_ptr<T, default_delete<T>>>>,
                default_delete<vector<unique_ptr<T, default_delete<T>>, allocator<unique_ptr<T, default_delete<T>>>>>,
            >,
            res = make_unique::<vector<unique_ptr<T, default_delete<T>>, allocator<unique_ptr<T, default_delete<T>>>>>(
                vector::<unique_ptr<T, default_delete<T>>, allocator<unique_ptr<T, default_delete<T>>>>::new()
            )
        );
        if !ProtocolTypeTraitsVector::<
            vector<unique_ptr<T, default_delete<T>>, allocator<unique_ptr<T, default_delete<T>>>>,
        >::deserialize_unique_ptr_vector_ptr(state, res.get())
        {
            return false;
        }
        unique_ptr::<
            vector<unique_ptr<T, default_delete<T>>, allocator<unique_ptr<T, default_delete<T>>>>,
            default_delete<vector<unique_ptr<T, default_delete<T>>, allocator<unique_ptr<T, default_delete<T>>>>>,
        >::assign_move_vector_unique_ptr_move(value, &raw mut res);
        true
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeferredMessage {
    pub base: Serializable,
}

impl DeferredMessage {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Serializable::destroy(this as *mut Serializable); }

    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: Serializable::new() };
        this.base.vptr = &raw const DEFERRED_MESSAGE_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeferredMessageVtable {
    pub append_serialized: unsafe fn(*const DeferredMessage, *mut VectorWasmType),
    pub destroy: unsafe fn(*mut DeferredMessage),
    pub delete: unsafe fn(*mut DeferredMessage),
    pub make_deserializer: unsafe fn(*mut DeserializerState, *const DeferredMessage),
}

pub static DEFERRED_MESSAGE_VTABLE: rt::Const<(rt::VTable<DeferredMessageVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DeferredMessageVtable {
        append_serialized: |p0, p1| rt::pure_virtual(),
        destroy: DeferredMessage::destroy,
        delete: |p0| unsafe {
            DeferredMessage::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        make_deserializer: |p0, p1| rt::pure_virtual(),
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProtocolTypeTraitsDeferredMessageUniquePtr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProtocolTypeTraitsDeferredMessage {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProtocolTypeTraitsOptional<T> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<T>,
}

pub type ProtocolTypeTraits_2 = ProtocolTypeTraitsOptional<optional_2<String16, OptionalMoveBaseString16>>;

impl ProtocolTypeTraitsOptional<optional<bool>> {
    #[inline]
    pub unsafe fn deserialize(state: *mut DeserializerState, value: *mut optional<bool>) -> bool {
        let mut res = false;
        if !ProtocolTypeTraitsBool::deserialize(state, &raw mut res) {
            return false;
        }
        *value = optional::<bool>::from_v(res);
        true
    }
}

impl ProtocolTypeTraitsOptional<optional<f64>> {
    #[inline]
    pub unsafe fn deserialize(state: *mut DeserializerState, value: *mut optional<f64>) -> bool {
        let mut res = 0.0f64;
        if !ProtocolTypeTraitsF64::deserialize(state, &raw mut res) {
            return false;
        }
        optional::<f64>::assign_move(value, &mut optional::<f64>::from_v(res));
        true
    }
}

impl ProtocolTypeTraitsOptional<optional<i32>> {
    #[inline]
    pub unsafe fn deserialize(state: *mut DeserializerState, value: *mut optional<i32>) -> bool {
        let mut res: i32 = 0;
        if !ProtocolTypeTraitsI32::deserialize(state, &raw mut res) {
            return false;
        }
        optional::<i32>::assign_move(value, &mut optional::<i32>::from_v(res));
        true
    }
}

impl ProtocolTypeTraits_2 {
    #[inline]
    pub unsafe fn deserialize(
        state: *mut DeserializerState,
        value: *mut optional_2<String16, OptionalMoveBaseString16>,
    ) -> bool {
        rt::object!(res = String16::construct());
        if !ProtocolTypeTraitsString16::deserialize(state, res) {
            return false;
        }
        optional_2::<String16, OptionalMoveBaseString16>::assign_v::<*mut String16>(value, res);
        true
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeserializableProtocolObject<T> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<T>,
}

impl<T: Copy> DeserializableProtocolObject<T> {
    #[inline]
    pub unsafe fn read_from(bytes: *mut VectorWasmType) -> StatusOr<unique_ptr<T, default_delete<T>>>
    where
        unique_ptr<T, default_delete<T>>: rt::Destroy,
        T: Construct + Debugger::DeserializerDescriptor,
    {
        rt::object!(state = DeserializerState::construct(&mut rt::scoped(VectorWasmType::new_move(bytes)).0));
        {
            rt::scoped!(unique_ptr<T, default_delete<T>>, res = Self::deserialize(state));
            if res.to_bool() {
                return StatusOr::new(&raw mut res);
            }
        }
        StatusOr::from_status(DeserializerState::status(state))
    }

    /// Short-hand for legacy clients. This would swallow any errors, consider
    /// using read_from.
    #[inline]
    pub unsafe fn from_binary(bytes: *const u8, size: usize) -> unique_ptr<T, default_delete<T>>
    where
        unique_ptr<T, default_delete<T>>: rt::Destroy,
        T: Construct + Debugger::DeserializerDescriptor,
    {
        let p = rt::operator_new(size_of::<T>()) as *mut T;
        <T as Construct>::construct(p);
        let mut value = unique_ptr::<T, default_delete<T>>::with_p(p);
        let _value = rt::guard(&raw mut value);
        rt::local!(deserializer, DeserializerState);
        {
            rt::temp!(t, UniquePtrDeferredMessage);
            *t.p() = DeferredMessage::from_span(span::<u8, *const u8>::with_first(bytes, size));
            let object = (*t.live()).arrow() as *const DeferredMessage;
            ((**(object as *const *const DeferredMessageVtable)).make_deserializer)(deserializer, object);
        }
        let _deserializer = rt::guard(deserializer);
        __ignore_type::assign::<bool>(IGNORE_STATIC.p(), &Self::deserialize_with_value(deserializer, value.get()));
        core::mem::forget(_value);
        value
    }

    #[inline]
    pub unsafe fn deserialize_with_value(state: *mut DeserializerState, value: *mut T) -> bool
    where
        T: Debugger::DeserializerDescriptor,
    {
        DeserializerDescriptor::deserialize(
            <T as Debugger::DeserializerDescriptor>::deserializer_descriptor(),
            state,
            value as *mut rt::c_void,
        )
    }

    #[inline]
    pub unsafe fn deserialize(state: *mut DeserializerState) -> unique_ptr<T, default_delete<T>>
    where
        unique_ptr<T, default_delete<T>>: rt::Destroy,
        T: Construct + Debugger::DeserializerDescriptor,
    {
        let p = rt::operator_new(size_of::<T>()) as *mut T;
        <T as Construct>::construct(p);
        rt::scoped!(unique_ptr<T, default_delete<T>>, value = unique_ptr::<T, default_delete<T>>::with_p(p));
        if Self::deserialize_with_value(state, value.get()) {
            return unique_ptr::new_move(&raw mut value);
        }
        unique_ptr::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>())
    }

    #[inline]
    pub unsafe fn deserialize_2(state: *mut DeserializerState) -> unique_ptr<T, default_delete<T>>
    where
        unique_ptr<T, default_delete<T>>: rt::Destroy,
        T: New + Debugger::DeserializerDescriptor,
    {
        rt::scoped!(unique_ptr<T, default_delete<T>>, value = unique_ptr::<T, default_delete<T>>::with_p(rt::new_at(rt::operator_new(size_of::<T>()) as *mut T, <T as New>::new())));
        if Self::deserialize_with_value(state, value.get()) {
            return unique_ptr::new_move(&raw mut value);
        }
        unique_ptr::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>())
    }
}

impl DeserializableProtocolObject<StackTrace> {
    #[inline]
    pub unsafe fn from_binary_stack_trace(bytes: *const u8, size: usize) -> UniquePtrStackTrace_2 {
        let mut value = UniquePtrStackTrace_2::with_p(rt::new_at(
            rt::operator_new(size_of::<StackTrace>()) as *mut StackTrace,
            StackTrace::new(),
        ));
        let _value = rt::guard(&raw mut value);
        rt::local!(deserializer, DeserializerState);
        {
            rt::temp!(t, UniquePtrDeferredMessage);
            *t.p() = DeferredMessage::from_span(span::<u8, *const u8>::with_first(bytes, size));
            let object = (*t.live()).arrow() as *const DeferredMessage;
            ((**(object as *const *const DeferredMessageVtable)).make_deserializer)(deserializer, object);
        }
        let _deserializer = rt::guard(deserializer);
        __ignore_type::assign::<bool>(IGNORE_STATIC.p(), &Self::deserialize_with_value(deserializer, value.get()));
        core::mem::forget(_value);
        value
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProtocolObject<T> {
    pub base: Serializable,
    pub _of: std::marker::PhantomData<T>,
}

impl ProtocolObject<ConsoleMessage> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Serializable::destroy(this as *mut Serializable); }

    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: Serializable::new(), _of: std::marker::PhantomData };
        this.base.vptr = &raw const PROTOCOL_OBJECT_CONSOLE_MESSAGE_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl ProtocolObject<BreakLocation> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Serializable::destroy(this as *mut Serializable); }

    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: Serializable::new(), _of: std::marker::PhantomData };
        this.base.vptr = &raw const PROTOCOL_OBJECT_BREAK_LOCATION_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl ProtocolObject<CallFrame> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Serializable::destroy(this as *mut Serializable); }

    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: Serializable::new(), _of: std::marker::PhantomData };
        this.base.vptr = &raw const PROTOCOL_OBJECT_CALL_FRAME_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl ProtocolObject<DebugSymbols> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Serializable::destroy(this as *mut Serializable); }

    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: Serializable::new(), _of: std::marker::PhantomData };
        this.base.vptr = &raw const PROTOCOL_OBJECT_DEBUG_SYMBOLS_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl ProtocolObject<Location> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Serializable::destroy(this as *mut Serializable); }

    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: Serializable::new(), _of: std::marker::PhantomData };
        this.base.vptr = &raw const PROTOCOL_OBJECT_LOCATION_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl ProtocolObject<LocationRange> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Serializable::destroy(this as *mut Serializable); }

    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: Serializable::new(), _of: std::marker::PhantomData };
        this.base.vptr = &raw const PROTOCOL_OBJECT_LOCATION_RANGE_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl ProtocolObject<ResolvedBreakpoint> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Serializable::destroy(this as *mut Serializable); }

    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: Serializable::new(), _of: std::marker::PhantomData };
        this.base.vptr = &raw const PROTOCOL_OBJECT_RESOLVED_BREAKPOINT_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl ProtocolObject<Scope> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Serializable::destroy(this as *mut Serializable); }

    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: Serializable::new(), _of: std::marker::PhantomData };
        this.base.vptr = &raw const PROTOCOL_OBJECT_SCOPE_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl ProtocolObject<ScriptPosition> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Serializable::destroy(this as *mut Serializable); }

    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: Serializable::new(), _of: std::marker::PhantomData };
        this.base.vptr = &raw const PROTOCOL_OBJECT_SCRIPT_POSITION_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl ProtocolObject<SearchMatch> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Serializable::destroy(this as *mut Serializable); }

    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: Serializable::new(), _of: std::marker::PhantomData };
        this.base.vptr = &raw const PROTOCOL_OBJECT_SEARCH_MATCH_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl ProtocolObject<WasmDisassemblyChunk> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Serializable::destroy(this as *mut Serializable); }

    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: Serializable::new(), _of: std::marker::PhantomData };
        this.base.vptr = &raw const PROTOCOL_OBJECT_WASM_DISASSEMBLY_CHUNK_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl ProtocolObject<SamplingHeapProfile> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Serializable::destroy(this as *mut Serializable); }

    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: Serializable::new(), _of: std::marker::PhantomData };
        this.base.vptr = &raw const PROTOCOL_OBJECT_SAMPLING_HEAP_PROFILE_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl ProtocolObject<SamplingHeapProfileNode> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Serializable::destroy(this as *mut Serializable); }

    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: Serializable::new(), _of: std::marker::PhantomData };
        this.base.vptr = &raw const PROTOCOL_OBJECT_SAMPLING_HEAP_PROFILE_NODE_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl ProtocolObject<SamplingHeapProfileSample> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Serializable::destroy(this as *mut Serializable); }

    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: Serializable::new(), _of: std::marker::PhantomData };
        this.base.vptr = &raw const PROTOCOL_OBJECT_SAMPLING_HEAP_PROFILE_SAMPLE_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl ProtocolObject<CoverageRange> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Serializable::destroy(this as *mut Serializable); }

    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: Serializable::new(), _of: std::marker::PhantomData };
        this.base.vptr = &raw const PROTOCOL_OBJECT_COVERAGE_RANGE_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl ProtocolObject<FunctionCoverage> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Serializable::destroy(this as *mut Serializable); }

    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: Serializable::new(), _of: std::marker::PhantomData };
        this.base.vptr = &raw const PROTOCOL_OBJECT_FUNCTION_COVERAGE_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl ProtocolObject<PositionTickInfo> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Serializable::destroy(this as *mut Serializable); }

    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: Serializable::new(), _of: std::marker::PhantomData };
        this.base.vptr = &raw const PROTOCOL_OBJECT_POSITION_TICK_INFO_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl ProtocolObject<Profile> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Serializable::destroy(this as *mut Serializable); }

    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: Serializable::new(), _of: std::marker::PhantomData };
        this.base.vptr = &raw const PROTOCOL_OBJECT_PROFILE_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl ProtocolObject<ProfileNode> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Serializable::destroy(this as *mut Serializable); }

    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: Serializable::new(), _of: std::marker::PhantomData };
        this.base.vptr = &raw const PROTOCOL_OBJECT_PROFILE_NODE_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl ProtocolObject<ScriptCoverage> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Serializable::destroy(this as *mut Serializable); }

    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: Serializable::new(), _of: std::marker::PhantomData };
        this.base.vptr = &raw const PROTOCOL_OBJECT_SCRIPT_COVERAGE_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl ProtocolObject<CallArgument> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Serializable::destroy(this as *mut Serializable); }

    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: Serializable::new(), _of: std::marker::PhantomData };
        this.base.vptr = &raw const PROTOCOL_OBJECT_CALL_ARGUMENT_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl ProtocolObject<Runtime::CallFrame> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Serializable::destroy(this as *mut Serializable); }

    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: Serializable::new(), _of: std::marker::PhantomData };
        this.base.vptr = &raw const PROTOCOL_OBJECT_CALL_FRAME_2_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl ProtocolObject<CustomPreview> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Serializable::destroy(this as *mut Serializable); }

    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: Serializable::new(), _of: std::marker::PhantomData };
        this.base.vptr = &raw const PROTOCOL_OBJECT_CUSTOM_PREVIEW_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl ProtocolObject<DeepSerializedValue> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Serializable::destroy(this as *mut Serializable); }

    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: Serializable::new(), _of: std::marker::PhantomData };
        this.base.vptr = &raw const PROTOCOL_OBJECT_DEEP_SERIALIZED_VALUE_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl ProtocolObject<EntryPreview> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Serializable::destroy(this as *mut Serializable); }

    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: Serializable::new(), _of: std::marker::PhantomData };
        this.base.vptr = &raw const PROTOCOL_OBJECT_ENTRY_PREVIEW_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl ProtocolObject<ExceptionDetails> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Serializable::destroy(this as *mut Serializable); }

    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: Serializable::new(), _of: std::marker::PhantomData };
        this.base.vptr = &raw const PROTOCOL_OBJECT_EXCEPTION_DETAILS_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl ProtocolObject<ExecutionContextDescription> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Serializable::destroy(this as *mut Serializable); }

    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: Serializable::new(), _of: std::marker::PhantomData };
        this.base.vptr = &raw const PROTOCOL_OBJECT_EXECUTION_CONTEXT_DESCRIPTION_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl ProtocolObject<InternalPropertyDescriptor> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Serializable::destroy(this as *mut Serializable); }

    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: Serializable::new(), _of: std::marker::PhantomData };
        this.base.vptr = &raw const PROTOCOL_OBJECT_INTERNAL_PROPERTY_DESCRIPTOR_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl ProtocolObject<ObjectPreview> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Serializable::destroy(this as *mut Serializable); }

    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: Serializable::new(), _of: std::marker::PhantomData };
        this.base.vptr = &raw const PROTOCOL_OBJECT_OBJECT_PREVIEW_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl ProtocolObject<PrivatePropertyDescriptor> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Serializable::destroy(this as *mut Serializable); }

    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: Serializable::new(), _of: std::marker::PhantomData };
        this.base.vptr = &raw const PROTOCOL_OBJECT_PRIVATE_PROPERTY_DESCRIPTOR_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl ProtocolObject<PropertyDescriptor> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Serializable::destroy(this as *mut Serializable); }

    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: Serializable::new(), _of: std::marker::PhantomData };
        this.base.vptr = &raw const PROTOCOL_OBJECT_PROPERTY_DESCRIPTOR_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl ProtocolObject<PropertyPreview> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Serializable::destroy(this as *mut Serializable); }

    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: Serializable::new(), _of: std::marker::PhantomData };
        this.base.vptr = &raw const PROTOCOL_OBJECT_PROPERTY_PREVIEW_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl ProtocolObject<RemoteObject> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Serializable::destroy(this as *mut Serializable); }

    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: Serializable::new(), _of: std::marker::PhantomData };
        this.base.vptr = &raw const PROTOCOL_OBJECT_REMOTE_OBJECT_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl ProtocolObject<SerializationOptions> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Serializable::destroy(this as *mut Serializable); }

    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: Serializable::new(), _of: std::marker::PhantomData };
        this.base.vptr = &raw const PROTOCOL_OBJECT_SERIALIZATION_OPTIONS_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl ProtocolObject<StackTrace> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Serializable::destroy(this as *mut Serializable); }

    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: Serializable::new(), _of: std::marker::PhantomData };
        this.base.vptr = &raw const PROTOCOL_OBJECT_STACK_TRACE_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl ProtocolObject<StackTraceId> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Serializable::destroy(this as *mut Serializable); }

    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: Serializable::new(), _of: std::marker::PhantomData };
        this.base.vptr = &raw const PROTOCOL_OBJECT_STACK_TRACE_ID_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl ProtocolObject<Domain> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Serializable::destroy(this as *mut Serializable); }

    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: Serializable::new(), _of: std::marker::PhantomData };
        this.base.vptr = &raw const PROTOCOL_OBJECT_DOMAIN_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl<T: Copy> ProtocolObject<T> {
    #[inline]
    pub unsafe fn clone(this: *const Self) -> unique_ptr<T, default_delete<T>>
    where
        unique_ptr<T, default_delete<T>>: rt::Destroy,
        StatusOr<unique_ptr<T, default_delete<T>>>: rt::Destroy,
        T: AppendSerialized + Construct + Debugger::DeserializerDescriptor,
    {
        rt::scoped!(VectorWasmType, serialized = VectorWasmType::new());
        <T as AppendSerialized>::append_serialized(this as *const T, &raw mut serialized);
        unique_ptr::new_move(StatusOr::<unique_ptr<T, default_delete<T>>>::value_2(
            &mut rt::scoped(DeserializableProtocolObject::<T>::read_from(
                &mut rt::scoped(VectorWasmType::new_move(&raw mut serialized)).0,
            ))
            .0,
        ))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProtocolObject_2<T> {
    pub append_serialized: unsafe fn(*const ProtocolObject<T>, *mut VectorWasmType),
    pub destroy: unsafe fn(*mut ProtocolObject<T>),
    pub delete: unsafe fn(*mut ProtocolObject<T>),
    pub _of: std::marker::PhantomData<T>,
}

pub static PROTOCOL_OBJECT_CONSOLE_MESSAGE_VTABLE: rt::Const<(rt::VTable<ProtocolObject_2<ConsoleMessage>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ProtocolObject_2::<ConsoleMessage> {
            append_serialized: |p0, p1| rt::pure_virtual(),
            destroy: ProtocolObject::<ConsoleMessage>::destroy,
            delete: |p0| unsafe {
                ProtocolObject::<ConsoleMessage>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            _of: std::marker::PhantomData,
        },
    },));

pub static PROTOCOL_OBJECT_BREAK_LOCATION_VTABLE: rt::Const<(rt::VTable<ProtocolObject_2<BreakLocation>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ProtocolObject_2::<BreakLocation> {
            append_serialized: |p0, p1| rt::pure_virtual(),
            destroy: ProtocolObject::<BreakLocation>::destroy,
            delete: |p0| unsafe {
                ProtocolObject::<BreakLocation>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            _of: std::marker::PhantomData,
        },
    },));

pub static PROTOCOL_OBJECT_CALL_FRAME_VTABLE: rt::Const<(rt::VTable<ProtocolObject_2<CallFrame>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ProtocolObject_2::<CallFrame> {
            append_serialized: |p0, p1| rt::pure_virtual(),
            destroy: ProtocolObject::<CallFrame>::destroy,
            delete: |p0| unsafe {
                ProtocolObject::<CallFrame>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            _of: std::marker::PhantomData,
        },
    },));

pub static PROTOCOL_OBJECT_DEBUG_SYMBOLS_VTABLE: rt::Const<(rt::VTable<ProtocolObject_2<DebugSymbols>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ProtocolObject_2::<DebugSymbols> {
            append_serialized: |p0, p1| rt::pure_virtual(),
            destroy: ProtocolObject::<DebugSymbols>::destroy,
            delete: |p0| unsafe {
                ProtocolObject::<DebugSymbols>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            _of: std::marker::PhantomData,
        },
    },));

pub static PROTOCOL_OBJECT_LOCATION_VTABLE: rt::Const<(rt::VTable<ProtocolObject_2<Location>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ProtocolObject_2::<Location> {
            append_serialized: |p0, p1| rt::pure_virtual(),
            destroy: ProtocolObject::<Location>::destroy,
            delete: |p0| unsafe {
                ProtocolObject::<Location>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            _of: std::marker::PhantomData,
        },
    },));

pub static PROTOCOL_OBJECT_LOCATION_RANGE_VTABLE: rt::Const<(rt::VTable<ProtocolObject_2<LocationRange>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ProtocolObject_2::<LocationRange> {
            append_serialized: |p0, p1| rt::pure_virtual(),
            destroy: ProtocolObject::<LocationRange>::destroy,
            delete: |p0| unsafe {
                ProtocolObject::<LocationRange>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            _of: std::marker::PhantomData,
        },
    },));

pub static PROTOCOL_OBJECT_RESOLVED_BREAKPOINT_VTABLE: rt::Const<(rt::VTable<ProtocolObject_2<ResolvedBreakpoint>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ProtocolObject_2::<ResolvedBreakpoint> {
            append_serialized: |p0, p1| rt::pure_virtual(),
            destroy: ProtocolObject::<ResolvedBreakpoint>::destroy,
            delete: |p0| unsafe {
                ProtocolObject::<ResolvedBreakpoint>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            _of: std::marker::PhantomData,
        },
    },));

pub static PROTOCOL_OBJECT_SCOPE_VTABLE: rt::Const<(rt::VTable<ProtocolObject_2<Scope>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ProtocolObject_2::<Scope> {
            append_serialized: |p0, p1| rt::pure_virtual(),
            destroy: ProtocolObject::<Scope>::destroy,
            delete: |p0| unsafe {
                ProtocolObject::<Scope>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            _of: std::marker::PhantomData,
        },
    },));

pub static PROTOCOL_OBJECT_SCRIPT_POSITION_VTABLE: rt::Const<(rt::VTable<ProtocolObject_2<ScriptPosition>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ProtocolObject_2::<ScriptPosition> {
            append_serialized: |p0, p1| rt::pure_virtual(),
            destroy: ProtocolObject::<ScriptPosition>::destroy,
            delete: |p0| unsafe {
                ProtocolObject::<ScriptPosition>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            _of: std::marker::PhantomData,
        },
    },));

pub static PROTOCOL_OBJECT_SEARCH_MATCH_VTABLE: rt::Const<(rt::VTable<ProtocolObject_2<SearchMatch>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ProtocolObject_2::<SearchMatch> {
            append_serialized: |p0, p1| rt::pure_virtual(),
            destroy: ProtocolObject::<SearchMatch>::destroy,
            delete: |p0| unsafe {
                ProtocolObject::<SearchMatch>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            _of: std::marker::PhantomData,
        },
    },));

pub static PROTOCOL_OBJECT_WASM_DISASSEMBLY_CHUNK_VTABLE: rt::Const<(
    rt::VTable<ProtocolObject_2<WasmDisassemblyChunk>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ProtocolObject_2::<WasmDisassemblyChunk> {
        append_serialized: |p0, p1| rt::pure_virtual(),
        destroy: ProtocolObject::<WasmDisassemblyChunk>::destroy,
        delete: |p0| unsafe {
            ProtocolObject::<WasmDisassemblyChunk>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        _of: std::marker::PhantomData,
    },
},));

pub static PROTOCOL_OBJECT_SAMPLING_HEAP_PROFILE_VTABLE: rt::Const<(
    rt::VTable<ProtocolObject_2<SamplingHeapProfile>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ProtocolObject_2::<SamplingHeapProfile> {
        append_serialized: |p0, p1| rt::pure_virtual(),
        destroy: ProtocolObject::<SamplingHeapProfile>::destroy,
        delete: |p0| unsafe {
            ProtocolObject::<SamplingHeapProfile>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        _of: std::marker::PhantomData,
    },
},));

pub static PROTOCOL_OBJECT_SAMPLING_HEAP_PROFILE_NODE_VTABLE: rt::Const<(
    rt::VTable<ProtocolObject_2<SamplingHeapProfileNode>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ProtocolObject_2::<SamplingHeapProfileNode> {
        append_serialized: |p0, p1| rt::pure_virtual(),
        destroy: ProtocolObject::<SamplingHeapProfileNode>::destroy,
        delete: |p0| unsafe {
            ProtocolObject::<SamplingHeapProfileNode>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        _of: std::marker::PhantomData,
    },
},));

pub static PROTOCOL_OBJECT_SAMPLING_HEAP_PROFILE_SAMPLE_VTABLE: rt::Const<(
    rt::VTable<ProtocolObject_2<SamplingHeapProfileSample>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ProtocolObject_2::<SamplingHeapProfileSample> {
        append_serialized: |p0, p1| rt::pure_virtual(),
        destroy: ProtocolObject::<SamplingHeapProfileSample>::destroy,
        delete: |p0| unsafe {
            ProtocolObject::<SamplingHeapProfileSample>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        _of: std::marker::PhantomData,
    },
},));

pub static PROTOCOL_OBJECT_COVERAGE_RANGE_VTABLE: rt::Const<(rt::VTable<ProtocolObject_2<CoverageRange>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ProtocolObject_2::<CoverageRange> {
            append_serialized: |p0, p1| rt::pure_virtual(),
            destroy: ProtocolObject::<CoverageRange>::destroy,
            delete: |p0| unsafe {
                ProtocolObject::<CoverageRange>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            _of: std::marker::PhantomData,
        },
    },));

pub static PROTOCOL_OBJECT_FUNCTION_COVERAGE_VTABLE: rt::Const<(rt::VTable<ProtocolObject_2<FunctionCoverage>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ProtocolObject_2::<FunctionCoverage> {
            append_serialized: |p0, p1| rt::pure_virtual(),
            destroy: ProtocolObject::<FunctionCoverage>::destroy,
            delete: |p0| unsafe {
                ProtocolObject::<FunctionCoverage>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            _of: std::marker::PhantomData,
        },
    },));

pub static PROTOCOL_OBJECT_POSITION_TICK_INFO_VTABLE: rt::Const<(rt::VTable<ProtocolObject_2<PositionTickInfo>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ProtocolObject_2::<PositionTickInfo> {
            append_serialized: |p0, p1| rt::pure_virtual(),
            destroy: ProtocolObject::<PositionTickInfo>::destroy,
            delete: |p0| unsafe {
                ProtocolObject::<PositionTickInfo>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            _of: std::marker::PhantomData,
        },
    },));

pub static PROTOCOL_OBJECT_PROFILE_VTABLE: rt::Const<(rt::VTable<ProtocolObject_2<Profile>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ProtocolObject_2::<Profile> {
            append_serialized: |p0, p1| rt::pure_virtual(),
            destroy: ProtocolObject::<Profile>::destroy,
            delete: |p0| unsafe {
                ProtocolObject::<Profile>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            _of: std::marker::PhantomData,
        },
    },));

pub static PROTOCOL_OBJECT_PROFILE_NODE_VTABLE: rt::Const<(rt::VTable<ProtocolObject_2<ProfileNode>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ProtocolObject_2::<ProfileNode> {
            append_serialized: |p0, p1| rt::pure_virtual(),
            destroy: ProtocolObject::<ProfileNode>::destroy,
            delete: |p0| unsafe {
                ProtocolObject::<ProfileNode>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            _of: std::marker::PhantomData,
        },
    },));

pub static PROTOCOL_OBJECT_SCRIPT_COVERAGE_VTABLE: rt::Const<(rt::VTable<ProtocolObject_2<ScriptCoverage>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ProtocolObject_2::<ScriptCoverage> {
            append_serialized: |p0, p1| rt::pure_virtual(),
            destroy: ProtocolObject::<ScriptCoverage>::destroy,
            delete: |p0| unsafe {
                ProtocolObject::<ScriptCoverage>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            _of: std::marker::PhantomData,
        },
    },));

pub static PROTOCOL_OBJECT_CALL_ARGUMENT_VTABLE: rt::Const<(rt::VTable<ProtocolObject_2<CallArgument>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ProtocolObject_2::<CallArgument> {
            append_serialized: |p0, p1| rt::pure_virtual(),
            destroy: ProtocolObject::<CallArgument>::destroy,
            delete: |p0| unsafe {
                ProtocolObject::<CallArgument>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            _of: std::marker::PhantomData,
        },
    },));

pub static PROTOCOL_OBJECT_CALL_FRAME_2_VTABLE: rt::Const<(rt::VTable<ProtocolObject_2<Runtime::CallFrame>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ProtocolObject_2::<Runtime::CallFrame> {
            append_serialized: |p0, p1| rt::pure_virtual(),
            destroy: ProtocolObject::<Runtime::CallFrame>::destroy,
            delete: |p0| unsafe {
                ProtocolObject::<Runtime::CallFrame>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            _of: std::marker::PhantomData,
        },
    },));

pub static PROTOCOL_OBJECT_CUSTOM_PREVIEW_VTABLE: rt::Const<(rt::VTable<ProtocolObject_2<CustomPreview>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ProtocolObject_2::<CustomPreview> {
            append_serialized: |p0, p1| rt::pure_virtual(),
            destroy: ProtocolObject::<CustomPreview>::destroy,
            delete: |p0| unsafe {
                ProtocolObject::<CustomPreview>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            _of: std::marker::PhantomData,
        },
    },));

pub static PROTOCOL_OBJECT_DEEP_SERIALIZED_VALUE_VTABLE: rt::Const<(
    rt::VTable<ProtocolObject_2<DeepSerializedValue>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ProtocolObject_2::<DeepSerializedValue> {
        append_serialized: |p0, p1| rt::pure_virtual(),
        destroy: ProtocolObject::<DeepSerializedValue>::destroy,
        delete: |p0| unsafe {
            ProtocolObject::<DeepSerializedValue>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        _of: std::marker::PhantomData,
    },
},));

pub static PROTOCOL_OBJECT_ENTRY_PREVIEW_VTABLE: rt::Const<(rt::VTable<ProtocolObject_2<EntryPreview>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ProtocolObject_2::<EntryPreview> {
            append_serialized: |p0, p1| rt::pure_virtual(),
            destroy: ProtocolObject::<EntryPreview>::destroy,
            delete: |p0| unsafe {
                ProtocolObject::<EntryPreview>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            _of: std::marker::PhantomData,
        },
    },));

pub static PROTOCOL_OBJECT_EXCEPTION_DETAILS_VTABLE: rt::Const<(rt::VTable<ProtocolObject_2<ExceptionDetails>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ProtocolObject_2::<ExceptionDetails> {
            append_serialized: |p0, p1| rt::pure_virtual(),
            destroy: ProtocolObject::<ExceptionDetails>::destroy,
            delete: |p0| unsafe {
                ProtocolObject::<ExceptionDetails>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            _of: std::marker::PhantomData,
        },
    },));

pub static PROTOCOL_OBJECT_EXECUTION_CONTEXT_DESCRIPTION_VTABLE: rt::Const<(
    rt::VTable<ProtocolObject_2<ExecutionContextDescription>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ProtocolObject_2::<ExecutionContextDescription> {
        append_serialized: |p0, p1| rt::pure_virtual(),
        destroy: ProtocolObject::<ExecutionContextDescription>::destroy,
        delete: |p0| unsafe {
            ProtocolObject::<ExecutionContextDescription>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        _of: std::marker::PhantomData,
    },
},));

pub static PROTOCOL_OBJECT_INTERNAL_PROPERTY_DESCRIPTOR_VTABLE: rt::Const<(
    rt::VTable<ProtocolObject_2<InternalPropertyDescriptor>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ProtocolObject_2::<InternalPropertyDescriptor> {
        append_serialized: |p0, p1| rt::pure_virtual(),
        destroy: ProtocolObject::<InternalPropertyDescriptor>::destroy,
        delete: |p0| unsafe {
            ProtocolObject::<InternalPropertyDescriptor>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        _of: std::marker::PhantomData,
    },
},));

pub static PROTOCOL_OBJECT_OBJECT_PREVIEW_VTABLE: rt::Const<(rt::VTable<ProtocolObject_2<ObjectPreview>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ProtocolObject_2::<ObjectPreview> {
            append_serialized: |p0, p1| rt::pure_virtual(),
            destroy: ProtocolObject::<ObjectPreview>::destroy,
            delete: |p0| unsafe {
                ProtocolObject::<ObjectPreview>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            _of: std::marker::PhantomData,
        },
    },));

pub static PROTOCOL_OBJECT_PRIVATE_PROPERTY_DESCRIPTOR_VTABLE: rt::Const<(
    rt::VTable<ProtocolObject_2<PrivatePropertyDescriptor>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ProtocolObject_2::<PrivatePropertyDescriptor> {
        append_serialized: |p0, p1| rt::pure_virtual(),
        destroy: ProtocolObject::<PrivatePropertyDescriptor>::destroy,
        delete: |p0| unsafe {
            ProtocolObject::<PrivatePropertyDescriptor>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        _of: std::marker::PhantomData,
    },
},));

pub static PROTOCOL_OBJECT_PROPERTY_DESCRIPTOR_VTABLE: rt::Const<(rt::VTable<ProtocolObject_2<PropertyDescriptor>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ProtocolObject_2::<PropertyDescriptor> {
            append_serialized: |p0, p1| rt::pure_virtual(),
            destroy: ProtocolObject::<PropertyDescriptor>::destroy,
            delete: |p0| unsafe {
                ProtocolObject::<PropertyDescriptor>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            _of: std::marker::PhantomData,
        },
    },));

pub static PROTOCOL_OBJECT_PROPERTY_PREVIEW_VTABLE: rt::Const<(rt::VTable<ProtocolObject_2<PropertyPreview>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ProtocolObject_2::<PropertyPreview> {
            append_serialized: |p0, p1| rt::pure_virtual(),
            destroy: ProtocolObject::<PropertyPreview>::destroy,
            delete: |p0| unsafe {
                ProtocolObject::<PropertyPreview>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            _of: std::marker::PhantomData,
        },
    },));

pub static PROTOCOL_OBJECT_REMOTE_OBJECT_VTABLE: rt::Const<(rt::VTable<ProtocolObject_2<RemoteObject>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ProtocolObject_2::<RemoteObject> {
            append_serialized: |p0, p1| rt::pure_virtual(),
            destroy: ProtocolObject::<RemoteObject>::destroy,
            delete: |p0| unsafe {
                ProtocolObject::<RemoteObject>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            _of: std::marker::PhantomData,
        },
    },));

pub static PROTOCOL_OBJECT_SERIALIZATION_OPTIONS_VTABLE: rt::Const<(
    rt::VTable<ProtocolObject_2<SerializationOptions>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ProtocolObject_2::<SerializationOptions> {
        append_serialized: |p0, p1| rt::pure_virtual(),
        destroy: ProtocolObject::<SerializationOptions>::destroy,
        delete: |p0| unsafe {
            ProtocolObject::<SerializationOptions>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        _of: std::marker::PhantomData,
    },
},));

pub static PROTOCOL_OBJECT_STACK_TRACE_VTABLE: rt::Const<(rt::VTable<ProtocolObject_2<StackTrace>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ProtocolObject_2::<StackTrace> {
            append_serialized: |p0, p1| rt::pure_virtual(),
            destroy: ProtocolObject::<StackTrace>::destroy,
            delete: |p0| unsafe {
                ProtocolObject::<StackTrace>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            _of: std::marker::PhantomData,
        },
    },));

pub static PROTOCOL_OBJECT_STACK_TRACE_ID_VTABLE: rt::Const<(rt::VTable<ProtocolObject_2<StackTraceId>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ProtocolObject_2::<StackTraceId> {
            append_serialized: |p0, p1| rt::pure_virtual(),
            destroy: ProtocolObject::<StackTraceId>::destroy,
            delete: |p0| unsafe {
                ProtocolObject::<StackTraceId>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            _of: std::marker::PhantomData,
        },
    },));

pub static PROTOCOL_OBJECT_DOMAIN_VTABLE: rt::Const<(rt::VTable<ProtocolObject_2<Domain>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ProtocolObject_2::<Domain> {
            append_serialized: |p0, p1| rt::pure_virtual(),
            destroy: ProtocolObject::<Domain>::destroy,
            delete: |p0| unsafe {
                ProtocolObject::<Domain>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            _of: std::marker::PhantomData,
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProtocolTypeTraits<T> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<T>,
}

impl<T: Copy> ProtocolTypeTraits<T> {
    #[inline]
    pub unsafe fn serialize(value: *const T, bytes: *mut VectorWasmType)
    where
        T: AppendSerialized,
    {
        <T as AppendSerialized>::append_serialized(value, bytes);
    }
}

impl<T: Copy> Protocol::Serialize<T> for ProtocolTypeTraits<T>
where
    T: AppendSerialized,
{
    #[inline(always)]
    unsafe fn serialize(value: *const T, bytes: *mut VectorWasmType) {
        ProtocolTypeTraits::<T>::serialize(value, bytes)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProtocolTypeTraitsUniquePtr<T> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<T>,
}

impl<T: Copy> ProtocolTypeTraitsUniquePtr<unique_ptr<T, default_delete<T>>> {
    #[inline]
    pub unsafe fn deserialize(state: *mut DeserializerState, value: *mut unique_ptr<T, default_delete<T>>) -> bool
    where
        unique_ptr<T, default_delete<T>>: rt::Destroy + Reset<T, (), (), ()>,
        T: Construct + Debugger::DeserializerDescriptor,
    {
        rt::scoped!(unique_ptr<T, default_delete<T>>, res = DeserializableProtocolObject::<T>::deserialize(state));
        if !res.to_bool() {
            return false;
        }
        unique_ptr::<T, default_delete<T>>::assign_move::<(), ()>(value, &raw mut res);
        true
    }

    #[inline]
    pub unsafe fn deserialize_2(state: *mut DeserializerState, value: *mut unique_ptr<T, default_delete<T>>) -> bool
    where
        unique_ptr<T, default_delete<T>>: rt::Destroy + Reset<T, (), (), ()>,
        T: New + Debugger::DeserializerDescriptor,
    {
        rt::scoped!(unique_ptr<T, default_delete<T>>, res = DeserializableProtocolObject::<T>::deserialize_2(state));
        if !res.to_bool() {
            return false;
        }
        unique_ptr::<T, default_delete<T>>::assign_move::<(), ()>(value, &raw mut res);
        true
    }

    #[inline]
    pub unsafe fn serialize(value: unique_ptr<T, default_delete<T>>, bytes: *mut VectorWasmType)
    where
        T: AppendSerialized,
    {
        ProtocolTypeTraits::<T>::serialize(value.deref(), bytes);
    }
}

impl<T: Copy> Deserialize_2<unique_ptr<T, default_delete<T>>>
    for ProtocolTypeTraitsUniquePtr<unique_ptr<T, default_delete<T>>>
where
    unique_ptr<T, default_delete<T>>: rt::Destroy + Reset<T, (), (), ()>,
    T: Construct + Debugger::DeserializerDescriptor,
{
    #[inline(always)]
    unsafe fn deserialize(state: *mut DeserializerState, value: *mut unique_ptr<T, default_delete<T>>) -> bool {
        ProtocolTypeTraitsUniquePtr::<unique_ptr<T, default_delete<T>>>::deserialize(state, value)
    }
}

impl<T: Copy> Serialize<unique_ptr<T, default_delete<T>>>
    for ProtocolTypeTraitsUniquePtr<unique_ptr<T, default_delete<T>>>
where
    T: AppendSerialized,
{
    #[inline(always)]
    unsafe fn serialize(value: unique_ptr<T, default_delete<T>>, bytes: *mut VectorWasmType) {
        ProtocolTypeTraitsUniquePtr::<unique_ptr<T, default_delete<T>>>::serialize(value, bytes)
    }
}

macro_rules! v8_crdtp_serialize_field {
    ($name:expr, $field:expr, $serializer:expr) => {
        crate::third_party::inspector_protocol::crdtp::protocol_core::ContainerSerializer::add_field_2::<
            crate::src::inspector::string_16::String16,
            crate::src::inspector::string_util::ProtocolTypeTraitsString16,
        >($serializer, crate::third_party::inspector_protocol::crdtp::span::make_span::<5>($name), $field)
    };
}
pub(crate) use v8_crdtp_serialize_field;

impl DeserializerState {
    /// Creates a state from the raw bytes received from the peer.
    pub unsafe fn construct(this: *mut Self, bytes: *mut VectorWasmType) {
        (*this).storage = shared_ptr::<VectorWasmType, *const VectorWasmType>::with_p_2(rt::new_at(
            rt::operator_new(size_of::<VectorWasmType>()) as *mut VectorWasmType,
            VectorWasmType::new_move(bytes),
        ));
        CBORTokenizer::construct(
            &raw mut (*this).tokenizer,
            span::<u8, *const u8>::from_r_u8_vector((*this).storage.deref()),
        );
        (*this).status = Status::new();
        (*this).field_path = VectorI8SpanAllocator::new();
    }

    /// Creates the state from the part of another message.
    pub unsafe fn construct_with_storage(
        this: *mut Self,
        mut storage: shared_ptr<VectorWasmType, *const VectorWasmType>,
        span: span<u8, *const u8>,
    ) {
        let _storage = rt::guard(&raw mut storage);
        (*this).storage = shared_ptr::<VectorWasmType, *const VectorWasmType>::new_move_move(&raw mut storage);
        CBORTokenizer::construct(&raw mut (*this).tokenizer, span);
        (*this).status = Status::new();
        (*this).field_path = VectorI8SpanAllocator::new();
    }

    /// Registers |error|, unless the tokenizer's status is already an error.
    pub unsafe fn register_error(this: *mut Self, error: Error) {
        if CBORTokenizer::status(&raw const (*this).tokenizer).ok() {
            (*this).status = Status::with_error(error, CBORTokenizer::status(&raw const (*this).tokenizer).pos);
        }
    }

    /// Registers |name| as a segment of the field path.
    pub unsafe fn register_field_path(this: *mut Self, name: span<i8, *const i8>) {
        VectorI8SpanAllocator::push_back(&raw mut (*this).field_path, name);
    }

    /// Produces an error message considering |tokenizer.Status()|,
    /// status, and field_path.
    pub unsafe fn error_message(ret: *mut basic_string<i8>, this: *const Self, message_name: span<i8, *const i8>) {
        <basic_string<i8>>::construct_with_s(ret, c"Failed to deserialize ".as_ptr(), rt::zeroed!(allocator<i8>));
        let _msg = rt::guard(ret);
        <basic_string<i8>>::append_with_last_str___wrap_iter(ret, message_name.begin(), message_name.end());
        let mut field = (VectorI8SpanAllocator::size(&raw const (*this).field_path) as i32).wrapping_sub(1);
        while field >= 0 {
            <basic_string<i8>>::append_i8(ret, c".".as_ptr());
            <basic_string<i8>>::append_with_last_str___wrap_iter(
                ret,
                (*VectorI8SpanAllocator::index_const(&raw const (*this).field_path, field as usize)).begin(),
                (*VectorI8SpanAllocator::index_const(&raw const (*this).field_path, field as usize)).end(),
            );
            field -= 1;
        }
        let s = Self::status(this);
        if !s.ok() {
            {
                rt::temp!(t, basic_string<i8>);
                rt::temp!(t_2, basic_string<i8>);
                add_str_move(t_2.p(), c" - ".as_ptr(), {
                    Status::to_ascii_string(t.p(), &raw const s);
                    t.live()
                });
                <basic_string<i8>>::add_assign(ret, t_2.live());
            }
        }
        core::mem::forget(_msg);
    }

    pub unsafe fn status(this: *const Self) -> Status {
        if !CBORTokenizer::status(&raw const (*this).tokenizer).ok() {
            return CBORTokenizer::status(&raw const (*this).tokenizer);
        }
        (*this).status
    }
}

#[inline]
pub unsafe fn get_mandatory_field_mask(fields: *const DeserializerDescriptorField, count: usize) -> i32 {
    let mut mask: i32 = 0;
    for i in 0..count {
        if !(*fields.add(i)).is_optional {
            mask |= 1i32.wrapping_shl(i as u32);
        }
    }
    mask
}

impl DeserializerDescriptor {
    pub unsafe fn construct(this: *mut Self, fields: *const DeserializerDescriptorField, field_count: usize) {
        (*this).fields = fields;
        (*this).field_count = field_count;
        (*this).mandatory_field_mask = get_mandatory_field_mask(fields, field_count);
    }

    pub unsafe fn deserialize(this: *const Self, state: *mut DeserializerState, obj: *mut rt::c_void) -> bool {
        let tokenizer = DeserializerState::tokenizer(state);
        // As a special compatibility quirk, allow empty objects if
        // no mandatory fields are required.
        if matches!(CBORTokenizer::token_tag(tokenizer), CBORTokenTag::DONE) && (*this).mandatory_field_mask == 0 {
            return true;
        }
        if matches!(CBORTokenizer::token_tag(tokenizer), CBORTokenTag::ENVELOPE) {
            CBORTokenizer::enter_envelope(tokenizer);
        }
        if !matches!(CBORTokenizer::token_tag(tokenizer), CBORTokenTag::MAP_START) {
            DeserializerState::register_error(state, Error::CBOR_MAP_START_EXPECTED);
            return false;
        }
        CBORTokenizer::next(tokenizer);
        let mut seen_mandatory_fields: i32 = 0;
        while !matches!(CBORTokenizer::token_tag(tokenizer), CBORTokenTag::STOP) {
            if !matches!(CBORTokenizer::token_tag(tokenizer), CBORTokenTag::STRING8) {
                DeserializerState::register_error(state, Error::CBOR_INVALID_MAP_KEY);
                return false;
            }
            let u_key = CBORTokenizer::get_string8(tokenizer);
            let key = span::<i8, *const i8>::with_first(u_key.data() as *const i8, u_key.size());
            CBORTokenizer::next(tokenizer);
            if !Self::deserialize_field(this, state, key, &raw mut seen_mandatory_fields, obj) {
                return false;
            }
            CBORTokenizer::next(tokenizer);
        }
        // Only compute mandatory fields once per type.
        let mut missing_fields = seen_mandatory_fields ^ (*this).mandatory_field_mask;
        if missing_fields != 0 {
            let mut idx: i32 = 0;
            while (missing_fields & 1) == 0 {
                missing_fields >>= 1;
                idx = idx.wrapping_add(1);
            }
            DeserializerState::register_error(state, Error::BINDINGS_MANDATORY_FIELD_MISSING);
            DeserializerState::register_field_path(state, (*(*this).fields.offset(idx as isize)).name);
            return false;
        }
        true
    }

    pub unsafe fn deserialize_field(
        this: *const Self,
        state: *mut DeserializerState,
        name: span<i8, *const i8>,
        seen_mandatory_fields: *mut i32,
        obj: *mut rt::c_void,
    ) -> bool {
        // TODO(caseq): consider checking if the sought field is the one
        // after the last deserialized.
        let begin = (*this).fields;
        let end = (*this).fields.add((*this).field_count);
        let entry = lower_bound_deserializer_descriptor_field(
            begin,
            end,
            &raw const name,
            DeserializeFieldClosure { _empty: 0 },
        );
        // Unknown field is not an error -- we may be working against an
        // implementation of a later version of the protocol.
        // TODO(caseq): support unknown arrays and maps not enclosed by an envelope.
        if entry == end || !span_equals_i8((*entry).name, name) {
            return true;
        }
        if !rt::known((*entry).deserializer)(state, obj) {
            DeserializerState::register_field_path(state, name);
            return false;
        }
        if !(*entry).is_optional {
            *seen_mandatory_fields |= 1i32.wrapping_shl(rt::ptr_diff(entry, begin) as u32);
        }
        true
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeserializeFieldClosure {
    pub _empty: u8,
}

impl DeserializeFieldClosure {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        field_desc: *const DeserializerDescriptorField,
        field_name: span<i8, *const i8>,
    ) -> bool {
        span_less_than_i8((*field_desc).name, field_name)
    }
}

impl Call<*const DeserializerDescriptorField, span<i8, *const i8>, bool> for DeserializeFieldClosure {
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        field_desc: *const DeserializerDescriptorField,
        field_name: span<i8, *const i8>,
    ) -> bool {
        DeserializeFieldClosure::call(this, field_desc, field_name)
    }
}

impl ProtocolTypeTraitsBool {
    pub unsafe fn deserialize(state: *mut DeserializerState, value: *mut bool) -> bool {
        let tag = CBORTokenizer::token_tag(DeserializerState::tokenizer(state));
        if matches!(tag, CBORTokenTag::TRUE_VALUE) {
            *value = true;
            return true;
        }
        if matches!(tag, CBORTokenTag::FALSE_VALUE) {
            *value = false;
            return true;
        }
        DeserializerState::register_error(state, Error::BINDINGS_BOOL_VALUE_EXPECTED);
        false
    }
}

pub trait Serialize<T>: Sized {
    unsafe fn serialize(value: T, bytes: *mut VectorWasmType);
}

impl ProtocolTypeTraitsBool {
    pub unsafe fn serialize(value: bool, bytes: *mut VectorWasmType) {
        VectorWasmType::push_back_move_move_4(bytes, if value { encode_true() } else { encode_false() });
    }
}

impl Serialize<bool> for ProtocolTypeTraitsBool {
    #[inline(always)]
    unsafe fn serialize(value: bool, bytes: *mut VectorWasmType) { ProtocolTypeTraitsBool::serialize(value, bytes) }
}

pub trait Deserialize_2<T>: Sized {
    unsafe fn deserialize(state: *mut DeserializerState, value: *mut T) -> bool;
}

impl ProtocolTypeTraitsI32 {
    pub unsafe fn deserialize(state: *mut DeserializerState, value: *mut i32) -> bool {
        if !matches!(CBORTokenizer::token_tag(DeserializerState::tokenizer(state)), CBORTokenTag::INT32) {
            DeserializerState::register_error(state, Error::BINDINGS_INT32_VALUE_EXPECTED);
            return false;
        }
        *value = CBORTokenizer::get_int32(DeserializerState::tokenizer(state));
        true
    }
}

impl Deserialize_2<i32> for ProtocolTypeTraitsI32 {
    #[inline(always)]
    unsafe fn deserialize(state: *mut DeserializerState, value: *mut i32) -> bool {
        ProtocolTypeTraitsI32::deserialize(state, value)
    }
}

impl ProtocolTypeTraitsI32 {
    pub unsafe fn serialize(value: i32, bytes: *mut VectorWasmType) { encode_int32(value, bytes); }
}

impl Serialize<i32> for ProtocolTypeTraitsI32 {
    #[inline(always)]
    unsafe fn serialize(value: i32, bytes: *mut VectorWasmType) { ProtocolTypeTraitsI32::serialize(value, bytes) }
}

impl ContainerSerializer {
    pub unsafe fn construct(this: *mut Self, bytes: *mut VectorWasmType, tag: u8) {
        (*this).bytes = bytes;
        (*this).envelope = EnvelopeEncoder::new();
        EnvelopeEncoder::encode_start(&raw mut (*this).envelope, (*this).bytes);
        VectorWasmType::push_back_3((*this).bytes, tag);
    }

    pub unsafe fn encode_stop(this: *mut Self) {
        VectorWasmType::push_back_move_move_4((*this).bytes, encode_stop());
        EnvelopeEncoder::encode_stop(&raw mut (*this).envelope, (*this).bytes);
    }
}

impl ObjectSerializer {
    pub unsafe fn construct(this: *mut Self) {
        (*this).owned_bytes = VectorWasmType::new();
        ContainerSerializer::construct(
            &raw mut (*this).serializer,
            &raw mut (*this).owned_bytes,
            encode_indefinite_length_map_start(),
        );
    }

    pub unsafe fn destroy(this: *mut Self) { VectorWasmType::destroy(&raw mut (*this).owned_bytes); }

    pub unsafe fn finish(this: *mut Self) -> UniquePtrSerializable {
        ContainerSerializer::encode_stop(&raw mut (*this).serializer);
        Serializable::from(&mut rt::scoped(VectorWasmType::new_move(&raw mut (*this).owned_bytes)).0)
    }
}

impl ProtocolTypeTraitsF64 {
    pub unsafe fn deserialize(state: *mut DeserializerState, value: *mut f64) -> bool {
        // Double values that round-trip through JSON may end up getting represented
        // as an int32 (SIGNED, UNSIGNED) on the wire in CBOR. Therefore, we also
        // accept an INT32 here.
        if matches!(CBORTokenizer::token_tag(DeserializerState::tokenizer(state)), CBORTokenTag::INT32) {
            *value = CBORTokenizer::get_int32(DeserializerState::tokenizer(state)) as f64;
            return true;
        }
        if !matches!(CBORTokenizer::token_tag(DeserializerState::tokenizer(state)), CBORTokenTag::DOUBLE) {
            DeserializerState::register_error(state, Error::BINDINGS_DOUBLE_VALUE_EXPECTED);
            return false;
        }
        *value = CBORTokenizer::get_double(DeserializerState::tokenizer(state));
        true
    }

    pub unsafe fn serialize(value: f64, bytes: *mut VectorWasmType) { encode_double(value, bytes); }
}

impl Serialize<f64> for ProtocolTypeTraitsF64 {
    #[inline(always)]
    unsafe fn serialize(value: f64, bytes: *mut VectorWasmType) { ProtocolTypeTraitsF64::serialize(value, bytes) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IncomingDeferredMessage {
    pub base: DeferredMessage,
    pub storage: shared_ptr<VectorWasmType, *const VectorWasmType>,
    pub span: span<u8, *const u8>,
}

impl IncomingDeferredMessage {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.base.vptr = &raw const INCOMING_DEFERRED_MESSAGE_VTABLE.0.0.slots as *const rt::Table;
        shared_ptr::<VectorWasmType, *const VectorWasmType>::destroy(&raw mut (*this).storage);
        DeferredMessage::destroy(this as *mut DeferredMessage);
    }

    /// Creates the state from the part of another message.
    /// Note storage is opaque and is mostly to retain ownership.
    /// It may be null in case caller owns the memory and will dispose
    /// of the message synchronously.
    #[inline]
    pub unsafe fn new(
        mut storage: shared_ptr<VectorWasmType, *const VectorWasmType>,
        span: span<u8, *const u8>,
    ) -> Self {
        let _storage = rt::guard(&raw mut storage);
        let mut this = Self {
            base: DeferredMessage::new(),
            storage: shared_ptr::<VectorWasmType, *const VectorWasmType>::new_copy(storage),
            span,
        };
        this.base.base.vptr = &raw const INCOMING_DEFERRED_MESSAGE_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn make_deserializer(ret: *mut DeserializerState, this: *const Self) {
        DeserializerState::construct_with_storage(
            ret,
            shared_ptr::<VectorWasmType, *const VectorWasmType>::new_copy((*this).storage),
            (*this).span,
        );
    }

    #[inline]
    pub unsafe fn append_serialized(this: *const Self, out: *mut VectorWasmType) {
        VectorWasmType::insert_with_last_str___wrap_iter_2(
            out,
            __wrap_iter::<*const u8>::from_ptr(VectorWasmType::end(out)),
            (*this).span.begin(),
            (*this).span.end(),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IncomingDeferredMessageVtable {
    pub append_serialized: unsafe fn(*const IncomingDeferredMessage, *mut VectorWasmType),
    pub destroy: unsafe fn(*mut IncomingDeferredMessage),
    pub delete: unsafe fn(*mut IncomingDeferredMessage),
    pub make_deserializer: unsafe fn(*mut DeserializerState, *const IncomingDeferredMessage),
}

pub static INCOMING_DEFERRED_MESSAGE_VTABLE: rt::Const<(rt::VTable<IncomingDeferredMessageVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: IncomingDeferredMessageVtable {
            append_serialized: IncomingDeferredMessage::append_serialized,
            destroy: IncomingDeferredMessage::destroy,
            delete: |p0| unsafe {
                IncomingDeferredMessage::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            make_deserializer: IncomingDeferredMessage::make_deserializer,
        },
    },));

impl d8_platforms::New<shared_ptr<VectorWasmType, *const VectorWasmType>, span<u8, *const u8>>
    for IncomingDeferredMessage
{
    #[inline(always)]
    unsafe fn new(storage: shared_ptr<VectorWasmType, *const VectorWasmType>, span: span<u8, *const u8>) -> Self {
        IncomingDeferredMessage::new(storage, span)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OutgoingDeferredMessage {
    pub base: DeferredMessage,
    pub serializable: UniquePtrSerializable,
}

impl OutgoingDeferredMessage {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.base.vptr = &raw const OUTGOING_DEFERRED_MESSAGE_VTABLE.0.0.slots as *const rt::Table;
        UniquePtrSerializable::destroy::<(), (), ()>(&raw mut (*this).serializable);
        DeferredMessage::destroy(this as *mut DeferredMessage);
    }

    #[inline]
    pub unsafe fn new(mut serializable: UniquePtrSerializable) -> Self {
        let _serializable = rt::guard(&raw mut serializable);
        let mut this =
            Self { base: DeferredMessage::new(), serializable: UniquePtrSerializable::new_move(&raw mut serializable) };
        this.base.base.vptr = &raw const OUTGOING_DEFERRED_MESSAGE_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn make_deserializer(ret: *mut DeserializerState, this: *const Self) {
        {
            rt::temp!(t, VectorWasmType);
            Serializable::serialize(t.p(), (*this).serializable.arrow());
            DeserializerState::construct(ret, t.live());
        }
    }

    #[inline]
    pub unsafe fn append_serialized(this: *const Self, out: *mut VectorWasmType) {
        let object = (*this).serializable.arrow() as *const Serializable;
        ((**(object as *const *const SerializableVtable)).append_serialized)(object, out);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OutgoingDeferredMessageVtable {
    pub append_serialized: unsafe fn(*const OutgoingDeferredMessage, *mut VectorWasmType),
    pub destroy: unsafe fn(*mut OutgoingDeferredMessage),
    pub delete: unsafe fn(*mut OutgoingDeferredMessage),
    pub make_deserializer: unsafe fn(*mut DeserializerState, *const OutgoingDeferredMessage),
}

pub static OUTGOING_DEFERRED_MESSAGE_VTABLE: rt::Const<(rt::VTable<OutgoingDeferredMessageVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: OutgoingDeferredMessageVtable {
            append_serialized: OutgoingDeferredMessage::append_serialized,
            destroy: OutgoingDeferredMessage::destroy,
            delete: |p0| unsafe {
                OutgoingDeferredMessage::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            make_deserializer: OutgoingDeferredMessage::make_deserializer,
        },
    },));

impl v8_inspector::New<UniquePtrSerializable> for OutgoingDeferredMessage {
    #[inline(always)]
    unsafe fn new(serializable: UniquePtrSerializable) -> Self { OutgoingDeferredMessage::new(serializable) }
}

impl DeferredMessage {
    pub unsafe fn from_serializable(mut serializeable: UniquePtrSerializable) -> UniquePtrDeferredMessage {
        let _serializeable = rt::guard(&raw mut serializeable);
        UniquePtrDeferredMessage::from_unique_ptr::<UniquePtrOutgoingDeferredMessage, OutgoingDeferredMessage>(
            &mut rt::scoped(make_unique_with_args_2::<
                *mut UniquePtrSerializable,
                OutgoingDeferredMessage,
                UniquePtrSerializable,
            >(&raw mut serializeable))
            .0,
        )
    }

    pub unsafe fn from_span(mut bytes: span<u8, *const u8>) -> UniquePtrDeferredMessage {
        UniquePtrDeferredMessage::from_unique_ptr::<UniquePtrIncomingDeferredMessage, IncomingDeferredMessage>(
            &mut rt::scoped(make_unique_incoming_deferred_message(
                &mut std::ptr::null_mut::<rt::c_void>(),
                &raw mut bytes,
            ))
            .0,
        )
    }
}

impl ProtocolTypeTraitsDeferredMessageUniquePtr {
    pub unsafe fn deserialize(state: *mut DeserializerState, value: *mut UniquePtrDeferredMessage) -> bool {
        if !matches!(CBORTokenizer::token_tag(DeserializerState::tokenizer(state)), CBORTokenTag::ENVELOPE) {
            DeserializerState::register_error(state, Error::CBOR_INVALID_ENVELOPE);
            return false;
        }
        let p = DeserializerState::storage(state);
        let mut t = CBORTokenizer::get_envelope(DeserializerState::tokenizer(state));
        UniquePtrDeferredMessage::assign::<IncomingDeferredMessage, default_delete<IncomingDeferredMessage>>(
            value,
            &mut rt::scoped(make_unique_with_args_move_4::<
                shared_ptr<VectorWasmType, *const VectorWasmType>,
                span<u8, *const u8>,
                IncomingDeferredMessage,
                shared_ptr<VectorWasmType, *const VectorWasmType>,
            >(*p, &raw mut t))
            .0,
        );
        true
    }
}

impl ProtocolTypeTraitsDeferredMessage {
    pub unsafe fn serialize(value: *const DeferredMessage, bytes: *mut VectorWasmType) {
        ((**(value as *const *const SerializableVtable)).append_serialized)(value as *const Serializable, bytes);
    }
}
