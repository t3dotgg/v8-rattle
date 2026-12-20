// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/torque/ls/json.cc, src/torque/ls/json.h

use crate::copies::lib::__ostream::basic_ostream::{
    op_shl_char_traits_i8_i8_ptr, op_shl_i8_char_traits_i8_allocator_i8, ostream,
};
use crate::lib::__memory::unique_ptr::{unique_ptr_JsonArray, unique_ptr_JsonObject};
use crate::lib::__tree::{__Cr___tree_node_c55ed, __tree_const_iterator_22d6};
use crate::lib::__utility::pair::pair_const_string_JsonValue;
use crate::lib::__vector::vector::JsonArray;
use crate::lib::map::{JsonObject, __Cr_op_ne_T_T_02a41, __map_const_iterator};
use crate::lib::sstream::stringstream;
use crate::lib::string::basic_string;
use crate::opaque::__value_type_string_JsonValue;
use crate::src::base::logging::V8_Fatal;
use crate::src::torque::copies::lib::__memory::unique_ptr::{
    make_unique_JsonArray_JsonArray_0, make_unique_JsonObject_JsonObject_0,
};
use crate::src::torque::utils::StringLiteralQuote;
use rt::offset_of;

pub unsafe fn SerializeToString_stringstream_ref(str_: *mut stringstream, value: *const JsonValue) {
    match (*value).tag {
        JsonValue::NUMBER => {
            ostream::op_shl_f64(
                (str_ as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                JsonValue::ToNumber(value),
            );
        }
        JsonValue::STRING => {
            rt::temp!(t_1, basic_string<i8>);
            op_shl_i8_char_traits_i8_allocator_i8(
                (str_ as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                {
                    StringLiteralQuote(t_1.p(), JsonValue::ToString(value));
                    t_1.live()
                },
            );
        }
        JsonValue::IS_NULL => {
            op_shl_char_traits_i8_i8_ptr(
                (str_ as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                c"null".as_ptr(),
            );
        }
        JsonValue::BOOL => {
            op_shl_char_traits_i8_i8_ptr(
                (str_ as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                if JsonValue::ToBool(value) { c"true".as_ptr() } else { c"false".as_ptr() },
            );
        }
        JsonValue::OBJECT => {
            op_shl_char_traits_i8_i8_ptr(
                (str_ as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                c"{".as_ptr(),
            );
            let mut i: usize = 0;
            {
                let range_1: *const JsonObject = JsonValue::ToObject_const(value);
                let mut begin_1: __map_const_iterator<__tree_const_iterator_22d6> = JsonObject::begin_const::<
                    __Cr___tree_node_c55ed<__value_type_string_JsonValue, pair_const_string_JsonValue>,
                >(range_1);
                let end_1: __map_const_iterator<__tree_const_iterator_22d6> = JsonObject::end_const::<
                    __Cr___tree_node_c55ed<__value_type_string_JsonValue, pair_const_string_JsonValue>,
                >(range_1);
                while __Cr_op_ne_T_T_02a41::<
                    basic_string<i8>,
                    JsonValue,
                    __Cr___tree_node_c55ed<__value_type_string_JsonValue, pair_const_string_JsonValue>,
                >(begin_1, end_1)
                {
                    let pair: *const pair_const_string_JsonValue =
                        __map_const_iterator::<__tree_const_iterator_22d6>::__Cr_op_deref_const_ff0ab(
                            &raw const begin_1,
                        );
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_i8_char_traits_i8_allocator_i8(
                            op_shl_char_traits_i8_i8_ptr(
                                (str_ as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                                c"\"".as_ptr(),
                            ),
                            &raw const (*pair).first,
                        ),
                        c"\":".as_ptr(),
                    );
                    SerializeToString_stringstream_ref(str_, &raw const (*pair).second);
                    i = i.wrapping_add(1);
                    if i < JsonObject::size(JsonValue::ToObject_const(value)) {
                        op_shl_char_traits_i8_i8_ptr(
                            (str_ as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                            c",".as_ptr(),
                        );
                    }
                    __map_const_iterator::<__tree_const_iterator_22d6>::op_inc(&raw mut begin_1);
                }
            }
            op_shl_char_traits_i8_i8_ptr(
                (str_ as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                c"}".as_ptr(),
            );
        }
        JsonValue::ARRAY => {
            op_shl_char_traits_i8_i8_ptr(
                (str_ as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                c"[".as_ptr(),
            );
            let mut i: usize = 0;
            {
                let range_2: *const JsonArray = JsonValue::ToArray_const(value);
                for element in rt::each(JsonArray::begin_const(range_2).__i_, JsonArray::end_const(range_2).__i_) {
                    SerializeToString_stringstream_ref(str_, element);
                    i = i.wrapping_add(1);
                    if i < JsonArray::size(JsonValue::ToArray_const(value)) {
                        op_shl_char_traits_i8_i8_ptr(
                            (str_ as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                            c",".as_ptr(),
                        );
                    }
                }
            }
            op_shl_char_traits_i8_i8_ptr(
                (str_ as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                c"]".as_ptr(),
            );
        }
        _ => {}
    }
}

pub unsafe fn SerializeToString(ret: *mut basic_string<i8>, value: *const JsonValue) {
    rt::local!(result, stringstream);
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
    pub string_: basic_string<i8>,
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
        unique_ptr_JsonArray::__Cr_dtor_4069f(&raw mut (*this).array_);
        unique_ptr_JsonObject::__Cr_dtor_ab84e(&raw mut (*this).object_);
        <basic_string<i8>>::__Cr_dtor_8796b(&raw mut (*this).string_);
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

    /// JsonValues can only be moved, not copied.
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).number_ = 0.0;
        (*this).flag_ = false;
        <basic_string<i8>>::ctor(&raw mut (*this).string_);
        (*this).object_ = unique_ptr_JsonObject::new_157();
        (*this).array_ = unique_ptr_JsonArray::new_157();
    }

    #[inline]
    pub unsafe fn ctor_JsonValue_ref(this: *mut Self, other: *mut Self) {
        (*this).tag = (*other).tag;
        (*this).number_ = (*other).number_;
        (*this).flag_ = (*other).flag_;
        <basic_string<i8>>::__Cr_ctor_string_ref_c350e(&raw mut (*this).string_, &raw mut (*other).string_);
        (*this).object_ = unique_ptr_JsonObject::new(&raw mut (*other).object_);
        (*this).array_ = unique_ptr_JsonArray::new(&raw mut (*other).array_);
    }

    #[inline]
    pub unsafe fn op_assign(this: *mut Self, other: *mut Self) -> *mut Self {
        (*this).tag = (*other).tag;
        (*this).number_ = (*other).number_;
        (*this).flag_ = (*other).flag_;
        <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(&raw mut (*this).string_, &raw mut (*other).string_);
        unique_ptr_JsonObject::op_assign_unique_ptr_JsonObject_ref(&raw mut (*this).object_, &raw mut (*other).object_);
        unique_ptr_JsonArray::op_assign_unique_ptr_JsonArray_ref(&raw mut (*this).array_, &raw mut (*other).array_);
        this
    }

    #[inline]
    pub unsafe fn From(ret: *mut Self, number: f64) {
        Self::ctor(ret);
        let _result = rt::guard(ret);
        (*ret).tag = Self::NUMBER;
        (*ret).number_ = number;
        core::mem::forget(_result);
    }

    #[inline]
    pub unsafe fn From_JsonObject(ret: *mut Self, object: *mut JsonObject) {
        Self::ctor(ret);
        let _result = rt::guard(ret);
        (*ret).tag = Self::OBJECT;
        unique_ptr_JsonObject::op_assign_unique_ptr_JsonObject_ref(
            &raw mut (*ret).object_,
            &mut rt::scoped(make_unique_JsonObject_JsonObject_0(object)).0,
        );
        core::mem::forget(_result);
    }

    #[inline]
    pub unsafe fn From_bool(ret: *mut Self, b: bool) {
        Self::ctor(ret);
        let _result = rt::guard(ret);
        (*ret).tag = Self::BOOL;
        (*ret).flag_ = b;
        core::mem::forget(_result);
    }

    #[inline]
    pub unsafe fn From_string_ref(ret: *mut Self, string: *const basic_string<i8>) {
        Self::ctor(ret);
        let _result = rt::guard(ret);
        (*ret).tag = Self::STRING;
        <basic_string<i8>>::__Cr_op_assign_string_ref_d0e05(&raw mut (*ret).string_, string);
        core::mem::forget(_result);
    }

    #[inline]
    pub unsafe fn From_JsonArray(ret: *mut Self, array: *mut JsonArray) {
        Self::ctor(ret);
        let _result = rt::guard(ret);
        (*ret).tag = Self::ARRAY;
        unique_ptr_JsonArray::op_assign_unique_ptr_JsonArray_ref(
            &raw mut (*ret).array_,
            &mut rt::scoped(make_unique_JsonArray_JsonArray_0(array)).0,
        );
        core::mem::forget(_result);
    }

    #[inline]
    pub unsafe fn JsonNull(ret: *mut Self) {
        Self::ctor(ret);
        let _result = rt::guard(ret);
        (*ret).tag = Self::IS_NULL;
        core::mem::forget(_result);
    }

    #[inline]
    pub unsafe fn IsNumber(this: *const Self) -> bool { (*this).tag == Self::NUMBER }

    #[inline]
    pub unsafe fn ToNumber(this: *const Self) -> f64 {
        rt::check!(Self::IsNumber(this), V8_Fatal, c"IsNumber()");
        (*this).number_
    }

    #[inline]
    pub unsafe fn IsBool(this: *const Self) -> bool { (*this).tag == Self::BOOL }

    #[inline]
    pub unsafe fn ToBool(this: *const Self) -> bool {
        rt::check!(Self::IsBool(this), V8_Fatal, c"IsBool()");
        (*this).flag_
    }

    #[inline]
    pub unsafe fn IsString(this: *const Self) -> bool { (*this).tag == Self::STRING }

    #[inline]
    pub unsafe fn ToString(this: *const Self) -> *const basic_string<i8> {
        rt::check!(Self::IsString(this), V8_Fatal, c"IsString()");
        &raw const (*this).string_
    }

    #[inline]
    pub unsafe fn IsObject(this: *const Self) -> bool { (*this).object_.to_bool() && (*this).tag == Self::OBJECT }

    #[inline]
    pub unsafe fn ToObject_const(this: *const Self) -> *const JsonObject {
        rt::check!(Self::IsObject(this), V8_Fatal, c"IsObject()");
        (*this).object_.op_deref()
    }

    #[inline]
    pub unsafe fn ToObject(this: *mut Self) -> *mut JsonObject {
        rt::check!(Self::IsObject(this), V8_Fatal, c"IsObject()");
        (*this).object_.op_deref()
    }

    #[inline]
    pub unsafe fn IsArray(this: *const Self) -> bool { (*this).array_.to_bool() && (*this).tag == Self::ARRAY }

    #[inline]
    pub unsafe fn ToArray_const(this: *const Self) -> *const JsonArray {
        rt::check!(Self::IsArray(this), V8_Fatal, c"IsArray()");
        (*this).array_.op_deref()
    }

    #[inline]
    pub unsafe fn ToArray(this: *mut Self) -> *mut JsonArray {
        rt::check!(Self::IsArray(this), V8_Fatal, c"IsArray()");
        (*this).array_.op_deref()
    }
}
