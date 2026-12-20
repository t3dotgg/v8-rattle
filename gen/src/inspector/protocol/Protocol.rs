// Copyright 2016 The Chromium Authors
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From gen/src/inspector/protocol/Protocol.cpp, gen/src/inspector/protocol/Protocol.h

use crate::lib::__memory::unique_ptr::{
    __Cr_default_delete_b7b17, __Cr_unique_ptr_3dab3, unique_ptr_BinaryValue, unique_ptr_DictionaryValue,
    unique_ptr_FundamentalValue, unique_ptr_ListValue, unique_ptr_Object, unique_ptr_StringValue, unique_ptr_Value,
};
use crate::lib::__utility::pair::pair;
use crate::lib::__vector::erase::erase_String16_4530;
use crate::lib::__vector::vector::{vector_ContainerState, vector_JsType, vector_String16, vector_unique_ptr_Value};
use crate::lib::span::__Cr_span_af3c9;
use crate::lib::unordered_map::{__Cr_op_eq_T_T_7a4cb, __Cr_op_eq_T_T_95895, unordered_map_String16_unique_ptr_Value};
use crate::src::copies::lib::__memory::unique_ptr::make_unique_Object_1baf;
use crate::src::copies::lib::__utility::pair::make_pair_String16_ref_Value_ptr;
use crate::src::inspector::string_16::String16;
use crate::src::inspector::string_util::{Binary, StringUtil};
use crate::third_party::inspector_protocol::crdtp::cbor::{
    CBORTokenizer, EncodeBinary, EncodeDouble, EncodeFalse, EncodeFromLatin1, EncodeFromUTF16,
    EncodeIndefiniteLengthArrayStart, EncodeIndefiniteLengthMapStart, EncodeInt32, EncodeNull, EncodeStop,
    EncodeString8, EncodeTrue, EnvelopeEncoder, ParseCBOR, cbor_token_tag,
};
use crate::third_party::inspector_protocol::crdtp::error_support::ErrorSupport;
use crate::third_party::inspector_protocol::crdtp::parser_handler::ParserHandler;
use crate::third_party::inspector_protocol::crdtp::protocol_core::DeserializerState;
use crate::third_party::inspector_protocol::crdtp::serializable::Serializable;
use crate::third_party::inspector_protocol::crdtp::status::{Status, error};

/// Uses the parsing events received from driver of |ParserHandler|
/// (e.g. cbor::ParseCBOR) into a protocol::Value instance.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ValueParserHandler {
    pub base: ParserHandler,
    /// |status_.ok()| is the default; if we receive an error event
    /// we keep the first one and stop modifying any other state.
    pub status_: Status,
    /// The root of the parsed protocol::Value tree.
    pub root_: unique_ptr_Value,
    pub stack_: vector_ContainerState,
    /// For maps, keys and values are alternating events, so we keep the
    /// key around and process it when the value arrives.
    pub key_is_pending_: bool,
    pub pending_key_: String16,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ValueParserHandler_vtable {
    pub destroy: unsafe fn(*mut ValueParserHandler),
    pub delete: unsafe fn(*mut ValueParserHandler),
    pub HandleMapBegin: unsafe fn(*mut ValueParserHandler),
    pub HandleMapEnd: unsafe fn(*mut ValueParserHandler),
    pub HandleArrayBegin: unsafe fn(*mut ValueParserHandler),
    pub HandleArrayEnd: unsafe fn(*mut ValueParserHandler),
    pub HandleString8: unsafe fn(*mut ValueParserHandler, __Cr_span_af3c9<u8, *const u8>),
    pub HandleString16: unsafe fn(*mut ValueParserHandler, __Cr_span_af3c9<u16, *const u16>),
    pub HandleBinary: unsafe fn(*mut ValueParserHandler, __Cr_span_af3c9<u8, *const u8>),
    pub HandleDouble: unsafe fn(*mut ValueParserHandler, f64),
    pub HandleInt32: unsafe fn(*mut ValueParserHandler, i32),
    pub HandleBool: unsafe fn(*mut ValueParserHandler, bool),
    pub HandleNull: unsafe fn(*mut ValueParserHandler),
    pub HandleError: unsafe fn(*mut ValueParserHandler, Status),
}

impl rt::Destroy for ValueParserHandler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ValueParserHandler) { ValueParserHandler::dtor(this) }
}

pub static ValueParserHandler_VTABLE: rt::Const<(rt::VTable<ValueParserHandler_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ValueParserHandler_vtable {
            destroy: ValueParserHandler::dtor,
            delete: |p0| unsafe {
                ValueParserHandler::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            HandleMapBegin: ValueParserHandler::HandleMapBegin,
            HandleMapEnd: ValueParserHandler::HandleMapEnd,
            HandleArrayBegin: ValueParserHandler::HandleArrayBegin,
            HandleArrayEnd: ValueParserHandler::HandleArrayEnd,
            HandleString8: ValueParserHandler::HandleString8,
            HandleString16: ValueParserHandler::HandleString16,
            HandleBinary: ValueParserHandler::HandleBinary,
            HandleDouble: ValueParserHandler::HandleDouble,
            HandleInt32: ValueParserHandler::HandleInt32,
            HandleBool: ValueParserHandler::HandleBool,
            HandleNull: ValueParserHandler::HandleNull,
            HandleError: ValueParserHandler::HandleError,
        },
    },));

