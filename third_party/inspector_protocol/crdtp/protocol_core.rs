// Copyright 2020 The Chromium Authors
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From third_party/inspector_protocol/crdtp/protocol_core.cc, third_party/inspector_protocol/crdtp/protocol_core.h

use std::marker::PhantomData;
use std::ptr;
use crate::gen_::src::inspector::protocol::{Debugger, Protocol};
use crate::gen_::src::inspector::protocol::Console::ConsoleMessage;
use crate::gen_::src::inspector::protocol::Debugger::{
    BreakLocation, DebugSymbols, Location, LocationRange, ResolvedBreakpoint, Scope, ScriptPosition, SearchMatch,
    WasmDisassemblyChunk,
};
use crate::gen_::src::inspector::protocol::HeapProfiler::{
    SamplingHeapProfile, SamplingHeapProfileNode, SamplingHeapProfileSample,
};
use crate::gen_::src::inspector::protocol::Profiler::{
    CoverageRange, FunctionCoverage, PositionTickInfo, Profile, ProfileNode, ScriptCoverage,
};
use crate::gen_::src::inspector::protocol::Protocol::DictionaryValue;
use crate::gen_::src::inspector::protocol::Runtime::{
    CallArgument, CallFrame, CustomPreview, DeepSerializedValue, EntryPreview, ExceptionDetails,
    ExecutionContextDescription, InternalPropertyDescriptor, ObjectPreview, PrivatePropertyDescriptor,
    PropertyDescriptor, PropertyPreview, RemoteObject, SerializationOptions, StackTrace, StackTraceId,
};
use crate::gen_::src::inspector::protocol::Schema::Domain;
use crate::lib::algorithm::lower_bound_with_comp_2;
use crate::lib::iterator::__wrap_iter;
use crate::lib::memory::{
    Call, ConstructAt, NewWithNativeModule, NewWithTask, SharedPtrSharedPtrDefaultDeleteU8, allocator, default_delete,
    make_unique, make_unique_with_args_2, make_unique_with_args_move, shared_ptr, unique_ptr,
};
use crate::lib::optional::{OptionalString16, __optional_destruct_base, __optional_move_base, optional, optional_2};
use crate::lib::span::span;
use crate::lib::split_buffer::__split_buffer;
use crate::lib::string::{add_str, string};
use crate::lib::tuple::IGNORE_STATIC;
use crate::lib::vector::{VectorI8Span, vector};
use crate::src::copies::lib::memory::make_unique_with_args_incoming_deferred_message;
use crate::src::inspector::string_16::String16;
use crate::src::inspector::string_util::ProtocolTypeTraitsString16;
use crate::third_party::inspector_protocol::crdtp::cbor::{
    CBORTokenTag, CBORTokenizer, EnvelopeEncoder, encode_double, encode_false, encode_indefinite_length_array_start,
    encode_indefinite_length_map_start, encode_int32, encode_stop, encode_string8, encode_true,
};
use crate::third_party::inspector_protocol::crdtp::serializable::Serializable;
use crate::third_party::inspector_protocol::crdtp::span::{span_equals_i8, span_less_than_i8};
use crate::third_party::inspector_protocol::crdtp::status::{Error, Status, StatusOr};
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeserializerState {
    pub storage: shared_ptr<vector<u8, allocator<u8>>>,
    pub tokenizer: CBORTokenizer,
    pub status: Status,
    pub field_path: VectorI8Span,
}

impl DeserializerState {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.field_path.destroy();
        self.tokenizer.destroy();
        self.storage.destroy();
    }

    #[inline]
    pub unsafe fn storage(&self) -> Ptr<shared_ptr<vector<u8, allocator<u8>>>> { self.storage.p() }

    #[inline]
    pub unsafe fn tokenizer(&self) -> Ptr<CBORTokenizer> { self.tokenizer.p() }
}

impl rt::Destroy for DeserializerState {
    #[inline(always)]
    unsafe fn destroy(this: *mut DeserializerState) { DeserializerState::destroy(&*this) }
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
    pub bytes: Ptr<vector<u8, allocator<u8>>>,
    pub envelope: EnvelopeEncoder,
}

impl ContainerSerializer {
    #[inline]
    pub unsafe fn add_field_2<T: Copy, U: Copy>(&self, field_name: span<i8>, value: Ptr<T>)
    where
        U: SerializeBreakLocation<T>,
    {
        encode_string8(span::with_first(field_name.data().cast(), field_name.size()), self.bytes);
        <U as SerializeBreakLocation<T>>::serialize(*value, self.bytes);
    }

    #[inline]
    pub unsafe fn add_field<T: Copy, U: Copy>(&self, field_name: span<i8>, value: Ptr<T>)
    where
        U: Serialize<T>,
    {
        encode_string8(span::with_first(field_name.data().cast(), field_name.size()), self.bytes);
        <U as Serialize<T>>::serialize(value, self.bytes);
    }

    #[inline]
    pub unsafe fn add_field_optional_2<T: Copy, U: Copy>(&self, field_name: span<i8>, value: Ptr<optional_2<T>>)
    where
        U: SerializeBreakLocation<T>,
    {
        if !value.has_value() {
            return;
        }
        self.add_field_2::<_, U>(field_name, value.value());
    }

    #[inline]
    pub unsafe fn add_field_optional<T: Copy, U: Copy>(
        &self,
        field_name: span<i8>,
        value: Ptr<optional<T, __optional_move_base<T, __optional_destruct_base<T>>>>,
    ) where
        U: Serialize<T>,
    {
        if !value.base.has_value() {
            return;
        }
        self.add_field::<_, U>(field_name, value.value());
    }

    #[inline]
    pub unsafe fn add_field_unique_ptr<T: Copy, U: Copy>(
        &self,
        field_name: span<i8>,
        value: unique_ptr<T, default_delete<T>>,
    ) where
        U: Serialize<T>,
    {
        if !value.to_bool() {
            return;
        }
        self.add_field::<_, U>(field_name, value.deref());
    }

    #[inline]
    pub unsafe fn add_field_dictionary_value(&self, field_name: span<i8>, value: Ptr<DictionaryValue>) {
        encode_string8(span::with_first(field_name.data().cast(), field_name.size()), self.bytes);
        Protocol::ProtocolTypeTraits::<DictionaryValue>::serialize(value.cast(), self.bytes);
    }

    #[inline]
    pub unsafe fn add_field_unique_ptr_dictionary_value(
        &self,
        field_name: span<i8>,
        value: unique_ptr<DictionaryValue, default_delete<DictionaryValue>>,
    ) {
        if !value.to_bool() {
            return;
        }
        self.add_field_dictionary_value(field_name, value.deref());
    }
}

pub trait Serialize<T>: Sized {
    unsafe fn serialize(value: Ptr<T>, bytes: Ptr<vector<u8, allocator<u8>>>);
}

pub trait SerializeBreakLocation<T>: Sized {
    unsafe fn serialize(value: T, bytes: Ptr<vector<u8, allocator<u8>>>);
}

impl<T: Copy, U: Copy> AddField<Ptr<T>, T, U> for ContainerSerializer
where
    U: Serialize<T>,
{
    #[inline(always)]
    unsafe fn add_field(&self, field_name: span<i8>, value: Ptr<T>) {
        ContainerSerializer::add_field::<T, U>(self, field_name, value)
    }
}

