// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From experimental/redline/core/environment.cc, experimental/redline/core/environment.h

use crate::experimental::redline::base::json_parser::JsonValue;
use crate::experimental::redline::copies::lib::__memory::unique_ptr::unique_ptr_Environment;
use crate::experimental::redline::copies::lib::__vector::vector::{
    vector_BuiltinFunction, vector_BuiltinGlobal, vector_BuiltinType, vector_DiscoveredApi, vector_DiscoveredMember,
    vector_DiscoveredSignatureEntry, vector_EnumList, vector_JsonValue, vector_NativeFunction, vector_OptionKey,
    vector_OptionsBag, vector_const_BuiltinGlobal_ptr, vector_pair_string_view_string_view,
};
use crate::experimental::redline::copies::lib::deque::deque_vector_ArgSpec;
use crate::experimental::redline::copies::lib::initializer_list::{
    initializer_list_BuiltinFunction, initializer_list_BuiltinGlobal, initializer_list_BuiltinType,
    initializer_list_NativeFunction,
};
use crate::experimental::redline::copies::lib::span::span_const_ArgSpec;
use crate::experimental::redline::core_::builder::{JsType, js_type};
use crate::lib::__memory::allocator::allocator_i8;
use crate::lib::deque::deque_string;
use crate::lib::initializer_list::initializer_list_string_view;
use crate::lib::string::{
    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753,
    op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3734, op_eq_i8_char_traits_i8_allocator_i8, string,
};
use crate::lib::string_view::{op_eq_i8_char_traits_i8_1, string_view};
use crate::src::copies::lib::__utility::pair::pair_string_view_string_view;
use crate::src::copies::lib::__vector::vector::{vector_f64, vector_string_view};
use crate::src::copies::lib::initializer_list::{initializer_list_f64, initializer_list_pair_string_view_string_view};

pub unsafe fn F(
    name: string_view,
    min_args: i32,
    max_args: i32,
    result: JsType,
    a0: JsType,
    a1: JsType,
    a2: JsType,
) -> BuiltinFunction {
    let mut f = BuiltinFunction {
        name,
        min_args,
        max_args,
        result,
        args: [js_type::kUnknown, js_type::kUnknown, js_type::kUnknown],
        params: span_const_ArgSpec::new(),
    };
    f.args[0] = a0;
    f.args[1] = a1;
    f.args[2] = a2;
    f
}

impl Environment {
    // static
    pub unsafe fn Default_() -> *const Self {
        if Environment_Default__instance_guard.begin() {
            let p_1 = rt::operator_new(size_of::<Self>()) as *mut Self;
            Self::ctor(p_1);
            *Environment_Default__instance.p() = p_1;
            Environment_Default__instance_guard.end();
        }
        *Environment_Default__instance.p()
    }
}

pub static Environment_Default__instance: rt::Global<*const Environment> = rt::Global::zeroed();

pub static Environment_Default__instance_guard: rt::StaticGuard = rt::StaticGuard::new();