impl ValueParserHandler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        *(this as *mut ParserHandler) = ParserHandler::new();
        (*this).base.vptr = &raw const ValueParserHandler_VTABLE.0.0.slots as *const rt::Table;
        (*this).status_ = Status::new();
        (*this).root_ = unique_ptr_Value::new_157();
        (*this).stack_ = vector_ContainerState::new();
        (*this).key_is_pending_ = false;
        String16::ctor(&raw mut (*this).pending_key_);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.vptr = &raw const ValueParserHandler_VTABLE.0.0.slots as *const rt::Table;
        String16::dtor(&raw mut (*this).pending_key_);
        vector_ContainerState::__Cr_dtor_6810b(&raw mut (*this).stack_);
        unique_ptr_Value::__Cr_dtor_4d067(&raw mut (*this).root_);
        ParserHandler::dtor(this as *mut ParserHandler);
    }

    /// Provides the parsed protocol::Value.
    #[inline]
    pub unsafe fn ReleaseRoot(this: *mut Self) -> unique_ptr_Value { unique_ptr_Value::new(&raw mut (*this).root_) }

    /// The first parsing error encountered; |status().ok()| is the default.
    #[inline]
    pub unsafe fn status(this: *const Self) -> Status { (*this).status_ }

    ///
    /// Implementation of  ParserHandler.
    ///
    #[inline]
    pub unsafe fn HandleMapBegin(this: *mut Self) {
        if !(*this).status_.ok() {
            return;
        }
        let mut dict = DictionaryValue::create();
        let _dict = rt::guard(&raw mut dict);
        let dict_ptr = dict.get();
        Self::AddValueToParent(this, unique_ptr_Value::__Cr_new_T_192_5224d::<DictionaryValue>(&raw mut dict));
        vector_ContainerState::emplace_back_DictionaryValue_ptr_ref(&raw mut (*this).stack_, dict_ptr);
    }

    #[inline]
    pub unsafe fn HandleMapEnd(this: *mut Self) {
        if !(*this).status_.ok() {
            return;
        }
        vector_ContainerState::__Cr_pop_back_a6347(&raw mut (*this).stack_);
    }

    #[inline]
    pub unsafe fn HandleArrayBegin(this: *mut Self) {
        if !(*this).status_.ok() {
            return;
        }
        let mut list = ListValue::create();
        let _list = rt::guard(&raw mut list);
        let list_ptr = list.get();
        Self::AddValueToParent(this, unique_ptr_Value::__Cr_new_T_192_5224d::<ListValue>(&raw mut list));
        vector_ContainerState::emplace_back_ListValue_ptr_ref(&raw mut (*this).stack_, list_ptr);
    }

    #[inline]
    pub unsafe fn HandleArrayEnd(this: *mut Self) {
        if !(*this).status_.ok() {
            return;
        }
        vector_ContainerState::__Cr_pop_back_a6347(&raw mut (*this).stack_);
    }

    #[inline]
    pub unsafe fn HandleString8(this: *mut Self, chars: __Cr_span_af3c9<u8, *const u8>) {
        {
            rt::temp!(t_1, String16);
            StringUtil::fromUTF8(t_1.p(), chars.data(), chars.size());
            Self::AddStringToParent(this, t_1.live());
        }
    }

    #[inline]
    pub unsafe fn HandleString16(this: *mut Self, chars: __Cr_span_af3c9<u16, *const u16>) {
        {
            rt::temp!(t_1, String16);
            StringUtil::fromUTF16LE(t_1.p(), chars.data(), chars.size());
            Self::AddStringToParent(this, t_1.live());
        }
    }

    #[inline]
    pub unsafe fn HandleBinary(this: *mut Self, bytes: __Cr_span_af3c9<u8, *const u8>) {
        Self::AddValueToParent(
            this,
            unique_ptr_Value::__Cr_new_T_192_5224d::<BinaryValue>(
                &mut rt::scoped(BinaryValue::create(rt::scoped(Binary::fromSpan(bytes)).0)).0,
            ),
        );
    }

    #[inline]
    pub unsafe fn HandleDouble(this: *mut Self, value: f64) {
        Self::AddValueToParent(
            this,
            unique_ptr_Value::__Cr_new_T_192_5224d::<FundamentalValue>(
                &mut rt::scoped(FundamentalValue::create(value)).0,
            ),
        );
    }

    #[inline]
    pub unsafe fn HandleInt32(this: *mut Self, value: i32) {
        Self::AddValueToParent(
            this,
            unique_ptr_Value::__Cr_new_T_192_5224d::<FundamentalValue>(
                &mut rt::scoped(FundamentalValue::create_i32(value)).0,
            ),
        );
    }

    #[inline]
    pub unsafe fn HandleBool(this: *mut Self, value: bool) {
        Self::AddValueToParent(
            this,
            unique_ptr_Value::__Cr_new_T_192_5224d::<FundamentalValue>(
                &mut rt::scoped(FundamentalValue::create_bool(value)).0,
            ),
        );
    }

    #[inline]
    pub unsafe fn HandleNull(this: *mut Self) { Self::AddValueToParent(this, Value::null()); }

    #[inline]
    pub unsafe fn HandleError(this: *mut Self, error: Status) { (*this).status_ = error; }

    ///
    /// Adding strings and values to the parent value.
    /// Strings are handled separately because they can be keys for
    /// dictionary values.
    ///
    #[inline]
    pub unsafe fn AddStringToParent(this: *mut Self, str_: *mut String16) {
        if !(*this).status_.ok() {
            return;
        }
        if !(*this).root_.to_bool() {
            unique_ptr_Value::__Cr_op_assign_T_213_c1d4b::<StringValue>(
                &raw mut (*this).root_,
                &mut rt::scoped(StringValue::create_String16_ref(str_)).0,
            );
        } else if (*vector_ContainerState::back(&raw mut (*this).stack_)).is_dict {
            // If we already have a pending key, then this is the value of the
            // key/value pair. Otherwise, it's the new pending key.
            if (*this).key_is_pending_ {
                DictionaryValue::setString(
                    (*vector_ContainerState::back(&raw mut (*this).stack_)).dict,
                    &raw const (*this).pending_key_,
                    str_,
                );
                (*this).key_is_pending_ = false;
            } else {
                String16::v8_inspector_op_assign_String16_ref_3cee2(&raw mut (*this).pending_key_, str_);
                (*this).key_is_pending_ = true;
            }
        } else {
            // Top of the stack is a list.
            ListValue::pushValue(
                *(*vector_ContainerState::back(&raw mut (*this).stack_)).list(),
                unique_ptr_Value::__Cr_new_T_192_5224d::<StringValue>(
                    &mut rt::scoped(StringValue::create_String16_ref(str_)).0,
                ),
            );
        }
    }

    #[inline]
    pub unsafe fn AddValueToParent(this: *mut Self, mut value: unique_ptr_Value) {
        let _value = rt::guard(&raw mut value);
        if !(*this).status_.ok() {
            return;
        }
        if !(*this).root_.to_bool() {
            unique_ptr_Value::op_assign_unique_ptr_Value_ref(&raw mut (*this).root_, &raw mut value);
        } else if (*vector_ContainerState::back(&raw mut (*this).stack_)).is_dict {
            DictionaryValue::setValue(
                (*vector_ContainerState::back(&raw mut (*this).stack_)).dict,
                &raw const (*this).pending_key_,
                unique_ptr_Value::new(&raw mut value),
            );
            (*this).key_is_pending_ = false;
        } else {
            // Top of the stack is a list.
            ListValue::pushValue(
                *(*vector_ContainerState::back(&raw mut (*this).stack_)).list(),
                unique_ptr_Value::new(&raw mut value),
            );
        }
    }
}

/// If root_ is a list or a dictionary, this stack keeps track of
/// the container we're currently parsing as well as its ancestors.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ValueParserHandler_ContainerState {
    pub is_dict: bool,
    pub dict: *mut DictionaryValue,
}

impl ValueParserHandler_ContainerState {
    #[inline(always)]
    pub unsafe fn list(&self) -> *mut *mut ListValue { (&raw const *self as *mut u8).add(8) as *mut *mut ListValue }
}

impl ValueParserHandler_ContainerState {
    #[inline]
    pub unsafe fn new_DictionaryValue_ptr(dict: *mut DictionaryValue) -> Self { Self { is_dict: true, dict } }

    #[inline]
    pub unsafe fn new(list: *mut ListValue) -> Self {
        let mut this = Self { is_dict: false, dict: std::ptr::null_mut::<DictionaryValue>() };
        *this.list() = list;
        this
    }
}

impl Value {
    pub unsafe fn parseBinary(data: *const u8, size: usize) -> unique_ptr_Value {
        rt::local!(handler, ValueParserHandler);
        ValueParserHandler::ctor(handler);
        let _handler = rt::guard(handler);
        ParseCBOR(
            __Cr_span_af3c9::<u8, *const u8>::__Cr_new_T_usize_439_c8865(data, size),
            handler as *mut ParserHandler,
        );
        // TODO(johannes): We have decent error info in handler.status(); provide
        // a richer interface that makes this available to client code.
        if ValueParserHandler::status(handler).ok() {
            return ValueParserHandler::ReleaseRoot(handler);
        }
        unique_ptr_Value::new_mutrtcvoid(std::ptr::null_mut::<rt::c_void>())
    }

    pub unsafe fn asBoolean(this: *const Self, p1: *mut bool) -> bool { false }

    pub unsafe fn asDouble(this: *const Self, p1: *mut f64) -> bool { false }

    pub unsafe fn asInteger(this: *const Self, p1: *mut i32) -> bool { false }

