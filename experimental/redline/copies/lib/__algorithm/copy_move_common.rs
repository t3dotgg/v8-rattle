//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/copy_move_common.h

use crate::experimental::redline::base::json_parser::JsonValue;
use crate::experimental::redline::core_::environment::{BuiltinGlobal, BuiltinType};
use crate::lib::__algorithm::copy::__copy_impl;
use crate::lib::__algorithm::in_out_result::{
    __in_out_result, __in_out_result_8004, __in_out_result_95f1, __in_out_result_eda2,
};
use crate::lib::__algorithm::unwrap_iter::{__Cr___rewrap_iter_T_T_75_3dc93, __Cr___unwrap_iter_T_62_5a597};
use crate::lib::__algorithm::unwrap_range::{
    __Cr___rewrap_range_T_T_46_45445, __Cr___rewrap_range_T_T_46_4586f, __Cr___rewrap_range_T_T_46_6ca5d,
    __Cr___unwrap_range_T_T_35_4158b, __Cr___unwrap_range_T_T_35_8c377,
};
use crate::lib::__iterator::wrap_iter::{__wrap_iter, __wrap_iter_const_string_view_ptr};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__utility::pair::{pair_const_string_const_string, pair_string_JsonValue};
use crate::lib::string::basic_string;
use crate::lib::string_view::basic_string_view;

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_3c81(
    __first: *const BuiltinGlobal,
    __last: *const BuiltinGlobal,
    __out_first: *mut BuiltinGlobal,
) -> __in_out_result<*const BuiltinGlobal, *mut BuiltinGlobal> {
    let range = __Cr___unwrap_range_T_T_35_8c377::<*const BuiltinGlobal>(__first, __last);
    let result = rt::zeroed!(__copy_impl).call_5230(
        range.first,
        range.second,
        __Cr___unwrap_iter_T_62_5a597::<*mut BuiltinGlobal>(__out_first),
    );
    __in_out_result::<*const BuiltinGlobal, *mut BuiltinGlobal> {
        __in_: __Cr___rewrap_range_T_T_46_45445::<BuiltinGlobal>(__first, result.__in_),
        __out_: __Cr___rewrap_iter_T_T_75_3dc93::<BuiltinGlobal>(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_aedb(
    __first: *const BuiltinType,
    __last: *const BuiltinType,
    __out_first: *mut BuiltinType,
) -> __in_out_result<*const BuiltinType, *mut BuiltinType> {
    let range = __Cr___unwrap_range_T_T_35_8c377::<*const BuiltinType>(__first, __last);
    let result = rt::zeroed!(__copy_impl).call_4330(
        range.first,
        range.second,
        __Cr___unwrap_iter_T_62_5a597::<*mut BuiltinType>(__out_first),
    );
    __in_out_result::<*const BuiltinType, *mut BuiltinType> {
        __in_: __Cr___rewrap_range_T_T_46_45445::<BuiltinType>(__first, result.__in_),
        __out_: __Cr___rewrap_iter_T_T_75_3dc93::<BuiltinType>(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_acc2(
    __first: *const JsonValue,
    __last: *const JsonValue,
    __out_first: *mut JsonValue,
) -> __in_out_result<*const JsonValue, *mut JsonValue> {
    let range = __Cr___unwrap_range_T_T_35_8c377::<*const JsonValue>(__first, __last);
    let result = rt::zeroed!(__copy_impl).call_d6bf(
        range.first,
        range.second,
        __Cr___unwrap_iter_T_62_5a597::<*mut JsonValue>(__out_first),
    );
    __in_out_result::<*const JsonValue, *mut JsonValue> {
        __in_: __Cr___rewrap_range_T_T_46_45445::<JsonValue>(__first, result.__in_),
        __out_: __Cr___rewrap_iter_T_T_75_3dc93::<JsonValue>(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_c1b7(
    __first: *const pair_string_JsonValue,
    __last: *const pair_string_JsonValue,
    __out_first: *mut pair_string_JsonValue,
) -> __in_out_result<*const pair_string_JsonValue, *mut pair_string_JsonValue> {
    let range = __Cr___unwrap_range_T_T_35_8c377::<*const pair_string_JsonValue>(__first, __last);
    let result = rt::zeroed!(__copy_impl).call_2d7e(
        range.first,
        range.second,
        __Cr___unwrap_iter_T_62_5a597::<*mut pair_string_JsonValue>(__out_first),
    );
    __in_out_result::<*const pair_string_JsonValue, *mut pair_string_JsonValue> {
        __in_: __Cr___rewrap_range_T_T_46_45445::<pair_string_JsonValue>(__first, result.__in_),
        __out_: __Cr___rewrap_iter_T_T_75_3dc93::<pair_string_JsonValue>(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_0a66(
    __first: *const pair_const_string_const_string,
    __last: *const pair_const_string_const_string,
    __out_first: *mut pair_const_string_const_string,
) -> __in_out_result<*const pair_const_string_const_string, *mut pair_const_string_const_string> {
    let range = __Cr___unwrap_range_T_T_35_8c377::<*const pair_const_string_const_string>(__first, __last);
    let result = rt::zeroed!(__copy_impl).call_e623(
        range.first,
        range.second,
        __Cr___unwrap_iter_T_62_5a597::<*mut pair_const_string_const_string>(__out_first),
    );
    __in_out_result::<*const pair_const_string_const_string, *mut pair_const_string_const_string> {
        __in_: __Cr___rewrap_range_T_T_46_45445::<pair_const_string_const_string>(__first, result.__in_),
        __out_: __Cr___rewrap_iter_T_T_75_3dc93::<pair_const_string_const_string>(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_6ed9(
    __first: __wrap_iter<*const basic_string<i8>>,
    __last: __wrap_iter<*const basic_string<i8>>,
    __out_first: *mut basic_string<i8>,
) -> __in_out_result_8004 {
    let range = __Cr___unwrap_range_T_T_35_4158b::<*const basic_string<i8>>(__first, __last);
    let result = rt::zeroed!(__copy_impl).call_string_ptr(
        range.first,
        range.second,
        __Cr___unwrap_iter_T_62_5a597::<*mut basic_string<i8>>(__out_first),
    );
    __in_out_result_8004 {
        __in_: __Cr___rewrap_range_T_T_46_6ca5d::<basic_string<i8>>(__first, result.__in_),
        __out_: __Cr___rewrap_iter_T_T_75_3dc93::<basic_string<i8>>(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_f8b7(
    __first: __wrap_iter_const_string_view_ptr,
    __last: __wrap_iter_const_string_view_ptr,
    __out_first: *mut basic_string<i8>,
) -> __in_out_result_eda2 {
    let range = __Cr___unwrap_range_T_T_35_4158b::<*const basic_string_view<i8, char_traits_i8>>(__first, __last);
    let result = rt::zeroed!(__copy_impl).call_86b3(
        range.first,
        range.second,
        __Cr___unwrap_iter_T_62_5a597::<*mut basic_string<i8>>(__out_first),
    );
    __in_out_result_eda2 {
        __in_: __Cr___rewrap_range_T_T_46_6ca5d::<basic_string_view<i8, char_traits_i8>>(__first, result.__in_),
        __out_: __Cr___rewrap_iter_T_T_75_3dc93::<basic_string<i8>>(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_40bf(
    __first: __wrap_iter<*mut basic_string<i8>>,
    __last: __wrap_iter<*mut basic_string<i8>>,
    __out_first: *mut basic_string<i8>,
) -> __in_out_result_95f1 {
    let range = __Cr___unwrap_range_T_T_35_4158b::<*mut basic_string<i8>>(__first, __last);
    let result = rt::zeroed!(__copy_impl).call_string_ptr_3f00(
        range.first,
        range.second,
        __Cr___unwrap_iter_T_62_5a597::<*mut basic_string<i8>>(__out_first),
    );
    __in_out_result_95f1 {
        __in_: __Cr___rewrap_range_T_T_46_4586f::<basic_string<i8>>(__first, result.__in_),
        __out_: __Cr___rewrap_iter_T_T_75_3dc93::<basic_string<i8>>(__out_first, result.__out_),
    }
}