impl Environment {
    pub unsafe fn ctor(this: *mut Self) {
        (*this).globals_ = vector_BuiltinGlobal::new();
        (*this).types_ = vector_BuiltinType::new();
        (*this).natives_ = vector_NativeFunction::new();
        (*this).property_names_ = vector_string_view::new();
        (*this).numbers_ = vector_f64::new();
        (*this).strings_ = vector_string_view::new();
        (*this).regexps_ = vector_pair_string_view_string_view::new();
        (*this).discovered_ = vector_DiscoveredApi::new();
        (*this).owned_strings_ = deque_string::__Cr_new_0b963();
        (*this).owned_params_ = deque_vector_ArgSpec::new();
        (*this).enums_ = vector_EnumList::new();
        (*this).options_ = vector_OptionsBag::new();
        (*this).discovered_signatures_ = vector_DiscoveredSignatureEntry::new();
        // --- values by type -------------------------------------------------------
        {
            rt::large_temp!(t_1, [BuiltinType; 16]);
            let a_2 = t_1.p() as *mut BuiltinType;
            (*a_2).type_ = js_type::kArray;
            let t_18: [BuiltinFunction; 35] = [
                F(
                    string_view { __data_: c"push".as_ptr(), __size_: 4 },
                    0,
                    3,
                    js_type::kNumber,
                    js_type::kUnknown,
                    js_type::kUnknown,
                    js_type::kUnknown,
                ),
                F(
                    string_view { __data_: c"pop".as_ptr(), __size_: 3 },
                    0,
                    0,
                    js_type::kUnknown,
                    js_type::kUnknown,
                    js_type::kUnknown,
                    js_type::kUnknown,
                ),
                F(
                    string_view { __data_: c"shift".as_ptr(), __size_: 5 },
                    0,
                    0,
                    js_type::kUnknown,
                    js_type::kUnknown,
                    js_type::kUnknown,
                    js_type::kUnknown,
                ),
                F(
                    string_view { __data_: c"unshift".as_ptr(), __size_: 7 },
                    0,
                    3,
                    js_type::kNumber,
                    js_type::kUnknown,
                    js_type::kUnknown,
                    js_type::kUnknown,
                ),
                F(
                    string_view { __data_: c"slice".as_ptr(), __size_: 5 },
                    0,
                    2,
                    js_type::kArray,
                    js_type::kNumber,
                    js_type::kNumber,
                    js_type::kUnknown,
                ),
                F(
                    string_view { __data_: c"splice".as_ptr(), __size_: 6 },
                    1,
                    3,
                    js_type::kArray,
                    js_type::kNumber,
                    js_type::kNumber,
                    js_type::kUnknown,
                ),
                F(
                    string_view { __data_: c"concat".as_ptr(), __size_: 6 },
                    0,
                    2,
                    js_type::kArray,
                    js_type::kUnknown,
                    js_type::kUnknown,
                    js_type::kUnknown,
                ),
                F(
                    string_view { __data_: c"join".as_ptr(), __size_: 4 },
                    0,
                    1,
                    js_type::kString,
                    js_type::kString,
                    js_type::kUnknown,
                    js_type::kUnknown,
                ),
                F(
                    string_view { __data_: c"reverse".as_ptr(), __size_: 7 },
                    0,
                    0,
                    js_type::kArray,
                    js_type::kUnknown,
                    js_type::kUnknown,
                    js_type::kUnknown,
                ),
                F(
                    string_view { __data_: c"sort".as_ptr(), __size_: 4 },
                    0,
                    1,
                    js_type::kArray,
                    js_type::kFunction,
                    js_type::kUnknown,
                    js_type::kUnknown,
                ),
                F(
                    string_view { __data_: c"indexOf".as_ptr(), __size_: 7 },
                    1,
                    2,
                    js_type::kNumber,
                    js_type::kUnknown,
                    js_type::kUnknown,
                    js_type::kUnknown,
                ),
                F(
                    string_view { __data_: c"includes".as_ptr(), __size_: 8 },
                    1,
                    2,
                    js_type::kBoolean,
                    js_type::kUnknown,
                    js_type::kUnknown,
                    js_type::kUnknown,
                ),
                F(
                    string_view { __data_: c"map".as_ptr(), __size_: 3 },
                    1,
                    2,
                    js_type::kArray,
                    js_type::kFunction,
                    js_type::kObject,
                    js_type::kUnknown,
                ),
                F(
                    string_view { __data_: c"filter".as_ptr(), __size_: 6 },
                    1,
                    2,
                    js_type::kArray,
                    js_type::kFunction,
                    js_type::kObject,
                    js_type::kUnknown,
                ),
                F(
                    string_view { __data_: c"forEach".as_ptr(), __size_: 7 },
                    1,
                    2,
                    js_type::kNullish,
                    js_type::kFunction,
                    js_type::kObject,
                    js_type::kUnknown,
                ),
                F(
                    string_view { __data_: c"reduce".as_ptr(), __size_: 6 },
                    1,
                    2,
                    js_type::kUnknown,
                    js_type::kFunction,
                    js_type::kUnknown,
                    js_type::kUnknown,
                ),
                F(
                    string_view { __data_: c"some".as_ptr(), __size_: 4 },
                    1,
                    2,
                    js_type::kBoolean,
                    js_type::kFunction,
                    js_type::kObject,
                    js_type::kUnknown,
                ),
                F(
                    string_view { __data_: c"every".as_ptr(), __size_: 5 },
                    1,
                    2,
                    js_type::kBoolean,
                    js_type::kFunction,
                    js_type::kObject,
                    js_type::kUnknown,
                ),
                F(
                    string_view { __data_: c"find".as_ptr(), __size_: 4 },
                    1,
                    2,
                    js_type::kUnknown,
                    js_type::kFunction,
                    js_type::kObject,
                    js_type::kUnknown,
                ),
                F(
                    string_view { __data_: c"findIndex".as_ptr(), __size_: 9 },
                    1,
                    2,
                    js_type::kNumber,
                    js_type::kFunction,
                    js_type::kObject,
                    js_type::kUnknown,
                ),
                F(
                    string_view { __data_: c"findLast".as_ptr(), __size_: 8 },
                    1,
                    2,
                    js_type::kUnknown,
                    js_type::kFunction,
                    js_type::kObject,
                    js_type::kUnknown,
                ),
                F(
                    string_view { __data_: c"findLastIndex".as_ptr(), __size_: 13 },
                    1,
                    2,
                    js_type::kNumber,
                    js_type::kFunction,
                    js_type::kObject,
                    js_type::kUnknown,
                ),
                F(
                    string_view { __data_: c"fill".as_ptr(), __size_: 4 },
                    1,
                    3,
                    js_type::kArray,
                    js_type::kUnknown,
                    js_type::kNumber,
                    js_type::kNumber,
                ),
                F(
                    string_view { __data_: c"flat".as_ptr(), __size_: 4 },
                    0,
                    1,
                    js_type::kArray,
                    js_type::kNumber,
                    js_type::kUnknown,
                    js_type::kUnknown,
                ),
                F(
                    string_view { __data_: c"flatMap".as_ptr(), __size_: 7 },
                    1,
                    2,
                    js_type::kArray,
                    js_type::kFunction,
                    js_type::kObject,
                    js_type::kUnknown,
                ),
                F(
                    string_view { __data_: c"at".as_ptr(), __size_: 2 },
                    1,
                    1,
                    js_type::kUnknown,
                    js_type::kNumber,
                    js_type::kUnknown,
                    js_type::kUnknown,
                ),
                F(
                    string_view { __data_: c"keys".as_ptr(), __size_: 4 },
                    0,
                    0,
                    js_type::kObject,
                    js_type::kUnknown,
                    js_type::kUnknown,
                    js_type::kUnknown,
                ),
                F(
                    string_view { __data_: c"values".as_ptr(), __size_: 6 },
                    0,
                    0,
                    js_type::kObject,
                    js_type::kUnknown,
                    js_type::kUnknown,
                    js_type::kUnknown,
                ),
                F(
                    string_view { __data_: c"entries".as_ptr(), __size_: 7 },
                    0,
                    0,
                    js_type::kObject,
                    js_type::kUnknown,
                    js_type::kUnknown,
                    js_type::kUnknown,
                ),
                F(
                    string_view { __data_: c"copyWithin".as_ptr(), __size_: 10 },
                    2,
                    3,
                    js_type::kArray,
                    js_type::kNumber,
                    js_type::kNumber,
                    js_type::kUnknown,
                ),
                F(
                    string_view { __data_: c"lastIndexOf".as_ptr(), __size_: 11 },
                    1,
                    1,
                    js_type::kNumber,
                    js_type::kUnknown,
                    js_type::kUnknown,
                    js_type::kUnknown,
                ),
                F(
                    string_view { __data_: c"toString".as_ptr(), __size_: 8 },
                    0,
                    0,
                    js_type::kString,
                    js_type::kUnknown,
                    js_type::kUnknown,
                    js_type::kUnknown,
                ),
                F(
                    string_view { __data_: c"toSorted".as_ptr(), __size_: 8 },
                    0,
                    1,
                    js_type::kArray,
                    js_type::kFunction,
                    js_type::kUnknown,
                    js_type::kUnknown,
                ),
                F(
                    string_view { __data_: c"toReversed".as_ptr(), __size_: 10 },
                    0,
                    0,
                    js_type::kArray,
                    js_type::kUnknown,
                    js_type::kUnknown,
                    js_type::kUnknown,
                ),
                F(
                    string_view { __data_: c"with".as_ptr(), __size_: 4 },
                    2,
                    2,
                    js_type::kArray,
                    js_type::kNumber,
                    js_type::kUnknown,
                    js_type::kUnknown,
                ),
            ];
            vector_BuiltinFunction::ctor_initializer_list_BuiltinFunction(
                &raw mut (*a_2).methods,
                initializer_list_BuiltinFunction { __begin_: &raw const t_18 as *const BuiltinFunction, __size_: 35 },
            );
            let t_19: [string_view; 4] = [
                string_view { __data_: c"length".as_ptr(), __size_: 6 },
                string_view { __data_: c"0".as_ptr(), __size_: 1 },
                string_view { __data_: c"1".as_ptr(), __size_: 1 },
                string_view { __data_: c"constructor".as_ptr(), __size_: 11 },
            ];
            vector_string_view::ctor_initializer_list_string_view(
                &raw mut (*a_2).properties,
                initializer_list_string_view { __begin_: &raw const t_19 as *const string_view, __size_: 4 },
            );
            (*a_2).writable = vector_string_view::new();
            let v_3 = a_2.add(1);
            (*v_3).type_ = js_type::kString;
            let t_20: [BuiltinFunction; 29] = [
                F(
                    string_view { __data_: c"charAt".as_ptr(), __size_: 6 },
                    1,
                    1,
                    js_type::kString,
                    js_type::kNumber,
                    js_type::kUnknown,
                    js_type::kUnknown,
                ),
                F(
                    string_view { __data_: c"charCodeAt".as_ptr(), __size_: 10 },
                    1,
                    1,
                    js_type::kNumber,
                    js_type::kNumber,
                    js_type::kUnknown,
                    js_type::kUnknown,
                ),
                F(
                    string_view { __data_: c"codePointAt".as_ptr(), __size_: 11 },
                    1,
                    1,
                    js_type::kNumber,
                    js_type::kNumber,
                    js_type::kUnknown,
                    js_type::kUnknown,
                ),
                F(
                    string_view { __data_: c"concat".as_ptr(), __size_: 6 },
                    1,
                    2,
                    js_type::kString,
                    js_type::kString,
                    js_type::kUnknown,
                    js_type::kUnknown,
                ),
                F(
                    string_view { __data_: c"indexOf".as_ptr(), __size_: 7 },
                    1,
                    2,
                    js_type::kNumber,
                    js_type::kString,
                    js_type::kUnknown,
                    js_type::kUnknown,
                ),
                F(
                    string_view { __data_: c"includes".as_ptr(), __size_: 8 },
                    1,
                    1,
                    js_type::kBoolean,
                    js_type::kString,
                    js_type::kUnknown,
                    js_type::kUnknown,
                ),
                F(
                    string_view { __data_: c"startsWith".as_ptr(), __size_: 10 },
                    1,
                    1,
                    js_type::kBoolean,
                    js_type::kString,
                    js_type::kUnknown,
                    js_type::kUnknown,
                ),
                F(
                    string_view { __data_: c"endsWith".as_ptr(), __size_: 8 },
                    1,
                    1,
                    js_type::kBoolean,
                    js_type::kString,
                    js_type::kUnknown,
                    js_type::kUnknown,
                ),
                F(
                    string_view { __data_: c"slice".as_ptr(), __size_: 5 },
                    1,
                    2,
                    js_type::kString,
                    js_type::kNumber,
                    js_type::kNumber,
                    js_type::kUnknown,
                ),
                F(
                    string_view { __data_: c"substring".as_ptr(), __size_: 9 },
                    1,
                    2,
                    js_type::kString,
                    js_type::kNumber,
                    js_type::kNumber,
                    js_type::kUnknown,
                ),
                F(
                    string_view { __data_: c"substr".as_ptr(), __size_: 6 },
                    1,
                    2,
                    js_type::kString,
                    js_type::kNumber,
                    js_type::kNumber,
                    js_type::kUnknown,
                ),
                F(
                    string_view { __data_: c"split".as_ptr(), __size_: 5 },
                    0,
                    2,
                    js_type::kArray,
                    js_type::kString,
                    js_type::kNumber,
                    js_type::kUnknown,
                ),
                F(
                    string_view { __data_: c"replace".as_ptr(), __size_: 7 },
                    2,
                    2,
                    js_type::kString,
                    js_type::kUnknown,
                    js_type::kUnknown,
                    js_type::kUnknown,
                ),
                F(
                    string_view { __data_: c"replaceAll".as_ptr(), __size_: 10 },
                    2,
                    2,
                    js_type::kString,
                    js_type::kString,
                    js_type::kString,
                    js_type::kUnknown,
                ),
                F(
                    string_view { __data_: c"repeat".as_ptr(), __size_: 6 },
                    1,
                    1,
                    js_type::kString,
                    js_type::kNumber,
                    js_type::kUnknown,
                    js_type::kUnknown,
                ),
                F(
                    string_view { __data_: c"padStart".as_ptr(), __size_: 8 },
                    1,
                    2,
                    js_type::kString,
                    js_type::kNumber,
                    js_type::kString,
                    js_type::kUnknown,
                ),
                F(
                    string_view { __data_: c"padEnd".as_ptr(), __size_: 6 },
                    1,
                    2,
                    js_type::kString,
                    js_type::kNumber,
                    js_type::kString,
                    js_type::kUnknown,
                ),
                F(
                    string_view { __data_: c"trim".as_ptr(), __size_: 4 },
                    0,
                    0,
                    js_type::kString,
                    js_type::kUnknown,
                    js_type::kUnknown,
                    js_type::kUnknown,
                ),
                F(
                    string_view { __data_: c"toUpperCase".as_ptr(), __size_: 11 },
                    0,
                    0,
                    js_type::kString,
                    js_type::kUnknown,
                    js_type::kUnknown,
                    js_type::kUnknown,
                ),
                F(
                    string_view { __data_: c"toLowerCase".as_ptr(), __size_: 11 },
                    0,
                    0,
                    js_type::kString,
                    js_type::kUnknown,
                    js_type::kUnknown,
                    js_type::kUnknown,
                ),
                F(
                    string_view { __data_: c"at".as_ptr(), __size_: 2 },
                    1,
                    1,
                    js_type::kString,
                    js_type::kNumber,
                    js_type::kUnknown,
                    js_type::kUnknown,
                ),
                F(
                    string_view { __data_: c"match".as_ptr(), __size_: 5 },
                    1,
                    1,
                    js_type::kUnknown,
                    js_type::kRegExp,
                    js_type::kUnknown,
                    js_type::kUnknown,
                ),
                F(
                    string_view { __data_: c"matchAll".as_ptr(), __size_: 8 },
                    1,
                    1,
                    js_type::kObject,
                    js_type::kRegExp,
                    js_type::kUnknown,
                    js_type::kUnknown,
                ),
                F(
                    string_view { __data_: c"search".as_ptr(), __size_: 6 },
                    1,
                    1,
                    js_type::kNumber,
                    js_type::kRegExp,
                    js_type::kUnknown,
                    js_type::kUnknown,
                ),
                F(
                    string_view { __data_: c"localeCompare".as_ptr(), __size_: 13 },
                    1,
                    1,
                    js_type::kNumber,
                    js_type::kString,
                    js_type::kUnknown,
                    js_type::kUnknown,
                ),
                F(
                    string_view { __data_: c"normalize".as_ptr(), __size_: 9 },
                    0,
                    1,
                    js_type::kString,
                    js_type::kUnknown,
                    js_type::kUnknown,
                    js_type::kUnknown,
                ),
                F(
                    string_view { __data_: c"valueOf".as_ptr(), __size_: 7 },
                    0,
                    0,
                    js_type::kString,
                    js_type::kUnknown,
                    js_type::kUnknown,
                    js_type::kUnknown,
                ),
                F(
                    string_view { __data_: c"toString".as_ptr(), __size_: 8 },
                    0,
                    0,
                    js_type::kString,
                    js_type::kUnknown,
                    js_type::kUnknown,
                    js_type::kUnknown,
                ),
                F(
                    string_view { __data_: c"isWellFormed".as_ptr(), __size_: 12 },
                    0,
                    0,
                    js_type::kBoolean,
                    js_type::kUnknown,
                    js_type::kUnknown,
                    js_type::kUnknown,
                ),
            ];
            vector_BuiltinFunction::ctor_initializer_list_BuiltinFunction(
                &raw mut (*v_3).methods,
                initializer_list_BuiltinFunction { __begin_: &raw const t_20 as *const BuiltinFunction, __size_: 29 },
            );
            let t_21: [string_view; 3] = [
                string_view { __data_: c"length".as_ptr(), __size_: 6 },
                string_view { __data_: c"0".as_ptr(), __size_: 1 },
                string_view { __data_: c"constructor".as_ptr(), __size_: 11 },
            ];
            vector_string_view::ctor_initializer_list_string_view(
                &raw mut (*v_3).properties,
                initializer_list_string_view { __begin_: &raw const t_21 as *const string_view, __size_: 3 },
            );
            (*v_3).writable = vector_string_view::new();
            let v_4 = a_2.add(2);
            (*v_4).type_ = js_type::kNumber;
            let t_22: [BuiltinFunction; 5] = [
                F(
                    string_view { __data_: c"toString".as_ptr(), __size_: 8 },
                    0,
                    1,
                    js_type::kString,
                    js_type::kNumber,
                    js_type::kUnknown,
                    js_type::kUnknown,
                ),
                F(
                    string_view { __data_: c"toFixed".as_ptr(), __size_: 7 },
                    0,
                    1,
                    js_type::kString,
                    js_type::kNumber,
                    js_type::kUnknown,
                    js_type::kUnknown,
                ),
                F(
                    string_view { __data_: c"toPrecision".as_ptr(), __size_: 11 },
                    0,
                    1,
                    js_type::kString,
                    js_type::kNumber,
                    js_type::kUnknown,
                    js_type::kUnknown,
                ),
                F(
                    string_view { __data_: c"toExponential".as_ptr(), __size_: 13 },
                    0,
                    1,
                    js_type::kString,
                    js_type::kNumber,
                    js_type::kUnknown,
                    js_type::kUnknown,
                ),
                F(
                    string_view { __data_: c"valueOf".as_ptr(), __size_: 7 },
                    0,
                    0,
                    js_type::kNumber,
                    js_type::kUnknown,
                    js_type::kUnknown,
                    js_type::kUnknown,
                ),
            ];
            vector_BuiltinFunction::ctor_initializer_list_BuiltinFunction(
                &raw mut (*v_4).methods,
                initializer_list_BuiltinFunction { __begin_: &raw const t_22 as *const BuiltinFunction, __size_: 5 },
            );
            (*v_4).properties = vector_string_view::new();
            (*v_4).writable = vector_string_view::new();
            let v_5 = a_2.add(3);
            (*v_5).type_ = js_type::kBigInt;
            let t_23: [BuiltinFunction; 2] = [
                F(
                    string_view { __data_: c"toString".as_ptr(), __size_: 8 },
                    0,
                    1,
                    js_type::kString,
                    js_type::kNumber,
                    js_type::kUnknown,
                    js_type::kUnknown,
                ),
                F(
                    string_view { __data_: c"valueOf".as_ptr(), __size_: 7 },
                    0,
                    0,
                    js_type::kBigInt,
                    js_type::kUnknown,
                    js_type::kUnknown,
                    js_type::kUnknown,
                ),
            ];
            vector_BuiltinFunction::ctor_initializer_list_BuiltinFunction(
                &raw mut (*v_5).methods,
                initializer_list_BuiltinFunction { __begin_: &raw const t_23 as *const BuiltinFunction, __size_: 2 },
            );
            (*v_5).properties = vector_string_view::new();
            (*v_5).writable = vector_string_view::new();
            let v_6 = a_2.add(4);
            (*v_6).type_ = js_type::kObject;
            let t_24: [BuiltinFunction; 5] = [
                F(
                    string_view { __data_: c"hasOwnProperty".as_ptr(), __size_: 14 },
                    1,
                    1,
                    js_type::kBoolean,
                    js_type::kString,
                    js_type::kUnknown,
                    js_type::kUnknown,
                ),
                F(
                    string_view { __data_: c"toString".as_ptr(), __size_: 8 },
                    0,
                    0,
                    js_type::kString,
                    js_type::kUnknown,
                    js_type::kUnknown,
                    js_type::kUnknown,
                ),
                F(
                    string_view { __data_: c"valueOf".as_ptr(), __size_: 7 },
                    0,
                    0,
                    js_type::kUnknown,
                    js_type::kUnknown,
                    js_type::kUnknown,
                    js_type::kUnknown,
                ),
                F(
                    string_view { __data_: c"isPrototypeOf".as_ptr(), __size_: 13 },
                    1,
                    1,
                    js_type::kBoolean,
                    js_type::kUnknown,
                    js_type::kUnknown,
                    js_type::kUnknown,
                ),
                F(
                    string_view { __data_: c"propertyIsEnumerable".as_ptr(), __size_: 20 },
                    1,
                    1,
                    js_type::kBoolean,
                    js_type::kString,
                    js_type::kUnknown,
                    js_type::kUnknown,
                ),
            ];
            vector_BuiltinFunction::ctor_initializer_list_BuiltinFunction(
                &raw mut (*v_6).methods,
                initializer_list_BuiltinFunction { __begin_: &raw const t_24 as *const BuiltinFunction, __size_: 5 },
            );
            let t_25: [string_view; 13] = [
                string_view { __data_: c"a".as_ptr(), __size_: 1 },
                string_view { __data_: c"b".as_ptr(), __size_: 1 },
                string_view { __data_: c"c".as_ptr(), __size_: 1 },
                string_view { __data_: c"x".as_ptr(), __size_: 1 },
                string_view { __data_: c"y".as_ptr(), __size_: 1 },
                string_view { __data_: c"length".as_ptr(), __size_: 6 },
                string_view { __data_: c"constructor".as_ptr(), __size_: 11 },
                string_view { __data_: c"__proto__".as_ptr(), __size_: 9 },
                string_view { __data_: c"valueOf".as_ptr(), __size_: 7 },
                string_view { __data_: c"toString".as_ptr(), __size_: 8 },
                string_view { __data_: c"0".as_ptr(), __size_: 1 },
                string_view { __data_: c"1".as_ptr(), __size_: 1 },
                string_view { __data_: c"name".as_ptr(), __size_: 4 },
            ];
            vector_string_view::ctor_initializer_list_string_view(
                &raw mut (*v_6).properties,
                initializer_list_string_view { __begin_: &raw const t_25 as *const string_view, __size_: 13 },
            );
            (*v_6).writable = vector_string_view::new();
            let v_7 = a_2.add(5);
            (*v_7).type_ = js_type::kFunction;
            let t_26: [BuiltinFunction; 4] = [
                F(
                    string_view { __data_: c"call".as_ptr(), __size_: 4 },
                    0,
                    3,
                    js_type::kUnknown,
                    js_type::kUnknown,
                    js_type::kUnknown,
                    js_type::kUnknown,
                ),
                F(
                    string_view { __data_: c"apply".as_ptr(), __size_: 5 },
                    0,
                    2,
                    js_type::kUnknown,
                    js_type::kUnknown,
                    js_type::kArray,
                    js_type::kUnknown,
                ),
                F(
                    string_view { __data_: c"bind".as_ptr(), __size_: 4 },
                    0,
                    2,
                    js_type::kFunction,
                    js_type::kUnknown,
                    js_type::kUnknown,
                    js_type::kUnknown,
                ),
                F(
                    string_view { __data_: c"toString".as_ptr(), __size_: 8 },
                    0,
                    0,
                    js_type::kString,
                    js_type::kUnknown,
                    js_type::kUnknown,
                    js_type::kUnknown,
                ),
            ];
            vector_BuiltinFunction::ctor_initializer_list_BuiltinFunction(
                &raw mut (*v_7).methods,
                initializer_list_BuiltinFunction { __begin_: &raw const t_26 as *const BuiltinFunction, __size_: 4 },
            );
            let t_27: [string_view; 3] = [
                string_view { __data_: c"length".as_ptr(), __size_: 6 },
                string_view { __data_: c"name".as_ptr(), __size_: 4 },
                string_view { __data_: c"prototype".as_ptr(), __size_: 9 },
            ];
            vector_string_view::ctor_initializer_list_string_view(
                &raw mut (*v_7).properties,
                initializer_list_string_view { __begin_: &raw const t_27 as *const string_view, __size_: 3 },
            );
            (*v_7).writable = vector_string_view::new();
            let v_8 = a_2.add(6);
            (*v_8).type_ = js_type::kClass;
            let t_28: [BuiltinFunction; 1] = [F(
                string_view { __data_: c"toString".as_ptr(), __size_: 8 },
                0,
                0,
                js_type::kString,
                js_type::kUnknown,
                js_type::kUnknown,
                js_type::kUnknown,
            )];
            vector_BuiltinFunction::ctor_initializer_list_BuiltinFunction(
                &raw mut (*v_8).methods,
                initializer_list_BuiltinFunction { __begin_: &raw const t_28 as *const BuiltinFunction, __size_: 1 },
            );
            let t_29: [string_view; 3] = [
                string_view { __data_: c"prototype".as_ptr(), __size_: 9 },
                string_view { __data_: c"name".as_ptr(), __size_: 4 },
                string_view { __data_: c"length".as_ptr(), __size_: 6 },
            ];
            vector_string_view::ctor_initializer_list_string_view(
                &raw mut (*v_8).properties,
                initializer_list_string_view { __begin_: &raw const t_29 as *const string_view, __size_: 3 },
            );
            (*v_8).writable = vector_string_view::new();
            let v_9 = a_2.add(7);
            (*v_9).type_ = js_type::kRegExp;
            let t_30: [BuiltinFunction; 3] = [
                F(
                    string_view { __data_: c"test".as_ptr(), __size_: 4 },
                    1,
                    1,
                    js_type::kBoolean,
                    js_type::kString,
                    js_type::kUnknown,
                    js_type::kUnknown,
                ),
                F(
                    string_view { __data_: c"exec".as_ptr(), __size_: 4 },
                    1,
                    1,
                    js_type::kUnknown,
                    js_type::kString,
                    js_type::kUnknown,
                    js_type::kUnknown,
                ),
                F(
                    string_view { __data_: c"toString".as_ptr(), __size_: 8 },
                    0,
                    0,
                    js_type::kString,
                    js_type::kUnknown,
                    js_type::kUnknown,
                    js_type::kUnknown,
                ),
            ];
            vector_BuiltinFunction::ctor_initializer_list_BuiltinFunction(
                &raw mut (*v_9).methods,
                initializer_list_BuiltinFunction { __begin_: &raw const t_30 as *const BuiltinFunction, __size_: 3 },
            );
            let t_31: [string_view; 5] = [
                string_view { __data_: c"lastIndex".as_ptr(), __size_: 9 },
                string_view { __data_: c"source".as_ptr(), __size_: 6 },
                string_view { __data_: c"flags".as_ptr(), __size_: 5 },
                string_view { __data_: c"global".as_ptr(), __size_: 6 },
                string_view { __data_: c"sticky".as_ptr(), __size_: 6 },
            ];
            vector_string_view::ctor_initializer_list_string_view(
                &raw mut (*v_9).properties,
                initializer_list_string_view { __begin_: &raw const t_31 as *const string_view, __size_: 5 },
            );
            (*v_9).writable = vector_string_view::new();
            let v_10 = a_2.add(8);
            (*v_10).type_ = js_type::kMap;
            let t_32: [BuiltinFunction; 9] = [
                F(
                    string_view { __data_: c"get".as_ptr(), __size_: 3 },
                    1,
                    1,
                    js_type::kUnknown,
                    js_type::kUnknown,
                    js_type::kUnknown,
                    js_type::kUnknown,
                ),
                F(
                    string_view { __data_: c"set".as_ptr(), __size_: 3 },
                    2,
                    2,
                    js_type::kMap,
                    js_type::kUnknown,
                    js_type::kUnknown,
                    js_type::kUnknown,
                ),
                F(
                    string_view { __data_: c"has".as_ptr(), __size_: 3 },
                    1,
                    1,
                    js_type::kBoolean,
                    js_type::kUnknown,
                    js_type::kUnknown,
                    js_type::kUnknown,
                ),
                F(
                    string_view { __data_: c"delete".as_ptr(), __size_: 6 },
                    1,
                    1,
                    js_type::kBoolean,
                    js_type::kUnknown,
                    js_type::kUnknown,
                    js_type::kUnknown,
                ),
                F(
                    string_view { __data_: c"clear".as_ptr(), __size_: 5 },
                    0,
                    0,
                    js_type::kNullish,
                    js_type::kUnknown,
                    js_type::kUnknown,
                    js_type::kUnknown,
                ),
                F(
                    string_view { __data_: c"keys".as_ptr(), __size_: 4 },
                    0,
                    0,
                    js_type::kObject,
                    js_type::kUnknown,
                    js_type::kUnknown,
                    js_type::kUnknown,
                ),
                F(
                    string_view { __data_: c"values".as_ptr(), __size_: 6 },
                    0,
                    0,
                    js_type::kObject,
                    js_type::kUnknown,
                    js_type::kUnknown,
                    js_type::kUnknown,
                ),
                F(
                    string_view { __data_: c"entries".as_ptr(), __size_: 7 },
                    0,
                    0,
                    js_type::kObject,
                    js_type::kUnknown,
                    js_type::kUnknown,
                    js_type::kUnknown,
                ),
                F(
                    string_view { __data_: c"forEach".as_ptr(), __size_: 7 },
                    1,
                    2,
                    js_type::kNullish,
                    js_type::kFunction,
                    js_type::kObject,
                    js_type::kUnknown,
                ),
            ];
            vector_BuiltinFunction::ctor_initializer_list_BuiltinFunction(
                &raw mut (*v_10).methods,
                initializer_list_BuiltinFunction { __begin_: &raw const t_32 as *const BuiltinFunction, __size_: 9 },
            );
            let t_33: [string_view; 1] = [string_view { __data_: c"size".as_ptr(), __size_: 4 }];
            vector_string_view::ctor_initializer_list_string_view(
                &raw mut (*v_10).properties,
                initializer_list_string_view { __begin_: &raw const t_33 as *const string_view, __size_: 1 },
            );
            (*v_10).writable = vector_string_view::new();
            let v_11 = a_2.add(9);
            (*v_11).type_ = js_type::kSet;
            let t_34: [BuiltinFunction; 8] = [
                F(
                    string_view { __data_: c"add".as_ptr(), __size_: 3 },
                    1,
                    1,
                    js_type::kSet,
                    js_type::kUnknown,
                    js_type::kUnknown,
                    js_type::kUnknown,
                ),
                F(
                    string_view { __data_: c"has".as_ptr(), __size_: 3 },
                    1,
                    1,
                    js_type::kBoolean,
                    js_type::kUnknown,
                    js_type::kUnknown,
                    js_type::kUnknown,
                ),
                F(
                    string_view { __data_: c"delete".as_ptr(), __size_: 6 },
                    1,
                    1,
                    js_type::kBoolean,
                    js_type::kUnknown,
                    js_type::kUnknown,
                    js_type::kUnknown,
                ),
                F(
                    string_view { __data_: c"clear".as_ptr(), __size_: 5 },
                    0,
                    0,
                    js_type::kNullish,
                    js_type::kUnknown,
                    js_type::kUnknown,
                    js_type::kUnknown,
                ),
                F(
                    string_view { __data_: c"values".as_ptr(), __size_: 6 },
                    0,
                    0,
                    js_type::kObject,
                    js_type::kUnknown,
                    js_type::kUnknown,
                    js_type::kUnknown,
                ),
                F(
                    string_view { __data_: c"forEach".as_ptr(), __size_: 7 },
                    1,
                    2,
                    js_type::kNullish,
                    js_type::kFunction,
                    js_type::kObject,
                    js_type::kUnknown,
                ),
                F(
                    string_view { __data_: c"union".as_ptr(), __size_: 5 },
                    1,
                    1,
                    js_type::kSet,
                    js_type::kSet,
                    js_type::kUnknown,
                    js_type::kUnknown,
                ),
                F(
                    string_view { __data_: c"intersection".as_ptr(), __size_: 12 },
                    1,
                    1,
                    js_type::kSet,
                    js_type::kSet,
                    js_type::kUnknown,
                    js_type::kUnknown,
                ),
            ];
            vector_BuiltinFunction::ctor_initializer_list_BuiltinFunction(
                &raw mut (*v_11).methods,
                initializer_list_BuiltinFunction { __begin_: &raw const t_34 as *const BuiltinFunction, __size_: 8 },
            );
            let t_35: [string_view; 1] = [string_view { __data_: c"size".as_ptr(), __size_: 4 }];
            vector_string_view::ctor_initializer_list_string_view(
                &raw mut (*v_11).properties,
                initializer_list_string_view { __begin_: &raw const t_35 as *const string_view, __size_: 1 },
            );
            (*v_11).writable = vector_string_view::new();
            let v_12 = a_2.add(10);
            (*v_12).type_ = js_type::kPromise;
            let t_36: [BuiltinFunction; 3] = [
                F(
                    string_view { __data_: c"then".as_ptr(), __size_: 4 },
                    1,
                    2,
                    js_type::kPromise,
                    js_type::kFunction,
                    js_type::kFunction,
                    js_type::kUnknown,
                ),
                F(
                    string_view { __data_: c"catch".as_ptr(), __size_: 5 },
                    1,
                    1,
                    js_type::kPromise,
                    js_type::kFunction,
                    js_type::kUnknown,
                    js_type::kUnknown,
                ),
                F(
                    string_view { __data_: c"finally".as_ptr(), __size_: 7 },
                    1,
                    1,
                    js_type::kPromise,
                    js_type::kFunction,
                    js_type::kUnknown,
                    js_type::kUnknown,
                ),
            ];
            vector_BuiltinFunction::ctor_initializer_list_BuiltinFunction(
                &raw mut (*v_12).methods,
                initializer_list_BuiltinFunction { __begin_: &raw const t_36 as *const BuiltinFunction, __size_: 3 },
            );
            (*v_12).properties = vector_string_view::new();
            (*v_12).writable = vector_string_view::new();
            let v_13 = a_2.add(11);
            (*v_13).type_ = js_type::kTypedArray;
            let t_37: [BuiltinFunction; 11] = [
                F(
                    string_view { __data_: c"fill".as_ptr(), __size_: 4 },
                    1,
                    3,
                    js_type::kTypedArray,
                    js_type::kNumber,
                    js_type::kNumber,
                    js_type::kNumber,
                ),
                F(
                    string_view { __data_: c"set".as_ptr(), __size_: 3 },
                    1,
                    2,
                    js_type::kNullish,
                    js_type::kArray,
                    js_type::kNumber,
                    js_type::kUnknown,
                ),
                F(
                    string_view { __data_: c"subarray".as_ptr(), __size_: 8 },
                    0,
                    2,
                    js_type::kTypedArray,
                    js_type::kNumber,
                    js_type::kNumber,
                    js_type::kUnknown,
                ),
                F(
                    string_view { __data_: c"slice".as_ptr(), __size_: 5 },
                    0,
                    2,
                    js_type::kTypedArray,
                    js_type::kNumber,
                    js_type::kNumber,
                    js_type::kUnknown,
                ),
                F(
                    string_view { __data_: c"map".as_ptr(), __size_: 3 },
                    1,
                    2,
                    js_type::kTypedArray,
                    js_type::kFunction,
                    js_type::kObject,
                    js_type::kUnknown,
                ),
                F(
                    string_view { __data_: c"sort".as_ptr(), __size_: 4 },
                    0,
                    1,
                    js_type::kTypedArray,
                    js_type::kUnknown,
                    js_type::kUnknown,
                    js_type::kUnknown,
                ),
                F(
                    string_view { __data_: c"indexOf".as_ptr(), __size_: 7 },
                    1,
                    1,
                    js_type::kNumber,
                    js_type::kNumber,
                    js_type::kUnknown,
                    js_type::kUnknown,
                ),
                F(
                    string_view { __data_: c"join".as_ptr(), __size_: 4 },
                    0,
                    1,
                    js_type::kString,
                    js_type::kUnknown,
                    js_type::kUnknown,
                    js_type::kUnknown,
                ),
                F(
                    string_view { __data_: c"reverse".as_ptr(), __size_: 7 },
                    0,
                    0,
                    js_type::kTypedArray,
                    js_type::kUnknown,
                    js_type::kUnknown,
                    js_type::kUnknown,
                ),
                F(
                    string_view { __data_: c"at".as_ptr(), __size_: 2 },
                    1,
                    1,
                    js_type::kNumber,
                    js_type::kNumber,
                    js_type::kUnknown,
                    js_type::kUnknown,
                ),
                F(
                    string_view { __data_: c"copyWithin".as_ptr(), __size_: 10 },
                    2,
                    3,
                    js_type::kTypedArray,
                    js_type::kNumber,
                    js_type::kNumber,
                    js_type::kUnknown,
                ),
            ];
            vector_BuiltinFunction::ctor_initializer_list_BuiltinFunction(
                &raw mut (*v_13).methods,
                initializer_list_BuiltinFunction { __begin_: &raw const t_37 as *const BuiltinFunction, __size_: 11 },
            );
            let t_38: [string_view; 6] = [
                string_view { __data_: c"length".as_ptr(), __size_: 6 },
                string_view { __data_: c"byteLength".as_ptr(), __size_: 10 },
                string_view { __data_: c"byteOffset".as_ptr(), __size_: 10 },
                string_view { __data_: c"buffer".as_ptr(), __size_: 6 },
                string_view { __data_: c"0".as_ptr(), __size_: 1 },
                string_view { __data_: c"1".as_ptr(), __size_: 1 },
            ];
            vector_string_view::ctor_initializer_list_string_view(
                &raw mut (*v_13).properties,
                initializer_list_string_view { __begin_: &raw const t_38 as *const string_view, __size_: 6 },
            );
            (*v_13).writable = vector_string_view::new();
            let v_14 = a_2.add(12);
            (*v_14).type_ = js_type::kArrayBuffer;
            let t_39: [BuiltinFunction; 2] = [
                F(
                    string_view { __data_: c"slice".as_ptr(), __size_: 5 },
                    0,
                    2,
                    js_type::kArrayBuffer,
                    js_type::kNumber,
                    js_type::kNumber,
                    js_type::kUnknown,
                ),
                F(
                    string_view { __data_: c"transfer".as_ptr(), __size_: 8 },
                    0,
                    1,
                    js_type::kArrayBuffer,
                    js_type::kNumber,
                    js_type::kUnknown,
                    js_type::kUnknown,
                ),
            ];
            vector_BuiltinFunction::ctor_initializer_list_BuiltinFunction(
                &raw mut (*v_14).methods,
                initializer_list_BuiltinFunction { __begin_: &raw const t_39 as *const BuiltinFunction, __size_: 2 },
            );
            let t_40: [string_view; 5] = [
                string_view { __data_: c"byteLength".as_ptr(), __size_: 10 },
                string_view { __data_: c"maxByteLength".as_ptr(), __size_: 13 },
                string_view { __data_: c"resizable".as_ptr(), __size_: 9 },
                string_view { __data_: c"detached".as_ptr(), __size_: 8 },
                string_view { __data_: c"growable".as_ptr(), __size_: 8 },
            ];
            vector_string_view::ctor_initializer_list_string_view(
                &raw mut (*v_14).properties,
                initializer_list_string_view { __begin_: &raw const t_40 as *const string_view, __size_: 5 },
            );
            (*v_14).writable = vector_string_view::new();
            let v_15 = a_2.add(13);
            (*v_15).type_ = js_type::kDate;
            let t_41: [BuiltinFunction; 5] = [
                F(
                    string_view { __data_: c"getTime".as_ptr(), __size_: 7 },
                    0,
                    0,
                    js_type::kNumber,
                    js_type::kUnknown,
                    js_type::kUnknown,
                    js_type::kUnknown,
                ),
                F(
                    string_view { __data_: c"getFullYear".as_ptr(), __size_: 11 },
                    0,
                    0,
                    js_type::kNumber,
                    js_type::kUnknown,
                    js_type::kUnknown,
                    js_type::kUnknown,
                ),
                F(
                    string_view { __data_: c"toISOString".as_ptr(), __size_: 11 },
                    0,
                    0,
                    js_type::kString,
                    js_type::kUnknown,
                    js_type::kUnknown,
                    js_type::kUnknown,
                ),
                F(
                    string_view { __data_: c"setTime".as_ptr(), __size_: 7 },
                    1,
                    1,
                    js_type::kNumber,
                    js_type::kNumber,
                    js_type::kUnknown,
                    js_type::kUnknown,
                ),
                F(
                    string_view { __data_: c"valueOf".as_ptr(), __size_: 7 },
                    0,
                    0,
                    js_type::kNumber,
                    js_type::kUnknown,
                    js_type::kUnknown,
                    js_type::kUnknown,
                ),
            ];
            vector_BuiltinFunction::ctor_initializer_list_BuiltinFunction(
                &raw mut (*v_15).methods,
                initializer_list_BuiltinFunction { __begin_: &raw const t_41 as *const BuiltinFunction, __size_: 5 },
            );
            (*v_15).properties = vector_string_view::new();
            (*v_15).writable = vector_string_view::new();
            let v_16 = a_2.add(14);
            (*v_16).type_ = js_type::kError;
            let t_42: [BuiltinFunction; 1] = [F(
                string_view { __data_: c"toString".as_ptr(), __size_: 8 },
                0,
                0,
                js_type::kString,
                js_type::kUnknown,
                js_type::kUnknown,
                js_type::kUnknown,
            )];
            vector_BuiltinFunction::ctor_initializer_list_BuiltinFunction(
                &raw mut (*v_16).methods,
                initializer_list_BuiltinFunction { __begin_: &raw const t_42 as *const BuiltinFunction, __size_: 1 },
            );
            let t_43: [string_view; 3] = [
                string_view { __data_: c"message".as_ptr(), __size_: 7 },
                string_view { __data_: c"name".as_ptr(), __size_: 4 },
                string_view { __data_: c"stack".as_ptr(), __size_: 5 },
            ];
            vector_string_view::ctor_initializer_list_string_view(
                &raw mut (*v_16).properties,
                initializer_list_string_view { __begin_: &raw const t_43 as *const string_view, __size_: 3 },
            );
            (*v_16).writable = vector_string_view::new();
            let v_17 = a_2.add(15);
            (*v_17).type_ = js_type::kSymbol;
            let t_44: [BuiltinFunction; 1] = [F(
                string_view { __data_: c"toString".as_ptr(), __size_: 8 },
                0,
                0,
                js_type::kString,
                js_type::kUnknown,
                js_type::kUnknown,
                js_type::kUnknown,
            )];
            vector_BuiltinFunction::ctor_initializer_list_BuiltinFunction(
                &raw mut (*v_17).methods,
                initializer_list_BuiltinFunction { __begin_: &raw const t_44 as *const BuiltinFunction, __size_: 1 },
            );
            let t_45: [string_view; 1] = [string_view { __data_: c"description".as_ptr(), __size_: 11 }];
            vector_string_view::ctor_initializer_list_string_view(
                &raw mut (*v_17).properties,
                initializer_list_string_view { __begin_: &raw const t_45 as *const string_view, __size_: 1 },
            );
            (*v_17).writable = vector_string_view::new();
            vector_BuiltinType::op_assign(
                &raw mut (*this).types_,
                initializer_list_BuiltinType { __begin_: t_1.live() as *const BuiltinType, __size_: 16 },
            )
        };
        // A store to a getter of a prototype does nothing (or throws in strict
        // code). These properties are data properties that a store changes.
        for type_ in rt::each(
            vector_BuiltinType::begin(&raw mut (*this).types_).__i_,
            vector_BuiltinType::end(&raw mut (*this).types_).__i_,
        ) {
            match (*type_).type_ {
                js_type::kArray => {
                    vector_string_view::op_assign_initializer_list_string_view(
                        &raw mut (*type_).writable,
                        initializer_list_string_view {
                            __begin_: &[
                                string_view { __data_: c"length".as_ptr(), __size_: 6 },
                                string_view { __data_: c"0".as_ptr(), __size_: 1 },
                                string_view { __data_: c"1".as_ptr(), __size_: 1 },
                            ] as *const [string_view; 3] as *const string_view,
                            __size_: 3,
                        },
                    );
                }
                js_type::kRegExp => {
                    vector_string_view::op_assign_initializer_list_string_view(
                        &raw mut (*type_).writable,
                        initializer_list_string_view {
                            __begin_: &[string_view { __data_: c"lastIndex".as_ptr(), __size_: 9 }]
                                as *const [string_view; 1] as *const string_view,
                            __size_: 1,
                        },
                    );
                }
                js_type::kTypedArray => {
                    vector_string_view::op_assign_initializer_list_string_view(
                        &raw mut (*type_).writable,
                        initializer_list_string_view {
                            __begin_: &[
                                string_view { __data_: c"0".as_ptr(), __size_: 1 },
                                string_view { __data_: c"1".as_ptr(), __size_: 1 },
                            ] as *const [string_view; 2] as *const string_view,
                            __size_: 2,
                        },
                    );
                }
                js_type::kFunction => {
                    vector_string_view::op_assign_initializer_list_string_view(
                        &raw mut (*type_).writable,
                        initializer_list_string_view {
                            __begin_: &[string_view { __data_: c"prototype".as_ptr(), __size_: 9 }]
                                as *const [string_view; 1] as *const string_view,
                            __size_: 1,
                        },
                    );
                }
                js_type::kError => {
                    vector_string_view::op_assign_initializer_list_string_view(
                        &raw mut (*type_).writable,
                        initializer_list_string_view {
                            __begin_: &[
                                string_view { __data_: c"message".as_ptr(), __size_: 7 },
                                string_view { __data_: c"name".as_ptr(), __size_: 4 },
                            ] as *const [string_view; 2] as *const string_view,
                            __size_: 2,
                        },
                    );
                }
                _ => {}
            }
        }
        // --- globals --------------------------------------------------------------
        {
            rt::large_temp!(t_46, [BuiltinGlobal; 50]);
            let a_47 = t_46.p() as *mut BuiltinGlobal;
            (*a_47).name = string_view { __data_: c"Object".as_ptr(), __size_: 6 };
            (*a_47).type_ = js_type::kClass;
            (*a_47).constructible = true;
            (*a_47).instance_type = js_type::kObject;
            (*a_47).min_args = 0;
            (*a_47).max_args = 1;
            let t_66: [BuiltinFunction; 18] = [
                F(
                    string_view { __data_: c"keys".as_ptr(), __size_: 4 },
                    1,
                    1,
                    js_type::kArray,
                    js_type::kObject,
                    js_type::kUnknown,
                    js_type::kUnknown,
                ),
                F(
                    string_view { __data_: c"values".as_ptr(), __size_: 6 },
                    1,
                    1,
                    js_type::kArray,
                    js_type::kObject,
                    js_type::kUnknown,
                    js_type::kUnknown,
                ),
                F(
                    string_view { __data_: c"entries".as_ptr(), __size_: 7 },
                    1,
                    1,
                    js_type::kArray,
                    js_type::kObject,
                    js_type::kUnknown,
                    js_type::kUnknown,
                ),
                F(
                    string_view { __data_: c"assign".as_ptr(), __size_: 6 },
                    1,
                    3,
                    js_type::kObject,
                    js_type::kObject,
                    js_type::kObject,
                    js_type::kUnknown,
                ),
                F(
                    string_view { __data_: c"freeze".as_ptr(), __size_: 6 },
                    1,
                    1,
                    js_type::kObject,
                    js_type::kObject,
                    js_type::kUnknown,
                    js_type::kUnknown,
                ),
                F(
                    string_view { __data_: c"seal".as_ptr(), __size_: 4 },
                    1,
                    1,
                    js_type::kObject,
                    js_type::kObject,
                    js_type::kUnknown,
                    js_type::kUnknown,
                ),
                F(
                    string_view { __data_: c"preventExtensions".as_ptr(), __size_: 17 },
                    1,
                    1,
                    js_type::kObject,
                    js_type::kObject,
                    js_type::kUnknown,
                    js_type::kUnknown,
                ),
                F(
                    string_view { __data_: c"isFrozen".as_ptr(), __size_: 8 },
                    1,
                    1,
                    js_type::kBoolean,
                    js_type::kUnknown,
                    js_type::kUnknown,
                    js_type::kUnknown,
                ),
                F(
                    string_view { __data_: c"create".as_ptr(), __size_: 6 },
                    1,
                    2,
                    js_type::kObject,
                    js_type::kObject,
                    js_type::kUnknown,
                    js_type::kUnknown,
                ),
                F(
                    string_view { __data_: c"getPrototypeOf".as_ptr(), __size_: 14 },
                    1,
                    1,
                    js_type::kObject,
                    js_type::kObject,
                    js_type::kUnknown,
                    js_type::kUnknown,
                ),
                F(
                    string_view { __data_: c"setPrototypeOf".as_ptr(), __size_: 14 },
                    2,
                    2,
                    js_type::kObject,
                    js_type::kObject,
                    js_type::kObject,
                    js_type::kUnknown,
                ),
                F(
                    string_view { __data_: c"defineProperty".as_ptr(), __size_: 14 },
                    3,
                    3,
                    js_type::kObject,
                    js_type::kObject,
                    js_type::kString,
                    js_type::kObject,
                ),
                F(
                    string_view { __data_: c"getOwnPropertyNames".as_ptr(), __size_: 19 },
                    1,
                    1,
                    js_type::kArray,
                    js_type::kObject,
                    js_type::kUnknown,
                    js_type::kUnknown,
                ),
                F(
                    string_view { __data_: c"getOwnPropertyDescriptor".as_ptr(), __size_: 24 },
                    2,
                    2,
                    js_type::kObject,
                    js_type::kObject,
                    js_type::kString,
                    js_type::kUnknown,
                ),
                F(
                    string_view { __data_: c"fromEntries".as_ptr(), __size_: 11 },
                    1,
                    1,
                    js_type::kObject,
                    js_type::kArray,
                    js_type::kUnknown,
                    js_type::kUnknown,
                ),
                F(
                    string_view { __data_: c"groupBy".as_ptr(), __size_: 7 },
                    2,
                    2,
                    js_type::kObject,
                    js_type::kArray,
                    js_type::kFunction,
                    js_type::kUnknown,
                ),
                F(
                    string_view { __data_: c"is".as_ptr(), __size_: 2 },
                    2,
                    2,
                    js_type::kBoolean,
                    js_type::kUnknown,
                    js_type::kUnknown,
                    js_type::kUnknown,
                ),
                F(
                    string_view { __data_: c"hasOwn".as_ptr(), __size_: 6 },
                    2,
                    2,
                    js_type::kBoolean,
                    js_type::kObject,
                    js_type::kString,
                    js_type::kUnknown,
                ),
            ];
            vector_BuiltinFunction::ctor_initializer_list_BuiltinFunction(
                &raw mut (*a_47).static_methods,
                initializer_list_BuiltinFunction { __begin_: &raw const t_66 as *const BuiltinFunction, __size_: 18 },
            );
            let t_67: [string_view; 1] = [string_view { __data_: c"prototype".as_ptr(), __size_: 9 }];
            vector_string_view::ctor_initializer_list_string_view(
                &raw mut (*a_47).static_properties,
                initializer_list_string_view { __begin_: &raw const t_67 as *const string_view, __size_: 1 },
            );
            (*a_47).params = span_const_ArgSpec::new();
            let v_48 = a_47.add(1);
            (*v_48).name = string_view { __data_: c"Array".as_ptr(), __size_: 5 };
            (*v_48).type_ = js_type::kClass;
            (*v_48).constructible = true;
            (*v_48).instance_type = js_type::kArray;
            (*v_48).min_args = 0;
            (*v_48).max_args = 3;
            let t_68: [BuiltinFunction; 3] = [
                F(
                    string_view { __data_: c"from".as_ptr(), __size_: 4 },
                    1,
                    2,
                    js_type::kArray,
                    js_type::kUnknown,
                    js_type::kFunction,
                    js_type::kUnknown,
                ),
                F(
                    string_view { __data_: c"of".as_ptr(), __size_: 2 },
                    0,
                    3,
                    js_type::kArray,
                    js_type::kUnknown,
                    js_type::kUnknown,
                    js_type::kUnknown,
                ),
                F(
                    string_view { __data_: c"isArray".as_ptr(), __size_: 7 },
                    1,
                    1,
                    js_type::kBoolean,
                    js_type::kUnknown,
                    js_type::kUnknown,
                    js_type::kUnknown,
                ),
            ];
            vector_BuiltinFunction::ctor_initializer_list_BuiltinFunction(
                &raw mut (*v_48).static_methods,
                initializer_list_BuiltinFunction { __begin_: &raw const t_68 as *const BuiltinFunction, __size_: 3 },
            );
            let t_69: [string_view; 1] = [string_view { __data_: c"prototype".as_ptr(), __size_: 9 }];
            vector_string_view::ctor_initializer_list_string_view(
                &raw mut (*v_48).static_properties,
                initializer_list_string_view { __begin_: &raw const t_69 as *const string_view, __size_: 1 },
            );
            (*v_48).params = span_const_ArgSpec::new();
            let v_49 = a_47.add(2);
            (*v_49).name = string_view { __data_: c"Function".as_ptr(), __size_: 8 };
            (*v_49).type_ = js_type::kClass;
            (*v_49).constructible = true;
            (*v_49).instance_type = js_type::kFunction;
            (*v_49).min_args = 0;
            (*v_49).max_args = 2;
            (*v_49).static_methods = vector_BuiltinFunction::new();
            let t_70: [string_view; 1] = [string_view { __data_: c"prototype".as_ptr(), __size_: 9 }];
            vector_string_view::ctor_initializer_list_string_view(
                &raw mut (*v_49).static_properties,
                initializer_list_string_view { __begin_: &raw const t_70 as *const string_view, __size_: 1 },
            );
            (*v_49).params = span_const_ArgSpec::new();
            let v_50 = a_47.add(3);
            (*v_50).name = string_view { __data_: c"String".as_ptr(), __size_: 6 };
            (*v_50).type_ = js_type::kClass;
            (*v_50).constructible = false;
            (*v_50).instance_type = js_type::kString;
            (*v_50).min_args = 0;
            (*v_50).max_args = 1;
            let t_71: [BuiltinFunction; 3] = [
                F(
                    string_view { __data_: c"fromCharCode".as_ptr(), __size_: 12 },
                    0,
                    3,
                    js_type::kString,
                    js_type::kNumber,
                    js_type::kNumber,
                    js_type::kNumber,
                ),
                F(
                    string_view { __data_: c"fromCodePoint".as_ptr(), __size_: 13 },
                    0,
                    2,
                    js_type::kString,
                    js_type::kNumber,
                    js_type::kNumber,
                    js_type::kUnknown,
                ),
                F(
                    string_view { __data_: c"raw".as_ptr(), __size_: 3 },
                    1,
                    1,
                    js_type::kString,
                    js_type::kObject,
                    js_type::kUnknown,
                    js_type::kUnknown,
                ),
            ];
            vector_BuiltinFunction::ctor_initializer_list_BuiltinFunction(
                &raw mut (*v_50).static_methods,
                initializer_list_BuiltinFunction { __begin_: &raw const t_71 as *const BuiltinFunction, __size_: 3 },
            );
            let t_72: [string_view; 1] = [string_view { __data_: c"prototype".as_ptr(), __size_: 9 }];
            vector_string_view::ctor_initializer_list_string_view(
                &raw mut (*v_50).static_properties,
                initializer_list_string_view { __begin_: &raw const t_72 as *const string_view, __size_: 1 },
            );
            (*v_50).params = span_const_ArgSpec::new();
            let v_51 = a_47.add(4);
            (*v_51).name = string_view { __data_: c"Number".as_ptr(), __size_: 6 };
            (*v_51).type_ = js_type::kClass;
            (*v_51).constructible = false;
            (*v_51).instance_type = js_type::kNumber;
            (*v_51).min_args = 0;
            (*v_51).max_args = 1;
            let t_73: [BuiltinFunction; 6] = [
                F(
                    string_view { __data_: c"isInteger".as_ptr(), __size_: 9 },
                    1,
                    1,
                    js_type::kBoolean,
                    js_type::kUnknown,
                    js_type::kUnknown,
                    js_type::kUnknown,
                ),
                F(
                    string_view { __data_: c"isSafeInteger".as_ptr(), __size_: 13 },
                    1,
                    1,
                    js_type::kBoolean,
                    js_type::kUnknown,
                    js_type::kUnknown,
                    js_type::kUnknown,
                ),
                F(
                    string_view { __data_: c"isNaN".as_ptr(), __size_: 5 },
                    1,
                    1,
                    js_type::kBoolean,
                    js_type::kUnknown,
                    js_type::kUnknown,
                    js_type::kUnknown,
                ),
                F(
                    string_view { __data_: c"isFinite".as_ptr(), __size_: 8 },
                    1,
                    1,
                    js_type::kBoolean,
                    js_type::kUnknown,
                    js_type::kUnknown,
                    js_type::kUnknown,
                ),
                F(
                    string_view { __data_: c"parseFloat".as_ptr(), __size_: 10 },
                    1,
                    1,
                    js_type::kNumber,
                    js_type::kString,
                    js_type::kUnknown,
                    js_type::kUnknown,
                ),
                F(
                    string_view { __data_: c"parseInt".as_ptr(), __size_: 8 },
                    1,
                    2,
                    js_type::kNumber,
                    js_type::kString,
                    js_type::kNumber,
                    js_type::kUnknown,
                ),
            ];
            vector_BuiltinFunction::ctor_initializer_list_BuiltinFunction(
                &raw mut (*v_51).static_methods,
                initializer_list_BuiltinFunction { __begin_: &raw const t_73 as *const BuiltinFunction, __size_: 6 },
            );
            let t_74: [string_view; 8] = [
                string_view { __data_: c"MAX_SAFE_INTEGER".as_ptr(), __size_: 16 },
                string_view { __data_: c"MIN_SAFE_INTEGER".as_ptr(), __size_: 16 },
                string_view { __data_: c"MAX_VALUE".as_ptr(), __size_: 9 },
                string_view { __data_: c"MIN_VALUE".as_ptr(), __size_: 9 },
                string_view { __data_: c"EPSILON".as_ptr(), __size_: 7 },
                string_view { __data_: c"NaN".as_ptr(), __size_: 3 },
                string_view { __data_: c"POSITIVE_INFINITY".as_ptr(), __size_: 17 },
                string_view { __data_: c"NEGATIVE_INFINITY".as_ptr(), __size_: 17 },
            ];
            vector_string_view::ctor_initializer_list_string_view(
                &raw mut (*v_51).static_properties,
                initializer_list_string_view { __begin_: &raw const t_74 as *const string_view, __size_: 8 },
            );
            (*v_51).params = span_const_ArgSpec::new();
            *a_47.add(5) = BuiltinGlobal {
                name: string_view { __data_: c"Boolean".as_ptr(), __size_: 7 },
                type_: js_type::kClass,
                constructible: false,
                instance_type: js_type::kBoolean,
                min_args: 0,
                max_args: 1,
                static_methods: vector_BuiltinFunction::new(),
                static_properties: vector_string_view::new(),
                params: span_const_ArgSpec::new(),
            };
            let v_52 = a_47.add(6);
            (*v_52).name = string_view { __data_: c"Symbol".as_ptr(), __size_: 6 };
            (*v_52).type_ = js_type::kFunction;
            (*v_52).constructible = false;
            (*v_52).instance_type = js_type::kSymbol;
            (*v_52).min_args = 0;
            (*v_52).max_args = 1;
            let t_75: [BuiltinFunction; 1] = [F(
                string_view { __data_: c"for".as_ptr(), __size_: 3 },
                1,
                1,
                js_type::kSymbol,
                js_type::kString,
                js_type::kUnknown,
                js_type::kUnknown,
            )];
            vector_BuiltinFunction::ctor_initializer_list_BuiltinFunction(
                &raw mut (*v_52).static_methods,
                initializer_list_BuiltinFunction { __begin_: &raw const t_75 as *const BuiltinFunction, __size_: 1 },
            );
            let t_76: [string_view; 12] = [
                string_view { __data_: c"iterator".as_ptr(), __size_: 8 },
                string_view { __data_: c"asyncIterator".as_ptr(), __size_: 13 },
                string_view { __data_: c"hasInstance".as_ptr(), __size_: 11 },
                string_view { __data_: c"toPrimitive".as_ptr(), __size_: 11 },
                string_view { __data_: c"toStringTag".as_ptr(), __size_: 11 },
                string_view { __data_: c"species".as_ptr(), __size_: 7 },
                string_view { __data_: c"isConcatSpreadable".as_ptr(), __size_: 18 },
                string_view { __data_: c"match".as_ptr(), __size_: 5 },
                string_view { __data_: c"replace".as_ptr(), __size_: 7 },
                string_view { __data_: c"split".as_ptr(), __size_: 5 },
                string_view { __data_: c"unscopables".as_ptr(), __size_: 11 },
                string_view { __data_: c"dispose".as_ptr(), __size_: 7 },
            ];
            vector_string_view::ctor_initializer_list_string_view(
                &raw mut (*v_52).static_properties,
                initializer_list_string_view { __begin_: &raw const t_76 as *const string_view, __size_: 12 },
            );
            (*v_52).params = span_const_ArgSpec::new();
            let v_53 = a_47.add(7);
            (*v_53).name = string_view { __data_: c"BigInt".as_ptr(), __size_: 6 };
            (*v_53).type_ = js_type::kFunction;
            (*v_53).constructible = false;
            (*v_53).instance_type = js_type::kBigInt;
            (*v_53).min_args = 1;
            (*v_53).max_args = 1;
            let t_77: [BuiltinFunction; 2] = [
                F(
                    string_view { __data_: c"asIntN".as_ptr(), __size_: 6 },
                    2,
                    2,
                    js_type::kBigInt,
                    js_type::kNumber,
                    js_type::kBigInt,
                    js_type::kUnknown,
                ),
                F(
                    string_view { __data_: c"asUintN".as_ptr(), __size_: 7 },
                    2,
                    2,
                    js_type::kBigInt,
                    js_type::kNumber,
                    js_type::kBigInt,
                    js_type::kUnknown,
                ),
            ];
            vector_BuiltinFunction::ctor_initializer_list_BuiltinFunction(
                &raw mut (*v_53).static_methods,
                initializer_list_BuiltinFunction { __begin_: &raw const t_77 as *const BuiltinFunction, __size_: 2 },
            );
            (*v_53).static_properties = vector_string_view::new();
            (*v_53).params = span_const_ArgSpec::new();
            let v_54 = a_47.add(8);
            (*v_54).name = string_view { __data_: c"Math".as_ptr(), __size_: 4 };
            (*v_54).type_ = js_type::kObject;
            (*v_54).constructible = false;
            (*v_54).instance_type = js_type::kObject;
            (*v_54).min_args = 0;
            (*v_54).max_args = 0;
            let t_78: [BuiltinFunction; 22] = [
                F(
                    string_view { __data_: c"abs".as_ptr(), __size_: 3 },
                    1,
                    1,
                    js_type::kNumber,
                    js_type::kNumber,
                    js_type::kUnknown,
                    js_type::kUnknown,
                ),
                F(
                    string_view { __data_: c"floor".as_ptr(), __size_: 5 },
                    1,
                    1,
                    js_type::kNumber,
                    js_type::kNumber,
                    js_type::kUnknown,
                    js_type::kUnknown,
                ),
                F(
                    string_view { __data_: c"ceil".as_ptr(), __size_: 4 },
                    1,
                    1,
                    js_type::kNumber,
                    js_type::kNumber,
                    js_type::kUnknown,
                    js_type::kUnknown,
                ),
                F(
                    string_view { __data_: c"round".as_ptr(), __size_: 5 },
                    1,
                    1,
                    js_type::kNumber,
                    js_type::kNumber,
                    js_type::kUnknown,
                    js_type::kUnknown,
                ),
                F(
                    string_view { __data_: c"trunc".as_ptr(), __size_: 5 },
                    1,
                    1,
                    js_type::kNumber,
                    js_type::kNumber,
                    js_type::kUnknown,
                    js_type::kUnknown,
                ),
                F(
                    string_view { __data_: c"sign".as_ptr(), __size_: 4 },
                    1,
                    1,
                    js_type::kNumber,
                    js_type::kNumber,
                    js_type::kUnknown,
                    js_type::kUnknown,
                ),
                F(
                    string_view { __data_: c"sqrt".as_ptr(), __size_: 4 },
                    1,
                    1,
                    js_type::kNumber,
                    js_type::kNumber,
                    js_type::kUnknown,
                    js_type::kUnknown,
                ),
                F(
                    string_view { __data_: c"cbrt".as_ptr(), __size_: 4 },
                    1,
                    1,
                    js_type::kNumber,
                    js_type::kNumber,
                    js_type::kUnknown,
                    js_type::kUnknown,
                ),
                F(
                    string_view { __data_: c"pow".as_ptr(), __size_: 3 },
                    2,
                    2,
                    js_type::kNumber,
                    js_type::kNumber,
                    js_type::kNumber,
                    js_type::kUnknown,
                ),
                F(
                    string_view { __data_: c"max".as_ptr(), __size_: 3 },
                    0,
                    3,
                    js_type::kNumber,
                    js_type::kNumber,
                    js_type::kNumber,
                    js_type::kNumber,
                ),
                F(
                    string_view { __data_: c"min".as_ptr(), __size_: 3 },
                    0,
                    3,
                    js_type::kNumber,
                    js_type::kNumber,
                    js_type::kNumber,
                    js_type::kNumber,
                ),
                F(
                    string_view { __data_: c"random".as_ptr(), __size_: 6 },
                    0,
                    0,
                    js_type::kNumber,
                    js_type::kUnknown,
                    js_type::kUnknown,
                    js_type::kUnknown,
                ),
                F(
                    string_view { __data_: c"sin".as_ptr(), __size_: 3 },
                    1,
                    1,
                    js_type::kNumber,
                    js_type::kNumber,
                    js_type::kUnknown,
                    js_type::kUnknown,
                ),
                F(
                    string_view { __data_: c"cos".as_ptr(), __size_: 3 },
                    1,
                    1,
                    js_type::kNumber,
                    js_type::kNumber,
                    js_type::kUnknown,
                    js_type::kUnknown,
                ),
                F(
                    string_view { __data_: c"atan2".as_ptr(), __size_: 5 },
                    2,
                    2,
                    js_type::kNumber,
                    js_type::kNumber,
                    js_type::kNumber,
                    js_type::kUnknown,
                ),
                F(
                    string_view { __data_: c"log".as_ptr(), __size_: 3 },
                    1,
                    1,
                    js_type::kNumber,
                    js_type::kNumber,
                    js_type::kUnknown,
                    js_type::kUnknown,
                ),
                F(
                    string_view { __data_: c"exp".as_ptr(), __size_: 3 },
                    1,
                    1,
                    js_type::kNumber,
                    js_type::kNumber,
                    js_type::kUnknown,
                    js_type::kUnknown,
                ),
                F(
                    string_view { __data_: c"imul".as_ptr(), __size_: 4 },
                    2,
                    2,
                    js_type::kNumber,
                    js_type::kNumber,
                    js_type::kNumber,
                    js_type::kUnknown,
                ),
                F(
                    string_view { __data_: c"clz32".as_ptr(), __size_: 5 },
                    1,
                    1,
                    js_type::kNumber,
                    js_type::kNumber,
                    js_type::kUnknown,
                    js_type::kUnknown,
                ),
                F(
                    string_view { __data_: c"fround".as_ptr(), __size_: 6 },
                    1,
                    1,
                    js_type::kNumber,
                    js_type::kNumber,
                    js_type::kUnknown,
                    js_type::kUnknown,
                ),
                F(
                    string_view { __data_: c"hypot".as_ptr(), __size_: 5 },
                    0,
                    3,
                    js_type::kNumber,
                    js_type::kNumber,
                    js_type::kNumber,
                    js_type::kNumber,
                ),
                F(
                    string_view { __data_: c"f16round".as_ptr(), __size_: 8 },
                    1,
                    1,
                    js_type::kNumber,
                    js_type::kNumber,
                    js_type::kUnknown,
                    js_type::kUnknown,
                ),
            ];
            vector_BuiltinFunction::ctor_initializer_list_BuiltinFunction(
                &raw mut (*v_54).static_methods,
                initializer_list_BuiltinFunction { __begin_: &raw const t_78 as *const BuiltinFunction, __size_: 22 },
            );
            let t_79: [string_view; 4] = [
                string_view { __data_: c"PI".as_ptr(), __size_: 2 },
                string_view { __data_: c"E".as_ptr(), __size_: 1 },
                string_view { __data_: c"LN2".as_ptr(), __size_: 3 },
                string_view { __data_: c"SQRT2".as_ptr(), __size_: 5 },
            ];
            vector_string_view::ctor_initializer_list_string_view(
                &raw mut (*v_54).static_properties,
                initializer_list_string_view { __begin_: &raw const t_79 as *const string_view, __size_: 4 },
            );
            (*v_54).params = span_const_ArgSpec::new();
            let v_55 = a_47.add(9);
            (*v_55).name = string_view { __data_: c"JSON".as_ptr(), __size_: 4 };
            (*v_55).type_ = js_type::kObject;
            (*v_55).constructible = false;
            (*v_55).instance_type = js_type::kObject;
            (*v_55).min_args = 0;
            (*v_55).max_args = 0;
            let t_80: [BuiltinFunction; 3] = [
                F(
                    string_view { __data_: c"stringify".as_ptr(), __size_: 9 },
                    1,
                    3,
                    js_type::kString,
                    js_type::kUnknown,
                    js_type::kUnknown,
                    js_type::kUnknown,
                ),
                F(
                    string_view { __data_: c"parse".as_ptr(), __size_: 5 },
                    1,
                    2,
                    js_type::kUnknown,
                    js_type::kString,
                    js_type::kFunction,
                    js_type::kUnknown,
                ),
                F(
                    string_view { __data_: c"rawJSON".as_ptr(), __size_: 7 },
                    1,
                    1,
                    js_type::kObject,
                    js_type::kString,
                    js_type::kUnknown,
                    js_type::kUnknown,
                ),
            ];
            vector_BuiltinFunction::ctor_initializer_list_BuiltinFunction(
                &raw mut (*v_55).static_methods,
                initializer_list_BuiltinFunction { __begin_: &raw const t_80 as *const BuiltinFunction, __size_: 3 },
            );
            (*v_55).static_properties = vector_string_view::new();
            (*v_55).params = span_const_ArgSpec::new();
            let v_56 = a_47.add(10);
            (*v_56).name = string_view { __data_: c"Reflect".as_ptr(), __size_: 7 };
            (*v_56).type_ = js_type::kObject;
            (*v_56).constructible = false;
            (*v_56).instance_type = js_type::kObject;
            (*v_56).min_args = 0;
            (*v_56).max_args = 0;
            let t_81: [BuiltinFunction; 10] = [
                F(
                    string_view { __data_: c"get".as_ptr(), __size_: 3 },
                    2,
                    3,
                    js_type::kUnknown,
                    js_type::kObject,
                    js_type::kString,
                    js_type::kUnknown,
                ),
                F(
                    string_view { __data_: c"set".as_ptr(), __size_: 3 },
                    3,
                    3,
                    js_type::kBoolean,
                    js_type::kObject,
                    js_type::kString,
                    js_type::kUnknown,
                ),
                F(
                    string_view { __data_: c"has".as_ptr(), __size_: 3 },
                    2,
                    2,
                    js_type::kBoolean,
                    js_type::kObject,
                    js_type::kString,
                    js_type::kUnknown,
                ),
                F(
                    string_view { __data_: c"ownKeys".as_ptr(), __size_: 7 },
                    1,
                    1,
                    js_type::kArray,
                    js_type::kObject,
                    js_type::kUnknown,
                    js_type::kUnknown,
                ),
                F(
                    string_view { __data_: c"apply".as_ptr(), __size_: 5 },
                    3,
                    3,
                    js_type::kUnknown,
                    js_type::kFunction,
                    js_type::kUnknown,
                    js_type::kArray,
                ),
                F(
                    string_view { __data_: c"construct".as_ptr(), __size_: 9 },
                    2,
                    3,
                    js_type::kObject,
                    js_type::kClass,
                    js_type::kArray,
                    js_type::kUnknown,
                ),
                F(
                    string_view { __data_: c"defineProperty".as_ptr(), __size_: 14 },
                    3,
                    3,
                    js_type::kBoolean,
                    js_type::kObject,
                    js_type::kString,
                    js_type::kObject,
                ),
                F(
                    string_view { __data_: c"deleteProperty".as_ptr(), __size_: 14 },
                    2,
                    2,
                    js_type::kBoolean,
                    js_type::kObject,
                    js_type::kString,
                    js_type::kUnknown,
                ),
                F(
                    string_view { __data_: c"getPrototypeOf".as_ptr(), __size_: 14 },
                    1,
                    1,
                    js_type::kObject,
                    js_type::kObject,
                    js_type::kUnknown,
                    js_type::kUnknown,
                ),
                F(
                    string_view { __data_: c"setPrototypeOf".as_ptr(), __size_: 14 },
                    2,
                    2,
                    js_type::kBoolean,
                    js_type::kObject,
                    js_type::kObject,
                    js_type::kUnknown,
                ),
            ];
            vector_BuiltinFunction::ctor_initializer_list_BuiltinFunction(
                &raw mut (*v_56).static_methods,
                initializer_list_BuiltinFunction { __begin_: &raw const t_81 as *const BuiltinFunction, __size_: 10 },
            );
            (*v_56).static_properties = vector_string_view::new();
            (*v_56).params = span_const_ArgSpec::new();
            let v_57 = a_47.add(11);
            (*v_57).name = string_view { __data_: c"Map".as_ptr(), __size_: 3 };
            (*v_57).type_ = js_type::kClass;
            (*v_57).constructible = true;
            (*v_57).instance_type = js_type::kMap;
            (*v_57).min_args = 0;
            (*v_57).max_args = 1;
            let t_82: [BuiltinFunction; 1] = [F(
                string_view { __data_: c"groupBy".as_ptr(), __size_: 7 },
                2,
                2,
                js_type::kMap,
                js_type::kArray,
                js_type::kFunction,
                js_type::kUnknown,
            )];
            vector_BuiltinFunction::ctor_initializer_list_BuiltinFunction(
                &raw mut (*v_57).static_methods,
                initializer_list_BuiltinFunction { __begin_: &raw const t_82 as *const BuiltinFunction, __size_: 1 },
            );
            (*v_57).static_properties = vector_string_view::new();
            (*v_57).params = span_const_ArgSpec::new();
            *a_47.add(12) = BuiltinGlobal {
                name: string_view { __data_: c"Set".as_ptr(), __size_: 3 },
                type_: js_type::kClass,
                constructible: true,
                instance_type: js_type::kSet,
                min_args: 0,
                max_args: 1,
                static_methods: vector_BuiltinFunction::new(),
                static_properties: vector_string_view::new(),
                params: span_const_ArgSpec::new(),
            };
            *a_47.add(13) = BuiltinGlobal {
                name: string_view { __data_: c"WeakMap".as_ptr(), __size_: 7 },
                type_: js_type::kClass,
                constructible: true,
                instance_type: js_type::kWeakMap,
                min_args: 0,
                max_args: 1,
                static_methods: vector_BuiltinFunction::new(),
                static_properties: vector_string_view::new(),
                params: span_const_ArgSpec::new(),
            };
            *a_47.add(14) = BuiltinGlobal {
                name: string_view { __data_: c"WeakSet".as_ptr(), __size_: 7 },
                type_: js_type::kClass,
                constructible: true,
                instance_type: js_type::kWeakSet,
                min_args: 0,
                max_args: 1,
                static_methods: vector_BuiltinFunction::new(),
                static_properties: vector_string_view::new(),
                params: span_const_ArgSpec::new(),
            };
            *a_47.add(15) = BuiltinGlobal {
                name: string_view { __data_: c"WeakRef".as_ptr(), __size_: 7 },
                type_: js_type::kClass,
                constructible: true,
                instance_type: js_type::kWeakRef,
                min_args: 1,
                max_args: 1,
                static_methods: vector_BuiltinFunction::new(),
                static_properties: vector_string_view::new(),
                params: span_const_ArgSpec::new(),
            };
            *a_47.add(16) = BuiltinGlobal {
                name: string_view { __data_: c"FinalizationRegistry".as_ptr(), __size_: 20 },
                type_: js_type::kClass,
                constructible: true,
                instance_type: js_type::kFinalizationRegistry,
                min_args: 1,
                max_args: 1,
                static_methods: vector_BuiltinFunction::new(),
                static_properties: vector_string_view::new(),
                params: span_const_ArgSpec::new(),
            };
            let v_58 = a_47.add(17);
            (*v_58).name = string_view { __data_: c"Promise".as_ptr(), __size_: 7 };
            (*v_58).type_ = js_type::kClass;
            (*v_58).constructible = true;
            (*v_58).instance_type = js_type::kPromise;
            (*v_58).min_args = 1;
            (*v_58).max_args = 1;
            let t_83: [BuiltinFunction; 8] = [
                F(
                    string_view { __data_: c"resolve".as_ptr(), __size_: 7 },
                    0,
                    1,
                    js_type::kPromise,
                    js_type::kUnknown,
                    js_type::kUnknown,
                    js_type::kUnknown,
                ),
                F(
                    string_view { __data_: c"reject".as_ptr(), __size_: 6 },
                    0,
                    1,
                    js_type::kPromise,
                    js_type::kUnknown,
                    js_type::kUnknown,
                    js_type::kUnknown,
                ),
                F(
                    string_view { __data_: c"all".as_ptr(), __size_: 3 },
                    1,
                    1,
                    js_type::kPromise,
                    js_type::kArray,
                    js_type::kUnknown,
                    js_type::kUnknown,
                ),
                F(
                    string_view { __data_: c"allSettled".as_ptr(), __size_: 10 },
                    1,
                    1,
                    js_type::kPromise,
                    js_type::kArray,
                    js_type::kUnknown,
                    js_type::kUnknown,
                ),
                F(
                    string_view { __data_: c"race".as_ptr(), __size_: 4 },
                    1,
                    1,
                    js_type::kPromise,
                    js_type::kArray,
                    js_type::kUnknown,
                    js_type::kUnknown,
                ),
                F(
                    string_view { __data_: c"any".as_ptr(), __size_: 3 },
                    1,
                    1,
                    js_type::kPromise,
                    js_type::kArray,
                    js_type::kUnknown,
                    js_type::kUnknown,
                ),
                F(
                    string_view { __data_: c"withResolvers".as_ptr(), __size_: 13 },
                    0,
                    0,
                    js_type::kObject,
                    js_type::kUnknown,
                    js_type::kUnknown,
                    js_type::kUnknown,
                ),
                F(
                    string_view { __data_: c"try".as_ptr(), __size_: 3 },
                    1,
                    2,
                    js_type::kPromise,
                    js_type::kFunction,
                    js_type::kUnknown,
                    js_type::kUnknown,
                ),
            ];
            vector_BuiltinFunction::ctor_initializer_list_BuiltinFunction(
                &raw mut (*v_58).static_methods,
                initializer_list_BuiltinFunction { __begin_: &raw const t_83 as *const BuiltinFunction, __size_: 8 },
            );
            (*v_58).static_properties = vector_string_view::new();
            (*v_58).params = span_const_ArgSpec::new();
            *a_47.add(18) = BuiltinGlobal {
                name: string_view { __data_: c"RegExp".as_ptr(), __size_: 6 },
                type_: js_type::kClass,
                constructible: true,
                instance_type: js_type::kRegExp,
                min_args: 1,
                max_args: 2,
                static_methods: vector_BuiltinFunction::new(),
                static_properties: vector_string_view::new(),
                params: span_const_ArgSpec::new(),
            };
            let v_59 = a_47.add(19);
            (*v_59).name = string_view { __data_: c"Date".as_ptr(), __size_: 4 };
            (*v_59).type_ = js_type::kClass;
            (*v_59).constructible = true;
            (*v_59).instance_type = js_type::kDate;
            (*v_59).min_args = 0;
            (*v_59).max_args = 1;
            let t_84: [BuiltinFunction; 1] = [F(
                string_view { __data_: c"now".as_ptr(), __size_: 3 },
                0,
                0,
                js_type::kNumber,
                js_type::kUnknown,
                js_type::kUnknown,
                js_type::kUnknown,
            )];
            vector_BuiltinFunction::ctor_initializer_list_BuiltinFunction(
                &raw mut (*v_59).static_methods,
                initializer_list_BuiltinFunction { __begin_: &raw const t_84 as *const BuiltinFunction, __size_: 1 },
            );
            (*v_59).static_properties = vector_string_view::new();
            (*v_59).params = span_const_ArgSpec::new();
            let v_60 = a_47.add(20);
            (*v_60).name = string_view { __data_: c"Error".as_ptr(), __size_: 5 };
            (*v_60).type_ = js_type::kClass;
            (*v_60).constructible = true;
            (*v_60).instance_type = js_type::kError;
            (*v_60).min_args = 0;
            (*v_60).max_args = 2;
            let t_85: [BuiltinFunction; 1] = [F(
                string_view { __data_: c"captureStackTrace".as_ptr(), __size_: 17 },
                1,
                1,
                js_type::kNullish,
                js_type::kObject,
                js_type::kUnknown,
                js_type::kUnknown,
            )];
            vector_BuiltinFunction::ctor_initializer_list_BuiltinFunction(
                &raw mut (*v_60).static_methods,
                initializer_list_BuiltinFunction { __begin_: &raw const t_85 as *const BuiltinFunction, __size_: 1 },
            );
            (*v_60).static_properties = vector_string_view::new();
            (*v_60).params = span_const_ArgSpec::new();
            *a_47.add(21) = BuiltinGlobal {
                name: string_view { __data_: c"TypeError".as_ptr(), __size_: 9 },
                type_: js_type::kClass,
                constructible: true,
                instance_type: js_type::kError,
                min_args: 0,
                max_args: 1,
                static_methods: vector_BuiltinFunction::new(),
                static_properties: vector_string_view::new(),
                params: span_const_ArgSpec::new(),
            };
            *a_47.add(22) = BuiltinGlobal {
                name: string_view { __data_: c"RangeError".as_ptr(), __size_: 10 },
                type_: js_type::kClass,
                constructible: true,
                instance_type: js_type::kError,
                min_args: 0,
                max_args: 1,
                static_methods: vector_BuiltinFunction::new(),
                static_properties: vector_string_view::new(),
                params: span_const_ArgSpec::new(),
            };
            let v_61 = a_47.add(23);
            (*v_61).name = string_view { __data_: c"ArrayBuffer".as_ptr(), __size_: 11 };
            (*v_61).type_ = js_type::kClass;
            (*v_61).constructible = true;
            (*v_61).instance_type = js_type::kArrayBuffer;
            (*v_61).min_args = 1;
            (*v_61).max_args = 2;
            let t_86: [BuiltinFunction; 1] = [F(
                string_view { __data_: c"isView".as_ptr(), __size_: 6 },
                1,
                1,
                js_type::kBoolean,
                js_type::kUnknown,
                js_type::kUnknown,
                js_type::kUnknown,
            )];
            vector_BuiltinFunction::ctor_initializer_list_BuiltinFunction(
                &raw mut (*v_61).static_methods,
                initializer_list_BuiltinFunction { __begin_: &raw const t_86 as *const BuiltinFunction, __size_: 1 },
            );
            (*v_61).static_properties = vector_string_view::new();
            (*v_61).params = span_const_ArgSpec::new();
            *a_47.add(24) = BuiltinGlobal {
                name: string_view { __data_: c"SharedArrayBuffer".as_ptr(), __size_: 17 },
                type_: js_type::kClass,
                constructible: true,
                instance_type: js_type::kSharedArrayBuffer,
                min_args: 1,
                max_args: 2,
                static_methods: vector_BuiltinFunction::new(),
                static_properties: vector_string_view::new(),
                params: span_const_ArgSpec::new(),
            };
            *a_47.add(25) = BuiltinGlobal {
                name: string_view { __data_: c"DataView".as_ptr(), __size_: 8 },
                type_: js_type::kClass,
                constructible: true,
                instance_type: js_type::kDataView,
                min_args: 1,
                max_args: 3,
                static_methods: vector_BuiltinFunction::new(),
                static_properties: vector_string_view::new(),
                params: span_const_ArgSpec::new(),
            };
            let v_62 = a_47.add(26);
            (*v_62).name = string_view { __data_: c"Uint8Array".as_ptr(), __size_: 10 };
            (*v_62).type_ = js_type::kClass;
            (*v_62).constructible = true;
            (*v_62).instance_type = js_type::kTypedArray;
            (*v_62).min_args = 0;
            (*v_62).max_args = 3;
            let t_87: [BuiltinFunction; 2] = [
                F(
                    string_view { __data_: c"from".as_ptr(), __size_: 4 },
                    1,
                    1,
                    js_type::kTypedArray,
                    js_type::kArray,
                    js_type::kUnknown,
                    js_type::kUnknown,
                ),
                F(
                    string_view { __data_: c"of".as_ptr(), __size_: 2 },
                    0,
                    3,
                    js_type::kTypedArray,
                    js_type::kNumber,
                    js_type::kNumber,
                    js_type::kNumber,
                ),
            ];
            vector_BuiltinFunction::ctor_initializer_list_BuiltinFunction(
                &raw mut (*v_62).static_methods,
                initializer_list_BuiltinFunction { __begin_: &raw const t_87 as *const BuiltinFunction, __size_: 2 },
            );
            let t_88: [string_view; 1] = [string_view { __data_: c"BYTES_PER_ELEMENT".as_ptr(), __size_: 17 }];
            vector_string_view::ctor_initializer_list_string_view(
                &raw mut (*v_62).static_properties,
                initializer_list_string_view { __begin_: &raw const t_88 as *const string_view, __size_: 1 },
            );
            (*v_62).params = span_const_ArgSpec::new();
            *a_47.add(27) = BuiltinGlobal {
                name: string_view { __data_: c"Int8Array".as_ptr(), __size_: 9 },
                type_: js_type::kClass,
                constructible: true,
                instance_type: js_type::kTypedArray,
                min_args: 0,
                max_args: 3,
                static_methods: vector_BuiltinFunction::new(),
                static_properties: vector_string_view::new(),
                params: span_const_ArgSpec::new(),
            };
            *a_47.add(28) = BuiltinGlobal {
                name: string_view { __data_: c"Uint8ClampedArray".as_ptr(), __size_: 17 },
                type_: js_type::kClass,
                constructible: true,
                instance_type: js_type::kTypedArray,
                min_args: 0,
                max_args: 3,
                static_methods: vector_BuiltinFunction::new(),
                static_properties: vector_string_view::new(),
                params: span_const_ArgSpec::new(),
            };
            *a_47.add(29) = BuiltinGlobal {
                name: string_view { __data_: c"Int16Array".as_ptr(), __size_: 10 },
                type_: js_type::kClass,
                constructible: true,
                instance_type: js_type::kTypedArray,
                min_args: 0,
                max_args: 3,
                static_methods: vector_BuiltinFunction::new(),
                static_properties: vector_string_view::new(),
                params: span_const_ArgSpec::new(),
            };
            *a_47.add(30) = BuiltinGlobal {
                name: string_view { __data_: c"Uint16Array".as_ptr(), __size_: 11 },
                type_: js_type::kClass,
                constructible: true,
                instance_type: js_type::kTypedArray,
                min_args: 0,
                max_args: 3,
                static_methods: vector_BuiltinFunction::new(),
                static_properties: vector_string_view::new(),
                params: span_const_ArgSpec::new(),
            };
            *a_47.add(31) = BuiltinGlobal {
                name: string_view { __data_: c"Int32Array".as_ptr(), __size_: 10 },
                type_: js_type::kClass,
                constructible: true,
                instance_type: js_type::kTypedArray,
                min_args: 0,
                max_args: 3,
                static_methods: vector_BuiltinFunction::new(),
                static_properties: vector_string_view::new(),
                params: span_const_ArgSpec::new(),
            };
            *a_47.add(32) = BuiltinGlobal {
                name: string_view { __data_: c"Uint32Array".as_ptr(), __size_: 11 },
                type_: js_type::kClass,
                constructible: true,
                instance_type: js_type::kTypedArray,
                min_args: 0,
                max_args: 3,
                static_methods: vector_BuiltinFunction::new(),
                static_properties: vector_string_view::new(),
                params: span_const_ArgSpec::new(),
            };
            *a_47.add(33) = BuiltinGlobal {
                name: string_view { __data_: c"Float32Array".as_ptr(), __size_: 12 },
                type_: js_type::kClass,
                constructible: true,
                instance_type: js_type::kTypedArray,
                min_args: 0,
                max_args: 3,
                static_methods: vector_BuiltinFunction::new(),
                static_properties: vector_string_view::new(),
                params: span_const_ArgSpec::new(),
            };
            *a_47.add(34) = BuiltinGlobal {
                name: string_view { __data_: c"Float64Array".as_ptr(), __size_: 12 },
                type_: js_type::kClass,
                constructible: true,
                instance_type: js_type::kTypedArray,
                min_args: 0,
                max_args: 3,
                static_methods: vector_BuiltinFunction::new(),
                static_properties: vector_string_view::new(),
                params: span_const_ArgSpec::new(),
            };
            *a_47.add(35) = BuiltinGlobal {
                name: string_view { __data_: c"BigInt64Array".as_ptr(), __size_: 13 },
                type_: js_type::kClass,
                constructible: true,
                instance_type: js_type::kTypedArray,
                min_args: 0,
                max_args: 3,
                static_methods: vector_BuiltinFunction::new(),
                static_properties: vector_string_view::new(),
                params: span_const_ArgSpec::new(),
            };
            *a_47.add(36) = BuiltinGlobal {
                name: string_view { __data_: c"BigUint64Array".as_ptr(), __size_: 14 },
                type_: js_type::kClass,
                constructible: true,
                instance_type: js_type::kTypedArray,
                min_args: 0,
                max_args: 3,
                static_methods: vector_BuiltinFunction::new(),
                static_properties: vector_string_view::new(),
                params: span_const_ArgSpec::new(),
            };
            *a_47.add(37) = BuiltinGlobal {
                name: string_view { __data_: c"Float16Array".as_ptr(), __size_: 12 },
                type_: js_type::kClass,
                constructible: true,
                instance_type: js_type::kTypedArray,
                min_args: 0,
                max_args: 3,
                static_methods: vector_BuiltinFunction::new(),
                static_properties: vector_string_view::new(),
                params: span_const_ArgSpec::new(),
            };
            let v_63 = a_47.add(38);
            (*v_63).name = string_view { __data_: c"Proxy".as_ptr(), __size_: 5 };
            (*v_63).type_ = js_type::kClass;
            (*v_63).constructible = true;
            (*v_63).instance_type = js_type::kObject;
            (*v_63).min_args = 2;
            (*v_63).max_args = 2;
            let t_89: [BuiltinFunction; 1] = [F(
                string_view { __data_: c"revocable".as_ptr(), __size_: 9 },
                2,
                2,
                js_type::kObject,
                js_type::kObject,
                js_type::kObject,
                js_type::kUnknown,
            )];
            vector_BuiltinFunction::ctor_initializer_list_BuiltinFunction(
                &raw mut (*v_63).static_methods,
                initializer_list_BuiltinFunction { __begin_: &raw const t_89 as *const BuiltinFunction, __size_: 1 },
            );
            (*v_63).static_properties = vector_string_view::new();
            (*v_63).params = span_const_ArgSpec::new();
            let v_64 = a_47.add(39);
            (*v_64).name = string_view { __data_: c"Atomics".as_ptr(), __size_: 7 };
            (*v_64).type_ = js_type::kObject;
            (*v_64).constructible = false;
            (*v_64).instance_type = js_type::kObject;
            (*v_64).min_args = 0;
            (*v_64).max_args = 0;
            let t_90: [BuiltinFunction; 4] = [
                F(
                    string_view { __data_: c"add".as_ptr(), __size_: 3 },
                    3,
                    3,
                    js_type::kNumber,
                    js_type::kTypedArray,
                    js_type::kNumber,
                    js_type::kNumber,
                ),
                F(
                    string_view { __data_: c"load".as_ptr(), __size_: 4 },
                    2,
                    2,
                    js_type::kNumber,
                    js_type::kTypedArray,
                    js_type::kNumber,
                    js_type::kUnknown,
                ),
                F(
                    string_view { __data_: c"store".as_ptr(), __size_: 5 },
                    3,
                    3,
                    js_type::kNumber,
                    js_type::kTypedArray,
                    js_type::kNumber,
                    js_type::kNumber,
                ),
                F(
                    string_view { __data_: c"compareExchange".as_ptr(), __size_: 15 },
                    4,
                    4,
                    js_type::kNumber,
                    js_type::kTypedArray,
                    js_type::kNumber,
                    js_type::kNumber,
                ),
            ];
            vector_BuiltinFunction::ctor_initializer_list_BuiltinFunction(
                &raw mut (*v_64).static_methods,
                initializer_list_BuiltinFunction { __begin_: &raw const t_90 as *const BuiltinFunction, __size_: 4 },
            );
            (*v_64).static_properties = vector_string_view::new();
            (*v_64).params = span_const_ArgSpec::new();
            let v_65 = a_47.add(40);
            (*v_65).name = string_view { __data_: c"Iterator".as_ptr(), __size_: 8 };
            (*v_65).type_ = js_type::kClass;
            (*v_65).constructible = false;
            (*v_65).instance_type = js_type::kObject;
            (*v_65).min_args = 0;
            (*v_65).max_args = 0;
            let t_91: [BuiltinFunction; 1] = [F(
                string_view { __data_: c"from".as_ptr(), __size_: 4 },
                1,
                1,
                js_type::kObject,
                js_type::kUnknown,
                js_type::kUnknown,
                js_type::kUnknown,
            )];
            vector_BuiltinFunction::ctor_initializer_list_BuiltinFunction(
                &raw mut (*v_65).static_methods,
                initializer_list_BuiltinFunction { __begin_: &raw const t_91 as *const BuiltinFunction, __size_: 1 },
            );
            let t_92: [string_view; 1] = [string_view { __data_: c"prototype".as_ptr(), __size_: 9 }];
            vector_string_view::ctor_initializer_list_string_view(
                &raw mut (*v_65).static_properties,
                initializer_list_string_view { __begin_: &raw const t_92 as *const string_view, __size_: 1 },
            );
            (*v_65).params = span_const_ArgSpec::new();
            *a_47.add(41) = BuiltinGlobal {
                name: string_view { __data_: c"globalThis".as_ptr(), __size_: 10 },
                type_: js_type::kObject,
                constructible: false,
                instance_type: js_type::kObject,
                min_args: 0,
                max_args: 0,
                static_methods: vector_BuiltinFunction::new(),
                static_properties: vector_string_view::new(),
                params: span_const_ArgSpec::new(),
            };
            *a_47.add(42) = BuiltinGlobal {
                name: string_view { __data_: c"parseInt".as_ptr(), __size_: 8 },
                type_: js_type::kFunction,
                constructible: false,
                instance_type: js_type::kNumber,
                min_args: 1,
                max_args: 2,
                static_methods: vector_BuiltinFunction::new(),
                static_properties: vector_string_view::new(),
                params: span_const_ArgSpec::new(),
            };
            *a_47.add(43) = BuiltinGlobal {
                name: string_view { __data_: c"parseFloat".as_ptr(), __size_: 10 },
                type_: js_type::kFunction,
                constructible: false,
                instance_type: js_type::kNumber,
                min_args: 1,
                max_args: 1,
                static_methods: vector_BuiltinFunction::new(),
                static_properties: vector_string_view::new(),
                params: span_const_ArgSpec::new(),
            };
            *a_47.add(44) = BuiltinGlobal {
                name: string_view { __data_: c"isNaN".as_ptr(), __size_: 5 },
                type_: js_type::kFunction,
                constructible: false,
                instance_type: js_type::kBoolean,
                min_args: 1,
                max_args: 1,
                static_methods: vector_BuiltinFunction::new(),
                static_properties: vector_string_view::new(),
                params: span_const_ArgSpec::new(),
            };
            *a_47.add(45) = BuiltinGlobal {
                name: string_view { __data_: c"isFinite".as_ptr(), __size_: 8 },
                type_: js_type::kFunction,
                constructible: false,
                instance_type: js_type::kBoolean,
                min_args: 1,
                max_args: 1,
                static_methods: vector_BuiltinFunction::new(),
                static_properties: vector_string_view::new(),
                params: span_const_ArgSpec::new(),
            };
            *a_47.add(46) = BuiltinGlobal {
                name: string_view { __data_: c"encodeURIComponent".as_ptr(), __size_: 18 },
                type_: js_type::kFunction,
                constructible: false,
                instance_type: js_type::kString,
                min_args: 1,
                max_args: 1,
                static_methods: vector_BuiltinFunction::new(),
                static_properties: vector_string_view::new(),
                params: span_const_ArgSpec::new(),
            };
            *a_47.add(47) = BuiltinGlobal {
                name: string_view { __data_: c"decodeURIComponent".as_ptr(), __size_: 18 },
                type_: js_type::kFunction,
                constructible: false,
                instance_type: js_type::kString,
                min_args: 1,
                max_args: 1,
                static_methods: vector_BuiltinFunction::new(),
                static_properties: vector_string_view::new(),
                params: span_const_ArgSpec::new(),
            };
            *a_47.add(48) = BuiltinGlobal {
                name: string_view { __data_: c"escape".as_ptr(), __size_: 6 },
                type_: js_type::kFunction,
                constructible: false,
                instance_type: js_type::kString,
                min_args: 1,
                max_args: 1,
                static_methods: vector_BuiltinFunction::new(),
                static_properties: vector_string_view::new(),
                params: span_const_ArgSpec::new(),
            };
            *a_47.add(49) = BuiltinGlobal {
                name: string_view { __data_: c"gc".as_ptr(), __size_: 2 },
                type_: js_type::kFunction,
                constructible: false,
                instance_type: js_type::kNullish,
                min_args: 0,
                max_args: 1,
                static_methods: vector_BuiltinFunction::new(),
                static_properties: vector_string_view::new(),
                params: span_const_ArgSpec::new(),
            };
            vector_BuiltinGlobal::op_assign(
                &raw mut (*this).globals_,
                initializer_list_BuiltinGlobal { __begin_: t_46.live() as *const BuiltinGlobal, __size_: 50 },
            )
        };
        // --- natives (all safe with --fuzzing)
        // --------------------------------------
        vector_NativeFunction::op_assign(
            &raw mut (*this).natives_,
            initializer_list_NativeFunction {
                __begin_: &[
                    NativeFunction {
                        name: string_view { __data_: c"PrepareFunctionForOptimization".as_ptr(), __size_: 30 },
                        args: 1,
                        arg_type: js_type::kFunction,
                    },
                    NativeFunction {
                        name: string_view { __data_: c"OptimizeFunctionOnNextCall".as_ptr(), __size_: 26 },
                        args: 1,
                        arg_type: js_type::kFunction,
                    },
                    NativeFunction {
                        name: string_view { __data_: c"OptimizeMaglevOnNextCall".as_ptr(), __size_: 24 },
                        args: 1,
                        arg_type: js_type::kFunction,
                    },
                    NativeFunction {
                        name: string_view { __data_: c"CompileBaseline".as_ptr(), __size_: 15 },
                        args: 1,
                        arg_type: js_type::kFunction,
                    },
                    NativeFunction {
                        name: string_view { __data_: c"DeoptimizeFunction".as_ptr(), __size_: 18 },
                        args: 1,
                        arg_type: js_type::kFunction,
                    },
                    NativeFunction {
                        name: string_view { __data_: c"DeoptimizeNow".as_ptr(), __size_: 13 },
                        args: 0,
                        arg_type: js_type::kUnknown,
                    },
                    NativeFunction {
                        name: string_view { __data_: c"NeverOptimizeFunction".as_ptr(), __size_: 21 },
                        args: 1,
                        arg_type: js_type::kFunction,
                    },
                    NativeFunction {
                        name: string_view { __data_: c"OptimizeOsr".as_ptr(), __size_: 11 },
                        args: 0,
                        arg_type: js_type::kUnknown,
                    },
                    NativeFunction {
                        name: string_view { __data_: c"BaselineOsr".as_ptr(), __size_: 11 },
                        args: 0,
                        arg_type: js_type::kUnknown,
                    },
                    NativeFunction {
                        name: string_view { __data_: c"SimulateNewspaceFull".as_ptr(), __size_: 20 },
                        args: 0,
                        arg_type: js_type::kUnknown,
                    },
                    NativeFunction {
                        name: string_view { __data_: c"ArrayBufferDetach".as_ptr(), __size_: 17 },
                        args: 1,
                        arg_type: js_type::kArrayBuffer,
                    },
                    NativeFunction {
                        name: string_view { __data_: c"HaveSameMap".as_ptr(), __size_: 11 },
                        args: 2,
                        arg_type: js_type::kObject,
                    },
                    NativeFunction {
                        name: string_view { __data_: c"HasFastProperties".as_ptr(), __size_: 17 },
                        args: 1,
                        arg_type: js_type::kObject,
                    },
                    NativeFunction {
                        name: string_view { __data_: c"HasSmiElements".as_ptr(), __size_: 14 },
                        args: 1,
                        arg_type: js_type::kArray,
                    },
                    NativeFunction {
                        name: string_view { __data_: c"HasDoubleElements".as_ptr(), __size_: 17 },
                        args: 1,
                        arg_type: js_type::kArray,
                    },
                    NativeFunction {
                        name: string_view { __data_: c"HasHoleyElements".as_ptr(), __size_: 16 },
                        args: 1,
                        arg_type: js_type::kArray,
                    },
                    NativeFunction {
                        name: string_view { __data_: c"HasDictionaryElements".as_ptr(), __size_: 21 },
                        args: 1,
                        arg_type: js_type::kArray,
                    },
                    NativeFunction {
                        name: string_view { __data_: c"NormalizeElements".as_ptr(), __size_: 17 },
                        args: 1,
                        arg_type: js_type::kArray,
                    },
                    NativeFunction {
                        name: string_view { __data_: c"ToFastProperties".as_ptr(), __size_: 16 },
                        args: 1,
                        arg_type: js_type::kObject,
                    },
                    NativeFunction {
                        name: string_view { __data_: c"InternalizeString".as_ptr(), __size_: 17 },
                        args: 1,
                        arg_type: js_type::kString,
                    },
                    NativeFunction {
                        name: string_view { __data_: c"ConstructConsString".as_ptr(), __size_: 19 },
                        args: 2,
                        arg_type: js_type::kString,
                    },
                    NativeFunction {
                        name: string_view { __data_: c"ConstructSlicedString".as_ptr(), __size_: 21 },
                        args: 2,
                        arg_type: js_type::kString,
                    },
                    NativeFunction {
                        name: string_view { __data_: c"FlattenString".as_ptr(), __size_: 13 },
                        args: 1,
                        arg_type: js_type::kString,
                    },
                    NativeFunction {
                        name: string_view { __data_: c"IsBeingInterpreted".as_ptr(), __size_: 18 },
                        args: 0,
                        arg_type: js_type::kUnknown,
                    },
                    NativeFunction {
                        name: string_view { __data_: c"SetAllocationTimeout".as_ptr(), __size_: 20 },
                        args: 2,
                        arg_type: js_type::kNumber,
                    },
                    NativeFunction {
                        name: string_view { __data_: c"WasmStruct".as_ptr(), __size_: 10 },
                        args: 0,
                        arg_type: js_type::kUnknown,
                    },
                    NativeFunction {
                        name: string_view { __data_: c"WasmArray".as_ptr(), __size_: 9 },
                        args: 0,
                        arg_type: js_type::kUnknown,
                    },
                    NativeFunction {
                        name: string_view { __data_: c"GetHoleNaN".as_ptr(), __size_: 10 },
                        args: 0,
                        arg_type: js_type::kUnknown,
                    },
                    NativeFunction {
                        name: string_view { __data_: c"GetUndefinedNaN".as_ptr(), __size_: 15 },
                        args: 0,
                        arg_type: js_type::kUnknown,
                    },
                    NativeFunction {
                        name: string_view { __data_: c"AllocateHeapNumberWithValue".as_ptr(), __size_: 27 },
                        args: 1,
                        arg_type: js_type::kNumber,
                    },
                    NativeFunction {
                        name: string_view { __data_: c"ConstructThinString".as_ptr(), __size_: 19 },
                        args: 1,
                        arg_type: js_type::kString,
                    },
                    NativeFunction {
                        name: string_view { __data_: c"ConstructInternalizedString".as_ptr(), __size_: 27 },
                        args: 1,
                        arg_type: js_type::kString,
                    },
                    NativeFunction {
                        name: string_view { __data_: c"MajorGCForCompilerTesting".as_ptr(), __size_: 25 },
                        args: 0,
                        arg_type: js_type::kUnknown,
                    },
                    NativeFunction {
                        name: string_view { __data_: c"SetDispatchTableGCInterval".as_ptr(), __size_: 26 },
                        args: 1,
                        arg_type: js_type::kNumber,
                    },
                    NativeFunction {
                        name: string_view { __data_: c"VerifyType".as_ptr(), __size_: 10 },
                        args: 1,
                        arg_type: js_type::kUnknown,
                    },
                ] as *const [NativeFunction; 35] as *const NativeFunction,
                __size_: 35,
            },
        );
        vector_string_view::op_assign_initializer_list_string_view(
            &raw mut (*this).property_names_,
            initializer_list_string_view {
                __begin_: &[
                    string_view { __data_: c"a".as_ptr(), __size_: 1 },
                    string_view { __data_: c"b".as_ptr(), __size_: 1 },
                    string_view { __data_: c"c".as_ptr(), __size_: 1 },
                    string_view { __data_: c"d".as_ptr(), __size_: 1 },
                    string_view { __data_: c"x".as_ptr(), __size_: 1 },
                    string_view { __data_: c"y".as_ptr(), __size_: 1 },
                    string_view { __data_: c"z".as_ptr(), __size_: 1 },
                    string_view { __data_: c"foo".as_ptr(), __size_: 3 },
                    string_view { __data_: c"bar".as_ptr(), __size_: 3 },
                    string_view { __data_: c"baz".as_ptr(), __size_: 3 },
                    string_view { __data_: c"length".as_ptr(), __size_: 6 },
                    string_view { __data_: c"name".as_ptr(), __size_: 4 },
                    string_view { __data_: c"value".as_ptr(), __size_: 5 },
                    string_view { __data_: c"valueOf".as_ptr(), __size_: 7 },
                    string_view { __data_: c"toString".as_ptr(), __size_: 8 },
                    string_view { __data_: c"constructor".as_ptr(), __size_: 11 },
                    string_view { __data_: c"prototype".as_ptr(), __size_: 9 },
                    string_view { __data_: c"__proto__".as_ptr(), __size_: 9 },
                    string_view { __data_: c"get".as_ptr(), __size_: 3 },
                    string_view { __data_: c"set".as_ptr(), __size_: 3 },
                    string_view { __data_: c"then".as_ptr(), __size_: 4 },
                    string_view { __data_: c"next".as_ptr(), __size_: 4 },
                    string_view { __data_: c"done".as_ptr(), __size_: 4 },
                    string_view { __data_: c"0".as_ptr(), __size_: 1 },
                    string_view { __data_: c"1".as_ptr(), __size_: 1 },
                    string_view { __data_: c"2".as_ptr(), __size_: 1 },
                    string_view { __data_: c"100".as_ptr(), __size_: 3 },
                    string_view { __data_: c"4294967295".as_ptr(), __size_: 10 },
                    string_view { __data_: c"-1".as_ptr(), __size_: 2 },
                    string_view { __data_: c"1.5".as_ptr(), __size_: 3 },
                    string_view { __data_: c"key".as_ptr(), __size_: 3 },
                    string_view { __data_: c"size".as_ptr(), __size_: 4 },
                    string_view { __data_: c"callee".as_ptr(), __size_: 6 },
                    string_view { __data_: c"caller".as_ptr(), __size_: 6 },
                    string_view { __data_: c"arguments".as_ptr(), __size_: 9 },
                    string_view { __data_: c"Symbol.iterator".as_ptr(), __size_: 15 },
                    string_view { __data_: c"Symbol.toPrimitive".as_ptr(), __size_: 18 },
                    string_view { __data_: c"Symbol.hasInstance".as_ptr(), __size_: 18 },
                    string_view { __data_: c"Symbol.species".as_ptr(), __size_: 14 },
                ] as *const [string_view; 39] as *const string_view,
                __size_: 39,
            },
        );
        vector_f64::op_assign_initializer_list_f64(
            &raw mut (*this).numbers_,
            initializer_list_f64 {
                __begin_: &[
                    0.0f64,
                    -0.0,
                    1.0,
                    -1.0,
                    2.0,
                    3.0,
                    4.0,
                    7.0,
                    8.0,
                    1e01,
                    16.0,
                    31.0,
                    32.0,
                    42.0,
                    63.0,
                    64.0,
                    1e02,
                    127.0,
                    128.0,
                    255.0,
                    256.0,
                    1e03,
                    1023.0,
                    1024.0,
                    4095.0,
                    4096.0,
                    65535.0,
                    65536.0,
                    1e5,
                    1e6,
                    16777215.0,
                    16777216.0,
                    1073741823.0,
                    1073741824.0,
                    -1073741824.0,
                    -1073741825.0,
                    2147483647.0,
                    2147483648.0,
                    -2147483648.0,
                    -2147483649.0,
                    4294967295.0,
                    4294967296.0,
                    1e10,
                    9007199254740991.0,
                    9007199254740992.0,
                    -9007199254740991.0,
                    1e21,
                    1e300,
                    f64::MAX,
                    5e-324,
                    f64::MIN_POSITIVE,
                    0.1,
                    0.5,
                    1.5,
                    -1.5,
                    0.3,
                    1.0 / 3.0,
                    f64::NAN,
                    f64::INFINITY,
                    -f64::INFINITY,
                ] as *const [f64; 60] as *const f64,
                __size_: 60,
            },
        );
        vector_string_view::op_assign_initializer_list_string_view(
            &raw mut (*this).strings_,
            initializer_list_string_view {
                __begin_: &[
                    string_view { __data_: rt::EMPTY.as_ptr(), __size_: 0 },
                    string_view { __data_: c"a".as_ptr(), __size_: 1 },
                    string_view { __data_: c"ab".as_ptr(), __size_: 2 },
                    string_view { __data_: c"abc".as_ptr(), __size_: 3 },
                    string_view { __data_: c"foo".as_ptr(), __size_: 3 },
                    string_view { __data_: c"bar".as_ptr(), __size_: 3 },
                    string_view { __data_: c"0".as_ptr(), __size_: 1 },
                    string_view { __data_: c"1".as_ptr(), __size_: 1 },
                    string_view { __data_: c"-1".as_ptr(), __size_: 2 },
                    string_view { __data_: c"1.5".as_ptr(), __size_: 3 },
                    string_view { __data_: c"NaN".as_ptr(), __size_: 3 },
                    string_view { __data_: c"undefined".as_ptr(), __size_: 9 },
                    string_view { __data_: c"null".as_ptr(), __size_: 4 },
                    string_view { __data_: c"true".as_ptr(), __size_: 4 },
                    string_view { __data_: c"length".as_ptr(), __size_: 6 },
                    string_view { __data_: c"constructor".as_ptr(), __size_: 11 },
                    string_view { __data_: c"__proto__".as_ptr(), __size_: 9 },
                    string_view { __data_: c"valueOf".as_ptr(), __size_: 7 },
                    string_view { __data_: c"toString".as_ptr(), __size_: 8 },
                    string_view { __data_: c"prototype".as_ptr(), __size_: 9 },
                    string_view { __data_: c"hello world".as_ptr(), __size_: 11 },
                    string_view { __data_: c"éèà".as_ptr(), __size_: 6 },
                    string_view { __data_: c"€".as_ptr(), __size_: 3 },
                    string_view { __data_: c"😀".as_ptr(), __size_: 4 },
                    string_view { __data_: c"\\u0000".as_ptr(), __size_: 6 },
                    string_view { __data_: c" ".as_ptr(), __size_: 1 },
                    string_view { __data_: c"\t\n".as_ptr(), __size_: 2 },
                    string_view { __data_: c"x".as_ptr(), __size_: 1 },
                    string_view { __data_: c"\x7f".as_ptr(), __size_: 1 },
                    string_view { __data_: c"\\n".as_ptr(), __size_: 2 },
                ] as *const [string_view; 30] as *const string_view,
                __size_: 30,
            },
        );
        vector_pair_string_view_string_view::op_assign(&raw mut (*this).regexps_, initializer_list_pair_string_view_string_view { __begin_: &[pair_string_view_string_view::__Cr_new_i8_array_ref_i8_array_ref_0_i8_array_ref_i8_array_ref_155_db321(c"a".as_ptr() as *const [i8; 2], rt::EMPTY.as_ptr() as *const [i8; 1]), pair_string_view_string_view::__Cr_new_i8_array_ref_i8_array_ref_0_i8_array_ref_i8_array_ref_155_665de(c"(a|b)*".as_ptr() as *const [i8; 7], c"g".as_ptr() as *const [i8; 2]), pair_string_view_string_view::__Cr_new_i8_array_ref_i8_array_ref_0_i8_array_ref_i8_array_ref_155_6c06b(c"\\d+".as_ptr() as *const [i8; 4], c"u".as_ptr() as *const [i8; 2]), pair_string_view_string_view::__Cr_new_i8_array_ref_i8_array_ref_0_i8_array_ref_i8_array_ref_155_7b7c5(c"^$".as_ptr() as *const [i8; 3], c"m".as_ptr() as *const [i8; 2]), pair_string_view_string_view::__Cr_new_i8_array_ref_i8_array_ref_0_i8_array_ref_i8_array_ref_155_aca00(c"[a-z]+".as_ptr() as *const [i8; 7], c"gi".as_ptr() as *const [i8; 3]), pair_string_view_string_view::__Cr_new_i8_array_ref_i8_array_ref_0_i8_array_ref_i8_array_ref_155_ce40d(c"(?<x>a)\\k<x>".as_ptr() as *const [i8; 13], rt::EMPTY.as_ptr() as *const [i8; 1]), pair_string_view_string_view::__Cr_new_i8_array_ref_i8_array_ref_0_i8_array_ref_i8_array_ref_155_3b14c(c".".as_ptr() as *const [i8; 2], c"s".as_ptr() as *const [i8; 2]), pair_string_view_string_view::__Cr_new_i8_array_ref_i8_array_ref_0_i8_array_ref_i8_array_ref_155_6c06b(c"a*?".as_ptr() as *const [i8; 4], c"y".as_ptr() as *const [i8; 2]), pair_string_view_string_view::__Cr_new_i8_array_ref_i8_array_ref_0_i8_array_ref_i8_array_ref_155_e42eb(c"\\p{L}".as_ptr() as *const [i8; 6], c"v".as_ptr() as *const [i8; 2]), pair_string_view_string_view::__Cr_new_i8_array_ref_i8_array_ref_0_i8_array_ref_i8_array_ref_155_50ad3(c"(?:)".as_ptr() as *const [i8; 5], c"d".as_ptr() as *const [i8; 2])] as *const [pair_string_view_string_view; 10] as *const pair_string_view_string_view, __size_: 10 });
        Self::AddTypedModel(this);
    }