impl<T: Copy, U: Copy> AddField<unique_ptr<T, default_delete<T>>, T, U> for ContainerSerializer
where
    U: Serialize<T>,
{
    #[inline(always)]
    unsafe fn add_field(&self, field_name: span<i8>, value: unique_ptr<T, default_delete<T>>) {
        ContainerSerializer::add_field_unique_ptr::<T, U>(self, field_name, value)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectSerializer {
    pub owned_bytes: vector<u8, allocator<u8>>,
    pub serializer: ContainerSerializer,
}

impl ObjectSerializer {
    #[inline]
    pub unsafe fn add_field_2<T: Copy, U: Copy>(&self, name: span<i8>, field: Ptr<T>)
    where
        U: SerializeBreakLocation<T>,
    {
        self.serializer.add_field_2::<_, U>(name, field);
    }

    #[inline]
    pub unsafe fn add_field_optional<T: Copy, U: Copy>(&self, name: span<i8>, field: Ptr<optional_2<T>>)
    where
        U: SerializeBreakLocation<T>,
    {
        self.serializer.add_field_optional_2::<_, U>(name, field);
    }

    #[inline]
    pub unsafe fn add_field_optional_2<T: Copy, U: Copy>(
        &self,
        name: span<i8>,
        field: Ptr<optional<T, __optional_move_base<T, __optional_destruct_base<T>>>>,
    ) where
        U: Serialize<T>,
    {
        self.serializer.add_field_optional::<_, U>(name, field);
    }

    #[inline]
    pub unsafe fn add_field<T: Copy, U: Copy, V: Copy>(&self, name: span<i8>, field: T)
    where
        ContainerSerializer: AddField<T, U, V>,
    {
        <ContainerSerializer as AddField<T, U, V>>::add_field(&self.serializer, name, field);
    }

    #[inline]
    pub unsafe fn add_field_dictionary_value(
        &self,
        name: span<i8>,
        field: unique_ptr<DictionaryValue, default_delete<DictionaryValue>>,
    ) {
        self.serializer.add_field_unique_ptr_dictionary_value(name, field);
    }
}

impl rt::Destroy for ObjectSerializer {
    #[inline(always)]
    unsafe fn destroy(this: *mut ObjectSerializer) { ObjectSerializer::destroy(&*this) }
}

pub trait AddField<T, T_2, U>: Sized {
    unsafe fn add_field(&self, field_name: span<i8>, value: T);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeserializerDescriptor {
    pub fields: Ptr<DeserializerDescriptorField>,
    pub field_count: usize,
    pub mandatory_field_mask: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeserializerDescriptorField {
    pub name: span<i8>,
    pub is_optional: bool,
    pub deserializer: Option<unsafe fn(*mut DeserializerState, *mut rt::c_void) -> bool>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProtocolTypeTraitsVector<T> {
    pub _empty: u8,
    pub _of: PhantomData<T>,
}

impl<T: Copy> ProtocolTypeTraitsVector<vector<T, allocator<T>>> {
    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn deserialize<U: Copy>(state: Ptr<DeserializerState>, value: Ptr<vector<T, allocator<T>>>) -> bool
    where
        __split_buffer<T>: rt::Destroy,
        Ptr<T>: ConstructAt,
        U: DeserializeWithValueLocation<T>,
    {
        let tokenizer = state.tokenizer();
        if matches!(tokenizer.token_tag(), CBORTokenTag::ENVELOPE) {
            tokenizer.enter_envelope();
        }
        if !matches!(tokenizer.token_tag(), CBORTokenTag::ARRAY_START) {
            state.register_error(Error::CBOR_ARRAY_START_EXPECTED);
            return false;
        }
        tokenizer.next();
        while !matches!(tokenizer.token_tag(), CBORTokenTag::STOP) {
            value.emplace_back();
            if !<U as DeserializeWithValueLocation<T>>::deserialize(state, value.back_mut()) {
                return false;
            }
            tokenizer.next();
        }
        true
    }

    #[inline]
    pub unsafe fn serialize<U: Copy>(value: Ptr<vector<T, allocator<T>>>, bytes: Ptr<vector<u8, allocator<u8>>>)
    where
        U: SerializeBreakLocation<T>,
    {
        rt::local!(
            container_serializer = ContainerSerializer::construct(bytes, encode_indefinite_length_array_start())
        );
        for item in rt::each(value.begin().__i, value.end().__i) {
            <U as SerializeBreakLocation<T>>::serialize(*item, bytes);
        }
        container_serializer.encode_stop();
    }
}

impl ProtocolTypeTraitsVector<vector<String16, allocator<String16>>> {
    #[inline]
    pub unsafe fn deserialize_string16(
        state: Ptr<DeserializerState>,
        value: Ptr<vector<String16, allocator<String16>>>,
    ) -> bool {
        let tokenizer = state.tokenizer();
        if matches!(tokenizer.token_tag(), CBORTokenTag::ENVELOPE) {
            tokenizer.enter_envelope();
        }
        if !matches!(tokenizer.token_tag(), CBORTokenTag::ARRAY_START) {
            state.register_error(Error::CBOR_ARRAY_START_EXPECTED);
            return false;
        }
        tokenizer.next();
        while !matches!(tokenizer.token_tag(), CBORTokenTag::STOP) {
            value.emplace_back_2();
            if !ProtocolTypeTraitsString16::deserialize(state, value.back_mut()) {
                return false;
            }
            tokenizer.next();
        }
        true
    }

    #[inline]
    pub unsafe fn serialize_string16(
        value: Ptr<vector<String16, allocator<String16>>>,
        bytes: Ptr<vector<u8, allocator<u8>>>,
    ) {
        rt::local!(
            container_serializer = ContainerSerializer::construct(bytes, encode_indefinite_length_array_start())
        );
        for item in rt::each(value.begin().__i, value.end().__i) {
            ProtocolTypeTraitsString16::serialize(item, bytes);
        }
        container_serializer.encode_stop();
    }
}

pub trait DeserializeWithValueLocation<T>: Sized {
    unsafe fn deserialize(state: Ptr<DeserializerState>, value: Ptr<T>) -> bool;
}

rt::forward!(ProtocolTypeTraitsVector<vector<i32, allocator<i32>>> as DeserializeWithValue<i32>: deserialize(state: Ptr<DeserializerState>, value: Ptr<vector<i32, allocator<i32>>>) -> bool = Self::deserialize::<ProtocolTypeTraitsI32>);

impl<T: Copy> DeserializeWithValue<unique_ptr<T, default_delete<T>>>
    for ProtocolTypeTraitsVector<vector<unique_ptr<T, default_delete<T>>, allocator<unique_ptr<T, default_delete<T>>>>>
where
    __split_buffer<unique_ptr<T, default_delete<T>>>: rt::Destroy,
    unique_ptr<T, default_delete<T>>: rt::Destroy,
    DeserializableProtocolObject<T>: Deserialize<T>,
    default_delete<T>: Call<T, (), (), ()>,
{
    #[inline(always)]
    unsafe fn deserialize(
        state: Ptr<DeserializerState>,
        value: Ptr<vector<unique_ptr<T, default_delete<T>>, allocator<unique_ptr<T, default_delete<T>>>>>,
    ) -> bool {
        ProtocolTypeTraitsVector::<vector<unique_ptr<T, default_delete<T>>, allocator<unique_ptr<T, default_delete<T>>>>>::deserialize::<ProtocolTypeTraitsUniquePtr<unique_ptr<T, default_delete<T>>>>(state, value)
    }
}

rt::forward!(ProtocolTypeTraitsVector<vector<String16, allocator<String16>>> as DeserializeWithValue<String16>: deserialize(state: Ptr<DeserializerState>, value: Ptr<vector<String16, allocator<String16>>>) -> bool = Self::deserialize_string16);
rt::forward!(ProtocolTypeTraitsVector<vector<i32, allocator<i32>>> as Serialize<vector<i32, allocator<i32>>>: serialize(value: Ptr<vector<i32, allocator<i32>>>, bytes: Ptr<vector<u8, allocator<u8>>>) = Self::serialize::<ProtocolTypeTraitsI32>);

impl<T: Copy> Serialize<vector<unique_ptr<T, default_delete<T>>, allocator<unique_ptr<T, default_delete<T>>>>>
    for ProtocolTypeTraitsVector<vector<unique_ptr<T, default_delete<T>>, allocator<unique_ptr<T, default_delete<T>>>>>
where
    T: AppendSerialized,
{
    #[inline(always)]
    unsafe fn serialize(
        value: Ptr<vector<unique_ptr<T, default_delete<T>>, allocator<unique_ptr<T, default_delete<T>>>>>,
        bytes: Ptr<vector<u8, allocator<u8>>>,
    ) {
        ProtocolTypeTraitsVector::<vector<unique_ptr<T, default_delete<T>>, allocator<unique_ptr<T, default_delete<T>>>>>::serialize::<ProtocolTypeTraitsUniquePtr<unique_ptr<T, default_delete<T>>>>(value, bytes)
    }
}

rt::forward!(ProtocolTypeTraitsVector<vector<String16, allocator<String16>>> as Serialize<vector<String16, allocator<String16>>>: serialize(value: Ptr<vector<String16, allocator<String16>>>, bytes: Ptr<vector<u8, allocator<u8>>>) = Self::serialize_string16);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProtocolTypeTraitsUniquePtrVectorUniquePtr<T> {
    pub _empty: u8,
    pub _of: PhantomData<T>,
}

impl<T: Copy>
    ProtocolTypeTraitsUniquePtrVectorUniquePtr<
        unique_ptr<vector<T, allocator<T>>, default_delete<vector<T, allocator<T>>>>,
    >
{
    #[inline]
    pub unsafe fn deserialize(
        state: Ptr<DeserializerState>,
        value: Ptr<unique_ptr<vector<T, allocator<T>>, default_delete<vector<T, allocator<T>>>>>,
    ) -> bool
    where
        unique_ptr<vector<T, allocator<T>>, default_delete<vector<T, allocator<T>>>>: rt::Destroy,
        ProtocolTypeTraitsVector<vector<T, allocator<T>>>: DeserializeWithValue<T>,
        default_delete<vector<T, allocator<T>>>: Call<vector<T, allocator<T>>, (), (), ()>,
    {
        rt::scoped!(
            unique_ptr<vector<T, allocator<T>>, default_delete<vector<T, allocator<T>>>>,
            res = make_unique::<_, unique_ptr<vector<T, allocator<T>>, default_delete<vector<T, allocator<T>>>>>(
                vector::<T, allocator<T>>::new()
            )
        );
        if !<ProtocolTypeTraitsVector<vector<T, allocator<T>>> as DeserializeWithValue<T>>::deserialize(
            state,
            res.get(),
        ) {
            return false;
        }
        value.assign_move::<(), (), ()>(res.p());
        true
    }
}

pub trait DeserializeWithValue<T>: Sized {
    unsafe fn deserialize(state: Ptr<DeserializerState>, value: Ptr<vector<T, allocator<T>>>) -> bool;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeferredMessage {
    pub base: Serializable,
}

rt::derives!(DeferredMessage, base: Serializable);

impl DeferredMessage {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<DeferredMessageVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) { Serializable::destroy(self); }

    #[inline(always)]
    pub unsafe fn make_deserializer(&self, ret: Ptr<DeserializerState>) {
        ((*self.p().cast::<Ptr<DeferredMessageVtable>>()).make_deserializer)(ret.raw(), self.p().raw())
    }

    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: Serializable::new() };
        this.vptr = Ptr::new(rt::table!(DEFERRED_MESSAGE_VTABLE));
        this
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeferredMessageVtable {
    pub append_serialized: unsafe fn(*const DeferredMessage, *mut vector<u8, allocator<u8>>),
    pub destroy: unsafe fn(*mut DeferredMessage),
    pub delete: unsafe fn(*mut DeferredMessage),
    pub make_deserializer: unsafe fn(*mut DeserializerState, *const DeferredMessage),
}

pub static DEFERRED_MESSAGE_VTABLE: rt::Const<(rt::VTable<DeferredMessageVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: DeferredMessageVtable {
        append_serialized: |p0, p1| rt::pure_virtual(),
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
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
    pub _of: PhantomData<T>,
}

impl ProtocolTypeTraitsOptional<optional_2<bool>> {
    #[inline]
    pub unsafe fn deserialize(state: Ptr<DeserializerState>, value: Ptr<optional_2<bool>>) -> bool {
        let mut res = false;
        if !ProtocolTypeTraitsBool::deserialize(state, res.p()) {
            return false;
        }
        *value.m() = optional_2::from_value(res);
        true
    }
}

impl ProtocolTypeTraitsOptional<optional_2<f64>> {
    #[inline]
    pub unsafe fn deserialize(state: Ptr<DeserializerState>, value: Ptr<optional_2<f64>>) -> bool {
        let mut res = 0.0f64;
        if !ProtocolTypeTraitsF64::deserialize(state, res.p()) {
            return false;
        }
        value.assign_move(Ptr::to(&mut optional_2::from_value(res)));
        true
    }
}

impl ProtocolTypeTraitsOptional<optional_2<i32>> {
    #[inline]
    pub unsafe fn deserialize(state: Ptr<DeserializerState>, value: Ptr<optional_2<i32>>) -> bool {
        let mut res: i32 = 0;
        if !ProtocolTypeTraitsI32::deserialize(state, res.p()) {
            return false;
        }
        value.assign_move(Ptr::to(&mut optional_2::from_value(res)));
        true
    }
}

impl ProtocolTypeTraitsOptional<OptionalString16> {
    #[inline]
    pub unsafe fn deserialize(state: Ptr<DeserializerState>, value: Ptr<OptionalString16>) -> bool {
        rt::scoped!(String16, res = String16::new());
        if !ProtocolTypeTraitsString16::deserialize(state, res.p()) {
            return false;
        }
        value.assign_value_string16(res.p());
        true
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeserializableProtocolObject<T> {
    pub _empty: u8,
    pub _of: PhantomData<T>,
}

impl<T: Copy> DeserializableProtocolObject<T> {
    #[inline]
    pub unsafe fn read_from(bytes: Ptr<vector<u8, allocator<u8>>>) -> StatusOr<unique_ptr<T, default_delete<T>>>
    where
        unique_ptr<T, default_delete<T>>: rt::Destroy,
        Self: Deserialize<T>,
    {
        rt::object!(state = DeserializerState::construct(Ptr::to(&mut rt::scoped(vector::new_move(bytes)).0)));
        {
            rt::scoped!(unique_ptr<T, default_delete<T>>, res = <Self as Deserialize<T>>::deserialize(state));
            if res.to_bool() {
                return StatusOr::<unique_ptr<T, default_delete<T>>>::new(res.p());
            }
        }
        StatusOr::<unique_ptr<T, default_delete<T>>>::from_status(state.status())
    }

    /// Short-hand for legacy clients. This would swallow any errors, consider
    /// using read_from.
    #[inline]
    pub unsafe fn from_binary(bytes: Ptr<u8>, size: usize) -> unique_ptr<T, default_delete<T>>
    where
        unique_ptr<T, default_delete<T>>: rt::Destroy,
        T: New + DeserializerDescriptor_2,
    {
        let mut value = unique_ptr::<T, default_delete<T>>::with_ptr(rt::new_at(
            rt::operator_new(size_of::<T>()).cast::<T>(),
            <T as New>::new(),
        ));
        let _value = rt::guard(value.p());
        rt::local!(deserializer, DeserializerState);
        rt::scoped(DeferredMessage::from_span(span::with_first(bytes, size))).0.make_deserializer(deserializer);
        let _deserializer = rt::guard(deserializer);
        IGNORE_STATIC.p().assign(Ptr::to(&mut Self::deserialize_with_value(deserializer, value.get())));
        core::mem::forget(_value);
        value
    }

    #[inline]
    pub unsafe fn deserialize_with_value(state: Ptr<DeserializerState>, value: Ptr<T>) -> bool
    where
        T: DeserializerDescriptor_2,
    {
        <T as DeserializerDescriptor_2>::deserializer_descriptor().deserialize(state, value.cast())
    }

    #[inline]
    pub unsafe fn deserialize(state: Ptr<DeserializerState>) -> unique_ptr<T, default_delete<T>>
    where
        unique_ptr<T, default_delete<T>>: rt::Destroy,
        T: New + DeserializerDescriptor_2,
    {
        rt::scoped!(unique_ptr<T, default_delete<T>>, value = unique_ptr::<T, default_delete<T>>::with_ptr(rt::new_at(rt::operator_new(size_of::<T>()).cast::<T>(), <T as New>::new())));
        if Self::deserialize_with_value(state, value.get()) {
            return unique_ptr::new_move(value.p());
        }
        unique_ptr::from_ptrrtcvoid(Ptr::null())
    }
}

impl DeserializableProtocolObject<RemoteObject> {
    #[inline]
    pub unsafe fn from_binary_remote_object(
        bytes: Ptr<u8>,
        size: usize,
    ) -> unique_ptr<RemoteObject, default_delete<RemoteObject>> {
        let p = rt::operator_new(size_of::<RemoteObject>()).cast::<RemoteObject>();
        p.construct();
        let mut value = unique_ptr::<RemoteObject, default_delete<RemoteObject>>::with_ptr(p);
        let _value = rt::guard(value.p());
        rt::local!(deserializer, DeserializerState);
        rt::scoped(DeferredMessage::from_span(span::with_first(bytes, size))).0.make_deserializer(deserializer);
        let _deserializer = rt::guard(deserializer);
        IGNORE_STATIC.p().assign(Ptr::to(&mut Self::deserialize_with_value(deserializer, value.get())));
        core::mem::forget(_value);
        value
    }

    #[inline]
    pub unsafe fn deserialize_remote_object(
        state: Ptr<DeserializerState>,
    ) -> unique_ptr<RemoteObject, default_delete<RemoteObject>> {
        let p = rt::operator_new(size_of::<RemoteObject>()).cast::<RemoteObject>();
        p.construct();
        rt::scoped!(unique_ptr<RemoteObject, default_delete<RemoteObject>>, value = unique_ptr::<RemoteObject, default_delete<RemoteObject>>::with_ptr(p));
        if Self::deserialize_with_value(state, value.get()) {
            return unique_ptr::new_move(value.p());
        }
        unique_ptr::from_ptrrtcvoid(Ptr::null())
    }
}

impl DeserializableProtocolObject<Scope> {
    #[inline]
    pub unsafe fn deserialize_scope(state: Ptr<DeserializerState>) -> unique_ptr<Scope, default_delete<Scope>> {
        let p = rt::operator_new(size_of::<Scope>()).cast::<Scope>();
        p.construct();
        rt::scoped!(unique_ptr<Scope, default_delete<Scope>>, value = unique_ptr::<Scope, default_delete<Scope>>::with_ptr(p));
        if Self::deserialize_with_value(state, value.get()) {
            return unique_ptr::new_move(value.p());
        }
        unique_ptr::from_ptrrtcvoid(Ptr::null())
    }
}

impl DeserializableProtocolObject<ProfileNode> {
    #[inline]
    pub unsafe fn deserialize_profile_node(
        state: Ptr<DeserializerState>,
    ) -> unique_ptr<ProfileNode, default_delete<ProfileNode>> {
        let p = rt::operator_new(size_of::<ProfileNode>()).cast::<ProfileNode>();
        p.construct();
        rt::scoped!(unique_ptr<ProfileNode, default_delete<ProfileNode>>, value = unique_ptr::<ProfileNode, default_delete<ProfileNode>>::with_ptr(p));
        if Self::deserialize_with_value(state, value.get()) {
            return unique_ptr::new_move(value.p());
        }
        unique_ptr::from_ptrrtcvoid(Ptr::null())
    }
}

impl DeserializableProtocolObject<CallFrame> {
    #[inline]
    pub unsafe fn deserialize_call_frame(
        state: Ptr<DeserializerState>,
    ) -> unique_ptr<CallFrame, default_delete<CallFrame>> {
        let p = rt::operator_new(size_of::<CallFrame>()).cast::<CallFrame>();
        p.construct();
        rt::scoped!(unique_ptr<CallFrame, default_delete<CallFrame>>, value = unique_ptr::<CallFrame, default_delete<CallFrame>>::with_ptr(p));
        if Self::deserialize_with_value(state, value.get()) {
            return unique_ptr::new_move(value.p());
        }
        unique_ptr::from_ptrrtcvoid(Ptr::null())
    }
}

impl DeserializableProtocolObject<ObjectPreview> {
    #[inline]
    pub unsafe fn deserialize_object_preview(
        state: Ptr<DeserializerState>,
    ) -> unique_ptr<ObjectPreview, default_delete<ObjectPreview>> {
        let p = rt::operator_new(size_of::<ObjectPreview>()).cast::<ObjectPreview>();
        p.construct();
        rt::scoped!(unique_ptr<ObjectPreview, default_delete<ObjectPreview>>, value = unique_ptr::<ObjectPreview, default_delete<ObjectPreview>>::with_ptr(p));
        if Self::deserialize_with_value(state, value.get()) {
            return unique_ptr::new_move(value.p());
        }
        unique_ptr::from_ptrrtcvoid(Ptr::null())
    }
}

impl DeserializableProtocolObject<PropertyPreview> {
    #[inline]
    pub unsafe fn deserialize_property_preview(
        state: Ptr<DeserializerState>,
    ) -> unique_ptr<PropertyPreview, default_delete<PropertyPreview>> {
        let p = rt::operator_new(size_of::<PropertyPreview>()).cast::<PropertyPreview>();
        p.construct();
        rt::scoped!(unique_ptr<PropertyPreview, default_delete<PropertyPreview>>, value = unique_ptr::<PropertyPreview, default_delete<PropertyPreview>>::with_ptr(p));
        if Self::deserialize_with_value(state, value.get()) {
            return unique_ptr::new_move(value.p());
        }
        unique_ptr::from_ptrrtcvoid(Ptr::null())
    }
}

pub trait Deserialize<T>: Sized {
    unsafe fn deserialize(state: Ptr<DeserializerState>) -> unique_ptr<T, default_delete<T>>;
}

pub trait New: Sized {
    unsafe fn new() -> Self;
}

pub trait DeserializerDescriptor_2: Sized {
    unsafe fn deserializer_descriptor() -> Ptr<DeserializerDescriptor>;
}

rt::forward!(DeserializableProtocolObject<Location> as Deserialize<Location>: deserialize(state: Ptr<DeserializerState>) -> unique_ptr<Location, default_delete<Location>> = Self::deserialize);
rt::forward!(DeserializableProtocolObject<LocationRange> as Deserialize<LocationRange>: deserialize(state: Ptr<DeserializerState>) -> unique_ptr<LocationRange, default_delete<LocationRange>> = Self::deserialize);
rt::forward!(DeserializableProtocolObject<ScriptPosition> as Deserialize<ScriptPosition>: deserialize(state: Ptr<DeserializerState>) -> unique_ptr<ScriptPosition, default_delete<ScriptPosition>> = Self::deserialize);
rt::forward!(DeserializableProtocolObject<SamplingHeapProfileNode> as Deserialize<SamplingHeapProfileNode>: deserialize(state: Ptr<DeserializerState>) -> unique_ptr<SamplingHeapProfileNode, default_delete<SamplingHeapProfileNode>> = Self::deserialize);
rt::forward!(DeserializableProtocolObject<SamplingHeapProfileSample> as Deserialize<SamplingHeapProfileSample>: deserialize(state: Ptr<DeserializerState>) -> unique_ptr<SamplingHeapProfileSample, default_delete<SamplingHeapProfileSample>> = Self::deserialize);
rt::forward!(DeserializableProtocolObject<CoverageRange> as Deserialize<CoverageRange>: deserialize(state: Ptr<DeserializerState>) -> unique_ptr<CoverageRange, default_delete<CoverageRange>> = Self::deserialize);
rt::forward!(DeserializableProtocolObject<FunctionCoverage> as Deserialize<FunctionCoverage>: deserialize(state: Ptr<DeserializerState>) -> unique_ptr<FunctionCoverage, default_delete<FunctionCoverage>> = Self::deserialize);
rt::forward!(DeserializableProtocolObject<PositionTickInfo> as Deserialize<PositionTickInfo>: deserialize(state: Ptr<DeserializerState>) -> unique_ptr<PositionTickInfo, default_delete<PositionTickInfo>> = Self::deserialize);
rt::forward!(DeserializableProtocolObject<CallArgument> as Deserialize<CallArgument>: deserialize(state: Ptr<DeserializerState>) -> unique_ptr<CallArgument, default_delete<CallArgument>> = Self::deserialize);
rt::forward!(DeserializableProtocolObject<CustomPreview> as Deserialize<CustomPreview>: deserialize(state: Ptr<DeserializerState>) -> unique_ptr<CustomPreview, default_delete<CustomPreview>> = Self::deserialize);
rt::forward!(DeserializableProtocolObject<DeepSerializedValue> as Deserialize<DeepSerializedValue>: deserialize(state: Ptr<DeserializerState>) -> unique_ptr<DeepSerializedValue, default_delete<DeepSerializedValue>> = Self::deserialize);
rt::forward!(DeserializableProtocolObject<EntryPreview> as Deserialize<EntryPreview>: deserialize(state: Ptr<DeserializerState>) -> unique_ptr<EntryPreview, default_delete<EntryPreview>> = Self::deserialize);
rt::forward!(DeserializableProtocolObject<SerializationOptions> as Deserialize<SerializationOptions>: deserialize(state: Ptr<DeserializerState>) -> unique_ptr<SerializationOptions, default_delete<SerializationOptions>> = Self::deserialize);
rt::forward!(DeserializableProtocolObject<StackTrace> as Deserialize<StackTrace>: deserialize(state: Ptr<DeserializerState>) -> unique_ptr<StackTrace, default_delete<StackTrace>> = Self::deserialize);
rt::forward!(DeserializableProtocolObject<StackTraceId> as Deserialize<StackTraceId>: deserialize(state: Ptr<DeserializerState>) -> unique_ptr<StackTraceId, default_delete<StackTraceId>> = Self::deserialize);
rt::forward!(DeserializableProtocolObject<Scope> as Deserialize<Scope>: deserialize(state: Ptr<DeserializerState>) -> unique_ptr<Scope, default_delete<Scope>> = Self::deserialize_scope);
rt::forward!(DeserializableProtocolObject<ProfileNode> as Deserialize<ProfileNode>: deserialize(state: Ptr<DeserializerState>) -> unique_ptr<ProfileNode, default_delete<ProfileNode>> = Self::deserialize_profile_node);
rt::forward!(DeserializableProtocolObject<CallFrame> as Deserialize<CallFrame>: deserialize(state: Ptr<DeserializerState>) -> unique_ptr<CallFrame, default_delete<CallFrame>> = Self::deserialize_call_frame);
rt::forward!(DeserializableProtocolObject<ObjectPreview> as Deserialize<ObjectPreview>: deserialize(state: Ptr<DeserializerState>) -> unique_ptr<ObjectPreview, default_delete<ObjectPreview>> = Self::deserialize_object_preview);
rt::forward!(DeserializableProtocolObject<PropertyPreview> as Deserialize<PropertyPreview>: deserialize(state: Ptr<DeserializerState>) -> unique_ptr<PropertyPreview, default_delete<PropertyPreview>> = Self::deserialize_property_preview);
rt::forward!(DeserializableProtocolObject<RemoteObject> as Deserialize<RemoteObject>: deserialize(state: Ptr<DeserializerState>) -> unique_ptr<RemoteObject, default_delete<RemoteObject>> = Self::deserialize_remote_object);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProtocolObject<T> {
    pub base: Serializable,
    pub _of: PhantomData<T>,
}

rt::derives!([T: Copy] ProtocolObject<T>, base: Serializable);

impl<T: Copy> ProtocolObject<T> {
    #[inline]
    pub unsafe fn destroy(&self) { Serializable::destroy(self); }

    #[inline]
    pub unsafe fn clone(&self) -> unique_ptr<T, default_delete<T>>
    where
        unique_ptr<T, default_delete<T>>: rt::Destroy,
        StatusOr<unique_ptr<T, default_delete<T>>>: rt::Destroy,
        T: AppendSerialized,
        DeserializableProtocolObject<T>: Deserialize<T>,
    {
        rt::scoped!(vector<u8, allocator<u8>>, serialized = vector::<u8, allocator<u8>>::new());
        self.p().cast::<T>().append_serialized(serialized.p());
        unique_ptr::new_move(
            Ptr::to(
                &mut rt::scoped(DeserializableProtocolObject::<T>::read_from(Ptr::to(
                    &mut rt::scoped(vector::new_move(serialized.p())).0,
                )))
                .0,
            )
            .value_move(),
        )
    }
}

impl ProtocolObject<ConsoleMessage> {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: Serializable::new(), _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(PROTOCOL_OBJECT_CONSOLE_MESSAGE_VTABLE));
        this
    }
}

impl ProtocolObject<BreakLocation> {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: Serializable::new(), _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(PROTOCOL_OBJECT_BREAK_LOCATION_VTABLE));
        this
    }
}

impl ProtocolObject<Debugger::CallFrame> {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: Serializable::new(), _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(PROTOCOL_OBJECT_CALL_FRAME_VTABLE));
        this
    }
}

impl ProtocolObject<DebugSymbols> {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: Serializable::new(), _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(PROTOCOL_OBJECT_DEBUG_SYMBOLS_VTABLE));
        this
    }
}

