// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/torque/ls/json.cc, src/torque/ls/json.h

use crate::lib::__ostream::basic_ostream::{op_shl_char_traits_i8_i8_ptr, op_shl_i8_char_traits_i8_allocator_i8, ostream};
use crate::lib::sstream::stringstream;
use crate::lib::string::string;
use crate::src::base::logging::V8_Fatal;
use crate::src::torque::copies::lib::__memory::unique_ptr::{
    make_unique_JsonArray_JsonArray_0, make_unique_JsonObject_JsonObject_0, unique_ptr_JsonArray, unique_ptr_JsonObject,
};
use crate::src::torque::copies::lib::__utility::pair::pair_const_string_JsonValue;
use crate::src::torque::copies::lib::__vector::vector::JsonArray;
use crate::src::torque::copies::lib::map::{JsonObject, __map_const_iterator_6acf, op_ne___map_const_iterator_6acf_ref};
use crate::src::torque::utils::StringLiteralQuote;

pub unsafe fn SerializeToString_stringstream_ref(str_: *mut stringstream, value: *const JsonValue) {
    match (*value).tag {
        JsonValue::NUMBER => {
            ostream::op_shl_f64((str_ as *mut u8).add(16) as *mut ostream, JsonValue::ToNumber(value));
        }
        JsonValue::STRING => {
            {
                rt::temp!(t_1, string);
                op_shl_i8_char_traits_i8_allocator_i8((str_ as *mut u8).add(16) as *mut ostream, {
                    StringLiteralQuote(t_1.p(), JsonValue::ToString(value));
                    t_1.live()
                })
            };
        }
        JsonValue::IS_NULL => {
            op_shl_char_traits_i8_i8_ptr((str_ as *mut u8).add(16) as *mut ostream, c"null".as_ptr());
        }
        JsonValue::BOOL => {
            op_shl_char_traits_i8_i8_ptr(
                (str_ as *mut u8).add(16) as *mut ostream,
                if JsonValue::ToBool(value) { c"true".as_ptr() } else { c"false".as_ptr() },
            );
        }
        JsonValue::OBJECT => {
            op_shl_char_traits_i8_i8_ptr((str_ as *mut u8).add(16) as *mut ostream, c"{".as_ptr());
            let mut i: usize = 0;
            let range_1: *const JsonObject = JsonValue::ToObject_const(value);
            let mut begin_1 = JsonObject::begin(range_1);
            let end_1 = JsonObject::end(range_1);
            while op_ne___map_const_iterator_6acf_ref(begin_1, end_1) {
                let pair: *const pair_const_string_JsonValue = __map_const_iterator_6acf::op_deref(&raw const begin_1);
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_i8_char_traits_i8_allocator_i8(
                        op_shl_char_traits_i8_i8_ptr((str_ as *mut u8).add(16) as *mut ostream, c"\"".as_ptr()),
                        &raw const (*pair).first,
                    ),
                    c"\":".as_ptr(),
                );
                SerializeToString_stringstream_ref(str_, &raw const (*pair).second);
                i = i.wrapping_add(1);
                if i < JsonObject::__Cr_size_const_b23b0(JsonValue::ToObject_const(value)) {
                    op_shl_char_traits_i8_i8_ptr((str_ as *mut u8).add(16) as *mut ostream, c",".as_ptr());
                }
                __map_const_iterator_6acf::op_inc(&raw mut begin_1);
            }
            op_shl_char_traits_i8_i8_ptr((str_ as *mut u8).add(16) as *mut ostream, c"}".as_ptr());
        }
        JsonValue::ARRAY => {
            op_shl_char_traits_i8_i8_ptr((str_ as *mut u8).add(16) as *mut ostream, c"[".as_ptr());
            let mut i: usize = 0;
            let range_2: *const JsonArray = JsonValue::ToArray_const(value);
            for element in rt::each(JsonArray::begin_const(range_2).__i_, JsonArray::end_const(range_2).__i_) {
                SerializeToString_stringstream_ref(str_, element);
                i = i.wrapping_add(1);
                if i < JsonArray::__Cr_size_const_03cf1(JsonValue::ToArray_const(value)) {
                    op_shl_char_traits_i8_i8_ptr((str_ as *mut u8).add(16) as *mut ostream, c",".as_ptr());
                }
            }
            op_shl_char_traits_i8_i8_ptr((str_ as *mut u8).add(16) as *mut ostream, c"]".as_ptr());
        }
        _ => {}
    }
}