    pub unsafe fn ForType(this: *const Self, type_: JsType) -> *const BuiltinType {
        for t in rt::each(
            vector_BuiltinType::begin_const(&raw const (*this).types_).__i_,
            vector_BuiltinType::end_const(&raw const (*this).types_).__i_,
        ) {
            if (*t).type_ == type_ {
                return t;
            }
        }
        std::ptr::null::<BuiltinType>()
    }

    pub unsafe fn Global(this: *const Self, name: string_view) -> *const BuiltinGlobal {
        for g in rt::each(
            vector_BuiltinGlobal::begin_const(&raw const (*this).globals_).__i_,
            vector_BuiltinGlobal::end_const(&raw const (*this).globals_).__i_,
        ) {
            if op_eq_i8_char_traits_i8_1((*g).name, name) {
                return g;
            }
        }
        std::ptr::null::<BuiltinGlobal>()
    }

    pub unsafe fn ConstructorsOf(ret: *mut vector_const_BuiltinGlobal_ptr, this: *const Self, type_: JsType) {
        *ret = vector_const_BuiltinGlobal_ptr::new();
        let _result = rt::guard(ret);
        for g in rt::each(
            vector_BuiltinGlobal::begin_const(&raw const (*this).globals_).__i_,
            vector_BuiltinGlobal::end_const(&raw const (*this).globals_).__i_,
        ) {
            if (*g).constructible && (*g).instance_type == type_ {
                vector_const_BuiltinGlobal_ptr::push_back(ret, &mut { g });
            }
        }
        _result.forget();
    }

