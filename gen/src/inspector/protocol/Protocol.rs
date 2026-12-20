// Copyright 2016 The Chromium Authors
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From gen/src/inspector/protocol/Protocol.cpp, gen/src/inspector/protocol/Protocol.h

use crate::experimental::fuzztests::modules_fuzztest::New;
use crate::lib::memory::{
    UniquePtrBinaryValue, UniquePtrDictionaryValue, UniquePtrFundamentalValue, UniquePtrListValue, UniquePtrObject,
    UniquePtrStringValue, UniquePtrValue, default_delete, make_unique_with_args_move_2, unique_ptr,
};
use crate::lib::span::span;
use crate::lib::unordered_map::{UnorderedMapValueUniquePtr, eq, eq_hash_const_iterator};
use crate::lib::utility::{make_pair_3, pair};
use crate::lib::vector::{VectorContainerState, VectorString16Allocator, VectorValueUniquePtrAllocator, VectorWasmType};
use crate::src::copies::lib::vector::erase;
use crate::src::inspector::string_16::String16;
use crate::src::inspector::string_util::{Binary, StringUtil};
use crate::third_party::inspector_protocol::crdtp::cbor::{
    CBORTokenTag, CBORTokenizer, EnvelopeEncoder, encode_binary, encode_double, encode_false, encode_from_latin1,
    encode_from_utf16, encode_indefinite_length_array_start, encode_indefinite_length_map_start, encode_int32,
    encode_null, encode_stop, encode_string8, encode_true, parse_cbor,
};
use crate::third_party::inspector_protocol::crdtp::error_support::ErrorSupport;
use crate::third_party::inspector_protocol::crdtp::parser_handler::ParserHandler;
use crate::third_party::inspector_protocol::crdtp::protocol_core::DeserializerState;
use crate::third_party::inspector_protocol::crdtp::serializable::Serializable;
use crate::third_party::inspector_protocol::crdtp::status::{Error, Status};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Value {
    pub base: Serializable,
    pub m_type: ValueType,
}

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ValueType {
    TypeNull = 0,
    TypeBoolean,
    TypeInteger,
    TypeDouble,
    TypeString,
    TypeBinary,
    TypeObject,
    TypeArray,
    TypeImported,
}