impl ProtocolObject<Location> {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: Serializable::new(), _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(PROTOCOL_OBJECT_LOCATION_VTABLE));
        this
    }
}

impl ProtocolObject<LocationRange> {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: Serializable::new(), _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(PROTOCOL_OBJECT_LOCATION_RANGE_VTABLE));
        this
    }
}

impl ProtocolObject<ResolvedBreakpoint> {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: Serializable::new(), _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(PROTOCOL_OBJECT_RESOLVED_BREAKPOINT_VTABLE));
        this
    }
}

impl ProtocolObject<Scope> {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: Serializable::new(), _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(PROTOCOL_OBJECT_SCOPE_VTABLE));
        this
    }
}

impl ProtocolObject<ScriptPosition> {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: Serializable::new(), _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(PROTOCOL_OBJECT_SCRIPT_POSITION_VTABLE));
        this
    }
}

impl ProtocolObject<SearchMatch> {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: Serializable::new(), _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(PROTOCOL_OBJECT_SEARCH_MATCH_VTABLE));
        this
    }
}

impl ProtocolObject<WasmDisassemblyChunk> {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: Serializable::new(), _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(PROTOCOL_OBJECT_WASM_DISASSEMBLY_CHUNK_VTABLE));
        this
    }
}

impl ProtocolObject<SamplingHeapProfile> {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: Serializable::new(), _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(PROTOCOL_OBJECT_SAMPLING_HEAP_PROFILE_VTABLE));
        this
    }
}