    pub unsafe fn discovered_member_count(this: *const Self) -> usize {
        let mut n: usize = 0;
        for api in rt::each(
            vector_DiscoveredApi::begin_const(&raw const (*this).discovered_).__i_,
            vector_DiscoveredApi::end_const(&raw const (*this).discovered_).__i_,
        ) {
            n = n.wrapping_add(
                vector_DiscoveredMember::size(&raw const (*api).statics)
                    .wrapping_add(vector_DiscoveredMember::size(&raw const (*api).methods))
                    .wrapping_add(vector_DiscoveredMember::size(&raw const (*api).getters)),
            );
        }
        n
    }

    pub unsafe fn Intern(this: *mut Self, mut text: string_view) -> string_view {
        deque_string::emplace_back_string_view_ref(&raw mut (*this).owned_strings_, &raw mut text);
        string::to_string_view(deque_string::__Cr_back_b0f31(&raw mut (*this).owned_strings_))
    }

    // static
    pub unsafe fn IntrospectionScript() -> string_view {
        // Printed as one JSON line: [{"p": "Intl.NumberFormat", "k": "C", "a": 0,
        // "s": [["supportedLocalesOf", 1]], "m": [["format", 1], ...], "g":
        // ["<getter name>", ...]}, ...]. Kinds: F function, C constructor, N
        // namespace object. Shell I/O, process control, threads and WebAssembly
        // are left out on purpose. The deny list names globals and members
        // (`d8.terminateNow`). A call of d8.terminateNow() ends the script, and no
        // try/catch can stop it.
        string_view::__Cr_new_i8_ptr_1bb49(Environment_IntrospectionScript_kScript.p() as *const i8)
    }
}