pub unsafe fn SerializeToString(ret: *mut string, value: *const JsonValue) {
    rt::large!(result, stringstream);
    stringstream::ctor(result);
    let _result = rt::guard(result);
    SerializeToString_stringstream_ref(result, value);
    stringstream::str__const(ret, result);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JsonValue {
    pub tag: JsonValue_Enum,
    pub number_: f64,
    pub flag_: bool,
    pub string_: string,
    pub object_: unique_ptr_JsonObject,
    pub array_: unique_ptr_JsonArray,
}

impl rt::Destroy for JsonValue {
    #[inline(always)]
    unsafe fn destroy(this: *mut JsonValue) { JsonValue::dtor(this) }
}

impl JsonValue {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        unique_ptr_JsonArray::dtor(&raw mut (*this).array_);
        unique_ptr_JsonObject::dtor(&raw mut (*this).object_);
        string::dtor(&raw mut (*this).string_);
    }
}

pub type JsonValue_Enum = u32;
impl JsonValue {
    pub const OBJECT: JsonValue_Enum = 0;
    pub const ARRAY: JsonValue_Enum = 1;
    pub const STRING: JsonValue_Enum = 2;
    pub const NUMBER: JsonValue_Enum = 3;
    pub const BOOL: JsonValue_Enum = 4;
    pub const IS_NULL: JsonValue_Enum = 5;

