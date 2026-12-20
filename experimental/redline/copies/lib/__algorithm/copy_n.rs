//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/copy_n.h

use crate::experimental::redline::base::json_parser::JsonValue;
use crate::experimental::redline::copies::lib::__algorithm::copy::{
    __copy_018e, __copy_41ee, __copy_68e0, __copy_9a3a, __copy_a80d, __copy_aaaa, __copy_d8ed, __copy_e38b,
};
use crate::experimental::redline::core_::environment::{BuiltinGlobal, BuiltinType};
use crate::lib::__algorithm::in_out_result::{
    __in_out_result, __in_out_result_1cd5, __in_out_result_2bee, __in_out_result_8004, __in_out_result_95f1,
};
use crate::lib::__iterator::wrap_iter::{__wrap_iter, __wrap_iter_const_string_view_ptr};
use crate::lib::__utility::pair::pair;
use crate::lib::string::string;

#[inline]
pub unsafe fn __copy_n_cc4d(
    __first: *const BuiltinGlobal,
    __n: isize,
    __result: *mut BuiltinGlobal,
) -> __in_out_result<*const BuiltinGlobal, *mut BuiltinGlobal> {
    if __n <= 0 {
        return __in_out_result::<*const BuiltinGlobal, *mut BuiltinGlobal> { __in_: __first, __out_: __result };
    }
    __copy_9a3a(__first, __first.offset(__n), __result)
}

#[inline]
pub unsafe fn __copy_n_cd1c(
    __first: *const BuiltinType,
    __n: isize,
    __result: *mut BuiltinType,
) -> __in_out_result<*const BuiltinType, *mut BuiltinType> {
    if __n <= 0 {
        return __in_out_result::<*const BuiltinType, *mut BuiltinType> { __in_: __first, __out_: __result };
    }
    __copy_e38b(__first, __first.offset(__n), __result)
}

#[inline]
pub unsafe fn __copy_n_03b5(
    __first: *const JsonValue,
    __n: isize,
    __result: *mut JsonValue,
) -> __in_out_result<*const JsonValue, *mut JsonValue> {
    if __n <= 0 {
        return __in_out_result::<*const JsonValue, *mut JsonValue> { __in_: __first, __out_: __result };
    }
    __copy_a80d(__first, __first.offset(__n), __result)
}

#[inline]
pub unsafe fn __copy_n_ac96(
    __first: *const pair<string, JsonValue>,
    __n: isize,
    __result: *mut pair<string, JsonValue>,
) -> __in_out_result_2bee {
    if __n <= 0 {
        return __in_out_result_2bee { __in_: __first, __out_: __result };
    }
    __copy_aaaa(__first, __first.offset(__n), __result)
}

#[inline]
pub unsafe fn __copy_n_1da7(
    __first: *const pair<string, string>,
    __n: isize,
    __result: *mut pair<string, string>,
) -> __in_out_result_1cd5 {
    if __n <= 0 {
        return __in_out_result_1cd5 { __in_: __first, __out_: __result };
    }
    __copy_018e(__first, __first.offset(__n), __result)
}

#[inline]
pub unsafe fn __copy_n_7731(
    __first: __wrap_iter<*const string>,
    __n: isize,
    __result: *mut string,
) -> __in_out_result_8004 {
    if __n <= 0 {
        return __in_out_result_8004 { __in_: __first, __out_: __result };
    }
    __copy_d8ed(__first, __first.__Cr_op_add_isize_const_3e81d(__n), __result)
}

#[inline]
pub unsafe fn __copy_n_88a3(
    __first: __wrap_iter_const_string_view_ptr,
    __n: isize,
    __result: *mut string,
) -> __in_out_result<__wrap_iter_const_string_view_ptr, *mut string> {
    if __n <= 0 {
        return __in_out_result::<__wrap_iter_const_string_view_ptr, *mut string> { __in_: __first, __out_: __result };
    }
    __copy_41ee(__first, __first.__Cr_op_add_isize_const_3e81d(__n), __result)
}

#[inline]
pub unsafe fn __copy_n_3d0b(
    __first: __wrap_iter<*mut string>,
    __n: isize,
    __result: *mut string,
) -> __in_out_result_95f1 {
    if __n <= 0 {
        return __in_out_result_95f1 { __in_: __first, __out_: __result };
    }
    __copy_68e0(__first, __first.__Cr_op_add_isize_const_972f5(__n), __result)
}