// Printed as one JSON line: [{"p": "Intl.NumberFormat", "k": "C", "a": 0,
// "s": [["supportedLocalesOf", 1]], "m": [["format", 1], ...], "g":
// ["<getter name>", ...]}, ...]. Kinds: F function, C constructor, N
// namespace object. Shell I/O, process control, threads and WebAssembly
// are left out on purpose. The deny list names globals and members
// (`d8.terminateNow`). A call of d8.terminateNow() ends the script, and no
// try/catch can stop it.
pub static Environment_IntrospectionScript_kScript: rt::Const<[i8; 4373]> = rt::Const::new(unsafe {
    rt::chars(b"(function() {\n  const out = [];\n  const seen = new Set();\n  const deny = new Set(['print', 'printErr', 'write', 'quit', 'load', 'read', 'readline',\n    'readbuffer', 'os', 'version', 'Worker', 'redline', 'testRunner',\n    'globalThis', 'setTimeout', 'queueMicrotask', 'arguments', '__redline_explore',\n    'd8.file', 'd8.log', 'd8.terminate', 'd8.terminateNow', 'd8.quit', 'd8.debugger',\n    'd8.profiler', 'd8.dom', 'd8.wasm', 'd8.promise.setHooks',\n    'Realm.dispose', 'Realm.navigate', 'Realm.detachGlobal', 'performance.measureMemory',\n    'Atomics.wait', 'Atomics.waitAsync', 'Atomics.pause']);\n  function isConstructor(f) {\n    try { Reflect.construct(function() {}, [], f); return true; } catch (e) { return false; }\n  }\n  function members(o, path) {\n    const statics = [], getters = [];\n    let names;\n    try { names = Object.getOwnPropertyNames(o); } catch (e) { return [statics, getters]; }\n    for (const n of names) {\n      if (deny.has(path + '.' + n) || n === 'constructor' || n === 'prototype' || n === '__proto__' ||\n          n === 'caller' || n === 'callee' || n === 'arguments' || n === 'length' ||\n          n === 'name') continue;\n      let d;\n      try { d = Object.getOwnPropertyDescriptor(o, n); } catch (e) { continue; }\n      if (!d) continue;\n      if (typeof d.get === 'function') { getters.push(n); continue; }\n      if (typeof d.value === 'function') {\n        let a = d.value.length;\n        statics.push([n, (typeof a === 'number' && a >= 0 && a < 10) ? a : 1]);\n      }\n    }\n    return [statics, getters];\n  }\n  function describe(path, v, depth) {\n    if (seen.has(v)) return;\n    const t = typeof v;\n    if (t === 'function') {\n      seen.add(v);\n      const ctor = isConstructor(v);\n      const [statics] = members(v, path);\n      let methods = [], getters = [];\n      if (ctor) {\n        let proto;\n        try { proto = v.prototype; } catch (e) {}\n        if (proto && typeof proto === 'object') {\n          [methods, getters] = members(proto, path + '.prototype');\n          // Subclasses (typed arrays, errors) inherit their methods from an\n          // intermediate prototype (%TypedArray%.prototype, Error.prototype).\n          let parent = null;\n          try { parent = Object.getPrototypeOf(proto); } catch (e) {}\n          if (parent && parent !== Object.prototype && parent !== Function.prototype) {\n            const [pm, pg] = members(parent, path + '.prototype');\n            methods = methods.concat(pm);\n            getters = getters.concat(pg);\n          }\n        }\n      }\n      out.push({p: path, k: ctor ? 'C' : 'F', a: v.length | 0, s: statics, m: methods, g: getters});\n      if (depth < 1) nested(path, v, depth);\n    } else if (t === 'object' && v !== null) {\n      seen.add(v);\n      const [statics, getters] = members(v, path);\n      out.push({p: path, k: 'N', a: 0, s: statics, m: [], g: getters});\n      if (depth < 2) nested(path, v, depth);\n    }\n  }\n  // A nested function is worth an entry of its own only if it is a class\n  // (uppercase name or a prototype with members); plain functions are\n  // already listed as statics of their namespace.\n  function isClassLike(f, name) {\n    if (!isConstructor(f)) return false;\n    const c = name.charCodeAt(0);\n    if (c >= 65 && c <= 90) return true;\n    try { return Object.getOwnPropertyNames(f.prototype).length > 1; } catch (e) { return false; }\n  }\n  function nested(path, v, depth) {\n    let names;\n    try { names = Object.getOwnPropertyNames(v); } catch (e) { return; }\n    for (const n of names) {\n      if (n === 'prototype' || n === 'constructor' || n === '__proto__') continue;\n      const p = path + '.' + n;\n      if (deny.has(p)) continue;\n      let d;\n      try { d = Object.getOwnPropertyDescriptor(v, n); } catch (e) { continue; }\n      if (!d || !('value' in d)) continue;\n      const w = d.value;\n      if (typeof w === 'object' && w !== null && !Array.isArray(w)) describe(p, w, depth + 1);\n      else if (typeof w === 'function' && isClassLike(w, n)) describe(p, w, depth + 1);\n    }\n  }\n  const globals = Object.getOwnPropertyNames(globalThis);\n  for (const n of globals) {\n    if (deny.has(n)) continue;\n    let d;\n    try { d = Object.getOwnPropertyDescriptor(globalThis, n); } catch (e) { continue; }\n    if (!d || !('value' in d)) continue;\n    describe(n, d.value, 0);\n  }\n  redline('REDLINE_PRINT', JSON.stringify(out));\n})();\n")
});

