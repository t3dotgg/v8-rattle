// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/torque/ls/json.cc, src/torque/ls/json.h

use crate::experimental::fuzztests::modules_fuzztest::Destroy;
use crate::experimental::redline::base::json_parser::ConstructCopy;
use crate::lib::map::{MapJsonValue, __map_const_iterator, ne_tree_const_iterator};
use crate::lib::memory::{UniquePtrJsonArray, UniquePtrJsonObject, make_unique_with_args_3, make_unique_with_args_4};
use crate::lib::ostream::{basic_ostream, print_str, print_string};
use crate::lib::sstream::basic_stringstream;
use crate::lib::string::basic_string;
use crate::lib::tree::{TreeConstIteratorStringValueTypeJsonValue, __tree_node};
use crate::lib::utility::PairStringBasicStringConstJsonValue;
use crate::lib::vector::VectorJsonValue_2;
use crate::opaque::ValueTypeJsonValue;
use crate::src::base::logging::{check, v8_fatal};
use crate::src::builtins::profile_data_reader::Construct;
use crate::src::torque::utils::string_literal_quote;
use rt::offset_of;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JsonValue {
    pub tag: JsonValueEnum,
    pub number: f64,
    pub flag: bool,
    pub string: basic_string<i8>,
    pub object: UniquePtrJsonObject,
    pub array: UniquePtrJsonArray,
}

impl JsonValue {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        UniquePtrJsonArray::destroy_json_value_allocator(&raw mut (*this).array);
        UniquePtrJsonObject::destroy_json_value(&raw mut (*this).object);
        <basic_string<i8>>::destroy(&raw mut (*this).string);
    }
}

impl Destroy<(), (), (), 0, 0, 0> for JsonValue {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { JsonValue::destroy(this) }
}

pub type JsonValueEnum = u32;
impl JsonValue {
    pub const OBJECT: JsonValueEnum = 0;
    pub const ARRAY: JsonValueEnum = 1;
    pub const STRING: JsonValueEnum = 2;
    pub const NUMBER: JsonValueEnum = 3;
    pub const BOOL: JsonValueEnum = 4;
    pub const IS_NULL: JsonValueEnum = 5;

