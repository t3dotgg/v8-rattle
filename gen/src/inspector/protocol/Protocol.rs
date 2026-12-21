// Copyright 2016 The Chromium Authors
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From gen/src/inspector/protocol/Protocol.cpp, gen/src/inspector/protocol/Protocol.h

use std::marker::PhantomData;
use std::ptr;
use crate::include::v8_maybe::NewWithZone;
use crate::lib::memory::{allocator, default_delete, unique_ptr};
use crate::lib::span::span;
use crate::lib::unordered_map::{UnorderedMapValueUniquePtr, eq, eq_hash_const_iterator};
use crate::lib::utility::{make_pair_2, pair};
use crate::lib::vector::{VectorValueUniquePtr, erase_2, vector};
use crate::src::copies::lib::memory::make_unique_with_args_object;
use crate::src::inspector::string_16::String16;
use crate::src::inspector::string_util::{Binary, StringUtil};
use crate::third_party::inspector_protocol::crdtp::cbor::{
    CBORTokenTag, EnvelopeEncoder, encode_binary, encode_double, encode_false, encode_from_latin1, encode_from_utf16,
    encode_indefinite_length_array_start, encode_indefinite_length_map_start, encode_int32, encode_null, encode_stop,
    encode_string8, encode_true, parse_cbor,
};
use crate::third_party::inspector_protocol::crdtp::error_support::ErrorSupport;
use crate::third_party::inspector_protocol::crdtp::parser_handler::ParserHandler;
use crate::third_party::inspector_protocol::crdtp::protocol_core::{DeserializerState, Serialize};
use crate::third_party::inspector_protocol::crdtp::serializable::Serializable;
use crate::third_party::inspector_protocol::crdtp::status::{Error, Status};
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Value {
    pub base: Serializable,
    pub m_type: ValueType,
}