    pub unsafe fn asString(this: *const Self, p1: *mut String16) -> bool { false }

    pub unsafe fn asBinary(this: *const Self, p1: *mut Binary) -> bool { false }

    pub unsafe fn AppendSerialized(this: *const Self, bytes: *mut vector_JsType) {
        vector_JsType::__Cr_push_back_T_780bf(bytes, EncodeNull());
    }

    pub unsafe fn clone(this: *const Self) -> unique_ptr_Value { Self::null() }
}

impl FundamentalValue {
    pub unsafe fn asBoolean(this: *const Self, output: *mut bool) -> bool {
        if Value::type_(this as *const Value) != Value::TypeBoolean {
            return false;
        }
        *output = *(*this).m_boolValue();
        true
    }

    pub unsafe fn asDouble(this: *const Self, output: *mut f64) -> bool {
        if Value::type_(this as *const Value) == Value::TypeDouble {
            *output = (*this).m_doubleValue;
            return true;
        }
        if Value::type_(this as *const Value) == Value::TypeInteger {
            *output = *(*this).m_integerValue() as f64;
            return true;
        }
        false
    }

    pub unsafe fn asInteger(this: *const Self, output: *mut i32) -> bool {
        if Value::type_(this as *const Value) != Value::TypeInteger {
            return false;
        }
        *output = *(*this).m_integerValue();
        true
    }

    pub unsafe fn AppendSerialized(this: *const Self, bytes: *mut vector_JsType) {
        match Value::type_(this as *const Value) {
            Value::TypeDouble => {
                EncodeDouble((*this).m_doubleValue, bytes);
            }
            Value::TypeInteger => {
                EncodeInt32(*(*this).m_integerValue(), bytes);
            }
            Value::TypeBoolean => {
                vector_JsType::__Cr_push_back_T_780bf(
                    bytes,
                    if *(*this).m_boolValue() { EncodeTrue() } else { EncodeFalse() },
                );
            }
            _ => {}
        }
    }

    pub unsafe fn clone(this: *const Self) -> unique_ptr_Value {
        match Value::type_(this as *const Value) {
            Value::TypeDouble => {
                return unique_ptr_Value::__Cr_new_T_192_5224d::<Self>(
                    &mut rt::scoped(Self::create((*this).m_doubleValue)).0,
                );
            }
            Value::TypeInteger => {
                return unique_ptr_Value::__Cr_new_T_192_5224d::<Self>(
                    &mut rt::scoped(Self::create_i32(*(*this).m_integerValue())).0,
                );
            }
            Value::TypeBoolean => {
                return unique_ptr_Value::__Cr_new_T_192_5224d::<Self>(
                    &mut rt::scoped(Self::create_bool(*(*this).m_boolValue())).0,
                );
            }
            _ => {}
        }
        unique_ptr_Value::new_mutrtcvoid(std::ptr::null_mut::<rt::c_void>())
    }
}

impl StringValue {
    pub unsafe fn asString(this: *const Self, output: *mut String16) -> bool {
        String16::v8_inspector_op_assign_String16_ref_1bcf5(output, &raw const (*this).m_stringValue);
        true
    }
}

/// This routine distinguishes between the current encoding for a given
/// string |s|, and calls encoding routines that will
/// - Ensure that all ASCII strings end up being encoded as UTF8 in
///   the wire format - e.g., EncodeFromUTF16 will detect ASCII and
///   do the (trivial) transcode to STRING8 on the wire, but if it's
///   not ASCII it'll do STRING16.
/// - Select a format that's cheap to convert to. E.g., we don't
///   have LATIN1 on the wire, so we call EncodeFromLatin1 which
///   transcodes to UTF8 if needed.
pub unsafe fn EncodeString(s: *const String16, out: *mut vector_JsType) {
    if StringUtil::CharacterCount(s) == 0 {
        EncodeString8(__Cr_span_af3c9::<u8, *const u8>::__Cr_new_3936d(), out); // Empty string.
    } else if !StringUtil::CharactersLatin1(s).is_null() {
        EncodeFromLatin1(
            __Cr_span_af3c9::<u8, *const u8>::__Cr_new_T_usize_439_c8865(
                StringUtil::CharactersLatin1(s),
                StringUtil::CharacterCount(s),
            ),
            out,
        );
    } else if !StringUtil::CharactersUTF16(s).is_null() {
        EncodeFromUTF16(
            __Cr_span_af3c9::<u16, *const u16>::__Cr_new_T_usize_439_c8865(
                StringUtil::CharactersUTF16(s),
                StringUtil::CharacterCount(s),
            ),
            out,
        );
    } else if !StringUtil::CharactersUTF8(s).is_null() {
        EncodeString8(
            __Cr_span_af3c9::<u8, *const u8>::__Cr_new_T_usize_439_c8865(
                StringUtil::CharactersUTF8(s),
                StringUtil::CharacterCount(s),
            ),
            out,
        );
    }
}

impl StringValue {
    pub unsafe fn AppendSerialized(this: *const Self, bytes: *mut vector_JsType) {
        EncodeString(&raw const (*this).m_stringValue, bytes);
    }

    pub unsafe fn clone(this: *const Self) -> unique_ptr_Value {
        unique_ptr_Value::__Cr_new_T_192_5224d::<Self>(
            &mut rt::scoped(Self::create_String16_ref(&raw const (*this).m_stringValue)).0,
        )
    }
}

impl BinaryValue {
    pub unsafe fn asBinary(this: *const Self, output: *mut Binary) -> bool {
        Binary::protocol_op_assign_Binary_ref_8c139(output, (*this).m_binaryValue);
        true
    }

    pub unsafe fn AppendSerialized(this: *const Self, bytes: *mut vector_JsType) {
        EncodeBinary(
            __Cr_span_af3c9::<u8, *const u8>::__Cr_new_T_usize_439_c8865(
                (*this).m_binaryValue.data(),
                (*this).m_binaryValue.size(),
            ),
            bytes,
        );
    }

    pub unsafe fn clone(this: *const Self) -> unique_ptr_Value {
        unique_ptr_Value::__Cr_new_T_192_5224d::<Self>(&mut rt::scoped(Self::create((*this).m_binaryValue)).0)
    }
}