impl ProtocolObject<SamplingHeapProfileNode> {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: Serializable::new(), _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(PROTOCOL_OBJECT_SAMPLING_HEAP_PROFILE_NODE_VTABLE));
        this
    }
}

impl ProtocolObject<SamplingHeapProfileSample> {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: Serializable::new(), _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(PROTOCOL_OBJECT_SAMPLING_HEAP_PROFILE_SAMPLE_VTABLE));
        this
    }
}

impl ProtocolObject<CoverageRange> {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: Serializable::new(), _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(PROTOCOL_OBJECT_COVERAGE_RANGE_VTABLE));
        this
    }
}

impl ProtocolObject<FunctionCoverage> {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: Serializable::new(), _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(PROTOCOL_OBJECT_FUNCTION_COVERAGE_VTABLE));
        this
    }
}

impl ProtocolObject<PositionTickInfo> {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: Serializable::new(), _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(PROTOCOL_OBJECT_POSITION_TICK_INFO_VTABLE));
        this
    }
}

impl ProtocolObject<Profile> {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: Serializable::new(), _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(PROTOCOL_OBJECT_PROFILE_VTABLE));
        this
    }
}

impl ProtocolObject<ProfileNode> {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: Serializable::new(), _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(PROTOCOL_OBJECT_PROFILE_NODE_VTABLE));
        this
    }
}

