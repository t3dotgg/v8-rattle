// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/torque/ls/json.cc, src/torque/ls/json.h

use crate::include::v8_maybe::{New, NewWithZone};
use crate::lib::map::{JsonObject, MapConstIteratorJsonValue, ne_tree_const_iterator};
use crate::lib::memory::{default_delete, make_unique_with_args_4, unique_ptr};
use crate::lib::ostream::{ostream, print_str, print_string};
use crate::lib::sstream::stringstream;
use crate::lib::string::string;
use crate::lib::utility::pair;
use crate::lib::vector::JsonArray;
use crate::src::base::logging::{check, v8_fatal};
use crate::src::torque::copies::lib::memory::make_unique_json_object;
use crate::src::torque::utils::string_literal_quote;
use rt::offset_of;
use rt::{Place as _, Ptr, Text as _};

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
    pub unsafe fn destroy(&self) {
        self.array.destroy::<(), (), (), ()>();
        self.object.destroy::<(), (), (), ()>();
        self.string.destroy();
    }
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
    pub unsafe fn new() -> Self {
        Self {
            tag: 0,
            number: 0.0,
            flag: false,
            string: string::new(),
            object: unique_ptr::new(),
            array: unique_ptr::new(),
        }
    }

    #[inline]
    pub unsafe fn new_move(other: Ptr<Self>) -> Self {
        Self {
            tag: other.tag,
            number: other.number,
            flag: other.flag,
            string: string::new_move(other.string.p()),
            object: unique_ptr::new_move(other.object.p()),
            array: unique_ptr::new_move(other.array.p()),
        }
    }

    #[inline]
    pub unsafe fn assign_move(&self, other: Ptr<Self>) -> Ptr<Self> {
        self.m().tag = other.tag;
        self.m().number = other.number;
        self.m().flag = other.flag;
        self.string.assign_move(other.string.p());
        self.object.assign_move::<(), (), ()>(other.object.p());
        self.array.assign_move::<(), (), ()>(other.array.p());
        self.p()
    }

    #[inline]
    pub unsafe fn from(ret: Ptr<Self>, number: f64) {
        *ret.m() = Self::new();
        let _result = rt::guard(ret);
        ret.m().tag = Self::NUMBER;
        ret.m().number = number;
        core::mem::forget(_result);
    }

    #[inline]
    pub unsafe fn from_json_object(ret: Ptr<Self>, object: Ptr<JsonObject>) {
        *ret.m() = Self::new();
        let _result = rt::guard(ret);
        ret.m().tag = Self::OBJECT;
        ret.object.assign_move::<(), (), ()>(Ptr::to(&mut rt::scoped(make_unique_json_object(object)).0));
        core::mem::forget(_result);
    }

    #[inline]
    pub unsafe fn from_bool(ret: Ptr<Self>, b: bool) {
        *ret.m() = Self::new();
        let _result = rt::guard(ret);
        ret.m().tag = Self::BOOL;
        ret.m().flag = b;
        core::mem::forget(_result);
    }

    #[inline]
    pub unsafe fn from_string(ret: Ptr<Self>, string: Ptr<string>) {
        *ret.m() = Self::new();
        let _result = rt::guard(ret);
        ret.m().tag = Self::STRING;
        ret.string.assign_str_str_2(string);
        core::mem::forget(_result);
    }

    #[inline]
    pub unsafe fn from_json_array(ret: Ptr<Self>, array: Ptr<JsonArray>) {
        *ret.m() = Self::new();
        let _result = rt::guard(ret);
        ret.m().tag = Self::ARRAY;
        ret.array.assign_move::<(), (), ()>(Ptr::to(&mut rt::scoped(make_unique_with_args_4::<JsonArray, _>(array)).0));
        core::mem::forget(_result);
    }

    #[inline]
    pub unsafe fn json_null(ret: Ptr<Self>) {
        *ret.m() = Self::new();
        let _result = rt::guard(ret);
        ret.m().tag = Self::IS_NULL;
        core::mem::forget(_result);
    }

    #[inline]
    pub unsafe fn is_number(&self) -> bool { self.tag == Self::NUMBER }

    #[inline]
    pub unsafe fn to_number(&self) -> f64 {
        rt::check!(self.is_number(), v8_fatal, c"IsNumber()");
        self.number
    }

    #[inline]
    pub unsafe fn is_bool(&self) -> bool { self.tag == Self::BOOL }

    #[inline]
    pub unsafe fn to_bool(&self) -> bool {
        rt::check!(self.is_bool(), v8_fatal, c"IsBool()");
        self.flag
    }

    #[inline]
    pub unsafe fn is_string(&self) -> bool { self.tag == Self::STRING }

    #[inline]
    pub unsafe fn to_string(&self) -> Ptr<string> {
        check!(self.is_string(), c"IsString()");
        self.string.p()
    }

    #[inline]
    pub unsafe fn is_object(&self) -> bool { self.object.to_bool() && self.tag == Self::OBJECT }

    #[inline]
    pub unsafe fn to_object(&self) -> Ptr<JsonObject> {
        check!(self.is_object(), c"IsObject()");
        self.object.deref()
    }

    #[inline]
    pub unsafe fn to_object_mut(&self) -> Ptr<JsonObject> {
        check!(self.is_object(), c"IsObject()");
        self.object.deref()
    }

    #[inline]
    pub unsafe fn is_array(&self) -> bool { self.array.to_bool() && self.tag == Self::ARRAY }

    #[inline]
    pub unsafe fn to_array(&self) -> Ptr<JsonArray> {
        check!(self.is_array(), c"IsArray()");
        self.array.deref()
    }

    #[inline]
    pub unsafe fn to_array_mut(&self) -> Ptr<JsonArray> {
        check!(self.is_array(), c"IsArray()");
        self.array.deref()
    }
}