    /// JsonValues can only be moved, not copied.
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        (*this).number = 0.0;
        (*this).flag = false;
        <basic_string<i8>>::construct(&raw mut (*this).string);
        (*this).object = UniquePtrJsonObject::new();
        (*this).array = UniquePtrJsonArray::new();
    }

    #[inline]
    pub unsafe fn construct_move(this: *mut Self, other: *mut Self) {
        (*this).tag = (*other).tag;
        (*this).number = (*other).number;
        (*this).flag = (*other).flag;
        <basic_string<i8>>::construct_move(&raw mut (*this).string, &raw mut (*other).string);
        (*this).object = UniquePtrJsonObject::new_move(&raw mut (*other).object);
        (*this).array = UniquePtrJsonArray::new_move(&raw mut (*other).array);
    }

    #[inline]
    pub unsafe fn assign_move(this: *mut Self, other: *mut Self) -> *mut Self {
        (*this).tag = (*other).tag;
        (*this).number = (*other).number;
        (*this).flag = (*other).flag;
        <basic_string<i8>>::assign_move(&raw mut (*this).string, &raw mut (*other).string);
        UniquePtrJsonObject::assign_move_json_object(&raw mut (*this).object, &raw mut (*other).object);
        UniquePtrJsonArray::assign_move_json_array(&raw mut (*this).array, &raw mut (*other).array);
        this
    }

    #[inline]
    pub unsafe fn from(ret: *mut Self, number: f64) {
        Self::construct(ret);
        let _result = rt::guard(ret);
        (*ret).tag = Self::NUMBER;
        (*ret).number = number;
        core::mem::forget(_result);
    }

    #[inline]
    pub unsafe fn from_json_object(ret: *mut Self, object: *mut MapJsonValue) {
        Self::construct(ret);
        let _result = rt::guard(ret);
        (*ret).tag = Self::OBJECT;
        UniquePtrJsonObject::assign_move_json_object(
            &raw mut (*ret).object,
            &mut rt::scoped(make_unique_with_args_3::<*mut MapJsonValue, MapJsonValue>(object)).0,
        );
        core::mem::forget(_result);
    }

    #[inline]
    pub unsafe fn from_bool(ret: *mut Self, b: bool) {
        Self::construct(ret);
        let _result = rt::guard(ret);
        (*ret).tag = Self::BOOL;
        (*ret).flag = b;
        core::mem::forget(_result);
    }

    #[inline]
    pub unsafe fn from_string(ret: *mut Self, string: *const basic_string<i8>) {
        Self::construct(ret);
        let _result = rt::guard(ret);
        (*ret).tag = Self::STRING;
        <basic_string<i8>>::assign_str_str_2(&raw mut (*ret).string, string);
        core::mem::forget(_result);
    }

    #[inline]
    pub unsafe fn from_json_array(ret: *mut Self, array: *mut VectorJsonValue_2) {
        Self::construct(ret);
        let _result = rt::guard(ret);
        (*ret).tag = Self::ARRAY;
        UniquePtrJsonArray::assign_move_json_array(
            &raw mut (*ret).array,
            &mut rt::scoped(make_unique_with_args_4::<*mut VectorJsonValue_2, VectorJsonValue_2>(array)).0,
        );
        core::mem::forget(_result);
    }

    #[inline]
    pub unsafe fn json_null(ret: *mut Self) {
        Self::construct(ret);
        let _result = rt::guard(ret);
        (*ret).tag = Self::IS_NULL;
        core::mem::forget(_result);
    }

    #[inline]
    pub unsafe fn is_number(this: *const Self) -> bool { (*this).tag == Self::NUMBER }

    #[inline]
    pub unsafe fn to_number(this: *const Self) -> f64 {
        rt::check!(Self::is_number(this), v8_fatal, c"IsNumber()");
        (*this).number
    }

    #[inline]
    pub unsafe fn is_bool(this: *const Self) -> bool { (*this).tag == Self::BOOL }

    #[inline]
    pub unsafe fn to_bool(this: *const Self) -> bool {
        rt::check!(Self::is_bool(this), v8_fatal, c"IsBool()");
        (*this).flag
    }

    #[inline]
    pub unsafe fn is_string(this: *const Self) -> bool { (*this).tag == Self::STRING }

    #[inline]
    pub unsafe fn to_string(this: *const Self) -> *const basic_string<i8> {
        check!(Self::is_string(this), c"IsString()");
        &raw const (*this).string
    }

    #[inline]
    pub unsafe fn is_object(this: *const Self) -> bool { (*this).object.to_bool() && (*this).tag == Self::OBJECT }

    #[inline]
    pub unsafe fn to_object(this: *const Self) -> *const MapJsonValue {
        check!(Self::is_object(this), c"IsObject()");
        (*this).object.deref()
    }

    #[inline]
    pub unsafe fn to_object_mut(this: *mut Self) -> *mut MapJsonValue {
        check!(Self::is_object(this), c"IsObject()");
        (*this).object.deref()
    }

    #[inline]
    pub unsafe fn is_array(this: *const Self) -> bool { (*this).array.to_bool() && (*this).tag == Self::ARRAY }

    #[inline]
    pub unsafe fn to_array(this: *const Self) -> *const VectorJsonValue_2 {
        check!(Self::is_array(this), c"IsArray()");
        (*this).array.deref()
    }

    #[inline]
    pub unsafe fn to_array_mut(this: *mut Self) -> *mut VectorJsonValue_2 {
        check!(Self::is_array(this), c"IsArray()");
        (*this).array.deref()
    }
}

impl rt::Destroy for JsonValue {
    #[inline(always)]
    unsafe fn destroy(this: *mut JsonValue) { JsonValue::destroy(this) }
}