impl ProtocolObject<ScriptCoverage> {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: Serializable::new(), _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(PROTOCOL_OBJECT_SCRIPT_COVERAGE_VTABLE));
        this
    }
}

impl ProtocolObject<CallArgument> {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: Serializable::new(), _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(PROTOCOL_OBJECT_CALL_ARGUMENT_VTABLE));
        this
    }
}

impl ProtocolObject<CallFrame> {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: Serializable::new(), _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(PROTOCOL_OBJECT_CALL_FRAME_2_VTABLE));
        this
    }
}

impl ProtocolObject<CustomPreview> {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: Serializable::new(), _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(PROTOCOL_OBJECT_CUSTOM_PREVIEW_VTABLE));
        this
    }
}

impl ProtocolObject<DeepSerializedValue> {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: Serializable::new(), _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(PROTOCOL_OBJECT_DEEP_SERIALIZED_VALUE_VTABLE));
        this
    }
}

impl ProtocolObject<EntryPreview> {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: Serializable::new(), _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(PROTOCOL_OBJECT_ENTRY_PREVIEW_VTABLE));
        this
    }
}

impl ProtocolObject<ExceptionDetails> {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: Serializable::new(), _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(PROTOCOL_OBJECT_EXCEPTION_DETAILS_VTABLE));
        this
    }
}

impl ProtocolObject<ExecutionContextDescription> {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: Serializable::new(), _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(PROTOCOL_OBJECT_EXECUTION_CONTEXT_DESCRIPTION_VTABLE));
        this
    }
}

impl ProtocolObject<InternalPropertyDescriptor> {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: Serializable::new(), _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(PROTOCOL_OBJECT_INTERNAL_PROPERTY_DESCRIPTOR_VTABLE));
        this
    }
}

impl ProtocolObject<ObjectPreview> {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: Serializable::new(), _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(PROTOCOL_OBJECT_OBJECT_PREVIEW_VTABLE));
        this
    }
}

impl ProtocolObject<PrivatePropertyDescriptor> {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: Serializable::new(), _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(PROTOCOL_OBJECT_PRIVATE_PROPERTY_DESCRIPTOR_VTABLE));
        this
    }
}

impl ProtocolObject<PropertyDescriptor> {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: Serializable::new(), _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(PROTOCOL_OBJECT_PROPERTY_DESCRIPTOR_VTABLE));
        this
    }
}

impl ProtocolObject<PropertyPreview> {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: Serializable::new(), _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(PROTOCOL_OBJECT_PROPERTY_PREVIEW_VTABLE));
        this
    }
}

impl ProtocolObject<RemoteObject> {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: Serializable::new(), _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(PROTOCOL_OBJECT_REMOTE_OBJECT_VTABLE));
        this
    }
}

impl ProtocolObject<SerializationOptions> {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: Serializable::new(), _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(PROTOCOL_OBJECT_SERIALIZATION_OPTIONS_VTABLE));
        this
    }
}

impl ProtocolObject<StackTrace> {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: Serializable::new(), _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(PROTOCOL_OBJECT_STACK_TRACE_VTABLE));
        this
    }
}

impl ProtocolObject<StackTraceId> {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: Serializable::new(), _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(PROTOCOL_OBJECT_STACK_TRACE_ID_VTABLE));
        this
    }
}

impl ProtocolObject<Domain> {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: Serializable::new(), _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(PROTOCOL_OBJECT_DOMAIN_VTABLE));
        this
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProtocolObjectVtable<T> {
    pub append_serialized: unsafe fn(*const ProtocolObject<T>, *mut vector<u8, allocator<u8>>),
    pub destroy: unsafe fn(*mut ProtocolObject<T>),
    pub delete: unsafe fn(*mut ProtocolObject<T>),
    pub _of: PhantomData<T>,
}

pub static PROTOCOL_OBJECT_CONSOLE_MESSAGE_VTABLE: rt::Const<(rt::VTable<ProtocolObjectVtable<ConsoleMessage>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: ProtocolObjectVtable::<ConsoleMessage> {
            append_serialized: |p0, p1| rt::pure_virtual(),
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            _of: PhantomData,
        },
    },));

pub static PROTOCOL_OBJECT_BREAK_LOCATION_VTABLE: rt::Const<(rt::VTable<ProtocolObjectVtable<BreakLocation>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: ProtocolObjectVtable::<BreakLocation> {
            append_serialized: |p0, p1| rt::pure_virtual(),
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            _of: PhantomData,
        },
    },));

pub static PROTOCOL_OBJECT_CALL_FRAME_VTABLE: rt::Const<(rt::VTable<ProtocolObjectVtable<Debugger::CallFrame>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: ProtocolObjectVtable::<Debugger::CallFrame> {
            append_serialized: |p0, p1| rt::pure_virtual(),
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            _of: PhantomData,
        },
    },));

pub static PROTOCOL_OBJECT_DEBUG_SYMBOLS_VTABLE: rt::Const<(rt::VTable<ProtocolObjectVtable<DebugSymbols>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: ProtocolObjectVtable::<DebugSymbols> {
            append_serialized: |p0, p1| rt::pure_virtual(),
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            _of: PhantomData,
        },
    },));

pub static PROTOCOL_OBJECT_LOCATION_VTABLE: rt::Const<(rt::VTable<ProtocolObjectVtable<Location>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: ProtocolObjectVtable::<Location> {
            append_serialized: |p0, p1| rt::pure_virtual(),
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            _of: PhantomData,
        },
    },));

pub static PROTOCOL_OBJECT_LOCATION_RANGE_VTABLE: rt::Const<(rt::VTable<ProtocolObjectVtable<LocationRange>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: ProtocolObjectVtable::<LocationRange> {
            append_serialized: |p0, p1| rt::pure_virtual(),
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            _of: PhantomData,
        },
    },));

pub static PROTOCOL_OBJECT_RESOLVED_BREAKPOINT_VTABLE: rt::Const<(
    rt::VTable<ProtocolObjectVtable<ResolvedBreakpoint>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ProtocolObjectVtable::<ResolvedBreakpoint> {
        append_serialized: |p0, p1| rt::pure_virtual(),
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        _of: PhantomData,
    },
},));

pub static PROTOCOL_OBJECT_SCOPE_VTABLE: rt::Const<(rt::VTable<ProtocolObjectVtable<Scope>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: ProtocolObjectVtable::<Scope> {
            append_serialized: |p0, p1| rt::pure_virtual(),
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            _of: PhantomData,
        },
    },));

pub static PROTOCOL_OBJECT_SCRIPT_POSITION_VTABLE: rt::Const<(rt::VTable<ProtocolObjectVtable<ScriptPosition>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: ProtocolObjectVtable::<ScriptPosition> {
            append_serialized: |p0, p1| rt::pure_virtual(),
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            _of: PhantomData,
        },
    },));

pub static PROTOCOL_OBJECT_SEARCH_MATCH_VTABLE: rt::Const<(rt::VTable<ProtocolObjectVtable<SearchMatch>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: ProtocolObjectVtable::<SearchMatch> {
            append_serialized: |p0, p1| rt::pure_virtual(),
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            _of: PhantomData,
        },
    },));

pub static PROTOCOL_OBJECT_WASM_DISASSEMBLY_CHUNK_VTABLE: rt::Const<(
    rt::VTable<ProtocolObjectVtable<WasmDisassemblyChunk>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ProtocolObjectVtable::<WasmDisassemblyChunk> {
        append_serialized: |p0, p1| rt::pure_virtual(),
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        _of: PhantomData,
    },
},));

pub static PROTOCOL_OBJECT_SAMPLING_HEAP_PROFILE_VTABLE: rt::Const<(
    rt::VTable<ProtocolObjectVtable<SamplingHeapProfile>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ProtocolObjectVtable::<SamplingHeapProfile> {
        append_serialized: |p0, p1| rt::pure_virtual(),
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        _of: PhantomData,
    },
},));

pub static PROTOCOL_OBJECT_SAMPLING_HEAP_PROFILE_NODE_VTABLE: rt::Const<(
    rt::VTable<ProtocolObjectVtable<SamplingHeapProfileNode>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ProtocolObjectVtable::<SamplingHeapProfileNode> {
        append_serialized: |p0, p1| rt::pure_virtual(),
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        _of: PhantomData,
    },
},));

pub static PROTOCOL_OBJECT_SAMPLING_HEAP_PROFILE_SAMPLE_VTABLE: rt::Const<(
    rt::VTable<ProtocolObjectVtable<SamplingHeapProfileSample>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ProtocolObjectVtable::<SamplingHeapProfileSample> {
        append_serialized: |p0, p1| rt::pure_virtual(),
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        _of: PhantomData,
    },
},));

pub static PROTOCOL_OBJECT_COVERAGE_RANGE_VTABLE: rt::Const<(rt::VTable<ProtocolObjectVtable<CoverageRange>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: ProtocolObjectVtable::<CoverageRange> {
            append_serialized: |p0, p1| rt::pure_virtual(),
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            _of: PhantomData,
        },
    },));