impl Environment {
    // static
    pub unsafe fn WithDiscovered(json: *const string, error: *mut string) -> unique_ptr_Environment {
        let p_1 = rt::operator_new(size_of::<Self>()) as *mut Self;
        Self::ctor(p_1);
        let mut env = unique_ptr_Environment::new_default_delete_Environment_0_Environment_ptr(p_1);
        let _env = rt::guard(&raw mut env);
        let read_members = Environment_WithDiscovered_Lambda { env: &raw mut env };
        let mut root = rt::room!(JsonValue);
        JsonValue::ctor(&raw mut root);
        let _root = rt::guard(&raw mut root);
        // The target may have printed other things first; take the last line
        // that looks like a JSON array.
        let start = string::rfind_i8_ptr_usize_const(json, c"\n[".as_ptr(), usize::MAX);
        let mut text = rt::room!(string);
        if start == usize::MAX {
            string::__Cr_ctor_string_ref_366d5(&raw mut text, json);
        } else {
            string::substr(&raw mut text, json, start.wrapping_add(1), usize::MAX);
        }
        let _text = rt::guard(&raw mut text);
        if !JsonValue::Parse(string::to_string_view(&raw const text), &raw mut root, error) {
            return unique_ptr_Environment::new_default_delete_Environment_0_mutrtcvoid(
                std::ptr::null_mut::<rt::c_void>(),
            );
        }
        if !JsonValue::is_array(&raw const root) {
            string::op_assign_i8_ptr(error, c"introspection output is not a JSON array".as_ptr());
            return unique_ptr_Environment::new_default_delete_Environment_0_mutrtcvoid(
                std::ptr::null_mut::<rt::c_void>(),
            );
        }
        let range_1: *const vector_JsonValue = JsonValue::as_array(&raw const root);
        for item in rt::each(vector_JsonValue::begin(range_1).__i_, vector_JsonValue::end_const(range_1).__i_) {
            if !JsonValue::is_object(item) {
                continue;
            }
            let mut api = DiscoveredApi::new();
            let _api = rt::guard(&raw mut api);
            {
                rt::temp!(t_2, string);
                api.path = Self::Intern(
                    env.op_arrow(),
                    string::to_string_view({
                        JsonValue::GetString(
                            t_2.p(),
                            item,
                            string_view { __data_: c"p".as_ptr(), __size_: 1 },
                            string_view { __data_: rt::EMPTY.as_ptr(), __size_: 0 },
                        );
                        t_2.live()
                    }),
                );
            }
            if api.path.__Cr_empty_const_13357() {
                continue;
            }
            let mut kind = rt::room!(string);
            JsonValue::GetString(
                &raw mut kind,
                item,
                string_view { __data_: c"k".as_ptr(), __size_: 1 },
                string_view { __data_: c"N".as_ptr(), __size_: 1 },
            );
            let _kind = rt::guard(&raw mut kind);
            api.kind = if op_eq_i8_char_traits_i8_allocator_i8(&raw const kind, c"C".as_ptr()) {
                discovered_api_kind::kConstructor
            } else if op_eq_i8_char_traits_i8_allocator_i8(&raw const kind, c"F".as_ptr()) {
                discovered_api_kind::kFunction
            } else {
                discovered_api_kind::kNamespace
            };
            api.arity = JsonValue::GetInt(item, string_view { __data_: c"a".as_ptr(), __size_: 1 }, 0) as i32;
            if api.arity < 0 || api.arity > 8 {
                api.arity = 1;
            }
            Environment_WithDiscovered_Lambda::call(
                &raw const read_members,
                JsonValue::Get(item, string_view { __data_: c"s".as_ptr(), __size_: 1 }),
                &raw mut api.statics,
            );
            Environment_WithDiscovered_Lambda::call(
                &raw const read_members,
                JsonValue::Get(item, string_view { __data_: c"m".as_ptr(), __size_: 1 }),
                &raw mut api.methods,
            );
            Environment_WithDiscovered_Lambda::call(
                &raw const read_members,
                JsonValue::Get(item, string_view { __data_: c"g".as_ptr(), __size_: 1 }),
                &raw mut api.getters,
            );
            // Namespaces without anything callable are useless to the generators.
            if api.kind == discovered_api_kind::kNamespace
                && vector_DiscoveredMember::empty(&raw const api.statics)
                && vector_DiscoveredMember::empty(&raw const api.getters)
            {
                continue;
            }
            vector_DiscoveredApi::push_back(&raw mut (*env.op_arrow()).discovered_, &raw mut api);
        }
        if vector_DiscoveredApi::empty(&raw const (*env.op_arrow()).discovered_) {
            string::op_assign_i8_ptr(error, c"introspection found no usable globals".as_ptr());
            return unique_ptr_Environment::new_default_delete_Environment_0_mutrtcvoid(
                std::ptr::null_mut::<rt::c_void>(),
            );
        }
        // A static that the target also reported as a constructor of its own
        // (Intl.Locale, Temporal.PlainDate) needs `new`.
        let range_2: *mut vector_DiscoveredApi = &raw mut (*env.op_arrow()).discovered_;
        for api in rt::each(vector_DiscoveredApi::begin(range_2).__i_, vector_DiscoveredApi::end(range_2).__i_) {
            for m in rt::each(
                vector_DiscoveredMember::begin(&raw mut (*api).statics).__i_,
                vector_DiscoveredMember::end(&raw mut (*api).statics).__i_,
            ) {
                let mut path = rt::room!(string);
                {
                    rt::temp!(t_4, string);
                    rt::temp!(t_3, string);
                    rt::temp!(t_5, string);
                    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                        t_3.p(),
                        {
                            string::ctor_string_view_0(t_4.p(), (*api).path, rt::zeroed!(allocator_i8));
                            t_4.live()
                        },
                        c".".as_ptr(),
                    );
                    op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3734(&raw mut path, t_3.live(), {
                        string::ctor_string_view_0(t_5.p(), (*m).name, rt::zeroed!(allocator_i8));
                        t_5.live()
                    });
                }
                let _path = rt::guard(&raw mut path);
                let range_4: *mut vector_DiscoveredApi = &raw mut (*env.op_arrow()).discovered_;
                for other in
                    rt::each(vector_DiscoveredApi::begin(range_4).__i_, vector_DiscoveredApi::end(range_4).__i_)
                {
                    if (*other).kind == discovered_api_kind::kConstructor
                        && op_eq_i8_char_traits_i8_1((*other).path, string::to_string_view(&raw const path))
                    {
                        (*m).constructor = true;
                        break;
                    }
                }
            }
        }
        unique_ptr_Environment::new(&raw mut env)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Environment_WithDiscovered_Lambda {
    pub env: *mut unique_ptr_Environment,
}

impl Environment_WithDiscovered_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, array: *const JsonValue, out: *mut vector_DiscoveredMember) {
        if !JsonValue::is_array(array) {
            return;
        }
        let range_1: *const vector_JsonValue = JsonValue::as_array(array);
        for item in rt::each(vector_JsonValue::begin(range_1).__i_, vector_JsonValue::end_const(range_1).__i_) {
            if JsonValue::is_string(item) {
                vector_DiscoveredMember::push_back(
                    out,
                    &mut DiscoveredMember {
                        name: Environment::Intern(
                            (*(*this).env).op_arrow(),
                            string::to_string_view(JsonValue::as_string(item)),
                        ),
                        arity: -1,
                        constructor: false,
                    },
                );
            } else if JsonValue::is_array(item)
                && vector_JsonValue::size(JsonValue::as_array(item)) == 2
                && JsonValue::is_string(vector_JsonValue::op_index(JsonValue::as_array(item), 0))
            {
                let arity: *const JsonValue = vector_JsonValue::op_index(JsonValue::as_array(item), 1);
                vector_DiscoveredMember::push_back(
                    out,
                    &mut DiscoveredMember {
                        name: Environment::Intern(
                            (*(*this).env).op_arrow(),
                            string::to_string_view(JsonValue::as_string(vector_JsonValue::op_index(
                                JsonValue::as_array(item),
                                0,
                            ))),
                        ),
                        arity: if JsonValue::is_number(arity) {
                            rt::f64_to_i32(JsonValue::as_number(arity))
                        } else {
                            1
                        },
                        constructor: false,
                    },
                );
            }
        }
    }
}