impl Value {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Serializable::destroy(this as *mut Serializable); }

    #[inline]
    pub unsafe fn null() -> UniquePtrValue {
        UniquePtrValue::with_p(rt::new_at(rt::operator_new(size_of::<Self>()) as *mut Self, Self::new()))
    }

    #[inline]
    pub unsafe fn type_(this: *const Self) -> ValueType { (*this).m_type }

    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: Serializable::new(), m_type: ValueType::TypeNull };
        this.base.vptr = &raw const VALUE_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn with_type(type_: ValueType) -> Self {
        let mut this = Self { base: Serializable::new(), m_type: type_ };
        this.base.vptr = &raw const VALUE_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ValueVtable {
    pub append_serialized: unsafe fn(*const Value, *mut VectorWasmType),
    pub destroy: unsafe fn(*mut Value),
    pub delete: unsafe fn(*mut Value),
    pub as_boolean: unsafe fn(*const Value, *mut bool) -> bool,
    pub as_double: unsafe fn(*const Value, *mut f64) -> bool,
    pub as_integer: unsafe fn(*const Value, *mut i32) -> bool,
    pub as_string: unsafe fn(*const Value, *mut String16) -> bool,
    pub as_binary: unsafe fn(*const Value, *mut Binary) -> bool,
    pub clone: unsafe fn(*const Value) -> UniquePtrValue,
}

pub static VALUE_VTABLE: rt::Const<(rt::VTable<ValueVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ValueVtable {
        append_serialized: Value::append_serialized,
        destroy: Value::destroy,
        delete: |p0| unsafe {
            Value::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        as_boolean: Value::as_boolean,
        as_double: Value::as_double,
        as_integer: Value::as_integer,
        as_string: Value::as_string,
        as_binary: Value::as_binary,
        clone: Value::clone,
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FundamentalValue {
    pub base: Value,
    pub m_double_value: f64,
}

impl FundamentalValue {
    #[inline(always)]
    pub unsafe fn m_bool_value(&self) -> *mut bool { &raw const self.m_double_value as *mut bool }

    #[inline(always)]
    pub unsafe fn m_integer_value(&self) -> *mut i32 { &raw const self.m_double_value as *mut i32 }
}

impl FundamentalValue {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Value::destroy(this as *mut Value); }

    #[inline]
    pub unsafe fn create(value: bool) -> UniquePtrFundamentalValue {
        UniquePtrFundamentalValue::with_p(rt::new_at(
            rt::operator_new(size_of::<Self>()) as *mut Self,
            Self::new(value),
        ))
    }

    #[inline]
    pub unsafe fn create_i32(value: i32) -> UniquePtrFundamentalValue {
        UniquePtrFundamentalValue::with_p(rt::new_at(
            rt::operator_new(size_of::<Self>()) as *mut Self,
            Self::from_i32(value),
        ))
    }

    #[inline]
    pub unsafe fn create_f64(value: f64) -> UniquePtrFundamentalValue {
        UniquePtrFundamentalValue::with_p(rt::new_at(
            rt::operator_new(size_of::<Self>()) as *mut Self,
            Self::from_f64(value),
        ))
    }

    #[inline]
    pub unsafe fn new(value: bool) -> Self {
        let mut this = Self { base: Value::with_type(ValueType::TypeBoolean), m_double_value: 0.0 };
        this.base.base.vptr = &raw const FUNDAMENTAL_VALUE_VTABLE.0.0.slots as *const rt::Table;
        *this.m_bool_value() = value;
        this
    }

    #[inline]
    pub unsafe fn from_i32(value: i32) -> Self {
        let mut this = Self { base: Value::with_type(ValueType::TypeInteger), m_double_value: 0.0 };
        this.base.base.vptr = &raw const FUNDAMENTAL_VALUE_VTABLE.0.0.slots as *const rt::Table;
        *this.m_integer_value() = value;
        this
    }

    #[inline]
    pub unsafe fn from_f64(value: f64) -> Self {
        let mut this = Self { base: Value::with_type(ValueType::TypeDouble), m_double_value: value };
        this.base.base.vptr = &raw const FUNDAMENTAL_VALUE_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FundamentalValueVtable {
    pub append_serialized: unsafe fn(*const FundamentalValue, *mut VectorWasmType),
    pub destroy: unsafe fn(*mut FundamentalValue),
    pub delete: unsafe fn(*mut FundamentalValue),
    pub as_boolean: unsafe fn(*const FundamentalValue, *mut bool) -> bool,
    pub as_double: unsafe fn(*const FundamentalValue, *mut f64) -> bool,
    pub as_integer: unsafe fn(*const FundamentalValue, *mut i32) -> bool,
    pub as_string: unsafe fn(*const FundamentalValue, *mut String16) -> bool,
    pub as_binary: unsafe fn(*const FundamentalValue, *mut Binary) -> bool,
    pub clone: unsafe fn(*const FundamentalValue) -> UniquePtrValue,
}

pub static FUNDAMENTAL_VALUE_VTABLE: rt::Const<(rt::VTable<FundamentalValueVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FundamentalValueVtable {
        append_serialized: FundamentalValue::append_serialized,
        destroy: FundamentalValue::destroy,
        delete: |p0| unsafe {
            FundamentalValue::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        as_boolean: FundamentalValue::as_boolean,
        as_double: FundamentalValue::as_double,
        as_integer: FundamentalValue::as_integer,
        as_string: |p0, p1| unsafe { Value::as_string(p0 as *const Value, p1) },
        as_binary: |p0, p1| unsafe { Value::as_binary(p0 as *const Value, p1) },
        clone: FundamentalValue::clone,
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringValue {
    pub base: Value,
    pub m_string_value: String16,
}

impl StringValue {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.base.vptr = &raw const STRING_VALUE_VTABLE.0.0.slots as *const rt::Table;
        String16::destroy(&raw mut (*this).m_string_value);
        Value::destroy(this as *mut Value);
    }

    #[inline]
    pub unsafe fn create(value: *const String16) -> UniquePtrStringValue {
        let p = rt::operator_new(size_of::<Self>()) as *mut Self;
        Self::construct(p, value);
        UniquePtrStringValue::with_p(p)
    }

    #[inline]
    pub unsafe fn create_str(value: *const i8) -> UniquePtrStringValue {
        let p = rt::operator_new(size_of::<Self>()) as *mut Self;
        Self::construct_from_str(p, value);
        UniquePtrStringValue::with_p(p)
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, value: *const String16) {
        *(this as *mut Value) = Value::with_type(ValueType::TypeString);
        (*this).base.base.vptr = &raw const STRING_VALUE_VTABLE.0.0.slots as *const rt::Table;
        String16::construct_copy(&raw mut (*this).m_string_value, value);
    }

    #[inline]
    pub unsafe fn construct_from_str(this: *mut Self, value: *const i8) {
        *(this as *mut Value) = Value::with_type(ValueType::TypeString);
        (*this).base.base.vptr = &raw const STRING_VALUE_VTABLE.0.0.slots as *const rt::Table;
        String16::construct_from_str(&raw mut (*this).m_string_value, value);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringValueVtable {
    pub append_serialized: unsafe fn(*const StringValue, *mut VectorWasmType),
    pub destroy: unsafe fn(*mut StringValue),
    pub delete: unsafe fn(*mut StringValue),
    pub as_boolean: unsafe fn(*const StringValue, *mut bool) -> bool,
    pub as_double: unsafe fn(*const StringValue, *mut f64) -> bool,
    pub as_integer: unsafe fn(*const StringValue, *mut i32) -> bool,
    pub as_string: unsafe fn(*const StringValue, *mut String16) -> bool,
    pub as_binary: unsafe fn(*const StringValue, *mut Binary) -> bool,
    pub clone: unsafe fn(*const StringValue) -> UniquePtrValue,
}

pub static STRING_VALUE_VTABLE: rt::Const<(rt::VTable<StringValueVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StringValueVtable {
        append_serialized: StringValue::append_serialized,
        destroy: StringValue::destroy,
        delete: |p0| unsafe {
            StringValue::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        as_boolean: |p0, p1| unsafe { Value::as_boolean(p0 as *const Value, p1) },
        as_double: |p0, p1| unsafe { Value::as_double(p0 as *const Value, p1) },
        as_integer: |p0, p1| unsafe { Value::as_integer(p0 as *const Value, p1) },
        as_string: StringValue::as_string,
        as_binary: |p0, p1| unsafe { Value::as_binary(p0 as *const Value, p1) },
        clone: StringValue::clone,
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BinaryValue {
    pub base: Value,
    pub m_binary_value: Binary,
}

impl BinaryValue {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.base.vptr = &raw const BINARY_VALUE_VTABLE.0.0.slots as *const rt::Table;
        Binary::destroy(&raw mut (*this).m_binary_value);
        Value::destroy(this as *mut Value);
    }

    #[inline]
    pub unsafe fn create(value: Binary) -> UniquePtrBinaryValue {
        UniquePtrBinaryValue::with_p(rt::new_at(rt::operator_new(size_of::<Self>()) as *mut Self, Self::new(value)))
    }

    #[inline]
    pub unsafe fn new(value: Binary) -> Self {
        let mut this = Self { base: Value::with_type(ValueType::TypeBinary), m_binary_value: Binary::new_copy(value) };
        this.base.base.vptr = &raw const BINARY_VALUE_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BinaryValueVtable {
    pub append_serialized: unsafe fn(*const BinaryValue, *mut VectorWasmType),
    pub destroy: unsafe fn(*mut BinaryValue),
    pub delete: unsafe fn(*mut BinaryValue),
    pub as_boolean: unsafe fn(*const BinaryValue, *mut bool) -> bool,
    pub as_double: unsafe fn(*const BinaryValue, *mut f64) -> bool,
    pub as_integer: unsafe fn(*const BinaryValue, *mut i32) -> bool,
    pub as_string: unsafe fn(*const BinaryValue, *mut String16) -> bool,
    pub as_binary: unsafe fn(*const BinaryValue, *mut Binary) -> bool,
    pub clone: unsafe fn(*const BinaryValue) -> UniquePtrValue,
}

pub static BINARY_VALUE_VTABLE: rt::Const<(rt::VTable<BinaryValueVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BinaryValueVtable {
        append_serialized: BinaryValue::append_serialized,
        destroy: BinaryValue::destroy,
        delete: |p0| unsafe {
            BinaryValue::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        as_boolean: |p0, p1| unsafe { Value::as_boolean(p0 as *const Value, p1) },
        as_double: |p0, p1| unsafe { Value::as_double(p0 as *const Value, p1) },
        as_integer: |p0, p1| unsafe { Value::as_integer(p0 as *const Value, p1) },
        as_string: |p0, p1| unsafe { Value::as_string(p0 as *const Value, p1) },
        as_binary: BinaryValue::as_binary,
        clone: BinaryValue::clone,
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DictionaryValue {
    pub base: Value,
    pub m_data: UnorderedMapValueUniquePtr,
    pub m_order: VectorString16Allocator,
}

impl DictionaryValue {
    #[inline]
    pub unsafe fn create() -> UniquePtrDictionaryValue {
        let p = rt::operator_new(size_of::<Self>()) as *mut Self;
        Self::construct(p);
        UniquePtrDictionaryValue::with_p(p)
    }

    #[inline]
    pub unsafe fn cast(value: *mut Value) -> *mut Self {
        if value.is_null() || !matches!(Value::type_(value), ValueType::TypeObject) {
            return std::ptr::null_mut::<Self>();
        }
        value as *mut Self
    }

    #[inline]
    pub unsafe fn cast_unique_ptr(mut value: UniquePtrValue) -> UniquePtrDictionaryValue {
        let _value = rt::guard(&raw mut value);
        let dictionary_value = Self::cast(value.get());
        if !dictionary_value.is_null() {
            UniquePtrValue::release(&raw mut value);
        }
        UniquePtrDictionaryValue::with_p(dictionary_value)
    }

    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { UnorderedMapValueUniquePtr::size(&raw const (*this).m_data) }

    #[inline]
    pub unsafe fn set<T: Copy>(this: *mut Self, key: *const String16, value: *mut unique_ptr<T, default_delete<T>>) {
        let is_new = eq::<String16, UniquePtrValue>(
            UnorderedMapValueUniquePtr::find(&raw mut (*this).m_data, key),
            UnorderedMapValueUniquePtr::end(&raw mut (*this).m_data),
        );
        UniquePtrValue::assign::<T, default_delete<T>>(
            UnorderedMapValueUniquePtr::index(&raw mut (*this).m_data, key),
            value,
        );
        if is_new {
            VectorString16Allocator::push_back_2(&raw mut (*this).m_order, key);
        }
    }

    #[inline]
    pub unsafe fn set_value_(this: *mut Self, key: *const String16, value: *mut UniquePtrValue) {
        let is_new = eq::<String16, UniquePtrValue>(
            UnorderedMapValueUniquePtr::find(&raw mut (*this).m_data, key),
            UnorderedMapValueUniquePtr::end(&raw mut (*this).m_data),
        );
        UniquePtrValue::assign_move::<(), ()>(UnorderedMapValueUniquePtr::index(&raw mut (*this).m_data, key), value);
        if is_new {
            VectorString16Allocator::push_back_2(&raw mut (*this).m_order, key);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DictionaryValueVtable {
    pub append_serialized: unsafe fn(*const DictionaryValue, *mut VectorWasmType),
    pub destroy: unsafe fn(*mut DictionaryValue),
    pub delete: unsafe fn(*mut DictionaryValue),
    pub as_boolean: unsafe fn(*const DictionaryValue, *mut bool) -> bool,
    pub as_double: unsafe fn(*const DictionaryValue, *mut f64) -> bool,
    pub as_integer: unsafe fn(*const DictionaryValue, *mut i32) -> bool,
    pub as_string: unsafe fn(*const DictionaryValue, *mut String16) -> bool,
    pub as_binary: unsafe fn(*const DictionaryValue, *mut Binary) -> bool,
    pub clone: unsafe fn(*const DictionaryValue) -> UniquePtrValue,
}

pub static DICTIONARY_VALUE_VTABLE: rt::Const<(rt::VTable<DictionaryValueVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DictionaryValueVtable {
        append_serialized: DictionaryValue::append_serialized,
        destroy: DictionaryValue::destroy,
        delete: |p0| unsafe {
            DictionaryValue::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        as_boolean: |p0, p1| unsafe { Value::as_boolean(p0 as *const Value, p1) },
        as_double: |p0, p1| unsafe { Value::as_double(p0 as *const Value, p1) },
        as_integer: |p0, p1| unsafe { Value::as_integer(p0 as *const Value, p1) },
        as_string: |p0, p1| unsafe { Value::as_string(p0 as *const Value, p1) },
        as_binary: |p0, p1| unsafe { Value::as_binary(p0 as *const Value, p1) },
        clone: DictionaryValue::clone,
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ListValue {
    pub base: Value,
    pub m_data: VectorValueUniquePtrAllocator,
}

impl ListValue {
    #[inline]
    pub unsafe fn create() -> UniquePtrListValue {
        let p = rt::operator_new(size_of::<Self>()) as *mut Self;
        Self::construct(p);
        UniquePtrListValue::with_p(p)
    }

    #[inline]
    pub unsafe fn cast(value: *mut Value) -> *mut Self {
        if value.is_null() || !matches!(Value::type_(value), ValueType::TypeArray) {
            return std::ptr::null_mut::<Self>();
        }
        value as *mut Self
    }

    #[inline]
    pub unsafe fn reserve(this: *mut Self, capacity: usize) {
        VectorValueUniquePtrAllocator::reserve(&raw mut (*this).m_data, capacity);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ListValueVtable {
    pub append_serialized: unsafe fn(*const ListValue, *mut VectorWasmType),
    pub destroy: unsafe fn(*mut ListValue),
    pub delete: unsafe fn(*mut ListValue),
    pub as_boolean: unsafe fn(*const ListValue, *mut bool) -> bool,
    pub as_double: unsafe fn(*const ListValue, *mut f64) -> bool,
    pub as_integer: unsafe fn(*const ListValue, *mut i32) -> bool,
    pub as_string: unsafe fn(*const ListValue, *mut String16) -> bool,
    pub as_binary: unsafe fn(*const ListValue, *mut Binary) -> bool,
    pub clone: unsafe fn(*const ListValue) -> UniquePtrValue,
}

pub static LIST_VALUE_VTABLE: rt::Const<(rt::VTable<ListValueVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ListValueVtable {
        append_serialized: ListValue::append_serialized,
        destroy: ListValue::destroy,
        delete: |p0| unsafe {
            ListValue::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        as_boolean: |p0, p1| unsafe { Value::as_boolean(p0 as *const Value, p1) },
        as_double: |p0, p1| unsafe { Value::as_double(p0 as *const Value, p1) },
        as_integer: |p0, p1| unsafe { Value::as_integer(p0 as *const Value, p1) },
        as_string: |p0, p1| unsafe { Value::as_string(p0 as *const Value, p1) },
        as_binary: |p0, p1| unsafe { Value::as_binary(p0 as *const Value, p1) },
        clone: ListValue::clone,
    },
},));

// This file is generated by Object_h.template.

// Copyright 2016 The Chromium Authors
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.

// #include "ErrorSupport.h"
// #include "Forward.h"
// #include "Values.h"

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Object {
    pub base: Serializable,
    pub m_object: UniquePtrDictionaryValue,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectVtable {
    pub append_serialized: unsafe fn(*const Object, *mut VectorWasmType),
    pub destroy: unsafe fn(*mut Object),
    pub delete: unsafe fn(*mut Object),
}

pub static OBJECT_VTABLE: rt::Const<(rt::VTable<ObjectVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ObjectVtable {
        append_serialized: Object::append_serialized,
        destroy: Object::destroy,
        delete: |p0| unsafe {
            Object::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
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
    pub unsafe fn serialize(value: *const Value, bytes: *mut VectorWasmType) {
        ((**(value as *const *const ValueVtable)).append_serialized)(value, bytes);
    }
}

pub trait Serialize<T>: Sized {
    unsafe fn serialize(value: *const T, bytes: *mut VectorWasmType);
}

impl<T: Copy> Serialize<Value> for ProtocolTypeTraits<T> {
    #[inline(always)]
    unsafe fn serialize(value: *const Value, bytes: *mut VectorWasmType) {
        ProtocolTypeTraits::<T>::serialize(value, bytes)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProtocolTypeTraitsValue {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProtocolTypeTraitsDictionaryValue {
    pub _empty: u8,
}

/// TODO(caseq): get rid of it, it's just a DictionaryValue really.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProtocolTypeTraitsObject {
    pub _empty: u8,
}

/// Uses the parsing events received from driver of |ParserHandler|
/// (e.g. cbor::parse_cbor) into a protocol::Value instance.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ValueParserHandler {
    pub base: ParserHandler,
    /// |status.ok()| is the default; if we receive an error event
    /// we keep the first one and stop modifying any other state.
    pub status: Status,
    /// The root of the parsed protocol::Value tree.
    pub root: UniquePtrValue,
    pub stack: VectorContainerState,
    /// For maps, keys and values are alternating events, so we keep the
    /// key around and process it when the value arrives.
    pub key_is_pending: bool,
    pub pending_key: String16,
}

impl ValueParserHandler {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        *(this as *mut ParserHandler) = ParserHandler::new();
        (*this).base.vptr = &raw const VALUE_PARSER_HANDLER_VTABLE.0.0.slots as *const rt::Table;
        (*this).status = Status::new();
        (*this).root = UniquePtrValue::new();
        (*this).stack = VectorContainerState::new();
        (*this).key_is_pending = false;
        String16::construct(&raw mut (*this).pending_key);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = &raw const VALUE_PARSER_HANDLER_VTABLE.0.0.slots as *const rt::Table;
        String16::destroy(&raw mut (*this).pending_key);
        VectorContainerState::destroy(&raw mut (*this).stack);
        UniquePtrValue::destroy::<(), (), ()>(&raw mut (*this).root);
        ParserHandler::destroy(this as *mut ParserHandler);
    }
}

/// If root is a list or a dictionary, this stack keeps track of
/// the container we're currently parsing as well as its ancestors.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ContainerState {
    pub is_dict: bool,
    pub dict: *mut DictionaryValue,
}

impl ContainerState {
    #[inline(always)]
    pub unsafe fn list(&self) -> *mut *mut ListValue { &raw const self.dict as *mut *mut ListValue }
}

impl ContainerState {
    #[inline]
    pub unsafe fn new(dict: *mut DictionaryValue) -> Self { Self { is_dict: true, dict } }

    #[inline]
    pub unsafe fn from_list_value(list: *mut ListValue) -> Self {
        let mut this = Self { is_dict: false, dict: std::ptr::null_mut::<DictionaryValue>() };
        *this.list() = list;
        this
    }
}

impl ValueParserHandler {
    /// Provides the parsed protocol::Value.
    #[inline]
    pub unsafe fn release_root(this: *mut Self) -> UniquePtrValue { UniquePtrValue::new_move(&raw mut (*this).root) }

    /// The first parsing error encountered; |status().ok()| is the default.
    #[inline]
    pub unsafe fn status(this: *const Self) -> Status { (*this).status }

    ///
    /// Implementation of  ParserHandler.
    ///
    #[inline]
    pub unsafe fn handle_map_begin(this: *mut Self) {
        if !(*this).status.ok() {
            return;
        }
        rt::scoped!(UniquePtrDictionaryValue, dict = DictionaryValue::create());
        let dict_ptr = dict.get();
        Self::add_value_to_parent(
            this,
            UniquePtrValue::from_unique_ptr::<UniquePtrDictionaryValue, DictionaryValue>(&raw mut dict),
        );
        VectorContainerState::emplace_back_13::<*mut DictionaryValue>(&raw mut (*this).stack, dict_ptr);
    }

    #[inline]
    pub unsafe fn handle_map_end(this: *mut Self) {
        if !(*this).status.ok() {
            return;
        }
        VectorContainerState::pop_back(&raw mut (*this).stack);
    }

    #[inline]
    pub unsafe fn handle_array_begin(this: *mut Self) {
        if !(*this).status.ok() {
            return;
        }
        rt::scoped!(UniquePtrListValue, list = ListValue::create());
        let list_ptr = list.get();
        Self::add_value_to_parent(
            this,
            UniquePtrValue::from_unique_ptr::<UniquePtrListValue, ListValue>(&raw mut list),
        );
        VectorContainerState::emplace_back_13::<*mut ListValue>(&raw mut (*this).stack, list_ptr);
    }

    #[inline]
    pub unsafe fn handle_array_end(this: *mut Self) {
        if !(*this).status.ok() {
            return;
        }
        VectorContainerState::pop_back(&raw mut (*this).stack);
    }

    #[inline]
    pub unsafe fn handle_string8(this: *mut Self, chars: span<u8, *const u8>) {
        {
            rt::temp!(t, String16);
            StringUtil::from_utf8(t.p(), chars.data(), chars.size());
            Self::add_string_to_parent(this, t.live());
        }
    }

    #[inline]
    pub unsafe fn handle_string16(this: *mut Self, chars: span<u16, *const u16>) {
        {
            rt::temp!(t, String16);
            StringUtil::from_utf16_le(t.p(), chars.data(), chars.size());
            Self::add_string_to_parent(this, t.live());
        }
    }

    #[inline]
    pub unsafe fn handle_binary(this: *mut Self, bytes: span<u8, *const u8>) {
        Self::add_value_to_parent(
            this,
            UniquePtrValue::from_unique_ptr::<UniquePtrBinaryValue, BinaryValue>(
                &mut rt::scoped(BinaryValue::create(rt::scoped(Binary::from_span(bytes)).0)).0,
            ),
        );
    }

    #[inline]
    pub unsafe fn handle_double(this: *mut Self, value: f64) {
        Self::add_value_to_parent(
            this,
            UniquePtrValue::from_unique_ptr::<UniquePtrFundamentalValue, FundamentalValue>(
                &mut rt::scoped(FundamentalValue::create_f64(value)).0,
            ),
        );
    }

    #[inline]
    pub unsafe fn handle_int32(this: *mut Self, value: i32) {
        Self::add_value_to_parent(
            this,
            UniquePtrValue::from_unique_ptr::<UniquePtrFundamentalValue, FundamentalValue>(
                &mut rt::scoped(FundamentalValue::create_i32(value)).0,
            ),
        );
    }

    #[inline]
    pub unsafe fn handle_bool(this: *mut Self, value: bool) {
        Self::add_value_to_parent(
            this,
            UniquePtrValue::from_unique_ptr::<UniquePtrFundamentalValue, FundamentalValue>(
                &mut rt::scoped(FundamentalValue::create(value)).0,
            ),
        );
    }

    #[inline]
    pub unsafe fn handle_null(this: *mut Self) { Self::add_value_to_parent(this, Value::null()); }

    #[inline]
    pub unsafe fn handle_error(this: *mut Self, error: Status) { (*this).status = error; }

    ///
    /// Adding strings and values to the parent value.
    /// Strings are handled separately because they can be keys for
    /// dictionary values.
    ///
    #[inline]
    pub unsafe fn add_string_to_parent(this: *mut Self, str_: *mut String16) {
        if !(*this).status.ok() {
            return;
        }
        if !(*this).root.to_bool() {
            UniquePtrValue::assign::<StringValue, default_delete<StringValue>>(
                &raw mut (*this).root,
                &mut rt::scoped(StringValue::create(str_)).0,
            );
        } else if (*VectorContainerState::back(&raw mut (*this).stack)).is_dict {
            // If we already have a pending key, then this is the value of the
            // key/value pair. Otherwise, it's the new pending key.
            if (*this).key_is_pending {
                DictionaryValue::set_string(
                    (*VectorContainerState::back(&raw mut (*this).stack)).dict,
                    &raw const (*this).pending_key,
                    str_,
                );
                (*this).key_is_pending = false;
            } else {
                String16::assign_move(&raw mut (*this).pending_key, str_);
                (*this).key_is_pending = true;
            }
        } else {
            // Top of the stack is a list.
            ListValue::push_value(
                *(*VectorContainerState::back(&raw mut (*this).stack)).list(),
                UniquePtrValue::from_unique_ptr::<UniquePtrStringValue, StringValue>(
                    &mut rt::scoped(StringValue::create(str_)).0,
                ),
            );
        }
    }

    #[inline]
    pub unsafe fn add_value_to_parent(this: *mut Self, mut value: UniquePtrValue) {
        let _value = rt::guard(&raw mut value);
        if !(*this).status.ok() {
            return;
        }
        if !(*this).root.to_bool() {
            UniquePtrValue::assign_move::<(), ()>(&raw mut (*this).root, &raw mut value);
        } else if (*VectorContainerState::back(&raw mut (*this).stack)).is_dict {
            DictionaryValue::set_value(
                (*VectorContainerState::back(&raw mut (*this).stack)).dict,
                &raw const (*this).pending_key,
                UniquePtrValue::new_move(&raw mut value),
            );
            (*this).key_is_pending = false;
        } else {
            // Top of the stack is a list.
            ListValue::push_value(
                *(*VectorContainerState::back(&raw mut (*this).stack)).list(),
                UniquePtrValue::new_move(&raw mut value),
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ValueParserHandlerVtable {
    pub destroy: unsafe fn(*mut ValueParserHandler),
    pub delete: unsafe fn(*mut ValueParserHandler),
    pub handle_map_begin: unsafe fn(*mut ValueParserHandler),
    pub handle_map_end: unsafe fn(*mut ValueParserHandler),
    pub handle_array_begin: unsafe fn(*mut ValueParserHandler),
    pub handle_array_end: unsafe fn(*mut ValueParserHandler),
    pub handle_string8: unsafe fn(*mut ValueParserHandler, span<u8, *const u8>),
    pub handle_string16: unsafe fn(*mut ValueParserHandler, span<u16, *const u16>),
    pub handle_binary: unsafe fn(*mut ValueParserHandler, span<u8, *const u8>),
    pub handle_double: unsafe fn(*mut ValueParserHandler, f64),
    pub handle_int32: unsafe fn(*mut ValueParserHandler, i32),
    pub handle_bool: unsafe fn(*mut ValueParserHandler, bool),
    pub handle_null: unsafe fn(*mut ValueParserHandler),
    pub handle_error: unsafe fn(*mut ValueParserHandler, Status),
}

impl rt::Destroy for ValueParserHandler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ValueParserHandler) { ValueParserHandler::destroy(this) }
}

pub static VALUE_PARSER_HANDLER_VTABLE: rt::Const<(rt::VTable<ValueParserHandlerVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ValueParserHandlerVtable {
            destroy: ValueParserHandler::destroy,
            delete: |p0| unsafe {
                ValueParserHandler::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            handle_map_begin: ValueParserHandler::handle_map_begin,
            handle_map_end: ValueParserHandler::handle_map_end,
            handle_array_begin: ValueParserHandler::handle_array_begin,
            handle_array_end: ValueParserHandler::handle_array_end,
            handle_string8: ValueParserHandler::handle_string8,
            handle_string16: ValueParserHandler::handle_string16,
            handle_binary: ValueParserHandler::handle_binary,
            handle_double: ValueParserHandler::handle_double,
            handle_int32: ValueParserHandler::handle_int32,
            handle_bool: ValueParserHandler::handle_bool,
            handle_null: ValueParserHandler::handle_null,
            handle_error: ValueParserHandler::handle_error,
        },
    },));

impl New<*mut DictionaryValue, false, (), (), (), false> for ContainerState {
    #[inline(always)]
    unsafe fn new(dict: *mut DictionaryValue) -> Self { ContainerState::new(dict) }
}

impl New<*mut ListValue, false, (), (), (), false> for ContainerState {
    #[inline(always)]
    unsafe fn new(list: *mut ListValue) -> Self { ContainerState::from_list_value(list) }
}

impl Value {
    pub unsafe fn parse_binary(data: *const u8, size: usize) -> UniquePtrValue {
        rt::object!(handler = ValueParserHandler::construct());
        parse_cbor(span::<u8, *const u8>::with_first(data, size), handler as *mut ParserHandler);
        // TODO(johannes): We have decent error info in handler.status(); provide
        // a richer interface that makes this available to client code.
        if ValueParserHandler::status(handler).ok() {
            return ValueParserHandler::release_root(handler);
        }
        UniquePtrValue::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>())
    }

    pub unsafe fn as_boolean(this: *const Self, p1: *mut bool) -> bool { false }

    pub unsafe fn as_double(this: *const Self, p1: *mut f64) -> bool { false }

    pub unsafe fn as_integer(this: *const Self, p1: *mut i32) -> bool { false }

    pub unsafe fn as_string(this: *const Self, p1: *mut String16) -> bool { false }

    pub unsafe fn as_binary(this: *const Self, p1: *mut Binary) -> bool { false }

    pub unsafe fn append_serialized(this: *const Self, bytes: *mut VectorWasmType) {
        VectorWasmType::push_back_move_move_4(bytes, encode_null());
    }

    pub unsafe fn clone(this: *const Self) -> UniquePtrValue { Self::null() }
}

impl FundamentalValue {
    pub unsafe fn as_boolean(this: *const Self, output: *mut bool) -> bool {
        if !matches!(Value::type_(this as *const Value), ValueType::TypeBoolean) {
            return false;
        }
        *output = *(*this).m_bool_value();
        true
    }

    pub unsafe fn as_double(this: *const Self, output: *mut f64) -> bool {
        if matches!(Value::type_(this as *const Value), ValueType::TypeDouble) {
            *output = (*this).m_double_value;
            return true;
        }
        if matches!(Value::type_(this as *const Value), ValueType::TypeInteger) {
            *output = *(*this).m_integer_value() as f64;
            return true;
        }
        false
    }

    pub unsafe fn as_integer(this: *const Self, output: *mut i32) -> bool {
        if !matches!(Value::type_(this as *const Value), ValueType::TypeInteger) {
            return false;
        }
        *output = *(*this).m_integer_value();
        true
    }

    pub unsafe fn append_serialized(this: *const Self, bytes: *mut VectorWasmType) {
        match Value::type_(this as *const Value) {
            ValueType::TypeDouble => {
                encode_double((*this).m_double_value, bytes);
            }
            ValueType::TypeInteger => {
                encode_int32(*(*this).m_integer_value(), bytes);
            }
            ValueType::TypeBoolean => {
                VectorWasmType::push_back_move_move_4(
                    bytes,
                    if *(*this).m_bool_value() { encode_true() } else { encode_false() },
                );
            }
            _ => {}
        }
    }

    pub unsafe fn clone(this: *const Self) -> UniquePtrValue {
        match Value::type_(this as *const Value) {
            ValueType::TypeDouble => {
                return UniquePtrValue::from_unique_ptr::<UniquePtrFundamentalValue, Self>(
                    &mut rt::scoped(Self::create_f64((*this).m_double_value)).0,
                );
            }
            ValueType::TypeInteger => {
                return UniquePtrValue::from_unique_ptr::<UniquePtrFundamentalValue, Self>(
                    &mut rt::scoped(Self::create_i32(*(*this).m_integer_value())).0,
                );
            }
            ValueType::TypeBoolean => {
                return UniquePtrValue::from_unique_ptr::<UniquePtrFundamentalValue, Self>(
                    &mut rt::scoped(Self::create(*(*this).m_bool_value())).0,
                );
            }
            _ => {}
        }
        UniquePtrValue::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>())
    }
}

impl StringValue {
    pub unsafe fn as_string(this: *const Self, output: *mut String16) -> bool {
        String16::assign(output, &raw const (*this).m_string_value);
        true
    }
}

/// This routine distinguishes between the current encoding for a given
/// string |s|, and calls encoding routines that will
/// - Ensure that all ASCII strings end up being encoded as UTF8 in
///   the wire format - e.g., encode_from_utf16 will detect ASCII and
///   do the (trivial) transcode to STRING8 on the wire, but if it's
///   not ASCII it'll do STRING16.
/// - Select a format that's cheap to convert to. E.g., we don't
///   have LATIN1 on the wire, so we call encode_from_latin1 which
///   transcodes to UTF8 if needed.
pub unsafe fn encode_string(s: *const String16, out: *mut VectorWasmType) {
    if StringUtil::character_count(s) == 0 {
        encode_string8(span::<u8, *const u8>::new(), out); // Empty string.
    } else if !StringUtil::characters_latin1(s).is_null() {
        encode_from_latin1(
            span::<u8, *const u8>::with_first(StringUtil::characters_latin1(s), StringUtil::character_count(s)),
            out,
        );
    } else if !StringUtil::characters_utf16(s).is_null() {
        encode_from_utf16(
            span::<u16, *const u16>::with_first(StringUtil::characters_utf16(s), StringUtil::character_count(s)),
            out,
        );
    } else if !StringUtil::characters_utf8(s).is_null() {
        encode_string8(
            span::<u8, *const u8>::with_first(StringUtil::characters_utf8(s), StringUtil::character_count(s)),
            out,
        );
    }
}

impl StringValue {
    pub unsafe fn append_serialized(this: *const Self, bytes: *mut VectorWasmType) {
        encode_string(&raw const (*this).m_string_value, bytes);
    }

    pub unsafe fn clone(this: *const Self) -> UniquePtrValue {
        UniquePtrValue::from_unique_ptr::<UniquePtrStringValue, Self>(
            &mut rt::scoped(Self::create(&raw const (*this).m_string_value)).0,
        )
    }
}

impl BinaryValue {
    pub unsafe fn as_binary(this: *const Self, output: *mut Binary) -> bool {
        Binary::assign(output, (*this).m_binary_value);
        true
    }

    pub unsafe fn append_serialized(this: *const Self, bytes: *mut VectorWasmType) {
        encode_binary(
            span::<u8, *const u8>::with_first((*this).m_binary_value.data(), (*this).m_binary_value.size()),
            bytes,
        );
    }

    pub unsafe fn clone(this: *const Self) -> UniquePtrValue {
        UniquePtrValue::from_unique_ptr::<UniquePtrBinaryValue, Self>(
            &mut rt::scoped(Self::create((*this).m_binary_value)).0,
        )
    }
}

impl DictionaryValue {
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.base.vptr = &raw const DICTIONARY_VALUE_VTABLE.0.0.slots as *const rt::Table;
        VectorString16Allocator::destroy_2(&raw mut (*this).m_order);
        UnorderedMapValueUniquePtr::destroy_7(&raw mut (*this).m_data);
        Value::destroy(this as *mut Value);
    }

    pub unsafe fn set_boolean(this: *mut Self, name: *const String16, value: bool) {
        Self::set_value(
            this,
            name,
            UniquePtrValue::from_unique_ptr::<UniquePtrFundamentalValue, FundamentalValue>(
                &mut rt::scoped(FundamentalValue::create(value)).0,
            ),
        );
    }

    pub unsafe fn set_integer(this: *mut Self, name: *const String16, value: i32) {
        Self::set_value(
            this,
            name,
            UniquePtrValue::from_unique_ptr::<UniquePtrFundamentalValue, FundamentalValue>(
                &mut rt::scoped(FundamentalValue::create_i32(value)).0,
            ),
        );
    }

    pub unsafe fn set_double(this: *mut Self, name: *const String16, value: f64) {
        Self::set_value(
            this,
            name,
            UniquePtrValue::from_unique_ptr::<UniquePtrFundamentalValue, FundamentalValue>(
                &mut rt::scoped(FundamentalValue::create_f64(value)).0,
            ),
        );
    }

    pub unsafe fn set_string(this: *mut Self, name: *const String16, value: *const String16) {
        Self::set_value(
            this,
            name,
            UniquePtrValue::from_unique_ptr::<UniquePtrStringValue, StringValue>(
                &mut rt::scoped(StringValue::create(value)).0,
            ),
        );
    }

    pub unsafe fn set_value(this: *mut Self, name: *const String16, mut value: UniquePtrValue) {
        let _value = rt::guard(&raw mut value);
        Self::set_value_(this, name, &raw mut value);
    }

    pub unsafe fn set_object(this: *mut Self, name: *const String16, mut value: UniquePtrDictionaryValue) {
        let _value = rt::guard(&raw mut value);
        Self::set::<Self>(this, name, &raw mut value);
    }

    pub unsafe fn set_array(this: *mut Self, name: *const String16, mut value: UniquePtrListValue) {
        let _value = rt::guard(&raw mut value);
        Self::set::<ListValue>(this, name, &raw mut value);
    }

    pub unsafe fn get_boolean(this: *const Self, name: *const String16, output: *mut bool) -> bool {
        let value = Self::get(this, name);
        if value.is_null() {
            return false;
        }
        ((**(value as *const *const ValueVtable)).as_boolean)(value, output)
    }

    pub unsafe fn get_integer(this: *const Self, name: *const String16, output: *mut i32) -> bool {
        let value = Self::get(this, name);
        if value.is_null() {
            return false;
        }
        ((**(value as *const *const ValueVtable)).as_integer)(value, output)
    }

    pub unsafe fn get_double(this: *const Self, name: *const String16, output: *mut f64) -> bool {
        let value = Self::get(this, name);
        if value.is_null() {
            return false;
        }
        ((**(value as *const *const ValueVtable)).as_double)(value, output)
    }

    pub unsafe fn get_string(this: *const Self, name: *const String16, output: *mut String16) -> bool {
        let value = Self::get(this, name);
        if value.is_null() {
            return false;
        }
        ((**(value as *const *const ValueVtable)).as_string)(value, output)
    }

    pub unsafe fn get_object(this: *const Self, name: *const String16) -> *mut Self {
        Self::cast(Self::get(this, name))
    }

    pub unsafe fn get_array(this: *const Self, name: *const String16) -> *mut ListValue {
        ListValue::cast(Self::get(this, name))
    }

    pub unsafe fn get(this: *const Self, name: *const String16) -> *mut Value {
        let it = UnorderedMapValueUniquePtr::find_const(&raw const (*this).m_data, name);
        if eq_hash_const_iterator::<String16, UniquePtrValue>(
            it,
            UnorderedMapValueUniquePtr::end_const(&raw const (*this).m_data),
        ) {
            return std::ptr::null_mut::<Value>();
        }
        (*it.arrow()).second.get()
    }

    pub unsafe fn at(ret: *mut pair<String16, *mut Value>, this: *const Self, index: usize) {
        rt::object!(
            key = String16::construct_copy(VectorString16Allocator::index_const(&raw const (*this).m_order, index))
        );
        make_pair_3::<String16, *mut Value, *const String16>(
            ret,
            key,
            &mut (*UnorderedMapValueUniquePtr::find_const(&raw const (*this).m_data, key).arrow()).second.get(),
        );
    }

    pub unsafe fn boolean_property(this: *const Self, name: *const String16, default_value: bool) -> bool {
        let mut result = default_value;
        Self::get_boolean(this, name, &raw mut result);
        result
    }

    pub unsafe fn integer_property(this: *const Self, name: *const String16, default_value: i32) -> i32 {
        let mut result = default_value;
        Self::get_integer(this, name, &raw mut result);
        result
    }

    pub unsafe fn double_property(this: *const Self, name: *const String16, default_value: f64) -> f64 {
        let mut result = default_value;
        Self::get_double(this, name, &raw mut result);
        result
    }

    pub unsafe fn remove(this: *mut Self, name: *const String16) {
        UnorderedMapValueUniquePtr::erase_k(&raw mut (*this).m_data, name);
        erase(&raw mut (*this).m_order, name);
    }

    pub unsafe fn append_serialized(this: *const Self, bytes: *mut VectorWasmType) {
        let mut encoder = EnvelopeEncoder::new();
        EnvelopeEncoder::encode_start(&raw mut encoder, bytes);
        VectorWasmType::push_back_move_move_4(bytes, encode_indefinite_length_map_start());
        let mut i: usize = 0;
        while i < VectorString16Allocator::size(&raw const (*this).m_order) {
            let key = VectorString16Allocator::index_const(&raw const (*this).m_order, i);
            let value = UnorderedMapValueUniquePtr::find_const(&raw const (*this).m_data, key);
            encode_string(key, bytes);
            let object = (*value.arrow()).second.arrow() as *const Value;
            ((**(object as *const *const ValueVtable)).append_serialized)(object, bytes);
            i += 1;
        }
        VectorWasmType::push_back_move_move_4(bytes, encode_stop());
        EnvelopeEncoder::encode_stop(&raw mut encoder, bytes);
    }

    pub unsafe fn clone(this: *const Self) -> UniquePtrValue {
        rt::scoped!(UniquePtrDictionaryValue, result = Self::create());
        let mut i: usize = 0;
        while i < VectorString16Allocator::size(&raw const (*this).m_order) {
            {
                rt::object!(
                    key = String16::construct_copy(VectorString16Allocator::index_const(&raw const (*this).m_order, i))
                );
                let value = UnorderedMapValueUniquePtr::find_const(&raw const (*this).m_data, key);
                Self::set_value(result.arrow(), key, {
                    let object = (*value.arrow()).second.arrow() as *const Value;
                    ((**(object as *const *const ValueVtable)).clone)(object)
                });
            }
            i += 1;
        }
        UniquePtrValue::from_unique_ptr::<UniquePtrDictionaryValue, Self>(&raw mut result)
    }

    pub unsafe fn construct(this: *mut Self) {
        *(this as *mut Value) = Value::with_type(ValueType::TypeObject);
        (*this).base.base.vptr = &raw const DICTIONARY_VALUE_VTABLE.0.0.slots as *const rt::Table;
        (*this).m_data = UnorderedMapValueUniquePtr::new();
        (*this).m_order = VectorString16Allocator::new();
    }
}

impl ListValue {
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.base.vptr = &raw const LIST_VALUE_VTABLE.0.0.slots as *const rt::Table;
        VectorValueUniquePtrAllocator::destroy_2(&raw mut (*this).m_data);
        Value::destroy(this as *mut Value);
    }

    pub unsafe fn append_serialized(this: *const Self, bytes: *mut VectorWasmType) {
        let mut encoder = EnvelopeEncoder::new();
        EnvelopeEncoder::encode_start(&raw mut encoder, bytes);
        VectorWasmType::push_back_move_move_4(bytes, encode_indefinite_length_array_start());
        let mut i: usize = 0;
        while i < VectorValueUniquePtrAllocator::size(&raw const (*this).m_data) {
            let object =
                (*VectorValueUniquePtrAllocator::index_const(&raw const (*this).m_data, i)).arrow() as *const Value;
            ((**(object as *const *const ValueVtable)).append_serialized)(object, bytes);
            i += 1;
        }
        VectorWasmType::push_back_move_move_4(bytes, encode_stop());
        EnvelopeEncoder::encode_stop(&raw mut encoder, bytes);
    }

    pub unsafe fn clone(this: *const Self) -> UniquePtrValue {
        rt::scoped!(UniquePtrListValue, result = Self::create());
        for value in rt::each(
            VectorValueUniquePtrAllocator::begin_const(&raw const (*this).m_data).__i,
            VectorValueUniquePtrAllocator::end_const(&raw const (*this).m_data).__i,
        ) {
            Self::push_value(result.arrow(), {
                let object = (*value).arrow() as *const Value;
                ((**(object as *const *const ValueVtable)).clone)(object)
            });
        }
        UniquePtrValue::from_unique_ptr::<UniquePtrListValue, Self>(&raw mut result)
    }

    pub unsafe fn construct(this: *mut Self) {
        *(this as *mut Value) = Value::with_type(ValueType::TypeArray);
        (*this).base.base.vptr = &raw const LIST_VALUE_VTABLE.0.0.slots as *const rt::Table;
        (*this).m_data = VectorValueUniquePtrAllocator::new();
    }

    pub unsafe fn push_value(this: *mut Self, mut value: UniquePtrValue) {
        let _value = rt::guard(&raw mut value);
        VectorValueUniquePtrAllocator::push_back_move(&raw mut (*this).m_data, &raw mut value);
    }

    pub unsafe fn at(this: *mut Self, index: usize) -> *mut Value {
        (*VectorValueUniquePtrAllocator::index(&raw mut (*this).m_data, index)).get()
    }
}

impl Object {
    // This file is generated by Object_cpp.template.

    // Copyright 2016 The Chromium Authors
    // Use of this source code is governed by a BSD-style license that can be
    // found in the LICENSE file.

    // #include "Object.h"

    pub unsafe fn from_value(value: *mut Value, errors: *mut ErrorSupport) -> UniquePtrObject {
        let mut dictionary = DictionaryValue::cast(value);
        if dictionary.is_null() {
            ErrorSupport::add_error(errors, c"object expected".as_ptr());
            return UniquePtrObject::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
        }
        dictionary =
            UniquePtrValue::release(&mut rt::scoped(DictionaryValue::clone(dictionary)).0) as *mut DictionaryValue;
        let p = rt::operator_new(size_of::<Self>()) as *mut Self;
        Self::construct(p, UniquePtrDictionaryValue::with_p(dictionary));
        UniquePtrObject::with_p(p)
    }

    /// Implements Serializable.
    pub unsafe fn append_serialized(this: *const Self, out: *mut VectorWasmType) {
        let object = (*this).m_object.arrow() as *const DictionaryValue;
        DictionaryValue::append_serialized(object, out);
    }

    pub unsafe fn to_value(this: *const Self) -> UniquePtrDictionaryValue {
        let object = (*this).m_object.arrow() as *const DictionaryValue;
        DictionaryValue::cast_unique_ptr(DictionaryValue::clone(object))
    }

    pub unsafe fn clone(this: *const Self) -> UniquePtrObject {
        let p = rt::operator_new(size_of::<Self>()) as *mut Self;
        let object = (*this).m_object.arrow() as *const DictionaryValue;
        Self::construct(p, DictionaryValue::cast_unique_ptr(DictionaryValue::clone(object)));
        UniquePtrObject::with_p(p)
    }
}

pub trait Construct<T>: Sized {
    unsafe fn construct(this: *mut Self, impl_: T);
}

impl Object {
    pub unsafe fn construct(this: *mut Self, mut object: UniquePtrDictionaryValue) {
        let _object = rt::guard(&raw mut object);
        *(this as *mut Serializable) = Serializable::new();
        (*this).base.vptr = &raw const OBJECT_VTABLE.0.0.slots as *const rt::Table;
        (*this).m_object = UniquePtrDictionaryValue::new_move(&raw mut object);
    }
}

impl Construct<UniquePtrDictionaryValue> for Object {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, object: UniquePtrDictionaryValue) { Object::construct(this, object) }
}

impl Object {
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = &raw const OBJECT_VTABLE.0.0.slots as *const rt::Table;
        UniquePtrDictionaryValue::destroy::<(), (), ()>(&raw mut (*this).m_object);
        Serializable::destroy(this as *mut Serializable);
    }
}

// using v8_inspector::protocol::encode_string;

pub unsafe fn read_value(state: *mut DeserializerState) -> UniquePtrValue {
    let tokenizer = DeserializerState::tokenizer(state);
    match CBORTokenizer::token_tag(tokenizer) {
        CBORTokenTag::TRUE_VALUE => UniquePtrValue::from_unique_ptr::<UniquePtrFundamentalValue, FundamentalValue>(
            &mut rt::scoped(FundamentalValue::create(true)).0,
        ),
        CBORTokenTag::FALSE_VALUE => UniquePtrValue::from_unique_ptr::<UniquePtrFundamentalValue, FundamentalValue>(
            &mut rt::scoped(FundamentalValue::create(false)).0,
        ),
        CBORTokenTag::NULL_VALUE => Value::null(),
        CBORTokenTag::INT32 => UniquePtrValue::from_unique_ptr::<UniquePtrFundamentalValue, FundamentalValue>(
            &mut rt::scoped(FundamentalValue::create_i32(CBORTokenizer::get_int32(tokenizer))).0,
        ),
        CBORTokenTag::DOUBLE => UniquePtrValue::from_unique_ptr::<UniquePtrFundamentalValue, FundamentalValue>(
            &mut rt::scoped(FundamentalValue::create_f64(CBORTokenizer::get_double(tokenizer))).0,
        ),
        CBORTokenTag::STRING8 => {
            let str_ = CBORTokenizer::get_string8(tokenizer);
            {
                rt::temp!(t, String16);
                rt::temp!(t_2, UniquePtrStringValue);
                StringUtil::from_utf8(t.p(), str_.data(), str_.size());
                *t_2.p() = StringValue::create(t.live());
                UniquePtrValue::from_unique_ptr::<UniquePtrStringValue, StringValue>(t_2.live())
            }
        }
        CBORTokenTag::STRING16 => {
            let str_ = CBORTokenizer::get_string16_wire_rep(tokenizer);
            {
                rt::temp!(t, String16);
                rt::temp!(t_2, UniquePtrStringValue);
                StringUtil::from_utf16_le(t.p(), str_.data() as *const u16, str_.size() / 2);
                *t_2.p() = StringValue::create(t.live());
                UniquePtrValue::from_unique_ptr::<UniquePtrStringValue, StringValue>(t_2.live())
            }
        }
        CBORTokenTag::ENVELOPE => {
            let env = CBORTokenizer::get_envelope(tokenizer);
            Value::parse_binary(env.data(), env.size())
        }
        // Intentionally not supported.
        // Should not be encountered outside of envelope.
        _ => {
            DeserializerState::register_error(state, Error::CBOR_UNSUPPORTED_VALUE);
            UniquePtrValue::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>())
        }
    }
}

impl ProtocolTypeTraitsValue {
    pub unsafe fn deserialize(state: *mut DeserializerState, value: *mut UniquePtrValue) -> bool {
        rt::scoped!(UniquePtrValue, result = read_value(state));
        if !result.to_bool() {
            return false;
        }
        UniquePtrValue::assign_move::<(), ()>(value, &raw mut result);
        true
    }

    pub unsafe fn serialize(value: *const UniquePtrValue, bytes: *mut VectorWasmType) {
        let object = (*value).arrow() as *const Value;
        ((**(object as *const *const ValueVtable)).append_serialized)(object, bytes);
    }
}

impl ProtocolTypeTraitsDictionaryValue {
    pub unsafe fn deserialize(state: *mut DeserializerState, value: *mut UniquePtrDictionaryValue) -> bool {
        rt::scoped!(UniquePtrValue, res = UniquePtrValue::new());
        if !ProtocolTypeTraitsValue::deserialize(state, &raw mut res) {
            return false;
        }
        if !matches!(Value::type_(res.arrow()), ValueType::TypeObject) {
            DeserializerState::register_error(state, Error::BINDINGS_DICTIONARY_VALUE_EXPECTED);
            return false;
        }
        UniquePtrDictionaryValue::assign_move::<(), ()>(
            value,
            &mut rt::scoped(DictionaryValue::cast_unique_ptr(UniquePtrValue::new_move(&raw mut res))).0,
        );
        true
    }

    pub unsafe fn serialize(value: *const UniquePtrDictionaryValue, bytes: *mut VectorWasmType) {
        let object = (*value).arrow() as *const DictionaryValue;
        DictionaryValue::append_serialized(object, bytes);
    }
}

impl ProtocolTypeTraitsObject {
    pub unsafe fn deserialize(state: *mut DeserializerState, value: *mut UniquePtrObject) -> bool {
        rt::scoped!(UniquePtrDictionaryValue, res = DictionaryValue::create());
        if ProtocolTypeTraitsDictionaryValue::deserialize(state, &raw mut res) {
            UniquePtrObject::assign_move::<(), ()>(
                value,
                &mut rt::scoped(make_unique_with_args_move_2::<UniquePtrDictionaryValue, Object>(&raw mut res)).0,
            );
            return true;
        }
        false
    }

    pub unsafe fn serialize(value: *const UniquePtrObject, bytes: *mut VectorWasmType) {
        let object = (*value).arrow() as *const Object;
        Object::append_serialized(object, bytes);
    }
}