rt::derives!(Value, base: Serializable);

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
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<ValueVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) { Serializable::destroy(self); }

    #[inline]
    pub unsafe fn null() -> unique_ptr<Self, default_delete<Self>> {
        unique_ptr::with_ptr(rt::new_at(rt::operator_new(size_of::<Self>()).cast::<Self>(), Self::new()))
    }

    #[inline]
    pub unsafe fn type_(&self) -> ValueType { self.m_type }

    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: Serializable::new(), m_type: ValueType::TypeNull };
        this.vptr = Ptr::new(rt::table!(VALUE_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn with_type(type_: ValueType) -> Self {
        let mut this = Self { base: Serializable::new(), m_type: type_ };
        this.vptr = Ptr::new(rt::table!(VALUE_VTABLE));
        this
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ValueVtable {
    pub append_serialized: unsafe fn(*const Value, *mut vector<u8, allocator<u8>>),
    pub destroy: unsafe fn(*mut Value),
    pub delete: unsafe fn(*mut Value),
    pub as_boolean: unsafe fn(*const Value, *mut bool) -> bool,
    pub as_double: unsafe fn(*const Value, *mut f64) -> bool,
    pub as_integer: unsafe fn(*const Value, *mut i32) -> bool,
    pub as_string: unsafe fn(*const Value, *mut String16) -> bool,
    pub as_binary: unsafe fn(*const Value, *mut Binary) -> bool,
    pub clone: unsafe fn(*const Value) -> unique_ptr<Value, default_delete<Value>>,
}

pub static VALUE_VTABLE: rt::Const<(rt::VTable<ValueVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ValueVtable {
        append_serialized: |p0, p1| unsafe { (*p0).append_serialized(Ptr::new(p1)) },
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        as_boolean: |p0, p1| unsafe { (*p0).as_boolean(Ptr::new(p1)) },
        as_double: |p0, p1| unsafe { (*p0).as_double(Ptr::new(p1)) },
        as_integer: |p0, p1| unsafe { (*p0).as_integer(Ptr::new(p1)) },
        as_string: |p0, p1| unsafe { (*p0).as_string(Ptr::new(p1)) },
        as_binary: |p0, p1| unsafe { (*p0).as_binary(Ptr::new(p1)) },
        clone: |p0| unsafe { (*p0).clone() },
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
    pub unsafe fn m_bool_value(&self) -> Ptr<bool> { Ptr::new(&raw const self.m_double_value as *mut bool) }

    #[inline(always)]
    pub unsafe fn m_integer_value(&self) -> Ptr<i32> { Ptr::new(&raw const self.m_double_value as *mut i32) }
}

rt::derives!(FundamentalValue, base: Value);

impl FundamentalValue {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<FundamentalValueVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) { Value::destroy(self); }

    #[inline]
    pub unsafe fn create(value: bool) -> unique_ptr<Self, default_delete<Self>> {
        unique_ptr::with_ptr(rt::new_at(rt::operator_new(size_of::<Self>()).cast::<Self>(), Self::new(value)))
    }

    #[inline]
    pub unsafe fn create_i32(value: i32) -> unique_ptr<Self, default_delete<Self>> {
        unique_ptr::with_ptr(rt::new_at(rt::operator_new(size_of::<Self>()).cast::<Self>(), Self::from_i32(value)))
    }

    #[inline]
    pub unsafe fn create_f64(value: f64) -> unique_ptr<Self, default_delete<Self>> {
        unique_ptr::with_ptr(rt::new_at(rt::operator_new(size_of::<Self>()).cast::<Self>(), Self::from_f64(value)))
    }

    #[inline]
    pub unsafe fn new(value: bool) -> Self {
        let mut this = Self { base: Value::with_type(ValueType::TypeBoolean), m_double_value: 0.0 };
        this.vptr = Ptr::new(rt::table!(FUNDAMENTAL_VALUE_VTABLE));
        *this.m_bool_value().m() = value;
        this
    }

    #[inline]
    pub unsafe fn from_i32(value: i32) -> Self {
        let mut this = Self { base: Value::with_type(ValueType::TypeInteger), m_double_value: 0.0 };
        this.vptr = Ptr::new(rt::table!(FUNDAMENTAL_VALUE_VTABLE));
        *this.m_integer_value().m() = value;
        this
    }

    #[inline]
    pub unsafe fn from_f64(value: f64) -> Self {
        let mut this = Self { base: Value::with_type(ValueType::TypeDouble), m_double_value: value };
        this.vptr = Ptr::new(rt::table!(FUNDAMENTAL_VALUE_VTABLE));
        this
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FundamentalValueVtable {
    pub append_serialized: unsafe fn(*const FundamentalValue, *mut vector<u8, allocator<u8>>),
    pub destroy: unsafe fn(*mut FundamentalValue),
    pub delete: unsafe fn(*mut FundamentalValue),
    pub as_boolean: unsafe fn(*const FundamentalValue, *mut bool) -> bool,
    pub as_double: unsafe fn(*const FundamentalValue, *mut f64) -> bool,
    pub as_integer: unsafe fn(*const FundamentalValue, *mut i32) -> bool,
    pub as_string: unsafe fn(*const FundamentalValue, *mut String16) -> bool,
    pub as_binary: unsafe fn(*const FundamentalValue, *mut Binary) -> bool,
    pub clone: unsafe fn(*const FundamentalValue) -> unique_ptr<Value, default_delete<Value>>,
}

pub static FUNDAMENTAL_VALUE_VTABLE: rt::Const<(rt::VTable<FundamentalValueVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: FundamentalValueVtable {
        append_serialized: |p0, p1| unsafe { (*p0).append_serialized(Ptr::new(p1)) },
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        as_boolean: |p0, p1| unsafe { (*p0).as_boolean(Ptr::new(p1)) },
        as_double: |p0, p1| unsafe { (*p0).as_double(Ptr::new(p1)) },
        as_integer: |p0, p1| unsafe { (*p0).as_integer(Ptr::new(p1)) },
        as_string: |p0, p1| unsafe { Ptr::new(p0 as *mut Value).as_string(Ptr::new(p1)) },
        as_binary: |p0, p1| unsafe { Ptr::new(p0 as *mut Value).as_binary(Ptr::new(p1)) },
        clone: |p0| unsafe { (*p0).clone() },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringValue {
    pub base: Value,
    pub m_string_value: String16,
}

rt::derives!(StringValue, base: Value);

impl StringValue {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<StringValueVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(STRING_VALUE_VTABLE));
        self.m_string_value.destroy();
        Value::destroy(self);
    }

    #[inline]
    pub unsafe fn create(value: Ptr<String16>) -> unique_ptr<Self, default_delete<Self>> {
        unique_ptr::with_ptr(rt::new_at(rt::operator_new(size_of::<Self>()).cast::<Self>(), Self::new(value)))
    }

    #[inline]
    pub unsafe fn create_str(value: Ptr<i8>) -> unique_ptr<Self, default_delete<Self>> {
        let p = rt::operator_new(size_of::<Self>()).cast::<Self>();
        p.construct(value);
        unique_ptr::with_ptr(p)
    }

    #[inline]
    pub unsafe fn new(value: Ptr<String16>) -> Self {
        let mut this =
            Self { base: Value::with_type(ValueType::TypeString), m_string_value: String16::new_copy(value) };
        this.vptr = Ptr::new(rt::table!(STRING_VALUE_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn construct(&self, value: Ptr<i8>) {
        *self.p().cast::<Value>().m() = Value::with_type(ValueType::TypeString);
        self.m().vptr = Ptr::new(rt::table!(STRING_VALUE_VTABLE));
        self.m_string_value.construct_from_str(value);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringValueVtable {
    pub append_serialized: unsafe fn(*const StringValue, *mut vector<u8, allocator<u8>>),
    pub destroy: unsafe fn(*mut StringValue),
    pub delete: unsafe fn(*mut StringValue),
    pub as_boolean: unsafe fn(*const StringValue, *mut bool) -> bool,
    pub as_double: unsafe fn(*const StringValue, *mut f64) -> bool,
    pub as_integer: unsafe fn(*const StringValue, *mut i32) -> bool,
    pub as_string: unsafe fn(*const StringValue, *mut String16) -> bool,
    pub as_binary: unsafe fn(*const StringValue, *mut Binary) -> bool,
    pub clone: unsafe fn(*const StringValue) -> unique_ptr<Value, default_delete<Value>>,
}

pub static STRING_VALUE_VTABLE: rt::Const<(rt::VTable<StringValueVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: StringValueVtable {
        append_serialized: |p0, p1| unsafe { (*p0).append_serialized(Ptr::new(p1)) },
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        as_boolean: |p0, p1| unsafe { Ptr::new(p0 as *mut Value).as_boolean(Ptr::new(p1)) },
        as_double: |p0, p1| unsafe { Ptr::new(p0 as *mut Value).as_double(Ptr::new(p1)) },
        as_integer: |p0, p1| unsafe { Ptr::new(p0 as *mut Value).as_integer(Ptr::new(p1)) },
        as_string: |p0, p1| unsafe { (*p0).as_string(Ptr::new(p1)) },
        as_binary: |p0, p1| unsafe { Ptr::new(p0 as *mut Value).as_binary(Ptr::new(p1)) },
        clone: |p0| unsafe { (*p0).clone() },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BinaryValue {
    pub base: Value,
    pub m_binary_value: Binary,
}

rt::derives!(BinaryValue, base: Value);

impl BinaryValue {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<BinaryValueVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(BINARY_VALUE_VTABLE));
        self.m_binary_value.destroy();
        Value::destroy(self);
    }

    #[inline]
    pub unsafe fn create(value: Binary) -> unique_ptr<Self, default_delete<Self>> {
        unique_ptr::with_ptr(rt::new_at(rt::operator_new(size_of::<Self>()).cast::<Self>(), Self::new(value)))
    }

    #[inline]
    pub unsafe fn new(value: Binary) -> Self {
        let mut this = Self { base: Value::with_type(ValueType::TypeBinary), m_binary_value: Binary::new_copy(value) };
        this.vptr = Ptr::new(rt::table!(BINARY_VALUE_VTABLE));
        this
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BinaryValueVtable {
    pub append_serialized: unsafe fn(*const BinaryValue, *mut vector<u8, allocator<u8>>),
    pub destroy: unsafe fn(*mut BinaryValue),
    pub delete: unsafe fn(*mut BinaryValue),
    pub as_boolean: unsafe fn(*const BinaryValue, *mut bool) -> bool,
    pub as_double: unsafe fn(*const BinaryValue, *mut f64) -> bool,
    pub as_integer: unsafe fn(*const BinaryValue, *mut i32) -> bool,
    pub as_string: unsafe fn(*const BinaryValue, *mut String16) -> bool,
    pub as_binary: unsafe fn(*const BinaryValue, *mut Binary) -> bool,
    pub clone: unsafe fn(*const BinaryValue) -> unique_ptr<Value, default_delete<Value>>,
}

pub static BINARY_VALUE_VTABLE: rt::Const<(rt::VTable<BinaryValueVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: BinaryValueVtable {
        append_serialized: |p0, p1| unsafe { (*p0).append_serialized(Ptr::new(p1)) },
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        as_boolean: |p0, p1| unsafe { Ptr::new(p0 as *mut Value).as_boolean(Ptr::new(p1)) },
        as_double: |p0, p1| unsafe { Ptr::new(p0 as *mut Value).as_double(Ptr::new(p1)) },
        as_integer: |p0, p1| unsafe { Ptr::new(p0 as *mut Value).as_integer(Ptr::new(p1)) },
        as_string: |p0, p1| unsafe { Ptr::new(p0 as *mut Value).as_string(Ptr::new(p1)) },
        as_binary: |p0, p1| unsafe { (*p0).as_binary(Ptr::new(p1)) },
        clone: |p0| unsafe { (*p0).clone() },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DictionaryValue {
    pub base: Value,
    pub m_data: UnorderedMapValueUniquePtr,
    pub m_order: vector<String16, allocator<String16>>,
}

rt::derives!(DictionaryValue, base: Value);

impl DictionaryValue {
    #[inline]
    pub unsafe fn create() -> unique_ptr<Self, default_delete<Self>> {
        let p = rt::operator_new(size_of::<Self>()).cast::<Self>();
        p.construct();
        unique_ptr::with_ptr(p)
    }

    #[inline]
    pub unsafe fn cast(value: Ptr<Value>) -> Ptr<Self> {
        if value.is_null() || !matches!(value.type_(), ValueType::TypeObject) {
            return Ptr::null();
        }
        value.cast()
    }

    #[inline]
    pub unsafe fn cast_unique_ptr(
        mut value: unique_ptr<Value, default_delete<Value>>,
    ) -> unique_ptr<Self, default_delete<Self>> {
        let _value = rt::guard(value.p());
        let dictionary_value = Self::cast(value.get());
        if !dictionary_value.is_null() {
            value.release();
        }
        unique_ptr::with_ptr(dictionary_value)
    }

    #[inline]
    pub unsafe fn size(&self) -> usize { self.m_data.size() }

    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<DictionaryValueVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn set<T: Copy>(&self, key: Ptr<String16>, value: Ptr<unique_ptr<T, default_delete<T>>>) {
        // DCHECK(value);
        let is_new = eq(self.m_data.find_mut(key), self.m_data.end_mut());
        let value_2 = value;
        self.m_data.index_copy(key).assign(value_2);
        if is_new {
            self.m_order.push_back_copy_2(key);
        }
    }

    #[inline]
    pub unsafe fn set_value_(&self, key: Ptr<String16>, value: Ptr<unique_ptr<Value, default_delete<Value>>>) {
        // DCHECK(value);
        let is_new = eq(self.m_data.find_mut(key), self.m_data.end_mut());
        let value_2 = value;
        self.m_data.index_copy(key).assign_move::<(), (), ()>(value_2);
        if is_new {
            self.m_order.push_back_copy_2(key);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DictionaryValueVtable {
    pub append_serialized: unsafe fn(*const DictionaryValue, *mut vector<u8, allocator<u8>>),
    pub destroy: unsafe fn(*mut DictionaryValue),
    pub delete: unsafe fn(*mut DictionaryValue),
    pub as_boolean: unsafe fn(*const DictionaryValue, *mut bool) -> bool,
    pub as_double: unsafe fn(*const DictionaryValue, *mut f64) -> bool,
    pub as_integer: unsafe fn(*const DictionaryValue, *mut i32) -> bool,
    pub as_string: unsafe fn(*const DictionaryValue, *mut String16) -> bool,
    pub as_binary: unsafe fn(*const DictionaryValue, *mut Binary) -> bool,
    pub clone: unsafe fn(*const DictionaryValue) -> unique_ptr<Value, default_delete<Value>>,
}

pub static DICTIONARY_VALUE_VTABLE: rt::Const<(rt::VTable<DictionaryValueVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: DictionaryValueVtable {
        append_serialized: |p0, p1| unsafe { (*p0).append_serialized(Ptr::new(p1)) },
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        as_boolean: |p0, p1| unsafe { Ptr::new(p0 as *mut Value).as_boolean(Ptr::new(p1)) },
        as_double: |p0, p1| unsafe { Ptr::new(p0 as *mut Value).as_double(Ptr::new(p1)) },
        as_integer: |p0, p1| unsafe { Ptr::new(p0 as *mut Value).as_integer(Ptr::new(p1)) },
        as_string: |p0, p1| unsafe { Ptr::new(p0 as *mut Value).as_string(Ptr::new(p1)) },
        as_binary: |p0, p1| unsafe { Ptr::new(p0 as *mut Value).as_binary(Ptr::new(p1)) },
        clone: |p0| unsafe { (*p0).clone() },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ListValue {
    pub base: Value,
    pub m_data: VectorValueUniquePtr,
}

rt::derives!(ListValue, base: Value);

impl ListValue {
    #[inline]
    pub unsafe fn create() -> unique_ptr<Self, default_delete<Self>> {
        let p = rt::operator_new(size_of::<Self>()).cast::<Self>();
        p.construct();
        unique_ptr::with_ptr(p)
    }

    #[inline]
    pub unsafe fn cast(value: Ptr<Value>) -> Ptr<Self> {
        if value.is_null() || !matches!(value.type_(), ValueType::TypeArray) {
            return Ptr::null();
        }
        value.cast()
    }

    #[inline]
    pub unsafe fn reserve(&self, capacity: usize) { self.m_data.reserve(capacity); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ListValueVtable {
    pub append_serialized: unsafe fn(*const ListValue, *mut vector<u8, allocator<u8>>),
    pub destroy: unsafe fn(*mut ListValue),
    pub delete: unsafe fn(*mut ListValue),
    pub as_boolean: unsafe fn(*const ListValue, *mut bool) -> bool,
    pub as_double: unsafe fn(*const ListValue, *mut f64) -> bool,
    pub as_integer: unsafe fn(*const ListValue, *mut i32) -> bool,
    pub as_string: unsafe fn(*const ListValue, *mut String16) -> bool,
    pub as_binary: unsafe fn(*const ListValue, *mut Binary) -> bool,
    pub clone: unsafe fn(*const ListValue) -> unique_ptr<Value, default_delete<Value>>,
}

pub static LIST_VALUE_VTABLE: rt::Const<(rt::VTable<ListValueVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ListValueVtable {
        append_serialized: |p0, p1| unsafe { (*p0).append_serialized(Ptr::new(p1)) },
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        as_boolean: |p0, p1| unsafe { Ptr::new(p0 as *mut Value).as_boolean(Ptr::new(p1)) },
        as_double: |p0, p1| unsafe { Ptr::new(p0 as *mut Value).as_double(Ptr::new(p1)) },
        as_integer: |p0, p1| unsafe { Ptr::new(p0 as *mut Value).as_integer(Ptr::new(p1)) },
        as_string: |p0, p1| unsafe { Ptr::new(p0 as *mut Value).as_string(Ptr::new(p1)) },
        as_binary: |p0, p1| unsafe { Ptr::new(p0 as *mut Value).as_binary(Ptr::new(p1)) },
        clone: |p0| unsafe { (*p0).clone() },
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
    pub m_object: unique_ptr<DictionaryValue, default_delete<DictionaryValue>>,
}

rt::derives!(Object, base: Serializable);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectVtable {
    pub append_serialized: unsafe fn(*const Object, *mut vector<u8, allocator<u8>>),
    pub destroy: unsafe fn(*mut Object),
    pub delete: unsafe fn(*mut Object),
}

pub static OBJECT_VTABLE: rt::Const<(rt::VTable<ObjectVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ObjectVtable {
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
pub struct ProtocolTypeTraits<T> {
    pub _empty: u8,
    pub _of: PhantomData<T>,
}

impl<T: Copy> ProtocolTypeTraits<T> {
    #[inline]
    pub unsafe fn serialize(value: Ptr<Value>, bytes: Ptr<vector<u8, allocator<u8>>>) {
        value.dyn_append_serialized(bytes);
    }
}

impl<T: Copy> Serialize<Value> for ProtocolTypeTraits<T> {
    #[inline(always)]
    unsafe fn serialize(value: Ptr<Value>, bytes: Ptr<vector<u8, allocator<u8>>>) {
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
    pub root: unique_ptr<Value, default_delete<Value>>,
    pub stack: vector<ContainerState, allocator<ContainerState>>,
    /// For maps, keys and values are alternating events, so we keep the
    /// key around and process it when the value arrives.
    pub key_is_pending: bool,
    pub pending_key: String16,
}

rt::derives!(ValueParserHandler, base: ParserHandler);

impl ValueParserHandler {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self {
            base: ParserHandler::new(),
            status: Status::new(),
            root: unique_ptr::new(),
            stack: vector::new(),
            key_is_pending: false,
            pending_key: String16::new(),
        };
        this.vptr = Ptr::new(rt::table!(VALUE_PARSER_HANDLER_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(VALUE_PARSER_HANDLER_VTABLE));
        self.pending_key.destroy();
        self.stack.destroy();
        self.root.destroy::<(), (), (), ()>();
        ParserHandler::destroy(self);
    }
}

/// If root is a list or a dictionary, this stack keeps track of
/// the container we're currently parsing as well as its ancestors.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ContainerState {
    pub is_dict: bool,
    pub dict: Ptr<DictionaryValue>,
}

impl ContainerState {
    #[inline(always)]
    pub unsafe fn list(&self) -> Ptr<Ptr<ListValue>> { Ptr::new(&raw const self.dict as *mut Ptr<ListValue>) }
}

impl ContainerState {
    #[inline]
    pub unsafe fn new(dict: Ptr<DictionaryValue>) -> Self { Self { is_dict: true, dict } }

    #[inline]
    pub unsafe fn from_list_value(list: Ptr<ListValue>) -> Self {
        let this = Self { is_dict: false, dict: Ptr::null() };
        *this.list().m() = list;
        this
    }
}

impl ValueParserHandler {
    /// Provides the parsed protocol::Value.
    #[inline]
    pub unsafe fn release_root(&self) -> unique_ptr<Value, default_delete<Value>> {
        unique_ptr::new_move(self.root.p())
    }

    /// The first parsing error encountered; |status().ok()| is the default.
    #[inline]
    pub unsafe fn status(&self) -> Status { self.status }

    ///
    /// Implementation of  ParserHandler.
    #[inline]
    pub unsafe fn handle_map_begin(&self) {
        if !self.status.ok() {
            return;
        }
        rt::scoped!(unique_ptr<DictionaryValue, default_delete<DictionaryValue>>, dict = DictionaryValue::create());
        let dict_ptr = dict.get();
        self.add_value_to_parent(unique_ptr::<Value, default_delete<Value>>::from_unique_ptr(dict.p()));
        self.stack.emplace_back_with_arg::<Ptr<Ptr<DictionaryValue>>, _>(dict_ptr);
    }

    #[inline]
    pub unsafe fn handle_map_end(&self) {
        if !self.status.ok() {
            return;
        }
        // DCHECK(!stack.empty());
        // DCHECK(stack.back().is_dict);
        self.stack.pop_back();
    }

    #[inline]
    pub unsafe fn handle_array_begin(&self) {
        if !self.status.ok() {
            return;
        }
        rt::scoped!(unique_ptr<ListValue, default_delete<ListValue>>, list = ListValue::create());
        let list_ptr = list.get();
        self.add_value_to_parent(unique_ptr::<Value, default_delete<Value>>::from_unique_ptr(list.p()));
        self.stack.emplace_back_with_arg::<Ptr<Ptr<ListValue>>, _>(list_ptr);
    }

    #[inline]
    pub unsafe fn handle_array_end(&self) {
        if !self.status.ok() {
            return;
        }
        // DCHECK(!stack.empty());
        // DCHECK(!stack.back().is_dict);
        self.stack.pop_back();
    }

    #[inline]
    pub unsafe fn handle_string8(&self, chars: span<u8>) {
        rt::object!(String16, t = StringUtil::from_utf8(chars.data(), chars.size()));
        self.add_string_to_parent(t);
    }

    #[inline]
    pub unsafe fn handle_string16(&self, chars: span<u16>) {
        rt::object!(String16, t = StringUtil::from_utf16_le(chars.data(), chars.size()));
        self.add_string_to_parent(t);
    }

    #[inline]
    pub unsafe fn handle_binary(&self, bytes: span<u8>) {
        self.add_value_to_parent(unique_ptr::<Value, default_delete<Value>>::from_unique_ptr(Ptr::to(
            &mut rt::scoped(BinaryValue::create(rt::scoped(Binary::from_span(bytes)).0)).0,
        )));
    }

    #[inline]
    pub unsafe fn handle_double(&self, value: f64) {
        self.add_value_to_parent(unique_ptr::<Value, default_delete<Value>>::from_unique_ptr(Ptr::to(
            &mut rt::scoped(FundamentalValue::create_f64(value)).0,
        )));
    }

    #[inline]
    pub unsafe fn handle_int32(&self, value: i32) {
        self.add_value_to_parent(unique_ptr::<Value, default_delete<Value>>::from_unique_ptr(Ptr::to(
            &mut rt::scoped(FundamentalValue::create_i32(value)).0,
        )));
    }

    #[inline]
    pub unsafe fn handle_bool(&self, value: bool) {
        self.add_value_to_parent(unique_ptr::<Value, default_delete<Value>>::from_unique_ptr(Ptr::to(
            &mut rt::scoped(FundamentalValue::create(value)).0,
        )));
    }

    #[inline]
    pub unsafe fn handle_null(&self) { self.add_value_to_parent(Value::null()); }

    #[inline]
    pub unsafe fn handle_error(&self, error: Status) { self.m().status = error; }

    ///
    /// Adding strings and values to the parent value.
    /// Strings are handled separately because they can be keys for
    /// dictionary values.
    #[inline]
    pub unsafe fn add_string_to_parent(&self, str_: Ptr<String16>) {
        if !self.status.ok() {
            return;
        }
        if !self.root.to_bool() {
            rt::dcheck!(!self.key_is_pending);
            self.root.assign(Ptr::to(&mut rt::scoped(StringValue::create(str_)).0));
        } else if self.stack.back_mut().is_dict {
            // If we already have a pending key, then this is the value of the
            // key/value pair. Otherwise, it's the new pending key.
            if self.key_is_pending {
                self.stack.back_mut().dict.set_string(self.pending_key.p(), str_);
                self.m().key_is_pending = false;
            } else {
                self.pending_key.assign_move(str_);
                self.m().key_is_pending = true;
            }
        } else {
            // Top of the stack is a list.
            rt::dcheck!(!self.key_is_pending);
            (*self.stack.back_mut().list()).push_value(unique_ptr::<Value, default_delete<Value>>::from_unique_ptr(
                Ptr::to(&mut rt::scoped(StringValue::create(str_)).0),
            ));
        }
    }

    #[inline]
    pub unsafe fn add_value_to_parent(&self, mut value: unique_ptr<Value, default_delete<Value>>) {
        let _value = rt::guard(value.p());
        if !self.status.ok() {
            return;
        }
        if !self.root.to_bool() {
            rt::dcheck!(!self.key_is_pending);
            self.root.assign_move::<(), (), ()>(value.p());
        } else if self.stack.back_mut().is_dict {
            rt::dcheck!(self.key_is_pending);
            self.stack.back_mut().dict.set_value(self.pending_key.p(), unique_ptr::new_move(value.p()));
            self.m().key_is_pending = false;
        } else {
            // Top of the stack is a list.
            rt::dcheck!(!self.key_is_pending);
            (*self.stack.back_mut().list()).push_value(unique_ptr::new_move(value.p()));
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
    pub handle_string8: unsafe fn(*mut ValueParserHandler, span<u8>),
    pub handle_string16: unsafe fn(*mut ValueParserHandler, span<u16>),
    pub handle_binary: unsafe fn(*mut ValueParserHandler, span<u8>),
    pub handle_double: unsafe fn(*mut ValueParserHandler, f64),
    pub handle_int32: unsafe fn(*mut ValueParserHandler, i32),
    pub handle_bool: unsafe fn(*mut ValueParserHandler, bool),
    pub handle_null: unsafe fn(*mut ValueParserHandler),
    pub handle_error: unsafe fn(*mut ValueParserHandler, Status),
}

impl rt::Destroy for ValueParserHandler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ValueParserHandler) { ValueParserHandler::destroy(&*this) }
}

pub static VALUE_PARSER_HANDLER_VTABLE: rt::Const<(rt::VTable<ValueParserHandlerVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: ValueParserHandlerVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            handle_map_begin: |p0| unsafe { (*p0).handle_map_begin() },
            handle_map_end: |p0| unsafe { (*p0).handle_map_end() },
            handle_array_begin: |p0| unsafe { (*p0).handle_array_begin() },
            handle_array_end: |p0| unsafe { (*p0).handle_array_end() },
            handle_string8: |p0, p1| unsafe { (*p0).handle_string8(p1) },
            handle_string16: |p0, p1| unsafe { (*p0).handle_string16(p1) },
            handle_binary: |p0, p1| unsafe { (*p0).handle_binary(p1) },
            handle_double: |p0, p1| unsafe { (*p0).handle_double(p1) },
            handle_int32: |p0, p1| unsafe { (*p0).handle_int32(p1) },
            handle_bool: |p0, p1| unsafe { (*p0).handle_bool(p1) },
            handle_null: |p0| unsafe { (*p0).handle_null() },
            handle_error: |p0, p1| unsafe { (*p0).handle_error(p1) },
        },
    },));

rt::forward!(ContainerState as NewWithZone<Ptr<DictionaryValue>, false, (), (), (), false>: new(dict: Ptr<DictionaryValue>) -> Self = Self::new);
rt::forward!(ContainerState as NewWithZone<Ptr<ListValue>, false, (), (), (), false>: new(list: Ptr<ListValue>) -> Self = Self::from_list_value);

impl Value {
    pub unsafe fn parse_binary(data: Ptr<u8>, size: usize) -> unique_ptr<Self, default_delete<Self>> {
        rt::scoped!(ValueParserHandler, handler = ValueParserHandler::new());
        parse_cbor(span::with_first(data, size), handler.p().cast());
        // TODO(johannes): We have decent error info in handler.status(); provide
        // a richer interface that makes this available to client code.
        if handler.status().ok() {
            return handler.release_root();
        }
        unique_ptr::from_ptrrtcvoid(Ptr::null())
    }

    #[inline(always)]
    pub unsafe fn dyn_as_boolean(&self, p1: Ptr<bool>) -> bool {
        ((*self.p().cast::<Ptr<ValueVtable>>()).as_boolean)(self.p().raw(), p1.raw())
    }

    pub unsafe fn as_boolean(&self, p1: Ptr<bool>) -> bool { false }

    #[inline(always)]
    pub unsafe fn dyn_as_double(&self, p1: Ptr<f64>) -> bool {
        ((*self.p().cast::<Ptr<ValueVtable>>()).as_double)(self.p().raw(), p1.raw())
    }

    pub unsafe fn as_double(&self, p1: Ptr<f64>) -> bool { false }

    #[inline(always)]
    pub unsafe fn dyn_as_integer(&self, p1: Ptr<i32>) -> bool {
        ((*self.p().cast::<Ptr<ValueVtable>>()).as_integer)(self.p().raw(), p1.raw())
    }

    pub unsafe fn as_integer(&self, p1: Ptr<i32>) -> bool { false }

    #[inline(always)]
    pub unsafe fn dyn_as_string(&self, p1: Ptr<String16>) -> bool {
        ((*self.p().cast::<Ptr<ValueVtable>>()).as_string)(self.p().raw(), p1.raw())
    }

    pub unsafe fn as_string(&self, p1: Ptr<String16>) -> bool { false }

    pub unsafe fn as_binary(&self, p1: Ptr<Binary>) -> bool { false }

    #[inline(always)]
    pub unsafe fn dyn_append_serialized(&self, bytes: Ptr<vector<u8, allocator<u8>>>) {
        ((*self.p().cast::<Ptr<ValueVtable>>()).append_serialized)(self.p().raw(), bytes.raw())
    }

    pub unsafe fn append_serialized(&self, bytes: Ptr<vector<u8, allocator<u8>>>) {
        rt::dcheck!(matches!(self.m_type, ValueType::TypeNull));
        bytes.push_back_move(encode_null());
    }

    #[inline(always)]
    pub unsafe fn dyn_clone(&self) -> unique_ptr<Self, default_delete<Self>> {
        ((*self.p().cast::<Ptr<ValueVtable>>()).clone)(self.p().raw())
    }

    pub unsafe fn clone(&self) -> unique_ptr<Self, default_delete<Self>> { Self::null() }
}

impl FundamentalValue {
    pub unsafe fn as_boolean(&self, output: Ptr<bool>) -> bool {
        if !matches!(self.type_(), ValueType::TypeBoolean) {
            return false;
        }
        *output.m() = *self.m_bool_value();
        true
    }

    pub unsafe fn as_double(&self, output: Ptr<f64>) -> bool {
        if matches!(self.type_(), ValueType::TypeDouble) {
            *output.m() = self.m_double_value;
            return true;
        }
        if matches!(self.type_(), ValueType::TypeInteger) {
            *output.m() = *self.m_integer_value() as f64;
            return true;
        }
        false
    }

    pub unsafe fn as_integer(&self, output: Ptr<i32>) -> bool {
        if !matches!(self.type_(), ValueType::TypeInteger) {
            return false;
        }
        *output.m() = *self.m_integer_value();
        true
    }

    pub unsafe fn append_serialized(&self, bytes: Ptr<vector<u8, allocator<u8>>>) {
        match self.type_() {
            ValueType::TypeDouble => {
                encode_double(self.m_double_value, bytes);
            }
            ValueType::TypeInteger => {
                encode_int32(*self.m_integer_value(), bytes);
            }
            ValueType::TypeBoolean => {
                bytes.push_back_move(if *self.m_bool_value() { encode_true() } else { encode_false() });
            }
            // DCHECK(false);
            _ => {}
        }
    }

    pub unsafe fn clone(&self) -> unique_ptr<Value, default_delete<Value>> {
        match self.type_() {
            ValueType::TypeDouble => {
                return unique_ptr::<Value, default_delete<Value>>::from_unique_ptr(Ptr::to(
                    &mut rt::scoped(Self::create_f64(self.m_double_value)).0,
                ));
            }
            ValueType::TypeInteger => {
                return unique_ptr::<Value, default_delete<Value>>::from_unique_ptr(Ptr::to(
                    &mut rt::scoped(Self::create_i32(*self.m_integer_value())).0,
                ));
            }
            ValueType::TypeBoolean => {
                return unique_ptr::<Value, default_delete<Value>>::from_unique_ptr(Ptr::to(
                    &mut rt::scoped(Self::create(*self.m_bool_value())).0,
                ));
            }
            // DCHECK(false);
            _ => {}
        }
        unique_ptr::from_ptrrtcvoid(Ptr::null())
    }
}

impl StringValue {
    pub unsafe fn as_string(&self, output: Ptr<String16>) -> bool {
        output.assign(self.m_string_value.p());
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
pub unsafe fn encode_string(s: Ptr<String16>, out: Ptr<vector<u8, allocator<u8>>>) {
    if StringUtil::character_count(s) == 0 {
        encode_string8(span::new(), out); // Empty string.
    } else if !StringUtil::characters_latin1(s).is_null() {
        encode_from_latin1(span::with_first(StringUtil::characters_latin1(s), StringUtil::character_count(s)), out);
    } else if !StringUtil::characters_utf16(s).is_null() {
        encode_from_utf16(span::with_first(StringUtil::characters_utf16(s), StringUtil::character_count(s)), out);
    } else if !StringUtil::characters_utf8(s).is_null() {
        encode_string8(span::with_first(StringUtil::characters_utf8(s), StringUtil::character_count(s)), out);
    }
}

impl StringValue {
    pub unsafe fn append_serialized(&self, bytes: Ptr<vector<u8, allocator<u8>>>) {
        encode_string(self.m_string_value.p(), bytes);
    }

    pub unsafe fn clone(&self) -> unique_ptr<Value, default_delete<Value>> {
        unique_ptr::<Value, default_delete<Value>>::from_unique_ptr(Ptr::to(
            &mut rt::scoped(Self::create(self.m_string_value.p())).0,
        ))
    }
}

impl BinaryValue {
    pub unsafe fn as_binary(&self, output: Ptr<Binary>) -> bool {
        output.assign(self.m_binary_value);
        true
    }

    pub unsafe fn append_serialized(&self, bytes: Ptr<vector<u8, allocator<u8>>>) {
        encode_binary(span::with_first(self.m_binary_value.data(), self.m_binary_value.size()), bytes);
    }

    pub unsafe fn clone(&self) -> unique_ptr<Value, default_delete<Value>> {
        unique_ptr::<Value, default_delete<Value>>::from_unique_ptr(Ptr::to(
            &mut rt::scoped(Self::create(self.m_binary_value)).0,
        ))
    }
}

impl DictionaryValue {
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(DICTIONARY_VALUE_VTABLE));
        self.m_order.destroy_2();
        self.m_data.destroy();
        Value::destroy(self);
    }

    pub unsafe fn set_boolean(&self, name: Ptr<String16>, value: bool) {
        self.set_value(
            name,
            unique_ptr::<Value, default_delete<Value>>::from_unique_ptr(Ptr::to(
                &mut rt::scoped(FundamentalValue::create(value)).0,
            )),
        );
    }

    pub unsafe fn set_integer(&self, name: Ptr<String16>, value: i32) {
        self.set_value(
            name,
            unique_ptr::<Value, default_delete<Value>>::from_unique_ptr(Ptr::to(
                &mut rt::scoped(FundamentalValue::create_i32(value)).0,
            )),
        );
    }

    pub unsafe fn set_double(&self, name: Ptr<String16>, value: f64) {
        self.set_value(
            name,
            unique_ptr::<Value, default_delete<Value>>::from_unique_ptr(Ptr::to(
                &mut rt::scoped(FundamentalValue::create_f64(value)).0,
            )),
        );
    }

    pub unsafe fn set_string(&self, name: Ptr<String16>, value: Ptr<String16>) {
        self.set_value(
            name,
            unique_ptr::<Value, default_delete<Value>>::from_unique_ptr(Ptr::to(
                &mut rt::scoped(StringValue::create(value)).0,
            )),
        );
    }

    pub unsafe fn set_value(&self, name: Ptr<String16>, mut value: unique_ptr<Value, default_delete<Value>>) {
        let _value = rt::guard(value.p());
        self.set_value_(name, value.p());
    }

    pub unsafe fn set_object(&self, name: Ptr<String16>, mut value: unique_ptr<Self, default_delete<Self>>) {
        let _value = rt::guard(value.p());
        self.set(name, value.p());
    }

    pub unsafe fn set_array(&self, name: Ptr<String16>, mut value: unique_ptr<ListValue, default_delete<ListValue>>) {
        let _value = rt::guard(value.p());
        self.set(name, value.p());
    }

    pub unsafe fn get_boolean(&self, name: Ptr<String16>, output: Ptr<bool>) -> bool {
        let value = self.get(name);
        if value.is_null() {
            return false;
        }
        value.dyn_as_boolean(output)
    }

    pub unsafe fn get_integer(&self, name: Ptr<String16>, output: Ptr<i32>) -> bool {
        let value = self.get(name);
        if value.is_null() {
            return false;
        }
        value.dyn_as_integer(output)
    }

    pub unsafe fn get_double(&self, name: Ptr<String16>, output: Ptr<f64>) -> bool {
        let value = self.get(name);
        if value.is_null() {
            return false;
        }
        value.dyn_as_double(output)
    }

    pub unsafe fn get_string(&self, name: Ptr<String16>, output: Ptr<String16>) -> bool {
        let value = self.get(name);
        if value.is_null() {
            return false;
        }
        value.dyn_as_string(output)
    }

    pub unsafe fn get_object(&self, name: Ptr<String16>) -> Ptr<Self> { Self::cast(self.get(name)) }

    pub unsafe fn get_array(&self, name: Ptr<String16>) -> Ptr<ListValue> { ListValue::cast(self.get(name)) }

    pub unsafe fn get(&self, name: Ptr<String16>) -> Ptr<Value> {
        let it = self.m_data.find_3(name);
        if eq_hash_const_iterator(it, self.m_data.end()) {
            return Ptr::null();
        }
        it.second.get()
    }

    pub unsafe fn at(&self, ret: Ptr<pair<String16, Ptr<Value>>>, index: usize) {
        rt::scoped!(String16, key = String16::new_copy(self.m_order.index(index)));
        make_pair_2::<Ptr<String16>, Ptr<Value>, _, _, _>(
            ret,
            key.p(),
            Ptr::to(&mut self.m_data.find_3(key.p()).second.get()),
        );
    }

    pub unsafe fn boolean_property(&self, name: Ptr<String16>, default_value: bool) -> bool {
        let mut result = default_value;
        self.get_boolean(name, result.p());
        result
    }

    pub unsafe fn integer_property(&self, name: Ptr<String16>, default_value: i32) -> i32 {
        let mut result = default_value;
        self.get_integer(name, result.p());
        result
    }

    pub unsafe fn double_property(&self, name: Ptr<String16>, default_value: f64) -> f64 {
        let mut result = default_value;
        self.get_double(name, result.p());
        result
    }

    pub unsafe fn remove(&self, name: Ptr<String16>) {
        self.m_data.erase_value_3(name);
        erase_2::<String16, String16>(self.m_order.p(), name);
    }

    pub unsafe fn append_serialized(&self, bytes: Ptr<vector<u8, allocator<u8>>>) {
        let encoder = EnvelopeEncoder::new();
        encoder.encode_start(bytes);
        bytes.push_back_move(encode_indefinite_length_map_start());
        let mut i: usize = 0;
        while i < self.m_order.size() {
            let key = self.m_order.index(i);
            let value = self.m_data.find_3(key);
            // DCHECK(value != m_data.cend() && value->second);
            encode_string(key, bytes);
            value.second.dyn_append_serialized(bytes);
            i += 1;
        }
        bytes.push_back_move(encode_stop());
        encoder.encode_stop(bytes);
    }

    pub unsafe fn clone(&self) -> unique_ptr<Value, default_delete<Value>> {
        rt::scoped!(unique_ptr<Self, default_delete<Self>>, result = Self::create());
        let mut i: usize = 0;
        while i < self.m_order.size() {
            {
                rt::scoped!(String16, key = String16::new_copy(self.m_order.index(i)));
                let value = self.m_data.find_3(key.p());
                // DCHECK(value != m_data.cend() && value->second);
                result.set_value(key.p(), (*value.second).dyn_clone());
            }
            i += 1;
        }
        unique_ptr::<Value, default_delete<Value>>::from_unique_ptr(result.p())
    }

    pub unsafe fn construct(&self) {
        *self.p().cast::<Value>().m() = Value::with_type(ValueType::TypeObject);
        self.m().vptr = Ptr::new(rt::table!(DICTIONARY_VALUE_VTABLE));
        self.m().m_data = UnorderedMapValueUniquePtr::new();
        self.m().m_order = vector::<String16, allocator<String16>>::new();
    }
}

impl ListValue {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<ListValueVtable>>()).delete)(self.p().raw()) }

    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(LIST_VALUE_VTABLE));
        self.m_data.destroy_2();
        Value::destroy(self);
    }

    pub unsafe fn append_serialized(&self, bytes: Ptr<vector<u8, allocator<u8>>>) {
        let encoder = EnvelopeEncoder::new();
        encoder.encode_start(bytes);
        bytes.push_back_move(encode_indefinite_length_array_start());
        let mut i: usize = 0;
        while i < self.m_data.size() {
            self.m_data.index(i).dyn_append_serialized(bytes);
            i += 1;
        }
        bytes.push_back_move(encode_stop());
        encoder.encode_stop(bytes);
    }

    pub unsafe fn clone(&self) -> unique_ptr<Value, default_delete<Value>> {
        rt::scoped!(unique_ptr<Self, default_delete<Self>>, result = Self::create());
        for value in rt::each(self.m_data.begin().__i, self.m_data.end().__i) {
            result.push_value((*value).dyn_clone());
        }
        unique_ptr::<Value, default_delete<Value>>::from_unique_ptr(result.p())
    }

    pub unsafe fn construct(&self) {
        *self.p().cast::<Value>().m() = Value::with_type(ValueType::TypeArray);
        self.m().vptr = Ptr::new(rt::table!(LIST_VALUE_VTABLE));
        self.m().m_data = VectorValueUniquePtr::new();
    }

    pub unsafe fn push_value(&self, mut value: unique_ptr<Value, default_delete<Value>>) {
        let _value = rt::guard(value.p());
        // DCHECK(value);
        self.m_data.push_back(value.p());
    }

    // DCHECK_LT(index, m_data.size());
    pub unsafe fn at(&self, index: usize) -> Ptr<Value> { self.m_data.index_mut(index).get() }
}

impl Object {
    // This file is generated by Object_cpp.template.

    // Copyright 2016 The Chromium Authors
    // Use of this source code is governed by a BSD-style license that can be
    // found in the LICENSE file.

    // #include "Object.h"

    pub unsafe fn from_value(value: Ptr<Value>, errors: Ptr<ErrorSupport>) -> unique_ptr<Self, default_delete<Self>> {
        let mut dictionary = DictionaryValue::cast(value);
        if dictionary.is_null() {
            errors.add_error(c"object expected".p());
            return unique_ptr::from_ptrrtcvoid(Ptr::null());
        }
        dictionary = Ptr::to(&mut rt::scoped((*dictionary).clone()).0).release().cast();
        let p = rt::operator_new(size_of::<Self>()).cast::<Self>();
        p.construct(unique_ptr::with_ptr(dictionary));
        unique_ptr::with_ptr(p)
    }

    /// Implements Serializable.
    pub unsafe fn append_serialized(&self, out: Ptr<vector<u8, allocator<u8>>>) {
        self.m_object.append_serialized(out);
    }

    pub unsafe fn to_value(&self) -> unique_ptr<DictionaryValue, default_delete<DictionaryValue>> {
        DictionaryValue::cast_unique_ptr((*self.m_object.arrow().cast::<DictionaryValue>()).clone())
    }

    pub unsafe fn clone(&self) -> unique_ptr<Self, default_delete<Self>> {
        let p = rt::operator_new(size_of::<Self>()).cast::<Self>();
        p.construct(DictionaryValue::cast_unique_ptr((*self.m_object.arrow().cast::<DictionaryValue>()).clone()));
        unique_ptr::with_ptr(p)
    }

    pub unsafe fn construct(&self, mut object: unique_ptr<DictionaryValue, default_delete<DictionaryValue>>) {
        let _object = rt::guard(object.p());
        *self.p().cast::<Serializable>().m() = Serializable::new();
        self.m().vptr = Ptr::new(rt::table!(OBJECT_VTABLE));
        self.m().m_object = unique_ptr::new_move(object.p());
    }

    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<ObjectVtable>>()).delete)(self.p().raw()) }

    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(OBJECT_VTABLE));
        self.m_object.destroy::<(), (), (), ()>();
        Serializable::destroy(self);
    }
}

// using v8_inspector::protocol::encode_string;

pub unsafe fn read_value(state: Ptr<DeserializerState>) -> unique_ptr<Value, default_delete<Value>> {
    let tokenizer = state.tokenizer();
    match tokenizer.token_tag() {
        CBORTokenTag::TRUE_VALUE => unique_ptr::<Value, default_delete<Value>>::from_unique_ptr(Ptr::to(
            &mut rt::scoped(FundamentalValue::create(true)).0,
        )),
        CBORTokenTag::FALSE_VALUE => unique_ptr::<Value, default_delete<Value>>::from_unique_ptr(Ptr::to(
            &mut rt::scoped(FundamentalValue::create(false)).0,
        )),
        CBORTokenTag::NULL_VALUE => Value::null(),
        CBORTokenTag::INT32 => unique_ptr::<Value, default_delete<Value>>::from_unique_ptr(Ptr::to(
            &mut rt::scoped(FundamentalValue::create_i32(tokenizer.get_int32())).0,
        )),
        CBORTokenTag::DOUBLE => unique_ptr::<Value, default_delete<Value>>::from_unique_ptr(Ptr::to(
            &mut rt::scoped(FundamentalValue::create_f64(tokenizer.get_double())).0,
        )),
        CBORTokenTag::STRING8 => {
            let str_ = tokenizer.get_string8();
            rt::object!(String16, t = StringUtil::from_utf8(str_.data(), str_.size()));
            rt::scoped!(unique_ptr<StringValue, default_delete<StringValue>>, t_2 = StringValue::create(t));
            unique_ptr::<Value, default_delete<Value>>::from_unique_ptr(t_2.p())
        }
        CBORTokenTag::STRING16 => {
            let str_ = tokenizer.get_string16_wire_rep();
            rt::object!(String16, t = StringUtil::from_utf16_le(str_.data().cast(), str_.size() / 2));
            rt::scoped!(unique_ptr<StringValue, default_delete<StringValue>>, t_2 = StringValue::create(t));
            unique_ptr::<Value, default_delete<Value>>::from_unique_ptr(t_2.p())
        }
        CBORTokenTag::ENVELOPE => {
            let env = tokenizer.get_envelope();
            Value::parse_binary(env.data(), env.size())
        }
        // Intentionally not supported.
        // Should not be encountered outside of envelope.
        _ => {
            state.register_error(Error::CBOR_UNSUPPORTED_VALUE);
            unique_ptr::<Value, default_delete<Value>>::from_ptrrtcvoid(Ptr::null())
        }
    }
}

impl ProtocolTypeTraitsValue {
    pub unsafe fn deserialize(
        state: Ptr<DeserializerState>,
        value: Ptr<unique_ptr<Value, default_delete<Value>>>,
    ) -> bool {
        rt::scoped!(unique_ptr<Value, default_delete<Value>>, result = read_value(state));
        if !result.to_bool() {
            return false;
        }
        value.assign_move::<(), (), ()>(result.p());
        true
    }

    pub unsafe fn serialize(
        value: Ptr<unique_ptr<Value, default_delete<Value>>>,
        bytes: Ptr<vector<u8, allocator<u8>>>,
    ) {
        value.dyn_append_serialized(bytes);
    }
}

impl ProtocolTypeTraitsDictionaryValue {
    pub unsafe fn deserialize(
        state: Ptr<DeserializerState>,
        value: Ptr<unique_ptr<DictionaryValue, default_delete<DictionaryValue>>>,
    ) -> bool {
        rt::scoped!(unique_ptr<Value, default_delete<Value>>, res = unique_ptr::<Value, default_delete<Value>>::new());
        if !ProtocolTypeTraitsValue::deserialize(state, res.p()) {
            return false;
        }
        if !matches!(res.type_(), ValueType::TypeObject) {
            state.register_error(Error::BINDINGS_DICTIONARY_VALUE_EXPECTED);
            return false;
        }
        value.assign_move::<(), (), ()>(Ptr::to(
            &mut rt::scoped(DictionaryValue::cast_unique_ptr(unique_ptr::new_move(res.p()))).0,
        ));
        true
    }

    pub unsafe fn serialize(
        value: Ptr<unique_ptr<DictionaryValue, default_delete<DictionaryValue>>>,
        bytes: Ptr<vector<u8, allocator<u8>>>,
    ) {
        value.append_serialized(bytes);
    }
}

impl ProtocolTypeTraitsObject {
    pub unsafe fn deserialize(
        state: Ptr<DeserializerState>,
        value: Ptr<unique_ptr<Object, default_delete<Object>>>,
    ) -> bool {
        rt::scoped!(unique_ptr<DictionaryValue, default_delete<DictionaryValue>>, res = DictionaryValue::create());
        if ProtocolTypeTraitsDictionaryValue::deserialize(state, res.p()) {
            value.assign_move::<(), (), ()>(Ptr::to(&mut rt::scoped(make_unique_with_args_object(res.p())).0));
            return true;
        }
        false
    }

    pub unsafe fn serialize(
        value: Ptr<unique_ptr<Object, default_delete<Object>>>,
        bytes: Ptr<vector<u8, allocator<u8>>>,
    ) {
        value.append_serialized(bytes);
    }
}