// What a parameter of a builtin needs beyond its coarse JsType. The CodeGen
// helper ArgumentFor() uses a visible variable of the kind or makes a new
// value of the kind.
pub type ArgKind = u8;
pub mod arg_kind {
    pub const kAny: u8 = 0;
    pub const kValue: u8 = 1;
    pub const kInteger: u8 = 2;
    pub const kIndex: u8 = 3;
    pub const kLength: u8 = 4;
    pub const kRange: u8 = 5;
    pub const kIterable: u8 = 6;
    pub const kCallback: u8 = 7;
    pub const kOptions: u8 = 8;
    pub const kEnum: u8 = 9;
    pub const kInstance: u8 = 10;
}

// One parameter of a builtin function, method or constructor.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArgSpec {
    pub kind: ArgKind,
    pub type_: JsType,
    pub min: i32,
    pub max: i32,
    pub name: string_view,
    pub optional: bool,
    pub rest: bool,
}

impl ArgSpec {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            kind: arg_kind::kAny,
            type_: js_type::kUnknown,
            min: 0,
            max: 0,
            name: string_view::__Cr_new_41bb1(),
            optional: false,
            rest: false,
        }
    }
}

#[inline]
pub unsafe fn Make(kind: ArgKind, type_: JsType) -> ArgSpec {
    let mut a = ArgSpec::new();
    a.kind = kind;
    a.type_ = type_;
    a
}