pub static PROTOCOL_OBJECT_FUNCTION_COVERAGE_VTABLE: rt::Const<(rt::VTable<ProtocolObjectVtable<FunctionCoverage>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: ProtocolObjectVtable::<FunctionCoverage> {
            append_serialized: |p0, p1| rt::pure_virtual(),
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            _of: PhantomData,
        },
    },));

pub static PROTOCOL_OBJECT_POSITION_TICK_INFO_VTABLE: rt::Const<(rt::VTable<ProtocolObjectVtable<PositionTickInfo>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: ProtocolObjectVtable::<PositionTickInfo> {
            append_serialized: |p0, p1| rt::pure_virtual(),
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            _of: PhantomData,
        },
    },));

pub static PROTOCOL_OBJECT_PROFILE_VTABLE: rt::Const<(rt::VTable<ProtocolObjectVtable<Profile>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: ProtocolObjectVtable::<Profile> {
            append_serialized: |p0, p1| rt::pure_virtual(),
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            _of: PhantomData,
        },
    },));

pub static PROTOCOL_OBJECT_PROFILE_NODE_VTABLE: rt::Const<(rt::VTable<ProtocolObjectVtable<ProfileNode>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: ProtocolObjectVtable::<ProfileNode> {
            append_serialized: |p0, p1| rt::pure_virtual(),
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            _of: PhantomData,
        },
    },));

pub static PROTOCOL_OBJECT_SCRIPT_COVERAGE_VTABLE: rt::Const<(rt::VTable<ProtocolObjectVtable<ScriptCoverage>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: ProtocolObjectVtable::<ScriptCoverage> {
            append_serialized: |p0, p1| rt::pure_virtual(),
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            _of: PhantomData,
        },
    },));

pub static PROTOCOL_OBJECT_CALL_ARGUMENT_VTABLE: rt::Const<(rt::VTable<ProtocolObjectVtable<CallArgument>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: ProtocolObjectVtable::<CallArgument> {
            append_serialized: |p0, p1| rt::pure_virtual(),
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            _of: PhantomData,
        },
    },));

pub static PROTOCOL_OBJECT_CALL_FRAME_2_VTABLE: rt::Const<(rt::VTable<ProtocolObjectVtable<CallFrame>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: ProtocolObjectVtable::<CallFrame> {
            append_serialized: |p0, p1| rt::pure_virtual(),
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            _of: PhantomData,
        },
    },));

pub static PROTOCOL_OBJECT_CUSTOM_PREVIEW_VTABLE: rt::Const<(rt::VTable<ProtocolObjectVtable<CustomPreview>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: ProtocolObjectVtable::<CustomPreview> {
            append_serialized: |p0, p1| rt::pure_virtual(),
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            _of: PhantomData,
        },
    },));

pub static PROTOCOL_OBJECT_DEEP_SERIALIZED_VALUE_VTABLE: rt::Const<(
    rt::VTable<ProtocolObjectVtable<DeepSerializedValue>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ProtocolObjectVtable::<DeepSerializedValue> {
        append_serialized: |p0, p1| rt::pure_virtual(),
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        _of: PhantomData,
    },
},));

pub static PROTOCOL_OBJECT_ENTRY_PREVIEW_VTABLE: rt::Const<(rt::VTable<ProtocolObjectVtable<EntryPreview>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: ProtocolObjectVtable::<EntryPreview> {
            append_serialized: |p0, p1| rt::pure_virtual(),
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            _of: PhantomData,
        },
    },));

pub static PROTOCOL_OBJECT_EXCEPTION_DETAILS_VTABLE: rt::Const<(rt::VTable<ProtocolObjectVtable<ExceptionDetails>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: ProtocolObjectVtable::<ExceptionDetails> {
            append_serialized: |p0, p1| rt::pure_virtual(),
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            _of: PhantomData,
        },
    },));

pub static PROTOCOL_OBJECT_EXECUTION_CONTEXT_DESCRIPTION_VTABLE: rt::Const<(
    rt::VTable<ProtocolObjectVtable<ExecutionContextDescription>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ProtocolObjectVtable::<ExecutionContextDescription> {
        append_serialized: |p0, p1| rt::pure_virtual(),
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        _of: PhantomData,
    },
},));

pub static PROTOCOL_OBJECT_INTERNAL_PROPERTY_DESCRIPTOR_VTABLE: rt::Const<(
    rt::VTable<ProtocolObjectVtable<InternalPropertyDescriptor>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ProtocolObjectVtable::<InternalPropertyDescriptor> {
        append_serialized: |p0, p1| rt::pure_virtual(),
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        _of: PhantomData,
    },
},));

pub static PROTOCOL_OBJECT_OBJECT_PREVIEW_VTABLE: rt::Const<(rt::VTable<ProtocolObjectVtable<ObjectPreview>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: ProtocolObjectVtable::<ObjectPreview> {
            append_serialized: |p0, p1| rt::pure_virtual(),
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            _of: PhantomData,
        },
    },));

pub static PROTOCOL_OBJECT_PRIVATE_PROPERTY_DESCRIPTOR_VTABLE: rt::Const<(
    rt::VTable<ProtocolObjectVtable<PrivatePropertyDescriptor>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ProtocolObjectVtable::<PrivatePropertyDescriptor> {
        append_serialized: |p0, p1| rt::pure_virtual(),
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        _of: PhantomData,
    },
},));

pub static PROTOCOL_OBJECT_PROPERTY_DESCRIPTOR_VTABLE: rt::Const<(
    rt::VTable<ProtocolObjectVtable<PropertyDescriptor>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ProtocolObjectVtable::<PropertyDescriptor> {
        append_serialized: |p0, p1| rt::pure_virtual(),
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        _of: PhantomData,
    },
},));

pub static PROTOCOL_OBJECT_PROPERTY_PREVIEW_VTABLE: rt::Const<(rt::VTable<ProtocolObjectVtable<PropertyPreview>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: ProtocolObjectVtable::<PropertyPreview> {
            append_serialized: |p0, p1| rt::pure_virtual(),
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            _of: PhantomData,
        },
    },));

pub static PROTOCOL_OBJECT_REMOTE_OBJECT_VTABLE: rt::Const<(rt::VTable<ProtocolObjectVtable<RemoteObject>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: ProtocolObjectVtable::<RemoteObject> {
            append_serialized: |p0, p1| rt::pure_virtual(),
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            _of: PhantomData,
        },
    },));

pub static PROTOCOL_OBJECT_SERIALIZATION_OPTIONS_VTABLE: rt::Const<(
    rt::VTable<ProtocolObjectVtable<SerializationOptions>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ProtocolObjectVtable::<SerializationOptions> {
        append_serialized: |p0, p1| rt::pure_virtual(),
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        _of: PhantomData,
    },
},));

pub static PROTOCOL_OBJECT_STACK_TRACE_VTABLE: rt::Const<(rt::VTable<ProtocolObjectVtable<StackTrace>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: ProtocolObjectVtable::<StackTrace> {
            append_serialized: |p0, p1| rt::pure_virtual(),
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            _of: PhantomData,
        },
    },));

pub static PROTOCOL_OBJECT_STACK_TRACE_ID_VTABLE: rt::Const<(rt::VTable<ProtocolObjectVtable<StackTraceId>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: ProtocolObjectVtable::<StackTraceId> {
            append_serialized: |p0, p1| rt::pure_virtual(),
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            _of: PhantomData,
        },
    },));

pub static PROTOCOL_OBJECT_DOMAIN_VTABLE: rt::Const<(rt::VTable<ProtocolObjectVtable<Domain>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: ProtocolObjectVtable::<Domain> {
            append_serialized: |p0, p1| rt::pure_virtual(),
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            _of: PhantomData,
        },
    },));