impl rt::Destroy for JsonValue {
    #[inline(always)]
    unsafe fn destroy(this: *mut JsonValue) { JsonValue::destroy(&*this) }
}

rt::forward!(JsonValue as New: new() -> Self = Self::new);
rt::forward!(JsonValue as NewWithZone<Ptr<JsonValue>, false, (), (), (), false>: new(other: Ptr<JsonValue>) -> Self = Self::new_move);

pub unsafe fn serialize_to_string_stringstream(str_: Ptr<stringstream>, value: Ptr<JsonValue>) {
    match value.tag {
        JsonValue::NUMBER => {
            str_.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast::<ostream>().shl_f64(value.to_number());
        }
        JsonValue::STRING => {
            rt::temp!(t, string);
            print_string(str_.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(), {
                string_literal_quote(t.p(), value.to_string());
                t.live()
            });
        }
        JsonValue::IS_NULL => {
            print_str(str_.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(), c"null".p());
        }
        JsonValue::BOOL => {
            print_str(
                str_.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                if value.to_bool() { c"true".p() } else { c"false".p() },
            );
        }
        JsonValue::OBJECT => {
            print_str(str_.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(), c"{".p());
            let mut i: usize = 0;
            {
                let range: Ptr<JsonObject> = value.to_object();
                let begin: MapConstIteratorJsonValue = range.begin();
                let end: MapConstIteratorJsonValue = range.end();
                while ne_tree_const_iterator(begin, end) {
                    let pair: Ptr<pair<string, JsonValue>> = begin.deref();
                    print_str(
                        print_string(
                            print_str(str_.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(), c"\"".p()),
                            pair.first.p(),
                        ),
                        c"\":".p(),
                    );
                    serialize_to_string_stringstream(str_, pair.second.p());
                    i = i.wrapping_add(1);
                    if i < value.to_object().size() {
                        print_str(str_.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(), c",".p());
                    }
                    begin.inc();
                }
            }
            print_str(str_.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(), c"}".p());
        }
        JsonValue::ARRAY => {
            print_str(str_.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(), c"[".p());
            let mut i: usize = 0;
            {
                let range: Ptr<JsonArray> = value.to_array();
                for element in rt::each(range.begin().__i, range.end().__i) {
                    serialize_to_string_stringstream(str_, element);
                    i = i.wrapping_add(1);
                    if i < value.to_array().size() {
                        print_str(str_.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(), c",".p());
                    }
                }
            }
            print_str(str_.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(), c"]".p());
        }
        _ => {}
    }
}

pub unsafe fn serialize_to_string(ret: Ptr<string>, value: Ptr<JsonValue>) {
    rt::local!(result, stringstream);
    result.construct();
    let _result = rt::guard(result);
    serialize_to_string_stringstream(result, value);
    result.str(ret);
}
