// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/torque/ls/json.cc, src/torque/ls/json.h

use crate::include::v8_maybe::{Destroy, New, NewWithZone};
use crate::lib::map::{JsonObject, MapConstIteratorJsonValue, ne_tree_const_iterator};
use crate::lib::memory::{default_delete, make_unique_with_args_3, make_unique_with_args_4, unique_ptr};
use crate::lib::ostream::{ostream, print_str, print_string};
use crate::lib::sstream::stringstream;
use crate::lib::string::string;
use crate::lib::tree::TreeNodeJsonValue;
use crate::lib::utility::pair;
use crate::lib::vector::JsonArray;
use crate::src::base::logging::{check, v8_fatal};
use crate::src::torque::utils::string_literal_quote;
use rt::offset_of;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JsonValue {
    pub tag: JsonValueEnum,
    pub number: f64,
    pub flag: bool,
    pub string: string,
    pub object: unique_ptr<JsonObject, default_delete<JsonObject>>,
    pub array: unique_ptr<JsonArray, default_delete<JsonArray>>,
}

impl JsonValue {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        unique_ptr::<JsonArray, default_delete<JsonArray>>::destroy_json_array(&raw mut (*this).array);
        unique_ptr::<JsonObject, default_delete<JsonObject>>::destroy_json_object(&raw mut (*this).object);
        string::destroy(&raw mut (*this).string);
    }
}

rt::forward!(JsonValue as Destroy<(), (), (), 0, 0, 0>: destroy(this: *mut Self) = Self::destroy);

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
    pub unsafe fn new() -> Self {
        Self {
            tag: 0,
            number: 0.0,
            flag: false,
            string: string::new(),
            object: unique_ptr::<JsonObject, default_delete<JsonObject>>::new(),
            array: unique_ptr::<JsonArray, default_delete<JsonArray>>::new(),
        }
    }

    #[inline]
    pub unsafe fn new_move(other: *mut Self) -> Self {
        Self {
            tag: (*other).tag,
            number: (*other).number,
            flag: (*other).flag,
            string: string::new_move(&raw mut (*other).string),
            object: unique_ptr::<JsonObject, default_delete<JsonObject>>::new_move(&raw mut (*other).object),
            array: unique_ptr::<JsonArray, default_delete<JsonArray>>::new_move(&raw mut (*other).array),
        }
    }

    #[inline]
    pub unsafe fn assign_move(this: *mut Self, other: *mut Self) -> *mut Self {
        (*this).tag = (*other).tag;
        (*this).number = (*other).number;
        (*this).flag = (*other).flag;
        string::assign_move(&raw mut (*this).string, &raw mut (*other).string);
        unique_ptr::<JsonObject, default_delete<JsonObject>>::assign_move_json_object(
            &raw mut (*this).object,
            &raw mut (*other).object,
        );
        unique_ptr::<JsonArray, default_delete<JsonArray>>::assign_move_json_array(
            &raw mut (*this).array,
            &raw mut (*other).array,
        );
        this
    }

    #[inline]
    pub unsafe fn from(ret: *mut Self, number: f64) {
        *ret = Self::new();
        let _result = rt::guard(ret);
        (*ret).tag = Self::NUMBER;
        (*ret).number = number;
        core::mem::forget(_result);
    }

    #[inline]
    pub unsafe fn from_json_object(ret: *mut Self, object: *mut JsonObject) {
        *ret = Self::new();
        let _result = rt::guard(ret);
        (*ret).tag = Self::OBJECT;
        unique_ptr::<JsonObject, default_delete<JsonObject>>::assign_move_json_object(
            &raw mut (*ret).object,
            &mut rt::scoped(make_unique_with_args_3::<*mut JsonObject, JsonObject>(object)).0,
        );
        core::mem::forget(_result);
    }

    #[inline]
    pub unsafe fn from_bool(ret: *mut Self, b: bool) {
        *ret = Self::new();
        let _result = rt::guard(ret);
        (*ret).tag = Self::BOOL;
        (*ret).flag = b;
        core::mem::forget(_result);
    }

    #[inline]
    pub unsafe fn from_string(ret: *mut Self, string: *const string) {
        *ret = Self::new();
        let _result = rt::guard(ret);
        (*ret).tag = Self::STRING;
        string::assign_str_str_2(&raw mut (*ret).string, string);
        core::mem::forget(_result);
    }

    #[inline]
    pub unsafe fn from_json_array(ret: *mut Self, array: *mut JsonArray) {
        *ret = Self::new();
        let _result = rt::guard(ret);
        (*ret).tag = Self::ARRAY;
        unique_ptr::<JsonArray, default_delete<JsonArray>>::assign_move_json_array(
            &raw mut (*ret).array,
            &mut rt::scoped(make_unique_with_args_4::<*mut JsonArray, JsonArray>(array)).0,
        );
        core::mem::forget(_result);
    }

    #[inline]
    pub unsafe fn json_null(ret: *mut Self) {
        *ret = Self::new();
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
    pub unsafe fn to_string(this: *const Self) -> *const string {
        check!(Self::is_string(this), c"IsString()");
        &raw const (*this).string
    }

    #[inline]
    pub unsafe fn is_object(this: *const Self) -> bool { (*this).object.to_bool() && (*this).tag == Self::OBJECT }

    #[inline]
    pub unsafe fn to_object(this: *const Self) -> *const JsonObject {
        check!(Self::is_object(this), c"IsObject()");
        (*this).object.deref()
    }

    #[inline]
    pub unsafe fn to_object_mut(this: *mut Self) -> *mut JsonObject {
        check!(Self::is_object(this), c"IsObject()");
        (*this).object.deref()
    }

    #[inline]
    pub unsafe fn is_array(this: *const Self) -> bool { (*this).array.to_bool() && (*this).tag == Self::ARRAY }

    #[inline]
    pub unsafe fn to_array(this: *const Self) -> *const JsonArray {
        check!(Self::is_array(this), c"IsArray()");
        (*this).array.deref()
    }

    #[inline]
    pub unsafe fn to_array_mut(this: *mut Self) -> *mut JsonArray {
        check!(Self::is_array(this), c"IsArray()");
        (*this).array.deref()
    }
}