pub trait AppendSerialized: Sized {
    unsafe fn append_serialized(&self, bytes: Ptr<vector<u8, allocator<u8>>>);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProtocolTypeTraits<T> {
    pub _empty: u8,
    pub _of: PhantomData<T>,
}

impl<T: Copy> ProtocolTypeTraits<T> {
    #[inline]
    pub unsafe fn serialize(value: Ptr<T>, bytes: Ptr<vector<u8, allocator<u8>>>)
    where
        T: AppendSerialized,
    {
        value.cast::<T>().append_serialized(bytes);
    }
}

impl<T: Copy> Serialize<T> for ProtocolTypeTraits<T>
where
    T: AppendSerialized,
{
    #[inline(always)]
    unsafe fn serialize(value: Ptr<T>, bytes: Ptr<vector<u8, allocator<u8>>>) {
        ProtocolTypeTraits::<T>::serialize(value, bytes)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProtocolTypeTraitsUniquePtr<T> {
    pub _empty: u8,
    pub _of: PhantomData<T>,
}

impl<T: Copy> ProtocolTypeTraitsUniquePtr<unique_ptr<T, default_delete<T>>> {
    #[inline]
    pub unsafe fn deserialize(state: Ptr<DeserializerState>, value: Ptr<unique_ptr<T, default_delete<T>>>) -> bool
    where
        unique_ptr<T, default_delete<T>>: rt::Destroy,
        DeserializableProtocolObject<T>: Deserialize<T>,
        default_delete<T>: Call<T, (), (), ()>,
    {
        rt::scoped!(unique_ptr<T, default_delete<T>>, res = <DeserializableProtocolObject<T> as Deserialize<T>>::deserialize(state));
        if !res.to_bool() {
            return false;
        }
        value.assign_move::<(), (), ()>(res.p());
        true
    }

    #[inline]
    pub unsafe fn serialize(value: unique_ptr<T, default_delete<T>>, bytes: Ptr<vector<u8, allocator<u8>>>)
    where
        T: AppendSerialized,
    {
        ProtocolTypeTraits::<T>::serialize(value.deref(), bytes);
    }
}

impl<T: Copy> DeserializeWithValueLocation<unique_ptr<T, default_delete<T>>>
    for ProtocolTypeTraitsUniquePtr<unique_ptr<T, default_delete<T>>>
where
    unique_ptr<T, default_delete<T>>: rt::Destroy,
    DeserializableProtocolObject<T>: Deserialize<T>,
    default_delete<T>: Call<T, (), (), ()>,
{
    #[inline(always)]
    unsafe fn deserialize(state: Ptr<DeserializerState>, value: Ptr<unique_ptr<T, default_delete<T>>>) -> bool {
        ProtocolTypeTraitsUniquePtr::<unique_ptr<T, default_delete<T>>>::deserialize(state, value)
    }
}

impl<T: Copy> SerializeBreakLocation<unique_ptr<T, default_delete<T>>>
    for ProtocolTypeTraitsUniquePtr<unique_ptr<T, default_delete<T>>>
where
    T: AppendSerialized,
{
    #[inline(always)]
    unsafe fn serialize(value: unique_ptr<T, default_delete<T>>, bytes: Ptr<vector<u8, allocator<u8>>>) {
        ProtocolTypeTraitsUniquePtr::<unique_ptr<T, default_delete<T>>>::serialize(value, bytes)
    }
}

macro_rules! v8_crdtp_serialize_field {
    ($name:expr, $field:expr, $serializer:expr) => {
        $serializer.add_field::<_, crate::src::inspector::string_util::ProtocolTypeTraitsString16>(
            crate::third_party::inspector_protocol::crdtp::span::make_span::<5>($name),
            $field,
        )
    };
    ($name:expr, $field:expr, $serializer:expr, $t:ty) => {
        $serializer.add_field_unique_ptr::<_, $t>(
            crate::third_party::inspector_protocol::crdtp::span::make_span::<6>($name),
            $field,
        )
    };
}
pub(crate) use v8_crdtp_serialize_field;

impl DeserializerState {
    /// Creates a state from the raw bytes received from the peer.
    pub unsafe fn construct(&self, bytes: Ptr<vector<u8, allocator<u8>>>) {
        self.m().storage =
            <shared_ptr<vector<u8, allocator<u8>>>>::with_ptr::<SharedPtrSharedPtrDefaultDeleteU8>(rt::new_at(
                rt::operator_new(size_of::<vector<u8, allocator<u8>>>()).cast::<vector<u8, allocator<u8>>>(),
                vector::new_move(bytes),
            ));
        self.tokenizer.construct(span::<u8>::from_value_u8_vector(self.storage.deref()));
        self.m().status = Status::new();
        self.m().field_path = VectorI8Span::new();
    }

    /// Creates the state from the part of another message.
    pub unsafe fn construct_with_storage(&self, mut storage: shared_ptr<vector<u8, allocator<u8>>>, span: span<u8>) {
        let _storage = rt::guard(storage.p());
        self.m().storage = shared_ptr::new_move(storage.p());
        self.tokenizer.construct(span);
        self.m().status = Status::new();
        self.m().field_path = VectorI8Span::new();
    }

    /// Registers |error|, unless the tokenizer's status is already an error.
    pub unsafe fn register_error(&self, error: Error) {
        if self.tokenizer.status().ok() {
            self.m().status = Status::with_error(error, self.tokenizer.status().pos);
        }
    }

    /// Registers |name| as a segment of the field path.
    pub unsafe fn register_field_path(&self, name: span<i8>) { self.field_path.push_back_copy(name); }

    /// Produces an error message considering |tokenizer.Status()|,
    /// status, and field_path.
    pub unsafe fn error_message(&self, ret: Ptr<string>, message_name: span<i8>) {
        *ret.m() = string::with_value(c"Failed to deserialize ".p(), rt::zeroed!(allocator<i8>));
        let _msg = rt::guard(ret);
        ret.append_with_last_str_wrap_iter(message_name.begin(), message_name.end());
        let mut field = (self.field_path.size() as i32).wrapping_sub(1);
        while field >= 0 {
            ret.append_i8(c".".p());
            ret.append_with_last_str_wrap_iter(
                self.field_path.index(field as usize).begin(),
                self.field_path.index(field as usize).end(),
            );
            field -= 1;
        }
        let s = self.status();
        if !s.ok() {
            rt::object!(string, t = s.to_ascii_string());
            rt::object!(string, t_2 = add_str(c" - ".p(), t));
            ret.add_assign(t_2);
        }
        core::mem::forget(_msg);
    }

    pub unsafe fn status(&self) -> Status {
        if !self.tokenizer.status().ok() {
            return self.tokenizer.status();
        }
        self.status
    }
}

#[inline]
pub unsafe fn get_mandatory_field_mask(fields: Ptr<DeserializerDescriptorField>, count: usize) -> i32 {
    let mut mask: i32 = 0;
    for i in 0..count {
        if !fields.add(i).is_optional {
            mask |= 1i32.wrapping_shl(i as u32);
        }
    }
    mask
}

impl DeserializerDescriptor {
    pub unsafe fn construct(&self, fields: Ptr<DeserializerDescriptorField>, field_count: usize) {
        self.m().fields = fields;
        self.m().field_count = field_count;
        self.m().mandatory_field_mask = get_mandatory_field_mask(fields, field_count);
    }

    pub unsafe fn deserialize(&self, state: Ptr<DeserializerState>, obj: Ptr<rt::c_void>) -> bool {
        let tokenizer = state.tokenizer();
        // As a special compatibility quirk, allow empty objects if
        // no mandatory fields are required.
        if matches!(tokenizer.token_tag(), CBORTokenTag::DONE) && self.mandatory_field_mask == 0 {
            return true;
        }
        if matches!(tokenizer.token_tag(), CBORTokenTag::ENVELOPE) {
            tokenizer.enter_envelope();
        }
        if !matches!(tokenizer.token_tag(), CBORTokenTag::MAP_START) {
            state.register_error(Error::CBOR_MAP_START_EXPECTED);
            return false;
        }
        tokenizer.next();
        let mut seen_mandatory_fields: i32 = 0;
        while !matches!(tokenizer.token_tag(), CBORTokenTag::STOP) {
            if !matches!(tokenizer.token_tag(), CBORTokenTag::STRING8) {
                state.register_error(Error::CBOR_INVALID_MAP_KEY);
                return false;
            }
            let u_key = tokenizer.get_string8();
            let key = span::<i8>::with_first(u_key.data().cast(), u_key.size());
            tokenizer.next();
            if !self.deserialize_field(state, key, seen_mandatory_fields.p(), obj) {
                return false;
            }
            tokenizer.next();
        }
        // Only compute mandatory fields once per type.
        let mut missing_fields = seen_mandatory_fields ^ self.mandatory_field_mask;
        if missing_fields != 0 {
            let mut idx: i32 = 0;
            while (missing_fields & 1) == 0 {
                missing_fields >>= 1;
                idx = idx.wrapping_add(1);
            }
            state.register_error(Error::BINDINGS_MANDATORY_FIELD_MISSING);
            state.register_field_path(self.fields.offset(idx as isize).name);
            return false;
        }
        true
    }

    pub unsafe fn deserialize_field(
        &self,
        state: Ptr<DeserializerState>,
        name: span<i8>,
        seen_mandatory_fields: Ptr<i32>,
        obj: Ptr<rt::c_void>,
    ) -> bool {
        // TODO(caseq): consider checking if the sought field is the one
        // after the last deserialized.
        let begin = self.fields;
        let end = self.fields.add(self.field_count);
        let entry = lower_bound_with_comp_2(
            begin,
            end,
            name.p(),
            |field_desc: Ptr<DeserializerDescriptorField>, field_name: span<i8>| {
                span_less_than_i8(field_desc.name, field_name)
            },
        );
        // Unknown field is not an error -- we may be working against an
        // implementation of a later version of the protocol.
        // TODO(caseq): support unknown arrays and maps not enclosed by an envelope.
        if entry == end || !span_equals_i8(entry.name, name) {
            return true;
        }
        if !rt::known(entry.deserializer)(state.raw(), obj.raw()) {
            state.register_field_path(name);
            return false;
        }
        if !entry.is_optional {
            *seen_mandatory_fields.m() |= 1i32.wrapping_shl(rt::ptr_diff(entry, begin) as u32);
        }
        true
    }
}

impl ProtocolTypeTraitsBool {
    pub unsafe fn deserialize(state: Ptr<DeserializerState>, value: Ptr<bool>) -> bool {
        let tag = state.tokenizer().token_tag();
        if matches!(tag, CBORTokenTag::TRUE_VALUE) {
            *value.m() = true;
            return true;
        }
        if matches!(tag, CBORTokenTag::FALSE_VALUE) {
            *value.m() = false;
            return true;
        }
        state.register_error(Error::BINDINGS_BOOL_VALUE_EXPECTED);
        false
    }

    pub unsafe fn serialize(value: bool, bytes: Ptr<vector<u8, allocator<u8>>>) {
        bytes.push_back_move(if value { encode_true() } else { encode_false() });
    }
}

rt::forward!(ProtocolTypeTraitsBool as SerializeBreakLocation<bool>: serialize(value: bool, bytes: Ptr<vector<u8, allocator<u8>>>) = Self::serialize);

impl ProtocolTypeTraitsI32 {
    pub unsafe fn deserialize(state: Ptr<DeserializerState>, value: Ptr<i32>) -> bool {
        if !matches!(state.tokenizer().token_tag(), CBORTokenTag::INT32) {
            state.register_error(Error::BINDINGS_INT32_VALUE_EXPECTED);
            return false;
        }
        *value.m() = state.tokenizer().get_int32();
        true
    }
}

rt::forward!(ProtocolTypeTraitsI32 as DeserializeWithValueLocation<i32>: deserialize(state: Ptr<DeserializerState>, value: Ptr<i32>) -> bool = Self::deserialize);

impl ProtocolTypeTraitsI32 {
    pub unsafe fn serialize(value: i32, bytes: Ptr<vector<u8, allocator<u8>>>) { encode_int32(value, bytes); }
}

rt::forward!(ProtocolTypeTraitsI32 as SerializeBreakLocation<i32>: serialize(value: i32, bytes: Ptr<vector<u8, allocator<u8>>>) = Self::serialize);

impl ContainerSerializer {
    pub unsafe fn construct(&self, bytes: Ptr<vector<u8, allocator<u8>>>, tag: u8) {
        self.m().bytes = bytes;
        self.m().envelope = EnvelopeEncoder::new();
        self.envelope.encode_start(self.bytes);
        self.bytes.push_back_copy(tag);
    }

    pub unsafe fn encode_stop(&self) {
        self.bytes.push_back_move(encode_stop());
        self.envelope.encode_stop(self.bytes);
    }
}

impl ObjectSerializer {
    pub unsafe fn construct(&self) {
        self.m().owned_bytes = vector::<u8, allocator<u8>>::new();
        self.serializer.construct(self.owned_bytes.p(), encode_indefinite_length_map_start());
    }

    pub unsafe fn destroy(&self) { self.owned_bytes.destroy(); }

    pub unsafe fn finish(&self) -> unique_ptr<Serializable, default_delete<Serializable>> {
        self.serializer.encode_stop();
        Serializable::from(Ptr::to(&mut rt::scoped(vector::new_move(self.owned_bytes.p())).0))
    }
}

impl ProtocolTypeTraitsF64 {
    pub unsafe fn deserialize(state: Ptr<DeserializerState>, value: Ptr<f64>) -> bool {
        // Double values that round-trip through JSON may end up getting represented
        // as an int32 (SIGNED, UNSIGNED) on the wire in CBOR. Therefore, we also
        // accept an INT32 here.
        if matches!(state.tokenizer().token_tag(), CBORTokenTag::INT32) {
            *value.m() = state.tokenizer().get_int32() as f64;
            return true;
        }
        if !matches!(state.tokenizer().token_tag(), CBORTokenTag::DOUBLE) {
            state.register_error(Error::BINDINGS_DOUBLE_VALUE_EXPECTED);
            return false;
        }
        *value.m() = state.tokenizer().get_double();
        true
    }

    pub unsafe fn serialize(value: f64, bytes: Ptr<vector<u8, allocator<u8>>>) { encode_double(value, bytes); }
}

rt::forward!(ProtocolTypeTraitsF64 as SerializeBreakLocation<f64>: serialize(value: f64, bytes: Ptr<vector<u8, allocator<u8>>>) = Self::serialize);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IncomingDeferredMessage {
    pub base: DeferredMessage,
    pub storage: shared_ptr<vector<u8, allocator<u8>>>,
    pub span: span<u8>,
}

rt::derives!(IncomingDeferredMessage, base: DeferredMessage);

impl IncomingDeferredMessage {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<IncomingDeferredMessageVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(INCOMING_DEFERRED_MESSAGE_VTABLE));
        self.storage.destroy();
        DeferredMessage::destroy(self);
    }

    /// Creates the state from the part of another message.
    /// Note storage is opaque and is mostly to retain ownership.
    /// It may be null in case caller owns the memory and will dispose
    /// of the message synchronously.
    #[inline]
    pub unsafe fn new(mut storage: shared_ptr<vector<u8, allocator<u8>>>, span: span<u8>) -> Self {
        let _storage = rt::guard(storage.p());
        let mut this = Self { base: DeferredMessage::new(), storage: shared_ptr::new_copy(storage), span };
        this.vptr = Ptr::new(rt::table!(INCOMING_DEFERRED_MESSAGE_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn make_deserializer(&self, ret: Ptr<DeserializerState>) {
        ret.construct_with_storage(shared_ptr::new_copy(self.storage), self.span);
    }

    #[inline]
    pub unsafe fn append_serialized(&self, out: Ptr<vector<u8, allocator<u8>>>) {
        out.insert_copy_with_last_wrap_iter_wrap_iter_wrap_iter(
            __wrap_iter::from_ptr(out.end_mut()),
            self.span.begin(),
            self.span.end(),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IncomingDeferredMessageVtable {
    pub append_serialized: unsafe fn(*const IncomingDeferredMessage, *mut vector<u8, allocator<u8>>),
    pub destroy: unsafe fn(*mut IncomingDeferredMessage),
    pub delete: unsafe fn(*mut IncomingDeferredMessage),
    pub make_deserializer: unsafe fn(*mut DeserializerState, *const IncomingDeferredMessage),
}

pub static INCOMING_DEFERRED_MESSAGE_VTABLE: rt::Const<(rt::VTable<IncomingDeferredMessageVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: IncomingDeferredMessageVtable {
            append_serialized: |p0, p1| unsafe { (*p0).append_serialized(Ptr::new(p1)) },
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            make_deserializer: |p0, p1| unsafe { (*p1).make_deserializer(Ptr::new(p0)) },
        },
    },));

rt::forward!(IncomingDeferredMessage as NewWithTask<shared_ptr<vector<u8, allocator<u8>>>, span<u8>>: new(storage: shared_ptr<vector<u8, allocator<u8>>>, span: span<u8>) -> Self = Self::new);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OutgoingDeferredMessage {
    pub base: DeferredMessage,
    pub serializable: unique_ptr<Serializable, default_delete<Serializable>>,
}

rt::derives!(OutgoingDeferredMessage, base: DeferredMessage);

impl OutgoingDeferredMessage {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<OutgoingDeferredMessageVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(OUTGOING_DEFERRED_MESSAGE_VTABLE));
        self.serializable.destroy::<(), (), (), ()>();
        DeferredMessage::destroy(self);
    }

    #[inline]
    pub unsafe fn new(mut serializable: unique_ptr<Serializable, default_delete<Serializable>>) -> Self {
        let _serializable = rt::guard(serializable.p());
        let mut this = Self { base: DeferredMessage::new(), serializable: unique_ptr::new_move(serializable.p()) };
        this.vptr = Ptr::new(rt::table!(OUTGOING_DEFERRED_MESSAGE_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn make_deserializer(&self, ret: Ptr<DeserializerState>) {
        rt::object!(vector<u8, allocator<u8>>, t = self.serializable.serialize());
        ret.construct(t);
    }

    #[inline]
    pub unsafe fn append_serialized(&self, out: Ptr<vector<u8, allocator<u8>>>) {
        self.serializable.append_serialized(out);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OutgoingDeferredMessageVtable {
    pub append_serialized: unsafe fn(*const OutgoingDeferredMessage, *mut vector<u8, allocator<u8>>),
    pub destroy: unsafe fn(*mut OutgoingDeferredMessage),
    pub delete: unsafe fn(*mut OutgoingDeferredMessage),
    pub make_deserializer: unsafe fn(*mut DeserializerState, *const OutgoingDeferredMessage),
}

pub static OUTGOING_DEFERRED_MESSAGE_VTABLE: rt::Const<(rt::VTable<OutgoingDeferredMessageVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: OutgoingDeferredMessageVtable {
            append_serialized: |p0, p1| unsafe { (*p0).append_serialized(Ptr::new(p1)) },
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            make_deserializer: |p0, p1| unsafe { (*p1).make_deserializer(Ptr::new(p0)) },
        },
    },));

rt::forward!(OutgoingDeferredMessage as NewWithNativeModule<unique_ptr<Serializable, default_delete<Serializable>>>: new(serializable: unique_ptr<Serializable, default_delete<Serializable>>) -> Self = Self::new);

impl DeferredMessage {
    pub unsafe fn from_serializable(
        mut serializeable: unique_ptr<Serializable, default_delete<Serializable>>,
    ) -> unique_ptr<Self, default_delete<Self>> {
        let _serializeable = rt::guard(serializeable.p());
        unique_ptr::<Self, default_delete<Self>>::from_unique_ptr(Ptr::to(
            &mut rt::scoped(make_unique_with_args_2::<OutgoingDeferredMessage, _, _>(serializeable.p())).0,
        ))
    }

    pub unsafe fn from_span(mut bytes: span<u8>) -> unique_ptr<Self, default_delete<Self>> {
        unique_ptr::<Self, default_delete<Self>>::from_unique_ptr(Ptr::to(
            &mut rt::scoped(make_unique_with_args_incoming_deferred_message(Ptr::to(&mut Ptr::null()), bytes.p())).0,
        ))
    }
}

impl ProtocolTypeTraitsDeferredMessageUniquePtr {
    pub unsafe fn deserialize(
        state: Ptr<DeserializerState>,
        value: Ptr<unique_ptr<DeferredMessage, default_delete<DeferredMessage>>>,
    ) -> bool {
        if !matches!(state.tokenizer().token_tag(), CBORTokenTag::ENVELOPE) {
            state.register_error(Error::CBOR_INVALID_ENVELOPE);
            return false;
        }
        {
            let mut t = rt::room!(span<u8>);
            value.assign(Ptr::to(
                &mut rt::scoped({
                    let p = state.storage();
                    t = state.tokenizer().get_envelope();
                    make_unique_with_args_move::<IncomingDeferredMessage, _, _, shared_ptr<vector<u8, allocator<u8>>>>(
                        *p,
                        t.p(),
                    )
                })
                .0,
            ));
        }
        true
    }
}

impl ProtocolTypeTraitsDeferredMessage {
    pub unsafe fn serialize(value: Ptr<DeferredMessage>, bytes: Ptr<vector<u8, allocator<u8>>>) {
        value.append_serialized(bytes);
    }
}

#[cfg(feature = "libv8.so")]
#[path = "../../../embed/third_party/inspector_protocol/crdtp/protocol_core.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