impl DictionaryValue {
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.base.vptr = &raw const DictionaryValue_VTABLE.0.0.slots as *const rt::Table;
        vector_String16::__Cr_dtor_2ee67(&raw mut (*this).m_order);
        unordered_map_String16_unique_ptr_Value::__Cr_dtor_1493f(&raw mut (*this).m_data);
        Value::dtor(this as *mut Value);
    }

    pub unsafe fn setBoolean(this: *mut Self, name: *const String16, value: bool) {
        Self::setValue(
            this,
            name,
            unique_ptr_Value::__Cr_new_T_192_5224d::<FundamentalValue>(
                &mut rt::scoped(FundamentalValue::create_bool(value)).0,
            ),
        );
    }

    pub unsafe fn setInteger(this: *mut Self, name: *const String16, value: i32) {
        Self::setValue(
            this,
            name,
            unique_ptr_Value::__Cr_new_T_192_5224d::<FundamentalValue>(
                &mut rt::scoped(FundamentalValue::create_i32(value)).0,
            ),
        );
    }

    pub unsafe fn setDouble(this: *mut Self, name: *const String16, value: f64) {
        Self::setValue(
            this,
            name,
            unique_ptr_Value::__Cr_new_T_192_5224d::<FundamentalValue>(
                &mut rt::scoped(FundamentalValue::create(value)).0,
            ),
        );
    }

    pub unsafe fn setString(this: *mut Self, name: *const String16, value: *const String16) {
        Self::setValue(
            this,
            name,
            unique_ptr_Value::__Cr_new_T_192_5224d::<StringValue>(
                &mut rt::scoped(StringValue::create_String16_ref(value)).0,
            ),
        );
    }

    pub unsafe fn setValue(this: *mut Self, name: *const String16, mut value: unique_ptr_Value) {
        let _value = rt::guard(&raw mut value);
        Self::set_Value(this, name, &raw mut value);
    }

    pub unsafe fn setObject(this: *mut Self, name: *const String16, mut value: unique_ptr_DictionaryValue) {
        let _value = rt::guard(&raw mut value);
        Self::set::<Self>(this, name, &raw mut value);
    }

    pub unsafe fn setArray(this: *mut Self, name: *const String16, mut value: unique_ptr_ListValue) {
        let _value = rt::guard(&raw mut value);
        Self::set::<ListValue>(this, name, &raw mut value);
    }

    pub unsafe fn getBoolean(this: *const Self, name: *const String16, output: *mut bool) -> bool {
        let value = Self::get(this, name);
        if value.is_null() {
            return false;
        }
        ((**(value as *const *const Value_vtable)).asBoolean)(value, output)
    }

    pub unsafe fn getInteger(this: *const Self, name: *const String16, output: *mut i32) -> bool {
        let value = Self::get(this, name);
        if value.is_null() {
            return false;
        }
        ((**(value as *const *const Value_vtable)).asInteger)(value, output)
    }

    pub unsafe fn getDouble(this: *const Self, name: *const String16, output: *mut f64) -> bool {
        let value = Self::get(this, name);
        if value.is_null() {
            return false;
        }
        ((**(value as *const *const Value_vtable)).asDouble)(value, output)
    }

    pub unsafe fn getString(this: *const Self, name: *const String16, output: *mut String16) -> bool {
        let value = Self::get(this, name);
        if value.is_null() {
            return false;
        }
        ((**(value as *const *const Value_vtable)).asString)(value, output)
    }

    pub unsafe fn getObject(this: *const Self, name: *const String16) -> *mut Self { Self::cast(Self::get(this, name)) }

    pub unsafe fn getArray(this: *const Self, name: *const String16) -> *mut ListValue {
        ListValue::cast(Self::get(this, name))
    }

    pub unsafe fn get(this: *const Self, name: *const String16) -> *mut Value {
        let it = unordered_map_String16_unique_ptr_Value::find_String16_ref_const(&raw const (*this).m_data, name);
        if __Cr_op_eq_T_T_7a4cb::<String16, unique_ptr_Value>(
            it,
            unordered_map_String16_unique_ptr_Value::end_const(&raw const (*this).m_data),
        ) {
            return std::ptr::null_mut::<Value>();
        }
        (*it.op_arrow()).second.get()
    }

    pub unsafe fn at(ret: *mut pair<String16, *mut Value>, this: *const Self, index: usize) {
        rt::local!(key, String16);
        String16::v8_inspector_ctor_String16_ref_58ce5(
            key,
            vector_String16::op_index_const(&raw const (*this).m_order, index),
        );
        let _key = rt::guard(key);
        make_pair_String16_ref_Value_ptr(
            ret,
            key,
            &mut (*unordered_map_String16_unique_ptr_Value::find_String16_ref_const(&raw const (*this).m_data, key)
                .op_arrow())
            .second
            .get(),
        );
    }

    pub unsafe fn booleanProperty(this: *const Self, name: *const String16, defaultValue: bool) -> bool {
        let mut result = defaultValue;
        Self::getBoolean(this, name, &raw mut result);
        result
    }

    pub unsafe fn integerProperty(this: *const Self, name: *const String16, defaultValue: i32) -> i32 {
        let mut result = defaultValue;
        Self::getInteger(this, name, &raw mut result);
        result
    }

    pub unsafe fn doubleProperty(this: *const Self, name: *const String16, defaultValue: f64) -> f64 {
        let mut result = defaultValue;
        Self::getDouble(this, name, &raw mut result);
        result
    }

    pub unsafe fn remove(this: *mut Self, name: *const String16) {
        unordered_map_String16_unique_ptr_Value::erase_String16_ref(&raw mut (*this).m_data, name);
        erase_String16_4530(&raw mut (*this).m_order, name);
    }

    pub unsafe fn AppendSerialized(this: *const Self, bytes: *mut vector_JsType) {
        let mut encoder = EnvelopeEncoder::new();
        EnvelopeEncoder::EncodeStart(&raw mut encoder, bytes);
        vector_JsType::__Cr_push_back_T_780bf(bytes, EncodeIndefiniteLengthMapStart());
        let mut i: usize = 0;
        while i < vector_String16::size(&raw const (*this).m_order) {
            let key = vector_String16::op_index_const(&raw const (*this).m_order, i);
            let value =
                unordered_map_String16_unique_ptr_Value::find_String16_ref_const(&raw const (*this).m_data, key);
            EncodeString(key, bytes);
            let this_1 = (*value.op_arrow()).second.op_arrow() as *const Value;
            ((**(this_1 as *const *const Value_vtable)).AppendSerialized)(this_1, bytes);
            i = i.wrapping_add(1);
        }
        vector_JsType::__Cr_push_back_T_780bf(bytes, EncodeStop());
        EnvelopeEncoder::EncodeStop(&raw mut encoder, bytes);
    }

    pub unsafe fn clone(this: *const Self) -> unique_ptr_Value {
        let mut result = Self::create();
        let _result = rt::guard(&raw mut result);
        let mut i: usize = 0;
        while i < vector_String16::size(&raw const (*this).m_order) {
            {
                rt::local!(key, String16);
                String16::v8_inspector_ctor_String16_ref_58ce5(
                    key,
                    vector_String16::op_index_const(&raw const (*this).m_order, i),
                );
                let _key = rt::guard(key);
                let value =
                    unordered_map_String16_unique_ptr_Value::find_String16_ref_const(&raw const (*this).m_data, key);
                Self::setValue(result.op_arrow(), key, {
                    let this_1 = (*value.op_arrow()).second.op_arrow() as *const Value;
                    ((**(this_1 as *const *const Value_vtable)).clone)(this_1)
                });
            }
            i = i.wrapping_add(1);
        }
        unique_ptr_Value::__Cr_new_T_192_5224d::<Self>(&raw mut result)
    }

    pub unsafe fn ctor(this: *mut Self) {
        *(this as *mut Value) = Value::new_ValueType(Value::TypeObject);
        (*this).base.base.vptr = &raw const DictionaryValue_VTABLE.0.0.slots as *const rt::Table;
        (*this).m_data = unordered_map_String16_unique_ptr_Value::new();
        (*this).m_order = vector_String16::new();
    }
}