#[inline]
pub unsafe fn Any() -> ArgSpec { ArgSpec::new() }

#[inline]
pub unsafe fn Of(type_: JsType) -> ArgSpec { Make(arg_kind::kValue, type_) }

#[inline]
pub unsafe fn Int() -> ArgSpec { Make(arg_kind::kInteger, js_type::kNumber) }

#[inline]
pub unsafe fn Index() -> ArgSpec { Make(arg_kind::kIndex, js_type::kNumber) }

#[inline]
pub unsafe fn Length() -> ArgSpec { Make(arg_kind::kLength, js_type::kNumber) }

#[inline]
pub unsafe fn Range(min: i32, max: i32) -> ArgSpec {
    let mut a = Make(arg_kind::kRange, js_type::kNumber);
    a.min = min;
    a.max = max;
    a
}

#[inline]
pub unsafe fn Iterable(element: JsType) -> ArgSpec { Make(arg_kind::kIterable, element) }

#[inline]
pub unsafe fn Callback(arity: i32) -> ArgSpec {
    let mut a = Make(arg_kind::kCallback, js_type::kFunction);
    a.min = arity;
    a
}

#[inline]
pub unsafe fn Options(bag: string_view) -> ArgSpec {
    let mut a = Make(arg_kind::kOptions, js_type::kObject);
    a.name = bag;
    a
}

#[inline]
pub unsafe fn Enum(list: string_view) -> ArgSpec {
    let mut a = Make(arg_kind::kEnum, js_type::kString);
    a.name = list;
    a
}

#[inline]
pub unsafe fn Instance(type_: JsType) -> ArgSpec { Make(arg_kind::kInstance, type_) }

#[inline]
pub unsafe fn Opt(mut a: ArgSpec) -> ArgSpec {
    a.optional = true;
    a
}

#[inline]
pub unsafe fn Rest(mut a: ArgSpec) -> ArgSpec {
    a.optional = true;
    a.rest = true;
    a
}

// A method or function: name, arity range and result type guess.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinFunction {
    pub name: string_view,
    pub min_args: i32,
    pub max_args: i32,
    pub result: JsType,
    // Argument type hints (kUnknown = anything), at most 3 used.
    pub args: [JsType; 3],
    // All the parameters, if the model knows them (see ArgSpec). Empty if the
    // model knows only the arity and the hints above.
    pub params: span_const_ArgSpec,
}

impl BuiltinFunction {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            name: string_view::__Cr_new_41bb1(),
            min_args: 0,
            max_args: 0,
            result: js_type::kUnknown,
            args: [js_type::kUnknown, js_type::kUnknown, js_type::kUnknown],
            params: span_const_ArgSpec::new(),
        }
    }
}

// Methods and properties available on values of a given coarse type.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinType {
    pub type_: JsType,
    pub methods: vector_BuiltinFunction,
    pub properties: vector_string_view,
    // The properties that a store changes: data properties, not the getters
    // of the prototype. Empty if the model does not know them.
    pub writable: vector_string_view,
}

impl rt::Destroy for BuiltinType {
    #[inline(always)]
    unsafe fn destroy(this: *mut BuiltinType) { BuiltinType::dtor(this) }
}

impl BuiltinType {
    #[inline]
    pub unsafe fn new(p1: *mut Self) -> Self {
        Self {
            type_: (*p1).type_,
            methods: vector_BuiltinFunction::new_vector_BuiltinFunction_ref(&raw mut (*p1).methods),
            properties: vector_string_view::new_vector_string_view_ref(&raw mut (*p1).properties),
            writable: vector_string_view::new_vector_string_view_ref(&raw mut (*p1).writable),
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *const Self) {
        (*this).type_ = (*p1).type_;
        vector_BuiltinFunction::ctor(&raw mut (*this).methods, &raw const (*p1).methods);
        vector_string_view::ctor(&raw mut (*this).properties, &raw const (*p1).properties);
        vector_string_view::ctor(&raw mut (*this).writable, &raw const (*p1).writable);
    }

    #[inline]
    pub unsafe fn op_assign(this: *mut Self, p1: *const Self) -> *mut Self {
        (*this).type_ = (*p1).type_;
        vector_BuiltinFunction::op_assign(&raw mut (*this).methods, &raw const (*p1).methods);
        vector_string_view::__Cr_op_assign_vector_string_view_ref_a0ea2(
            &raw mut (*this).properties,
            &raw const (*p1).properties,
        );
        vector_string_view::__Cr_op_assign_vector_string_view_ref_a0ea2(
            &raw mut (*this).writable,
            &raw const (*p1).writable,
        );
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        vector_string_view::dtor(&raw mut (*this).writable);
        vector_string_view::dtor(&raw mut (*this).properties);
        vector_BuiltinFunction::dtor(&raw mut (*this).methods);
    }
}

// A global binding: constructor (Array, Map, ...), namespace (Math, JSON)
// or function (parseInt).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinGlobal {
    pub name: string_view,
    pub type_: JsType,
    pub constructible: bool,
    pub instance_type: JsType,
    pub min_args: i32,
    pub max_args: i32,
    pub static_methods: vector_BuiltinFunction,
    pub static_properties: vector_string_view,
    // The parameters of `new Name(...)` (or of `Name(...)` for a function), if
    // the model knows them. Empty if it knows only the arity.
    pub params: span_const_ArgSpec,
}

impl rt::Destroy for BuiltinGlobal {
    #[inline(always)]
    unsafe fn destroy(this: *mut BuiltinGlobal) { BuiltinGlobal::dtor(this) }
}

impl BuiltinGlobal {
    #[inline]
    pub unsafe fn new(p1: *mut Self) -> Self {
        Self {
            name: (*p1).name,
            type_: (*p1).type_,
            constructible: (*p1).constructible,
            instance_type: (*p1).instance_type,
            min_args: (*p1).min_args,
            max_args: (*p1).max_args,
            static_methods: vector_BuiltinFunction::new_vector_BuiltinFunction_ref(&raw mut (*p1).static_methods),
            static_properties: vector_string_view::new_vector_string_view_ref(&raw mut (*p1).static_properties),
            params: (*p1).params,
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *const Self) {
        (*this).name = (*p1).name;
        (*this).type_ = (*p1).type_;
        (*this).constructible = (*p1).constructible;
        (*this).instance_type = (*p1).instance_type;
        (*this).min_args = (*p1).min_args;
        (*this).max_args = (*p1).max_args;
        vector_BuiltinFunction::ctor(&raw mut (*this).static_methods, &raw const (*p1).static_methods);
        vector_string_view::ctor(&raw mut (*this).static_properties, &raw const (*p1).static_properties);
        (*this).params = (*p1).params;
    }

    #[inline]
    pub unsafe fn op_assign(this: *mut Self, p1: *const Self) -> *mut Self {
        (*this).name = (*p1).name;
        (*this).type_ = (*p1).type_;
        (*this).constructible = (*p1).constructible;
        (*this).instance_type = (*p1).instance_type;
        (*this).min_args = (*p1).min_args;
        (*this).max_args = (*p1).max_args;
        vector_BuiltinFunction::op_assign(&raw mut (*this).static_methods, &raw const (*p1).static_methods);
        vector_string_view::__Cr_op_assign_vector_string_view_ref_a0ea2(
            &raw mut (*this).static_properties,
            &raw const (*p1).static_properties,
        );
        (*this).params = (*p1).params;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        vector_string_view::dtor(&raw mut (*this).static_properties);
        vector_BuiltinFunction::dtor(&raw mut (*this).static_methods);
    }
}

// A named list of the strings that a builtin accepts for one parameter.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct EnumList {
    pub name: string_view,
    pub values: vector_string_view,
}

impl rt::Destroy for EnumList {
    #[inline(always)]
    unsafe fn destroy(this: *mut EnumList) { EnumList::dtor(this) }
}

impl EnumList {
    #[inline]
    pub unsafe fn new(p1: *mut Self) -> Self {
        Self { name: (*p1).name, values: vector_string_view::new_vector_string_view_ref(&raw mut (*p1).values) }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { vector_string_view::dtor(&raw mut (*this).values); }
}

// One key of an options bag, with the kind of its value. A generated bag
// always has the required keys.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct OptionKey {
    pub key: string_view,
    pub value: ArgSpec,
    pub required: bool,
}

// A named options bag: the keys that a builtin reads from an object
// argument. A generated bag has at least `min_keys` of these keys.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct OptionsBag {
    pub name: string_view,
    pub keys: vector_OptionKey,
    pub min_keys: i32,
}

impl rt::Destroy for OptionsBag {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionsBag) { OptionsBag::dtor(this) }
}

impl OptionsBag {
    #[inline]
    pub unsafe fn new(p1: *mut Self) -> Self {
        Self { name: (*p1).name, keys: vector_OptionKey::new(&raw mut (*p1).keys), min_keys: (*p1).min_keys }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { vector_OptionKey::dtor(&raw mut (*this).keys); }
}

// V8 runtime functions usable with --allow-natives-syntax --fuzzing.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct NativeFunction {
    pub name: string_view,
    pub args: i32,
    pub arg_type: JsType,
}

// A callable member discovered on the target: a static method, a prototype
// method or a getter (arity -1).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DiscoveredMember {
    pub name: string_view,
    pub arity: i32,
    // True for a static that the target also reported as a constructor of its
    // own (Intl.Locale, Temporal.PlainDate): a call needs `new`.
    pub constructor: bool,
}

// A global (or dotted path such as "Intl.NumberFormat" or "d8.test") the
// target exposes, as reported by Environment::IntrospectionScript().
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DiscoveredApi {
    pub path: string_view,
    pub kind: DiscoveredApi_Kind,
    pub arity: i32,
    pub statics: vector_DiscoveredMember,
    pub methods: vector_DiscoveredMember,
    pub getters: vector_DiscoveredMember,
}

impl rt::Destroy for DiscoveredApi {
    #[inline(always)]
    unsafe fn destroy(this: *mut DiscoveredApi) { DiscoveredApi::dtor(this) }
}

impl DiscoveredApi {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            path: string_view::__Cr_new_41bb1(),
            kind: discovered_api_kind::kNamespace,
            arity: 0,
            statics: vector_DiscoveredMember::new(),
            methods: vector_DiscoveredMember::new(),
            getters: vector_DiscoveredMember::new(),
        }
    }

    #[inline]
    pub unsafe fn new_DiscoveredApi_ref(p1: *mut Self) -> Self {
        Self {
            path: (*p1).path,
            kind: (*p1).kind,
            arity: (*p1).arity,
            statics: vector_DiscoveredMember::new_vector_DiscoveredMember_ref(&raw mut (*p1).statics),
            methods: vector_DiscoveredMember::new_vector_DiscoveredMember_ref(&raw mut (*p1).methods),
            getters: vector_DiscoveredMember::new_vector_DiscoveredMember_ref(&raw mut (*p1).getters),
        }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        vector_DiscoveredMember::dtor(&raw mut (*this).getters);
        vector_DiscoveredMember::dtor(&raw mut (*this).methods);
        vector_DiscoveredMember::dtor(&raw mut (*this).statics);
    }
}

pub type DiscoveredApi_Kind = i32;
pub mod discovered_api_kind {
    pub const kFunction: i32 = 0;
    pub const kConstructor: i32 = 1;
    pub const kNamespace: i32 = 2;
}

// The static model of what d8 offers: a hand-written, typed core (what the
// generators use for type-directed code) plus everything the target itself
// reports about its globals when the session starts (what the DiscoveredApi
// generator and the Explore mutator use to reach builtins nobody modelled).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Environment {
    pub globals_: vector_BuiltinGlobal,
    pub types_: vector_BuiltinType,
    pub natives_: vector_NativeFunction,
    pub property_names_: vector_string_view,
    pub numbers_: vector_f64,
    pub strings_: vector_string_view,
    pub regexps_: vector_pair_string_view_string_view,
    pub discovered_: vector_DiscoveredApi,
    // Backing storage for the string_views of discovered entries.
    pub owned_strings_: deque_string,
    // Backing storage for the parameter lists (spans) of the typed model.
    pub owned_params_: deque_vector_ArgSpec,
    pub enums_: vector_EnumList,
    pub options_: vector_OptionsBag,
    pub discovered_signatures_: vector_DiscoveredSignatureEntry,
}

impl Environment {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        vector_DiscoveredSignatureEntry::dtor(&raw mut (*this).discovered_signatures_);
        vector_OptionsBag::dtor(&raw mut (*this).options_);
        vector_EnumList::dtor(&raw mut (*this).enums_);
        deque_vector_ArgSpec::dtor(&raw mut (*this).owned_params_);
        deque_string::__Cr_dtor_ac387(&raw mut (*this).owned_strings_);
        vector_DiscoveredApi::dtor(&raw mut (*this).discovered_);
        vector_pair_string_view_string_view::dtor(&raw mut (*this).regexps_);
        vector_string_view::dtor(&raw mut (*this).strings_);
        vector_f64::dtor(&raw mut (*this).numbers_);
        vector_string_view::dtor(&raw mut (*this).property_names_);
        vector_NativeFunction::dtor(&raw mut (*this).natives_);
        vector_BuiltinType::dtor(&raw mut (*this).types_);
        vector_BuiltinGlobal::dtor(&raw mut (*this).globals_);
    }

    #[inline]
    pub unsafe fn globals(this: *const Self) -> *const vector_BuiltinGlobal { &raw const (*this).globals_ }

    #[inline]
    pub unsafe fn natives(this: *const Self) -> *const vector_NativeFunction { &raw const (*this).natives_ }

    #[inline]
    pub unsafe fn discovered(this: *const Self) -> *const vector_DiscoveredApi { &raw const (*this).discovered_ }

    // Common property names for synthesized objects/accesses.
    #[inline]
    pub unsafe fn property_names(this: *const Self) -> *const vector_string_view { &raw const (*this).property_names_ }

    // Interesting numbers, strings and regexps.
    #[inline]
    pub unsafe fn numbers(this: *const Self) -> *const vector_f64 { &raw const (*this).numbers_ }

    #[inline]
    pub unsafe fn strings(this: *const Self) -> *const vector_string_view { &raw const (*this).strings_ }

    #[inline]
    pub unsafe fn regexps(this: *const Self) -> *const vector_pair_string_view_string_view {
        &raw const (*this).regexps_
    }
}

// A signature for a discovered path that the static model does not
// cover (d8.test, the base64 methods of Uint8Array, ...).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Environment_DiscoveredSignatureEntry {
    pub path: string_view,
    pub member: string_view,
    pub prototype: bool,
    pub function: BuiltinFunction,
}