impl rt::Destroy for JsonValue {
    #[inline(always)]
    unsafe fn destroy(this: *mut JsonValue) { JsonValue::destroy(this) }
}

rt::forward!(JsonValue as New: new() -> Self = Self::new);
rt::forward!(JsonValue as NewWithZone<*mut JsonValue, (), false, (), (), false>: new(other: *mut Self) -> Self = Self::new_move);

pub unsafe fn serialize_to_string_stringstream(str_: *mut stringstream, value: *const JsonValue) {
    match (*value).tag {
        JsonValue::NUMBER => {
            ostream::shl_f64(
                (str_ as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                JsonValue::to_number(value),
            );
        }
        JsonValue::STRING => {
            rt::temp!(t, string);
            print_string((str_ as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream, {
                string_literal_quote(t.p(), JsonValue::to_string(value));
                t.live()
            });
        }
        JsonValue::IS_NULL => {
            print_str((str_ as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream, c"null".as_ptr());
        }
        JsonValue::BOOL => {
            print_str(
                (str_ as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                if JsonValue::to_bool(value) { c"true".as_ptr() } else { c"false".as_ptr() },
            );
        }
        JsonValue::OBJECT => {
            print_str((str_ as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream, c"{".as_ptr());
            let mut i: usize = 0;
            {
                let range: *const JsonObject = JsonValue::to_object(value);
                let mut begin: MapConstIteratorJsonValue = JsonObject::begin(range);
                let end: MapConstIteratorJsonValue = JsonObject::end(range);
                while ne_tree_const_iterator::<string, JsonValue, TreeNodeJsonValue>(begin, end) {
                    let pair: *const pair<string, JsonValue> = MapConstIteratorJsonValue::deref(&raw const begin);
                    print_str(
                        print_string(
                            print_str(
                                (str_ as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                                c"\"".as_ptr(),
                            ),
                            &raw const (*pair).first,
                        ),
                        c"\":".as_ptr(),
                    );
                    serialize_to_string_stringstream(str_, &raw const (*pair).second);
                    i = i.wrapping_add(1);
                    if i < JsonObject::size(JsonValue::to_object(value)) {
                        print_str(
                            (str_ as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                            c",".as_ptr(),
                        );
                    }
                    MapConstIteratorJsonValue::inc(&raw mut begin);
                }
            }
            print_str((str_ as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream, c"}".as_ptr());
        }
        JsonValue::ARRAY => {
            print_str((str_ as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream, c"[".as_ptr());
            let mut i: usize = 0;
            {
                let range: *const JsonArray = JsonValue::to_array(value);
                for element in rt::each(JsonArray::begin(range).__i, JsonArray::end(range).__i) {
                    serialize_to_string_stringstream(str_, element);
                    i = i.wrapping_add(1);
                    if i < JsonArray::size(JsonValue::to_array(value)) {
                        print_str(
                            (str_ as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                            c",".as_ptr(),
                        );
                    }
                }
            }
            print_str((str_ as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream, c"]".as_ptr());
        }
        _ => {}
    }
}

pub unsafe fn serialize_to_string(ret: *mut string, value: *const JsonValue) {
    rt::local!(result, stringstream);
    stringstream::construct(result);
    let _result = rt::guard(result);
    serialize_to_string_stringstream(result, value);
    stringstream::str(ret, result);
}