impl ListValue {
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.base.vptr = &raw const ListValue_VTABLE.0.0.slots as *const rt::Table;
        vector_unique_ptr_Value::__Cr_dtor_85673(&raw mut (*this).m_data);
        Value::dtor(this as *mut Value);
    }

    pub unsafe fn AppendSerialized(this: *const Self, bytes: *mut vector_JsType) {
        let mut encoder = EnvelopeEncoder::new();
        EnvelopeEncoder::EncodeStart(&raw mut encoder, bytes);
        vector_JsType::__Cr_push_back_T_780bf(bytes, EncodeIndefiniteLengthArrayStart());
        let mut i: usize = 0;
        while i < vector_unique_ptr_Value::size(&raw const (*this).m_data) {
            let this_1 =
                (*vector_unique_ptr_Value::op_index_const(&raw const (*this).m_data, i)).op_arrow() as *const Value;
            ((**(this_1 as *const *const Value_vtable)).AppendSerialized)(this_1, bytes);
            i = i.wrapping_add(1);
        }
        vector_JsType::__Cr_push_back_T_780bf(bytes, EncodeStop());
        EnvelopeEncoder::EncodeStop(&raw mut encoder, bytes);
    }

    pub unsafe fn clone(this: *const Self) -> unique_ptr_Value {
        let mut result = Self::create();
        let _result = rt::guard(&raw mut result);
        for value in rt::each(
            vector_unique_ptr_Value::begin_const(&raw const (*this).m_data).__i_,
            vector_unique_ptr_Value::end_const(&raw const (*this).m_data).__i_,
        ) {
            Self::pushValue(result.op_arrow(), {
                let this_1 = (*value).op_arrow() as *const Value;
                ((**(this_1 as *const *const Value_vtable)).clone)(this_1)
            });
        }
        unique_ptr_Value::__Cr_new_T_192_5224d::<Self>(&raw mut result)
    }

    pub unsafe fn ctor(this: *mut Self) {
        *(this as *mut Value) = Value::new_ValueType(Value::TypeArray);
        (*this).base.base.vptr = &raw const ListValue_VTABLE.0.0.slots as *const rt::Table;
        (*this).m_data = vector_unique_ptr_Value::new();
    }

    pub unsafe fn pushValue(this: *mut Self, mut value: unique_ptr_Value) {
        let _value = rt::guard(&raw mut value);
        vector_unique_ptr_Value::__Cr_push_back_T_73067(&raw mut (*this).m_data, &raw mut value);
    }

    pub unsafe fn at(this: *mut Self, index: usize) -> *mut Value {
        (*vector_unique_ptr_Value::op_index(&raw mut (*this).m_data, index)).get()
    }
}

impl Object {
    // This file is generated by Object_cpp.template.

    // Copyright 2016 The Chromium Authors
    // Use of this source code is governed by a BSD-style license that can be
    // found in the LICENSE file.

    // #include "Object.h"

    pub unsafe fn fromValue(value: *mut Value, errors: *mut ErrorSupport) -> unique_ptr_Object {
        let mut dictionary = DictionaryValue::cast(value);
        if dictionary.is_null() {
            ErrorSupport::AddError(errors, c"object expected".as_ptr());
            return unique_ptr_Object::new_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
        }
        dictionary =
            unique_ptr_Value::release(&mut rt::scoped(DictionaryValue::clone(dictionary)).0) as *mut DictionaryValue;
        let p_1 = rt::operator_new(size_of::<Self>()) as *mut Self;
        Self::ctor(p_1, unique_ptr_DictionaryValue::new_165(dictionary));
        unique_ptr_Object::new_165(p_1)
    }

    /// Implements Serializable.
    pub unsafe fn AppendSerialized(this: *const Self, out: *mut vector_JsType) {
        let this_1 = (*this).m_object.op_arrow() as *const DictionaryValue;
        DictionaryValue::AppendSerialized(this_1, out);
    }

    pub unsafe fn toValue(this: *const Self) -> unique_ptr_DictionaryValue {
        let this_1 = (*this).m_object.op_arrow() as *const DictionaryValue;
        DictionaryValue::cast_unique_ptr_Value(DictionaryValue::clone(this_1))
    }

    pub unsafe fn clone(this: *const Self) -> unique_ptr_Object {
        let p_1 = rt::operator_new(size_of::<Self>()) as *mut Self;
        let this_2 = (*this).m_object.op_arrow() as *const DictionaryValue;
        Self::ctor(p_1, DictionaryValue::cast_unique_ptr_Value(DictionaryValue::clone(this_2)));
        unique_ptr_Object::new_165(p_1)
    }

    pub unsafe fn ctor(this: *mut Self, mut object: unique_ptr_DictionaryValue) {
        let _object = rt::guard(&raw mut object);
        *(this as *mut Serializable) = Serializable::new();
        (*this).base.vptr = &raw const Object_VTABLE.0.0.slots as *const rt::Table;
        (*this).m_object = unique_ptr_DictionaryValue::new(&raw mut object);
    }

    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.vptr = &raw const Object_VTABLE.0.0.slots as *const rt::Table;
        unique_ptr_DictionaryValue::__Cr_dtor_711f2(&raw mut (*this).m_object);
        Serializable::dtor(this as *mut Serializable);
    }
}

// using v8_inspector::protocol::EncodeString;

pub unsafe fn ReadValue(state: *mut DeserializerState) -> unique_ptr_Value {
    let tokenizer = DeserializerState::tokenizer(state);
    match CBORTokenizer::TokenTag(tokenizer) {
        cbor_token_tag::TRUE_VALUE => unique_ptr_Value::__Cr_new_T_192_5224d::<FundamentalValue>(
            &mut rt::scoped(FundamentalValue::create_bool(true)).0,
        ),
        cbor_token_tag::FALSE_VALUE => unique_ptr_Value::__Cr_new_T_192_5224d::<FundamentalValue>(
            &mut rt::scoped(FundamentalValue::create_bool(false)).0,
        ),
        cbor_token_tag::NULL_VALUE => Value::null(),
        cbor_token_tag::INT32 => unique_ptr_Value::__Cr_new_T_192_5224d::<FundamentalValue>(
            &mut rt::scoped(FundamentalValue::create_i32(CBORTokenizer::GetInt32(tokenizer))).0,
        ),
        cbor_token_tag::DOUBLE => unique_ptr_Value::__Cr_new_T_192_5224d::<FundamentalValue>(
            &mut rt::scoped(FundamentalValue::create(CBORTokenizer::GetDouble(tokenizer))).0,
        ),
        cbor_token_tag::STRING8 => {
            let str_ = CBORTokenizer::GetString8(tokenizer);
            {
                rt::temp!(t_1, String16);
                rt::temp!(t_2, unique_ptr_StringValue);
                StringUtil::fromUTF8(t_1.p(), str_.data(), str_.size());
                *t_2.p() = StringValue::create_String16_ref(t_1.live());
                unique_ptr_Value::__Cr_new_T_192_5224d::<StringValue>(t_2.live())
            }
        }
        cbor_token_tag::STRING16 => {
            let str_ = CBORTokenizer::GetString16WireRep(tokenizer);
            {
                rt::temp!(t_3, String16);
                rt::temp!(t_4, unique_ptr_StringValue);
                StringUtil::fromUTF16LE(t_3.p(), str_.data() as *const u16, str_.size() / 2);
                *t_4.p() = StringValue::create_String16_ref(t_3.live());
                unique_ptr_Value::__Cr_new_T_192_5224d::<StringValue>(t_4.live())
            }
        }
        cbor_token_tag::ENVELOPE => {
            let env = CBORTokenizer::GetEnvelope(tokenizer);
            Value::parseBinary(env.data(), env.size())
        }
        // Intentionally not supported.
        // Should not be encountered outside of envelope.
        _ => {
            DeserializerState::RegisterError(state, error::CBOR_UNSUPPORTED_VALUE);
            unique_ptr_Value::new_mutrtcvoid(std::ptr::null_mut::<rt::c_void>())
        }
    }
}