impl Construct for JsonValue {
    #[inline(always)]
    unsafe fn construct(this: *mut Self) { JsonValue::construct(this) }
}

impl ConstructCopy<*mut JsonValue, 0, (), (), (), (), (), (), (), (), (), (), 0> for JsonValue {
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, other: *mut Self) { JsonValue::construct_move(this, other) }
}

pub unsafe fn serialize_to_string_stringstream(str_: *mut basic_stringstream, value: *const JsonValue) {
    match (*value).tag {
        JsonValue::NUMBER => {
            basic_ostream::shl_f64(
                (str_ as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                JsonValue::to_number(value),
            );
        }
        JsonValue::STRING => {
            rt::temp!(t, basic_string<i8>);
            print_string((str_ as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream, {
                string_literal_quote(t.p(), JsonValue::to_string(value));
                t.live()
            });
        }
        JsonValue::IS_NULL => {
            print_str(
                (str_ as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                c"null".as_ptr(),
            );
        }
        JsonValue::BOOL => {
            print_str(
                (str_ as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                if JsonValue::to_bool(value) { c"true".as_ptr() } else { c"false".as_ptr() },
            );
        }
        JsonValue::OBJECT => {
            print_str(
                (str_ as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                c"{".as_ptr(),
            );
            let mut i: usize = 0;
            {
                let range: *const MapJsonValue = JsonValue::to_object(value);
                let mut begin: __map_const_iterator<TreeConstIteratorStringValueTypeJsonValue> =
                    MapJsonValue::begin_const(range);
                let end: __map_const_iterator<TreeConstIteratorStringValueTypeJsonValue> =
                    MapJsonValue::end_const(range);
                while ne_tree_const_iterator::<
                    basic_string<i8>,
                    JsonValue,
                    __tree_node<ValueTypeJsonValue, PairStringBasicStringConstJsonValue>,
                >(begin, end)
                {
                    let pair: *const PairStringBasicStringConstJsonValue =
                        __map_const_iterator::<TreeConstIteratorStringValueTypeJsonValue>::deref(&raw const begin);
                    print_str(
                        print_string(
                            print_str(
                                (str_ as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                                c"\"".as_ptr(),
                            ),
                            &raw const (*pair).first,
                        ),
                        c"\":".as_ptr(),
                    );
                    serialize_to_string_stringstream(str_, &raw const (*pair).second);
                    i = i.wrapping_add(1);
                    if i < MapJsonValue::size(JsonValue::to_object(value)) {
                        print_str(
                            (str_ as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                            c",".as_ptr(),
                        );
                    }
                    __map_const_iterator::<TreeConstIteratorStringValueTypeJsonValue>::inc(&raw mut begin);
                }
            }
            print_str(
                (str_ as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                c"}".as_ptr(),
            );
        }
        JsonValue::ARRAY => {
            print_str(
                (str_ as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                c"[".as_ptr(),
            );
            let mut i: usize = 0;
            {
                let range: *const VectorJsonValue_2 = JsonValue::to_array(value);
                for element in
                    rt::each(VectorJsonValue_2::begin_const(range).__i, VectorJsonValue_2::end_const(range).__i)
                {
                    serialize_to_string_stringstream(str_, element);
                    i = i.wrapping_add(1);
                    if i < VectorJsonValue_2::size(JsonValue::to_array(value)) {
                        print_str(
                            (str_ as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                            c",".as_ptr(),
                        );
                    }
                }
            }
            print_str(
                (str_ as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                c"]".as_ptr(),
            );
        }
        _ => {}
    }
}

pub unsafe fn serialize_to_string(ret: *mut basic_string<i8>, value: *const JsonValue) {
    rt::local!(result, basic_stringstream);
    basic_stringstream::construct(result);
    let _result = rt::guard(result);
    serialize_to_string_stringstream(result, value);
    basic_stringstream::str(ret, result);
}