    // JsonValues can only be moved, not copied.
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).number_ = 0.0;
        (*this).flag_ = false;
        string::ctor(&raw mut (*this).string_);
        (*this).object_ = unique_ptr_JsonObject::new_default_delete_JsonObject_0();
        (*this).array_ = unique_ptr_JsonArray::new_default_delete_JsonArray_0();
    }

    #[inline]
    pub unsafe fn ctor_JsonValue_ref(this: *mut Self, other: *mut Self) {
        (*this).tag = (*other).tag;
        (*this).number_ = (*other).number_;
        (*this).flag_ = (*other).flag_;
        string::__Cr_ctor_string_ref_c350e(&raw mut (*this).string_, &raw mut (*other).string_);
        (*this).object_ = unique_ptr_JsonObject::new(&raw mut (*other).object_);
        (*this).array_ = unique_ptr_JsonArray::new(&raw mut (*other).array_);
    }

    #[inline]
    pub unsafe fn op_assign(this: *mut Self, other: *mut Self) -> *mut Self {
        (*this).tag = (*other).tag;
        (*this).number_ = (*other).number_;
        (*this).flag_ = (*other).flag_;
        string::__Cr_op_assign_string_ref_7549b(&raw mut (*this).string_, &raw mut (*other).string_);
        unique_ptr_JsonObject::op_assign(&raw mut (*this).object_, &raw mut (*other).object_);
        unique_ptr_JsonArray::op_assign(&raw mut (*this).array_, &raw mut (*other).array_);
        this
    }

    #[inline]
    pub unsafe fn From(ret: *mut Self, number: f64) {
        Self::ctor(ret);
        let _result = rt::guard(ret);
        (*ret).tag = Self::NUMBER;
        (*ret).number_ = number;
        _result.forget();
    }

    #[inline]
    pub unsafe fn From_JsonObject(ret: *mut Self, object: *mut JsonObject) {
        Self::ctor(ret);
        let _result = rt::guard(ret);
        (*ret).tag = Self::OBJECT;
        unique_ptr_JsonObject::op_assign(
            &raw mut (*ret).object_,
            &mut rt::scoped(make_unique_JsonObject_JsonObject_0(object)).0,
        );
        _result.forget();
    }

    #[inline]
    pub unsafe fn From_bool(ret: *mut Self, b: bool) {
        Self::ctor(ret);
        let _result = rt::guard(ret);
        (*ret).tag = Self::BOOL;
        (*ret).flag_ = b;
        _result.forget();
    }

    #[inline]
    pub unsafe fn From_string_ref(ret: *mut Self, string: *const string) {
        Self::ctor(ret);
        let _result = rt::guard(ret);
        (*ret).tag = Self::STRING;
        string::__Cr_op_assign_string_ref_d0e05(&raw mut (*ret).string_, string);
        _result.forget();
    }

    #[inline]
    pub unsafe fn From_JsonArray(ret: *mut Self, array: *mut JsonArray) {
        Self::ctor(ret);
        let _result = rt::guard(ret);
        (*ret).tag = Self::ARRAY;
        unique_ptr_JsonArray::op_assign(
            &raw mut (*ret).array_,
            &mut rt::scoped(make_unique_JsonArray_JsonArray_0(array)).0,
        );
        _result.forget();
    }

    #[inline]
    pub unsafe fn JsonNull(ret: *mut Self) {
        Self::ctor(ret);
        let _result = rt::guard(ret);
        (*ret).tag = Self::IS_NULL;
        _result.forget();
    }

    #[inline]
    pub unsafe fn IsNumber(this: *const Self) -> bool { (*this).tag as i32 == Self::NUMBER as i32 }

    #[inline]
    pub unsafe fn ToNumber(this: *const Self) -> f64 {
        rt::check!(Self::IsNumber(this), V8_Fatal, c"IsNumber()");
        (*this).number_
    }

    #[inline]
    pub unsafe fn IsBool(this: *const Self) -> bool { (*this).tag as i32 == Self::BOOL as i32 }

    #[inline]
    pub unsafe fn ToBool(this: *const Self) -> bool {
        rt::check!(Self::IsBool(this), V8_Fatal, c"IsBool()");
        (*this).flag_
    }

    #[inline]
    pub unsafe fn IsString(this: *const Self) -> bool { (*this).tag as i32 == Self::STRING as i32 }

    #[inline]
    pub unsafe fn ToString(this: *const Self) -> *const string {
        rt::check!(Self::IsString(this), V8_Fatal, c"IsString()");
        &raw const (*this).string_
    }

    #[inline]
    pub unsafe fn IsObject(this: *const Self) -> bool {
        (*this).object_.to_bool() && (*this).tag as i32 == Self::OBJECT as i32
    }

    #[inline]
    pub unsafe fn ToObject_const(this: *const Self) -> *const JsonObject {
        rt::check!(Self::IsObject(this), V8_Fatal, c"IsObject()");
        (*this).object_.op_deref_JsonObject_ptr_0()
    }

    #[inline]
    pub unsafe fn ToObject(this: *mut Self) -> *mut JsonObject {
        rt::check!(Self::IsObject(this), V8_Fatal, c"IsObject()");
        (*this).object_.op_deref_JsonObject_ptr_0()
    }

    #[inline]
    pub unsafe fn IsArray(this: *const Self) -> bool {
        (*this).array_.to_bool() && (*this).tag as i32 == Self::ARRAY as i32
    }

    #[inline]
    pub unsafe fn ToArray_const(this: *const Self) -> *const JsonArray {
        rt::check!(Self::IsArray(this), V8_Fatal, c"IsArray()");
        (*this).array_.op_deref_JsonArray_ptr_0()
    }

    #[inline]
    pub unsafe fn ToArray(this: *mut Self) -> *mut JsonArray {
        rt::check!(Self::IsArray(this), V8_Fatal, c"IsArray()");
        (*this).array_.op_deref_JsonArray_ptr_0()
    }
}