impl ProtocolTypeTraits_unique_ptr_Value {
    pub unsafe fn Deserialize(state: *mut DeserializerState, value: *mut unique_ptr_Value) -> bool {
        let mut result = ReadValue(state);
        let _result = rt::guard(&raw mut result);
        if !result.to_bool() {
            return false;
        }
        unique_ptr_Value::op_assign_unique_ptr_Value_ref(value, &raw mut result);
        true
    }

    pub unsafe fn Serialize(value: *const unique_ptr_Value, bytes: *mut vector_JsType) {
        let this_1 = (*value).op_arrow() as *const Value;
        ((**(this_1 as *const *const Value_vtable)).AppendSerialized)(this_1, bytes);
    }
}

impl ProtocolTypeTraits_unique_ptr_DictionaryValue {
    pub unsafe fn Deserialize(state: *mut DeserializerState, value: *mut unique_ptr_DictionaryValue) -> bool {
        let mut res = unique_ptr_Value::new_157();
        let _res = rt::guard(&raw mut res);
        if !ProtocolTypeTraits_unique_ptr_Value::Deserialize(state, &raw mut res) {
            return false;
        }
        if Value::type_(res.op_arrow()) != Value::TypeObject {
            DeserializerState::RegisterError(state, error::BINDINGS_DICTIONARY_VALUE_EXPECTED);
            return false;
        }
        unique_ptr_DictionaryValue::op_assign_unique_ptr_DictionaryValue_ref(
            value,
            &mut rt::scoped(DictionaryValue::cast_unique_ptr_Value(unique_ptr_Value::new(&raw mut res))).0,
        );
        true
    }

    pub unsafe fn Serialize(value: *const unique_ptr_DictionaryValue, bytes: *mut vector_JsType) {
        let this_1 = (*value).op_arrow() as *const DictionaryValue;
        DictionaryValue::AppendSerialized(this_1, bytes);
    }
}

impl ProtocolTypeTraits_unique_ptr_Object {
    pub unsafe fn Deserialize(state: *mut DeserializerState, value: *mut unique_ptr_Object) -> bool {
        let mut res = DictionaryValue::create();
        let _res = rt::guard(&raw mut res);
        if ProtocolTypeTraits_unique_ptr_DictionaryValue::Deserialize(state, &raw mut res) {
            unique_ptr_Object::op_assign_unique_ptr_Object_ref(
                value,
                &mut rt::scoped(make_unique_Object_1baf(&raw mut res)).0,
            );
            return true;
        }
        false
    }

    pub unsafe fn Serialize(value: *const unique_ptr_Object, bytes: *mut vector_JsType) {
        let this_1 = (*value).op_arrow() as *const Object;
        Object::AppendSerialized(this_1, bytes);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Value_vtable {
    pub AppendSerialized: unsafe fn(*const Value, *mut vector_JsType),
    pub destroy: unsafe fn(*mut Value),
    pub delete: unsafe fn(*mut Value),
    pub asBoolean: unsafe fn(*const Value, *mut bool) -> bool,
    pub asDouble: unsafe fn(*const Value, *mut f64) -> bool,
    pub asInteger: unsafe fn(*const Value, *mut i32) -> bool,
    pub asString: unsafe fn(*const Value, *mut String16) -> bool,
    pub asBinary: unsafe fn(*const Value, *mut Binary) -> bool,
    pub clone: unsafe fn(*const Value) -> unique_ptr_Value,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Value {
    pub base: Serializable,
    pub m_type: Value_ValueType,
}

pub static Value_VTABLE: rt::Const<(rt::VTable<Value_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: Value_vtable {
        AppendSerialized: Value::AppendSerialized,
        destroy: Value::dtor,
        delete: |p0| unsafe {
            Value::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        asBoolean: Value::asBoolean,
        asDouble: Value::asDouble,
        asInteger: Value::asInteger,
        asString: Value::asString,
        asBinary: Value::asBinary,
        clone: Value::clone,
    },
},));

impl Value {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Serializable::dtor(this as *mut Serializable); }

    #[inline]
    pub unsafe fn null() -> unique_ptr_Value {
        unique_ptr_Value::new_165(rt::new_at(rt::operator_new(size_of::<Self>()) as *mut Self, Self::new()))
    }
}

pub type Value_ValueType = u32;
impl Value {
    pub const TypeNull: Value_ValueType = 0;
    pub const TypeBoolean: Value_ValueType = 1;
    pub const TypeInteger: Value_ValueType = 2;
    pub const TypeDouble: Value_ValueType = 3;
    pub const TypeString: Value_ValueType = 4;
    pub const TypeBinary: Value_ValueType = 5;
    pub const TypeObject: Value_ValueType = 6;
    pub const TypeArray: Value_ValueType = 7;
    pub const TypeImported: Value_ValueType = 8;

    #[inline]
    pub unsafe fn type_(this: *const Self) -> Value_ValueType { (*this).m_type }

    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: Serializable::new(), m_type: Self::TypeNull };
        this.base.vptr = &raw const Value_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn new_ValueType(type_: Value_ValueType) -> Self {
        let mut this = Self { base: Serializable::new(), m_type: type_ };
        this.base.vptr = &raw const Value_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FundamentalValue_vtable {
    pub AppendSerialized: unsafe fn(*const FundamentalValue, *mut vector_JsType),
    pub destroy: unsafe fn(*mut FundamentalValue),
    pub delete: unsafe fn(*mut FundamentalValue),
    pub asBoolean: unsafe fn(*const FundamentalValue, *mut bool) -> bool,
    pub asDouble: unsafe fn(*const FundamentalValue, *mut f64) -> bool,
    pub asInteger: unsafe fn(*const FundamentalValue, *mut i32) -> bool,
    pub asString: unsafe fn(*const FundamentalValue, *mut String16) -> bool,
    pub asBinary: unsafe fn(*const FundamentalValue, *mut Binary) -> bool,
    pub clone: unsafe fn(*const FundamentalValue) -> unique_ptr_Value,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FundamentalValue {
    pub base: Value,
    pub m_doubleValue: f64,
}

impl FundamentalValue {
    #[inline(always)]
    pub unsafe fn m_boolValue(&self) -> *mut bool { (&raw const *self as *mut u8).add(16) as *mut bool }

    #[inline(always)]
    pub unsafe fn m_integerValue(&self) -> *mut i32 { (&raw const *self as *mut u8).add(16) as *mut i32 }
}

pub static FundamentalValue_VTABLE: rt::Const<(rt::VTable<FundamentalValue_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FundamentalValue_vtable {
        AppendSerialized: FundamentalValue::AppendSerialized,
        destroy: FundamentalValue::dtor,
        delete: |p0| unsafe {
            FundamentalValue::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        asBoolean: FundamentalValue::asBoolean,
        asDouble: FundamentalValue::asDouble,
        asInteger: FundamentalValue::asInteger,
        asString: |p0, p1| unsafe { Value::asString(p0 as *const Value, p1) },
        asBinary: |p0, p1| unsafe { Value::asBinary(p0 as *const Value, p1) },
        clone: FundamentalValue::clone,
    },
},));

impl FundamentalValue {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Value::dtor(this as *mut Value); }

    #[inline]
    pub unsafe fn create_bool(value: bool) -> unique_ptr_FundamentalValue {
        unique_ptr_FundamentalValue::new_165(rt::new_at(
            rt::operator_new(size_of::<Self>()) as *mut Self,
            Self::new_bool(value),
        ))
    }

    #[inline]
    pub unsafe fn create_i32(value: i32) -> unique_ptr_FundamentalValue {
        unique_ptr_FundamentalValue::new_165(rt::new_at(
            rt::operator_new(size_of::<Self>()) as *mut Self,
            Self::new_i32(value),
        ))
    }

    #[inline]
    pub unsafe fn create(value: f64) -> unique_ptr_FundamentalValue {
        unique_ptr_FundamentalValue::new_165(rt::new_at(
            rt::operator_new(size_of::<Self>()) as *mut Self,
            Self::new(value),
        ))
    }

    #[inline]
    pub unsafe fn new_bool(value: bool) -> Self {
        let mut this = Self { base: Value::new_ValueType(Value::TypeBoolean), m_doubleValue: 0.0 };
        this.base.base.vptr = &raw const FundamentalValue_VTABLE.0.0.slots as *const rt::Table;
        *this.m_boolValue() = value;
        this
    }

    #[inline]
    pub unsafe fn new_i32(value: i32) -> Self {
        let mut this = Self { base: Value::new_ValueType(Value::TypeInteger), m_doubleValue: 0.0 };
        this.base.base.vptr = &raw const FundamentalValue_VTABLE.0.0.slots as *const rt::Table;
        *this.m_integerValue() = value;
        this
    }

    #[inline]
    pub unsafe fn new(value: f64) -> Self {
        let mut this = Self { base: Value::new_ValueType(Value::TypeDouble), m_doubleValue: value };
        this.base.base.vptr = &raw const FundamentalValue_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringValue_vtable {
    pub AppendSerialized: unsafe fn(*const StringValue, *mut vector_JsType),
    pub destroy: unsafe fn(*mut StringValue),
    pub delete: unsafe fn(*mut StringValue),
    pub asBoolean: unsafe fn(*const StringValue, *mut bool) -> bool,
    pub asDouble: unsafe fn(*const StringValue, *mut f64) -> bool,
    pub asInteger: unsafe fn(*const StringValue, *mut i32) -> bool,
    pub asString: unsafe fn(*const StringValue, *mut String16) -> bool,
    pub asBinary: unsafe fn(*const StringValue, *mut Binary) -> bool,
    pub clone: unsafe fn(*const StringValue) -> unique_ptr_Value,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringValue {
    pub base: Value,
    pub m_stringValue: String16,
}

pub static StringValue_VTABLE: rt::Const<(rt::VTable<StringValue_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StringValue_vtable {
        AppendSerialized: StringValue::AppendSerialized,
        destroy: StringValue::dtor,
        delete: |p0| unsafe {
            StringValue::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        asBoolean: |p0, p1| unsafe { Value::asBoolean(p0 as *const Value, p1) },
        asDouble: |p0, p1| unsafe { Value::asDouble(p0 as *const Value, p1) },
        asInteger: |p0, p1| unsafe { Value::asInteger(p0 as *const Value, p1) },
        asString: StringValue::asString,
        asBinary: |p0, p1| unsafe { Value::asBinary(p0 as *const Value, p1) },
        clone: StringValue::clone,
    },
},));

impl StringValue {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.base.vptr = &raw const StringValue_VTABLE.0.0.slots as *const rt::Table;
        String16::dtor(&raw mut (*this).m_stringValue);
        Value::dtor(this as *mut Value);
    }

    #[inline]
    pub unsafe fn create_String16_ref(value: *const String16) -> unique_ptr_StringValue {
        let p_1 = rt::operator_new(size_of::<Self>()) as *mut Self;
        Self::ctor_String16_ref(p_1, value);
        unique_ptr_StringValue::new_165(p_1)
    }

    #[inline]
    pub unsafe fn create(value: *const i8) -> unique_ptr_StringValue {
        let p_1 = rt::operator_new(size_of::<Self>()) as *mut Self;
        Self::ctor(p_1, value);
        unique_ptr_StringValue::new_165(p_1)
    }

    #[inline]
    pub unsafe fn ctor_String16_ref(this: *mut Self, value: *const String16) {
        *(this as *mut Value) = Value::new_ValueType(Value::TypeString);
        (*this).base.base.vptr = &raw const StringValue_VTABLE.0.0.slots as *const rt::Table;
        String16::v8_inspector_ctor_String16_ref_58ce5(&raw mut (*this).m_stringValue, value);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, value: *const i8) {
        *(this as *mut Value) = Value::new_ValueType(Value::TypeString);
        (*this).base.base.vptr = &raw const StringValue_VTABLE.0.0.slots as *const rt::Table;
        String16::ctor_i8_ptr(&raw mut (*this).m_stringValue, value);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BinaryValue_vtable {
    pub AppendSerialized: unsafe fn(*const BinaryValue, *mut vector_JsType),
    pub destroy: unsafe fn(*mut BinaryValue),
    pub delete: unsafe fn(*mut BinaryValue),
    pub asBoolean: unsafe fn(*const BinaryValue, *mut bool) -> bool,
    pub asDouble: unsafe fn(*const BinaryValue, *mut f64) -> bool,
    pub asInteger: unsafe fn(*const BinaryValue, *mut i32) -> bool,
    pub asString: unsafe fn(*const BinaryValue, *mut String16) -> bool,
    pub asBinary: unsafe fn(*const BinaryValue, *mut Binary) -> bool,
    pub clone: unsafe fn(*const BinaryValue) -> unique_ptr_Value,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BinaryValue {
    pub base: Value,
    pub m_binaryValue: Binary,
}

pub static BinaryValue_VTABLE: rt::Const<(rt::VTable<BinaryValue_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BinaryValue_vtable {
        AppendSerialized: BinaryValue::AppendSerialized,
        destroy: BinaryValue::dtor,
        delete: |p0| unsafe {
            BinaryValue::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        asBoolean: |p0, p1| unsafe { Value::asBoolean(p0 as *const Value, p1) },
        asDouble: |p0, p1| unsafe { Value::asDouble(p0 as *const Value, p1) },
        asInteger: |p0, p1| unsafe { Value::asInteger(p0 as *const Value, p1) },
        asString: |p0, p1| unsafe { Value::asString(p0 as *const Value, p1) },
        asBinary: BinaryValue::asBinary,
        clone: BinaryValue::clone,
    },
},));

impl BinaryValue {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.base.vptr = &raw const BinaryValue_VTABLE.0.0.slots as *const rt::Table;
        Binary::dtor(&raw mut (*this).m_binaryValue);
        Value::dtor(this as *mut Value);
    }

    #[inline]
    pub unsafe fn create(value: Binary) -> unique_ptr_BinaryValue {
        unique_ptr_BinaryValue::new_165(rt::new_at(rt::operator_new(size_of::<Self>()) as *mut Self, Self::new(value)))
    }

    #[inline]
    pub unsafe fn new(value: Binary) -> Self {
        let mut this = Self {
            base: Value::new_ValueType(Value::TypeBinary),
            m_binaryValue: Binary::protocol_new_Binary_ref_3134e(value),
        };
        this.base.base.vptr = &raw const BinaryValue_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DictionaryValue_vtable {
    pub AppendSerialized: unsafe fn(*const DictionaryValue, *mut vector_JsType),
    pub destroy: unsafe fn(*mut DictionaryValue),
    pub delete: unsafe fn(*mut DictionaryValue),
    pub asBoolean: unsafe fn(*const DictionaryValue, *mut bool) -> bool,
    pub asDouble: unsafe fn(*const DictionaryValue, *mut f64) -> bool,
    pub asInteger: unsafe fn(*const DictionaryValue, *mut i32) -> bool,
    pub asString: unsafe fn(*const DictionaryValue, *mut String16) -> bool,
    pub asBinary: unsafe fn(*const DictionaryValue, *mut Binary) -> bool,
    pub clone: unsafe fn(*const DictionaryValue) -> unique_ptr_Value,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DictionaryValue {
    pub base: Value,
    pub m_data: unordered_map_String16_unique_ptr_Value,
    pub m_order: vector_String16,
}

pub static DictionaryValue_VTABLE: rt::Const<(rt::VTable<DictionaryValue_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DictionaryValue_vtable {
        AppendSerialized: DictionaryValue::AppendSerialized,
        destroy: DictionaryValue::dtor,
        delete: |p0| unsafe {
            DictionaryValue::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        asBoolean: |p0, p1| unsafe { Value::asBoolean(p0 as *const Value, p1) },
        asDouble: |p0, p1| unsafe { Value::asDouble(p0 as *const Value, p1) },
        asInteger: |p0, p1| unsafe { Value::asInteger(p0 as *const Value, p1) },
        asString: |p0, p1| unsafe { Value::asString(p0 as *const Value, p1) },
        asBinary: |p0, p1| unsafe { Value::asBinary(p0 as *const Value, p1) },
        clone: DictionaryValue::clone,
    },
},));

impl DictionaryValue {
    #[inline]
    pub unsafe fn create() -> unique_ptr_DictionaryValue {
        let p_1 = rt::operator_new(size_of::<Self>()) as *mut Self;
        Self::ctor(p_1);
        unique_ptr_DictionaryValue::new_165(p_1)
    }

    #[inline]
    pub unsafe fn cast(value: *mut Value) -> *mut Self {
        if value.is_null() || Value::type_(value) != Value::TypeObject {
            return std::ptr::null_mut::<Self>();
        }
        value as *mut Self
    }

    #[inline]
    pub unsafe fn cast_unique_ptr_Value(mut value: unique_ptr_Value) -> unique_ptr_DictionaryValue {
        let _value = rt::guard(&raw mut value);
        let dictionaryValue = Self::cast(value.get());
        if !dictionaryValue.is_null() {
            unique_ptr_Value::release(&raw mut value);
        }
        unique_ptr_DictionaryValue::new_165(dictionaryValue)
    }

    #[inline]
    pub unsafe fn size(this: *const Self) -> usize {
        unordered_map_String16_unique_ptr_Value::size(&raw const (*this).m_data)
    }

    #[inline]
    pub unsafe fn set<T: Copy>(
        this: *mut Self,
        key: *const String16,
        value: *mut __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>,
    ) {
        let isNew = __Cr_op_eq_T_T_95895::<String16, unique_ptr_Value>(
            unordered_map_String16_unique_ptr_Value::find_String16_ref(&raw mut (*this).m_data, key),
            unordered_map_String16_unique_ptr_Value::end(&raw mut (*this).m_data),
        );
        unique_ptr_Value::__Cr_op_assign_T_213_c1d4b::<T>(
            unordered_map_String16_unique_ptr_Value::__Cr_op_index_String16_ref_6bd89(&raw mut (*this).m_data, key),
            value,
        );
        if isNew {
            vector_String16::__Cr_push_back_String16_ref_5dfd9(&raw mut (*this).m_order, key);
        }
    }

    #[inline]
    pub unsafe fn set_Value(this: *mut Self, key: *const String16, value: *mut unique_ptr_Value) {
        let isNew = __Cr_op_eq_T_T_95895::<String16, unique_ptr_Value>(
            unordered_map_String16_unique_ptr_Value::find_String16_ref(&raw mut (*this).m_data, key),
            unordered_map_String16_unique_ptr_Value::end(&raw mut (*this).m_data),
        );
        unique_ptr_Value::op_assign_unique_ptr_Value_ref(
            unordered_map_String16_unique_ptr_Value::__Cr_op_index_String16_ref_6bd89(&raw mut (*this).m_data, key),
            value,
        );
        if isNew {
            vector_String16::__Cr_push_back_String16_ref_5dfd9(&raw mut (*this).m_order, key);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ListValue_vtable {
    pub AppendSerialized: unsafe fn(*const ListValue, *mut vector_JsType),
    pub destroy: unsafe fn(*mut ListValue),
    pub delete: unsafe fn(*mut ListValue),
    pub asBoolean: unsafe fn(*const ListValue, *mut bool) -> bool,
    pub asDouble: unsafe fn(*const ListValue, *mut f64) -> bool,
    pub asInteger: unsafe fn(*const ListValue, *mut i32) -> bool,
    pub asString: unsafe fn(*const ListValue, *mut String16) -> bool,
    pub asBinary: unsafe fn(*const ListValue, *mut Binary) -> bool,
    pub clone: unsafe fn(*const ListValue) -> unique_ptr_Value,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ListValue {
    pub base: Value,
    pub m_data: vector_unique_ptr_Value,
}

pub static ListValue_VTABLE: rt::Const<(rt::VTable<ListValue_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ListValue_vtable {
        AppendSerialized: ListValue::AppendSerialized,
        destroy: ListValue::dtor,
        delete: |p0| unsafe {
            ListValue::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        asBoolean: |p0, p1| unsafe { Value::asBoolean(p0 as *const Value, p1) },
        asDouble: |p0, p1| unsafe { Value::asDouble(p0 as *const Value, p1) },
        asInteger: |p0, p1| unsafe { Value::asInteger(p0 as *const Value, p1) },
        asString: |p0, p1| unsafe { Value::asString(p0 as *const Value, p1) },
        asBinary: |p0, p1| unsafe { Value::asBinary(p0 as *const Value, p1) },
        clone: ListValue::clone,
    },
},));

impl ListValue {
    #[inline]
    pub unsafe fn create() -> unique_ptr_ListValue {
        let p_1 = rt::operator_new(size_of::<Self>()) as *mut Self;
        Self::ctor(p_1);
        unique_ptr_ListValue::new_165(p_1)
    }

    #[inline]
    pub unsafe fn cast(value: *mut Value) -> *mut Self {
        if value.is_null() || Value::type_(value) != Value::TypeArray {
            return std::ptr::null_mut::<Self>();
        }
        value as *mut Self
    }

    #[inline]
    pub unsafe fn reserve(this: *mut Self, capacity: usize) {
        vector_unique_ptr_Value::__Cr_reserve_usize_4df19(&raw mut (*this).m_data, capacity);
    }
}

// This file is generated by Object_h.template.

// Copyright 2016 The Chromium Authors
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.

// #include "ErrorSupport.h"
// #include "Forward.h"
// #include "Values.h"

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Object_vtable {
    pub AppendSerialized: unsafe fn(*const Object, *mut vector_JsType),
    pub destroy: unsafe fn(*mut Object),
    pub delete: unsafe fn(*mut Object),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Object {
    pub base: Serializable,
    pub m_object: unique_ptr_DictionaryValue,
}

pub static Object_VTABLE: rt::Const<(rt::VTable<Object_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: Object_vtable {
        AppendSerialized: Object::AppendSerialized,
        destroy: Object::dtor,
        delete: |p0| unsafe {
            Object::dtor(p0);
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
    pub unsafe fn Serialize(value: *const Value, bytes: *mut vector_JsType) {
        ((**(value as *const *const Value_vtable)).AppendSerialized)(value, bytes);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProtocolTypeTraits_unique_ptr_Value {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProtocolTypeTraits_unique_ptr_DictionaryValue {
    pub _empty: u8,
}

/// TODO(caseq): get rid of it, it's just a DictionaryValue really.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProtocolTypeTraits_unique_ptr_Object {
    pub _empty: u8,
}
